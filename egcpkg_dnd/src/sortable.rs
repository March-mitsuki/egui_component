//! A list whose [`draggable`](crate::draggable) items can be reordered, or moved in from
//! another list of the same group.
//!
//! The items are the draggables of the same group drawn inside it, in drawing order. The
//! list runs along the `Ui`'s main direction, so put it in a horizontal layout to sort
//! sideways. While an item is dragged, its place closes and the list opens a gap where it
//! would land, sliding the other items aside. It reports where an item was dropped;
//! moving the data is the caller's.
use egui::{Color32, CornerRadius, Id, Margin, Pos2, Rect, Stroke, Ui, Vec2, emath::easing};
use std::sync::Arc;

use crate::Lifted;

/// How a [`Sortable`] looks and moves.
#[derive(Clone, Debug, PartialEq)]
pub struct SortableStyle {
    /// Seconds a gap takes to open or close. `0.0` moves the items at once.
    pub animation_time: f32,
    pub inner_margin: Margin,
    pub corner_radius: CornerRadius,
    pub fill: Color32,
    /// The outline while nothing it accepts is dragged.
    pub stroke: Stroke,
    /// The outline while something it accepts is dragged elsewhere.
    pub active_stroke: Stroke,
    /// The outline while something it accepts is over it.
    pub hover_stroke: Stroke,
    /// In a scroll area, how near the edge of the view an item must be held for the
    /// list to scroll toward it.
    pub auto_scroll_edge: f32,
    /// How fast the list scrolls, in points per second, with the item at the edge.
    /// `0.0` never scrolls.
    pub auto_scroll_speed: f32,
}
impl SortableStyle {
    /// Starts a [`SortableStyleBuilder`]; its `build(ui)` gives the theme's `SortableStyle`, light or dark as `ui` is.
    pub fn builder() -> SortableStyleBuilder {
        SortableStyleBuilder::default()
    }
}

/// From the theme `ui` draws with. `framed`: a framed list, outlined like a
/// [`droppable`](crate::droppable) so the user sees where an item can go; without, a
/// list with no frame or outline, such as a row of columns that are framed themselves.
#[derive(Clone, Debug, Default)]
#[must_use]
pub struct SortableStyleBuilder {
    framed: bool,
}

impl SortableStyleBuilder {
    /// With a frame around the list; plain unless set.
    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }

    /// The `SortableStyle` from the theme set with `egui_component::set_theme`, light or dark as `ui` is.
    pub fn build(self, ui: &Ui) -> SortableStyle {
        let framed = self.framed;
        let theme = egui_component::theme::current(ui);
        let accent = theme.colors.primary.normal();
        let framed_style = SortableStyle {
            animation_time: 0.15,
            inner_margin: Margin::same(8),
            corner_radius: CornerRadius::same(theme.corner_radius.md as u8),
            fill: theme.colors.bg.subtle,
            stroke: Stroke::new(1.0, theme.colors.gray.border()),
            active_stroke: Stroke::new(1.0, accent),
            hover_stroke: Stroke::new(2.0, accent),
            auto_scroll_edge: 48.0,
            auto_scroll_speed: 800.0,
        };
        if framed {
            framed_style
        } else {
            SortableStyle {
                inner_margin: Margin::ZERO,
                corner_radius: CornerRadius::ZERO,
                fill: Color32::TRANSPARENT,
                stroke: Stroke::NONE,
                active_stroke: Stroke::NONE,
                hover_stroke: Stroke::NONE,
                ..framed_style
            }
        }
    }
}

/// What the builder passes to the drawing below.
#[derive(Clone, Copy, Debug, Default)]
struct Options<'a> {
    /// Accepts payloads of this group only, and its items are the draggables of this
    /// group. Default `""`.
    group: &'a str,
    /// Accepts nothing. Its items may still be dragged elsewhere unless they are disabled.
    disabled: bool,
}

/// An item dropped on a sortable.
#[derive(Debug)]
pub struct Move<P> {
    pub payload: Arc<P>,
    /// The item's index in this list, when it came from this list.
    pub from: Option<usize>,
    /// Where the item goes, counted in the list without it: remove the item from where it
    /// was, then insert it at `index`. Within one list, [`move_within`] does both.
    pub index: usize,
}

