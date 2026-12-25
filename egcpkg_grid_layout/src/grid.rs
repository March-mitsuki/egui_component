//! The grid and its items, drawn and dragged.
use egcpkg_dnd::{
    drag::{self, AutoScroll, DropTarget},
    draggable::{Draggable, DraggableStyle, Place},
};
use egui::{
    Align, Color32, Context, CornerRadius, CursorIcon, Id, LayerId, Order, Pos2, Rect, Sense,
    Stroke, StrokeKind, Ui, UiBuilder, Vec2, Vec2b, pos2, vec2,
};
use egui_component::animation::{self, Spring};
use std::collections::BTreeSet;

use crate::layout::{self, Compact, Held, Layout, Placed, Placement};

/// How a [`GridLayout`] looks and moves.
#[derive(Clone, Debug, PartialEq)]
pub struct GridLayoutStyle {
    /// How items slide to a new place; `None` moves them at once.
    pub animation: Option<Spring>,
    /// The cells the held item would take.
    pub placeholder_fill: Color32,
    pub placeholder_stroke: Stroke,
    pub placeholder_corner_radius: CornerRadius,
    /// The mark in the bottom right corner of an item under the pointer that can be
    /// resized there.
    pub grip_color: Color32,
    /// How far from an item's edge it can be grabbed to resize it. Corners reach twice as
    /// far.
    pub edge_size: f32,
    /// An item while it is dragged.
    pub drag: DraggableStyle,
    /// In a scroll area, how near the edge of the view an item must be held for the grid
    /// to scroll toward it.
    pub auto_scroll_edge: f32,
    /// How fast the grid scrolls, in points per second, with the item at the edge. `0.0`
    /// never scrolls.
    pub auto_scroll_speed: f32,
}
impl GridLayoutStyle {
    /// Starts a [`GridLayoutStyleBuilder`]; its `build(ui)` gives the theme's `GridLayoutStyle`, light or dark as `ui` is.
    pub fn builder() -> GridLayoutStyleBuilder {
        GridLayoutStyleBuilder::default()
    }
}

/// From the theme `ui` draws with: the placeholder is in the primary color.
#[derive(Clone, Debug, Default)]
#[must_use]
pub struct GridLayoutStyleBuilder {}
impl GridLayoutStyleBuilder {
    /// The `GridLayoutStyle` from the theme set with `egui_component::set_theme`, light or dark as `ui` is.
    pub fn build(self, ui: &Ui) -> GridLayoutStyle {
        let theme = egui_component::theme::current(ui);
        let accent = theme.colors.primary.normal();
        let scroll = AutoScroll::default();
        GridLayoutStyle {
            animation: Some(Spring::SNAPPY),
            placeholder_fill: accent.gamma_multiply(0.15),
            placeholder_stroke: Stroke::new(1.0, accent),
            placeholder_corner_radius: CornerRadius::same(theme.corner_radius.md as u8),
            grip_color: theme.colors.fg.subtle,
            edge_size: 6.0,
            drag: DraggableStyle {
                // A panel is large: growing it as a card would blur its text for little.
                lift_scale: 1.0,
                ..DraggableStyle::builder().build(ui)
            },
            auto_scroll_edge: scroll.edge,
            auto_scroll_speed: scroll.speed,
        }
    }
}

/// An edge or corner an item is resized by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}
impl Edge {
    /// Which way it lies from the centre: -1, 0 or 1 along each axis.
    fn direction(self) -> [i8; 2] {
        match self {
            Self::Top => [0, -1],
            Self::Bottom => [0, 1],
            Self::Left => [-1, 0],
            Self::Right => [1, 0],
            Self::TopLeft => [-1, -1],
            Self::TopRight => [1, -1],
            Self::BottomLeft => [-1, 1],
            Self::BottomRight => [1, 1],
        }
    }
    fn is_corner(self) -> bool {
        !self.direction().contains(&0)
    }
    fn cursor(self) -> CursorIcon {
        match self {
            Self::Top | Self::Bottom => CursorIcon::ResizeVertical,
            Self::Left | Self::Right => CursorIcon::ResizeHorizontal,
            Self::TopLeft | Self::BottomRight => CursorIcon::ResizeNwSe,
            Self::TopRight | Self::BottomLeft => CursorIcon::ResizeNeSw,
        }
    }
    /// Where on an item at `rect` it is grabbed.
    fn grab_rect(self, rect: Rect, size: f32) -> Rect {
        let size = if self.is_corner() { size * 2.0 } else { size };
        let mut out = rect;
        for (axis, side) in self.direction().into_iter().enumerate() {
            match side {
                -1 => out.max[axis] = rect.min[axis] + size,
                1 => out.min[axis] = rect.max[axis] - size,
                _ => {}
            }
        }
        out
    }
}

