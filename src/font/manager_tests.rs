use super::*;

fn bytes(name: &str) -> Blob {
    egui::FontDefinitions::default().font_data[name]
        .font
        .clone()
}

fn blob(data: &'static [u8]) -> Blob {
    Arc::new(data)
}

fn same(a: &Blob, b: &Blob) -> bool {
    (**a).as_ref() == (**b).as_ref()
}

fn finish(ctx: &egui::Context) {
    ctx.end_pass().textures_delta.clear();
}

fn layout_text(ctx: &egui::Context) {
    ctx.fonts_mut(|fonts| {
        fonts.layout_no_wrap("test".into(), egui::FontId::default(), egui::Color32::WHITE);
    });
}

#[test]
fn latest_update_wins_when_reverting_to_active_fonts_in_the_same_pass() {
    let manager = FontManager::new();
    let ctx = egui::Context::default();
    let regular = bytes("Hack");
    manager
        .replace_family("main", &[(regular.clone(), 0)])
        .unwrap();
    manager.apply(&ctx);
    ctx.begin_pass(Default::default());
    layout_text(&ctx);
    manager
        .replace_family("main", &[(bytes("Ubuntu-Light"), 0)])
        .unwrap();
    assert!(manager.apply(&ctx));
    manager
        .replace_family("main", &[(regular.clone(), 0)])
        .unwrap();
    assert!(manager.apply(&ctx));
    finish(&ctx);
    ctx.begin_pass(Default::default());
    let family = manager.get_egui_font_family(&ctx, "main", FontWeight::Regular, false);
    ctx.fonts(|fonts| {
        let definitions = fonts.definitions();
        let primary = &definitions.families[&family][0];
        assert!(same(&definitions.font_data[primary].font, &regular));
    });
    assert!(!manager.apply(&ctx));
    finish(&ctx);
}

fn has_chinese(manager: &FontManager, ctx: &egui::Context) -> bool {
    let family = manager.get_egui_font_family(ctx, "main", FontWeight::Bold, false);
    ctx.fonts_mut(|fonts| fonts.has_glyph(&egui::FontId::new(16.0, family), '中'))
}

#[test]
fn replaces_faces_without_duplicates_and_skips_unchanged_updates() {
    let manager = FontManager::new();
    let ctx = egui::Context::default();
    let regular = bytes("Hack");
    manager.load_from_bytes("UI", regular.clone(), 0).unwrap();
    assert!(manager.apply(&ctx));
    let original = manager.snapshot();
    manager.load_from_bytes(" ui ", regular.clone(), 0).unwrap();
    assert!(!manager.apply(&ctx));
    assert!(Arc::ptr_eq(&original, &manager.snapshot()));

    manager
        .load_from_bytes("ui", bytes("Ubuntu-Light"), 0)
        .unwrap();
    let replacement = bytes("egui-icons");
    manager
        .load_from_bytes("ui", replacement.clone(), 0)
        .unwrap();
    let state = manager.state.read();
    let faces = &state.families[&FamilyKey::new("ui")];
    assert_eq!(faces.len(), 2); // Light and Regular, with Regular replaced.
    assert_eq!(faces[1].face.weight, FontWeight::Regular);
    assert!(Arc::ptr_eq(&faces[1].face.data, &replacement));
    drop(state);
    assert!(manager.apply(&ctx));
    let updated = manager.snapshot();
    let key = manager.font_key(&FamilyKey::new("ui"), FontWeight::Regular, false);
    assert!(!Arc::ptr_eq(
        &original.definitions.font_data[&key],
        &updated.definitions.font_data[&key]
    ));
}

