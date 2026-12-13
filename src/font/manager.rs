use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};
#[cfg(not(target_arch = "wasm32"))]
use std::{fs::File, io::Read, path};

use parking_lot::RwLock;

use crate::{consts::DEFAULT_FONT_FAMILY_ALIAS, font::weight::FontWeight};

const MAX_FONT_FILE_SIZE: usize = 50 * 1024 * 1024;
static NEXT_MANAGER_ID: AtomicUsize = AtomicUsize::new(1);

/// Shared, immutable font file bytes: egui's [`egui::epaint::text::Blob`]. Cloning one
/// does not copy the file, so a collection (`.ttc`/`.otc`) read once can register each of
/// its faces, and every weight of a variable face, without holding the file twice.
pub use egui::epaint::text::Blob;

#[derive(Clone)]
pub struct FontFace {
    pub data: Blob,
    pub index: usize,
    /// The weight the face declares (OS/2). A variable face also draws `weights`.
    pub weight: FontWeight,
    pub italic: bool,
    /// For a variable face with a `wght` axis, the lightest and boldest weight it draws.
    /// `None` for a static face, which draws only `weight`.
    pub weights: Option<(FontWeight, FontWeight)>,
}

impl FontFace {
    /// The weights this face draws: its axis range for a variable face, else its own weight.
    pub fn drawn_weights(&self) -> impl Iterator<Item = FontWeight> + '_ {
        let (lightest, boldest) = self.weights.unwrap_or((self.weight, self.weight));
        FontWeight::ALL
            .into_iter()
            .filter(move |w| (lightest..=boldest).contains(w))
    }
}

#[cfg(test)]
#[path = "manager_tests.rs"]
mod tests;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FamilyKey(String);

impl FamilyKey {
    pub fn new(name: &str) -> Self {
        Self(name.trim().to_lowercase())
    }
}

#[derive(Clone)]
struct RegisteredFace {
    face: FontFace,
    // One per drawn weight, prepared on ingestion, then shared across revisions and
    // contexts. A variable face's instances set `wght` and share the face's bytes.
    instances: Vec<(FontWeight, Arc<egui::FontData>)>,
}

impl RegisteredFace {
    fn same_source(&self, other: &Self) -> bool {
        self.instances[0].1 == other.instances[0].1
    }
}

struct FontState {
    revision: u64,
    families: BTreeMap<FamilyKey, Vec<RegisteredFace>>,
    fallback_chain: Vec<FamilyKey>,
    /// Per-family glyph shift, as egui's [`egui::FontTweak::y_offset_factor`].
    y_offsets: BTreeMap<FamilyKey, f32>,
    base: egui::FontDefinitions,
    snapshot: Option<Arc<FontSnapshot>>,
}

impl FontState {
    fn changed(&mut self) {
        self.revision += 1;
        self.snapshot = None;
    }
}

struct FontSnapshot {
    revision: u64,
    definitions: egui::FontDefinitions,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct SubmittedFonts {
    manager_id: usize,
    revision: u64,
}

/// Mutable font catalog. Call [`Self::apply`] before rendering each frame.
///
/// Updates are atomic. egui activates submitted definitions immediately if its
/// fonts are initialized and unused this pass, or at the start of the next pass.
/// One manager may serve multiple contexts. A context has one font catalog owner:
/// supply application fonts through [`Self::set_base_fonts`] rather than calling
/// `Context::set_fonts` independently after applying this manager.
pub struct FontManager {
    id: usize,
    state: RwLock<FontState>,
}

impl Default for FontManager {
    fn default() -> Self {
        Self::new()
    }
}

impl FontManager {
    pub fn new() -> Self {
        Self::with_base_fonts(egui::FontDefinitions::default())
    }

    /// Preserve application font definitions, including proportional/monospace families.
    pub fn with_base_fonts(base: egui::FontDefinitions) -> Self {
        Self {
            id: NEXT_MANAGER_ID.fetch_add(1, Ordering::Relaxed),
            state: RwLock::new(FontState {
                revision: 0,
                families: BTreeMap::new(),
                fallback_chain: Vec::new(),
                y_offsets: BTreeMap::new(),
                base,
                snapshot: None,
            }),
        }
    }

    pub fn set_base_fonts(&self, base: egui::FontDefinitions) {
        let mut state = self.state.write();
        if state.base != base {
            state.base = base;
            state.changed();
        }
    }

