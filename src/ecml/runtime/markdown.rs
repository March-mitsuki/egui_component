//! Drawing a Markdown root: the document, with its ECML blocks, previews and mapped
//! elements in place.
use super::eval::{Access, Runtime};
use super::render::render;
use crate::ecml::Value;
use crate::ecml::markdown::{
    DOC_KEY, MarkdownSource, Scope, block_index, element_props, mapped_to, preview_index,
};
use crate::ecml::template::{Kind, Node};
use crate::markdown::{self as md, ElementKind};
use crate::theme::Theme;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

/// The id the document keeps its egui state under: the same for the whole document
/// and for the content of its mapped elements, drawn apart.
fn doc_id<S>(rt: &Runtime<'_, S>) -> egui::Id {
    instance_doc_id(rt.instance)
}

/// [`doc_id`] for the view instance `instance`, for [`View::scroll_to_heading`].
///
/// [`View::scroll_to_heading`]: super::View::scroll_to_heading
pub(super) fn instance_doc_id(instance: egui::Id) -> egui::Id {
    instance.with(DOC_KEY).with("ecml_markdown")
}

pub(super) fn render_markdown<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> egui::Response {
    let Kind::Markdown(markdown) = &*node.kind else {
        unreachable!()
    };
    let id = doc_id(rt);
    let options = rt.markdown_options;
    let state = RefCell::new((rt, access));
    let map = mapping(&markdown.scope, theme, &state);
    let drawn = md::render_with_id(
        ui,
        id,
        &markdown.doc,
        md::MarkdownStyle::of(theme),
        options,
        &map,
    );
    drop(map);
    clicked(state, drawn)
}

/// Records the link clicked in a Markdown draw, for [`View::clicked_link`].
///
/// [`View::clicked_link`]: crate::ecml::View::clicked_link
fn clicked<S>(state: State<'_, '_, '_, S>, drawn: md::Response) -> egui::Response {
    let (rt, _) = state.into_inner();
    if drawn.clicked_link.is_some() {
        rt.clicked_link = drawn.clicked_link;
    }
    drawn.response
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
    let Kind::MarkdownContent(content) = &*node.kind else {
        unreachable!()
    };
    let id = doc_id(rt);
    let options = rt.markdown_options;
    let state = RefCell::new((rt, access));
    let map = mapping(&content.scope, theme, &state);
    let drawn = md::render_content(
        ui,
        id,
        &content.doc,
        content.block,
        md::MarkdownStyle::of(theme),
        options,
        &map,
    );
    drop(map);
    clicked(state, drawn)
}

/// `<markdown>`: Markdown with no ECML inside, its elements drawn by the components
/// the builder maps them to. Content with interpolation is parsed again only when its
/// text changes; if it cannot be parsed (a `file=` block, or a front matter that is not
/// `key: value` lines), it shows as plain text.
pub(super) fn render_text<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> egui::Response {
    let Kind::MarkdownText(text) = &*node.kind else {
        unreachable!()
    };
    let id = rt.instance.with(&node.key).with("ecml_markdown");
    let doc = match &text.source {
        MarkdownSource::Static(doc) => Arc::clone(doc),
        MarkdownSource::Dynamic(parts) => {
            let source = rt.text(access, parts);
            let cache = id.with("parsed");
            let parsed = ui
                .data(|d| d.get_temp::<Arc<Parsed>>(cache))
                .filter(|p| p.source == source)
                .unwrap_or_else(|| {
                    let doc = md::Doc::parse(&source, md::ParseOptions::default())
                        .ok()
                        .map(Arc::new);
                    let parsed = Arc::new(Parsed { source, doc });
                    ui.data_mut(|d| d.insert_temp(cache, Arc::clone(&parsed)));
                    parsed
                });
            match &parsed.doc {
                Some(doc) => Arc::clone(doc),
                None => {
                    return ui.add(crate::components::text::Text::new(&parsed.source).style(
                        crate::components::text::TextStyle::of(
                            theme,
                            crate::components::text::TextVariant::Body,
                        ),
                    ));
                }
            }
        }
    };
    let options = rt.markdown_options;
    let state = RefCell::new((rt, access));
    let map = element_mapping(&text.mapped, &doc, id, theme, &state);
    let drawn = md::render_with_id(ui, id, &doc, md::MarkdownStyle::of(theme), options, &map);
    drop(map);
    clicked(state, drawn)
}

/// A `<markdown>` element's last text, and its document if it parsed.
struct Parsed {
    source: String,
    doc: Option<Arc<md::Doc>>,
}

/// A Markdown element a `<markdown>` draws with a mapped component: the props the
/// component reads, and what its default slot draws.
pub(super) struct Drawing {
    props: Vec<(&'static str, Value)>,
    doc: Arc<md::Doc>,
    block: usize,
    /// The `<markdown>`'s document id and mapped components, for the content.
    id: egui::Id,
    mapped: Rc<HashMap<ElementKind, Node>>,
}

/// A prop of the element being drawn, for `Ref::Element`.
pub(super) fn element_prop<S>(rt: &Runtime<'_, S>, name: &str) -> Value {
    let drawing = rt
        .elements
        .last()
        .expect("element props are read while drawing it");
    drawing
        .props
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, v)| v.clone())
        .expect("the component's props were checked against the element's")
}

/// The default slot of a mapped component: the content of the element being drawn.
pub(super) fn render_slot<S: 'static>(
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> egui::Response {
    let drawing = rt
        .elements
        .last()
        .expect("the slot is drawn with its element");
    let (doc, block, id, mapped) = (
        Arc::clone(&drawing.doc),
        drawing.block,
        drawing.id,
        Rc::clone(&drawing.mapped),
    );
    let options = rt.markdown_options;
    let state = RefCell::new((rt, access));
    let map = element_mapping(&mapped, &doc, id, theme, &state);
    let drawn = md::render_content(
        ui,
        id,
        &doc,
        block,
        md::MarkdownStyle::of(theme),
        options,
        &map,
    );
    drop(map);
    clicked(state, drawn)
}

/// The mapping function that draws a `<markdown>`'s mapped elements with their
/// components, each with its own identity, and leaves the rest to Markdown.
fn element_mapping<'m, S: 'static>(
    mapped: &'m Rc<HashMap<ElementKind, Node>>,
    doc: &'m Arc<md::Doc>,
    id: egui::Id,
    theme: &'m Theme,
    state: &'m State<'_, '_, '_, S>,
) -> impl Fn(&mut egui::Ui, &md::Element<'_>, &mut md::Children<'_>) -> bool + 'm {
    move |ui, element, children| {
        let Some(node) = mapped_to(mapped, element) else {
            return false;
        };
        let (rt, access) = &mut *state.borrow_mut();
        let block = children.block();
        rt.elements.push(Drawing {
            props: element_props(element)
                .into_iter()
                .map(|(name, arg)| (name, arg.value))
                .collect(),
            doc: Arc::clone(doc),
            block,
            id,
            mapped: Rc::clone(mapped),
        });
        let base = rt.instance;
        rt.instance = base.with(("ecml_markdown_element", block));
        render(node, ui, theme, rt, access);
        rt.instance = base;
        rt.elements.pop();
        true
    }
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
