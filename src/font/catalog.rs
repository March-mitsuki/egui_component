//! The fonts of one `Context`, kept as an egui plugin so they live and die with it.
//!
//! egui's own font table is the only catalog: [`super::add`] puts faces into it, and an
//! app may put its own there with `ctx.set_fonts` or `ctx.add_font`. On top of that table
//! this plugin keeps a few families of its own, one per name, weight and style, each the
//! font asked for followed by the default chain, because egui has no weights and lets a
//! piece of text name only one family. They are rebuilt at the start of a pass whenever
//! something here changes or the app replaced the table; the app's fonts stay as they are.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use egui::{Context, FontData, FontDefinitions, FontFamily};

use super::{FontFace, FontWeight, face};

/// Font data keys of the faces [`super::add`] puts into egui's table.
const DATA_PREFIX: &str = "egui_component/";
/// Families this plugin builds on egui's table.
const FAMILY_PREFIX: &str = "egui_component:";
const CODE_FAMILY: &str = "egui_component:code";

/// A font name as `set_default` and friends match it: trimmed, any case.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) struct Name(String);

impl Name {
    pub(super) fn new(name: &str) -> Self {
        Self(name.trim().to_lowercase())
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

struct Face {
    source: FontFace,
    weight: FontWeight,
    italic: bool,
    variable: bool,
    /// Data keys in egui's table, one per weight drawn.
    instances: Vec<(FontWeight, String)>,
}

struct Family {
    display: String,
    faces: Vec<Face>,
}

/// One drawable font of a name: a weight and style and its data key in egui's table.
struct Slot {
    weight: FontWeight,
    italic: bool,
    variable: bool,
    key: String,
}

#[derive(Default)]
pub(super) struct Catalog {
    /// Families from `add`, in the order they were first added.
    families: Vec<(Name, Family)>,
    default: Option<Vec<Name>>,
    /// Data to put into, or take out of, egui's table at the next sync.
    to_insert: Vec<(String, Arc<FontData>)>,
    to_remove: BTreeSet<String>,
    /// `set_egui_family` calls not yet made on egui's table.
    egui_families: Vec<(FontFamily, Vec<Name>)>,
    /// The data keys each `set_egui_family` put first in an egui family, to replace.
    egui_owned: BTreeMap<FontFamily, Vec<String>>,
    /// Names asked for by `egui_family`, which get families of their own.
    requested: BTreeSet<Name>,
    next_face: u64,
    revision: u64,
    synced: Option<u64>,
}

impl egui::Plugin for Catalog {
    fn debug_name(&self) -> &'static str {
        "egui_component::font"
    }

    fn on_begin_pass(&mut self, ui: &mut egui::Ui) {
        self.sync(ui.ctx());
    }
}

fn family_name(name: Option<&Name>, weight: FontWeight, italic: bool) -> String {
    format!(
        "{FAMILY_PREFIX}{}/{}_{}",
        name.map_or("*", |n| n.0.as_str()),
        weight.numeric(),
        if italic { "italic" } else { "normal" }
    )
}

fn marker(revision: u64) -> FontFamily {
    FontFamily::Name(format!("{FAMILY_PREFIX}revision/{revision}").into())
}

fn ours(family: &FontFamily) -> bool {
    matches!(family, FontFamily::Name(name) if name.starts_with(FAMILY_PREFIX))
}

fn push_unique(list: &mut Vec<String>, key: String) {
    if !list.contains(&key) {
        list.push(key);
    }
}

impl Catalog {
    #[cfg(test)]
    pub(super) fn revision_for_tests(&self) -> u64 {
        self.revision
    }

    pub(super) fn changed(&mut self, ctx: &Context) {
        self.revision += 1;
        ctx.request_repaint();
    }

    fn family_mut(&mut self, name: &Name) -> Option<&mut Family> {
        self.families
            .iter_mut()
            .find(|(n, _)| n == name)
            .map(|(_, f)| f)
    }

    fn insert_face(&mut self, name: &Name, source: FontFace) -> anyhow::Result<Face> {
        let prepared = source.prepare()?;
        let id = self.next_face;
        self.next_face += 1;
        let style = if prepared.italic { "italic" } else { "normal" };
        let base = format!(
            "{DATA_PREFIX}{}/{id}/{}_{style}",
            name.0,
            prepared.weight.numeric()
        );
        let instances = prepared
            .instances
            .into_iter()
            .map(|(weight, data)| {
                let key = if prepared.variable {
                    format!("{base}@{}", weight.numeric())
                } else {
                    base.clone()
                };
                self.to_insert.push((key.clone(), Arc::new(data)));
                (weight, key)
            })
            .collect();
        Ok(Face {
            source,
            weight: prepared.weight,
            italic: prepared.italic,
            variable: prepared.variable,
            instances,
        })
    }

    fn drop_face(&mut self, face: &Face) {
        for (_, key) in &face.instances {
            self.to_insert.retain(|(k, _)| k != key);
            self.to_remove.insert(key.clone());
        }
    }

