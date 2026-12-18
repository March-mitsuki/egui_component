use std::cell::{Cell, RefCell};

use egui::{Event, PointerButton, Pos2, RawInput, Ui};

use super::*;
use crate::theme::{Theme, UiTheme};

fn theme() -> Theme {
    UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
        .unwrap()
        .light
}

fn md(source: &str) -> Doc {
    Doc::parse(source, Default::default()).unwrap()
}

fn kinds(blocks: &[Block]) -> Vec<&BlockKindName> {
    blocks.iter().map(|b| name(&b.kind)).collect()
}

type BlockKindName = str;

fn name(kind: &parse::BlockKind) -> &'static str {
    use parse::BlockKind::*;
    match kind {
        Heading { .. } => "h",
        Paragraph(_) => "p",
        CodeBlock { .. } => "pre",
        BlockQuote { .. } => "blockquote",
        Image { .. } => "img",
        Rule => "hr",
        Table { .. } => "table",
        List { .. } => "list",
        Item { .. } => "li",
        Html(_) => "html",
    }
}

#[test]
fn blocks_follow_the_source() {
    let doc = md(
        "# Title\n\nText with *emphasis*.\n\n- a\n- b\n\n---\n\n```rust\nfn main() {}\n```\n\n\
         > quote\n\n| a | b |\n| - | -: |\n| 1 | 2 |\n\n![logo](logo.png)\n\n<div>raw</div>\n",
    );
    assert_eq!(
        kinds(&doc.blocks),
        [
            "h",
            "p",
            "list",
            "hr",
            "pre",
            "blockquote",
            "table",
            "img",
            "html"
        ]
    );
    let parse::BlockKind::CodeBlock { lang, code, .. } = &doc.blocks[4].kind else {
        panic!()
    };
    assert_eq!(
        (lang.as_deref(), code.as_str()),
        (Some("rust"), "fn main() {}")
    );
    let parse::BlockKind::Table {
        alignments, rows, ..
    } = &doc.blocks[6].kind
    else {
        panic!()
    };
    assert_eq!(alignments, &[None, Some(egui::Align::Max)]);
    assert_eq!(rows[0][1].plain(), "2");
    let parse::BlockKind::Html(html) = &doc.blocks[8].kind else {
        panic!()
    };
    assert_eq!(html, "<div>raw</div>");
}

#[test]
fn inline_styles_and_links_are_spans() {
    let doc = md("A **b** *c* ~~d~~ `e` [f](https://example.com) ![g](g.png)");
    let parse::BlockKind::Paragraph(text) = &doc.blocks[0].kind else {
        panic!()
    };
    let find = |t: &str| text.spans.iter().find(|s| s.text == t).unwrap();
    assert!(find("b").strong);
    assert!(find("c").emphasis);
    assert!(find("d").strikethrough);
    assert!(find("e").code);
    assert_eq!(text.links[find("f").link.unwrap()], "https://example.com");
    assert_eq!(
        text.plain(),
        "A b c d e f g",
        "an image among text shows its alt"
    );
}

#[test]
fn list_items_keep_their_tasks_and_numbers() {
    let doc = md("3. three\n4. four\n\n- [x] done\n- [ ] todo\n  - nested\n");
    let parse::BlockKind::List { start, items } = &doc.blocks[0].kind else {
        panic!()
    };
    assert_eq!((*start, items.len()), (Some(3), 2));
    let parse::BlockKind::List { start, items } = &doc.blocks[1].kind else {
        panic!()
    };
    assert_eq!(*start, None);
    let tasks: Vec<_> = items
        .iter()
        .map(|i| match &i.kind {
            parse::BlockKind::Item { task, blocks } => (*task, kinds(blocks)),
            _ => panic!(),
        })
        .collect();
    assert_eq!(
        tasks,
        [(Some(true), vec!["p"]), (Some(false), vec!["p", "list"])]
    );
}

#[test]
fn loose_task_items_keep_their_tasks() {
    let doc = md("- [x] done\n\n- [ ] todo\n");
    let parse::BlockKind::List { items, .. } = &doc.blocks[0].kind else {
        panic!()
    };
    let tasks: Vec<_> = items
        .iter()
        .map(|i| match &i.kind {
            parse::BlockKind::Item { task, blocks } => (*task, kinds(blocks)),
            _ => panic!(),
        })
        .collect();
    assert_eq!(tasks, [(Some(true), vec!["p"]), (Some(false), vec!["p"])]);
    let parse::BlockKind::Item { blocks, .. } = &items[0].kind else {
        panic!()
    };
    let parse::BlockKind::Paragraph(text) = &blocks[0].kind else {
        panic!()
    };
    assert_eq!(text.plain(), "done");
}

