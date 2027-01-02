//! Drawing a [`Doc`]: each block goes to the mapping function first, then, if it
//! declines, to the default drawing here.
use std::{cell::RefCell, ops::Range, sync::Arc};

use egui::{
    Align, Color32, Context, FontId, Galley, Id, Pos2, Response as EguiResponse, Sense, Stroke, Ui,
    Vec2,
    text::{CCursor, LayoutJob, TextFormat},
    text_selection::LabelSelectionState,
};

use super::{
    Alert, Doc, Element, MarkdownStyle, Options, Response,
    parse::{Block, BlockKind, Inlines},
};
use crate::{
    components::{checkbox, link, request, scroll_area, separator},
    font::FontWeight,
};

#[derive(Clone)]
struct ScrollToHeading(String);

/// Scrolls the document whose [`Response::response`] has `id` to the heading with
/// `slug`, from [`Doc::headings`], the next time it is drawn. The document must be in a
/// scroll area. A `[link](#slug)` in the document does the same when clicked.
pub fn scroll_to_heading(ctx: &Context, id: Id, slug: &str) {
    request::send(ctx, id, ScrollToHeading(slug.to_owned()));
}

/// Draws a [`Doc`] every frame.
///
/// ```ignore
/// Markdown::new("doc", &doc).show(ui);
/// ```
#[must_use = "call .show(ui) to draw the document"]
pub struct Markdown<'a> {
    id_salt: egui::IdSalt,
    doc: &'a Doc,
    style: Option<MarkdownStyle>,
    options: Options,
    map: Option<Box<Map<'a>>>,
}

impl<'a> Markdown<'a> {
    /// `id_salt` tells documents in the same `ui` apart, and keeps the response's id
    /// the same every frame, for [`scroll_to_heading`].
    pub fn new(id_salt: impl egui::AsIdSalt, doc: &'a Doc) -> Self {
        Self {
            id_salt: egui::IdSalt::new(("egui_component_markdown", id_salt)),
            doc,
            style: None,
            options: Options::default(),
            map: None,
        }
    }

    pub fn style(mut self, style: MarkdownStyle) -> Self {
        self.style = Some(style);
        self
    }

    pub fn options(mut self, options: Options) -> Self {
        self.options = options;
        self
    }

    /// Called for every block element before it is drawn, with the element and what it
    /// contains; returns whether it drew the element, `false` drawing it the default
    /// way. It is a `Fn` because [`Children::show`] calls it again for the blocks
    /// inside; keep state it changes in a `Cell` or `RefCell`.
    pub fn map(
        mut self,
        map: impl Fn(&mut Ui, &Element<'_>, &mut Children<'_>) -> bool + 'a,
    ) -> Self {
        self.map = Some(Box::new(map));
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let id = ui.make_persistent_id(self.id_salt);
        let style = self
            .style
            .unwrap_or_else(|| MarkdownStyle::builder().build(ui));
        let default_map = |_: &mut Ui, _: &Element<'_>, _: &mut Children<'_>| false;
        let map: &Map<'_> = match &self.map {
            Some(map) => map.as_ref(),
            None => &default_map,
        };
        render_with_id(ui, id, self.doc, style, self.options, map)
    }
}

/// [`Markdown::show`] with the document's id given, so content drawn apart with
/// [`render_content`] shares it.
pub(crate) fn render_with_id(
    ui: &mut Ui,
    id: Id,
    doc: &Doc,
    style: MarkdownStyle,
    options: Options,
    map: &Map<'_>,
) -> Response {
    profiling::function_scope!();
    let scroll_to = request::take::<ScrollToHeading>(ui.ctx(), id).map(|s| s.0);
    // Content drawn apart during this pass, inside mapped elements, scrolls too.
    let shared = id.with("scroll_to");
    if let Some(slug) = &scroll_to {
        ui.data_mut(|d| d.insert_temp(shared, ScrollToHeading(slug.clone())));
    }
    let renderer = Renderer {
        id,
        style: &style,
        options,
        map,
        clicked: RefCell::new(None),
        scroll_to,
    };
    let cx = Cx {
        color: style.text.color,
    };
    let inner = ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = style.block_spacing;
        renderer.blocks(ui, &doc.blocks, cx);
    });
    if renderer.scroll_to.is_some() {
        ui.data_mut(|d| d.remove::<ScrollToHeading>(shared));
    }
    let response = ui.interact(inner.response.rect, id, Sense::hover());
    Response {
        response,
        clicked_link: renderer.clicked.into_inner(),
    }
}

