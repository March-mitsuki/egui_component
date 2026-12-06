use egui::{Context, CornerRadius, Frame, Id, Ui};

use crate::{components::utils::CardFrame, theme::Theme};

#[derive(Clone)]
pub struct Style {
    pub outer_frame: Frame,
    pub inner_frame: Frame,
    /// Optional viewport height cap, useful inside long documents.
    pub max_height: Option<f32>,
    /// Minimum viewport height, including inside another scroll area.
    pub min_height: Option<f32>,
    pub auto_shrink: [bool; 2],
}
impl Style {
    /// A plain viewport without a frame or padding.
    pub fn new(_theme: &Theme) -> Self {
        Self {
            outer_frame: Frame::NONE,
            inner_frame: Frame::NONE,
            max_height: None,
            min_height: None,
            auto_shrink: [true, true],
        }
    }

    /// A viewport inside the theme's card frame, with a little padding.
    pub fn new_with_frame(theme: &Theme) -> Self {
        Self {
            outer_frame: CardFrame::new(theme, crate::theme::CardSize::Md)
                .inner_margin(egui::Margin::symmetric(4, 8))
                .frame,
            inner_frame: Frame::NONE.inner_margin(egui::Margin::same(4)),
            ..Self::new(theme)
        }
    }

    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height.max(0.0));
        self
    }

    pub fn min_height(mut self, height: f32) -> Self {
        self.min_height = Some(height.max(0.0));
        self
    }

    pub fn auto_shrink(mut self, axes: [bool; 2]) -> Self {
        self.auto_shrink = axes;
        self
    }

    /// Padding inside the viewport. Unlike `outer_frame` margins, it does not
    /// inset the scrollbar or shrink the scrollable surface.
    pub fn padding(mut self, padding: impl Into<egui::Margin>) -> Self {
        self.inner_frame = self.inner_frame.inner_margin(padding);
        self
    }

    pub fn corner_radius(mut self, corner_radius: CornerRadius) -> Self {
        self.outer_frame = self.outer_frame.corner_radius(corner_radius);
        self
    }
}

pub enum ScrollAxes {
    Vertical,
    Horizontal,
    Both,
}

/// Behavior of [`render`] and [`render_global`], separate from visual styling.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    /// Apply an explicit offset for this frame, e.g. when switching pages.
    pub scroll_offset: Option<egui::Vec2>,
}
impl Options {
    pub fn scroll_offset(mut self, offset: egui::Vec2) -> Self {
        self.scroll_offset = Some(offset);
        self
    }
}

/// Render a scroll area that keeps the scrollbar style of the surrounding `Ui`, which
/// usually comes from the global style.
///
/// Use it to style scrollbars yourself (for example with `ctx.global_style_mut`) while
/// keeping this component's sizing and frames. [`render`] applies this crate's scrollbar
/// style instead; [`mutate_style`] makes that style global.
pub fn render_global(
    ui: &mut Ui,
    id_salt: impl egui::AsIdSalt,
    scroll_axes: ScrollAxes,
    renderer: impl FnOnce(&mut Ui),
    style: Style,
    options: Options,
) {
    show(ui, id_salt, scroll_axes, renderer, style, options, false);
}

/// Render a scroll area with this crate's scrollbar style.
///
/// The scrollbar style is applied to the `Ui` that hosts the content, so any
/// native `egui::ScrollArea` nested inside `renderer` inherits it as well
/// (non-floating, 6px bar, opaque handle). Wrap the nested area in
/// `ui.scope(|ui| { ui.spacing_mut().scroll = ...; ... })` if it needs a
/// different look.
pub fn render(
    ui: &mut Ui,
    id_salt: impl egui::AsIdSalt,
    scroll_axes: ScrollAxes,
    renderer: impl FnOnce(&mut Ui),
    style: Style,
    options: Options,
) {
    show(ui, id_salt, scroll_axes, renderer, style, options, true);
}

fn show(
    ui: &mut Ui,
    id_salt: impl egui::AsIdSalt,
    scroll_axes: ScrollAxes,
    renderer: impl FnOnce(&mut Ui),
    style: Style,
    options: Options,
    own_style: bool,
) {
    style.outer_frame.show(ui, |ui| {
        if own_style {
            // `Frame::show` gives us a child `Ui`, so this style change stays
            // inside the frame and never leaks to the caller's `ui`.
            set_style(ui.style_mut());
        }
        let scroll_axes = match scroll_axes {
            ScrollAxes::Vertical => [false, true],
            ScrollAxes::Horizontal => [true, false],
            ScrollAxes::Both => [true, true],
        };
        let adjusted = ui.make_persistent_id(("egui_component_scroll_adjust", &id_salt));
        let mut scroll = egui::ScrollArea::new(scroll_axes)
            .id_salt(id_salt)
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
            .max_height(style.max_height.unwrap_or_else(|| ui.available_height()))
            .min_scrolled_height(
                style
                    .min_height
                    .unwrap_or(64.0)
                    .min(style.max_height.unwrap_or(f32::INFINITY)),
            )
            .auto_shrink(style.auto_shrink);
        // An explicit offset wins over a correction asked for on the last pass.
        let correction = ui.data_mut(|d| d.remove_temp::<f32>(adjusted));
        if let Some(offset) = options.scroll_offset {
            scroll = scroll.scroll_offset(offset);
        } else if let Some(y) = correction {
            scroll = scroll.vertical_scroll_offset(y);
        }
        let output = scroll.show(ui, |ui| {
            let content = scroll_frame(ui);
            ui.data_mut(|d| {
                d.get_temp_mut_or_default::<Adjusting>(Id::NULL)
                    .0
                    .push((content, 0.0))
            });
            style.inner_frame.show(ui, |ui| {
                renderer(ui);
            });
        });
        let (_, dy) = ui
            .data_mut(|d| d.get_temp_mut_or_default::<Adjusting>(Id::NULL).0.pop())
            .expect("pushed above");
        if dy != 0.0 {
            let y = output.state.unclamped_offset().y + dy;
            ui.data_mut(|d| d.insert_temp(adjusted, y));
        }
    });
}

