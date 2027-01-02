//! Turns what was drawn on a canvas into pixels, and keeps those until it changes.
use std::{cell::RefCell, collections::HashMap};

use egui::{
    Color32, ColorImage, Context, Id, Rect, TextureHandle, TextureId, TextureOptions, Ui,
    ViewportId,
};
use vello_cpu::{
    Pixmap, RenderContext, RenderSettings, Resources,
    color::{AlphaColor, Srgb},
    kurbo::{Affine, Cap, Join, Stroke},
    peniko::{self, ColorStop, Extend, Fill},
};

use super::{
    Brush, FillRule, GradientSpread, LineCap, LineJoin, Path, Transform, VectorFill, VectorStroke,
    paint::GradientShape, point,
};

/// One step of a drawing.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Command {
    Fill(Path, Transform, VectorFill),
    Stroke(Path, Transform, VectorStroke),
    /// Everything up to the matching `Pop` only shows inside the path.
    Clip(Path, Transform),
    PopClip,
    /// Everything up to the matching `Pop` is blended as one.
    Opacity(f32),
    PopOpacity,
}

struct Renderer {
    context: RenderContext,
    resources: Resources,
    pixmap: Pixmap,
}

thread_local! {
    /// Its buffers are worth keeping from frame to frame.
    static RENDERER: RefCell<Option<Renderer>> = const { RefCell::new(None) };
}

fn color(color: Color32) -> AlphaColor<Srgb> {
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    AlphaColor::from_rgba8(r, g, b, a)
}

fn set_brush(context: &mut RenderContext, brush: &Brush) {
    let gradient = match brush {
        Brush::Solid(solid) => {
            context.reset_paint_transform();
            context.set_paint(color(*solid));
            return;
        }
        Brush::Gradient(gradient) => gradient,
    };
    let painted = match gradient.shape {
        GradientShape::Linear { start, end } => {
            peniko::Gradient::new_linear(point(start), point(end))
        }
        GradientShape::Radial {
            center,
            radius,
            focus,
            focus_radius,
        } => peniko::Gradient::new_two_point_radial(
            point(focus),
            focus_radius,
            point(center),
            radius,
        ),
    };
    let stops: Vec<_> = gradient
        .stops
        .iter()
        .map(|(offset, stop)| ColorStop::from((offset.clamp(0.0, 1.0), color(*stop))))
        .collect();
    match stops.as_slice() {
        [] => context.set_paint(color(Color32::TRANSPARENT)),
        // There is nothing to blend between.
        [only] => context.set_paint(only.color.to_alpha_color::<Srgb>()),
        stops => context.set_paint(
            painted
                .with_extend(match gradient.spread {
                    GradientSpread::Pad => Extend::Pad,
                    GradientSpread::Repeat => Extend::Repeat,
                    GradientSpread::Reflect => Extend::Reflect,
                })
                .with_stops(stops),
        ),
    }
    context.set_paint_transform(gradient.transform.0);
}

fn stroke(stroke: &VectorStroke) -> Stroke {
    let cap = match stroke.cap {
        LineCap::Butt => Cap::Butt,
        LineCap::Round => Cap::Round,
        LineCap::Square => Cap::Square,
    };
    let solid = Stroke::new(f64::from(stroke.width))
        .with_caps(cap)
        .with_join(match stroke.join {
            LineJoin::Miter => Join::Miter,
            LineJoin::Round => Join::Round,
            LineJoin::Bevel => Join::Bevel,
        })
        .with_miter_limit(f64::from(stroke.miter_limit));
    let dashes: Vec<_> = stroke.dashes.iter().map(|dash| f64::from(*dash)).collect();
    let usable = dashes.iter().all(|dash| *dash >= 0.0) && dashes.iter().sum::<f64>() > 0.0;
    if usable {
        solid.with_dashes(f64::from(stroke.dash_offset), dashes)
    } else {
        solid
    }
}

