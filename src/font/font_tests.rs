use std::sync::Arc;

use egui::{Context, FontDefinitions, FontFamily, FontId};

use super::*;

/// Face 0 lacks Chinese; face 1 has it. Both are variable, Thin to Black.
const FIXTURE: &[u8] = include_bytes!("../../examples/assets/font-fixtures/GalleryCJK-Test.ttc");

fn egui_font(name: &str) -> Blob {
    FontDefinitions::default().font_data[name].font.clone()
}

/// Runs one pass, giving `f` the context mid-pass, as a component sees it.
fn pass<R>(ctx: &Context, f: impl FnOnce(&Context) -> R) -> R {
    let mut f = Some(f);
    let mut out = None;
    ctx.run_ui(Default::default(), |ui| {
        if let Some(f) = f.take() {
            out = Some(f(ui.ctx()));
        }
    })
    .textures_delta
    .clear();
    out.expect("ran")
}

fn table(ctx: &Context) -> FontDefinitions {
    pass(ctx, |ctx| ctx.fonts(|f| f.definitions().clone()))
}

fn has(ctx: &Context, family: FontFamily, c: char) -> bool {
    ctx.fonts_mut(|f| f.has_glyph(&FontId::new(16.0, family), c))
}

fn width(ctx: &Context, family: FontFamily) -> f32 {
    ctx.fonts_mut(|f| {
        f.layout_no_wrap(
            "AAAAAAAA".into(),
            FontId::new(32.0, family),
            egui::Color32::WHITE,
        )
        .size()
        .x
    })
}

fn revision(ctx: &Context) -> u64 {
    ctx.plugin::<Catalog>().lock().revision_for_tests()
}

fn app_font(name: &str, index: u32) -> FontDefinitions {
    let mut defs = FontDefinitions::default();
    let mut data = egui::FontData::from_static(FIXTURE);
    data.index = index;
    defs.font_data.insert(name.into(), Arc::new(data));
    defs
}

#[test]
fn without_fonts_components_use_egui_proportional() {
    let ctx = Context::default();
    pass(&ctx, |ctx| {
        assert_eq!(
            egui_family(ctx, None, FontWeight::Bold, false),
            FontFamily::Proportional
        );
        assert_eq!(code_family(ctx), FontFamily::Monospace);
    });
}

#[test]
fn an_added_family_is_the_default_and_draws_every_weight_of_a_variable_face() {
    let ctx = Context::default();
    add(&ctx, "vf", FontFace::new(FIXTURE)).unwrap();
    pass(&ctx, |ctx| {
        // egui really applies the coordinates: bolder `A`s are wider.
        let thin = width(ctx, egui_family(ctx, None, FontWeight::Thin, false));
        let regular = width(ctx, egui_family(ctx, None, FontWeight::Regular, false));
        let bold = width(ctx, egui_family(ctx, Some(" VF "), FontWeight::Bold, false));
        assert!(thin < regular && regular < bold, "{thin} {regular} {bold}");
    });
}

#[test]
fn adding_the_same_face_again_changes_nothing() {
    let ctx = Context::default();
    let data = egui_font("Hack");
    add(&ctx, "ui", FontFace::new(data.clone())).unwrap();
    let before = revision(&ctx);
    add(&ctx, " UI ", FontFace::new(data.clone())).unwrap();
    assert_eq!(revision(&ctx), before);
    add(&ctx, "ui", FontFace::new(data).y_offset(0.1)).unwrap();
    assert_eq!(revision(&ctx), before + 1);
}

#[test]
fn bad_data_and_bad_families_change_nothing() {
    let ctx = Context::default();
    assert!(add(&ctx, "ui", FontFace::new(b"not a font")).is_err());
    assert!(add(&ctx, "  ", FontFace::new(FIXTURE)).is_err());
    add(&ctx, "ui", FontFace::new(egui_font("Hack"))).unwrap();
    let before = revision(&ctx);
    assert!(
        set_family(
            &ctx,
            "ui",
            [FontFace::new(FIXTURE), FontFace::new(b"not a font")]
        )
        .is_err()
    );
    // Two faces filed under the same weight and style.
    assert!(
        set_family(
            &ctx,
            "ui",
            [FontFace::new(FIXTURE), FontFace::new(FIXTURE).index(1)]
        )
        .is_err()
    );
    assert_eq!(revision(&ctx), before);
    let table = table(&ctx);
    let ours: Vec<_> = table
        .font_data
        .keys()
        .filter(|k| k.starts_with("egui_component/"))
        .collect();
    assert_eq!(ours.len(), 1, "{ours:?}");
}

