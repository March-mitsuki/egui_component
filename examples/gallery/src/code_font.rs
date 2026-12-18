//! Monoplex CJK, the gallery's font for code: IBM Plex Mono with Hangul, kana and
//! Han characters that keep to its columns. The gallery downloads its Regular face
//! once, puts it first in egui's monospace family and keeps egui's own monospace fonts
//! after it.
//!
//! Source: <https://github.com/y-kim/monoplex>, release `monoplex-cjk-1.3.0`, by Kim
//! Yangsu, from IBM Plex. SIL Open Font License 1.1, with the Reserved Font Names
//! "Monoplex" and "Plex". The file is served unmodified from
//! <https://github.com/March-mitsuki/font-cloud> (`monoplex-cjk/`, with its license).
//!
//! Its Han characters default to Korean forms, and egui shapes text with no language
//! and no OpenType features, so `locl` and the font's `cv02` (Simplified Chinese) and
//! `cv03` (Japanese) never apply. Both are one-to-one substitutions, so the gallery
//! applies the one for the UI's language itself: in memory, it points the font's
//! character map at the substituted glyphs, as Noto Sans CJK's regional faces do. The
//! glyphs are unchanged, so every width stays on the font's columns.
use crate::i18n::Locale;
use eframe::egui;
use egui_component::consts::FONT_MANAGER;
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

/// Pinned to a commit: the file behind it never changes.
const FONT_URL: &str = "https://raw.githubusercontent.com/March-mitsuki/font-cloud/d046064bfbef9eb192a946b5051162587689828f/monoplex-cjk/MonoplexCJK-Regular.ttf";
const FONT_NAME: &str = "Monoplex CJK";
const MAX_BYTES: usize = 32 * 1024 * 1024;

/// Han forms the font can draw besides its default Korean ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HanForms {
    SimplifiedChinese,
    Japanese,
}

impl HanForms {
    fn for_locale(locale: Locale) -> Self {
        // As Noto Sans CJK: Japanese forms in Japanese, Simplified Chinese otherwise.
        match locale {
            Locale::Ja => Self::Japanese,
            Locale::Zh | Locale::En => Self::SimplifiedChinese,
        }
    }

    fn feature(self) -> &'static [u8; 4] {
        match self {
            Self::SimplifiedChinese => b"cv02",
            Self::Japanese => b"cv03",
        }
    }
}

struct CodeFont {
    /// The font as downloaded.
    data: Option<Arc<Vec<u8>>>,
    installed: Option<HanForms>,
    wanted: HanForms,
}

static CODE_FONT: Mutex<CodeFont> = Mutex::new(CodeFont {
    data: None,
    installed: None,
    wanted: HanForms::SimplifiedChinese,
});

impl CodeFont {
    fn install(&mut self) {
        let Some(data) = &self.data else {
            return;
        };
        if self.installed == Some(self.wanted) {
            return;
        }
        let font = with_feature(data, self.wanted.feature()).unwrap_or_else(|| {
            tracing::warn!(
                "{FONT_NAME} has no {:?}; drawing its default forms",
                self.wanted
            );
            data.to_vec()
        });
        FONT_MANAGER.set_base_fonts(monospace_first(font));
        self.installed = Some(self.wanted);
    }
}

/// egui's fonts with `font` first in the monospace family.
fn monospace_first(font: Vec<u8>) -> egui::FontDefinitions {
    let mut definitions = egui::FontDefinitions::default();
    definitions
        .font_data
        .insert(FONT_NAME.into(), Arc::new(egui::FontData::from_owned(font)));
    definitions
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .insert(0, FONT_NAME.into());
    definitions
}

/// Uses the Han forms of the UI's language. Cheap; call every frame.
pub fn use_locale(locale: Locale) {
    let mut font = CODE_FONT.lock().unwrap();
    font.wanted = HanForms::for_locale(locale);
    font.install();
}