/// The innermost egui scroll area `ui` is in: the unique id of its content `Ui`.
fn scroll_frame(ui: &Ui) -> Option<Id> {
    ui.stack()
        .iter()
        .find(|frame| frame.kind() == Some(egui::UiKind::ScrollArea))
        .map(|frame| frame.unique_id)
}

/// The scroll areas of this crate being drawn, innermost last: the unique id of each
/// one's content `Ui`, and the change of its offset that its content asked for.
#[derive(Clone, Default)]
struct Adjusting(Vec<(Option<Id>, f32)>);

/// Whether `ui` is directly in one of this crate's scroll areas, which [`adjust`] moves.
pub(crate) fn adjustable(ui: &Ui) -> bool {
    let content = scroll_frame(ui);
    content.is_some()
        && ui.data_mut(|d| {
            d.get_temp_mut_or_default::<Adjusting>(Id::NULL)
                .0
                .last()
                .is_some_and(|(id, _)| *id == content)
        })
}

/// Moves the scroll area `ui` is in by `dy` before the next pass draws, so a pass drawn
/// again already shows it; `virtual_list` keeps the rows in view still with it. egui's own
/// `scroll_with_delta` shows a pass or two later.
///
/// Works only directly in this crate's scroll areas (see [`adjustable`]); returns `false`
/// in any other, or none.
pub(crate) fn adjust(ui: &Ui, dy: f32) -> bool {
    let Some(content) = scroll_frame(ui) else {
        return false;
    };
    ui.data_mut(|d| {
        match d
            .get_temp_mut_or_default::<Adjusting>(Id::NULL)
            .0
            .last_mut()
        {
            Some((id, total)) if *id == Some(content) => {
                *total += dy;
                true
            }
            _ => false,
        }
    })
}

/// mutate style for global context
pub fn mutate_style(ctx: &Context) {
    ctx.global_style_mut(set_style);
}

pub(super) fn set_style(style: &mut egui::Style) {
    style.spacing.scroll.floating = false;
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.floating_width = 6.0;
    style.spacing.scroll.bar_inner_margin = 6.0;
    style.spacing.scroll.bar_outer_margin = 0.0;
    style.spacing.scroll.foreground_color = false;
    style.spacing.scroll.active_background_opacity = 1.0;
    style.spacing.scroll.dormant_background_opacity = 1.0;
    style.spacing.scroll.interact_background_opacity = 1.0;
    style.spacing.scroll.active_handle_opacity = 1.0;
    style.spacing.scroll.dormant_handle_opacity = 1.0;
    style.spacing.scroll.interact_handle_opacity = 1.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_theme() -> Theme {
        crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light
    }

    #[test]
    fn padding_keeps_the_viewport_at_the_parent_edges() {
        let ctx = Context::default();
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(640.0, 480.0),
                )),
                ..Default::default()
            },
            |ui| {
                let available = ui.available_rect_before_wrap();
                let mut content_origin = egui::Pos2::ZERO;
                let response = ui.scope(|ui| {
                    render(
                        ui,
                        "padded-viewport",
                        ScrollAxes::Vertical,
                        |ui| {
                            content_origin = ui.next_widget_position();
                            ui.allocate_space(egui::vec2(120.0, 1500.0));
                        },
                        Style::new(&test_theme())
                            .auto_shrink([false, false])
                            .padding(egui::Margin::same(24)),
                        Default::default(),
                    );
                });
                assert!((response.response.rect.right() - available.right()).abs() < 1.0);
                assert!((response.response.rect.bottom() - available.bottom()).abs() < 1.0);
                assert!((content_origin.x - available.left() - 24.0).abs() < 1.0);
                assert!((content_origin.y - available.top() - 24.0).abs() < 1.0);
            },
        )
        .textures_delta
        .clear();
    }

    #[test]
    fn nested_viewport_respects_explicit_minimum_height() {
        let ctx = Context::default();
        ctx.run_ui(Default::default(), |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                let response = ui.scope(|ui| {
                    render(
                        ui,
                        "nested-height",
                        ScrollAxes::Both,
                        |ui| {
                            ui.allocate_space(egui::vec2(200.0, 600.0));
                        },
                        Style::new(&test_theme())
                            .min_height(180.0)
                            .max_height(180.0)
                            .auto_shrink([false, false]),
                        Default::default(),
                    );
                });
                assert!((response.response.rect.height() - 180.0).abs() < 1.0);
            });
        })
        .textures_delta
        .clear();
    }
}