#[test]
fn set_default_picks_fonts_the_app_put_in_egui_itself() {
    let ctx = Context::default();
    ctx.set_fonts(app_font("MyCJK", 1));
    set_default(&ctx, ["hack", "mycjk"]);
    pass(&ctx, |_| {});
    pass(&ctx, |ctx| {
        let family = egui_family(ctx, None, FontWeight::Regular, false);
        let chain = ctx.fonts(|f| f.definitions().families[&family].clone());
        assert_eq!(chain[..2], ["Hack".to_owned(), "MyCJK".to_owned()]);
        assert!(has(ctx, family, '中'));
        // The app's families stay as they were.
        assert!(!has(ctx, FontFamily::Proportional, '中'));
    });
}

#[test]
fn egui_families_stay_as_they_are_until_set_egui_family() {
    let ctx = Context::default();
    add(&ctx, "cjk", FontFace::new(FIXTURE).index(1)).unwrap();
    let defaults = FontDefinitions::default();
    let before = table(&ctx);
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        assert_eq!(before.families[&family], defaults.families[&family]);
    }
    pass(&ctx, |ctx| {
        assert!(has(
            ctx,
            egui_family(ctx, None, FontWeight::Regular, false),
            '中'
        ));
        // Code keeps egui's monospace first and the default fonts fill in Chinese.
        let code = code_family(ctx);
        let chain = ctx.fonts(|f| f.definitions().families[&code].clone());
        let mono = &defaults.families[&FontFamily::Monospace];
        assert_eq!(&chain[..mono.len()], mono.as_slice());
        assert!(has(ctx, code, '中'));
        assert!(!has(ctx, FontFamily::Monospace, '中'));
    });

    set_egui_family(&ctx, FontFamily::Proportional, ["cjk"]);
    let after = table(&ctx);
    let proportional = &after.families[&FontFamily::Proportional];
    assert!(proportional[0].starts_with("egui_component/cjk/"));
    assert!(proportional[0].ends_with("@400"));
    assert_eq!(
        &proportional[1..],
        defaults.families[&FontFamily::Proportional].as_slice()
    );

    // A later call replaces what the earlier one put there.
    set_egui_family(&ctx, FontFamily::Proportional, ["Hack"]);
    let after = table(&ctx);
    let proportional = &after.families[&FontFamily::Proportional];
    assert_eq!(proportional[0], "Hack");
    assert!(
        !proportional
            .iter()
            .any(|k| k.starts_with("egui_component/"))
    );
}

#[test]
fn the_apps_later_set_fonts_wins_and_the_default_still_applies() {
    let ctx = Context::default();
    add(&ctx, "cjk", FontFace::new(FIXTURE).index(1)).unwrap();
    set_egui_family(&ctx, FontFamily::Proportional, ["cjk"]);
    pass(&ctx, |ctx| {
        assert!(has(ctx, FontFamily::Proportional, '中'));
    });
    // The app replaces the table: our face and the Proportional change are gone, not put back.
    let defs = app_font("AppCJK", 1);
    pass(&ctx, |ctx| ctx.set_fonts(defs.clone()));
    pass(&ctx, |ctx| {
        let table = ctx.fonts(|f| f.definitions().clone());
        assert!(
            !table
                .font_data
                .keys()
                .any(|k| k.starts_with("egui_component/"))
        );
        assert_eq!(
            table.families[&FontFamily::Proportional],
            defs.families[&FontFamily::Proportional]
        );
        // Components still get a family of ours, rebuilt on the app's table.
        let family = egui_family(ctx, None, FontWeight::Bold, false);
        assert_ne!(family, FontFamily::Proportional);
        assert!(!has(ctx, family, '中'));
    });
    set_default(&ctx, ["AppCJK"]);
    pass(&ctx, |_| {});
    pass(&ctx, |ctx| {
        assert!(has(
            ctx,
            egui_family(ctx, None, FontWeight::Bold, false),
            '中'
        ));
        assert!(families(ctx).contains(&"AppCJK".to_owned()));
    });
}