/// Downloads the font in the background. Until it arrives, code uses egui's own
/// monospace font.
pub fn start(ctx: &egui::Context) {
    let ctx = ctx.clone();
    ehttp::fetch(ehttp::Request::get(FONT_URL), move |result| {
        let bytes = match result {
            Ok(response) if !response.ok => Err(format!("HTTP {}", response.status)),
            Ok(response) if response.bytes.len() > MAX_BYTES => Err("too large".into()),
            Ok(response) => Ok(response.bytes),
            Err(error) => Err(error),
        };
        match bytes {
            Ok(bytes) => {
                let mut font = CODE_FONT.lock().unwrap();
                font.data = Some(Arc::new(bytes));
                font.installed = None;
                font.install();
                ctx.request_repaint();
            }
            Err(error) => tracing::warn!("Cannot download {FONT_NAME}: {error}"),
        }
    });
}

/// `font` with its character map pointing at the glyphs that `feature`, a set of
/// one-to-one substitutions in its GSUB table, substitutes. `None` if the font cannot
/// be read or has no such feature.
fn with_feature(font: &[u8], feature: &[u8; 4]) -> Option<Vec<u8>> {
    let face = ttf_parser::Face::parse(font, 0).ok()?;
    let gsub = face.tables().gsub?;
    let feature = gsub.features.find(ttf_parser::Tag::from_bytes(feature))?;
    let mut singles = vec![];
    for index in feature.lookup_indices {
        let lookup = gsub.lookups.get(index)?;
        for i in 0..lookup.subtables.len() {
            use ttf_parser::gsub::SubstitutionSubtable;
            if let Some(SubstitutionSubtable::Single(single)) = lookup.subtables.get(i) {
                singles.push(single);
            }
        }
    }
    let substitute = |glyph: ttf_parser::GlyphId| {
        singles.iter().find_map(|single| match single {
            ttf_parser::gsub::SingleSubstitution::Format1 { coverage, delta } => coverage
                .get(glyph)
                .map(|_| ttf_parser::GlyphId(glyph.0.wrapping_add_signed(*delta))),
            ttf_parser::gsub::SingleSubstitution::Format2 {
                coverage,
                substitutes,
            } => coverage.get(glyph).and_then(|i| substitutes.get(i)),
        })
    };
    let mut map = character_map(&face)?;
    for glyph in map.values_mut() {
        if let Some(new) = substitute(ttf_parser::GlyphId(*glyph)) {
            *glyph = new.0;
        }
    }
    replace_cmap(font, &map)
}

/// Every Unicode character the font maps, with its glyph.
fn character_map(face: &ttf_parser::Face) -> Option<BTreeMap<u32, u16>> {
    let mut map = BTreeMap::new();
    for subtable in face.tables().cmap?.subtables {
        if !subtable.is_unicode() {
            continue;
        }
        subtable.codepoints(|c| {
            if let Some(glyph) = subtable.glyph_index(c) {
                map.entry(c).or_insert(glyph.0);
            }
        });
    }
    (!map.is_empty()).then_some(map)
}

/// `font` with a new character map: one format 12 subtable for `map` (Windows, full
/// Unicode), appended to the file, with the table directory pointing at it. The old
/// table stays in the file, unused.
fn replace_cmap(font: &[u8], map: &BTreeMap<u32, u16>) -> Option<Vec<u8>> {
    let groups = runs(map);
    let mut table = vec![];
    let push16 = |t: &mut Vec<u8>, v: u16| t.extend_from_slice(&v.to_be_bytes());
    let push32 = |t: &mut Vec<u8>, v: u32| t.extend_from_slice(&v.to_be_bytes());
    push16(&mut table, 0); // version
    push16(&mut table, 1); // one subtable
    push16(&mut table, 3); // Windows
    push16(&mut table, 10); // full Unicode
    push32(&mut table, 12); // offset of the subtable
    push16(&mut table, 12); // format
    push16(&mut table, 0);
    push32(&mut table, u32::try_from(16 + 12 * groups.len()).ok()?);
    push32(&mut table, 0); // language
    push32(&mut table, u32::try_from(groups.len()).ok()?);
    for (start, end, glyph) in groups {
        push32(&mut table, start);
        push32(&mut table, end);
        push32(&mut table, glyph);
    }

    let mut out = font.to_vec();
    while !out.len().is_multiple_of(4) {
        out.push(0);
    }
    let offset = u32::try_from(out.len()).ok()?;
    let length = u32::try_from(table.len()).ok()?;
    let checksum = table
        .chunks(4)
        .map(|chunk| {
            let mut word = [0; 4];
            word[..chunk.len()].copy_from_slice(chunk);
            u32::from_be_bytes(word)
        })
        .fold(0u32, u32::wrapping_add);
    out.extend_from_slice(&table);
    while !out.len().is_multiple_of(4) {
        out.push(0);
    }
    let tables = usize::from(u16::from_be_bytes([*font.get(4)?, *font.get(5)?]));
    let record = (0..tables)
        .map(|i| 12 + 16 * i)
        .find(|&record| font.get(record..record + 4) == Some(b"cmap".as_slice()))?;
    out[record + 4..record + 8].copy_from_slice(&checksum.to_be_bytes());
    out[record + 8..record + 12].copy_from_slice(&offset.to_be_bytes());
    out[record + 12..record + 16].copy_from_slice(&length.to_be_bytes());
    Some(out)
}