/// Draws what the block `block` of `doc` contains, as [`Children::show`] does, with
/// another mapping function: for a mapped element whose drawing is not a Rust closure,
/// such as an ECML component, which draws its content later and apart. `id` is the
/// document's, from [`render_with_id`]. Draws nothing for an unknown block.
#[cfg_attr(not(feature = "ecml"), allow(dead_code))]
pub(crate) fn render_content(
    ui: &mut Ui,
    id: Id,
    doc: &Doc,
    block: usize,
    style: MarkdownStyle,
    options: Options,
    map: &Map<'_>,
) -> Response {
    let Some(block) = find(&doc.blocks, block) else {
        return Response {
            response: ui.allocate_response(Vec2::ZERO, Sense::hover()),
            clicked_link: None,
        };
    };
    let scroll_to = ui
        .data(|d| d.get_temp::<ScrollToHeading>(id.with("scroll_to")))
        .map(|s| s.0);
    let renderer = Renderer {
        id,
        style: &style,
        options,
        map,
        clicked: RefCell::new(None),
        scroll_to,
    };
    let (_, content) = parts(block);
    let mut children = Children {
        renderer: &renderer,
        content,
        cx: Cx {
            color: style.text.color,
        },
        block,
    };
    let response = ui
        .vertical(|ui| {
            ui.spacing_mut().item_spacing.y = style.block_spacing;
            children.show(ui)
        })
        .inner;
    Response {
        response,
        clicked_link: renderer.clicked.take(),
    }
}

/// A block element of a [`Doc`] and the block elements inside it, for code that
/// prepares drawings of its own before [`Markdown::show`], such as ECML's mapped elements.
#[cfg_attr(not(feature = "ecml"), allow(dead_code))]
pub(crate) struct Outline<'a> {
    pub id: usize,
    /// Where the block starts in the source.
    pub offset: usize,
    pub element: Element<'a>,
    /// A code block's info string after the language; empty for other blocks.
    pub info: &'a str,
    pub children: Vec<Outline<'a>>,
}

/// The outline of `blocks`.
pub(crate) fn outline(blocks: &[Block]) -> Vec<Outline<'_>> {
    blocks
        .iter()
        .map(|block| {
            let (element, _) = parts(block);
            let (info, children) = match &block.kind {
                BlockKind::CodeBlock { info, .. } => (info.as_str(), vec![]),
                BlockKind::BlockQuote { blocks, .. } | BlockKind::Item { blocks, .. } => {
                    ("", outline(blocks))
                }
                BlockKind::List { items, .. } => ("", outline(items)),
                _ => ("", vec![]),
            };
            Outline {
                id: block.id,
                offset: block.offset,
                element,
                info,
                children,
            }
        })
        .collect()
}

/// The block with id `id` among `blocks` and the blocks inside them.
#[cfg_attr(not(feature = "ecml"), allow(dead_code))]
fn find(blocks: &[Block], id: usize) -> Option<&Block> {
    blocks.iter().find_map(|block| {
        if block.id == id {
            return Some(block);
        }
        match &block.kind {
            BlockKind::BlockQuote { blocks, .. } | BlockKind::Item { blocks, .. } => {
                find(blocks, id)
            }
            BlockKind::List { items, .. } => find(items, id),
            _ => None,
        }
    })
}