#[test]
fn batch_replacement_validates_every_face_before_committing() {
    let manager = FontManager::new();
    let ctx = egui::Context::default();
    let regular = bytes("Hack");
    let light = bytes("Ubuntu-Light");
    manager.load_from_bytes("ui", regular.clone(), 0).unwrap();
    manager.apply(&ctx);
    assert!(
        manager
            .replace_family("ui", &[(light.clone(), 0), (blob(b"invalid"), 0)])
            .is_err()
    );
    assert!(
        manager
            .replace_family("ui", &[(regular.clone(), 0), (regular.clone(), 0)])
            .is_err()
    );
    assert!(manager.replace_family("ui", &[]).is_err());
    assert!(
        manager
            .load_from_bytes("ui", regular.clone(), usize::MAX)
            .is_err()
    );
    assert!(manager.load_from_bytes("  ", regular.clone(), 0).is_err());
    assert!(!manager.apply(&ctx));
    assert!(same(
        &manager.state.read().families[&FamilyKey::new("ui")][0]
            .face
            .data,
        &regular
    ));

    manager.replace_family("ui", &[(light.clone(), 0)]).unwrap();
    assert!(manager.apply(&ctx));
    assert_eq!(
        manager.state.read().families[&FamilyKey::new("ui")].len(),
        1
    );
    assert_eq!(
        manager.state.read().families[&FamilyKey::new("ui")][0]
            .face
            .weight,
        FontWeight::Light
    );
}

#[test]
fn contexts_activate_independently_and_queries_never_return_pending_names() {
    let manager = FontManager::new();
    let first = egui::Context::default();
    let second = egui::Context::default();
    manager.load_from_bytes("custom", bytes("Hack"), 0).unwrap();

    first.begin_pass(Default::default());
    layout_text(&first);
    assert!(manager.apply(&first));
    assert!(!manager.apply(&first));
    assert_eq!(
        manager.get_egui_font_family(&first, "custom", FontWeight::Regular, false),
        egui::FontFamily::Proportional
    );
    finish(&first);
    first.begin_pass(Default::default());
    let family = manager.get_egui_font_family(&first, "custom", FontWeight::Regular, false);
    assert_ne!(family, egui::FontFamily::Proportional);

    second.begin_pass(Default::default());
    assert_eq!(
        manager.get_egui_font_family(&second, "custom", FontWeight::Regular, false),
        egui::FontFamily::Proportional
    );
    assert!(manager.apply(&second));
    finish(&second);
    second.begin_pass(Default::default());
    assert_eq!(
        manager.get_egui_font_family(&second, "custom", FontWeight::Regular, false),
        family
    );

    layout_text(&first);
    assert!(manager.remove_family("custom"));
    assert!(manager.apply(&first));
    // First still has the old active snapshot, despite queuing its removal.
    assert_eq!(
        manager.get_egui_font_family(&first, "custom", FontWeight::Regular, false),
        family
    );
    finish(&first);
    first.begin_pass(Default::default());
    assert_ne!(
        manager.get_egui_font_family(&first, "custom", FontWeight::Regular, false),
        family
    );
    assert_eq!(
        manager.get_egui_font_family(&second, "custom", FontWeight::Regular, false),
        family
    );
    assert!(manager.apply(&second));
    finish(&second);
    second.begin_pass(Default::default());
    assert_ne!(
        manager.get_egui_font_family(&second, "custom", FontWeight::Regular, false),
        family
    );
    finish(&first);
    finish(&second);
}