#[test]
fn a_tight_item_starting_with_emphasis_is_one_paragraph() {
    let doc = md("- *a*, **b** and [c](#c)\n- d\n");
    let parse::BlockKind::List { items, .. } = &doc.blocks[0].kind else {
        panic!()
    };
    let parse::BlockKind::Item { blocks, .. } = &items[0].kind else {
        panic!()
    };
    assert_eq!(kinds(blocks), ["p"]);
    let parse::BlockKind::Paragraph(text) = &blocks[0].kind else {
        panic!()
    };
    assert_eq!(text.plain(), "a, b and c");
}

#[test]
fn alerts_are_block_quotes_with_a_kind() {
    let doc = md("> [!WARNING]\n> Careful.\n\n> Plain.\n");
    let kinds: Vec<_> = doc
        .blocks
        .iter()
        .map(|b| match &b.kind {
            parse::BlockKind::BlockQuote { kind, blocks } => (*kind, blocks.len()),
            _ => panic!(),
        })
        .collect();
    assert_eq!(kinds, [(Some(Alert::Warning), 1), (None, 1)]);
}

#[test]
fn headings_get_unique_github_slugs() {
    let doc = md("# Hello, World!\n\n## Hello, World!\n\n### `code` and *more*\n\n## 中文 标题\n");
    let headings: Vec<_> = doc
        .headings()
        .iter()
        .map(|h| (h.level, h.text.as_str(), h.slug.as_str()))
        .collect();
    assert_eq!(
        headings,
        [
            (1, "Hello, World!", "hello-world"),
            (2, "Hello, World!", "hello-world-1"),
            (3, "code and more", "code-and-more"),
            (2, "中文 标题", "中文-标题"),
        ]
    );
}

#[test]
fn front_matter_is_key_value_lines() {
    let doc = md(
        "---\ntitle: \"Icon button\"\norder: 3\nimport Demo from \"./demo.ecml\"\n---\n\n# Body\n",
    );
    assert_eq!(
        doc.front_matter(),
        [
            ("title".to_owned(), "Icon button".to_owned()),
            ("order".to_owned(), "3".to_owned())
        ]
    );
    assert_eq!(doc.front_matter_value("order"), Some("3"));
    assert_eq!(doc.imports(), ["import Demo from \"./demo.ecml\""]);
    assert_eq!(doc.headings()[0].slug, "body");
    assert_eq!(doc.headings()[0].text, "Body");

    let error = Doc::parse("---\ntitle: x\nnot a pair\n---\n", Default::default()).unwrap_err();
    assert_eq!(error.line, 3);
    let error = Doc::parse("---\ntitle: x\n", Default::default()).unwrap_err();
    assert!(error.message.contains("never closed"), "{error}");
    // A rule later in the document is not a front matter.
    assert!(md("Text\n\n---\n").front_matter().is_empty());
}

#[test]
fn file_blocks_take_their_text_from_include() {
    let include = |path: &str| (path == "demo.rs").then_some("fn demo() {}\n");
    let source = "---\ntitle: t\n---\n\nIntro\n\n```rust file=demo.rs\nignored\n```\n\n```rust file=missing.rs\n```\n";
    let error = Doc::parse(source, ParseOptions::default().include(&include)).unwrap_err();
    assert_eq!(error.line, 11, "{error}");
    assert!(error.message.contains("missing.rs"));

    let source = "```rust file=demo.rs\nignored\n```\n";
    let doc = Doc::parse(source, ParseOptions::default().include(&include)).unwrap();
    let parse::BlockKind::CodeBlock { lang, code, .. } = &doc.blocks[0].kind else {
        panic!()
    };
    assert_eq!(
        (lang.as_deref(), code.as_str()),
        (Some("rust"), "fn demo() {}")
    );
    let error = Doc::parse(source, Default::default()).unwrap_err();
    assert_eq!(error.line, 1);
}

// Rendering.

fn run(ctx: &egui::Context, events: Vec<Event>, mut ui: impl FnMut(&mut Ui)) {
    // Time moves on, so animated scrolling finishes.
    let time = ctx.cumulative_frame_nr() as f64 * 0.5;
    let input = RawInput {
        time: Some(time),
        events,
        screen_rect: Some(egui::Rect::from_min_size(
            Pos2::ZERO,
            egui::vec2(600.0, 400.0),
        )),
        ..Default::default()
    };
    ctx.run_ui(input, |root| ui(root))
        .drop_without_applying_deltas();
}

