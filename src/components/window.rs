//! A floating, draggable, collapsible window with a custom title bar.
use super::focus;
use crate::components::{icon_button, text};
use crate::icon::ICONS;
use crate::theme::Theme;
use egui::{Context, InnerResponse, Ui};

/// What a window remembers between frames, persisted with egui's memory.
#[derive(Clone, Copy, Debug, serde::Deserialize, serde::Serialize)]
struct WindowState {
    pos: egui::Pos2,
    is_collapsed: bool,
    is_open: bool,
    min_size: egui::Vec2,
    header_title_width: f32,
}

impl WindowState {
    fn load(ctx: &Context, id: egui::Id) -> Option<Self> {
        ctx.data_mut(|d| d.get_persisted(id))
    }

    fn store(&self, ctx: &Context, id: egui::Id) {
        ctx.data_mut(|d| d.insert_persisted(id, *self));
    }
}

/// How a [`Window`] looks. Start from [`WindowStyle::builder`].
#[derive(Clone, Debug, PartialEq)]
pub struct WindowStyle {
    pub frame: egui::Frame,
    pub header_frame: egui::Frame,
    /// Height of the title bar.
    pub header_height: f32,
    pub title: text::TextStyle,
    /// The close button, whose colors also tint the collapse toggle.
    pub close_button: icon_button::IconButtonStyle,
}

style_builder! {
    /// The look of the theme set with [`crate::set_theme`], for the current light or dark mode.
    WindowStyle => WindowStyleBuilder {
    }
    |theme, b| WindowStyle::of(theme)
}

impl WindowStyle {
    pub(crate) fn of(theme: &Theme) -> Self {
        let card_frame = super::utils::card_frame(theme, crate::theme::CardSize::Md)
            .inner_margin(egui::Margin::same(0));
        let header_frame = super::utils::card_frame(theme, crate::theme::CardSize::Md)
            .inner_margin(egui::Margin::symmetric(4, 0))
            .outer_margin(egui::Margin::same(4))
            .fill(theme.colors.gray.l0)
            .shadow(egui::Shadow::NONE)
            .stroke(egui::Stroke::NONE)
            .corner_radius(egui::CornerRadius::same(theme.corner_radius.lg as u8));
        Self {
            // It floats over the page, so it casts a dialog's shadow.
            frame: card_frame.shadow(super::utils::dialog_shadow()),
            header_frame,
            header_height: 36.0,
            title: text::TextStyle::of(theme, text::TextVariant::Body),
            close_button: icon_button::IconButtonStyle {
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
}

/// A floating window with a title bar you drag it by, a collapse toggle and a close
/// button, like [`egui::Window`]. Its body scrolls.
///
/// ```ignore
/// Window::new("Inspector")
///     .open(&mut open)
///     .show(ctx, |ui| ui.label("Hello"));
/// ```
#[must_use = "call .show(ctx, |ui| ..) to draw the window"]
pub struct Window<'a> {
    title: String,
    id: Option<egui::Id>,
    open: Option<&'a mut bool>,
    style: Option<WindowStyle>,
    default_pos: egui::Pos2,
    collapsible: bool,
    width: Option<f32>,
    height: Option<f32>,
    min_width: Option<f32>,
    min_height: Option<f32>,
    close_aria_label: String,
    collapse_aria_label: String,
}

impl<'a> Window<'a> {
    /// The title also makes the id unless [`Self::id`] is set, as for [`egui::Window::new`].
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            id: None,
            open: None,
            style: None,
            default_pos: egui::pos2(150.0, 150.0),
            collapsible: true,
            width: None,
            height: None,
            min_width: None,
            min_height: None,
            close_aria_label: "Close".to_owned(),
            collapse_aria_label: "Collapse".to_owned(),
        }
    }

    /// A unique id, for windows that share a title.
    pub fn id(mut self, id: egui::Id) -> Self {
        self.id = Some(id);
        self
    }

    /// Shows the window while `open` is true; the close button sets it to false.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn style(mut self, style: WindowStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Where the window first appears. Defaults to (150, 150).
    pub fn default_pos(mut self, pos: impl Into<egui::Pos2>) -> Self {
        self.default_pos = pos.into();
        self
    }