#[test]
fn late_fallback_load_and_removal_change_actual_glyph_availability() {
    let manager = FontManager::new();
    let ctx = egui::Context::default();
    manager.load_from_bytes("main", bytes("Hack"), 0).unwrap();
    manager.set_fallback_chain(&["cjk", "CJK", "missing"]);
    manager.apply(&ctx);
    ctx.begin_pass(Default::default());
    assert!(!has_chinese(&manager, &ctx));
    // Face 0 lacks Chinese; face 1 has it. Keep nonzero TTC selection covered
    // without shipping the full gallery font in the crate.
    let fixture = include_bytes!("../../examples/assets/font-fixtures/GalleryCJK-Test.ttc");
    assert!(
        ttf_parser::Face::parse(fixture, 0)
            .unwrap()
            .glyph_index('中')
            .is_none()
    );
    assert!(
        ttf_parser::Face::parse(fixture, 1)
            .unwrap()
            .glyph_index('中')
            .is_some()
    );
    layout_text(&ctx);
    manager.load_from_bytes("cjk", blob(fixture), 1).unwrap();
    assert!(manager.apply(&ctx));
    assert!(!has_chinese(&manager, &ctx));
    finish(&ctx);
    ctx.begin_pass(Default::default());
    assert!(has_chinese(&manager, &ctx));
    let family = manager.get_egui_font_family(&ctx, "main", FontWeight::Bold, false);
    ctx.fonts(|fonts| {
        let definitions = fonts.definitions();
        let chain = &definitions.families[&family];
        assert_eq!(
            chain[0],
            manager.font_key(&FamilyKey::new("main"), FontWeight::Regular, false)
        );
        // The variable face draws the requested Bold itself.
        let cjk = format!(
            "{}@700",
            manager.font_key(&FamilyKey::new("cjk"), FontWeight::Thin, false)
        );
        assert_eq!(chain[1], cjk);
        assert_eq!(chain.iter().filter(|key| **key == cjk).count(), 1);
        assert_eq!(definitions.font_data[&cjk].index, 1);
    });
    manager.set_fallback_chain(&[]);
    manager.apply(&ctx);
    finish(&ctx);
    ctx.begin_pass(Default::default());
    assert!(!has_chinese(&manager, &ctx));
    manager.set_fallback_chain(&["cjk"]);
    manager.apply(&ctx);
    finish(&ctx);
    ctx.begin_pass(Default::default());
    assert!(has_chinese(&manager, &ctx));
    // A variable face keeps the slot of the weight it declares, Thin for Noto Sans CJK VF.
    assert!(manager.remove_face("cjk", FontWeight::Thin, false));
    assert!(!manager.remove_face("cjk", FontWeight::Thin, false));
    manager.apply(&ctx);
    finish(&ctx);
    ctx.begin_pass(Default::default());
    assert!(!has_chinese(&manager, &ctx));
    finish(&ctx);
}

#[test]
fn regular_and_italic_faces_have_distinct_slots() {
    let regular = bytes("Hack");
    let mut italic = (*regular).as_ref().to_vec();
    let parsed = ttf_parser::Face::parse(&italic, 0).unwrap();
    let os2 = parsed
        .raw_face()
        .table(ttf_parser::Tag::from_bytes(b"OS/2"))
        .unwrap();
    let selection_offset = os2.as_ptr() as usize - italic.as_ptr() as usize + 62;
    let selection = u16::from_be_bytes([italic[selection_offset], italic[selection_offset + 1]]);
    italic[selection_offset..selection_offset + 2]
        .copy_from_slice(&((selection | 1) & !64).to_be_bytes());
    let italic: Blob = Arc::new(italic);
    let manager = FontManager::new();
    manager
        .replace_family("ui", &[(regular.clone(), 0), (italic.clone(), 0)])
        .unwrap();
    let snapshot = manager.snapshot();
    let normal_key = manager.font_key(&FamilyKey::new("ui"), FontWeight::Regular, false);
    let italic_key = manager.font_key(&FamilyKey::new("ui"), FontWeight::Regular, true);
    assert!(snapshot.definitions.font_data.contains_key(&normal_key));
    assert!(snapshot.definitions.font_data.contains_key(&italic_key));
    assert_eq!(
        snapshot.definitions.families[&egui::FontFamily::Name(italic_key.clone().into())][0],
        italic_key
    );
    assert!(manager.remove_face("ui", FontWeight::Regular, true));
    assert_eq!(
        manager.state.read().families[&FamilyKey::new("ui")].len(),
        1
    );
}