fn element_name(element: &Element<'_>) -> String {
    match element {
        Element::Heading { level, .. } => format!("h{level}"),
        Element::Paragraph => "p".into(),
        Element::CodeBlock { .. } => "pre".into(),
        Element::BlockQuote { .. } => "blockquote".into(),
        Element::Image { .. } => "img".into(),
        Element::Rule => "hr".into(),
        Element::Table { .. } => "table".into(),
        Element::List { ordered: true, .. } => "ol".into(),
        Element::List { .. } => "ul".into(),
        Element::Item { .. } => "li".into(),
        Element::Html { .. } => "html".into(),
    }
}

#[test]
fn every_block_goes_to_the_mapping_first() {
    let doc =
        md("# Title\n\nText.\n\n> [!NOTE]\n> Inside.\n\n1. one\n2. two\n\n```\ncode\n```\n\n---\n");
    let theme = theme();
    let ctx = egui::Context::default();
    let seen = RefCell::new(vec![]);
    run(&ctx, vec![], |ui| {
        render(
            ui,
            "doc",
            &doc,
            Style::new(&theme),
            Default::default(),
            |_, element, _| {
                seen.borrow_mut().push(element_name(element));
                false
            },
        );
    });
    assert_eq!(
        seen.into_inner(),
        [
            "h1",
            "p",
            "blockquote",
            "p",
            "ol",
            "li",
            "p",
            "li",
            "p",
            "pre",
            "hr"
        ],
        "children are mapped too, in order"
    );
}

#[test]
fn a_mapped_element_replaces_the_default_and_can_wrap_its_children() {
    let doc = md("## Section\n\n> Quoted *text*.\n");
    let theme = theme();
    let ctx = egui::Context::default();
    let seen = RefCell::new(vec![]);
    let heading = RefCell::new(None);
    run(&ctx, vec![], |ui| {
        render(
            ui,
            "doc",
            &doc,
            Style::new(&theme),
            Default::default(),
            |ui, element, children| {
                seen.borrow_mut().push(element_name(element));
                match element {
                    Element::Heading { level, slug, text } => {
                        *heading.borrow_mut() = Some((*level, slug.to_string(), text.to_string()));
                        // Drawn without its text: the default is not drawn either.
                        true
                    }
                    Element::BlockQuote { kind: None } => {
                        assert!(!children.is_empty());
                        ui.group(|ui| children.show(ui));
                        true
                    }
                    _ => false,
                }
            },
        );
    });
    assert_eq!(
        heading.into_inner(),
        Some((2, "section".to_owned(), "Section".to_owned()))
    );
    assert_eq!(seen.into_inner(), ["h2", "blockquote", "p"]);
}

/// Clicks at the left of the document's first line; returns the link reported each frame.
fn click_first_line(doc: &Doc, options: Options) -> Vec<Option<String>> {
    let theme = theme();
    let ctx = egui::Context::default();
    let mut origin = Pos2::ZERO;
    let mut reported = vec![];
    let frames = [None, Some(true), Some(false)];
    for pressed in frames {
        let at = origin + egui::vec2(4.0, 6.0);
        let events = pressed.map_or(vec![], |pressed| {
            vec![
                Event::PointerMoved(at),
                Event::PointerButton {
                    pos: at,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ]
        });
        run(&ctx, events, |ui| {
            let r = render(ui, "doc", doc, Style::new(&theme), options, |_, _, _| false);
            origin = r.response.rect.min;
            reported.push(r.clicked_link);
        });
    }
    reported
}

#[test]
fn a_clicked_link_is_reported() {
    let doc = md("[Example](https://example.com) and more text");
    let reported = click_first_line(&doc, Options::default().open_urls(None));
    assert_eq!(
        reported,
        [None, None, Some("https://example.com".to_owned())]
    );
    // Text that is not a link reports nothing.
    let doc = md("Plain text, then [a link](https://example.com)");
    let reported = click_first_line(&doc, Options::default().open_urls(None));
    assert_eq!(reported, [None, None, None]);
}

#[test]
fn a_link_shows_the_pointing_hand_over_selectable_text() {
    let ctx = egui::Context::default();
    let theme = theme();
    let doc = md("[Example](https://example.com) and more text");
    let cursor_at = |at: Option<Pos2>| {
        let mut origin = Pos2::ZERO;
        let mut cursor = egui::CursorIcon::Default;
        for _ in 0..3 {
            let events = at.map_or(vec![], |at| {
                vec![Event::PointerMoved(origin + at.to_vec2())]
            });
            let input = RawInput {
                events,
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(600.0, 400.0),
                )),
                ..Default::default()
            };
            let output = ctx.run_ui(input, |ui| {
                let r = render(
                    ui,
                    "doc",
                    &doc,
                    Style::new(&theme),
                    Options::default(),
                    |_, _, _| false,
                );
                origin = r.response.rect.min;
            });
            cursor = output.platform_output.cursor_icon;
            output.drop_without_applying_deltas();
        }
        cursor
    };
    assert_eq!(
        cursor_at(Some(Pos2::new(4.0, 6.0))),
        egui::CursorIcon::PointingHand
    );
    // Over plain selectable text, the text cursor.
    assert_eq!(
        cursor_at(Some(Pos2::new(90.0, 6.0))),
        egui::CursorIcon::Text
    );
}

