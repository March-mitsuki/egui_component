//! A list that draws only the rows near the visible part of the surrounding scroll area.
//!
//! Put it in any vertical scroll area: this crate's `scroll_area`, an `egui::ScrollArea`,
//! or a component's own. It reads the viewport from the clip rect, so other content may
//! come before and after it, and one scroll area may hold several lists.
//!
//! Rows are told apart by key, like ECML's `e-for`. Each row's height is measured when it
//! is drawn and kept by key; a row never drawn is estimated from the measured ones. The
//! rows out of view take their space in one `add_space`, so the scrollbar spans them all.
//!
//! When rows above the view change height, for example a row is measured for the first
//! time or rows are inserted at the top, the list scrolls by the change so what is in view
//! does not move. This is CSS's scroll anchoring. It needs this crate's `scroll_area` (or
//! ECML's `<scroll_area>`), which can be moved within a frame; in other scroll areas the
//! list does not anchor. While that scroll area follows the bottom
//! (`Options::stick_to_bottom`), the list keeps the bottom in view instead.
//!
//! The row holding keyboard focus is drawn even out of view, so it keeps its focus.
//!
//! The list stacks rows top-down; place it in a top-down layout. For rows of one height,
//! `egui::ScrollArea::show_rows` is simpler.
use egui::{Id, Rangef, Ui, UiBuilder};
use std::collections::HashMap;

/// Behavior of [`render`].
#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// How far past each edge of the view rows are still drawn, in points.
    pub overscan: f32,
    /// The height of a row before any row is measured.
    pub estimated_height: f32,
    /// Keep what is in view still when rows above it change height. Only in this crate's
    /// `scroll_area`; elsewhere it has no effect.
    pub anchor: bool,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            overscan: 120.0,
            estimated_height: 24.0,
            anchor: true,
        }
    }
}
impl Options {
    pub fn overscan(mut self, overscan: f32) -> Self {
        self.overscan = overscan.max(0.0);
        self
    }

    pub fn estimated_height(mut self, height: f32) -> Self {
        self.estimated_height = height.max(0.0);
        self
    }

    pub fn anchor(mut self, anchor: bool) -> Self {
        self.anchor = anchor;
        self
    }
}

/// Draws `rows`, calling `row` only for those near the view.
///
/// `key` names each row; keys must be unique within the list. A row's widgets are under
/// an id made from its key, so their state stays with the row as rows come and go.
///
/// ```ignore
/// scroll_area::render(ui, "messages", ScrollAxes::Vertical, |ui| {
///     virtual_list::render(
///         ui,
///         "messages",
///         virtual_list::Options::default(),
///         &messages,
///         |m| m.id,
///         |ui, m| { ui.label(&m.text); },
///     );
/// }, scroll_area::Style::new(theme), Default::default());
/// ```
pub fn render<T, K: egui::AsIdSalt>(
    ui: &mut Ui,
    id_salt: impl egui::AsIdSalt,
    options: Options,
    rows: impl IntoIterator<Item = T>,
    key: impl Fn(&T) -> K,
    mut row: impl FnMut(&mut Ui, T),
) -> egui::Response {
    ui.scope_builder(UiBuilder::new().id_salt(id_salt), |ui| {
        let mut window = Window::begin(ui, options);
        for item in rows {
            let id = window.id.with(key(&item));
            if window.skip(ui, id) {
                continue;
            }
            ui.push_id(id, |ui| row(ui, item));
            window.drawn(ui, id);
        }
        window.end(ui);
    })
    .response
}

/// What a list keeps between passes, in egui memory under the list's id.
#[derive(Clone, Default)]
struct Cache {
    rows: HashMap<Id, Entry>,
    /// The average advance of the measured rows, for rows never drawn.
    average: Option<f32>,
    /// The rows drawn on the last pass and their tops relative to the list's top, as laid
    /// out without corrections; the anchors of this pass.
    drawn: HashMap<Id, f32>,
    /// How far the last pass's corrections went beyond what the scroll area was moved by:
    /// the rows in view were drawn that much above their place in the layout.
    unscrolled: f32,
    /// A correction found too late on a discarded pass, applied at the top of the next.
    bias: f32,
    /// Counts passes, to drop rows that left the list.
    generation: u64,
}
#[derive(Clone, Copy)]
struct Entry {
    /// The row's height plus the item spacing after it: how far it moves the cursor.
    advance: f32,
    /// The row held keyboard focus when last drawn.
    focused: bool,
    generation: u64,
}

