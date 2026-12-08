//! Drawing a Markdown root: the document, with its ECML blocks, previews and mapped
//! elements in place.
use super::eval::{Access, Runtime};
use super::render::render;
use crate::ecml::markdown::{DOC_KEY, MarkdownText, Scope, block_index, preview_index};
use crate::ecml::template::{Kind, Node};
use crate::{markdown as md, theme::Theme};
use std::cell::RefCell;
use std::sync::Arc;

/// The id the document keeps its egui state under: the same for the whole document
/// and for the content of its mapped elements, drawn apart.
fn doc_id<S>(rt: &Runtime<'_, S>) -> egui::Id {
    rt.instance.with(DOC_KEY).with("ecml_markdown")
}

pub(super) fn render_markdown<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> egui::Response {
    let Kind::Markdown(markdown) = &node.kind else {
        unreachable!()
    };
    let id = doc_id(rt);
    let state = RefCell::new((rt, access));
    let map = mapping(&markdown.scope, theme, &state);
    md::render_with_id(
        ui,
        id,
        &markdown.doc,
        md::Style::new(theme),
        md::Options::default(),
        &map,
    )
    .response
}

/// A mapped element's content, in its component's default slot. It is drawn by a
/// Markdown pass of its own, whose mapping borrows the runtime this call was given.
pub(super) fn render_content<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> egui::Response {
    let Kind::MarkdownContent(content) = &node.kind else {
        unreachable!()
    };
    let id = doc_id(rt);
    let state = RefCell::new((rt, access));
    let map = mapping(&content.scope, theme, &state);
    md::render_content(
        ui,
        id,
        &content.doc,
        content.block,
        md::Style::new(theme),
        md::Options::default(),
        &map,
    )
}

/// `<markdown>`: Markdown alone, with no ECML inside. Content with interpolation is
/// parsed again only when its text changes; if it cannot be parsed (a `file=` block,
/// or a front matter that is not `key: value` lines), it shows as plain text.
pub(super) fn render_text<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> egui::Response {
    let Kind::MarkdownText(text) = &node.kind else {
        unreachable!()
    };
    let id = rt.instance.with(&node.key).with("ecml_markdown");
    let draw = |ui: &mut egui::Ui, doc: &md::Doc| {
        md::render_with_id(
            ui,
            id,
            doc,
            md::Style::new(theme),
            md::Options::default(),
            &|_, _, _| false,
        )
        .response
    };
    match &**text {
        MarkdownText::Static(doc) => draw(ui, doc),
        MarkdownText::Dynamic(parts) => {
            let source = rt.text(access, parts);
            let cache = id.with("parsed");
            let parsed = ui
                .data(|d| d.get_temp::<Arc<Parsed>>(cache))
                .filter(|p| p.source == source)
                .unwrap_or_else(|| {
                    let doc = md::Doc::parse(&source, md::ParseOptions::default()).ok();
                    let parsed = Arc::new(Parsed { source, doc });
                    ui.data_mut(|d| d.insert_temp(cache, Arc::clone(&parsed)));
                    parsed
                });
            match &parsed.doc {
                Some(doc) => draw(ui, doc),
                None => crate::components::text::render(
                    ui,
                    &parsed.source,
                    crate::components::text::Style::new(theme),
                    Default::default(),
                ),
            }
        }
    }
}

/// A `<markdown>` element's last text, and its document if it parsed.
struct Parsed {
    source: String,
    doc: Option<md::Doc>,
}

type State<'s, 'a, 'b, S> = RefCell<(&'s mut Runtime<'a, S>, &'s mut Access<'b, S>)>;

/// The mapping function that draws `scope`'s ECML; the rest is Markdown's.
fn mapping<'m, S: 'static>(
    scope: &'m Scope,
    theme: &'m Theme,
    state: &'m State<'_, '_, '_, S>,
) -> impl Fn(&mut egui::Ui, &md::Element<'_>, &mut md::Children<'_>) -> bool + 'm {
    move |ui, element, children| {
        if let Some(node) = scope.mapped.get(&children.block()) {
            let (rt, access) = &mut *state.borrow_mut();
            render(node, ui, theme, rt, access);
            return true;
        }
        match element {
            md::Element::Html { source } => {
                if let Some(node) = block_index(source).and_then(|n| scope.blocks.get(&n)) {
                    let (rt, access) = &mut *state.borrow_mut();
                    render(node, ui, theme, rt, access);
                }
                // Any other HTML is a comment: ECML takes every element.
                true
            }
            md::Element::CodeBlock { lang, code } => {
                let Some(node) =
                    preview_index(children.code_info()).and_then(|n| scope.previews.get(&n))
                else {
                    return false;
                };
                // The code, and what it draws under it.
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    children.code_block(ui, *lang, code);
                    egui::Frame::new()
                        .stroke(egui::Stroke::new(1.0, theme.colors.gray.l3))
                        .corner_radius(theme.corner_radius.md as u8)
                        .inner_margin(12)
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            let (rt, access) = &mut *state.borrow_mut();
                            render(node, ui, theme, rt, access);
                        });
                });
                true
            }
            _ => false,
        }
    }
}
