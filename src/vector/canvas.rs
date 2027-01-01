use egui::{
    Align2, Color32, Context, CornerRadius, Id, Rect, Response, Role, Sense, Ui, Vec2, WidgetInfo,
    emath::{GuiRounding as _, RectTransform},
};

use super::{
    Path, Transform, VectorFill, VectorPart, VectorStroke,
    render::{self, Command},
};
use crate::{
    animation::{self, Run},
    components::focus,
    theme,
};

/// A place to draw paths, in coordinates of its own.
///
/// `view_box` is the part of the drawing to show, as the `viewBox` of an SVG: it is scaled
/// to the size of the canvas, and what is outside of it is cut off. Moving or growing it
/// pans and zooms.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use egui::{Color32, Rect, pos2, vec2};
/// use egui_component::vector::{Path, VectorCanvas};
///
/// let view_box = Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 100.0));
/// let ring = Path::circle(pos2(50.0, 50.0), 40.0);
/// let canvas = VectorCanvas::new(view_box).size(vec2(36.0, 36.0)).show(ui, |p| {
///     p.stroke(&ring.trim(0.0..0.75), egui::Stroke::new(8.0, Color32::WHITE));
/// });
/// // Where the end of the line is on screen.
/// let end = canvas.to_screen * ring.point_at(0.75).pos;
/// # let _ = end;
/// # });
/// ```
///
/// The drawing is made on the CPU, and only again when it changed. That suits icons and
/// illustrations; for a whole window that moves, use egui's own painter.
#[derive(Clone, Debug)]
#[must_use = "show it with `.show(ui, |p| ..)`"]
pub struct VectorCanvas {
    view_box: Rect,
    size: Option<Vec2>,
    tint: Color32,
    sense: Sense,
    aria_label: Option<String>,
}

/// What [`VectorCanvas::show`] gives back.
#[derive(Clone, Debug)]
pub struct VectorCanvasOutput<R> {
    pub response: Response,
    /// What the closure returned.
    pub inner: R,
    /// From the canvas' coordinates to the screen's, to put a widget where something is in
    /// the drawing: `to_screen * pos`. Its `inverse()` tells where in it the pointer is.
    pub to_screen: RectTransform,
}

impl VectorCanvas {
    pub fn new(view_box: Rect) -> Self {
        Self {
            view_box,
            size: None,
            tint: Color32::WHITE,
            sense: Sense::hover(),
            aria_label: None,
        }
    }

    /// The size it takes in the layout; that of the view box unless set. If the
    /// proportions differ, the drawing is as large as fits and in the middle.
    pub fn size(mut self, size: Vec2) -> Self {
        self.size = Some(size);
        self
    }

    /// Multiplies every color by this one, as `egui::Image::tint`: what is white takes the
    /// color.
    pub fn tint(mut self, tint: Color32) -> Self {
        self.tint = tint;
        self
    }

    /// `Sense::hover()` (default) keeps it out of the Tab order. Give a canvas that senses
    /// clicks or drags an [`aria_label`](Self::aria_label).
    pub fn sense(mut self, sense: Sense) -> Self {
        self.sense = sense;
        self
    }

    /// Screen-reader name, like `aria-label`; never drawn. With it a canvas that can be
    /// clicked is a button and any other a picture; without it, it is decoration.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn show<R>(
        self,
        ui: &mut Ui,
        add_shapes: impl FnOnce(&mut VectorPainter) -> R,
    ) -> VectorCanvasOutput<R> {
        profiling::function_scope!();
        let view_box = self.view_box;
        let drawable = view_box.is_finite() && view_box.is_positive();
        let size = self.size.unwrap_or(if drawable {
            view_box.size()
        } else {
            Vec2::ZERO
        });
        let (rect, response) = ui.allocate_exact_size(size, self.sense);
        if let Some(label) = &self.aria_label {
            let role = if self.sense.interactive() {
                Role::Button
            } else {
                Role::Image
            };
            response.widget_info(|| WidgetInfo::labeled(role, ui.is_enabled(), label));
        }

        let fitted = if drawable {
            let scale = (size / view_box.size()).min_elem().max(0.0);
            Align2::CENTER_CENTER.align_size_within_rect(view_box.size() * scale, rect)
        } else {
            rect
        };
        // On whole pixels, so that each of the drawing's is one on screen.
        let fitted = fitted.round_to_pixels(ui.pixels_per_point());
        let in_view = drawable && fitted.is_positive() && ui.is_rect_visible(fitted);

        let mut painter = VectorPainter {
            view_box,
            transform: Transform::IDENTITY,
            commands: vec![],
            ctx: ui.ctx().clone(),
            id: response.id,
            in_view,
        };
        let inner = add_shapes(&mut painter);

        if in_view {
            let pixels = pixel_size(ui, fitted.size());
            if !painter.commands.is_empty() {
                let texture =
                    render::texture(ui.ctx(), response.id, painter.commands, view_box, pixels);
                let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                ui.painter().image(texture, fitted, uv, self.tint);
            }
        }
        if self.sense.interactive() {
            let ring = theme::with_current(ui, |theme| theme.focus_ring);
            focus::ring(ui, &response, rect, CornerRadius::same(2), ring);
        }
        VectorCanvasOutput {
            response,
            inner,
            to_screen: RectTransform::from_to(if drawable { view_box } else { rect }, fitted),
        }
    }
}