#[test]
fn a_slug_link_and_scroll_to_heading_scroll_to_the_heading() {
    let mut source = String::from("[Down](#target)\n\n");
    for i in 0..40 {
        source.push_str(&format!("Paragraph {i}.\n\n"));
    }
    source.push_str("## Target\n");
    let doc = md(&source);
    let theme = theme();
    let ctx = egui::Context::default();
    let doc_id = Cell::new(egui::Id::NULL);
    let offset = Cell::new(0.0);
    let frame = |events: Vec<Event>| {
        run(&ctx, events, |ui| {
            let out = egui::ScrollArea::vertical()
                .max_height(200.0)
                .show(ui, |ui| {
                    let r = render(
                        ui,
                        "doc",
                        &doc,
                        Style::new(&theme),
                        Default::default(),
                        |_, _, _| false,
                    );
                    doc_id.set(r.response.id);
                });
            offset.set(out.state.clamped_offset().y);
        });
    };
    frame(vec![]);
    let first_id = doc_id.get();
    frame(vec![]);
    assert_eq!(doc_id.get(), first_id, "the document's id is stable");
    assert_eq!(offset.get(), 0.0);

    scroll_to_heading(&ctx, doc_id.get(), "target");
    for _ in 0..3 {
        frame(vec![]);
    }
    assert!(
        offset.get() > 100.0,
        "scrolled down to the heading: {}",
        offset.get()
    );

    // Back to the top, then follow the `#target` link.
    let ctx2 = egui::Context::default();
    let at = Pos2::new(12.0, 14.0);
    let offset2 = Cell::new(0.0);
    for pressed in [None, Some(true), Some(false), None, None] {
        let events = pressed.map_or(vec![], |pressed| {
            vec![
                Event::PointerMoved(at),
                Event::PointerButton {
                    pos: at,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ]
        });
        run(&ctx2, events, |ui| {
            let out = egui::ScrollArea::vertical()
                .max_height(200.0)
                .show(ui, |ui| {
                    render(
                        ui,
                        "doc",
                        &doc,
                        Style::new(&theme),
                        Default::default(),
                        |_, _, _| false,
                    )
                });
            if out.inner.clicked_link.is_some() {
                assert_eq!(out.inner.clicked_link.as_deref(), Some("#target"));
            }
            offset2.set(out.state.clamped_offset().y);
        });
    }
    assert!(
        offset2.get() > 100.0,
        "the link scrolled: {}",
        offset2.get()
    );
}

#[test]
fn every_kind_draws_without_a_mapping() {
    let doc = md(
        "# H1\n## H2\n###### H6\n\nText **strong** *em* ~~del~~ `code` [link](#h1)\n\n\
         - [x] task\n- item\n  1. nested\n\n> [!TIP]\n> Tip.\n\n> [!CAUTION]\n> Caution.\n\n\
         | Left | Center | Right |\n| :- | :-: | -: |\n| 1 | 2 | 3 |\n\n\
         ```rust\nlet a = 1;\n```\n\n    indented\n\n---\n\n![alt](missing.png \"title\")\n\n<x-demo />\n",
    );
    let theme = theme();
    let ctx = egui::Context::default();
    for options in [Options::default(), Options::default().selectable(false)] {
        run(&ctx, vec![], |ui| {
            let r = render(ui, "doc", &doc, Style::new(&theme), options, |_, _, _| {
                false
            });
            assert!(r.response.rect.height() > 200.0);
        });
    }
}

/// Clicks the `#target` link at the top of a long document in a scroll area; returns
/// how far the area scrolled.
fn offset_after_clicking_an_anchor(options: Options) -> f32 {
    let mut source = String::from("[Down](#target)\n\n");
    for i in 0..40 {
        source.push_str(&format!("Paragraph {i}.\n\n"));
    }
    source.push_str("## Target\n");
    let doc = md(&source);
    let theme = theme();
    let ctx = egui::Context::default();
    let at = Pos2::new(12.0, 14.0);
    let mut offset = 0.0;
    for pressed in [None, Some(true), Some(false), None, None] {
        let events = pressed.map_or(vec![], |pressed| {
            vec![
                Event::PointerMoved(at),
                Event::PointerButton {
                    pos: at,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ]
        });
        run(&ctx, events, |ui| {
            let out = egui::ScrollArea::vertical()
                .max_height(200.0)
                .show(ui, |ui| {
                    render(ui, "doc", &doc, Style::new(&theme), options, |_, _, _| {
                        false
                    })
                });
            offset = out.state.clamped_offset().y;
        });
    }
    offset
}

#[test]
fn anchors_and_urls_open_apart() {
    assert!(offset_after_clicking_an_anchor(Options::default().open_urls(None)) > 100.0);
    assert_eq!(
        offset_after_clicking_an_anchor(Options::default().open_anchors(false)),
        0.0
    );
}

#[test]
fn a_line_of_inline_code_is_as_tall_as_a_line_of_text() {
    let theme = theme();
    let ctx = egui::Context::default();
    let height = |source: &str| {
        let doc = md(source);
        let mut height = 0.0;
        run(&ctx, vec![], |ui| {
            let r = render(
                ui,
                "doc",
                &doc,
                Style::new(&theme),
                Options::default(),
                |_, _, _| false,
            );
            height = r.response.rect.height();
        });
        height
    };
    let text = height("text");
    assert!(text > 0.0);
    assert_eq!(height("`code`"), text);
    assert_eq!(height("text `code` text"), text);
}

#[test]
fn inline_code_has_a_rounded_background_per_span_and_row() {
    let theme = theme();
    let style = Style::new(&theme);
    let ctx = egui::Context::default();
    let backgrounds = |source: &str, width: f32| {
        let doc = md(source);
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(width, 400.0),
                )),
                ..Default::default()
            },
            |ui| {
                render(
                    ui,
                    "doc",
                    &doc,
                    style.clone(),
                    Options::default(),
                    |_, _, _| false,
                );
            },
        );
        output.textures_delta.clear();
        output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect)
                    if rect.fill == style.code_bg
                        && rect.corner_radius == style.code_corner_radius =>
                {
                    Some(rect.rect)
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let two = backgrounds("one `a` two `b c` three", 600.0);
    assert_eq!(two.len(), 2, "{two:?}");
    assert!(two[0].right() < two[1].left());
    assert_eq!(two[0].height(), two[1].height());
    // Wrapped code has a background on each row.
    let wrapped = backgrounds(&format!("`{}`", "word ".repeat(40)), 200.0);
    assert!(wrapped.len() > 1, "{wrapped:?}");
    assert!(
        wrapped
            .windows(2)
            .all(|w| w[0].top() < w[1].top() && w[1].left() >= 0.0),
        "{wrapped:?}"
    );
}