/// What the user is doing to an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Move,
    Resize,
}

/// The item the user holds, as [`GridLayoutResponse::active`] tells.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Active {
    pub key: String,
    pub change: Change,
    /// Where it would go if let go now; `None` outside the grid, where letting go changes
    /// nothing.
    pub placement: Option<Placement>,
}

/// What a [`GridLayout`] did this frame.
pub struct GridLayoutResponse<R> {
    pub inner: R,
    pub response: egui::Response,
    /// The [`Layout`] was written this frame: the user let go of an item in a new place, or
    /// an item it did not know was drawn and got one. A good time to save it.
    pub changed: bool,
    /// The item being moved or resized now.
    pub active: Option<Active>,
}

/// What a [`GridItem`] did this frame.
pub struct GridItemResponse<R> {
    pub inner: R,
    /// Its rectangle is the item's cells, also while the item is dragged elsewhere.
    pub response: egui::Response,
}

/// A grid as wide as the space available, whose [`GridItem`]s the user moves and resizes.
///
/// Items get their cells from the [`Layout`]. While one is held, the grid shows where it
/// would go and how the others make room; the `Layout` is written when it is let go, and
/// left alone if Escape ends the drag or it is let go outside the grid. In a disabled
/// `Ui`, as with `ui.add_enabled_ui(false, ..)`, nothing can be moved or resized.
///
/// With fewer columns than the `Layout` was made for, items are shown narrower and
/// stacked, and the `Layout` keeps what it had until the user moves something. To change
/// it for good, call [`Layout::rescale`].
///
/// `id` tells grids apart; give each its own.
pub struct GridLayout<'a> {
    id: Id,
    layout: &'a mut Layout,
    columns: u32,
    row_height: f32,
    gap: Vec2,
    compact: Compact,
    style: Option<GridLayoutStyle>,
}
impl<'a> GridLayout<'a> {
    pub fn new(id: Id, layout: &'a mut Layout) -> Self {
        Self {
            id,
            layout,
            columns: 12,
            row_height: 40.0,
            gap: Vec2::splat(8.0),
            compact: Compact::Vertical,
            style: None,
        }
    }
    /// How many columns the width is divided into, at least 1. Default 12. It may change
    /// at any time.
    pub fn columns(mut self, columns: u32) -> Self {
        self.columns = columns.max(1);
        self
    }
    /// How high one row is. Default `40.0`.
    pub fn row_height(mut self, height: f32) -> Self {
        self.row_height = height.max(1.0);
        self
    }
    /// The space between cells. Default `8.0` both ways.
    pub fn gap(mut self, gap: Vec2) -> Self {
        self.gap = gap.max(Vec2::ZERO);
        self
    }
    /// Whether items rise into free room above them. Default [`Compact::Vertical`].
    pub fn compact(mut self, compact: Compact) -> Self {
        self.compact = compact;
        self
    }
    /// The look; from the theme when not set.
    pub fn style(mut self, style: GridLayoutStyle) -> Self {
        self.style = Some(style);
        self
    }
    /// Draws the grid. `add_contents` draws its items, and nothing else straight in the
    /// `Ui` it is given.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> GridLayoutResponse<R> {
        let Self {
            id,
            layout,
            columns,
            row_height,
            gap,
            compact,
            style,
        } = self;
        let style = style.unwrap_or_else(|| GridLayoutStyle::builder().build(ui));
        let ctx = ui.ctx().clone();
        let area = ui.available_rect_before_wrap();
        let cells = Cells {
            origin: area.min,
            step: vec2(
                ((area.width() + gap.x) / columns as f32).max(gap.x + 1.0),
                row_height + gap.y,
            ),
            gap,
        };
        let memory = ctx.data(|d| d.get_temp::<Memory>(id)).unwrap_or_default();

        // The items as they are at rest: those drawn last time, or all the first time.
        let known: Placed = layout
            .iter()
            .filter(|(key, _)| memory.drawn.as_ref().is_none_or(|d| d.contains(*key)))
            .map(|(key, p)| (key.to_owned(), p))
            .collect();
        let rest = layout::arrange(&known, columns, compact, None);