/// How many pixels `size` is on screen, including the zoom of an `egui::Scene` around it.
fn pixel_size(ui: &Ui, size: Vec2) -> [u16; 2] {
    let zoom = ui
        .ctx()
        .layer_transform_to_global(ui.layer_id())
        .map_or(1.0, |to_global| to_global.scaling);
    let max_side = ui.input(|i| i.max_texture_side).min(usize::from(u16::MAX)) as f32;
    let pixels = size * ui.pixels_per_point() * zoom;
    // A canvas too large for a texture is drawn smaller and scaled up.
    let pixels = pixels * (max_side / pixels.max_elem()).min(1.0);
    [pixels.x, pixels.y].map(|side| (side.round() as u16).max(1))
}

/// Draws on a [`VectorCanvas`], each thing over the ones before.
pub struct VectorPainter {
    view_box: Rect,
    transform: Transform,
    commands: Vec<Command>,
    ctx: Context,
    id: Id,
    in_view: bool,
}

impl VectorPainter {
    /// The part of the drawing that shows.
    pub fn view_box(&self) -> Rect {
        self.view_box
    }

    /// Seconds that this canvas' animation has played: the
    /// [`clock`](crate::animation::clock) whose id is that of the canvas' response.
    ///
    /// ```
    /// # egui::__run_test_ui(|ui| {
    /// # use egui::{Color32, Rect, pos2, vec2};
    /// # use egui_component::{animation::{self, Run}, vector::{Path, VectorCanvas}};
    /// # let view_box = Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 100.0));
    /// # let ring = Path::circle(pos2(50.0, 50.0), 40.0);
    /// let canvas = VectorCanvas::new(view_box).show(ui, |p| {
    ///     let turn = (p.clock(Run::Forever) / 1.2).fract() as f32;
    ///     p.stroke(&ring.trim(turn..turn + 0.25), egui::Stroke::new(8.0, Color32::WHITE));
    /// });
    /// if ui.button("Start over").clicked() {
    ///     animation::set_clock(ui.ctx(), canvas.response.id, 0.0);
    /// }
    /// # });
    /// ```
    ///
    /// While the canvas is out of view a [`Run::Forever`] asks for no frames, so that the
    /// app can rest. Its time goes on, so several that loop together stay together.
    pub fn clock(&self, run: Run) -> f64 {
        animation::clock_in_view(&self.ctx, self.id, run, self.in_view)
    }

    /// Paints the inside of `path`: with a color, a [`Gradient`](super::Gradient), or a
    /// [`VectorFill`] to pick the fill rule.
    pub fn fill(&mut self, path: &Path, fill: impl Into<VectorFill>) {
        if !path.is_empty() {
            let command = Command::Fill(path.clone(), self.transform, fill.into());
            self.commands.push(command);
        }
    }

    /// Draws a line along `path`: an `egui::Stroke`, or a [`VectorStroke`] for its ends,
    /// corners and dashes.
    pub fn stroke(&mut self, path: &Path, stroke: impl Into<VectorStroke>) {
        let stroke = stroke.into();
        if !path.is_empty() && stroke.width > 0.0 {
            let command = Command::Stroke(path.clone(), self.transform, stroke);
            self.commands.push(command);
        }
    }

    /// Paints `rect`, with rounded corners unless `corner_radius` is 0.
    pub fn rect_filled(&mut self, rect: Rect, corner_radius: f32, fill: impl Into<VectorFill>) {
        self.fill(&Path::rect(rect, corner_radius), fill);
    }

    /// Draws a part of a [`VectorImage`](super::VectorImage) as it is painted there.
    pub fn draw(&mut self, part: &VectorPart) {
        let line = |p: &mut Self| {
            if let Some(stroke) = &part.stroke {
                p.stroke(&part.path, stroke.clone());
            }
        };
        if part.stroke_behind {
            line(self);
        }
        if let Some(fill) = &part.fill {
            self.fill(&part.path, fill.clone());
        }
        if !part.stroke_behind {
            line(self);
        }
    }

    /// Moves, scales or turns what `add_shapes` draws, lines and all.
    pub fn with_transform<R>(
        &mut self,
        transform: Transform,
        add_shapes: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let outer = self.transform;
        self.transform = outer * transform;
        let inner = add_shapes(self);
        self.transform = outer;
        inner
    }

    /// Shows what `add_shapes` draws only inside `path`.
    pub fn with_clip<R>(&mut self, path: &Path, add_shapes: impl FnOnce(&mut Self) -> R) -> R {
        let command = Command::Clip(path.clone(), self.transform);
        self.scoped(command, Command::PopClip, add_shapes)
    }

    /// Fades what `add_shapes` draws as one, so that shapes do not show through each other.
    pub fn with_opacity<R>(&mut self, opacity: f32, add_shapes: impl FnOnce(&mut Self) -> R) -> R {
        let command = Command::Opacity(opacity.clamp(0.0, 1.0));
        self.scoped(command, Command::PopOpacity, add_shapes)
    }

    fn scoped<R>(
        &mut self,
        start: Command,
        end: Command,
        add_shapes: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let at = self.commands.len();
        self.commands.push(start);
        let inner = add_shapes(self);
        if self.commands.len() == at + 1 {
            // Nothing was drawn.
            self.commands.pop();
        } else {
            self.commands.push(end);
        }
        inner
    }
}

#[cfg(test)]
pub(super) fn tests_commands(
    view_box: Rect,
    commands: &mut Vec<Command>,
    add_shapes: impl FnOnce(&mut VectorPainter),
) {
    let mut painter = VectorPainter {
        view_box,
        transform: Transform::IDENTITY,
        commands: vec![],
        ctx: Context::default(),
        id: Id::NULL,
        in_view: true,
    };
    add_shapes(&mut painter);
    *commands = painter.commands;
}