/// Draws `commands` into an image of `size` pixels, with `to_pixels` from their coordinates.
pub(super) fn rasterize(commands: &[Command], size: [u16; 2], to_pixels: Affine) -> ColorImage {
    profiling::function_scope!(format!("{}x{}", size[0], size[1]));
    RENDERER.with_borrow_mut(|renderer| {
        let Renderer {
            context,
            resources,
            pixmap,
        } = renderer.get_or_insert_with(|| Renderer {
            context: RenderContext::new_with(
                size[0],
                size[1],
                RenderSettings {
                    num_threads: 0,
                    ..Default::default()
                },
            ),
            resources: Resources::new(),
            pixmap: Pixmap::new(size[0], size[1]),
        });
        context.reset_and_resize(size[0], size[1]);
        pixmap.resize(size[0], size[1]);
        for command in commands {
            match command {
                Command::Fill(path, transform, fill) => {
                    context.set_transform(to_pixels * transform.0);
                    context.set_fill_rule(match fill.rule {
                        FillRule::NonZero => Fill::NonZero,
                        FillRule::EvenOdd => Fill::EvenOdd,
                    });
                    set_brush(context, &fill.brush);
                    context.fill_path(path.bez());
                }
                Command::Stroke(path, transform, line) => {
                    context.set_transform(to_pixels * transform.0);
                    context.set_stroke(stroke(line));
                    set_brush(context, &line.brush);
                    context.stroke_path(path.bez());
                }
                Command::Clip(path, transform) => {
                    context.set_transform(to_pixels * transform.0);
                    context.set_fill_rule(Fill::NonZero);
                    context.push_clip_path(path.bez());
                }
                Command::PopClip => context.pop_clip(),
                Command::Opacity(opacity) => context.push_opacity_layer(*opacity),
                Command::PopOpacity => context.pop_layer(),
            }
        }
        context.flush();
        context.render(&mut *pixmap, resources);
        ColorImage::from_rgba_premultiplied(
            [usize::from(size[0]), usize::from(size[1])],
            pixmap.data_as_u8_slice(),
        )
    })
}

struct Drawn {
    commands: Vec<Command>,
    view_box: Rect,
    size: [u16; 2],
    texture: TextureHandle,
    viewport: ViewportId,
    pass: u64,
}

/// The textures of the canvases on screen. One that is not drawn in a pass is let go.
#[derive(Default)]
struct Textures {
    drawn: HashMap<Id, Drawn>,
}

impl egui::Plugin for Textures {
    fn debug_name(&self) -> &'static str {
        "egui_component::vector"
    }

    fn on_end_pass(&mut self, ui: &mut Ui) {
        let (viewport, pass) = (ui.ctx().viewport_id(), ui.ctx().cumulative_pass_nr());
        // Other windows draw their own passes, as long as they are open.
        ui.input(|i| {
            self.drawn.retain(|_, drawn| {
                if drawn.viewport == viewport {
                    drawn.pass == pass
                } else {
                    i.raw.viewports.contains_key(&drawn.viewport)
                }
            });
        });
    }
}

/// The texture for canvas `id` with `commands` on it, drawn anew only if they changed.
pub(super) fn texture(
    ctx: &Context,
    mut id: Id,
    commands: Vec<Command>,
    view_box: Rect,
    size: [u16; 2],
) -> TextureId {
    let (viewport, pass) = (ctx.viewport_id(), ctx.cumulative_pass_nr());
    let textures = ctx.plugin_or_default::<Textures>();
    let mut textures = textures.lock();
    // Two canvases with one id must not draw over each other.
    while textures
        .drawn
        .get(&id)
        .is_some_and(|drawn| drawn.viewport != viewport || drawn.pass == pass)
    {
        id = id.with("next");
    }
    if let Some(drawn) = textures.drawn.get_mut(&id)
        && drawn.size == size
        && drawn.view_box == view_box
        && drawn.commands == commands
    {
        drawn.pass = pass;
        return drawn.texture.id();
    }
    let scale = (
        f64::from(size[0]) / f64::from(view_box.width()),
        f64::from(size[1]) / f64::from(view_box.height()),
    );
    let to_pixels = Affine::scale_non_uniform(scale.0, scale.1)
        * Affine::translate(-point(view_box.min).to_vec2());
    let image = rasterize(&commands, size, to_pixels);
    let options = TextureOptions::LINEAR;
    let texture = match textures.drawn.remove(&id) {
        Some(mut drawn) => {
            drawn.texture.set(image, options);
            drawn.texture
        }
        None => ctx.load_texture("egui_component::vector", image, options),
    };
    let texture_id = texture.id();
    textures.drawn.insert(
        id,
        Drawn {
            commands,
            view_box,
            size,
            texture,
            viewport,
            pass,
        },
    );
    texture_id
}

#[cfg(test)]
pub(super) fn kept_textures(ctx: &Context) -> usize {
    ctx.plugin_or_default::<Textures>().lock().drawn.len()
}
