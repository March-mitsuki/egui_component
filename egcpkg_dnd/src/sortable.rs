//! A list whose [`draggable`](crate::draggable) items can be reordered, or moved in from
//! another list of the same group.
//!
//! The items are the draggables of the same group drawn inside it, in drawing order. The
//! list runs along the `Ui`'s main direction, so put it in a horizontal layout to sort
//! sideways. It reports where an item was dropped; moving the data is the caller's.
use egui::{Id, Pos2, Rect, Stroke, Ui};
use egui_component::theme::Theme;
use std::sync::Arc;

#[derive(Clone, Copy, Debug)]
pub struct Style {
    /// The line drawn where a dragged item would land.
    pub indicator: Stroke,
}
impl Style {
    pub fn new(theme: &Theme) -> Self {
        Self {
            indicator: Stroke::new(2.0, theme.colors.primary.normal()),
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Options<'a> {
    /// Accepts payloads of this group only, and its items are the draggables of this
    /// group. Default `""`.
    pub group: &'a str,
    /// Accepts nothing. Its items may still be dragged elsewhere unless they are disabled.
    pub disabled: bool,
}
impl<'a> Options<'a> {
    pub fn group(mut self, group: &'a str) -> Self {
        self.group = group;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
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

pub struct Response<P, R> {
    pub inner: R,
    pub response: egui::Response,
    /// Something it accepts is over it.
    pub hovered: bool,
    /// The item dropped on it this frame.
    pub moved: Option<Move<P>>,
}

/// Draws `add_contents`, whose draggables of `options.group` are the list's items, and
/// accepts a `P` of that group. `id` tells nested lists apart; give each list its own.
/// An empty list is only as large as `add_contents` makes it, so give it room to drop
/// into, such as a minimum height.
pub fn render<P, R>(
    ui: &mut Ui,
    id: Id,
    style: Style,
    options: Options<'_>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> Response<P, R>
where
    P: Send + Sync + 'static,
{
    let ctx = ui.ctx().clone();
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Vec<Collecting>>(stack_id())
            .push(Collecting {
                id,
                group: options.group.to_owned(),
                items: vec![],
            })
    });
    let egui::InnerResponse { inner, response } = ui.scope(add_contents);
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
    let (Some(dragged), Some(pointer)) = (dragged, ctx.pointer_interact_pos()) else {
        return Response {
            inner,
            response,
            hovered: false,
            moved: None,
        };
    };
    if !response.contains_pointer() {
        return Response {
            inner,
            response,
            hovered: false,
            moved: None,
        };
    }
    let from = items.iter().position(|(item, _)| *item == dragged.source);
    let others: Vec<Rect> = items
        .iter()
        .filter(|(item, _)| *item != dragged.source)
        .map(|(_, rect)| *rect)
        .collect();
    let axis = Axis::of(ui);
    let index = others
        .iter()
        .filter(|rect| axis.before(rect.center(), pointer))
        .count();
    ui.painter().line_segment(
        axis.indicator(&others, index, response.rect, ui),
        style.indicator,
    );
    let moved = crate::released(&ctx).then(|| Move {
        payload: dragged.value.clone(),
        from,
        index,
    });
    Response {
        inner,
        response,
        hovered: true,
        moved,
    }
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
    items: Vec<(Id, Rect)>,
}
fn stack_id() -> Id {
    Id::unique("egcpkg_dnd::sortables")
}
/// Called by each draggable once it is drawn.
pub(crate) fn report(ctx: &egui::Context, group: &str, id: Id, rect: Rect) {
    ctx.data_mut(|d| {
        if let Some(list) = d
            .get_temp_mut_or_default::<Vec<Collecting>>(stack_id())
            .iter_mut()
            .rev()
            .find(|list| list.group == group)
        {
            list.items.push((id, rect));
        }
    });
}

/// The direction items run in: the layout's main direction.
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
    /// Where an item's span starts and ends, in list order along the axis.
    fn span(&self, rect: &Rect) -> (f32, f32) {
        let (min, max) = if self.horizontal {
            (rect.min.x, rect.max.x)
        } else {
            (rect.min.y, rect.max.y)
        };
        if self.reversed {
            (max, min)
        } else {
            (min, max)
        }
    }
    /// The line marking a drop before item `index` of `items`.
    fn indicator(&self, items: &[Rect], index: usize, area: Rect, ui: &Ui) -> [Pos2; 2] {
        let gap = if self.horizontal {
            ui.spacing().item_spacing.x
        } else {
            ui.spacing().item_spacing.y
        } / 2.0;
        let step = if self.reversed { -gap } else { gap };
        let at = match (index.checked_sub(1).map(|i| &items[i]), items.get(index)) {
            (Some(before), Some(after)) => (self.span(before).1 + self.span(after).0) / 2.0,
            (Some(before), None) => self.span(before).1 + step,
            (None, Some(after)) => self.span(after).0 - step,
            (None, None) => self.span(&area).0,
        };
        let cross = items.iter().fold(Rect::NOTHING, |all, r| all.union(*r));
        let cross = if items.is_empty() { area } else { cross };
        if self.horizontal {
            [Pos2::new(at, cross.min.y), Pos2::new(at, cross.max.y)]
        } else {
            [Pos2::new(cross.min.x, at), Pos2::new(cross.max.x, at)]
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
