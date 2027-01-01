//! The live demos pages show with `<x-demo of="Component::Button" />`: a canvas that
//! draws the demo, and under it the Rust function that drew it, read from the same file.
//!
//! A demo module lists its examples in `EXAMPLES`; a page picks one with
//! `example="sizes"`, and `preview` by default. Each example is a plain function, so the
//! code under the canvas is exactly the code that drew it.
use crate::{demo_source::function_source, i18n::Locale, pages::Component, shell};
use eframe::egui::{self, Color32, CornerRadius, Margin, Stroke};
use egui_component::{
    components::button::{Button, ButtonStyle},
    theme::{ButtonSize, ButtonVariant, Theme},
};

/// Draws one example.
pub type Draw = fn(&mut egui::Ui);

macro_rules! demos {
    ($($component:ident => $module:ident),* $(,)?) => {
        $(mod $module;)*
        /// The examples of `component` and the source file they are read from.
        fn examples(component: Component) -> (&'static [(&'static str, Draw)], &'static str) {
            match component {
                $(Component::$component => (
                    $module::EXAMPLES,
                    include_str!(concat!(stringify!($module), ".rs")),
                ),)*
            }
        }
    };
}

demos! {
    Accordion => accordion,
    Animation => animation,
    Avatar => avatar,
    Badge => badge,
    Button => button,
    Calendar => calendar,
    Card => card,
    Checkbox => checkbox,
    Code => code,
    ColorPicker => color_picker,
    DatePicker => date_picker,
    Dialog => dialog,
    Divider => divider,
    Drawer => drawer,
    Field => field,
    Font => font,
    Form => form,
    Icon => icon,
    IconButton => icon_button,
    IconMenuButton => icon_menu_button,
    Link => link,
    MenuButton => menu_button,
    Navigation => navigation,
    PathAnimation => path_animation,
    Progress => progress,
    ScrollArea => scroll_area,
    SegmentedControl => segmented_control,
    Select => select,
    Separator => separator,
    Slider => slider,
    Switch => switch,
    Text => text,
    TextEdit => text_edit,
    Toast => toast,
    Tooltip => tooltip,
    VirtualList => virtual_list,
    Window => window,
}

/// Keeps a demo's value between frames, as an app would keep it in its own state.
pub fn with_state<T, R>(
    ui: &mut egui::Ui,
    initial: T,
    f: impl FnOnce(&mut egui::Ui, &mut T) -> R,
) -> R
where
    T: Clone + Send + Sync + 'static,
{
    // The next widget's automatic ID: stable from frame to frame and unique per call.
    let id = ui.next_auto_id().with("demo-state");
    let mut value = ui.data_mut(|d| d.get_temp_mut_or_insert_with(id, || initial).clone());
    let r = f(ui, &mut value);
    ui.data_mut(|d| d.insert_temp(id, value));
    r
}

/// Lines of code shown before "View code".
const COLLAPSED_LINES: usize = 10;

pub fn show(
    ui: &mut egui::Ui,
    theme: &Theme,
    locale: Locale,
    component: Component,
    example: Option<&str>,
    id: egui::Id,
) -> egui::Response {
    let (list, file) = examples(component);
    let name = example.unwrap_or("preview");
    let found = list.iter().find(|(n, _)| *n == name);
    let source = function_source(file, name);
    let (Some((_, draw)), Some(source)) = (found, source) else {
        return ui.colored_label(
            theme.colors.red.l6,
            format!("No example `{name}` for {component:?}"),
        );
    };
    show_with_code(ui, theme, locale, *draw, source, id)
}

/// What `draw` draws on a canvas, with `source` under it.
pub fn show_with_code(
    ui: &mut egui::Ui,
    theme: &Theme,
    locale: Locale,
    draw: Draw,
    source: &str,
    id: egui::Id,
) -> egui::Response {
    let line = shell::line(theme);
    let radius = theme.corner_radius.xl as u8;
    egui::Frame::NONE
        .stroke(Stroke::new(1.0, line))
        .corner_radius(CornerRadius::same(radius))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            canvas(ui, theme, id, draw);
            let rect = ui.min_rect();
            ui.painter()
                .hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, line));
            code_panel(ui, theme, locale, source, id, radius);
        })
        .response
}