    /// Adds `source` to `family`, replacing the face of the same weight and style.
    /// Returns whether anything changed.
    pub(super) fn add(&mut self, family: &str, source: FontFace) -> anyhow::Result<bool> {
        let name = Name::new(family);
        anyhow::ensure!(!name.0.is_empty(), "Font family must not be empty");
        if self
            .family_mut(&name)
            .is_some_and(|f| f.faces.iter().any(|face| face.source.same(&source)))
        {
            return Ok(false);
        }
        let face = self.insert_face(&name, source)?;
        if self.family_mut(&name).is_none() {
            self.families.push((
                name.clone(),
                Family {
                    display: family.trim().to_owned(),
                    faces: Vec::new(),
                },
            ));
        }
        let faces = &mut self.family_mut(&name).expect("added").faces;
        let old = faces
            .iter()
            .position(|f| f.weight == face.weight && f.italic == face.italic)
            .map(|i| faces.remove(i));
        faces.push(face);
        faces.sort_by_key(|f| (f.weight, f.italic));
        if let Some(old) = old {
            self.drop_face(&old);
        }
        Ok(true)
    }

    /// Replaces every face of `family` at once; nothing changes if any face fails to read.
    pub(super) fn set_family(
        &mut self,
        family: &str,
        sources: Vec<FontFace>,
    ) -> anyhow::Result<bool> {
        let name = Name::new(family);
        anyhow::ensure!(!name.0.is_empty(), "Font family must not be empty");
        anyhow::ensure!(
            !sources.is_empty(),
            "A font family must contain at least one face"
        );
        if let Some(existing) = self.family_mut(&name)
            && existing.faces.len() == sources.len()
            && sources
                .iter()
                .all(|s| existing.faces.iter().any(|f| f.source.same(s)))
        {
            return Ok(false);
        }
        // Read every face before changing anything.
        for source in &sources {
            source.prepare()?;
        }
        let pending = self.to_insert.len();
        let mut faces = Vec::new();
        for source in sources {
            faces.push(self.insert_face(&name, source)?);
        }
        faces.sort_by_key(|f| (f.weight, f.italic));
        if faces
            .windows(2)
            .any(|p| p[0].weight == p[1].weight && p[0].italic == p[1].italic)
        {
            self.to_insert.truncate(pending);
            anyhow::bail!("Duplicate weight/style in font family");
        }
        let old = match self.family_mut(&name) {
            Some(existing) => std::mem::replace(&mut existing.faces, faces),
            None => {
                self.families.push((
                    name,
                    Family {
                        display: family.trim().to_owned(),
                        faces,
                    },
                ));
                Vec::new()
            }
        };
        for face in &old {
            self.drop_face(face);
        }
        Ok(true)
    }

    pub(super) fn remove(&mut self, family: &str) -> bool {
        let name = Name::new(family);
        let Some(index) = self.families.iter().position(|(n, _)| *n == name) else {
            return false;
        };
        let (_, removed) = self.families.remove(index);
        for face in &removed.faces {
            self.drop_face(face);
        }
        true
    }

    pub(super) fn set_default(&mut self, names: Vec<Name>) -> bool {
        let names = Some(names);
        if self.default == names {
            return false;
        }
        self.default = names;
        true
    }

    pub(super) fn set_egui_family(&mut self, family: FontFamily, names: Vec<Name>) {
        self.egui_families.retain(|(f, _)| *f != family);
        self.egui_families.push((family, names));
    }

    /// Asks for families of `name`'s own; true if it is new.
    pub(super) fn request(&mut self, name: Name) -> bool {
        self.requested.insert(name)
    }

    /// The default chain: as set, or every added family in the order added.
    fn default_chain(&self) -> Vec<Name> {
        let mut chain = Vec::new();
        let names = match &self.default {
            Some(names) => names.clone(),
            None => self.families.iter().map(|(n, _)| n.clone()).collect(),
        };
        for name in names {
            if !name.0.is_empty() && !chain.contains(&name) {
                chain.push(name);
            }
        }
        chain
    }

    /// The fonts `name` draws with in `table`: an added family's faces still there, else
    /// a font the app put in the table under that key.
    fn slots(&self, name: &Name, table: &FontDefinitions) -> Vec<Slot> {
        if let Some((_, family)) = self.families.iter().find(|(n, _)| n == name) {
            return family
                .faces
                .iter()
                .flat_map(|face| {
                    face.instances.iter().map(move |(weight, key)| Slot {
                        weight: *weight,
                        italic: face.italic,
                        variable: face.variable,
                        key: key.clone(),
                    })
                })
                .filter(|slot| table.font_data.contains_key(&slot.key))
                .collect();
        }
        table
            .font_data
            .iter()
            .filter(|(key, _)| !key.starts_with(DATA_PREFIX) && Name::new(key) == *name)
            .map(|(key, data)| {
                let (weight, italic) = face::declared(data);
                Slot {
                    weight,
                    italic,
                    variable: false,
                    key: key.clone(),
                }
            })
            .collect()
    }