        // What the user holds, and where.
        let group = format!("egcpkg_grid_layout::{}", id.value());
        let resize = memory
            .resize
            .filter(|r| rest.contains_key(&r.key) && ui.is_enabled());
        let released = ctx.input(|i| i.pointer.any_released());
        let resize = resize.filter(|r| released || ctx.is_being_dragged(r.handle));
        // Anywhere in the grid takes an item, and so does the free room below it.
        let bottom = cells.height(layout::rows(&rest)) + area.top();
        let target_rect = Rect::from_min_max(
            area.min,
            pos2(area.right(), bottom.max(ui.clip_rect().bottom())),
        );
        // Nothing inside the grid accepts its items, so its target need not come last.
        let target = DropTarget::new(id)
            .group(group.clone())
            .show::<Moving>(ui, target_rect);
        let moving = drag::current(&ctx)
            .filter(|_| target.active)
            .and_then(|d| Some(d.payload::<Moving>()?.0.clone()))
            .filter(|key| rest.contains_key(key));
        let mut active = None;
        let mut resizing = None;
        let mut let_go = false;
        if let Some(resize) = &resize {
            let pointer = ctx.pointer_interact_pos().unwrap_or(resize.pointer);
            let (rect, placement) = resize.now(&cells, columns, pointer);
            active = Some(Active {
                key: resize.key.clone(),
                change: Change::Resize,
                placement: Some(placement),
            });
            resizing = Some((resize.key.clone(), rect));
            let_go = released;
        } else if let Some(key) = moving {
            let placement = target.over.as_ref().map(|over| {
                let p = rest[&key];
                let [x, y] = cells.nearest(over.rect.min);
                Placement {
                    x: x.min(columns - p.w),
                    y,
                    ..p
                }
            });
            active = Some(Active {
                key,
                change: Change::Move,
                placement,
            });
            let_go = target.dropped.is_some();
        }
        let held = active.as_ref().and_then(|a| {
            Some(Held {
                key: &a.key,
                at: a.placement?,
                moved: a.change == Change::Move,
            })
        });
        let placed = match &held {
            Some(_) => layout::arrange(&rest, columns, compact, held.as_ref()),
            None => rest.clone(),
        };
        if let Some(active) = &mut active
            && let Some(placement) = &mut active.placement
        {
            *placement = placed[&active.key];
            ui.painter().rect(
                cells.rect(*placement),
                style.placeholder_corner_radius,
                style.placeholder_fill,
                style.placeholder_stroke,
                StrokeKind::Inside,
            );
        }

        drawing(&ctx, |stack| {
            stack.push(Drawing {
                id,
                group,
                columns,
                cells,
                style: style.clone(),
                placed: placed.clone(),
                layout: layout.clone(),
                resizing,
                resize: resize.filter(|_| !released),
                busy: active.is_some(),
                drawn: BTreeSet::new(),
                added: vec![],
            })
        });
        let mut child = ui.new_child(
            UiBuilder::new()
                .scope_id(id.with("items"))
                .max_rect(area)
                .layout(egui::Layout::top_down(Align::Min)),
        );
        let inner = add_contents(&mut child);
        let drawn = drawing(&ctx, Vec::pop)
            .filter(|d| d.id == id)
            .expect("grids are drawn one inside another");

        let mut changed = false;
        if let_go && placed != rest {
            for (key, p) in &placed {
                changed |= layout.get(key) != Some(*p);
                layout.set(key.clone(), *p);
            }
        }
        for key in drawn.added {
            changed = true;
            layout.set(key.clone(), drawn.placed[&key]);
        }
        // Room was made for other items than were drawn: draw again.
        if drawn.drawn.iter().ne(placed.keys()) {
            ctx.request_discard("egcpkg_grid_layout: other items than last frame");
            if !ctx.will_discard() {
                ctx.request_repaint();
            }
        }
        let size = vec2(area.width(), cells.height(layout::rows(&drawn.placed)));
        let response = ui.allocate_rect(Rect::from_min_size(area.min, size), Sense::hover());
        if active.is_some() {
            drag::auto_scroll(
                ui,
                response.rect,
                &AutoScroll {
                    edge: style.auto_scroll_edge,
                    speed: style.auto_scroll_speed,
                    axes: Vec2b::new(false, true),
                },
            );
        }
        ctx.data_mut(|d| {
            d.insert_temp(
                id,
                Memory {
                    drawn: Some(drawn.drawn),
                    resize: drawn.resize,
                },
            )
        });
        GridLayoutResponse {
            inner,
            response,
            changed,
            active,
        }
    }
}