#[test]
fn a_named_family_falls_back_to_the_default_chain() {
    let ctx = Context::default();
    add(&ctx, "latin", FontFace::new(egui_font("Hack"))).unwrap();
    add(&ctx, "cjk", FontFace::new(FIXTURE).index(1)).unwrap();
    set_default(&ctx, ["cjk"]);
    pass(&ctx, |ctx| {
        let family = egui_family(ctx, Some("Latin"), FontWeight::Bold, false);
        let chain = ctx.fonts(|f| f.definitions().families[&family].clone());
        assert!(chain[0].starts_with("egui_component/latin/"));
        assert!(chain[1].starts_with("egui_component/cjk/") && chain[1].ends_with("@700"));
        assert!(has(ctx, family, '中'));
        // An unknown name draws with the default chain.
        let unknown = egui_family(ctx, Some("missing"), FontWeight::Bold, false);
        assert_eq!(unknown, egui_family(ctx, None, FontWeight::Bold, false));
    });
}

#[test]
fn removing_and_replacing_a_family_changes_what_draws() {
    let ctx = Context::default();
    add(&ctx, "main", FontFace::new(egui_font("Hack"))).unwrap();
    add(&ctx, "cjk", FontFace::new(FIXTURE).index(0)).unwrap();
    pass(&ctx, |ctx| {
        assert!(!has(
            ctx,
            egui_family(ctx, None, FontWeight::Bold, false),
            '中'
        ));
    });
    set_family(&ctx, "cjk", [FontFace::new(FIXTURE).index(1)]).unwrap();
    pass(&ctx, |ctx| {
        assert!(has(
            ctx,
            egui_family(ctx, None, FontWeight::Bold, false),
            '中'
        ));
        let table = ctx.fonts(|f| f.definitions().clone());
        let cjk: Vec<_> = table
            .font_data
            .iter()
            .filter(|(k, _)| k.starts_with("egui_component/cjk/"))
            .collect();
        assert_eq!(cjk.len(), FontWeight::ALL.len());
        assert!(cjk.iter().all(|(_, d)| d.index == 1));
    });
    assert!(remove(&ctx, "CJK"));
    assert!(!remove(&ctx, "cjk"));
    pass(&ctx, |ctx| {
        assert!(!has(
            ctx,
            egui_family(ctx, None, FontWeight::Bold, false),
            '中'
        ));
        let table = ctx.fonts(|f| f.definitions().clone());
        assert!(
            !table
                .font_data
                .keys()
                .any(|k| k.starts_with("egui_component/cjk/"))
        );
    });
}

#[test]
fn regular_and_italic_faces_have_distinct_slots_and_static_beats_variable() {
    let regular = egui_font("Hack");
    let ctx = Context::default();
    set_family(
        &ctx,
        "ui",
        [
            FontFace::new(FIXTURE),
            FontFace::new(regular.clone()),
            FontFace::new(regular.clone()).italic(true),
        ],
    )
    .unwrap();
    pass(&ctx, |ctx| {
        let table = ctx.fonts(|f| f.definitions().clone());
        let first = |weight, italic| {
            let family = egui_family(ctx, Some("ui"), weight, italic);
            table.families[&family][0].clone()
        };
        let normal = first(FontWeight::Regular, false);
        let italic = first(FontWeight::Regular, true);
        assert!(normal.ends_with("400_normal"), "{normal}");
        assert!(italic.ends_with("400_italic"), "{italic}");
        assert!(Arc::ptr_eq(&table.font_data[&normal].font, &regular));
        // Bold comes from the variable face's own instance.
        assert!(first(FontWeight::Bold, false).ends_with("@700"));
    });
}