/// A block as the mapping function sees it, and what it contains.
fn parts(block: &Block) -> (Element<'_>, Content<'_>) {
    match &block.kind {
        BlockKind::Heading {
            level,
            slug,
            text,
            plain,
        } => (
            Element::Heading {
                level: *level,
                slug,
                text: plain,
            },
            Content::Text(text, Some(*level)),
        ),
        BlockKind::Paragraph(text) => (Element::Paragraph, Content::Text(text, None)),
        BlockKind::CodeBlock { lang, code, .. } => (
            Element::CodeBlock {
                lang: lang.as_deref(),
                code,
            },
            Content::Empty,
        ),
        BlockKind::BlockQuote { kind, blocks } => {
            (Element::BlockQuote { kind: *kind }, Content::Blocks(blocks))
        }
        BlockKind::Image { src, alt, title } => (
            Element::Image {
                src,
                alt,
                title: title.as_deref(),
            },
            Content::Empty,
        ),
        BlockKind::Rule => (Element::Rule, Content::Empty),
        BlockKind::Table {
            alignments,
            head,
            rows,
        } => (
            Element::Table { alignments },
            Content::Table {
                id: block.id,
                alignments,
                head,
                rows,
            },
        ),
        BlockKind::List { start, items } => {
            let (ordered, start) = (start.is_some(), start.unwrap_or(1));
            (
                Element::List { ordered, start },
                Content::List {
                    items,
                    ordered,
                    start,
                },
            )
        }
        BlockKind::Item { task, blocks } => {
            (Element::Item { task: *task }, Content::Blocks(blocks))
        }
        BlockKind::Html(source) => (Element::Html { source }, Content::Empty),
    }
}

/// What a block element contains, for the mapping function of [`Markdown::map`] to draw
/// inside its own drawing: a heading's or a paragraph's text, a quote's or an item's
/// blocks, a list's items, a table's rows. Empty for code blocks, images, rules and raw
/// HTML.
pub struct Children<'a> {
    renderer: &'a Renderer<'a>,
    content: Content<'a>,
    cx: Cx,
    /// The block the content belongs to.
    #[cfg_attr(not(feature = "ecml"), allow(dead_code))]
    block: &'a Block,
}

impl Children<'_> {
    /// Draws the content the default way, mapping the blocks inside.
    pub fn show(&mut self, ui: &mut Ui) -> EguiResponse {
        let r = self.renderer;
        let style = r.style;
        match self.content {
            Content::Empty => ui.allocate_response(Vec2::ZERO, Sense::hover()),
            Content::Text(inlines, level) => {
                let base = match level {
                    Some(level) => Base {
                        size: style.heading_size(level),
                        weight: style.heading_weight,
                        color: style.heading_color,
                    },
                    None => Base {
                        size: style.text.font.size,
                        weight: style.text.font.weight,
                        color: self.cx.color,
                    },
                };
                r.inlines(ui, inlines, base, true)
            }
            Content::Blocks(blocks) => ui.vertical(|ui| r.blocks(ui, blocks, self.cx)).response,
            Content::List {
                items,
                ordered,
                start,
            } => {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = style.item_spacing;
                    for (i, item) in items.iter().enumerate() {
                        let marker = if ordered {
                            format!("{}.", start + i as u64)
                        } else {
                            "•".to_owned()
                        };
                        r.block(ui, item, self.cx, Some(&marker));
                    }
                })
                .response
            }
            Content::Table {
                id,
                alignments,
                head,
                rows,
            } => r.table(ui, id, alignments, head, rows, self.cx),
        }
    }

    /// Whether there is nothing to draw.
    pub fn is_empty(&self) -> bool {
        match self.content {
            Content::Empty => true,
            Content::Text(inlines, _) => inlines.spans.is_empty(),
            Content::Blocks(blocks) | Content::List { items: blocks, .. } => blocks.is_empty(),
            Content::Table { head, rows, .. } => head.is_empty() && rows.is_empty(),
        }
    }

    /// The id of the block being mapped, unique within its document, for
    /// [`render_content`].
    #[cfg_attr(not(feature = "ecml"), allow(dead_code))]
    pub(crate) fn block(&self) -> usize {
        self.block.id
    }

    /// A code block's info string after the language, as written: ```` ```ecml preview ````
    /// has `preview`. Empty for other blocks.
    #[cfg_attr(not(feature = "ecml"), allow(dead_code))]
    pub(crate) fn code_info(&self) -> &str {
        match &self.block.kind {
            BlockKind::CodeBlock { info, .. } => info,
            _ => "",
        }
    }

    /// Draws a code block the default way, for a mapping that draws more beside it.
    #[cfg_attr(not(feature = "ecml"), allow(dead_code))]
    pub(crate) fn code_block(&self, ui: &mut Ui, lang: Option<&str>, code: &str) {
        self.renderer.code_block(ui, self.block.id, lang, code);
    }
}