/// A panel of a [`GridLayout`], in the cells the [`Layout`] has for its key.
///
/// The whole item starts a drag, unless it draws a [`handle`](crate::handle): then only
/// the handle does, so what else it holds can be dragged or selected. What does not fit
/// its cells is cut off. An item the `Layout` does not know is put after the others.
///
/// Draw it straight in the grid's `Ui`, each key once. In a disabled `Ui` it cannot be
/// moved or resized, but others still push it aside. Outside a grid its content is drawn
/// as it is.
pub struct GridItem {
    key: String,
    default_size: (u32, u32),
    limits: Limits,
    movable: bool,
    resize_edges: Vec<Edge>,
}
impl GridItem {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            default_size: (4, 4),
            limits: Limits {
                min: [1, 1],
                max: [u32::MAX, u32::MAX],
            },
            movable: true,
            resize_edges: vec![Edge::BottomRight],
        }
    }
    /// How many columns and rows it takes when the [`Layout`] does not know it yet.
    /// Default 4 by 4.
    pub fn default_size(mut self, w: u32, h: u32) -> Self {
        self.default_size = (w, h);
        self
    }
    /// The user cannot make it smaller. Default 1 by 1.
    pub fn min_size(mut self, w: u32, h: u32) -> Self {
        self.limits.min = [w.max(1), h.max(1)];
        self
    }
    /// The user cannot make it larger. No limit by default.
    pub fn max_size(mut self, w: u32, h: u32) -> Self {
        self.limits.max = [w.max(1), h.max(1)];
        self
    }
    /// Whether the user can move it. Default `true`. Other items still push it aside.
    pub fn movable(mut self, movable: bool) -> Self {
        self.movable = movable;
        self
    }
    /// `false`: the user cannot resize it. `true`: by its bottom right corner, the default.
    pub fn resizable(self, resizable: bool) -> Self {
        self.resize_edges(resizable.then_some(Edge::BottomRight))
    }
    /// The edges and corners the user can resize it by.
    pub fn resize_edges(mut self, edges: impl IntoIterator<Item = Edge>) -> Self {
        self.resize_edges = edges.into_iter().collect();
        // Corners last, over the ends of the edges.
        self.resize_edges.sort_by_key(|edge| edge.is_corner());
        self
    }
    pub fn show<R>(
        self,
        ui: &mut Ui,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> GridItemResponse<R> {
        let ctx = ui.ctx().clone();
        let Some(slot) = drawing(&ctx, |stack| stack.last_mut().map(|grid| grid.slot(&self)))
        else {
            let egui::InnerResponse { inner, response } = ui.scope(add_contents);
            return GridItemResponse { inner, response };
        };
        let Slot {
            id,
            group,
            cells,
            style,
            placement,
            resizing,
            busy,
        } = slot;
        // Slides in cells, not points, so items follow at once as the grid itself moves or
        // changes its width.
        let slide = id.with("egcpkg_grid_layout::slide");
        let at = match (resizing, style.animation) {
            // Follows the pointer, and slides into its cells from there once let go.
            (Some(rect), _) => {
                let at = cells.in_cells(rect);
                animation::set_rect(&ctx, slide, at);
                at
            }
            (None, Some(spring)) => {
                animation::animate_rect(&ctx, slide, in_fine_cells(placement), spring)
            }
            (None, None) => in_fine_cells(placement),
        };
        let rect = cells.rect_of(at);
        let mut builder = UiBuilder::new()
            .scope_id(id.with("item"))
            .max_rect(rect)
            .layout(egui::Layout::top_down(Align::Min));
        if resizing.is_some() {
            // Over the items it grows across.
            builder = builder.layer_id(LayerId::new(Order::Foreground, id));
        }
        let mut child = ui.new_child(builder);
        let content = |ui: &mut Ui| {
            let (rect, _) = ui.allocate_exact_size(rect.size(), Sense::hover());
            // Its own id, the same whether the item lies in the grid or in the air, so
            // scroll areas and the like inside keep their state.
            let mut ui = ui.new_child(
                UiBuilder::new()
                    .scope_id(id.with("content"))
                    .max_rect(rect)
                    .layout(egui::Layout::top_down(Align::Min)),
            );
            ui.shrink_clip_rect(rect.expand(1.0));
            add_contents(&mut ui)
        };
        let inner = if self.movable {
            Draggable::new(id, Moving(self.key.clone()))
                .group(group)
                .style(style.drag.clone())
                .place(Place::Collapse)
                .show(&mut child, content)
                .inner
        } else {
            content(&mut child)
        };
        if ui.is_enabled() && (!busy || resizing.is_some()) {
            for edge in &self.resize_edges {
                self.resize_by(&child, *edge, id, rect, &cells, &style);
            }
            if self.resize_edges.contains(&Edge::BottomRight)
                && (resizing.is_some() || child.rect_contains_pointer(rect))
            {
                grip(&child, rect, style.grip_color);
            }
        }
        let response = ui.interact(rect, id.with("egcpkg_grid_layout::cells"), Sense::hover());
        GridItemResponse { inner, response }
    }

    /// Lets the user take hold of `edge`.
    fn resize_by(
        &self,
        ui: &Ui,
        edge: Edge,
        id: Id,
        rect: Rect,
        cells: &Cells,
        style: &GridLayoutStyle,
    ) {
        let handle = id.with(("egcpkg_grid_layout::resize", edge));
        let response = ui
            .interact(edge.grab_rect(rect, style.edge_size), handle, Sense::drag())
            .on_hover_and_drag_cursor(edge.cursor());
        if !response.drag_started() {
            return;
        }
        let ctx = ui.ctx();
        let pointer = ctx
            .input(|i| i.pointer.press_origin())
            .or(ctx.pointer_interact_pos())
            .unwrap_or(rect.max);
        drawing(ctx, |stack| {
            if let Some(grid) = stack.last_mut() {
                grid.resize = Some(Resize {
                    key: self.key.clone(),
                    handle,
                    edge,
                    start: grid.placed[&self.key],
                    grab: pointer - cells.origin,
                    pointer,
                    limits: self.limits,
                });
            }
        });
    }
}