#[test]
fn preserves_base_families_and_shares_unchanged_font_data_between_revisions() {
    let mut base = egui::FontDefinitions::default();
    base.families.insert(
        egui::FontFamily::Name("app-custom".into()),
        vec!["Hack".into()],
    );
    let manager = FontManager::with_base_fonts(base.clone());
    manager.load_from_bytes("main", bytes("Hack"), 0).unwrap();
    let before = manager.snapshot();
    let key = manager.font_key(&FamilyKey::new("main"), FontWeight::Regular, false);
    manager.set_fallback_chain(&["future-font"]);
    let after = manager.snapshot();
    assert!(Arc::ptr_eq(
        &before.definitions.font_data[&key],
        &after.definitions.font_data[&key]
    ));
    for (family, fonts) in &base.families {
        let chain = &after.definitions.families[family];
        if *family == egui::FontFamily::Monospace {
            // Managed fonts follow the app's monospace fonts, which keep their order.
            assert_eq!(&chain[..fonts.len()], fonts.as_slice());
        } else {
            assert_eq!(chain, fonts);
        }
    }
    let ctx = egui::Context::default();
    manager.apply(&ctx);
    manager.set_base_fonts(base.clone());
    assert!(!manager.apply(&ctx));
    base.families
        .get_mut(&egui::FontFamily::Proportional)
        .unwrap()
        .insert(0, "Hack".into());
    manager.set_base_fonts(base);
    assert!(manager.apply(&ctx));
}

const FIXTURE: &[u8] = include_bytes!("../../examples/assets/font-fixtures/GalleryCJK-Test.ttc");

fn width(manager: &FontManager, ctx: &egui::Context, family: &str, weight: FontWeight) -> f32 {
    let family = manager.get_egui_font_family(ctx, family, weight, false);
    ctx.fonts_mut(|fonts| {
        fonts
            .layout_no_wrap(
                "AAAAAAAA".into(),
                egui::FontId::new(32.0, family),
                egui::Color32::WHITE,
            )
            .size()
            .x
    })
}

#[test]
fn variable_faces_draw_every_weight_on_their_axis() {
    let manager = FontManager::new();
    manager.load_from_bytes("vf", blob(FIXTURE), 0).unwrap();
    let state = manager.state.read();
    let face = &state.families[&FamilyKey::new("vf")][0];
    assert_eq!(face.face.weight, FontWeight::Thin);
    assert_eq!(
        face.face.weights,
        Some((FontWeight::Thin, FontWeight::Black))
    );
    assert_eq!(face.instances.len(), FontWeight::ALL.len());
    for (weight, data) in &face.instances {
        let wght = data
            .tweak
            .coords
            .as_ref()
            .iter()
            .find(|(tag, _)| *tag == egui::epaint::text::Tag::new(b"wght"))
            .map(|(_, value)| *value);
        assert_eq!(wght, Some(f32::from(weight.numeric())));
        assert!(Arc::ptr_eq(&data.font, &face.face.data));
    }
    drop(state);

    let ctx = egui::Context::default();
    manager.apply(&ctx);
    ctx.begin_pass(Default::default());
    // egui really applies the coordinates: bolder `A`s are wider.
    let thin = width(&manager, &ctx, "vf", FontWeight::Thin);
    let regular = width(&manager, &ctx, "vf", FontWeight::Regular);
    let bold = width(&manager, &ctx, "vf", FontWeight::Bold);
    assert!(thin < regular && regular < bold, "{thin} {regular} {bold}");
    finish(&ctx);
}

#[test]
fn static_faces_win_over_variable_instances_of_the_same_weight() {
    let manager = FontManager::new();
    let hack = bytes("Hack");
    manager
        .replace_family("ui", &[(blob(FIXTURE), 0), (hack.clone(), 0)])
        .unwrap();
    let snapshot = manager.snapshot();
    let family = |weight| {
        let name = manager.font_key(&FamilyKey::new("ui"), weight, false);
        snapshot.definitions.families[&egui::FontFamily::Name(name.into())][0].clone()
    };
    let regular = family(FontWeight::Regular);
    assert_eq!(
        regular,
        manager.font_key(&FamilyKey::new("ui"), FontWeight::Regular, false)
    );
    assert!(Arc::ptr_eq(
        &snapshot.definitions.font_data[&regular].font,
        &hack
    ));
    assert!(family(FontWeight::Bold).ends_with("@700"));
}