#[derive(Clone, Copy)]
enum Content<'a> {
    Empty,
    /// Text, at a heading level or as body text.
    Text(&'a Inlines, Option<u8>),
    Blocks(&'a [Block]),
    List {
        items: &'a [Block],
        ordered: bool,
        start: u64,
    },
    Table {
        id: usize,
        alignments: &'a [Option<Align>],
        head: &'a [Inlines],
        rows: &'a [Vec<Inlines>],
    },
}

/// What the blocks inside inherit, such as a quote's text color.
#[derive(Clone, Copy)]
struct Cx {
    color: Color32,
}

/// The font of a piece of text, before its spans' own styles.
#[derive(Clone, Copy)]
struct Base {
    size: f32,
    weight: FontWeight,
    color: Color32,
}

pub(crate) type Map<'a> = dyn Fn(&mut Ui, &Element<'_>, &mut Children<'_>) -> bool + 'a;

struct Renderer<'a> {
    id: Id,
    style: &'a MarkdownStyle,
    options: Options,
    map: &'a Map<'a>,
    clicked: RefCell<Option<String>>,
    /// The heading to scroll to this frame.
    scroll_to: Option<String>,
}

impl<'a> Renderer<'a> {
    fn blocks(&'a self, ui: &mut Ui, blocks: &'a [Block], cx: Cx) {
        for block in blocks {
            self.block(ui, block, cx, None);
        }
    }

    /// Draws one block, mapped or the default way; `marker` is a list item's.
    fn block(&'a self, ui: &mut Ui, block: &'a Block, cx: Cx, marker: Option<&str>) {
        let (element, content) = parts(block);
        let mut children = Children {
            renderer: self,
            content,
            cx,
            block,
        };
        let mut draw = |ui: &mut Ui| {
            if !(self.map)(ui, &element, &mut children) {
                self.default(ui, block, &element, &mut children, marker);
            }
        };
        match element {
            Element::Heading { slug, .. } if self.scroll_to.as_deref() == Some(slug) => {
                let rect = ui.scope(draw).response.rect;
                ui.scroll_to_rect(rect, Some(Align::TOP));
            }
            _ => draw(ui),
        }
    }