#[test]
fn faces_of_one_collection_share_its_bytes_and_y_offset_shifts_them() {
    let data: Blob = Arc::new(FIXTURE);
    let ctx = Context::default();
    add(&ctx, "latin", FontFace::new(data.clone())).unwrap();
    add(
        &ctx,
        "cjk",
        FontFace::new(data.clone()).index(1).y_offset(-0.07),
    )
    .unwrap();
    let table = table(&ctx);
    let ours: Vec<_> = table
        .font_data
        .iter()
        .filter(|(k, _)| k.starts_with("egui_component/"))
        .collect();
    assert_eq!(ours.len(), 2 * FontWeight::ALL.len());
    assert!(ours.iter().all(|(_, d)| Arc::ptr_eq(&d.font, &data)));
    for (key, d) in ours {
        let expected = if key.contains("/cjk/") { -0.07 } else { 0.0 };
        assert_eq!(d.tweak.y_offset_factor, expected, "{key}");
        assert!(!d.tweak.coords.as_ref().is_empty());
    }
}

#[test]
fn contexts_have_their_own_fonts() {
    let first = Context::default();
    let second = Context::default();
    add(&first, "cjk", FontFace::new(FIXTURE).index(1)).unwrap();
    pass(&first, |ctx| {
        assert!(has(
            ctx,
            egui_family(ctx, None, FontWeight::Regular, false),
            '中'
        ));
    });
    pass(&second, |ctx| {
        assert_eq!(
            egui_family(ctx, None, FontWeight::Regular, false),
            FontFamily::Proportional
        );
        assert!(!has(ctx, FontFamily::Proportional, '中'));
    });
}

#[test]
fn a_family_added_mid_pass_is_used_from_the_next_pass() {
    let ctx = Context::default();
    pass(&ctx, |ctx| {
        add(ctx, "cjk", FontFace::new(FIXTURE).index(1)).unwrap();
        // Not yet in egui's table: never a family egui cannot find.
        assert_eq!(
            egui_family(ctx, Some("cjk"), FontWeight::Regular, false),
            FontFamily::Proportional
        );
    });
    pass(&ctx, |ctx| {
        assert!(has(
            ctx,
            egui_family(ctx, Some("cjk"), FontWeight::Regular, false),
            '中'
        ));
    });
}

#[test]
fn every_text_style_builder_takes_a_font_name() {
    use crate::components::{link::LinkStyle, text::TextStyle};
    use std::borrow::Cow;
    let ctx = Context::default();
    ctx.run_ui(Default::default(), |ui| {
        let text = TextStyle::builder().font_family("Inter").build(ui);
        assert!(matches!(text.font.family, Some(Cow::Borrowed("Inter"))));
        let owned = TextStyle::builder()
            .font_family(String::from("Noto"))
            .build(ui);
        assert_eq!(owned.font.family.as_deref(), Some("Noto"));
        assert_eq!(TextStyle::builder().build(ui).font.family, None);
        let link = LinkStyle::builder().font_family("Inter").build(ui);
        assert_eq!(link.font.family.as_deref(), Some("Inter"));
        use crate::components::{
            accordion::AccordionStyle, badge::BadgeStyle, button::ButtonStyle,
            calendar::CalendarStyle, segmented_control::SegmentedControlStyle, select::SelectStyle,
            text_edit::TextEditStyle,
        };
        let inter = Some("Inter");
        let button = ButtonStyle::builder().font_family("Inter").build(ui);
        assert_eq!(button.font.family.as_deref(), inter);
        assert_eq!(button.font.weight, FontWeight::Medium);
        let badge = BadgeStyle::builder().font_family("Inter").build(ui);
        assert_eq!(badge.font.family.as_deref(), inter);
        let select = SelectStyle::builder().font_family("Inter").build(ui);
        assert_eq!(select.font.family.as_deref(), inter);
        let edit = TextEditStyle::builder().font_family("Inter").build(ui);
        assert_eq!(edit.font.family.as_deref(), inter);
        let accordion = AccordionStyle::builder().font_family("Inter").build(ui);
        assert_eq!(accordion.font.family.as_deref(), inter);
        let calendar = CalendarStyle::builder().font_family("Inter").build(ui);
        assert_eq!(calendar.font.family.as_deref(), inter);
        assert_eq!(calendar.caption_text.font.family.as_deref(), inter);
        assert_eq!(calendar.caption_select.font.family.as_deref(), inter);
        let segments = SegmentedControlStyle::builder()
            .font_family("Inter")
            .build(ui);
        assert_eq!(segments.selected.font.family.as_deref(), inter);
        assert_eq!(segments.unselected.font.family.as_deref(), inter);
    })
    .textures_delta
    .clear();
}