    /// Reads a font file once, to register one or more of its faces with
    /// [`Self::load_from_bytes`] or [`Self::replace_family`].
    #[cfg(not(target_arch = "wasm32"))]
    pub fn read_file(path: impl AsRef<path::Path>) -> anyhow::Result<Blob> {
        let path = path.as_ref();
        anyhow::ensure!(
            path.is_absolute(),
            "Font path must be absolute: {}",
            path.display()
        );
        let mut file = File::open(path)?;
        anyhow::ensure!(
            file.metadata()?.len() <= MAX_FONT_FILE_SIZE as u64,
            "Font file is too large (>50MB)"
        );
        let mut data = Vec::new();
        file.read_to_end(&mut data)?;
        Ok(Arc::new(data))
    }

    fn parse_face(data: &Blob, index: usize) -> anyhow::Result<RegisteredFace> {
        let bytes = (**data).as_ref();
        anyhow::ensure!(
            bytes.len() <= MAX_FONT_FILE_SIZE,
            "Font file is too large (>50MB)"
        );
        let index_u32 = u32::try_from(index)?;
        let parsed = ttf_parser::Face::parse(bytes, index_u32)
            .map_err(|e| anyhow::anyhow!("Failed to parse font: {e}"))?;
        let weights = parsed
            .variation_axes()
            .into_iter()
            .find(|axis| axis.tag == ttf_parser::Tag::from_bytes(b"wght"))
            .and_then(|axis| {
                // Only the named weights inside the axis are drawn.
                let inside = |w: &FontWeight| {
                    (axis.min_value..=axis.max_value).contains(&f32::from(w.numeric()))
                };
                let lightest = FontWeight::ALL.into_iter().find(inside)?;
                let boldest = FontWeight::ALL.into_iter().rev().find(inside)?;
                Some((lightest, boldest))
            });
        let face = FontFace {
            data: data.clone(),
            index,
            weight: FontWeight::from_numeric(parsed.weight().to_number()),
            italic: parsed.is_italic(),
            weights,
        };
        let base = egui::FontData::from_blob(data.clone(), index_u32);
        let instances = match weights {
            None => vec![(face.weight, Arc::new(base))],
            Some(_) => face
                .drawn_weights()
                .map(|weight| {
                    let mut tweak = egui::FontTweak::default();
                    tweak.coords.push(b"wght", f32::from(weight.numeric()));
                    (weight, Arc::new(base.clone().tweak(tweak)))
                })
                .collect(),
        };
        Ok(RegisteredFace { face, instances })
    }

    fn family_key(family: &str) -> anyhow::Result<FamilyKey> {
        let key = FamilyKey::new(family);
        anyhow::ensure!(!key.0.is_empty(), "Font family must not be empty");
        Ok(key)
    }

    /// Insert or replace the face with this family, parsed weight and italic style.
    /// `index` picks a face of a collection (`.ttc`/`.otc`); use `0` for a single font.
    /// A variable face with a `wght` axis draws every weight on the axis.
    /// Invalid data leaves the catalog unchanged. Call `apply` to submit changes.
    ///
    /// `data` is shared, not copied: `Arc::new(bytes)` or `Arc::new(include_bytes!(..))`,
    /// or a [`Blob`] from [`Self::read_file`], cloned for each face of a collection.
    pub fn load_from_bytes(&self, family: &str, data: Blob, index: usize) -> anyhow::Result<()> {
        let key = Self::family_key(family)?;
        let face = Self::parse_face(&data, index)?;
        let mut state = self.state.write();
        let faces = state.families.entry(key).or_default();
        if let Some(existing) = faces
            .iter_mut()
            .find(|f| f.face.weight == face.face.weight && f.face.italic == face.face.italic)
        {
            if existing.same_source(&face) {
                return Ok(());
            }
            *existing = face;
        } else {
            faces.push(face);
        }
        faces.sort_by_key(|f| (f.face.weight, f.face.italic));
        state.changed();
        Ok(())
    }