/// What a [`Sortable`] did this frame.
pub struct SortableResponse<P, R> {
    pub inner: R,
    pub response: egui::Response,
    /// Something it accepts is over it.
    pub hovered: bool,
    /// The item dropped on it this frame.
    pub moved: Option<Move<P>>,
}

/// A list whose [`Draggable`](crate::draggable::Draggable)s of the same
/// [`group`](Self::group), drawn inside it, are its items, and which accepts a `P` of that
/// group. `id` tells nested lists apart; give each list its own.
///
/// The list is framed by its style and outlined while an item it accepts is dragged, and
/// more strongly while one is over it. Inside a scroll area, an item held near the edge
/// of the view scrolls the list toward it. Running top down, it is as wide as the space
/// available; its height is what its content makes it, so give an empty list room to
/// drop into, such as a minimum height. In a disabled `Ui`, as with
/// `ui.add_enabled_ui(false, ..)`, it accepts nothing, and its items cannot be dragged.
///
/// The items should be drawn one after another in the list's direction, each straight
/// in the list's `Ui` or in a `Ui` of the same direction: a gap opens in the `Ui` the
/// item is drawn in.
///
/// ```ignore
/// let r = Sortable::new(Id::unique("todo")).group("cards").show::<u64, _>(ui, |ui| {
///     for card in &cards {
///         Draggable::new(Id::unique(("card", card.id)), card.id).group("cards")
///             .show(ui, |ui| ui.label(&card.title));
///     }
/// });
/// if let Some(moved) = r.moved
///     && let Some(from) = moved.from
/// {
///     sortable::move_within(&mut cards, from, moved.index);
/// }
/// ```
pub struct Sortable {
    id: Id,
    group: String,
    style: Option<SortableStyle>,
}
impl Sortable {
    pub fn new(id: Id) -> Self {
        Self {
            id,
            group: String::new(),
            style: None,
        }
    }
    /// Accepts payloads of this group only, and its items are the draggables of this
    /// group. Default `""`.
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = group.into();
        self
    }
    /// The look; framed from the theme when not set.
    pub fn style(mut self, style: SortableStyle) -> Self {
        self.style = Some(style);
        self
    }
    pub fn show<P, R>(
        self,
        ui: &mut Ui,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> SortableResponse<P, R>
    where
        P: Send + Sync + 'static,
    {
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| SortableStyle::builder().framed(true).build(ui));
        let options = Options {
            group: &self.group,
            disabled: !ui.is_enabled(),
        };
        render(ui, self.id, style, options, add_contents)
    }
}

fn render<P, R>(
    ui: &mut Ui,
    id: Id,
    style: SortableStyle,
    options: Options<'_>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> SortableResponse<P, R>
where
    P: Send + Sync + 'static,
{
    let ctx = ui.ctx().clone();
    let axis = Axis::of(ui);
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Vec<Collecting>>(stack_id())
            .push(Collecting {
                id,
                group: options.group.to_owned(),
                enabled: !options.disabled,
                axis,
                time: style.animation_time,
                items: vec![],
                shift: 0.0,
                hidden_at: None,
            })
    });
    let egui::InnerResponse { inner, response } = egui::Frame::new()
        .inner_margin(style.inner_margin)
        .corner_radius(style.corner_radius)
        .fill(style.fill)
        .show(ui, |ui| {
            // As wide as the space available, so even an empty list is easy to drop on.
            if !axis.horizontal {
                ui.set_min_width(ui.available_width());
            }
            add_contents(ui)
        });
    let items = ctx
        .data_mut(|d| {
            d.get_temp_mut_or_default::<Vec<Collecting>>(stack_id())
                .pop()
        })
        .filter(|list| list.id == id)
        .expect("sortable lists are collected in drawing order")
        .items;

    let dragged = (!options.disabled)
        .then(|| crate::Dragged::<P>::current(&ctx, options.group))
        .flatten();
    let drop = dragged.as_ref().and_then(|dragged| {
        let pointer = ctx.pointer_interact_pos()?;
        let others = items
            .iter()
            .filter(|(item, _)| *item != dragged.source)
            .count();
        count(&ctx, id, Some(others));
        if !response.contains_pointer() {
            return None;
        }
        // Counted on the items where they rest, without the gaps, so the index does not
        // change as the items slide.
        let index = items
            .iter()
            .filter(|(item, rect)| *item != dragged.source && axis.before(rect.center(), pointer))
            .count();
        targets(&ctx, |t| {
            t.current.get_or_insert((id, index));
        });
        Some(index)
    });
    if dragged.is_some() {
        auto_scroll(ui, &axis, response.rect, &style);
    }
    let stroke = match (&dragged, drop) {
        (_, Some(_)) => style.hover_stroke,
        (Some(_), None) => style.active_stroke,
        (None, None) => style.stroke,
    };
    ui.painter().rect_stroke(
        response.rect,
        style.corner_radius,
        stroke,
        egui::StrokeKind::Inside,
    );
    let moved = dragged
        .zip(drop)
        .filter(|_| crate::released(&ctx))
        .map(|(dragged, index)| Move {
            payload: dragged.value.clone(),
            from: items.iter().position(|(item, _)| *item == dragged.source),
            index,
        });
    SortableResponse {
        inner,
        response,
        hovered: drop.is_some(),
        moved,
    }
}

