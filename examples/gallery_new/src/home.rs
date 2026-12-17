//! The home page: egui_component added up feature by feature, beside a music player
//! drawn live with the features picked, then how to install it.
use crate::{
    i18n::Locale,
    pages::Component,
    player::{self, Features, Player},
    routes::Page,
    shell,
    versions::VERSIONS,
};
use eframe::egui::{self, Color32, CornerRadius, Margin, Stroke, vec2};
use egui_component::{
    animation::{self, Spring},
    components::{badge, button, icon, link, segmented_control, text},
    consts::{DEFAULT_FONT_FAMILY_ALIAS, FONT_MANAGER},
    font::weight::FontWeight,
    icon::lucide,
    theme::{self, ButtonVariant, Theme},
};

/// The widest the home page runs.
const WIDTH: f32 = 1160.0;
const GITHUB: &str = "https://github.com/March-mitsuki/egui_component";

/// The player's accent colors: a name for screen readers and the seed of the scale.
/// The first is the site's own primary color.
pub const ACCENTS: [(&str, Color32); 5] = [
    ("Violet", Color32::from_rgb(0x5b, 0x50, 0xdd)),
    ("Blue", Color32::from_rgb(0x27, 0x74, 0xda)),
    ("Jade", Color32::from_rgb(0x00, 0x95, 0x79)),
    ("Orange", Color32::from_rgb(0xe0, 0x75, 0x24)),
    ("Rose", Color32::from_rgb(0xdb, 0x48, 0x7e)),
];

/// A feature that can be added on top of the components.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Feature {
    Icons,
    Theme,
    Ecml,
    Markdown,
}
impl Feature {
    const ALL: [Self; 4] = [Self::Icons, Self::Theme, Self::Ecml, Self::Markdown];
    fn label(self, locale: Locale) -> &'static str {
        locale.text(match self {
            Self::Icons => "home:featureIcons",
            Self::Theme => "home:featureTheme",
            Self::Ecml => "home:featureEcml",
            Self::Markdown => "home:featureMarkdown",
        })
    }
    /// The Cargo feature, or what it is when it is none.
    fn tag(self) -> &'static str {
        match self {
            Self::Icons => "lucide_icon",
            Self::Theme => "online tool",
            Self::Ecml => "ecml",
            Self::Markdown => "markdown",
        }
    }
    fn cargo(self) -> Option<&'static str> {
        match self {
            Self::Theme => None,
            feature => Some(feature.tag()),
        }
    }
}

/// The features picked when the page opens, in [`Feature::ALL`]'s order.
const PICKED: [bool; 4] = [true, true, false, false];

pub struct Home {
    picked: [bool; 4],
    player: Player,
    /// The quick start's code: 0 the command, 1 Cargo.toml.
    install_tab: usize,
}

/// What the home page asks the app to do.
pub enum HomeAction {
    Go(Page),
    Accent(usize),
}

impl Home {
    pub fn new() -> Self {
        Self {
            picked: PICKED,
            player: Player::new(),
            install_tab: 0,
        }
    }