    /// Atomically replace a complete family with `(font bytes, collection index)` pairs.
    /// All faces are validated before committing. Empty input and duplicate weight/style
    /// slots are errors; use `remove_family` to remove a family.
    pub fn replace_family(&self, family: &str, sources: &[(Blob, usize)]) -> anyhow::Result<()> {
        let key = Self::family_key(family)?;
        anyhow::ensure!(
            !sources.is_empty(),
            "A font family must contain at least one face"
        );
        let mut faces = sources
            .iter()
            .map(|(data, index)| Self::parse_face(data, *index))
            .collect::<anyhow::Result<Vec<_>>>()?;
        faces.sort_by_key(|f| (f.face.weight, f.face.italic));
        anyhow::ensure!(
            !faces
                .windows(2)
                .any(|pair| pair[0].face.weight == pair[1].face.weight
                    && pair[0].face.italic == pair[1].face.italic),
            "Duplicate weight/style in font family"
        );
        let mut state = self.state.write();
        if state.families.get(&key).is_some_and(|old| {
            old.len() == faces.len() && old.iter().zip(&faces).all(|(a, b)| a.same_source(b))
        }) {
            return Ok(());
        }
        state.families.insert(key, faces);
        state.changed();
        Ok(())
    }

    pub fn remove_family(&self, family: &str) -> bool {
        let mut state = self.state.write();
        if state.families.remove(&FamilyKey::new(family)).is_some() {
            state.changed();
            true
        } else {
            false
        }
    }

    pub fn remove_face(&self, family: &str, weight: FontWeight, italic: bool) -> bool {
        let mut state = self.state.write();
        let key = FamilyKey::new(family);
        let Some(faces) = state.families.get_mut(&key) else {
            return false;
        };
        let len = faces.len();
        faces.retain(|f| f.face.weight != weight || f.face.italic != italic);
        if faces.len() == len {
            return false;
        }
        if faces.is_empty() {
            state.families.remove(&key);
        }
        state.changed();
        true
    }

    /// Enumerate and load system fonts by family name.
    ///
    /// Not available on wasm32 — use `load_from_bytes` with bundled font data instead:
    /// ```rust
    /// #[cfg(target_arch = "wasm32")]
    /// font_manager.load_from_bytes(
    ///     "my-font",
    ///     Arc::new(include_bytes!("../assets/MyFont-Regular.ttf")),
    ///     0,
    /// )?;
    /// ```
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_system_font_with_fallbacks(
        &self,
        alias: &str,
        families: &[&str],
    ) -> anyhow::Result<()> {
        use font_kit::family_name::FamilyName;
        use font_kit::properties::Properties;
        use font_kit::source::SystemSource;

        let source = SystemSource::new();
        // Faces of one collection file share its bytes.
        let mut files: std::collections::HashMap<path::PathBuf, Blob> = Default::default();

        let mut loaded_count = 0usize;
        let mut found_family: Option<&str> = None;

        'outer: for &family_name in families {
            let family_handle = match source.select_family_by_name(family_name) {
                Ok(h) => h,
                Err(_) => continue,
            };

            let handles = family_handle.fonts();
            if handles.is_empty() {
                continue;
            }

            for handle in handles {
                let (font_data, font_index) = match handle {
                    font_kit::handle::Handle::Path { path, font_index } => {
                        let data = match files.get(path) {
                            Some(data) => data.clone(),
                            None => match Self::read_file(path) {
                                Ok(data) => files.entry(path.clone()).or_insert(data).clone(),
                                Err(e) => {
                                    tracing::warn!("Cannot read font file {:?}: {}", path, e);
                                    continue;
                                }
                            },
                        };
                        (data, *font_index as usize)
                    }
                    font_kit::handle::Handle::Memory { bytes, font_index } => {
                        (Arc::new(bytes.to_vec()) as Blob, *font_index as usize)
                    }
                };

                match self.load_from_bytes(alias, font_data, font_index) {
                    Ok(()) => loaded_count += 1,
                    Err(e) => tracing::warn!("Skipping font face in '{}': {}", family_name, e),
                }
            }

            if loaded_count > 0 {
                found_family = Some(family_name);
                break 'outer;
            }
        }

        if loaded_count > 0 {
            tracing::info!(
                "Loaded {} face(s) for alias '{}' from system family '{}'",
                loaded_count,
                alias,
                found_family.unwrap_or("unknown")
            );
            return Ok(());
        }

        tracing::warn!(
            "None of {:?} found as full families; falling back to select_best_match",
            families
        );
        let mut family_names: Vec<FamilyName> = families
            .iter()
            .map(|&f| FamilyName::Title(f.to_string()))
            .collect();
        family_names.push(FamilyName::SansSerif);

        let font_handle = source
            .select_best_match(&family_names, &Properties::new())
            .map_err(|e| anyhow::anyhow!("Failed to find any suitable system font: {}", e))?;