    /// Whether the title bar has a collapse toggle. Defaults to `true`.
    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }

    /// A fixed width; the window can then only be resized vertically.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// A fixed height; the window can then only be resized horizontally.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// The narrowest it can be resized to. Defaults to fitting the title bar.
    pub fn min_width(mut self, min_width: f32) -> Self {
        self.min_width = Some(min_width);
        self
    }

    /// The shortest it can be resized to. Defaults to fitting the title bar and body.
    pub fn min_height(mut self, min_height: f32) -> Self {
        self.min_height = Some(min_height);
        self
    }

    /// Screen-reader name of the close button, like `aria-label`. Defaults to "Close".
    pub fn close_aria_label(mut self, label: impl Into<String>) -> Self {
        self.close_aria_label = label.into();
        self
    }

    /// Screen-reader name of the collapse toggle. Defaults to "Collapse".
    pub fn collapse_aria_label(mut self, label: impl Into<String>) -> Self {
        self.collapse_aria_label = label.into();
        self
    }

    /// Returns `None` while closed; `inner` is `None` while collapsed.
    pub fn show<R>(
        self,
        ctx: &Context,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> Option<InnerResponse<Option<R>>> {
        let Self {
            title,
            id,
            mut open,
            style,
            default_pos,
            collapsible,
            width,
            height,
            min_width,
            min_height,
            close_aria_label,
            collapse_aria_label,
        } = self;
        let id = id.unwrap_or_else(|| egui::Id::unique(&title));
        let style = style.unwrap_or_else(|| crate::theme::with_ctx(ctx, WindowStyle::of));
        let (close_aria_label, collapse_aria_label) =
            (close_aria_label.as_str(), collapse_aria_label.as_str());
        // 1. Load or initialize window state
        let mut state = WindowState::load(ctx, id).unwrap_or_else(|| {
            let is_open_init = open.as_ref().is_none_or(|o| **o);
            WindowState {
                pos: default_pos,
                is_collapsed: false,
                is_open: is_open_init,
                min_size: egui::vec2(min_width.unwrap_or(240.0), min_height.unwrap_or(150.0)),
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
            return None;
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
        let (min_w, max_w) = match (width, min_width) {
            (Some(w), _) => (w, w),
            (None, Some(min_w)) => (min_w, f32::INFINITY),
            (None, None) => (state.min_size.x, f32::INFINITY),
        };

        let (min_h, max_h) = if state.is_collapsed {
            (style.header_height, style.header_height)
        } else {
            match (height, min_height) {
                (Some(h), _) => (h, h),
                (None, Some(min_h)) => (min_h, f32::INFINITY),
                (None, None) => (state.min_size.y, f32::INFINITY),
            }
        };

        let resizable_x = width.is_none();
        let resizable_y = height.is_none() && !state.is_collapsed;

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

        let shown = window.show(ctx, |ui| {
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
                    let outer_magin_y = style.header_frame.outer_margin.bottom
                        + style.header_frame.outer_margin.top;
                    ui.set_height(style.header_height - outer_magin_y as f32);

                    // 1. Collapse Toggle Button
                    if collapsible {
                        let (collapse_rect, collapse_response) =
                            ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::click());

                        if collapse_response.clicked() {
                            state.is_collapsed = !state.is_collapsed;
                        }
                        collapse_response.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::DisclosureTriangle,
                                ui.is_enabled(),
                                collapse_aria_label,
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
                        let tint = style.close_button.palette.text_color;

                        egui::Image::new(ICONS.arrow_down.clone())
                            .tint(tint)
                            .rotate(angle, egui::vec2(0.5, 0.5))
                            .paint_at(ui, collapse_rect);
                        focus::ring(
                            ui,
                            &collapse_response,
                            collapse_rect,
                            style.close_button.corner_radius,
                            style.close_button.focus_ring,
                        );
                        collapse_response.on_hover_cursor(egui::CursorIcon::PointingHand);
                    }

                    // 2. Title
                    let start_x = ui.cursor().min.x;
                    ui.add(
                        super::text::Text::new(title.as_str())
                            .style(style.title.clone())
                            .selectable(false),
                    );
                    let end_x = ui.cursor().min.x;
                    state.header_title_width = (end_x - start_x).max(0.0);

                    // 3. Close Button
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(
                                icon_button::IconButton::new(ICONS.close.clone(), close_aria_label)
                                    .style(style.close_button),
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
            let mut inner = None;
            if !state.is_collapsed {
                let scroll_output = egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, content);
                inner = Some(scroll_output.inner);

                // Height should fit the header + item_spacing + body content
                next_min_h += item_spacing.y + scroll_output.content_size.y;
            }

            // Apply style constraints on computed minimum size
            if let Some(min_w_limit) = min_width {
                next_min_w = next_min_w.max(min_w_limit);
            }
            if let Some(min_h_limit) = min_height {
                next_min_h = next_min_h.max(min_h_limit);
            }

            // Save the calculated inner minimum size for the next frame
            state.min_size = egui::vec2(next_min_w, next_min_h);
            inner
        });

        // Sync state.is_open back to caller's open boolean.
        // The header closure may have set state.is_open = false.
        if let Some(ref mut o) = open {
            **o = state.is_open;
        }

        state.store(ctx, id);
        shown.map(|shown| InnerResponse::new(shown.inner.flatten(), shown.response))
    }
}