#[test]
fn tables_fill_the_width_and_stripe_every_second_row() {
    let theme = theme();
    let style = Style::new(&theme);
    let ctx = egui::Context::default();
    let doc = md("| a | b |\n|---|--:|\n| 1 | 2 |\n| 3 | 4 |\n| 5 | 6 |\n| 7 | 8 |\n");
    let frame = || {
        let mut width = 0.0;
        let mut table = egui::Rect::NOTHING;
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(500.0, 400.0),
                )),
                ..Default::default()
            },
            |ui| {
                width = ui.available_width();
                render(
                    ui,
                    "doc",
                    &doc,
                    style.clone(),
                    Options::default(),
                    |_, _, _| false,
                );
            },
        );
        output.textures_delta.clear();
        let mut stripes = 0;
        for clipped in &output.shapes {
            let mut visit = |shape: &egui::Shape| {
                if let egui::Shape::Rect(rect) = shape {
                    if rect.fill == style.table_stripe_fill {
                        stripes += 1;
                    }
                    if rect.stroke == style.table_stroke && rect.fill == egui::Color32::TRANSPARENT
                    {
                        table = rect.rect;
                    }
                }
            };
            match &clipped.shape {
                egui::Shape::Vec(shapes) => shapes.iter().for_each(&mut visit),
                shape => visit(shape),
            }
        }
        (width, table, stripes)
    };
    frame();
    let (width, table, stripes) = frame();
    assert!((table.width() - width).abs() < 1.0, "{width} {table:?}");
    assert_eq!(stripes, 2);
}