/// The demo on a dotted ground, centered by the size it took on the last pass.
pub fn canvas(ui: &mut egui::Ui, theme: &Theme, id: egui::Id, draw: impl FnOnce(&mut egui::Ui)) {
    const MIN_HEIGHT: f32 = 120.0;
    let dots = ui.painter().add(egui::Shape::Noop);
    let size_id = id.with("size");
    let frame = egui::Frame::NONE
        .inner_margin(Margin::symmetric(32, 40))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(MIN_HEIGHT);
            let available = ui.available_width();
            let last = ui
                .data(|d| d.get_temp::<egui::Vec2>(size_id))
                .unwrap_or(egui::vec2(available, MIN_HEIGHT));
            ui.add_space(((MIN_HEIGHT - last.y) / 2.0).max(0.0));
            // A child with the room the page has, not the height of a row, so a demo
            // can be as tall as it likes.
            let dx = ((available - last.x) / 2.0).max(0.0);
            let max_rect = egui::Rect::from_min_size(
                ui.cursor().min + egui::vec2(dx, 0.0),
                egui::vec2(available - dx, 4096.0),
            );
            let drawn = ui
                .scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(max_rect)
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                    |ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                        draw(ui)
                    },
                )
                .response
                .rect
                .size();
            if (drawn - last).length() > 0.5 {
                ui.data_mut(|d| d.insert_temp(size_id, drawn));
                // Draw this frame again with the size just measured, so an uncentered
                // demo is never shown: on a page's first frame there is no size yet.
                // egui may decline when the frame has had its passes; the repaint then
                // centers it on the next frame.
                ui.ctx().request_discard("demo canvas measured its size");
                ui.ctx().request_repaint();
            }
        });
    let rect = frame.response.rect;
    let color = theme.colors.gray.l1;
    let mut shapes = vec![];
    let step = 16.0;
    let mut y = rect.top() + step / 2.0;
    while y < rect.bottom() {
        let mut x = rect.left() + step / 2.0;
        while x < rect.right() {
            shapes.push(egui::Shape::circle_filled(egui::pos2(x, y), 1.0, color));
            x += step;
        }
        y += step;
    }
    ui.painter().set(dots, egui::Shape::Vec(shapes));
}