    /// `accents` are the primary scales of [`ACCENTS`] in the current color mode, and
    /// `accent` the one in use.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        locale: Locale,
        accent: usize,
        accents: &[theme::Color],
    ) -> Option<HomeAction> {
        let mut action = None;
        centered(ui, |ui, width| {
            ui.add_space(72.0);
            let gap = 64.0;
            let wide = width >= 920.0;
            let left = if wide { (width - gap) * 0.54 } else { width };
            // The player is centered beside the intro, by their heights on the last pass.
            let key = egui::Id::unique("home-hero-heights");
            let last: (f32, f32) = ui.data(|d| d.get_temp(key)).unwrap_or((700.0, 540.0));
            let offset = if wide {
                ((last.0 - last.1) / 2.0).max(0.0)
            } else {
                0.0
            };
            let mut heights = last;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                heights.0 = ui
                    .vertical(|ui| {
                        ui.set_width(left);
                        self.intro(ui, theme, locale, &mut action);
                    })
                    .response
                    .rect
                    .height();
                if wide {
                    ui.add_space(gap);
                    ui.vertical(|ui| {
                        ui.set_width(width - left - gap);
                        let player = self.stage(ui, theme, accent, accents, offset, &mut action);
                        heights.1 = player;
                    });
                }
            });
            if !wide {
                ui.add_space(48.0);
                self.stage(ui, theme, accent, accents, 0.0, &mut action);
            } else if (heights.0 - last.0).abs() > 0.5 || (heights.1 - last.1).abs() > 0.5 {
                ui.data_mut(|d| d.insert_temp(key, heights));
                ui.ctx().request_discard("home hero measured its height");
                ui.ctx().request_repaint();
            }
            ui.add_space(96.0);
        });
        rule(ui, theme);
        centered(ui, |ui, width| {
            ui.add_space(72.0);
            self.quick_start(ui, theme, locale, width);
            ui.add_space(88.0);
        });
        footer(ui, theme, locale);
        action
    }

    /// The title, then the features added up into egui_component, and the command
    /// that installs them.
    fn intro(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        locale: Locale,
        action: &mut Option<HomeAction>,
    ) {
        title(ui, theme, locale);
        ui.add_space(14.0);
        text::render(
            ui,
            locale.text("home:lead"),
            text::Style::new(theme)
                .size(18.0)
                .color(theme.colors.fg.subtle),
            Default::default(),
        );
        ui.add_space(32.0);
        ui.spacing_mut().item_spacing.y = 4.0;
        formula_row(
            ui,
            theme,
            Term::Core,
            locale.text("home:featureCore"),
            "default",
        );
        for (feature, picked) in Feature::ALL.iter().zip(&mut self.picked) {
            let term = if *picked { Term::Added } else { Term::Left };
            if formula_row(ui, theme, term, feature.label(locale), feature.tag()).clicked() {
                *picked = !*picked;
            }
        }
        ui.add_space(8.0);
        rule(ui, theme);
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            // Tall enough for the name, so the icon is centered on it.
            ui.set_min_height(52.0);
            ui.spacing_mut().item_spacing.x = 16.0;
            icon::render(
                ui,
                lucide::EQUAL,
                icon::Style::new(theme)
                    .box_size(32.0)
                    .icon_size(28.0)
                    .color(theme.colors.primary.l6),
                Default::default(),
            );
            text::render(
                ui,
                "egui_component",
                text::Style::new(theme)
                    .size(36.0)
                    .font_weight(FontWeight::Bold),
                Default::default(),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if button::render(
                    ui,
                    locale.text("home:reset"),
                    button::Style::new_ghost_sm(theme)
                        .icon_left(button::ButtonIcon::Some(lucide::ROTATE_CCW)),
                    Default::default(),
                )
                .clicked()
                {
                    self.picked = PICKED;
                    *action = Some(HomeAction::Accent(0));
                }
            });
        });
        ui.add_space(16.0);
        install_box(ui, theme, locale, &self.command(true), &self.command(false));
        ui.add_space(20.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            if button::render(
                ui,
                locale.text("home:getStarted"),
                button::Style::new_solid_lg(theme)
                    .icon_right(button::ButtonIcon::Some(lucide::ARROW_RIGHT)),
                Default::default(),
            )
            .clicked()
            {
                *action = Some(HomeAction::Go(Page::Component(Component::ALL[0])));
            }
            let all = self.picked.iter().all(|p| *p);
            let label = if all {
                "home:coreOnly"
            } else {
                "home:selectAll"
            };
            if button::render(
                ui,
                locale.text(label),
                button::Style::new_ghost_lg(theme),
                Default::default(),
            )
            .clicked()
            {
                self.picked = [!all; 4];
            }
        });
    }

    /// The player, `top` below where it starts, on a soft wash of the primary color.
    /// Returns the player's height.
    fn stage(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        accent: usize,
        accents: &[theme::Color],
        top: f32,
        action: &mut Option<HomeAction>,
    ) -> f32 {
        ui.add_space(top);
        let available = ui.available_width();
        let width = available.min(444.0);
        let painter = ui.painter().clone();
        let glow = painter.add(egui::Shape::Noop);
        let features = Features {
            icons: self.picked[0],
            theme: self.picked[1],
            ecml: self.picked[2],
            markdown: self.picked[3],
        };
        let start = ui.cursor().top();
        let stage = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space((available - width) / 2.0);
            ui.vertical(|ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = 0.0;
                // The tools sit apart from the player, so that the card reads as what
                // the library draws.
                let picked = if features.theme {
                    let picked = player::accent_card(ui, theme, accent, accents);
                    ui.add_space(16.0);
                    picked
                } else {
                    None
                };
                let player = ui.scope(|ui| self.player.show(ui, theme, features));
                (picked, player.response.rect)
            })
            .inner
        });
        let (picked, player) = stage.inner;
        if let Some(picked) = picked {
            *action = Some(HomeAction::Accent(picked));
        }
        painter.set(
            glow,
            glow_shape(player.expand2(vec2(120.0, 96.0)), theme.colors.primary.l2),
        );
        stage.response.rect.bottom() - start
    }

    fn cargo_features(&self) -> Vec<&'static str> {
        Feature::ALL
            .iter()
            .zip(self.picked)
            .filter(|(_, picked)| *picked)
            .filter_map(|(feature, _)| feature.cargo())
            .collect()
    }

    /// The install command; `wrapped` breaks it before the features, as a shell
    /// continues a line.
    fn command(&self, wrapped: bool) -> String {
        let features = self.cargo_features();
        let mut command = "cargo add egui_component".to_owned();
        if !features.is_empty() {
            command.push_str(if wrapped { " \\\n    " } else { " " });
            command.push_str("--features ");
            command.push_str(&features.join(","));
        }
        command
    }

    fn manifest(&self) -> String {
        let features: Vec<_> = self
            .cargo_features()
            .iter()
            .map(|f| format!("\"{f}\""))
            .collect();
        let version = VERSIONS.component;
        let component = if features.is_empty() {
            format!("\"{version}\"")
        } else {
            format!(
                "{{ version = \"{version}\", features = [{}] }}",
                features.join(", ")
            )
        };
        format!(
            "[dependencies]\negui = \"{}\"\negui_component = {component}",
            VERSIONS.egui
        )
    }

    fn quick_start(&mut self, ui: &mut egui::Ui, theme: &Theme, locale: Locale, width: f32) {
        let wide = width >= 820.0;
        let gap = 56.0;
        let left = if wide { (width - gap) * 0.42 } else { width };
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.vertical(|ui| {
                ui.set_width(left);
                text::render(
                    ui,
                    locale.text("home:quickStart"),
                    text::Style::new(theme)
                        .size(34.0)
                        .font_weight(FontWeight::Bold),
                    Default::default(),
                );
                ui.add_space(14.0);
                ui.spacing_mut().item_spacing.y = 12.0;
                let body = text::Style::new(theme)
                    .size(16.0)
                    .color(theme.colors.fg.subtle);
                text::render(
                    ui,
                    &locale.format(
                        "home:quickStartBody",
                        &[("version", VERSIONS.component), ("egui", VERSIONS.egui)],
                    ),
                    body.clone(),
                    Default::default(),
                );
                text::render(
                    ui,
                    locale.text("home:quickStartNote"),
                    body,
                    Default::default(),
                );
                ui.add_space(12.0);
                let readme = match locale {
                    Locale::Zh => format!("{GITHUB}/blob/main/README.zh.md"),
                    _ => format!("{GITHUB}/blob/main/README.md"),
                };
                let style = link::Style::button(
                    button::Style::new_outline_lg(theme)
                        .icon_right(button::ButtonIcon::Some(lucide::SQUARE_ARROW_OUT_UP_RIGHT)),
                );
                link::render(
                    ui,
                    locale.text("home:readGuide"),
                    &readme,
                    style,
                    link::Options::default().open(Some(link::Target::NewTab)),
                );
            });
            if wide {
                ui.add_space(gap);
                ui.vertical(|ui| {
                    ui.set_width(width - left - gap);
                    self.install_code(ui, theme, locale);
                });
            }
        });
        if !wide {
            ui.add_space(32.0);
            self.install_code(ui, theme, locale);
        }
    }

    /// The command or Cargo.toml, with the features picked above.
    fn install_code(&mut self, ui: &mut egui::Ui, theme: &Theme, locale: Locale) {
        let (lang, source) = if self.install_tab == 0 {
            ("sh", self.command(false))
        } else {
            ("toml", self.manifest())
        };
        egui::Frame::NONE
            .fill(theme.colors.bg.subtle)
            .stroke(Stroke::new(1.0, shell::line(theme)))
            .corner_radius(CornerRadius::same(14))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 0.0;
                egui::Frame::NONE
                    .inner_margin(Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            segmented_control::render(
                                ui,
                                &mut self.install_tab,
                                &[(0, "Terminal"), (1, "Cargo.toml")],
                                segmented_control::Style::new(theme),
                                Default::default(),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    shell::copy_button(
                                        ui,
                                        theme,
                                        locale,
                                        &source,
                                        egui::Id::unique("home-install-code"),
                                    );
                                },
                            );
                        });
                    });
                let rect = ui.min_rect();
                ui.painter().hline(
                    rect.x_range(),
                    rect.bottom(),
                    Stroke::new(1.0, shell::line(theme)),
                );
                ui.scope(|ui| {
                    ui.set_min_height(112.0);
                    shell::code_body(
                        ui,
                        theme,
                        lang,
                        &source,
                        egui::Id::unique("home-install-body"),
                    );
                });
            });
    }
}

