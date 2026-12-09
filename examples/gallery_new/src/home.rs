//! The home page: the pitch, a few live components, the features, and an ECML
//! template drawn live beside its source.
use crate::{i18n::Locale, pages::Component, routes::Page, shell};
use eframe::egui::{self, CornerRadius, Margin, Stroke};
use egui_component::{
    components::{button, icon, progress, segmented_control, slider, switch, text, text_edit},
    ecml,
    font::weight::FontWeight,
    icon::lucide,
    theme::Theme,
    toast,
};

/// The widest the home page runs.
const WIDTH: f32 = 1200.0;

/// The template of "Write a template, see the result", shown and drawn.
const TEMPLATE: &str = r#"<card>
  <layout item_spacing.y="12.0">
    <text size="heading">Hello, {{ name }}</text>
    <text_edit e-model="name" aria_label="Name" />
    <button @click="greet">Greet</button>
  </layout>
</card>"#;

#[derive(Default)]
struct TemplateState {
    name: String,
    greeted: bool,
}

pub struct Home {
    email: String,
    volume: f32,
    period: usize,
    template: Result<ecml::View<TemplateState>, ecml::Error>,
    template_state: TemplateState,
}

/// What the home page asks the app to do.
pub enum HomeAction {
    Go(Page),
    ToggleDark,
}