/// `map` as runs of consecutive characters with consecutive glyphs: (first character,
/// last character, glyph of the first).
fn runs(map: &BTreeMap<u32, u16>) -> Vec<(u32, u32, u32)> {
    let mut runs: Vec<(u32, u32, u32)> = vec![];
    for (&c, &glyph) in map {
        let glyph = u32::from(glyph);
        match runs.last_mut() {
            Some((first, last, first_glyph))
                if c == *last + 1 && glyph == *first_glyph + (c - *first) =>
            {
                *last = c;
            }
            _ => runs.push((c, c, glyph)),
        }
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hack() -> Vec<u8> {
        let definitions = egui::FontDefinitions::default();
        (*definitions.font_data["Hack"].font).as_ref().to_vec()
    }

    #[test]
    fn a_new_character_map_points_characters_at_other_glyphs() {
        let font = hack();
        let face = ttf_parser::Face::parse(&font, 0).unwrap();
        let mut map = character_map(&face).unwrap();
        let b = face.glyph_index('b').unwrap();
        let a = face.glyph_index('a').unwrap();
        map.insert('a'.into(), b.0);

        let changed = replace_cmap(&font, &map).unwrap();
        let changed = ttf_parser::Face::parse(&changed, 0).unwrap();
        assert_eq!(changed.glyph_index('a'), Some(b));
        assert_ne!(changed.glyph_index('a'), Some(a));
        assert_eq!(changed.glyph_index('b'), Some(b));
        assert_eq!(changed.glyph_index('字'), face.glyph_index('字'));
        assert_eq!(character_map(&changed).unwrap(), map);
    }

    #[test]
    fn a_font_without_the_feature_is_left_alone() {
        assert_eq!(with_feature(&hack(), b"cv02"), None);
        assert_eq!(with_feature(b"not a font", b"cv02"), None);
    }

    #[test]
    fn runs_join_consecutive_characters_with_consecutive_glyphs() {
        let map = BTreeMap::from([(0x41, 10), (0x42, 11), (0x43, 13), (0x45, 14)]);
        assert_eq!(
            runs(&map),
            [(0x41, 0x42, 10), (0x43, 0x43, 13), (0x45, 0x45, 14)]
        );
    }

    /// Needs the font: `MONOPLEX_CJK=path/to/MonoplexCJK-Regular.ttf cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn monoplex_draws_simplified_chinese_and_japanese_han() {
        let font = std::fs::read(std::env::var("MONOPLEX_CJK").unwrap()).unwrap();
        let korean = ttf_parser::Face::parse(&font, 0).unwrap();
        for forms in [HanForms::SimplifiedChinese, HanForms::Japanese] {
            let changed = with_feature(&font, forms.feature()).unwrap();
            let changed = ttf_parser::Face::parse(&changed, 0).unwrap();
            assert_eq!(changed.glyph_index('a'), korean.glyph_index('a'));
            let han = ('\u{4e00}'..='\u{9fff}')
                .filter(|&c| changed.glyph_index(c) != korean.glyph_index(c))
                .count();
            println!("{forms:?}: {han} Han characters change");
            assert!(han > 0);
        }
    }
}