    fn default(
        &'a self,
        ui: &mut Ui,
        block: &'a Block,
        element: &Element<'_>,
        children: &mut Children<'a>,
        marker: Option<&str>,
    ) {
        let style = self.style;
        match *element {
            Element::Heading { .. }
            | Element::Paragraph
            | Element::List { .. }
            | Element::Table { .. } => {
                children.show(ui);
            }
            Element::CodeBlock { lang, code } => self.code_block(ui, block.id, lang, code),
            Element::BlockQuote { kind } => {
                let bar = kind.map_or(style.quote_bar_color, |k| style.alert_colors.get(k));
                let margin = egui::Margin {
                    left: (style.quote_bar_width + 12.0) as i8,
                    ..Default::default()
                };
                let inner = egui::Frame::new().inner_margin(margin).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    if let Some(kind) = kind {
                        self.alert_title(ui, kind);
                    }
                    children.cx.color = style.quote_color;
                    children.show(ui);
                });
                let rect = inner.response.rect;
                let bar_rect = egui::Rect::from_min_size(
                    rect.min,
                    egui::vec2(style.quote_bar_width, rect.height()),
                );
                ui.painter().rect_filled(bar_rect, 0.0, bar);
            }
            Element::Image { src, alt, title } => {
                let image = egui::Image::new(src)
                    .alt_text(alt)
                    .max_width(ui.available_width());
                let response = ui.add(image);
                if let Some(title) = title {
                    response.on_hover_text(title);
                }
            }
            Element::Rule => {
                ui.add(separator::Separator::new());
            }
            Element::Item { task } => self.item(ui, task, marker, children),
            Element::Html { source } => {
                let text = egui::RichText::new(source)
                    .family(crate::font::code_family(ui.ctx()))
                    .size(style.code_size)
                    .color(style.html_color);
                ui.add(egui::Label::new(text).selectable(self.options.selectable_in(ui)));
            }
        }
    }

    fn alert_title(&self, ui: &mut Ui, kind: Alert) {
        let style = self.style;
        let text = Inlines {
            spans: vec![super::parse::Span {
                text: kind.title().to_owned(),
                strong: true,
                ..Default::default()
            }],
            links: vec![],
        };
        let base = Base {
            size: style.text.font.size,
            weight: style.text.font.weight,
            color: style.alert_colors.get(kind),
        };
        self.inlines(ui, &text, base, true);
    }

    fn item(
        &'a self,
        ui: &mut Ui,
        task: Option<bool>,
        marker: Option<&str>,
        children: &mut Children<'a>,
    ) {
        let style = self.style;
        let spacing = ui.spacing().item_spacing;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let height = style.text.font.size * 1.3;
            ui.allocate_ui_with_layout(
                egui::vec2(style.list_indent, height),
                egui::Layout::left_to_right(Align::Center),
                |ui| {
                    ui.set_min_size(egui::vec2(style.list_indent, height));
                    if let Some(mut checked) = task {
                        ui.add_enabled(
                            false,
                            checkbox::Checkbox::without_text(&mut checked)
                                .style(style.checkbox.clone()),
                        );
                    } else if let Some(marker) = marker {
                        let text = egui::RichText::new(marker)
                            .size(style.text.font.size)
                            .color(style.marker_color)
                            .family(crate::font::egui_family(
                                ui.ctx(),
                                style.text.font.family.as_deref(),
                                style.text.font.weight,
                                false,
                            ));
                        ui.add(egui::Label::new(text).selectable(false));
                    }
                },
            );
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = spacing;
                children.show(ui);
            });
        });
    }

    fn code_block(&self, ui: &mut Ui, id: usize, lang: Option<&str>, code: &str) {
        let style = self.style;
        egui::Frame::new()
            .fill(style.code_block_fill)
            .corner_radius(style.code_block_corner_radius)
            .inner_margin(style.code_block_inner_margin)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                scroll_area::ScrollArea::horizontal()
                    .id_salt(self.id.with(("code", id)))
                    .style(style.scroll_area.clone())
                    .show(ui, |ui| {
                        #[cfg(feature = "code")]
                        {
                            use crate::components::code::{Code, CodeStyle};
                            let code_style = CodeStyle {
                                size: style.code_size,
                                syntax_theme: None,
                            };
                            ui.add(
                                Code::new(&mut &*code, lang.unwrap_or(""))
                                    .style(code_style)
                                    .selectable(self.options.selectable_in(ui)),
                            );
                        }
                        #[cfg(not(feature = "code"))]
                        {
                            let _ = lang;
                            let text = egui::RichText::new(code)
                                .family(crate::font::code_family(ui.ctx()))
                                .size(style.code_size)
                                .color(style.text.color);
                            ui.add(
                                egui::Label::new(text)
                                    .selectable(self.options.selectable_in(ui))
                                    .extend(),
                            );
                        }
                    });
            });
    }

    fn table(
        &'a self,
        ui: &mut Ui,
        id: usize,
        alignments: &[Option<Align>],
        head: &'a [Inlines],
        rows: &'a [Vec<Inlines>],
        cx: Cx,
    ) -> EguiResponse {
        let style = self.style;
        let body = Base {
            size: style.text.font.size,
            weight: style.text.font.weight,
            color: cx.color,
        };
        let header = Base {
            weight: FontWeight::Bold.max(body.weight),
            ..body
        };
        let pad = style.table_cell_padding;
        let spacing = pad.x * 2.0;
        let columns = head.len().max(rows.iter().map(Vec::len).max().unwrap_or(0));
        // Each column's width with its text on one line, as measured on the last pass.
        let widths_id = self.id.with(("table_widths", id));
        let natural: Vec<f32> = ui
            .data(|d| d.get_temp::<Vec<f32>>(widths_id))
            .filter(|w| w.len() == columns)
            .unwrap_or_else(|| vec![0.0; columns]);
        // The table fills the width it is given: the room left over is shared among
        // the columns in proportion to their widths. A wider table scrolls sideways.
        let available =
            ui.available_width() - pad.x * 2.0 - spacing * columns.saturating_sub(1) as f32;
        let total: f32 = natural.iter().sum();
        let targets: Vec<f32> = if total > 0.0 && available > total {
            natural.iter().map(|w| w * available / total).collect()
        } else {
            natural.clone()
        };
        let mut measured = vec![0.0_f32; columns];
        let response = scroll_area::ScrollArea::horizontal()
            .id_salt(self.id.with(("table", id)))
            .style(style.scroll_area.clone())
            .show(ui, |ui| {
                // The top and bottom of each row's cells, header first, to draw the
                // header fill, the stripes and the lines between rows once the grid is
                // laid out.
                let mut spans: Vec<(f32, f32)> = vec![];
                let frame = egui::Frame::new()
                    .corner_radius(style.table_corner_radius)
                    .inner_margin(egui::Margin::symmetric(pad.x as i8, pad.y as i8))
                    .show(ui, |ui| {
                        // Reserved before the cells so the fills sit under their text.
                        let fills = ui.painter().add(egui::Shape::Noop);
                        egui::Grid::new(self.id.with(("grid", id)))
                            .spacing(pad * 2.0)
                            .show(ui, |ui| {
                                let mut row = |ui: &mut Ui, cells: &'a [Inlines], base: Base| {
                                    let mut span = (f32::INFINITY, f32::NEG_INFINITY);
                                    for (i, cell) in cells.iter().enumerate() {
                                        let align = alignments.get(i).copied().flatten();
                                        let layout =
                                            egui::Layout::top_down(align.unwrap_or(Align::Min));
                                        let rect = ui
                                            .with_layout(layout, |ui| {
                                                ui.set_min_width(targets[i]);
                                                let text = self.inlines(ui, cell, base, false);
                                                measured[i] = measured[i].max(text.rect.width());
                                            })
                                            .response
                                            .rect;
                                        span = (span.0.min(rect.top()), span.1.max(rect.bottom()));
                                    }
                                    ui.end_row();
                                    if span.0 <= span.1 {
                                        spans.push(span);
                                    }
                                };
                                if !head.is_empty() {
                                    row(ui, head, header);
                                }
                                for cells in rows {
                                    row(ui, cells, body);
                                }
                            });
                        fills
                    });
                let outer = frame.response.rect;
                // Halfway between one row's bottom and the next row's top.
                let gaps: Vec<f32> = spans.windows(2).map(|w| (w[0].1 + w[1].0) / 2.0).collect();
                let painter = ui.painter();
                if ui.is_rect_visible(outer) {
                    // Row `i` runs from the gap above it, or the table's top, to the gap
                    // below it, or the table's bottom, whose corners it then shares.
                    let radius = style.table_corner_radius;
                    let row_rect = |i: usize| {
                        let top = if i == 0 { outer.top() } else { gaps[i - 1] };
                        let bottom = gaps.get(i).copied().unwrap_or(outer.bottom());
                        let corners = egui::CornerRadius {
                            nw: if i == 0 { radius.nw } else { 0 },
                            ne: if i == 0 { radius.ne } else { 0 },
                            sw: if i == spans.len() - 1 { radius.sw } else { 0 },
                            se: if i == spans.len() - 1 { radius.se } else { 0 },
                        };
                        (
                            egui::Rect::from_min_max(
                                egui::pos2(outer.left(), top),
                                egui::pos2(outer.right(), bottom),
                            ),
                            corners,
                        )
                    };
                    let mut shapes = vec![];
                    let first_body = usize::from(!head.is_empty());
                    if first_body == 1 {
                        let (rect, corners) = row_rect(0);
                        shapes.push(egui::Shape::rect_filled(
                            rect,
                            corners,
                            style.table_header_fill,
                        ));
                    }
                    // Every second body row, as on GitHub.
                    for i in (first_body + 1..spans.len()).step_by(2) {
                        let (rect, corners) = row_rect(i);
                        shapes.push(egui::Shape::rect_filled(
                            rect,
                            corners,
                            style.table_stripe_fill,
                        ));
                    }
                    painter.set(frame.inner, egui::Shape::Vec(shapes));
                }
                for (i, y) in gaps.iter().enumerate() {
                    let stroke = if i == 0 && !head.is_empty() {
                        style.table_stroke
                    } else {
                        style.table_row_stroke
                    };
                    painter.hline(outer.x_range(), *y, stroke);
                }
                painter.rect_stroke(
                    outer,
                    style.table_corner_radius,
                    style.table_stroke,
                    egui::StrokeKind::Inside,
                );
            })
            .response;
        // Widths measured for the first time, or changed since the last pass, would
        // give the columns the wrong share of the room: lay the frame out again.
        if measured != natural {
            ui.data_mut(|d| d.insert_temp(widths_id, measured));
            ui.ctx()
                .request_discard("markdown: table column widths changed");
        }
        response
    }

    /// Lays out text as one galley, so it wraps and selects as one label does, with links
    /// that respond to the pointer. Without `wrap` it takes the width it needs.
    fn inlines(&self, ui: &mut Ui, inlines: &Inlines, base: Base, wrap: bool) -> EguiResponse {
        let style = self.style;
        let ctx = ui.ctx().clone();
        let link_style = &style.link;
        // Character ranges of the links, and the link's index.
        let mut links: Vec<(Range<usize>, usize)> = vec![];
        // For each character, the index of its span if it is code.
        let mut code = vec![];
        let mut chars = 0;
        for (i, span) in inlines.spans.iter().enumerate() {
            let n = span.text.chars().count();
            if let Some(link) = span.link {
                links.push((chars..chars + n, link));
            }
            code.extend(std::iter::repeat_n(span.code.then_some(i), n));
            chars += n;
        }
        // Laid out again with the link under the pointer in its hover style.
        let layout = |ui: &Ui, hovered: Option<usize>| {
            let mut job = LayoutJob::default();
            // A line of code alone is as tall as a line of text, so table cells and
            // paragraphs line up whatever they hold.
            let body = FontId::new(
                base.size,
                crate::font::egui_family(
                    &ctx,
                    style.text.font.family.as_deref(),
                    base.weight,
                    false,
                ),
            );
            job.first_row_min_height = ui.fonts_mut(|fonts| fonts.row_height(&body));
            // Room for the background after a code span.
            let mut after_code = false;
            for span in &inlines.spans {
                let mut format = TextFormat::default();
                if span.code {
                    format.font_id = FontId::new(base.size * 0.9, crate::font::code_family(&ctx));
                    format.color = style.code_color;
                    // Centered on the line, as the text is, rather than on its bottom.
                    format.valign = Align::Center;
                } else {
                    let weight = if span.strong {
                        FontWeight::Bold.max(base.weight)
                    } else {
                        base.weight
                    };
                    let family = crate::font::egui_family(
                        &ctx,
                        style.text.font.family.as_deref(),
                        weight,
                        false,
                    );
                    format.font_id = FontId::new(base.size, family);
                    format.color = base.color;
                }
                // Slanted by egui, so emphasis shows with fonts that have no italic face.
                format.italics = span.emphasis;
                if let Some(link) = span.link {
                    let active = hovered == Some(link);
                    format.color = if active {
                        link_style.hover_color
                    } else {
                        link_style.color
                    };
                    let underline = match link_style.underline {
                        link::Underline::Always => true,
                        link::Underline::Hover => active,
                        link::Underline::Never => false,
                    };
                    if underline {
                        format.underline = Stroke::new(1.0, format.color);
                    }
                }
                if span.strikethrough {
                    format.strikethrough = Stroke::new(1.0, format.color);
                }
                // Room on both sides of code for its background, as on GitHub.
                let leading_space = if span.code || after_code {
                    style.code_padding.x
                } else {
                    0.0
                };
                after_code = span.code;
                job.append(&span.text, leading_space, format);
            }
            job.wrap.max_width = if wrap {
                ui.available_width()
            } else {
                f32::INFINITY
            };
            ui.fonts_mut(|fonts| fonts.layout_job(job))
        };
        let galley = layout(ui, None);

        let mut sense = Sense::hover();
        if self.options.selectable_in(ui) {
            sense |= if ui.input(|i| i.has_touch_screen()) {
                Sense::click()
            } else {
                Sense::click_and_drag()
            };
        }
        if !links.is_empty() {
            sense |= Sense::click();
        }
        sense -= Sense::FOCUSABLE;
        let (rect, response) = ui.allocate_exact_size(galley.size(), sense);
        let pos = rect.min;

        // The index of the link at `p`.
        let link_at = |p: Pos2| {
            let index = char_at(&galley, p - pos)?;
            links
                .iter()
                .find(|(range, _)| range.contains(&index))
                .map(|(_, link)| *link)
        };
        let hovered = response.hover_pos().and_then(link_at);
        if response.clicked()
            && let Some(p) = response.interact_pointer_pos()
            && let Some(link) = link_at(p)
        {
            self.click(ui, &inlines.links[link]);
        }
        let galley = if hovered.is_some() {
            layout(ui, hovered)
        } else {
            galley
        };

        if ui.is_rect_visible(rect) {
            for code_rect in code_backgrounds(&galley, &code, style.code_padding) {
                ui.painter().rect_filled(
                    code_rect.translate(pos.to_vec2()),
                    style.code_corner_radius,
                    style.code_fill,
                );
            }
            if self.options.selectable_in(ui) {
                LabelSelectionState::label_text_selection(
                    ui,
                    &response,
                    pos,
                    Arc::clone(&galley),
                    base.color,
                    Stroke::NONE,
                );
            } else {
                ui.painter().galley(pos, galley, base.color);
            }
        }
        // After the text selection, which shows the text cursor over selectable text.
        if hovered.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        response
    }

    fn click(&self, ui: &Ui, url: &str) {
        *self.clicked.borrow_mut() = Some(url.to_owned());
        if let Some(slug) = url.strip_prefix('#') {
            if self.options.open_anchors {
                scroll_to_heading(ui.ctx(), self.id, slug);
            }
        } else if let Some(target) = self.options.open_urls {
            link::open(ui, url, target);
        }
    }
}

