use super::focus;
use crate::components::icon_button;
use crate::icon::ICONS;
use crate::theme::Theme;
use egui::{Context, Ui};
use egui_component_style_macros::FrameModifier;

#[derive(Clone, Copy, Debug, serde::Deserialize, serde::Serialize)]
pub struct WindowState {
    pub pos: egui::Pos2,
    pub is_collapsed: bool,
    pub is_open: bool,
    pub min_size: egui::Vec2,
    pub header_title_width: f32,
}

impl WindowState {
    pub fn load(ctx: &Context, id: egui::Id) -> Option<Self> {
        ctx.data_mut(|d| d.get_persisted(id))
    }

    pub fn store(&self, ctx: &Context, id: egui::Id) {
        ctx.data_mut(|d| d.insert_persisted(id, *self));
    }
}

#[derive(FrameModifier, Clone)]
pub struct Style {
    pub frame: egui::Frame,
    pub header_frame: egui::Frame,
    /// resize 允许的最小宽度
    /// 如果没有那么是自动计算的 header 的宽度
    pub min_width: Option<f32>,
    /// resize 允许的最小高度
    /// 如果没有那么是自动计算的 header + content 的高度
    pub min_height: Option<f32>,
    /// 如果有，固定宽度为这个值，并设置横向不可 resize
    pub width: Option<f32>,
    /// 如果有，固定高度为这个值，并设置纵向不可 resize
    pub height: Option<f32>,
    /// Header bar height
    pub header_height: f32,
    /// Close button style
    pub close_button_style: icon_button::IconButtonStyle,
}

impl Style {
    pub fn new(theme: &Theme) -> Self {
        let card_frame = super::utils::CardFrame::new(theme, crate::theme::CardSize::Md)
            .inner_margin(egui::Margin::same(0));
        let header_frame = super::utils::CardFrame::new(theme, crate::theme::CardSize::Md)
            .inner_margin(egui::Margin::symmetric(4, 0))
            .outer_margin(egui::Margin::same(4))
            .fill(theme.colors.gray.l0)
            .shadow(egui::Shadow::NONE)
            .stroke(egui::Stroke::NONE)
            .corner_radius(egui::CornerRadius::same(theme.corner_radius.lg as u8))
            .frame;
        Self {
            // It floats over the page, so it casts a dialog's shadow.
            frame: card_frame.frame.shadow(super::utils::dialog_shadow()),
            header_frame,
            min_width: None,
            min_height: None,
            width: None,
            height: None,
            header_height: 36.0,
            close_button_style: icon_button::IconButtonStyle {
                icon_size: 14.0,
                ..icon_button::IconButtonStyle::of(
                    theme,
                    crate::theme::ButtonVariant::Ghost,
                    None,
                    crate::theme::ButtonSize::Sm,
                )
            },
        }
    }

    pub fn min_width(mut self, min_width: f32) -> Self {
        self.min_width = Some(min_width);
        self
    }

    pub fn min_height(mut self, min_height: f32) -> Self {
        self.min_height = Some(min_height);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    pub fn header_height(mut self, header_height: f32) -> Self {
        self.header_height = header_height;
        self
    }

    pub fn header_frame(mut self, header_frame: egui::Frame) -> Self {
        self.header_frame = header_frame;
        self
    }

    pub fn close_button_style(mut self, close_button_style: icon_button::IconButtonStyle) -> Self {
        self.close_button_style = close_button_style;
        self
    }
}

/// Behavior of [`render`], separate from visual styling.
#[derive(Clone, Copy, Debug)]
pub struct Options<'a> {
    /// Where the window first appears. Defaults to (150, 150).
    pub init_pos: egui::Pos2,
    /// Whether the window can be collapsed. Defaults to `true`.
    pub collapsible: bool,
    /// Screen-reader name of the close button, like `aria-label`. Defaults to "Close".
    pub close_aria_label: &'a str,
    /// Screen-reader name of the collapse toggle. Defaults to "Collapse".
    pub collapse_aria_label: &'a str,
}
impl Default for Options<'_> {
    fn default() -> Self {
        Self {
            init_pos: egui::pos2(150.0, 150.0),
            collapsible: true,
            close_aria_label: "Close",
            collapse_aria_label: "Collapse",
        }
    }
}
impl<'a> Options<'a> {
    pub fn init_pos(mut self, init_pos: egui::Pos2) -> Self {
        self.init_pos = init_pos;
        self
    }

    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }

    pub fn close_aria_label(mut self, label: &'a str) -> Self {
        self.close_aria_label = label;
        self
    }

    pub fn collapse_aria_label(mut self, label: &'a str) -> Self {
        self.collapse_aria_label = label;
        self
    }
}