/// Scrolls the scroll area around the list while an item is held near the edge of its
/// view, or just past it, toward the part of the list that is hidden there.
fn auto_scroll(ui: &Ui, axis: &Axis, list: Rect, style: &SortableStyle) {
    let Some(pointer) = ui.ctx().pointer_interact_pos() else {
        return;
    };
    let view = list.intersect(ui.clip_rect());
    if style.auto_scroll_speed <= 0.0 || !view.is_positive() {
        return;
    }
    // Across the list, the item must be over it.
    let (across, along) = if axis.horizontal {
        (view.y_range(), view.x_range())
    } else {
        (view.x_range(), view.y_range())
    };
    let (list_start, list_end) = if axis.horizontal {
        (list.min.x, list.max.x)
    } else {
        (list.min.y, list.max.y)
    };
    let (p_across, p) = if axis.horizontal {
        (pointer.y, pointer.x)
    } else {
        (pointer.x, pointer.y)
    };
    if !across.contains(p_across) {
        return;
    }
    let edge = style.auto_scroll_edge.min(along.span() / 3.0);
    // How far into the edge zone, 0 to 1, and which way: up or left is positive.
    let depth = |into: f32| (into / edge).clamp(0.0, 1.0);
    let toward = if p < along.min + edge && p > along.min - edge && list_start < along.min {
        depth(along.min + edge - p)
    } else if p > along.max - edge && p < along.max + edge && list_end > along.max {
        -depth(p - (along.max - edge))
    } else {
        return;
    };
    let dt = ui.ctx().input(|i| i.stable_dt).min(0.1);
    let delta = toward * style.auto_scroll_speed * dt;
    let delta = if axis.horizontal {
        Vec2::new(delta, 0.0)
    } else {
        Vec2::new(0.0, delta)
    };
    ui.scroll_with_delta_animation(delta, egui::style::ScrollAnimation::none());
    ui.ctx().request_repaint();
}

/// Moves the item at `from` so that it ends up at `index`, as [`Move::index`] counts.
pub fn move_within<T>(items: &mut Vec<T>, from: usize, index: usize) {
    let item = items.remove(from);
    items.insert(index.min(items.len()), item);
}

/// A sortable being drawn: its items so far. Draggables report to the innermost list of
/// their group.
#[derive(Clone)]
struct Collecting {
    id: Id,
    group: String,
    enabled: bool,
    axis: Axis,
    time: f32,
    /// Each item's id and where it rests, without the gaps.
    items: Vec<(Id, Rect)>,
    /// How far the items drawn so far have moved from where they rest, along the list.
    shift: f32,
    /// Where the lifted item's place is, when it was the last item drawn.
    hidden_at: Option<f32>,
}
fn stack_id() -> Id {
    Id::unique("egcpkg_dnd::sortables")
}

/// Where the lifted item lands: the list under the pointer last frame, else its home.
#[derive(Clone, Default)]
struct Targets {
    pass: u64,
    current: Option<(Id, usize)>,
    previous: Option<(Id, usize)>,
}
fn targets<T>(ctx: &egui::Context, f: impl FnOnce(&mut Targets) -> T) -> T {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| {
        let t = d.get_temp_mut_or_default::<Targets>(Id::unique("egcpkg_dnd::targets"));
        if t.pass != pass {
            t.previous = if t.pass + 1 == pass { t.current } else { None };
            t.current = None;
            t.pass = pass;
        }
        f(t)
    })
}
/// The number of items a list had last frame without the dragged one; sets it when
/// `set` is given.
fn count(ctx: &egui::Context, list: Id, set: Option<usize>) -> usize {
    let id = list.with("egcpkg_dnd::count");
    match set {
        Some(n) => {
            ctx.data_mut(|d| d.insert_temp(id, n));
            n
        }
        None => ctx.data(|d| d.get_temp(id)).unwrap_or(0),
    }
}