/// One pass of a list. [`render`] drives it; ECML's `e-for` drives it in a
/// `<virtual_list>`, where several loops may share one.
///
/// Anchoring keeps what is in view still in two steps:
/// - A row drawn above the view whose height changed, such as a row measured for the first
///   time while scrolling up, grows upward: the space after it is changed by the
///   difference, so the rows below it stay.
/// - The first row in view that was drawn on the last pass anchors. Rows inserted, removed
///   or re-estimated above it have moved it; the space before it is changed so it is where
///   it was. The rows drawn before it are above the view, so the gap or overlap left there
///   is not seen. When they were pushed into the view instead, the pass is drawn again
///   with the correction at the list's top.
///
/// The corrections add up to how far the list is drawn off its own layout. The scroll area
/// is moved by that much for the next pass, which then lays the list out whole again.
pub(crate) struct Window {
    id: Id,
    options: Options,
    cache: Cache,
    /// The list's top, so positions survive scrolling.
    start: f32,
    /// The view with the overscan, and without.
    near: Rangef,
    view: Rangef,
    spacing: f32,
    /// Space of skipped rows not yet added; a correction may make it negative.
    pending: f32,
    /// The row being drawn: where it starts, and the advance it was placed with.
    row_top: f32,
    row_advance: f32,
    measured: (f32, usize),
    seen: usize,
    anchored: bool,
    /// Anchoring is on, in a scroll area that can be moved.
    anchoring: bool,
    /// A row drawn before the anchor showed in the view.
    shown_before_anchor: bool,
    /// The pass is drawn again; this one changes nothing the next one anchors to.
    discarding: bool,
    /// The scroll area follows the bottom, from where the content ended last pass.
    following: bool,
    /// How far the rows from here on are drawn above their place in the list's layout.
    correction: f32,
    drawn: HashMap<Id, f32>,
}
impl Window {
    pub(crate) fn begin(ui: &mut Ui, options: Options) -> Self {
        let id = ui.make_persistent_id("virtual_list");
        let mut cache: Cache = ui.data_mut(|d| d.remove_temp(id)).unwrap_or_default();
        cache.generation += 1;
        let bias = std::mem::take(&mut cache.bias);
        let anchoring = options.anchor && super::scroll_area::adjustable(ui);
        let clip = ui.clip_rect();
        let view = Rangef::new(clip.top(), clip.bottom());
        Self {
            id,
            options,
            cache,
            start: ui.cursor().top(),
            near: view.expand(options.overscan),
            view,
            spacing: ui.spacing().item_spacing.y,
            pending: -bias,
            row_top: 0.0,
            row_advance: 0.0,
            measured: (0.0, 0),
            seen: 0,
            anchored: !anchoring,
            anchoring,
            shown_before_anchor: false,
            discarding: false,
            following: super::scroll_area::following(ui),
            correction: bias,
            drawn: HashMap::new(),
        }
    }

    /// Decides whether the row `id` comes next; `false` means draw it now, then call
    /// [`Self::drawn`].
    pub(crate) fn skip(&mut self, ui: &mut Ui, id: Id) -> bool {
        self.seen += 1;
        let entry = self.cache.rows.get_mut(&id).map(|entry| {
            entry.generation = self.cache.generation;
            *entry
        });
        if let Some(entry) = entry {
            self.measured.0 += entry.advance;
            self.measured.1 += 1;
        }
        let advance = entry.map_or_else(|| self.estimate(), |e| e.advance);
        let mut top = ui.cursor().top() + self.pending;
        if !self.anchored
            && let Some(offset) = self.cache.drawn.get(&id)
        {
            // Where the row goes so the rows in view stay: its place in the layout, less
            // the part of the last corrections the scroll area did not take. The first such
            // row in view anchors; out of view, it was scrolled away or is above the rows
            // that matter.
            let kept = self.start + offset - self.cache.unscrolled;
            if kept < self.view.max && kept + advance > self.view.min {
                self.anchored = true;
                let shift = top - kept;
                if shift.abs() > 0.01 {
                    self.pending -= shift;
                    self.correction += shift;
                    top -= shift;
                    // Rows before this one, pushed into view by rows inserted above them,
                    // were drawn in the wrong place: draw the pass again with the
                    // correction at the top. Done anyway, in case egui declines.
                    if self.shown_before_anchor {
                        ui.ctx().request_discard("virtual_list anchoring");
                        if ui.ctx().will_discard() {
                            self.discarding = true;
                            self.cache.bias = self.correction;
                        }
                    }
                }
            }
        }
        let near = top <= self.near.max && top + advance >= self.near.min;
        if near || entry.is_some_and(|e| e.focused) {
            self.flush(ui, 0.0);
            self.row_top = ui.cursor().top();
            self.row_advance = advance;
            false
        } else {
            self.pending += advance;
            true
        }
    }