impl Home {
    pub fn new() -> Self {
        Self {
            email: "ada@example.com".into(),
            volume: 0.62,
            period: 0,
            template: ecml::View::<TemplateState>::builder()
                .model("name", |s| s.name.clone(), |s, v| s.name = v)
                .on("greet", |s| s.greeted = true)
                .error_window(false)
                .load(ecml::Source::inline("hello.ecml", TEMPLATE)),
            template_state: TemplateState {
                name: "Ada".into(),
                greeted: false,
            },
        }
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        locale: Locale,
        dark: bool,
    ) -> Option<HomeAction> {
        let mut action = None;
        let available = ui.available_width();
        let width = available.min(WIDTH) - 48.0;
        ui.horizontal(|ui| {
            ui.add_space(((available - width) / 2.0).max(0.0));
            ui.vertical(|ui| {
                ui.set_width(width);
                ui.add_space(80.0);
                let wide = width >= 960.0;
                let gap = 48.0;
                if wide {
                    let left = (width - gap) * 0.55;
                    ui.horizontal_top(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width(left);
                            self.hero(ui, theme, locale, &mut action);
                        });
                        ui.add_space(gap);
                        ui.vertical(|ui| {
                            ui.set_width(width - left - gap);
                            self.showcase(ui, theme, locale, dark, &mut action);
                        });
                    });
                } else {
                    self.hero(ui, theme, locale, &mut action);
                    ui.add_space(40.0);
                    self.showcase(ui, theme, locale, dark, &mut action);
                }
                ui.add_space(88.0);
                features(ui, theme, locale, width);
                ui.add_space(88.0);
                self.template(ui, theme, locale);
                ui.add_space(72.0);
            });
        });
        footer(ui, theme, locale);
        action
    }

    fn hero(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        locale: Locale,
        action: &mut Option<HomeAction>,
    ) {
        // A pill with the version, then the title, the pitch and the two calls to action.
        egui::Frame::NONE
            .stroke(Stroke::new(1.0, shell::line(theme)))
            .corner_radius(CornerRadius::same(255))
            .inner_margin(Margin {
                left: 4,
                right: 12,
                top: 4,
                bottom: 4,
            })
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    egui::Frame::NONE
                        .fill(theme.colors.primary.l0)
                        .corner_radius(CornerRadius::same(255))
                        .inner_margin(Margin::symmetric(8, 1))
                        .show(ui, |ui| {
                            text::render(
                                ui,
                                &format!("v{}", crate::versions::VERSIONS.component),
                                text::Style::new(theme)
                                    .size(13.0)
                                    .font_weight(FontWeight::SemiBold)
                                    .color(theme.colors.primary.l6),
                                text::Options::default().selectable(false),
                            );
                        });
                    text::render(
                        ui,
                        locale.text("home:badge"),
                        text::Style::new(theme).size(13.0),
                        Default::default(),
                    );
                });
            });
        ui.add_space(22.0);
        let title = text::Style::new(theme)
            .size(56.0)
            .font_weight(FontWeight::ExtraBold);
        text::render(
            ui,
            locale.text("home:titleLine1"),
            title.clone(),
            Default::default(),
        );
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            text::render(
                ui,
                locale.text("home:titleAccent"),
                title.clone().color(theme.colors.primary.l6),
                Default::default(),
            );
            text::render(ui, locale.text("home:titleRest"), title, Default::default());
        });
        ui.add_space(18.0);
        ui.scope(|ui| {
            ui.set_max_width(ui.available_width().min(540.0));
            text::render(
                ui,
                locale.text("home:lead"),
                text::Style::new(theme)
                    .size(19.0)
                    .color(theme.colors.fg.subtle),
                Default::default(),
            );
        });
        ui.add_space(30.0);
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
            let install = "cargo add egui_component";
            if button::render(
                ui,
                install,
                button::Style::new_outline_lg(theme)
                    .icon_left(button::ButtonIcon::Some(lucide::TERMINAL))
                    .icon_right(button::ButtonIcon::Some(lucide::COPY)),
                button::Options::default().aria_label(locale.text("home:copyInstall")),
            )
            .clicked()
            {
                ui.ctx().copy_text(install.to_owned());
                toast::success(ui.ctx(), locale.text("common:copied"));
            }
        });
    }

    /// Real components, working: the dark mode switch switches the site.
    fn showcase(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        locale: Locale,
        dark: bool,
        action: &mut Option<HomeAction>,
    ) {
        ui.spacing_mut().item_spacing = egui::vec2(14.0, 14.0);
        panel(ui, theme, |ui| {
            strong(ui, theme, locale.text("home:inviteTitle"));
            muted(ui, theme, locale.text("home:inviteBody"));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if button::render(
                        ui,
                        locale.text("home:invite"),
                        button::Style::new_solid_md(theme),
                        Default::default(),
                    )
                    .clicked()
                    {
                        toast::success(
                            ui.ctx(),
                            locale.format("home:invited", &[("email", &self.email)]),
                        );
                    }
                    let field = ui.available_width();
                    text_edit::render(
                        ui,
                        &mut self.email,
                        text_edit::Style::new_outline_md(theme).width(Some(field)),
                        text_edit::Options::default().aria_label(locale.text("home:email")),
                    );
                })
            });
        });
        let half = (ui.available_width() - 14.0) / 2.0;
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(half);
                panel(ui, theme, |ui| {
                    ui.horizontal(|ui| {
                        strong(ui, theme, locale.text("home:darkMode"));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let mut on = dark;
                            if switch::render(
                                ui,
                                &mut on,
                                switch::Style::new(theme),
                                switch::Options::default().aria_label(locale.text("home:darkMode")),
                            )
                            .changed()
                            {
                                *action = Some(HomeAction::ToggleDark);
                            }
                        });
                    });
                });
            });
            ui.vertical(|ui| {
                ui.set_width(half);
                panel(ui, theme, |ui| {
                    ui.horizontal(|ui| {
                        strong(ui, theme, locale.text("home:volume"));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            strong(ui, theme, &format!("{:.0}%", self.volume * 100.0));
                        });
                    });
                });
            });
        });
        panel(ui, theme, |ui| {
            ui.spacing_mut().item_spacing.y = 10.0;
            let choices = [
                (0, locale.text("home:week")),
                (1, locale.text("home:month")),
                (2, locale.text("home:year")),
            ];
            segmented_control::render(
                ui,
                &mut self.period,
                &choices,
                segmented_control::Style::new(theme),
                Default::default(),
            );
            slider::render(
                ui,
                &mut self.volume,
                0.0..=1.0,
                slider::Style::new(theme).width(ui.available_width()),
                slider::Options::default().aria_label(locale.text("home:volume")),
            );
            ui.horizontal(|ui| {
                muted(ui, theme, locale.text("home:syncing"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    strong(ui, theme, "72%");
                });
            });
            progress::render(
                ui,
                Some(0.72),
                progress::Style::new(theme).width(ui.available_width()),
                progress::Options::default().aria_label(locale.text("home:syncing")),
            );
        });
    }

    fn template(&mut self, ui: &mut egui::Ui, theme: &Theme, locale: Locale) {
        text::render(
            ui,
            locale.text("home:templateTitle"),
            text::Style::new(theme)
                .size(34.0)
                .font_weight(FontWeight::Bold),
            Default::default(),
        );
        ui.add_space(6.0);
        text::render(
            ui,
            locale.text("home:templateBody"),
            text::Style::new(theme)
                .size(17.0)
                .color(theme.colors.fg.subtle),
            Default::default(),
        );
        ui.add_space(24.0);
        egui::Frame::NONE
            .stroke(Stroke::new(1.0, shell::line(theme)))
            .corner_radius(CornerRadius::same(18))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let wide = ui.available_width() >= 760.0;
                let source = |ui: &mut egui::Ui| {
                    let corners = if wide {
                        CornerRadius {
                            nw: 18,
                            sw: 18,
                            ne: 0,
                            se: 0,
                        }
                    } else {
                        CornerRadius {
                            nw: 18,
                            ne: 18,
                            sw: 0,
                            se: 0,
                        }
                    };
                    egui::Frame::NONE
                        .fill(theme.colors.bg.subtle)
                        .corner_radius(corners)
                        .show(ui, |ui| {
                            ui.set_min_height(240.0);
                            shell::code_body(
                                ui,
                                theme,
                                "html",
                                TEMPLATE,
                                egui::Id::unique("home-template"),
                            );
                        });
                };
                let mut result = |ui: &mut egui::Ui| {
                    egui::Frame::NONE
                        .inner_margin(Margin::same(32))
                        .show(ui, |ui| {
                            ui.set_max_width(340.0);
                            match &mut self.template {
                                Ok(view) => view.show(ui, theme, &mut self.template_state),
                                Err(error) => {
                                    text::render(
                                        ui,
                                        &error.to_string(),
                                        text::Style::new(theme),
                                        Default::default(),
                                    );
                                }
                            }
                        });
                };
                if wide {
                    let half = ui.available_width() / 2.0;
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.vertical(|ui| {
                            ui.set_width(half);
                            source(ui);
                        });
                        ui.vertical(|ui| {
                            ui.set_width(half);
                            result(ui);
                        });
                    });
                } else {
                    source(ui);
                    result(ui);
                }
            });
        if std::mem::take(&mut self.template_state.greeted) {
            let name = self.template_state.name.trim();
            toast::info(ui.ctx(), locale.format("home:greeted", &[("name", name)]));
        }
    }
}