/// A column at most [`WIDTH`] wide, centered, with a margin on narrow screens.
fn centered(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui, f32)) {
    let available = ui.available_width();
    let width = (available - 48.0).min(WIDTH).max(0.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(((available - width) / 2.0).max(0.0));
        ui.vertical(|ui| {
            ui.set_width(width);
            add(ui, width);
        });
    });
}

/// A line across the space available.
fn rule(ui: &mut egui::Ui, theme: &Theme) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(1.0, shell::line(theme)),
    );
}

/// What a line of the sum is: the components, always there, or a feature added or
/// left out.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Term {
    Core,
    Added,
    Left,
}

/// The headline: two lines, with the accent words in the primary color. The size comes
/// down until each line fits whole, so a line never breaks mid-phrase on a wide page.
fn title(ui: &mut egui::Ui, theme: &Theme, locale: Locale) {
    let family = FONT_MANAGER.get_egui_font_family(
        ui.ctx(),
        DEFAULT_FONT_FAMILY_ALIAS,
        FontWeight::ExtraBold,
        false,
    );
    // The accent words stand where the sentence puts `{accent}`.
    let (lead, tail) = locale
        .text("home:title")
        .split_once("{accent}")
        .unwrap_or((locale.text("home:title"), ""));
    let pieces = [
        (lead, theme.colors.fg.base),
        (locale.text("home:titleAccent"), theme.colors.primary.l6),
        (tail, theme.colors.fg.base),
    ];
    let job = |size: f32, wrap: f32| {
        let mut job = egui::text::LayoutJob::default();
        for (text, color) in pieces {
            job.append(
                text,
                0.0,
                egui::TextFormat::simple(egui::FontId::new(size, family.clone()), color),
            );
        }
        job.wrap.max_width = wrap;
        job.halign = egui::Align::LEFT;
        job
    };
    const MAX: f32 = 52.0;
    let width = ui.available_width();
    let natural = ui.fonts_mut(|f| f.layout_job(job(MAX, f32::INFINITY)).size().x);
    let size = (MAX * width / natural.max(1.0)).clamp(32.0, MAX).floor();
    ui.add(egui::Label::new(job(size, width)).selectable(false));
}