/// Two slanted lines in the bottom right corner of `rect`.
fn grip(ui: &Ui, rect: Rect, color: Color32) {
    let corner = rect.max - Vec2::splat(4.0);
    for length in [4.0, 8.0] {
        ui.painter().line_segment(
            [corner - vec2(length, 0.0), corner - vec2(0.0, length)],
            Stroke::new(1.0, color),
        );
    }
}

/// The payload of an item being moved: its key.
struct Moving(String);

/// The sizes the user can give an item, in cells.
#[derive(Clone, Copy, Debug)]
struct Limits {
    min: [u32; 2],
    max: [u32; 2],
}

/// How many parts a cell is divided into while items slide. A spring comes to rest within
/// a hundredth of a unit, which must be too little to see.
const FINE: f32 = 100.0;

/// The cells of `p`, in fine cells.
fn in_fine_cells(p: Placement) -> Rect {
    let fine = |x: u32, y: u32| vec2(x as f32, y as f32) * FINE;
    Rect::from_min_size(fine(p.x, p.y).to_pos2(), fine(p.w, p.h))
}

/// Where cells are on screen.
#[derive(Clone, Copy, Debug)]
struct Cells {
    origin: Pos2,
    /// From one cell to the next: its size and the gap after it.
    step: Vec2,
    gap: Vec2,
}
impl Cells {
    /// Where `at`, in fine cells, is on screen.
    fn rect_of(&self, at: Rect) -> Rect {
        let step = self.step / FINE;
        Rect::from_min_size(
            self.origin + at.min.to_vec2() * step,
            (at.size() * step - self.gap).max(Vec2::ZERO),
        )
    }
    fn rect(&self, p: Placement) -> Rect {
        self.rect_of(in_fine_cells(p))
    }
    /// The opposite of [`rect_of`](Self::rect_of).
    fn in_cells(&self, rect: Rect) -> Rect {
        let step = self.step / FINE;
        Rect::from_min_size(
            ((rect.min - self.origin) / step).to_pos2(),
            (rect.size() + self.gap) / step,
        )
    }
    /// The cell whose top left corner is nearest.
    fn nearest(&self, pos: Pos2) -> [u32; 2] {
        let cell = (pos - self.origin) / self.step;
        [cell.x, cell.y].map(|v| v.round().max(0.0) as u32)
    }
    fn height(&self, rows: u32) -> f32 {
        (rows as f32 * self.step.y - self.gap.y).max(0.0)
    }
}