    /// The data key closest to `weight`: nearest weight first, then the requested style,
    /// then a static face over a variable instance of the same weight.
    fn closest(slots: &[Slot], weight: FontWeight, italic: bool) -> Option<String> {
        slots
            .iter()
            .min_by_key(|s| {
                (
                    s.weight.numeric().abs_diff(weight.numeric()),
                    s.italic != italic,
                    s.variable,
                )
            })
            .map(|s| s.key.clone())
    }

    /// Brings egui's table up to date, unless it already is.
    fn sync(&mut self, ctx: &Context) {
        let current = marker(self.revision);
        let in_table = ctx.fonts(|f| f.definitions().families.contains_key(&current));
        if self.synced == Some(self.revision) && in_table {
            return;
        }
        let mut table = ctx.fonts(|f| f.definitions().clone());
        self.build(&mut table);
        ctx.set_fonts(table);
        self.synced = Some(self.revision);
    }

    /// Puts pending faces and `set_egui_family` calls into `table` and rebuilds the
    /// families of our own on it. The app's fonts are kept.
    pub(super) fn build(&mut self, table: &mut FontDefinitions) {
        table.families.retain(|family, _| !ours(family));
        for key in std::mem::take(&mut self.to_remove) {
            table.font_data.remove(&key);
            for list in table.families.values_mut() {
                list.retain(|k| *k != key);
            }
        }
        for (key, data) in std::mem::take(&mut self.to_insert) {
            table.font_data.insert(key, data);
        }

        for (family, names) in std::mem::take(&mut self.egui_families) {
            let keys: Vec<String> = names
                .iter()
                .filter_map(|n| Self::closest(&self.slots(n, table), FontWeight::Regular, false))
                .fold(Vec::new(), |mut keys, key| {
                    push_unique(&mut keys, key);
                    keys
                });
            let old = self.egui_owned.remove(&family).unwrap_or_default();
            let list = table.families.entry(family.clone()).or_default();
            list.retain(|k| !old.contains(k) && !keys.contains(k));
            let mut new = keys.clone();
            new.append(list);
            *list = new;
            self.egui_owned.insert(family, keys);
        }

        let chain = self.default_chain();
        let proportional = table
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or_default();
        let mut targets: Vec<Option<Name>> = vec![None];
        let named = self
            .families
            .iter()
            .map(|(n, _)| n)
            .chain(&self.requested)
            .chain(&chain);
        for name in named {
            if !targets.iter().flatten().any(|t| t == name) {
                targets.push(Some(name.clone()));
            }
        }
        let slots: BTreeMap<&Name, Vec<Slot>> = targets
            .iter()
            .flatten()
            .chain(&chain)
            .map(|n| (n, self.slots(n, table)))
            .collect();
        let mut families = Vec::new();
        for target in &targets {
            if let Some(name) = target
                && slots[name].is_empty()
            {
                // Not loaded: `egui_family` draws it with the default chain.
                continue;
            }
            for weight in FontWeight::ALL {
                for italic in [false, true] {
                    let mut keys = Vec::new();
                    for name in target.iter().chain(&chain) {
                        if let Some(key) = Self::closest(&slots[name], weight, italic) {
                            push_unique(&mut keys, key);
                        }
                    }
                    for key in &proportional {
                        push_unique(&mut keys, key.clone());
                    }
                    families.push((
                        FontFamily::Name(family_name(target.as_ref(), weight, italic).into()),
                        keys,
                    ));
                }
            }
        }
        // Code keeps egui's monospace fonts first; the default chain only fills in the
        // characters they lack, such as Chinese in a comment.
        let mut code = table
            .families
            .get(&FontFamily::Monospace)
            .cloned()
            .unwrap_or_default();
        for name in &chain {
            if let Some(key) = Self::closest(&slots[name], FontWeight::Regular, false) {
                push_unique(&mut code, key);
            }
        }
        families.push((FontFamily::Name(CODE_FAMILY.into()), code));
        families.push((marker(self.revision), Vec::new()));
        table.families.extend(families);
    }

    /// Names to offer: added families, then fonts the app put in `table` itself.
    pub(super) fn names(&self, table: &FontDefinitions) -> Vec<String> {
        let mut names: Vec<String> = self
            .families
            .iter()
            .map(|(_, f)| f.display.clone())
            .collect();
        for key in table.font_data.keys() {
            if !key.starts_with(DATA_PREFIX)
                && !self.families.iter().any(|(n, _)| *n == Name::new(key))
            {
                names.push(key.clone());
            }
        }
        names
    }
}

/// The family of ours for `name`, `weight` and `style`, if egui's active table has it.
pub(super) fn built(
    ctx: &Context,
    name: Option<&Name>,
    weight: FontWeight,
    italic: bool,
) -> Option<FontFamily> {
    let family = FontFamily::Name(family_name(name, weight, italic).into());
    ctx.fonts(|f| f.definitions().families.contains_key(&family))
        .then_some(family)
}

pub(super) fn code(ctx: &Context) -> Option<FontFamily> {
    let family = FontFamily::Name(CODE_FAMILY.into());
    ctx.fonts(|f| f.definitions().families.contains_key(&family))
        .then_some(family)
}