/// The backgrounds of the code in `galley`, relative to it: one rounded rectangle for
/// each code span's part on a row, `padding` larger than its text on each side. `code`
/// holds, for each character of the galley, the index of its span if it is code.
fn code_backgrounds(galley: &Galley, code: &[Option<usize>], padding: Vec2) -> Vec<egui::Rect> {
    let mut rects = vec![];
    let mut index = 0;
    for placed in &galley.rows {
        let offset = placed.pos.to_vec2();
        let mut run: Option<(usize, egui::Rect)> = None;
        for glyph in &placed.row.glyphs {
            let span = code.get(index).copied().flatten();
            index += 1;
            let rect = glyph.logical_rect();
            match &mut run {
                Some((s, r)) if Some(*s) == span => *r = r.union(rect),
                _ => {
                    if let Some((_, r)) = run.take() {
                        rects.push(r.translate(offset));
                    }
                    run = span.map(|s| (s, rect));
                }
            }
        }
        if let Some((_, r)) = run {
            rects.push(r.translate(offset));
        }
        if placed.ends_with_newline {
            index += 1;
        }
    }
    for rect in &mut rects {
        *rect = rect.expand2(padding);
        // Code continued on a new row has no room on its left, which `leading_space`
        // gives only where a span starts: keep its background inside the text's column.
        rect.min.x = rect.min.x.max(0.0);
    }
    rects
}

/// The index of the character under `pos`, relative to the galley, if any.
fn char_at(galley: &Galley, pos: Vec2) -> Option<usize> {
    let cursor = galley.cursor_from_pos(pos).index.0;
    [cursor.checked_sub(1), Some(cursor)]
        .into_iter()
        .flatten()
        .find(|&i| {
            let left = galley.pos_from_cursor(CCursor::new(i));
            let right = galley.pos_from_cursor(CCursor::new(i + 1));
            left.top() == right.top()
                && left.top() <= pos.y
                && pos.y <= left.bottom()
                && left.left() <= pos.x
                && pos.x < right.left()
        })
}