        let (font_data, font_index) = match font_handle {
            font_kit::handle::Handle::Path { path, font_index } => {
                (Self::read_file(&path)?, font_index as usize)
            }
            font_kit::handle::Handle::Memory { bytes, font_index } => {
                (Arc::new(bytes.to_vec()) as Blob, font_index as usize)
            }
        };

        self.load_from_bytes(alias, font_data, font_index)?;
        tracing::info!("Loaded single-weight fallback font for alias '{}'", alias);
        Ok(())
    }

    /// Glyph fallback order for managed families. Missing families are skipped until loaded.
    /// Each family contributes its closest weight, followed by the base proportional fonts.
    pub fn set_fallback_chain(&self, families: &[&str]) {
        let mut chain = Vec::new();
        for family in families {
            let key = FamilyKey::new(family);
            if !key.0.is_empty() && !chain.contains(&key) {
                chain.push(key);
            }
        }
        let mut state = self.state.write();
        if state.fallback_chain != chain {
            state.fallback_chain = chain;
            state.changed();
        }
    }

    /// Shifts the glyphs of `family` down by `factor` times the font size, or up when
    /// negative. Only the drawing moves: line heights and layout stay the same.
    ///
    /// egui centers a line's whole box (ascent to descent), so a font whose ascent leaves
    /// much more room above its letters than its descent leaves below draws them low
    /// next to icons and other fonts. Noto Sans CJK is one: about `-0.07` centers its
    /// capitals. Applies wherever the family's faces are drawn, fallbacks included.
    /// `0.0` removes the shift.
    pub fn set_y_offset_factor(&self, family: &str, factor: f32) {
        let key = FamilyKey::new(family);
        if key.0.is_empty() {
            return;
        }
        let mut state = self.state.write();
        let old = state.y_offsets.get(&key).copied().unwrap_or(0.0);
        if old == factor {
            return;
        }
        if factor == 0.0 {
            state.y_offsets.remove(&key);
        } else {
            state.y_offsets.insert(key, factor);
        }
        state.changed();
    }

    fn font_key(&self, family: &FamilyKey, weight: FontWeight, italic: bool) -> String {
        format!(
            "egui_component/{}/{}/{}_{}",
            self.id,
            family.0,
            weight.numeric(),
            if italic { "italic" } else { "normal" }
        )
    }

    /// The font data key of one weight a registered face draws. A static face's key is
    /// its slot's; a variable face's instances add the weight they draw, so they never
    /// collide with a static face of that weight.
    fn data_key(&self, family: &FamilyKey, face: &FontFace, weight: FontWeight) -> String {
        let key = self.font_key(family, face.weight, face.italic);
        match face.weights {
            None => key,
            Some(_) => format!("{key}@{}", weight.numeric()),
        }
    }

    /// The face and weight closest to `weight`: nearest weight first, then the requested
    /// style, then a static face over a variable instance of the same weight.
    fn closest(
        faces: &[RegisteredFace],
        weight: FontWeight,
        italic: bool,
    ) -> Option<(&RegisteredFace, FontWeight)> {
        faces
            .iter()
            .flat_map(|f| f.instances.iter().map(move |(w, _)| (f, *w)))
            .min_by_key(|(f, w)| {
                (
                    w.numeric().abs_diff(weight.numeric()),
                    f.face.italic != italic,
                    f.face.weights.is_some(),
                )
            })
    }