/// The example's code on a muted ground: the first lines under a fade with "View code",
/// or all of it, and a Copy button in the corner.
fn code_panel(
    ui: &mut egui::Ui,
    theme: &Theme,
    locale: Locale,
    source: &str,
    id: egui::Id,
    radius: u8,
) {
    let open_id = id.with("code-open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
    let long = source.lines().count() > COLLAPSED_LINES + 2;
    let shown: String = if open || !long {
        source.to_owned()
    } else {
        source
            .lines()
            .take(COLLAPSED_LINES)
            .collect::<Vec<_>>()
            .join("\n")
    };
    let fill = theme.colors.bg.subtle;
    let bottom_corners = CornerRadius {
        nw: 0,
        ne: 0,
        sw: radius,
        se: radius,
    };
    let frame = egui::Frame::NONE
        .fill(fill)
        .corner_radius(bottom_corners)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            shell::code_body(ui, "rs", &shown, id.with("code"));
            if long && open {
                ui.vertical_centered(|ui| {
                    if ui
                        .add(
                            Button::new(locale.text("demo:hideCode")).style(
                                ButtonStyle::builder()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .build(ui),
                            ),
                        )
                        .clicked()
                    {
                        open = false;
                    }
                    ui.add_space(12.0);
                });
            }
        });
    let rect = frame.response.rect;
    if long && !open {
        // Fade the last lines into the ground, with the button over the fade.
        let fade = egui::Rect::from_min_max(
            egui::pos2(rect.left(), rect.bottom() - 96.0),
            egui::pos2(rect.right(), rect.bottom() - 24.0),
        );
        let mut mesh = egui::Mesh::default();
        let clear = Color32::from_rgba_unmultiplied(fill.r(), fill.g(), fill.b(), 0);
        mesh.colored_vertex(fade.left_top(), clear);
        mesh.colored_vertex(fade.right_top(), clear);
        mesh.colored_vertex(fade.left_bottom(), fill);
        mesh.colored_vertex(fade.right_bottom(), fill);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(1, 2, 3);
        ui.painter().add(mesh);
        let solid = egui::Rect::from_min_max(fade.left_bottom(), rect.right_bottom());
        ui.painter().rect_filled(solid, bottom_corners, fill);
        let at = egui::Rect::from_center_size(
            egui::pos2(rect.center().x, rect.bottom() - 32.0),
            egui::vec2(rect.width(), theme.button.sm.min_height),
        );
        let clicked = ui
            .scope_builder(
                egui::UiBuilder::new()
                    .max_rect(at)
                    .layout(egui::Layout::top_down(egui::Align::Center)),
                |ui| {
                    ui.add(
                        Button::new(locale.text("demo:viewCode")).style(
                            ButtonStyle::builder()
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .build(ui),
                        ),
                    )
                    .clicked()
                },
            )
            .inner;
        if clicked {
            open = true;
        }
    }
    let corner = egui::Rect::from_min_max(
        egui::pos2(rect.left(), rect.top() + 8.0),
        egui::pos2(
            rect.right() - 8.0,
            rect.top() + 8.0 + theme.button.sm.min_height,
        ),
    );
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(corner)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
        |ui| {
            shell::copy_button(ui, locale, source, id.with("copy"));
        },
    );
    ui.data_mut(|d| d.insert_temp(open_id, open));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_example_has_preview_and_source() {
        for &component in Component::ALL {
            let (examples, file) = examples(component);
            assert_eq!(
                examples.first().map(|(name, _)| *name),
                Some("preview"),
                "{component:?}"
            );
            for (name, _) in examples {
                assert!(
                    function_source(file, name).is_some(),
                    "{component:?}::{name} has no source"
                );
            }
        }
    }

    #[test]
    fn a_demo_is_centered_on_its_first_frame() {
        const WIDTH: f32 = 120.0;
        let demo_id = || egui::Id::unique("centered-demo-rect");
        fn fixed(ui: &mut egui::Ui) {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(WIDTH, 20.0), egui::Sense::hover());
            ui.data_mut(|d| d.insert_temp(egui::Id::unique("centered-demo-rect"), rect));
        }
        let theme = crate::theme().light;
        let ctx = egui::Context::default();
        let mut canvas_rect = egui::Rect::NOTHING;
        let mut output = ctx.run_ui(Default::default(), |ui| {
            canvas_rect = ui
                .scope(|ui| canvas(ui, &theme, egui::Id::unique("canvas"), fixed))
                .response
                .rect;
        });
        output.textures_delta.clear();
        let demo: egui::Rect = ctx.data(|d| d.get_temp(demo_id())).unwrap();
        assert!(
            (demo.center().x - canvas_rect.center().x).abs() < 1.0,
            "{demo:?} is centered in {canvas_rect:?} on the frame that is shown"
        );
    }

    #[test]
    fn every_example_draws_in_both_modes() {
        for mode in [egui::Theme::Light, egui::Theme::Dark] {
            let ctx = egui::Context::default();
            egui_component::set_theme(&ctx, crate::theme());
            ctx.set_theme(mode);
            egui_extras::install_image_loaders(&ctx);
            // Two frames: the second runs with the state the first stored.
            for _ in 0..2 {
                let mut output = ctx.run_ui(Default::default(), |ui| {
                    for &component in Component::ALL {
                        for (name, draw) in examples(component).0 {
                            ui.push_id((component.slug(), *name), draw);
                        }
                    }
                });
                output.textures_delta.clear();
            }
        }
    }
}