pub fn render(
    ctx: &Context,
    id: egui::Id,
    mut open: Option<&mut bool>,
    title: impl FnOnce(&mut Ui, &mut WindowState),
    content: impl FnOnce(&mut Ui, &mut WindowState),
    style: Style,
    options: Options<'_>,
) {
    // 1. Load or initialize window state
    let mut state = WindowState::load(ctx, id).unwrap_or_else(|| {
        let is_open_init = open.as_ref().is_none_or(|o| **o);
        WindowState {
            pos: options.init_pos,
            is_collapsed: false,
            is_open: is_open_init,
            min_size: egui::vec2(
                style.min_width.unwrap_or(240.0),
                style.min_height.unwrap_or(150.0),
            ),
            header_title_width: 150.0,
        }
    });

    // Sync is_open: if the caller explicitly set open=false, respect it
    if let Some(ref o) = open {
        state.is_open = **o;
    }

    // If the window is closed, do not render the egui::Window at all.
    if !state.is_open {
        state.store(ctx, id);
        return;
    }

    // 2. Prepare Window Builder
    let mut window = egui::Window::new("")
        .id(id)
        .title_bar(false)
        .movable(false)
        .fade_out(false)
        .current_pos(state.pos)
        .frame(style.frame);

    // 3. Apply constraints
    let (min_w, max_w) = match (style.width, style.min_width) {
        (Some(w), _) => (w, w),
        (None, Some(min_w)) => (min_w, f32::INFINITY),
        (None, None) => (state.min_size.x, f32::INFINITY),
    };

    let (min_h, max_h) = if state.is_collapsed {
        (style.header_height, style.header_height)
    } else {
        match (style.height, style.min_height) {
            (Some(h), _) => (h, h),
            (None, Some(min_h)) => (min_h, f32::INFINITY),
            (None, None) => (state.min_size.y, f32::INFINITY),
        }
    };

    let resizable_x = style.width.is_none();
    let resizable_y = style.height.is_none() && !state.is_collapsed;

    if state.is_collapsed {
        window = window
            .resizable(false)
            .min_size([min_w, min_h])
            .max_size([max_w, max_h]);
    } else {
        window = window
            .resizable([resizable_x, resizable_y])
            .default_size(state.min_size)
            .min_size([min_w, min_h])
            .max_size([max_w, max_h]);
    }

    window.show(ctx, |ui| {
        // 1. Allocate the header area first
        let (header_rect, _) = ui.allocate_at_least(
            egui::vec2(ui.available_width(), style.header_height),
            egui::Sense::hover(),
        );

        // 2. Register the drag detector FIRST
        let drag_response = ui.interact(header_rect, id.with("header_drag"), egui::Sense::DRAG);

        if drag_response.dragged() {
            state.pos += drag_response.drag_delta();
        }

        // 3. Draw the background and buttons ON TOP of the drag detector
        let mut header_ui = ui.new_child(egui::UiBuilder::new().max_rect(header_rect));

        style.header_frame.show(&mut header_ui, |ui| {
            ui.horizontal(|ui| {
                let outer_magin_y =
                    style.header_frame.outer_margin.bottom + style.header_frame.outer_margin.top;
                ui.set_height(style.header_height - outer_magin_y as f32);

                // 1. Collapse Toggle Button
                if options.collapsible {
                    let (collapse_rect, collapse_response) =
                        ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::click());

                    if collapse_response.clicked() {
                        state.is_collapsed = !state.is_collapsed;
                    }
                    collapse_response.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::Role::DisclosureTriangle,
                            ui.is_enabled(),
                            options.collapse_aria_label,
                        )
                    });
                    let expanded = !state.is_collapsed;
                    ui.ctx()
                        .accesskit_node_builder(collapse_response.id, |node| {
                            node.set_expanded(expanded)
                        });

                    // Animate the collapse icon rotation
                    let openness = ui
                        .ctx()
                        .animate_bool_responsive(id.with("collapse_anim"), !state.is_collapsed);
                    let angle = (openness - 1.0) * std::f32::consts::FRAC_PI_2;
                    let tint = style.close_button_style.palette.text_color;

                    egui::Image::new(ICONS.arrow_down.clone())
                        .tint(tint)
                        .rotate(angle, egui::vec2(0.5, 0.5))
                        .paint_at(ui, collapse_rect);
                    focus::ring(
                        ui,
                        &collapse_response,
                        collapse_rect,
                        style.close_button_style.corner_radius,
                        style.close_button_style.focus_ring,
                    );
                    collapse_response.on_hover_cursor(egui::CursorIcon::PointingHand);
                }

                // 2. Title closure
                let start_x = ui.cursor().min.x;
                title(ui, &mut state);
                let end_x = ui.cursor().min.x;
                state.header_title_width = (end_x - start_x).max(0.0);

                // 3. Close Button
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            icon_button::IconButton::new(
                                ICONS.close.clone(),
                                options.close_aria_label,
                            )
                            .style(style.close_button_style),
                        )
                        .clicked()
                    {
                        state.is_open = false;
                    }
                });
            });
        });

        let item_spacing = ctx.global_style().spacing.item_spacing;

        let mut next_min_w = state.header_title_width + 80.0 + item_spacing.x;
        let mut next_min_h = style.header_height;

        // Render Window Body only if not collapsed
        if !state.is_collapsed {
            let scroll_output = egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    content(ui, &mut state);
                });

            // Height should fit the header + item_spacing + body content
            next_min_h += item_spacing.y + scroll_output.content_size.y;
        }

        // Apply style constraints on computed minimum size
        if let Some(min_w_limit) = style.min_width {
            next_min_w = next_min_w.max(min_w_limit);
        }
        if let Some(min_h_limit) = style.min_height {
            next_min_h = next_min_h.max(min_h_limit);
        }

        // Save the calculated inner minimum size for the next frame
        state.min_size = egui::vec2(next_min_w, next_min_h);
    });

    // Sync state.is_open back to caller's open boolean.
    // The header closure may have set state.is_open = false.
    if let Some(ref mut o) = open {
        **o = state.is_open;
    }

    state.store(ctx, id);
}