/// The four reasons to use it, in as many columns as fit.
fn features(ui: &mut egui::Ui, theme: &Theme, locale: Locale, width: f32) {
    let items = [
        (lucide::MONITOR, "home:nativeTitle", "home:nativeBody"),
        (lucide::CODE, "home:ecmlTitle", "home:ecmlBody"),
        (lucide::FILE_TEXT, "home:markdownTitle", "home:markdownBody"),
        (lucide::PALETTE, "home:themeTitle", "home:themeBody"),
    ];
    // Four across, or two, or one: never one left alone on a row.
    let columns = if width >= 880.0 {
        4
    } else if width >= 440.0 {
        2
    } else {
        1
    };
    for row in items.chunks(columns) {
        ui.columns(columns, |cols| {
            for (ui, (glyph, title, body)) in cols.iter_mut().zip(row) {
                panel(ui, theme, |ui| {
                    ui.horizontal(|ui| {
                        egui::Frame::NONE
                            .fill(theme.colors.primary.l0)
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(Margin::same(9))
                            .show(ui, |ui| {
                                icon::render(
                                    ui,
                                    glyph.clone(),
                                    icon::Style::new(theme)
                                        .box_size(18.0)
                                        .icon_size(18.0)
                                        .color(theme.colors.primary.l6),
                                    Default::default(),
                                );
                            });
                    });
                    ui.add_space(6.0);
                    strong(ui, theme, locale.text(title));
                    muted(ui, theme, locale.text(body));
                });
            }
        });
        ui.add_space(16.0);
    }
}

fn footer(ui: &mut egui::Ui, theme: &Theme, locale: Locale) {
    let rect = ui.available_rect_before_wrap();
    ui.painter().hline(
        rect.x_range(),
        rect.top(),
        Stroke::new(1.0, shell::line(theme)),
    );
    egui::Frame::NONE
        .inner_margin(Margin::symmetric(24, 28))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            muted(ui, theme, locale.text("home:footer"));
        });
}

/// A bordered, rounded box.
fn panel(ui: &mut egui::Ui, theme: &Theme, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::NONE
        .stroke(Stroke::new(1.0, shell::line(theme)))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::same(20))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;
            add(ui);
        });
}

fn strong(ui: &mut egui::Ui, theme: &Theme, label: &str) {
    text::render(
        ui,
        label,
        text::Style::new(theme).font_weight(FontWeight::SemiBold),
        Default::default(),
    );
}

fn muted(ui: &mut egui::Ui, theme: &Theme, label: &str) {
    text::render(
        ui,
        label,
        text::Style::new(theme)
            .size(14.0)
            .color(theme.colors.fg.subtle),
        Default::default(),
    );
}