/// An item being resized.
#[derive(Clone, Debug)]
struct Resize {
    key: String,
    /// What the pointer holds.
    handle: Id,
    edge: Edge,
    start: Placement,
    /// Where the pointer took hold, from the grid's origin, so it holds while the grid
    /// scrolls.
    grab: Vec2,
    pointer: Pos2,
    limits: Limits,
}
impl Resize {
    /// Where the item is drawn, following the pointer, and the cells nearest to that.
    fn now(&self, cells: &Cells, columns: u32, pointer: Pos2) -> (Rect, Placement) {
        let start = [
            (self.start.x, self.start.w, columns),
            (self.start.y, self.start.h, u32::MAX),
        ];
        let moved = (pointer - cells.origin - self.grab) / cells.step;
        let mut at = [0.0; 4];
        let mut out = [0; 4];
        for (axis, (pos, size, end)) in start.into_iter().enumerate() {
            let side = self.edge.direction()[axis];
            let far = pos + size;
            // How much room there is on the side that moves.
            let room = if side < 0 {
                far
            } else {
                end.saturating_sub(pos)
            };
            let most = self.limits.max[axis].min(room).max(1);
            let least = self.limits.min[axis].min(most);
            let wanted = size as f32 + moved[axis] * f32::from(side);
            let (drawn, cells) = if side == 0 {
                (size as f32, size)
            } else {
                let drawn = wanted.clamp(least as f32, most as f32);
                (drawn, (drawn.round() as u32).clamp(least, most))
            };
            let from_end = side < 0;
            at[axis] = if from_end {
                far as f32 - drawn
            } else {
                pos as f32
            };
            at[axis + 2] = drawn;
            out[axis] = if from_end { far - cells } else { pos };
            out[axis + 2] = cells;
        }
        let [x, y, w, h] = out;
        let [left, top, width, height] = at.map(|v| v * FINE);
        let at = Rect::from_min_size(pos2(left, top), vec2(width, height));
        (cells.rect_of(at), Placement::new(x, y, w, h))
    }
}

/// What a grid remembers from one pass to the next.
#[derive(Clone, Default)]
struct Memory {
    /// The items drawn; `None` before the first time.
    drawn: Option<BTreeSet<String>>,
    resize: Option<Resize>,
}

/// A grid being drawn.
#[derive(Clone)]
struct Drawing {
    id: Id,
    group: String,
    columns: u32,
    cells: Cells,
    style: GridLayoutStyle,
    placed: Placed,
    /// Where items that were not drawn last time go back to.
    layout: Layout,
    /// The item being resized, and where it is drawn.
    resizing: Option<(String, Rect)>,
    resize: Option<Resize>,
    /// An item is held.
    busy: bool,
    drawn: BTreeSet<String>,
    /// Items the layout does not know.
    added: Vec<String>,
}
/// The grids being drawn, the innermost last.
fn drawing<T>(ctx: &Context, f: impl FnOnce(&mut Vec<Drawing>) -> T) -> T {
    ctx.data_mut(|d| f(d.get_temp_mut_or_default(Id::unique("egcpkg_grid_layout::drawing"))))
}
/// What an item needs to draw itself.
struct Slot {
    id: Id,
    group: String,
    cells: Cells,
    style: GridLayoutStyle,
    placement: Placement,
    resizing: Option<Rect>,
    busy: bool,
}
impl Drawing {
    fn slot(&mut self, item: &GridItem) -> Slot {
        let placement = match self.placed.get(&item.key) {
            Some(p) => *p,
            None => {
                let p = match self.layout.get(&item.key) {
                    // Drawn again: the next pass makes room for it.
                    Some(p) => p.fit(self.columns),
                    None => {
                        self.added.push(item.key.clone());
                        layout::append(&self.placed, self.columns, item.default_size)
                    }
                };
                self.placed.insert(item.key.clone(), p);
                p
            }
        };
        self.drawn.insert(item.key.clone());
        Slot {
            id: self.id.with(("egcpkg_grid_layout::item", &item.key)),
            group: self.group.clone(),
            cells: self.cells,
            style: self.style.clone(),
            placement,
            resizing: self
                .resizing
                .as_ref()
                .filter(|(key, _)| *key == item.key)
                .map(|(_, rect)| *rect),
            busy: self.busy,
        }
    }
}