/// A line of the sum: a box with a plus, the feature and its Cargo feature. A click
/// adds or removes a feature; the components cannot be removed.
fn formula_row(
    ui: &mut egui::Ui,
    theme: &Theme,
    term: Term,
    label: &str,
    tag: &str,
) -> egui::Response {
    let height = 50.0;
    let sense = if term == Term::Core {
        egui::Sense::hover()
    } else {
        egui::Sense::click()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), sense);
    let added = term != Term::Left;
    if term != Term::Core {
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), added, label)
        });
    }
    let hovered = term != Term::Core && response.hovered();
    let hover = ui
        .ctx()
        .animate_bool_with_time(response.id.with("hover"), hovered, 0.15);
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let corner = CornerRadius::same(theme.corner_radius.lg as u8);
    let row = rect.expand2(vec2(8.0, 0.0));
    if hover > 0.0 {
        ui.painter()
            .rect_filled(row, corner, theme.colors.bg.subtle.gamma_multiply(hover));
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            row,
            corner,
            theme.focus_ring.stroke(),
            egui::StrokeKind::Outside,
        );
    }

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    child.spacing_mut().item_spacing.x = 16.0;
    // The box: the components' icon, or a plus drawn as a solid or outline button.
    let box_style = icon::Style::new(theme).box_size(32.0).icon_size(18.0);
    let box_corner = CornerRadius::same(theme.corner_radius.lg as u8);
    let (fill, stroke, glyph, color) = match term {
        Term::Core => (
            theme.colors.primary.l1,
            Stroke::NONE,
            lucide::LAYERS,
            theme.colors.primary.l6,
        ),
        Term::Added => {
            let palette = theme.colors.primary.to_button_palette(ButtonVariant::Solid);
            let fill = lerp(palette.normal_bg, palette.hover_bg, hover);
            (fill, Stroke::NONE, lucide::PLUS, palette.text_color)
        }
        Term::Left => {
            let tint = theme.colors.primary.l6;
            (
                lerp(theme.colors.bg.base, theme.colors.primary.l0, hover),
                Stroke::new(1.0, lerp(theme.colors.gray.l3, tint, hover)),
                lucide::PLUS,
                lerp(theme.colors.fg.subtle, tint, hover),
            )
        }
    };
    let (box_rect, _) = child.allocate_exact_size(vec2(32.0, 32.0), egui::Sense::hover());
    child
        .painter()
        .rect(box_rect, box_corner, fill, stroke, egui::StrokeKind::Inside);
    if term == Term::Core {
        child.scope_builder(egui::UiBuilder::new().max_rect(box_rect), |ui| {
            icon::render(ui, glyph, box_style.color(color), Default::default());
        });
    } else {
        // The plus is two minus bars. Hovering an added feature turns the upright bar
        // flat onto the other, so the plus becomes a minus for removing the feature.
        let turn = animation::animate(
            ui.ctx(),
            response.id.with("turn"),
            if hovered && added { 1.0 } else { 0.0 },
            Spring::new(0.3, 0.25),
        );
        let icon_rect = egui::Rect::from_center_size(box_rect.center(), vec2(18.0, 18.0));
        let bar = |angle: f32| {
            egui::Image::new(lucide::MINUS)
                .tint(color)
                .rotate(angle, vec2(0.5, 0.5))
                .paint_at(&child, icon_rect);
        };
        bar(0.0);
        bar(std::f32::consts::FRAC_PI_2 * (1.0 + turn));
    }
    let color = match term {
        Term::Left => lerp(theme.colors.fg.subtle, theme.colors.primary.l6, hover),
        _ => lerp(theme.colors.fg.base, theme.colors.primary.l6, hover),
    };
    let weight = if added {
        FontWeight::SemiBold
    } else {
        FontWeight::Medium
    };
    child.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        badge::render(
            ui,
            tag,
            badge::Style::new_outline(theme),
            Default::default(),
        );
        ui.add_space(8.0);
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            text::render(
                ui,
                label,
                text::Style::new(theme)
                    .size(18.0)
                    .font_weight(weight)
                    .color(color)
                    .truncate(true),
                text::Options::default().selectable(false),
            );
        });
    });
    response
}