    /// Records the row `id` just drawn.
    pub(crate) fn drawn(&mut self, ui: &mut Ui, id: Id) {
        let bottom = ui.cursor().top();
        let advance = bottom - self.row_top;
        let focused = ui
            .ctx()
            .memory(|m| m.focused())
            .and_then(|focus| ui.ctx().read_response(focus))
            .is_some_and(|r| (self.row_top..=bottom).contains(&r.rect.center().y));
        if let Some(old) = self.cache.rows.get(&id)
            && old.generation == self.cache.generation
        {
            // Counted in `skip` with its old height.
            self.measured.0 -= old.advance;
            self.measured.1 -= 1;
        }
        self.measured.0 += advance;
        self.measured.1 += 1;
        self.cache.rows.insert(
            id,
            Entry {
                advance,
                focused,
                generation: self.cache.generation,
            },
        );
        if !self.anchored && bottom > self.view.min && self.row_top < self.view.max {
            self.shown_before_anchor = true;
        }
        self.drawn
            .insert(id, self.row_top + self.correction - self.start);
        // Wholly above the view, as placed and as drawn: it grows upward. A row reaching
        // into the view pushes the rows below it instead, as overlapping it would show.
        if self.anchoring
            && self.row_top + self.row_advance.max(advance) - self.spacing <= self.view.min
        {
            let grown = advance - self.row_advance;
            if grown.abs() > 0.01 {
                ui.add_space(-grown);
                self.correction += grown;
            }
        }
    }

    /// Adds the space of the skipped rows at the end of a loop.
    pub(crate) fn finish_rows(&mut self, ui: &mut Ui) {
        // The last row's advance includes spacing that the parent adds after the loop.
        self.flush(ui, self.spacing);
    }

    pub(crate) fn end(mut self, ui: &mut Ui) {
        self.finish_rows(ui);
        // Scroll offsets are whole pixels; the next pass corrects what is left over.
        let ppp = ui.pixels_per_point();
        let scroll = (self.correction * ppp).round() / ppp;
        if !self.discarding {
            self.cache.unscrolled = self.correction;
            self.cache.drawn = std::mem::take(&mut self.drawn);
        }
        if scroll != 0.0 && !self.discarding && super::scroll_area::adjust(ui, scroll) {
            self.cache.unscrolled -= scroll;
        }
        let generation = self.cache.generation;
        if self.cache.rows.len() > self.seen {
            self.cache.rows.retain(|_, e| e.generation == generation);
        }
        // A changed average moves every row never drawn, so the pass drawn again keeps it.
        // While following the bottom those rows are all above the view, and a changed
        // average would move the bottom the scroll area goes to next.
        let keep = self.discarding || self.following && self.cache.average.is_some();
        if self.measured.1 > 0 && !keep {
            self.cache.average = Some(self.measured.0 / self.measured.1 as f32);
        }
        ui.data_mut(|d| d.insert_temp(self.id, self.cache));
    }

    fn estimate(&self) -> f32 {
        self.cache
            .average
            .unwrap_or(self.options.estimated_height + self.spacing)
    }