#[test]
fn faces_of_one_collection_share_its_bytes() {
    let data = blob(FIXTURE);
    let manager = FontManager::new();
    manager.load_from_bytes("latin", data.clone(), 0).unwrap();
    manager.load_from_bytes("cjk", data.clone(), 1).unwrap();
    let snapshot = manager.snapshot();
    let mine: Vec<_> = snapshot
        .definitions
        .font_data
        .iter()
        .filter(|(key, _)| key.starts_with("egui_component/"))
        .collect();
    assert_eq!(mine.len(), 2 * FontWeight::ALL.len());
    assert!(mine.iter().all(|(_, d)| Arc::ptr_eq(&d.font, &data)));
    let indexes: std::collections::BTreeSet<_> = mine.iter().map(|(_, d)| d.index).collect();
    assert_eq!(indexes, [0, 1].into());
}

#[test]
fn monospace_falls_back_to_managed_fonts_after_the_apps_own() {
    let manager = FontManager::new();
    manager.set_fallback_chain(&["cjk"]);
    manager.load_from_bytes("cjk", blob(FIXTURE), 1).unwrap();
    let snapshot = manager.snapshot();
    let chain = &snapshot.definitions.families[&egui::FontFamily::Monospace];
    let base = &egui::FontDefinitions::default().families[&egui::FontFamily::Monospace];
    assert_eq!(&chain[..base.len()], base.as_slice());
    let cjk = format!(
        "{}@400",
        manager.font_key(&FamilyKey::new("cjk"), FontWeight::Thin, false)
    );
    assert_eq!(chain[base.len()..], [cjk]);

    let ctx = egui::Context::default();
    manager.apply(&ctx);
    ctx.begin_pass(Default::default());
    assert!(ctx.fonts_mut(|fonts| fonts.has_glyph(&egui::FontId::monospace(14.0), '中')));
    finish(&ctx);
}

#[test]
fn y_offset_shifts_every_face_of_a_family_and_can_be_removed() {
    let manager = FontManager::new();
    manager.load_from_bytes("cjk", blob(FIXTURE), 1).unwrap();
    manager.load_from_bytes("main", bytes("Hack"), 0).unwrap();
    let offsets = |manager: &FontManager| {
        let snapshot = manager.snapshot();
        let mut offsets: Vec<(String, f32)> = snapshot
            .definitions
            .font_data
            .iter()
            .filter(|(key, _)| key.starts_with("egui_component/"))
            .map(|(key, data)| (key.clone(), data.tweak.y_offset_factor))
            .collect();
        offsets.sort_by(|a, b| a.0.cmp(&b.0));
        offsets
    };
    let revision = manager.state.read().revision;
    manager.set_y_offset_factor("CJK", -0.07);
    assert_eq!(manager.state.read().revision, revision + 1);
    manager.set_y_offset_factor("cjk", -0.07);
    assert_eq!(manager.state.read().revision, revision + 1);
    let shifted = offsets(&manager);
    assert!(
        shifted
            .iter()
            .all(|(key, factor)| (key.contains("/cjk/") && *factor == -0.07)
                || (key.contains("/main/") && *factor == 0.0))
    );
    // Each weight of the variable face keeps its own instance.
    let weights = manager.snapshot().definitions.font_data[&format!(
        "{}@700",
        manager.font_key(&FamilyKey::new("cjk"), FontWeight::Thin, false)
    )]
        .tweak
        .coords
        .clone();
    assert!(!weights.as_ref().is_empty());
    manager.set_y_offset_factor("cjk", 0.0);
    assert!(offsets(&manager).iter().all(|(_, factor)| *factor == 0.0));
}