/// An item of a list being drawn, between [`item_start`] and [`item_end`].
pub(crate) struct Item {
    pub(crate) list: Id,
    /// Its index, counted without the lifted item.
    pub(crate) index: usize,
    /// The lifted item it makes room for, if it belongs in this list.
    lifted: Option<(Lifted, Option<(Id, usize)>)>,
}

/// The innermost list of `group` being drawn.
fn innermost<T>(
    ctx: &egui::Context,
    group: &str,
    f: impl FnOnce(&mut Collecting) -> T,
) -> Option<T> {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Vec<Collecting>>(stack_id())
            .iter_mut()
            .rev()
            .find(|list| list.group == group)
            .map(f)
    })
}
fn list_mut<T>(ctx: &egui::Context, id: Id, f: impl FnOnce(&mut Collecting) -> T) -> Option<T> {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Vec<Collecting>>(stack_id())
            .iter_mut()
            .rev()
            .find(|list| list.id == id)
            .map(f)
    })
}

/// The gap a lifted item takes in `ui`: its length and the spacing after it.
fn gap(ui: &Ui, axis: &Axis, lifted: &Lifted) -> f32 {
    axis.length(lifted.size) + axis.length(ui.spacing().item_spacing)
}
/// Animates a gap of `lifted` at `key` toward open or closed.
fn animate(ui: &Ui, key: Id, open: bool, time: f32, size: f32) -> f32 {
    ui.ctx()
        .animate_bool_with_time_and_easing(key, open, time, easing::cubic_out)
        * size
}

/// Called by a draggable before it draws: opens the gap before it, if the lifted item
/// lands there.
pub(crate) fn item_start(ui: &mut Ui, group: &str, id: Id) -> Option<Item> {
    let ctx = ui.ctx().clone();
    // Not in the frame it is lifted in: its place has not closed yet.
    let lifted = Lifted::current(&ctx)
        .filter(|l| l.group == group && l.id != id && l.since < ctx.cumulative_pass_nr());
    let skip = lifted.as_ref().map(|l| l.id);
    let (list, index, enabled, axis, time, hidden_at) = innermost(&ctx, group, |list| {
        let index = list
            .items
            .iter()
            .filter(|(item, _)| Some(*item) != skip)
            .count();
        let hidden_at = list.hidden_at.take();
        (
            list.id,
            index,
            list.enabled,
            list.axis,
            list.time,
            hidden_at,
        )
    })?;
    let Some(lifted) = lifted.filter(|_| enabled) else {
        return Some(Item {
            list,
            index,
            lifted: None,
        });
    };
    if let Some(at) = hidden_at {
        // The lifted item's place may keep its spacing, when it sits in a Ui of its own:
        // step back over it, so the place closes all the way. This only undoes what the
        // place left, so the items stay where `shift` says.
        let leftover = axis.forward(ui.cursor()) - at;
        if leftover != 0.0 {
            ui.add_space(-leftover);
        }
    }
    let target = targets(&ctx, |t| t.previous).or(lifted.home);
    let open = target == Some((list, index));
    let key = id.with(("egcpkg_dnd::gap", lifted.generation));
    let space = animate(ui, key, open, time, gap(ui, &axis, &lifted));
    if space > 0.0 {
        ui.add_space(space);
    }
    list_mut(&ctx, list, |l| l.shift += space);
    Some(Item {
        list,
        index,
        lifted: Some((lifted, target)),
    })
}
/// Called by a draggable once it is drawn: records where it rests, and opens the gap
/// after it if the lifted item lands at the end of the list.
pub(crate) fn item_end(ui: &mut Ui, item: Item, id: Id, rect: Rect) {
    let ctx = ui.ctx().clone();
    let Some((axis, shift)) = list_mut(&ctx, item.list, |l| (l.axis, l.shift)) else {
        return;
    };
    let rest = rect.translate(-axis.vector(shift));
    list_mut(&ctx, item.list, |l| l.items.push((id, rest)));
    let Some((lifted, target)) = item.lifted else {
        return;
    };
    let time = list_mut(&ctx, item.list, |l| l.time).unwrap_or(0.0);
    let last = item.index + 1 == count(&ctx, item.list, None);
    let open = last && target == Some((item.list, item.index + 1));
    let key = id.with(("egcpkg_dnd::gap_after", lifted.generation));
    let space = animate(ui, key, open, time, gap(ui, &axis, &lifted));
    if space > 0.0 {
        // The cursor is already past the spacing after the item: the gap ends where the
        // lifted item would, so the list grows by exactly the gap.
        ui.add_space(space - axis.length(ui.spacing().item_spacing));
    }
    list_mut(&ctx, item.list, |l| l.shift += space);
}