    fn build_definitions(&self, state: &FontState) -> egui::FontDefinitions {
        let mut definitions = state.base.clone();
        // egui compares against active definitions, not an already queued update.
        // A revision stamp makes A -> B -> A within one pass replace the pending B
        // too. The reserved, unused family carries no font bytes or glyphs.
        definitions.families.insert(
            egui::FontFamily::Name(
                format!("egui_component/{}/revision/{}", self.id, state.revision).into(),
            ),
            Vec::new(),
        );
        for (family, faces) in &state.families {
            let y_offset = state.y_offsets.get(family).copied();
            for registered in faces {
                for (weight, data) in &registered.instances {
                    let data = match y_offset {
                        // A shifted copy shares the font's bytes.
                        Some(factor) => {
                            let mut shifted = (**data).clone();
                            shifted.tweak.y_offset_factor += factor;
                            Arc::new(shifted)
                        }
                        None => data.clone(),
                    };
                    definitions
                        .font_data
                        .insert(self.data_key(family, &registered.face, *weight), data);
                }
            }
        }
        let mut families: Vec<_> = state.families.keys().cloned().collect();
        let default = FamilyKey::new(DEFAULT_FONT_FAMILY_ALIAS);
        if !families.contains(&default) {
            families.push(default.clone());
        }
        for family in families {
            for weight in FontWeight::ALL {
                for italic in [false, true] {
                    let mut chain = Vec::new();
                    for fallback in std::iter::once(&family).chain(&state.fallback_chain) {
                        if let Some((face, drawn)) = state
                            .families
                            .get(fallback)
                            .and_then(|faces| Self::closest(faces, weight, italic))
                        {
                            let key = self.data_key(fallback, &face.face, drawn);
                            if !chain.contains(&key) {
                                chain.push(key);
                            }
                        }
                    }
                    if let Some(base) = state.base.families.get(&egui::FontFamily::Proportional) {
                        for key in base {
                            if !chain.contains(key) {
                                chain.push(key.clone());
                            }
                        }
                    }
                    definitions.families.insert(
                        egui::FontFamily::Name(self.font_key(&family, weight, italic).into()),
                        chain,
                    );
                }
            }
        }
        // Code keeps the app's monospace fonts first; managed fonts only fill in the
        // glyphs they lack, such as CJK text in a comment.
        if let Some(monospace) = definitions.families.get(&egui::FontFamily::Monospace) {
            let mut chain = monospace.clone();
            for fallback in std::iter::once(&default).chain(&state.fallback_chain) {
                if let Some((face, drawn)) = state
                    .families
                    .get(fallback)
                    .and_then(|faces| Self::closest(faces, FontWeight::Regular, false))
                {
                    let key = self.data_key(fallback, &face.face, drawn);
                    if !chain.contains(&key) {
                        chain.push(key);
                    }
                }
            }
            definitions
                .families
                .insert(egui::FontFamily::Monospace, chain);
        }
        definitions
    }

    fn snapshot(&self) -> Arc<FontSnapshot> {
        if let Some(snapshot) = &self.state.read().snapshot {
            return snapshot.clone();
        }
        let mut state = self.state.write();
        if let Some(snapshot) = &state.snapshot {
            return snapshot.clone();
        }
        let snapshot = Arc::new(FontSnapshot {
            revision: state.revision,
            definitions: self.build_definitions(&state),
        });
        state.snapshot = Some(snapshot.clone());
        snapshot
    }

    /// Submit changed fonts once per context/version. Safe to call every frame.
    /// Returns true when a new catalog was submitted. Family queries use the
    /// definitions currently active in this context.
    pub fn apply(&self, ctx: &egui::Context) -> bool {
        let snapshot = self.snapshot();
        let submitted = SubmittedFonts {
            manager_id: self.id,
            revision: snapshot.revision,
        };
        let id = egui::Id::unique("egui_component/font_catalog");
        if ctx.data(|data| data.get_temp::<SubmittedFonts>(id)) == Some(submitted) {
            return false;
        }
        ctx.set_fonts(snapshot.definitions.clone());
        ctx.data_mut(|data| data.insert_temp(id, submitted));
        ctx.request_repaint();
        true
    }

    /// Resolve a family against this context's active fonts. Call during an egui pass.
    /// Falls back to the default family, then to egui's proportional font.
    pub fn get_egui_font_family(
        &self,
        ctx: &egui::Context,
        family: &str,
        weight: FontWeight,
        italic: bool,
    ) -> egui::FontFamily {
        let requested = egui::FontFamily::Name(
            self.font_key(&FamilyKey::new(family), weight, italic)
                .into(),
        );
        let default = egui::FontFamily::Name(
            self.font_key(&FamilyKey::new(DEFAULT_FONT_FAMILY_ALIAS), weight, italic)
                .into(),
        );
        ctx.fonts(|fonts| {
            let families = &fonts.definitions().families;
            if families.contains_key(&requested) {
                requested
            } else if families.contains_key(&default) {
                default
            } else {
                egui::FontFamily::Proportional
            }
        })
    }

    pub fn default_egui_font_family(&self, ctx: &egui::Context) -> egui::FontFamily {
        self.get_egui_font_family(ctx, DEFAULT_FONT_FAMILY_ALIAS, FontWeight::Regular, false)
    }

    pub fn find_closest_weight(faces: &[FontFace], target: FontWeight) -> Option<&FontFace> {
        faces.iter().min_by_key(|f| {
            let nearest = f
                .drawn_weights()
                .map(|w| w.numeric().abs_diff(target.numeric()))
                .min();
            (nearest, f.italic)
        })
    }
}