    /// Adds the pending space, less `less` but then not below zero.
    fn flush(&mut self, ui: &mut Ui, less: f32) {
        if self.pending != 0.0 {
            let space = self.pending - less;
            ui.add_space(if less > 0.0 { space.max(0.0) } else { space });
            self.pending = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::scroll_area;
    use egui::{Context, Pos2, RawInput, Rect, ScrollArea, Vec2};

    fn theme() -> crate::theme::Theme {
        crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light
    }
    use std::cell::RefCell;

    const VIEW: Vec2 = Vec2::new(300.0, 200.0);

    struct Run {
        ctx: Context,
        /// Rows drawn on the last pass, and where.
        drawn: RefCell<Vec<(u32, Rect)>>,
        content: RefCell<Vec2>,
        offset: RefCell<f32>,
        /// In an `egui::ScrollArea` rather than this crate's `scroll_area`.
        egui: bool,
        /// Input for the next frame.
        events: RefCell<Vec<egui::Event>>,
        frames: std::cell::Cell<u32>,
        /// `scroll_area::Options::stick_to_bottom`.
        stick: std::cell::Cell<bool>,
        /// Send `scroll_area::scroll_to_bottom` on the next frame.
        to_bottom: std::cell::Cell<bool>,
        /// The scroll area's response id.
        area: std::cell::Cell<Option<egui::Id>>,
    }
    impl Run {
        fn new() -> Self {
            Self {
                egui: false,
                events: RefCell::default(),
                frames: Default::default(),
                stick: Default::default(),
                to_bottom: Default::default(),
                area: Default::default(),
                ctx: Context::default(),
                drawn: RefCell::default(),
                content: RefCell::default(),
                offset: RefCell::default(),
            }
        }
        /// Draws `rows` (key, height) in a scroll area; `jump` sets the scroll offset.
        fn frame(&self, rows: &[(u32, f32)], jump: Option<f32>, focus: Option<u32>) {
            self.frames.set(self.frames.get() + 1);
            self.ctx
                .run_ui(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, VIEW)),
                        time: Some(self.frames.get() as f64 / 60.0),
                        events: self.events.take(),
                        ..Default::default()
                    },
                    |ui| {
                        self.drawn.borrow_mut().clear();
                        let draw = |ui: &mut Ui| {
                            // The content Ui starts at the view's top minus the offset.
                            *self.offset.borrow_mut() = ui.clip_rect().top() - ui.max_rect().top();
                            let list = render(
                                ui,
                                "list",
                                Options::default(),
                                rows,
                                |(key, _)| *key,
                                |ui, &(key, height)| {
                                    let (rect, _) = ui.allocate_exact_size(
                                        egui::vec2(100.0, height),
                                        egui::Sense::hover(),
                                    );
                                    // Every row can take focus, as a text field would.
                                    let id = ui.make_persistent_id("field");
                                    ui.interact(rect, id, egui::Sense::focusable_noninteractive());
                                    if focus == Some(key) {
                                        ui.memory_mut(|m| m.request_focus(id));
                                    }
                                    self.drawn.borrow_mut().push((key, rect));
                                },
                            );
                            *self.content.borrow_mut() = list.rect.size();
                        };
                        if self.egui {
                            let mut area = ScrollArea::vertical().id_salt("scroll");
                            if let Some(offset) = jump {
                                area = area.vertical_scroll_offset(offset);
                            }
                            area.show(ui, draw);
                        } else {
                            let mut options =
                                scroll_area::Options::default().stick_to_bottom(self.stick.get());
                            if self.to_bottom.take() {
                                let id = self.area.get().expect("drawn before");
                                scroll_area::scroll_to_bottom(ui.ctx(), id);
                            }
                            if let Some(offset) = jump {
                                options = options.scroll_offset(egui::vec2(0.0, offset));
                            }
                            let mut style = scroll_area::Style::new(&theme());
                            style.auto_shrink = [false, false];
                            let response = scroll_area::render(
                                ui,
                                "scroll",
                                scroll_area::ScrollAxes::Vertical,
                                draw,
                                style,
                                options,
                            );
                            if let Some(id) = self.area.get() {
                                assert_eq!(id, response.id, "the response id is stable");
                            }
                            self.area.set(Some(response.id));
                        }
                    },
                )
                .drop_without_applying_deltas();
            // Corrections may leave rows above the view overlapping, never rows in it.
            let drawn = self.drawn.borrow();
            for pair in drawn.windows(2) {
                let ((a, above), (b, below)) = (pair[0], pair[1]);
                if above.bottom() > 0.0 && below.top() < VIEW.y {
                    assert!(
                        above.bottom() <= below.top() + 0.01,
                        "rows {a} and {b} overlap in view on frame {}: {:?}",
                        self.frames.get(),
                        drawn
                    );
                }
            }
        }
        /// The first row wholly in view.
        fn in_view(&self) -> u32 {
            self.drawn
                .borrow()
                .iter()
                .find(|(_, r)| r.top() >= 0.0)
                .map(|(k, _)| *k)
                .unwrap()
        }
        fn keys(&self) -> Vec<u32> {
            self.drawn.borrow().iter().map(|(k, _)| *k).collect()
        }
        /// Where the bottom of row `key` is, if drawn.
        fn bottom_of(&self, key: u32) -> Option<f32> {
            self.drawn
                .borrow()
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, r)| r.bottom())
        }
        fn top_of(&self, key: u32) -> Option<f32> {
            self.drawn
                .borrow()
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, r)| r.top())
        }
    }

    fn rows(n: u32, height: f32) -> Vec<(u32, f32)> {
        (0..n).map(|k| (k, height)).collect()
    }

    #[test]
    fn draws_only_the_rows_near_the_view() {
        let run = Run::new();
        let rows = rows(1000, 20.0);
        run.frame(&rows, None, None);
        run.frame(&rows, None, None);
        let keys = run.keys();
        // 200pt of view and 120pt of overscan below, at 20pt plus spacing.
        assert!(keys.len() < 20, "drew {} rows", keys.len());
        assert_eq!(keys[0], 0);
        let spacing = run.ctx.global_style().spacing.item_spacing.y;
        let expected = 1000.0 * (20.0 + spacing) - spacing;
        let height = run.content.borrow().y;
        assert!((height - expected).abs() < 1.0, "{height} vs {expected}");
    }

    #[test]
    fn scrolling_draws_the_rows_in_view() {
        let run = Run::new();
        let rows = rows(1000, 20.0);
        run.frame(&rows, None, None);
        run.frame(&rows, Some(6000.0), None);
        run.frame(&rows, None, None);
        let offset = *run.offset.borrow();
        assert!(offset > 5000.0, "scrolled to {offset}");
        let keys = run.keys();
        assert!(!keys.contains(&0));
        // Every drawn row is at its place in the full list.
        let spacing = run.ctx.global_style().spacing.item_spacing.y;
        for (key, rect) in run.drawn.borrow().iter() {
            let expected = *key as f32 * (20.0 + spacing) - offset;
            assert!(
                (rect.top() - expected).abs() < 1.0,
                "row {key} at {}",
                rect.top()
            );
        }
        // The view is covered.
        let first = run.drawn.borrow().first().unwrap().1;
        let last = run.drawn.borrow().last().unwrap().1;
        assert!(first.top() <= 0.0 && last.bottom() >= VIEW.y);
    }

    #[test]
    fn rows_measured_above_the_view_do_not_move_it() {
        let run = Run::new();
        // Rows of mixed heights: measuring one moves the rows below it off their estimate.
        let rows: Vec<_> = (0..500)
            .map(|k| (k, [20.0, 100.0, 45.0][k as usize % 3]))
            .collect();
        run.frame(&rows, None, None);
        run.frame(&rows, Some(9000.0), None);
        run.frame(&rows, None, None);
        // Scroll up into rows estimated but never drawn.
        let offset = *run.offset.borrow();
        run.frame(&rows, Some(offset - 600.0), None);
        let key = run.in_view();
        let before = run.top_of(key).unwrap();
        for _ in 0..3 {
            run.frame(&rows, None, None);
            let now = run.top_of(key).expect("still drawn");
            assert!(
                (now - before).abs() < 1.0,
                "row {key} moved from {before} to {now}"
            );
        }
    }

    #[test]
    fn rows_inserted_above_the_view_do_not_move_it() {
        let run = Run::new();
        let mut rows = rows(300, 30.0);
        run.frame(&rows, None, None);
        run.frame(&rows, Some(2000.0), None);
        run.frame(&rows, None, None);
        let key = run.in_view();
        let before = run.top_of(key).unwrap();
        let older: Vec<_> = (1000..1050).map(|k| (k, 45.0)).collect();
        rows.splice(0..0, older);
        for _ in 0..3 {
            run.frame(&rows, None, None);
            let now = run.top_of(key).expect("still drawn");
            assert!(
                (now - before).abs() < 1.0,
                "row {key} moved from {before} to {now}"
            );
        }
    }

    #[test]
    fn the_focused_row_is_drawn_out_of_view() {
        let run = Run::new();
        let rows = rows(500, 20.0);
        run.frame(&rows, None, Some(1));
        run.frame(&rows, None, None);
        run.frame(&rows, Some(5000.0), None);
        run.frame(&rows, None, None);
        assert!(run.keys().contains(&1), "the focused row is still drawn");
        assert!(
            run.ctx.memory(|m| m.focused()).is_some(),
            "and keeps its focus"
        );
    }

    #[test]
    fn rows_keep_their_widget_state_as_others_scroll_away() {
        let ctx = Context::default();
        let ids = RefCell::new(HashMap::new());
        let frame = |offset: Option<f32>| {
            ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, VIEW)),
                    ..Default::default()
                },
                |ui| {
                    let mut area = ScrollArea::vertical().id_salt("scroll");
                    if let Some(offset) = offset {
                        area = area.vertical_scroll_offset(offset);
                    }
                    area.show(ui, |ui| {
                        render(
                            ui,
                            "list",
                            Options::default(),
                            0..200u32,
                            |k| *k,
                            |ui, k| {
                                let id = ui.make_persistent_id("state");
                                let previous = ids.borrow_mut().insert(k, id);
                                assert!(previous.is_none_or(|p| p == id), "row {k} kept its ids");
                                ui.label(format!("row {k}"));
                            },
                        );
                    });
                },
            )
            .drop_without_applying_deltas();
        };
        frame(None);
        frame(Some(600.0));
        frame(Some(300.0));
        frame(Some(0.0));
    }

    #[test]
    fn in_an_egui_scroll_area_rows_inserted_above_push_the_view() {
        let mut run = Run::new();
        run.egui = true;
        let mut rows = rows(300, 30.0);
        run.frame(&rows, None, None);
        run.frame(&rows, Some(2000.0), None);
        run.frame(&rows, None, None);
        let key = run.in_view();
        rows.splice(0..0, (1000..1050).map(|k| (k, 45.0)));
        run.frame(&rows, None, None);
        assert!(
            run.top_of(key).is_none(),
            "row {key} was pushed out of view"
        );
    }

    #[test]
    fn scrolling_up_through_rows_never_measured_keeps_up_with_the_wheel() {
        let run = Run::new();
        let rows: Vec<_> = (0..500)
            .map(|k| (k, [20.0, 100.0, 45.0][k as usize % 3]))
            .collect();
        run.frame(&rows, None, None);
        run.frame(&rows, Some(12000.0), None);
        run.frame(&rows, None, None);
        let key = run.in_view();
        let start = run.top_of(key).unwrap();
        let mut last = start;
        // 20 small trackpad scrolls up, each moving the content down by 10 points.
        for _ in 0..20 {
            run.events.borrow_mut().extend([
                egui::Event::PointerMoved(Pos2::new(50.0, 100.0)),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, 10.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Trackpad,
                    modifiers: Default::default(),
                },
            ]);
            run.frame(&rows, None, None);
            // egui eases the scrolling in, and a pass drawn again shows the scroll of the
            // frame's first pass: a frame moves by at most two steps, never back.
            let now = run.top_of(key).expect("still drawn");
            assert!(
                (0.0..=20.0).contains(&(now - last)),
                "row {key} moved {}",
                now - last
            );
            last = now;
        }
        for _ in 0..30 {
            run.frame(&rows, None, None);
        }
        let now = run.top_of(key).expect("still drawn");
        assert!(
            (now - start - 200.0).abs() < 1.0,
            "row {key} moved {}",
            now - start
        );
    }

    #[test]
    fn a_few_rows_inserted_above_do_not_show_over_the_view() {
        let run = Run::new();
        let mut rows = rows(300, 30.0);
        run.frame(&rows, None, None);
        run.frame(&rows, Some(2000.0), None);
        run.frame(&rows, None, None);
        let key = run.in_view();
        let before = run.top_of(key).unwrap();
        // Less than the overscan: the rows drawn above the view are pushed toward it.
        let at = rows.iter().position(|(k, _)| *k == key).unwrap() - 4;
        rows.splice(at..at, (1000..1002).map(|k| (k, 45.0)));
        for _ in 0..3 {
            run.frame(&rows, None, None);
            let now = run.top_of(key).expect("still drawn");
            assert!(
                (now - before).abs() < 1.0,
                "row {key} moved from {before} to {now}"
            );
        }
    }

    /// Rows of mixed heights: measuring one moves the rows below it off their estimate.
    fn mixed(n: u32) -> Vec<(u32, f32)> {
        (0..n)
            .map(|k| (k, [20.0, 100.0, 45.0][k as usize % 3]))
            .collect()
    }
    fn wheel(run: &Run, dy: f32) {
        run.events.borrow_mut().extend([
            egui::Event::PointerMoved(Pos2::new(50.0, 100.0)),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, dy),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: Default::default(),
            },
        ]);
    }

    #[test]
    fn following_the_bottom_keeps_the_last_row_there_as_rows_are_measured_and_added() {
        let run = Run::new();
        run.stick.set(true);
        let mut rows = mixed(500);
        // The first frame measures rows for the first time, which moves the bottom it
        // went to; the second lands on it.
        run.frame(&rows, None, None);
        run.frame(&rows, None, None);
        assert_eq!(run.bottom_of(499), Some(VIEW.y), "starts at the bottom");
        run.frame(&rows, None, None);
        assert_eq!(run.bottom_of(499), Some(VIEW.y), "stays at the bottom");
        for k in 500..510 {
            rows.push((k, 60.0));
            run.frame(&rows, None, None);
            assert_eq!(run.bottom_of(k), Some(VIEW.y), "row {k} is followed");
        }
    }

    #[test]
    fn scrolling_up_stops_following_and_rows_added_below_do_not_move_the_view() {
        let run = Run::new();
        run.stick.set(true);
        let mut rows = mixed(500);
        for _ in 0..3 {
            run.frame(&rows, None, None);
        }
        wheel(&run, 300.0);
        for _ in 0..30 {
            run.frame(&rows, None, None);
        }
        let key = run.in_view();
        let before = run.top_of(key).unwrap();
        assert!(run.bottom_of(499).is_none_or(|b| b > VIEW.y), "scrolled up");
        for k in 500..505 {
            rows.push((k, 60.0));
            run.frame(&rows, None, None);
            assert_eq!(run.top_of(key), Some(before), "row {key} stays put");
        }
    }

    #[test]
    fn scrolling_back_to_the_bottom_follows_it_again() {
        let run = Run::new();
        run.stick.set(true);
        let mut rows = mixed(500);
        for _ in 0..3 {
            run.frame(&rows, None, None);
        }
        wheel(&run, 300.0);
        for _ in 0..30 {
            run.frame(&rows, None, None);
        }
        assert!(run.bottom_of(499).is_none_or(|b| b > VIEW.y), "scrolled up");
        // Further down than there is left: the wheel stops at the bottom.
        wheel(&run, -1000.0);
        for _ in 0..30 {
            run.frame(&rows, None, None);
        }
        assert_eq!(run.bottom_of(499), Some(VIEW.y), "back at the bottom");
        for k in 500..505 {
            rows.push((k, 60.0));
            run.frame(&rows, None, None);
            assert_eq!(run.bottom_of(k), Some(VIEW.y), "row {k} is followed");
        }
    }

    #[test]
    fn scroll_to_bottom_lands_on_the_last_row_through_rows_never_measured() {
        for stick in [false, true] {
            let run = Run::new();
            run.stick.set(stick);
            let rows = mixed(1000);
            // From the top, so the rows at the bottom are only estimated.
            run.frame(&rows, Some(0.0), None);
            run.frame(&rows, None, None);
            assert_eq!(run.in_view(), 0);
            run.to_bottom.set(true);
            run.frame(&rows, None, None);
            run.frame(&rows, None, None);
            assert_eq!(run.bottom_of(999), Some(VIEW.y), "stick {stick}");
            run.frame(&rows, None, None);
            assert_eq!(run.bottom_of(999), Some(VIEW.y), "stays, stick {stick}");
        }
    }
}
