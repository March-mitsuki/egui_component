//! The row inside a button or a badge: an icon or a spinner at each end, text between.

use egui::{Galley, ImageSource, Pos2, Stroke, Ui};
use std::sync::Arc;

/// Which end of a button or badge something goes at: `Start` before the text, `End`
/// after it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    #[default]
    Start,
    End,
}

/// What one end of the row shows.
pub(crate) enum Slot<'a> {
    Empty,
    Icon(ImageSource<'a>),
    Spinner,
}

impl<'a> Slot<'a> {
    /// The spinner when `loading` puts it at `side`, which takes the place of that
    /// end's icon; otherwise the icon, if any.
    pub(crate) fn pick(
        loading: bool,
        spinner_side: Side,
        side: Side,
        icon: Option<&ImageSource<'a>>,
    ) -> Self {
        if loading && spinner_side == side {
            Slot::Spinner
        } else if let Some(icon) = icon {
            Slot::Icon(icon.clone())
        } else {
            Slot::Empty
        }
    }

    fn is_empty(&self) -> bool {
        matches!(self, Slot::Empty)
    }
}

/// A row of a start slot, text and an end slot, `gap` apart.
pub(crate) struct Row<'a> {
    pub start: Slot<'a>,
    pub end: Slot<'a>,
    pub icon_size: f32,
    pub gap: f32,
}

impl Row<'_> {
    /// The width of everything but the text, with the gaps the text would add.
    pub(crate) fn extra_width(&self, has_text: bool) -> f32 {
        let slots = [&self.start, &self.end]
            .iter()
            .filter(|s| !s.is_empty())
            .count();
        let items = slots + usize::from(has_text);
        slots as f32 * self.icon_size + items.saturating_sub(1) as f32 * self.gap
    }

    /// The whole row's width with `text` of `text_width`.
    pub(crate) fn width(&self, text_width: Option<f32>) -> f32 {
        self.extra_width(text_width.is_some()) + text_width.unwrap_or(0.0)
    }

    /// Paints the row from `left`, centered on `center_y`.
    pub(crate) fn paint(
        &self,
        ui: &Ui,
        left: f32,
        center_y: f32,
        text: Option<&Arc<Galley>>,
        color: egui::Color32,
    ) {
        enum Item<'r, 'a> {
            Slot(&'r Slot<'a>),
            Text(&'r Arc<Galley>),
        }
        let items = [Item::Slot(&self.start)]
            .into_iter()
            .chain(text.map(Item::Text))
            .chain([Item::Slot(&self.end)])
            .filter(|item| !matches!(item, Item::Slot(Slot::Empty)));
        let mut x = left;
        for (i, item) in items.enumerate() {
            if i > 0 {
                x += self.gap;
            }
            match item {
                Item::Text(galley) => {
                    let pos = Pos2::new(x, center_y - galley.size().y / 2.0);
                    ui.painter().galley(pos, galley.clone(), color);
                    x += galley.size().x;
                }
                Item::Slot(slot) => {
                    let center = Pos2::new(x + self.icon_size / 2.0, center_y);
                    match slot {
                        Slot::Empty => {}
                        Slot::Icon(icon) => {
                            let rect = egui::Rect::from_center_size(
                                center,
                                egui::Vec2::splat(self.icon_size),
                            );
                            egui::Image::new(icon.clone())
                                .tint(color)
                                .paint_at(ui, rect);
                        }
                        Slot::Spinner => spinner(ui, center, self.icon_size, color),
                    }
                    x += self.icon_size;
                }
            }
        }
    }
}

/// A spinning arc in a `size` box, as a loading button shows; while it is in view it asks
/// egui to draw again.
pub(crate) fn spinner(ui: &Ui, center: Pos2, size: f32, color: egui::Color32) {
    if !ui.is_rect_visible(egui::Rect::from_center_size(
        center,
        egui::Vec2::splat(size),
    )) {
        return;
    }
    let radius = size / 2.0 - 1.5;
    let time = ui.input(|i| i.time);
    let start_angle = time * std::f64::consts::TAU;
    let end_angle = start_angle + 240f64.to_radians();
    let n_points = 20usize;
    let points: Vec<Pos2> = (0..=n_points)
        .map(|i| {
            let angle = start_angle + (end_angle - start_angle) * (i as f64 / n_points as f64);
            let (sin, cos) = angle.sin_cos();
            center + egui::vec2(cos as f32, sin as f32) * radius
        })
        .collect();
    ui.painter()
        .add(egui::Shape::line(points, Stroke::new(1.5_f32, color)));
    ui.ctx().request_repaint();
}