/// The install command as a code card: a bar with the terminal icon and Copy, a line,
/// then the command. It keeps to one line unless the card is too narrow for it, then
/// breaks with `\`.
fn install_box(ui: &mut egui::Ui, theme: &Theme, locale: Locale, wrapped: &str, line: &str) {
    const SIZE: f32 = 13.5;
    let id = egui::Id::unique("home-install");
    egui::Frame::NONE
        .fill(theme.colors.bg.subtle)
        .stroke(Stroke::new(1.0, shell::line(theme)))
        .corner_radius(CornerRadius::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            egui::Frame::NONE
                .inner_margin(Margin {
                    left: 16,
                    right: 8,
                    top: 6,
                    bottom: 6,
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        // As tall as the button, so the icon centers on it.
                        ui.set_min_height(theme.button.sm.size);
                        icon::render(
                            ui,
                            lucide::TERMINAL,
                            icon::Style::new(theme)
                                .box_size(16.0)
                                .icon_size(16.0)
                                .color(theme.colors.fg.subtle),
                            Default::default(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            shell::copy_button(ui, theme, locale, line, id);
                        });
                    });
                });
            let rect = ui.min_rect();
            ui.painter().hline(
                rect.x_range(),
                rect.bottom(),
                Stroke::new(1.0, shell::line(theme)),
            );
            // Monospace glyphs run about 0.62 em wide; the body has 20 points each side.
            let room = ui.available_width() - 40.0;
            let fits = line.chars().count() as f32 * SIZE * 0.62 <= room;
            shell::code_body(ui, theme, "sh", if fits { line } else { wrapped }, id);
        });
}

/// A soft wash of `color` filling `rect`, strongest in the middle and gone at the edges.
fn glow_shape(rect: egui::Rect, color: Color32) -> egui::Shape {
    let mut mesh = egui::Mesh::default();
    let center = rect.center();
    mesh.colored_vertex(center, color);
    let steps = 64;
    for i in 0..=steps {
        let angle = i as f32 / steps as f32 * std::f32::consts::TAU;
        let point = center
            + vec2(
                angle.cos() * rect.width() / 2.0,
                angle.sin() * rect.height() / 2.0,
            );
        mesh.colored_vertex(point, Color32::TRANSPARENT);
        if i > 0 {
            mesh.add_triangle(0, i, i + 1);
        }
    }
    egui::Shape::mesh(mesh)
}

fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t.clamp(0.0, 1.0))
}

fn footer(ui: &mut egui::Ui, theme: &Theme, locale: Locale) {
    rule(ui, theme);
    egui::Frame::NONE
        .inner_margin(Margin::symmetric(24, 28))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            text::render(
                ui,
                locale.text("home:footer"),
                text::Style::new(theme)
                    .size(14.0)
                    .color(theme.colors.fg.subtle),
                Default::default(),
            );
        });
}