/// Called by the lifted draggable instead of drawing in place. Closes its place in its
/// list, and tells whether it is in one.
pub(crate) fn hidden(ui: &mut Ui, group: &str, id: Id, lifted: &Lifted) -> bool {
    let ctx = ui.ctx().clone();
    let found = innermost(&ctx, group, |list| {
        let index = list.items.iter().filter(|(item, _)| *item != id).count();
        let axis = list.axis;
        let rest = Rect::from_min_size(
            axis.start(ui.cursor()) - axis.vector(list.shift),
            lifted.size,
        );
        list.items.push((id, rest));
        list.hidden_at = Some(axis.forward(ui.cursor()));
        (list.id, index, axis)
    });
    let Some((list, index, axis)) = found else {
        return false;
    };
    let closed = gap(ui, &axis, lifted);
    list_mut(&ctx, list, |l| l.shift -= closed);
    Lifted {
        home: Some((list, index)),
        ..lifted.clone()
    }
    .store(&ctx);
    true
}

/// The direction items run in: the layout's main direction.
#[derive(Clone, Copy)]
struct Axis {
    horizontal: bool,
    /// Right to left, or bottom up: later items come first on screen.
    reversed: bool,
}
impl Axis {
    fn of(ui: &Ui) -> Self {
        use egui::Direction::*;
        let dir = ui.layout().main_dir();
        Self {
            horizontal: dir.is_horizontal(),
            reversed: matches!(dir, RightToLeft | BottomUp),
        }
    }
    fn along(&self, pos: Pos2) -> f32 {
        if self.horizontal { pos.x } else { pos.y }
    }
    /// Whether an item centred at `center` comes before `pointer` in list order.
    fn before(&self, center: Pos2, pointer: Pos2) -> bool {
        let (c, p) = (self.along(center), self.along(pointer));
        if self.reversed { c > p } else { c < p }
    }
    /// A length along the list.
    fn length(&self, size: Vec2) -> f32 {
        if self.horizontal { size.x } else { size.y }
    }
    /// A distance along the list, in screen space.
    fn vector(&self, distance: f32) -> Vec2 {
        let d = if self.reversed { -distance } else { distance };
        if self.horizontal {
            Vec2::new(d, 0.0)
        } else {
            Vec2::new(0.0, d)
        }
    }
    /// Where a `Ui`'s cursor is, as a distance along the list.
    fn forward(&self, cursor: Rect) -> f32 {
        let at = self.along(self.start(cursor));
        if self.reversed { -at } else { at }
    }
    /// The corner of a `Ui`'s cursor that the next item starts from.
    fn start(&self, cursor: Rect) -> Pos2 {
        match (self.horizontal, self.reversed) {
            (true, true) => Pos2::new(cursor.max.x, cursor.min.y),
            (false, true) => Pos2::new(cursor.min.x, cursor.max.y),
            _ => cursor.min,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::move_within;

    #[test]
    fn move_within_removes_then_inserts_at_the_index_counted_without_the_item() {
        let mut items = vec!['a', 'b', 'c', 'd'];
        move_within(&mut items, 0, 2);
        assert_eq!(items, ['b', 'c', 'a', 'd']);
        move_within(&mut items, 3, 0);
        assert_eq!(items, ['d', 'b', 'c', 'a']);
        move_within(&mut items, 1, 9);
        assert_eq!(items, ['d', 'c', 'a', 'b'], "an index past the end appends");
    }
}
