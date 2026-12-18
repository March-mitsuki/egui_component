//! The theme generator: a brand color, a neutral tone, a corner radius and a focus
//! ring make a theme for every component, previewed live in light and dark, with
//! any field adjustable and the result as `theme.json`.
use crate::i18n::Locale;
use eframe::egui::{self, Color32};
use egui_component::{
    components::{
        accordion, button, card, color_picker, drawer, icon, modal, segmented_control, select,
        slider, switch, text, text_edit,
    },
    font::weight::FontWeight,
    icon::lucide,
    theme::{Theme, UiTheme},
    theme_gen::{self, NeutralTone, Options},
};
use serde_json::Value;
use std::collections::BTreeMap;

pub struct Generator {
    base: UiTheme,
    options: Options,
    gallery_preset: bool,
    seed_hex: String,
    overrides: BTreeMap<String, Value>,
    mode: u8,
    /// Whether the drawer with every field is open.
    advanced: bool,
    /// Seed colors the user picked for scales other than primary, which then follow
    /// them in both modes, as primary follows the brand seed.
    scale_seeds: BTreeMap<&'static str, Color32>,
    edit_dark: bool,
    json: String,
    message: String,
    /// Result of auditing the pasted JSON; never applied to the editor.
    audit: Option<Result<[Vec<theme_gen::ContrastCheck>; 2], String>>,
    project: String,
    notifications: bool,
    visibility: usize,
    saved: bool,
}
impl Generator {
    pub fn new(base: UiTheme) -> Self {
        Self {
            base,
            options: Options::default(),
            gallery_preset: false,
            seed_hex: "#6B65F5".into(),
            overrides: Default::default(),
            mode: 0,
            advanced: false,
            scale_seeds: BTreeMap::new(),
            edit_dark: false,
            json: String::new(),
            message: String::new(),
            audit: None,
            project: "My project".into(),
            notifications: true,
            visibility: 0,
            saved: false,
        }
    }
    fn generated(&self) -> UiTheme {
        let mut theme = self.generated_without_seeds();
        for (name, seed) in &self.scale_seeds {
            for (t, dark) in [(&mut theme.light, false), (&mut theme.dark, true)] {
                let generated = theme_gen::color_scale(*seed, t, dark);
                if let Some(scale) = scale_mut(t, name) {
                    *scale = generated;
                }
            }
        }
        theme
    }
    fn generated_without_seeds(&self) -> UiTheme {
        if self.gallery_preset {
            // The preset keeps its colors; only the focus ring follows the options.
            let mut theme = self.base.clone();
            let o = self.options;
            theme_gen::apply_focus_ring(
                &mut theme.light,
                o.focus_ring_color_light,
                o.focus_ring_width,
            );
            theme_gen::apply_focus_ring(
                &mut theme.dark,
                o.focus_ring_color_dark,
                o.focus_ring_width,
            );
            theme
        } else {
            theme_gen::generate(&self.base, self.options)
        }
    }
    /// Audit the pasted JSON in both modes without touching the editor.
    fn check_contrast(&mut self) {
        self.audit = Some(
            UiTheme::from_json_bytes(self.json.as_bytes())
                .map(|t| [theme_gen::audit(&t.light), theme_gen::audit(&t.dark)])
                .map_err(|e| e.to_string()),
        );
    }
    fn select_gallery_preset(&mut self) {
        self.gallery_preset = true;
        self.overrides.clear();
        // The seed field shows the preset's own brand color.
        self.seed_hex = self.base.light.colors.primary.l6.to_hex();
    }
    fn select_seed(&mut self, seed: Color32) {
        self.gallery_preset = false;
        self.options.seed = seed;
        self.seed_hex = seed.to_hex();
    }
    fn value(&self) -> Value {
        let mut value = serde_json::to_value(self.generated()).unwrap();
        for (path, v) in &self.overrides {
            if let Some(target) = value.pointer_mut(path) {
                *target = v.clone();
            }
        }
        value
    }
    pub fn theme(&self) -> UiTheme {
        serde_json::from_value(self.value()).expect("validated theme overrides")
    }
    /// The page below the header: its title, the settings, and the preview beside them
    /// when there is room. Returns the theme to use for the site when "Apply" is pressed.
    ///
    /// `site` is the theme the rest of the page uses, set back in the context after the
    /// preview, which sets the theme being made.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        shell: &Theme,
        site: &UiTheme,
        locale: Locale,
    ) -> Option<UiTheme> {
        let mut apply = None;
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
        self.page_header(ui, shell, locale);
        ui.add_space(32.0);
        if ui.available_width() > 900.0 {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(360.0);
                    self.controls(ui, shell, locale, &mut apply);
                });
                ui.add_space(24.0);
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    self.preview(ui, shell, site, locale);
                });
            });
        } else {
            self.controls(ui, shell, locale, &mut apply);
            ui.add_space(24.0);
            self.preview(ui, shell, site, locale);
        }
        self.advanced_drawer(ui, shell, locale);
        apply
    }
    /// Every field of the theme, in a drawer from the right: seed colors for the color
    /// scales, then each group of one mode's fields in its own accordion.
    fn advanced_drawer(&mut self, ui: &mut egui::Ui, shell: &Theme, locale: Locale) {
        let title = locale.text("generator:advancedSettings");
        let response = drawer::render(
            ui.ctx(),
            "generator-advanced",
            self.advanced,
            |slots| {
                slots.header(move |ui| {
                    modal::render_header(ui, shell, title, Default::default());
                });
                slots.body(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                    self.advanced_fields(ui, shell, locale);
                });
            },
            drawer::Style::new(shell).width(480.0),
            Default::default(),
        );
        if response.should_close() {
            self.advanced = false;
        }
    }
    fn advanced_fields(&mut self, ui: &mut egui::Ui, shell: &Theme, locale: Locale) {
        hint(
            ui,
            locale.text("generator:editedFieldsStayFixedWhenTheSeedChanges"),
            shell.colors.fg.subtle,
        );
        let generated = self.generated();
        accordion::render(
            ui,
            ui.make_persistent_id("advanced-scales"),
            locale.text("generator:colorScales"),
            None,
            |ui| {
                hint(
                    ui,
                    locale.text("generator:colorScalesHint"),
                    shell.colors.fg.subtle,
                );
                for name in SEEDED_SCALES {
                    ui.push_id(name, |ui| {
                        self.scale_seed_row(ui, name, &generated, shell, locale);
                    });
                }
            },
            accordion::Style::new(shell),
            accordion::Options::default().default_open(true),
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            segmented_control::render(
                ui,
                &mut self.edit_dark,
                &[
                    (false, locale.text("common:light")),
                    (true, locale.text("common:dark")),
                ],
                segmented_control::Style::new(shell),
                Default::default(),
            );
            if !self.overrides.is_empty()
                && ui
                    .add(
                        button::Button::new(locale.text("generator:resetAllOverrides"))
                            .palette(ButtonPalette::from_theme(ui, ButtonVariant::Ghost, None))
                            .metrics(ButtonMetrics::from_theme(ui, ButtonSize::Sm))
                            .icon_left(lucide::ROTATE_CCW),
                    )
                    .clicked()
            {
                self.overrides.clear();
            }
        });
        let generated = serde_json::to_value(&generated).unwrap();
        let mut current = self.value();
        let mode = if self.edit_dark { "dark" } else { "light" };
        for (key, title) in [
            ("colors/bg", "bg"),
            ("colors/fg", "fg"),
            ("focus_ring", "focus_ring"),
            ("corner_radius", "corner_radius"),
            ("text_size", "text_size"),
            ("button", "button"),
            ("avatar", "avatar"),
        ] {
            let path = format!("/{mode}/{key}");
            let pointer = format!("/{key}");
            let (Some(value), Some(generated)) = (
                current[mode].pointer_mut(&pointer),
                generated[mode].pointer(&pointer),
            ) else {
                continue;
            };
            let edited = self.overrides.keys().any(|p| p.starts_with(&path));
            let title = if edited {
                format!("{title} •")
            } else {
                title.to_owned()
            };
            accordion::render(
                ui,
                ui.make_persistent_id(("advanced", key)),
                title,
                None,
                |ui| {
                    // Groups of groups, such as the button sizes, draw a line beside each
                    // group; a group of plain values gets the same line beside it.
                    let nested = value
                        .as_object()
                        .is_some_and(|object| object.values().any(Value::is_object));
                    let mut edit = |ui: &mut egui::Ui| {
                        edit_value(
                            ui,
                            value,
                            generated,
                            &path,
                            &mut self.overrides,
                            locale,
                            shell,
                        );
                    };
                    if nested {
                        edit(ui);
                    } else {
                        ui.indent(key, edit);
                    }
                },
                accordion::Style::new(shell),
                Default::default(),
            );
        }
    }
    /// One color scale: its ten steps, and the seed color it is made from.
    fn scale_seed_row(
        &mut self,
        ui: &mut egui::Ui,
        name: &'static str,
        generated: &UiTheme,
        shell: &Theme,
        locale: Locale,
    ) {
        let mut light = generated.light.clone();
        let Some(scale) = scale_mut(&mut light, name).copied() else {
            return;
        };
        row(ui, |ui| {
            let label = themed_label(ui, name, shell);
            ui.add_space((64.0 - label.rect.width()).max(0.0));
            let mut seed = self.scale_seeds.get(name).copied().unwrap_or(scale.l6);
            if color_picker::render(
                ui,
                ui.make_persistent_id(("scale-seed", name)),
                &mut seed,
                color_picker::Style::new(shell),
                Default::default(),
            )
            .changed()
            {
                let [r, g, b, _] = seed.to_srgba_unmultiplied();
                self.scale_seeds.insert(name, Color32::from_rgb(r, g, b));
            }
            let steps = [
                scale.l0, scale.l1, scale.l2, scale.l3, scale.l4, scale.l5, scale.l6, scale.l7,
                scale.l8, scale.l9,
            ];
            ui.spacing_mut().item_spacing.x = 2.0;
            for step in steps {
                swatch(ui, step, 18.0, shell);
            }
            ui.spacing_mut().item_spacing.x = 8.0;
            if self.scale_seeds.contains_key(name)
                && action(ui, locale.text("generator:auto"), lucide::ROTATE_CCW, shell).clicked()
            {
                self.scale_seeds.remove(name);
            }
        });
    }
    fn page_header(&mut self, ui: &mut egui::Ui, shell: &Theme, locale: Locale) {
        text::render(
            ui,
            locale.text("nav:themeGenerator"),
            text::Style::new(shell)
                .size(40.0)
                .font_weight(FontWeight::Bold),
            Default::default(),
        );
        ui.add_space(4.0);
        text::render(
            ui,
            locale.text("generator:startWithABrandColorBuildAThemeForEveryComponent"),
            text::Style::new(shell)
                .size(18.0)
                .color(shell.colors.fg.subtle),
            Default::default(),
        );
    }
    fn controls(
        &mut self,
        ui: &mut egui::Ui,
        shell: &Theme,
        locale: Locale,
        apply: &mut Option<UiTheme>,
    ) {
        let previous_options = self.options;
        section(
            ui,
            shell,
            lucide::PALETTE,
            locale.text("generator:brand"),
            |ui| {
                field_label(ui, locale.text("generator:presets"), shell);
                ui.horizontal_wrapped(|ui| {
                    if preset_chip(
                        ui,
                        locale.text("generator:galleryPreset"),
                        shell.colors.fg.base,
                        lucide::SPARKLES,
                        self.gallery_preset,
                        shell,
                    )
                    .clicked()
                    {
                        self.select_gallery_preset();
                    }
                    for (name, hex) in PRESETS {
                        let color = Color32::from_hex(hex).unwrap();
                        let selected = !self.gallery_preset && self.options.seed == color;
                        if preset_chip(ui, name, color, lucide::CIRCLE, selected, shell).clicked() {
                            self.select_seed(color);
                        }
                    }
                });
                ui.add_space(4.0);
                field_label(ui, locale.text("generator:brandSeed"), shell);
                let mut hex_typed = false;
                ui.horizontal(|ui| {
                    if color_picker::render(
                        ui,
                        ui.make_persistent_id("seed-color"),
                        &mut self.options.seed,
                        color_picker::Style::new(shell),
                        Default::default(),
                    )
                    .changed()
                    {
                        let [r, g, b, _] = self.options.seed.to_srgba_unmultiplied();
                        self.select_seed(Color32::from_rgb(r, g, b));
                    }
                    hex_typed = text_edit::render(
                        ui,
                        &mut self.seed_hex,
                        text_edit::Style::new_outline_md(shell).width(Some(140.0)),
                        Default::default(),
                    )
                    .changed();
                });
                if let Ok(c) = Color32::from_hex(&self.seed_hex) {
                    // A seed typed while the gallery preset is selected leaves the
                    // preset, as picking one does.
                    if hex_typed {
                        let [r, g, b, _] = c.to_srgba_unmultiplied();
                        self.gallery_preset = false;
                        self.options.seed = Color32::from_rgb(r, g, b);
                    }
                } else {
                    hint(
                        ui,
                        locale.text("generator:enterAValidHexColor"),
                        shell.colors.red.l6,
                    );
                }
                hint(
                    ui,
                    locale.text("generator:solidColorsMayBeAdjustedForReadableText"),
                    shell.colors.fg.subtle,
                );
            },
        );
        section(
            ui,
            shell,
            lucide::LAYERS,
            locale.text("generator:surfaces"),
            |ui| {
                field_label(ui, locale.text("generator:neutralTone"), shell);
                segmented_control::render(
                    ui,
                    &mut self.options.neutral,
                    &[
                        (NeutralTone::Neutral, locale.text("generator:neutral")),
                        (NeutralTone::Cool, locale.text("generator:cool")),
                        (NeutralTone::Warm, locale.text("generator:warm")),
                    ],
                    segmented_control::Style::new(shell),
                    Default::default(),
                );
                ui.add_space(4.0);
                field_label(ui, locale.text("generator:radius"), shell);
                slider_with_input(ui, "radius", &mut self.options.radius, 0.0..=16.0, shell);
            },
        );
        if self.options.seed != previous_options.seed
            || self.options.neutral != previous_options.neutral
            || self.options.radius != previous_options.radius
        {
            self.gallery_preset = false;
        }
        section(
            ui,
            shell,
            lucide::SCAN,
            locale.text("generator:focusRing"),
            |ui| {
                let o = &mut self.options;
                let was_custom =
                    o.focus_ring_color_light.is_some() || o.focus_ring_color_dark.is_some();
                let mut custom = was_custom;
                segmented_control::render(
                    ui,
                    &mut custom,
                    &[
                        (false, locale.text("generator:focusAuto")),
                        (true, locale.text("generator:focusCustom")),
                    ],
                    segmented_control::Style::new(shell),
                    Default::default(),
                );
                let theme = self.theme();
                if custom && !was_custom {
                    // Start from the derived colors so users fine-tune a good ring.
                    self.options.focus_ring_color_light = Some(theme.light.focus_ring.color);
                    self.options.focus_ring_color_dark = Some(theme.dark.focus_ring.color);
                } else if !custom {
                    self.options.focus_ring_color_light = None;
                    self.options.focus_ring_color_dark = None;
                }
                for (dark, mode, t) in [
                    (false, locale.text("common:light"), &theme.light),
                    (true, locale.text("common:dark"), &theme.dark),
                ] {
                    let option = if dark {
                        &mut self.options.focus_ring_color_dark
                    } else {
                        &mut self.options.focus_ring_color_light
                    };
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if custom {
                            let mut color = t.focus_ring.color;
                            if color_picker::render(
                                ui,
                                ui.make_persistent_id(("focus-color", dark)),
                                &mut color,
                                color_picker::Style::new(shell),
                                Default::default(),
                            )
                            .changed()
                            {
                                *option = Some(color);
                            }
                        } else {
                            swatch(ui, t.focus_ring.color, 20.0, shell);
                        }
                        field_label(ui, &format!("{mode}  {}", hex(t.focus_ring.color)), shell);
                        if custom && option.is_some() {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if action(
                                        ui,
                                        locale.text("generator:auto"),
                                        lucide::ROTATE_CCW,
                                        shell,
                                    )
                                    .clicked()
                                    {
                                        *option = None;
                                    }
                                },
                            );
                        }
                    });
                    if custom {
                        focus_ring_contrast(ui, t, shell, locale);
                    }
                }
                hint(
                    ui,
                    if custom {
                        locale.text("generator:focusCustomHint")
                    } else {
                        locale.text("generator:focusAutoHint")
                    },
                    shell.colors.fg.subtle,
                );
                ui.add_space(4.0);
                field_label(ui, locale.text("generator:focusWidth"), shell);
                slider_with_input(
                    ui,
                    "focus-width",
                    &mut self.options.focus_ring_width,
                    1.0..=4.0,
                    shell,
                );
            },
        );
        ui.horizontal_wrapped(|ui| {
            if ui
                .add(
                    button::Button::new(locale.text("generator:applyToGallery"))
                        .palette(ButtonPalette::from_theme(
                            ui,
                            ButtonVariant::Solid,
                            Some(shell.colors.primary),
                        ))
                        .icon_left(lucide::CHECK),
                )
                .clicked()
            {
                *apply = Some(self.theme());
            }
            if ui
                .add(
                    button::Button::new(locale.text("generator:resetAll"))
                        .palette(ButtonPalette::from_theme(ui, ButtonVariant::Ghost, None))
                        .icon_left(lucide::ROTATE_CCW),
                )
                .clicked()
            {
                let base = self.base.clone();
                *self = Self::new(base);
            }
        });
        ui.add_space(8.0);
        let edited = if self.overrides.is_empty() && self.scale_seeds.is_empty() {
            String::new()
        } else {
            format!(" ({})", self.overrides.len() + self.scale_seeds.len())
        };
        if ui
            .add(
                button::Button::new(&format!(
                    "{}{edited}",
                    locale.text("generator:advancedSettings")
                ))
                .palette(ButtonPalette::from_theme(ui, ButtonVariant::Outline, None))
                .icon_left(lucide::SLIDERS_HORIZONTAL),
            )
            .clicked()
        {
            self.advanced = true;
        }
        ui.add_space(8.0);
        section(
            ui,
            shell,
            lucide::BRACES,
            locale.text("generator:importExport"),
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    if action(ui, locale.text("generator:copyJson"), lucide::COPY, shell).clicked()
                    {
                        self.json = serde_json::to_string_pretty(&self.theme()).unwrap();
                        ui.ctx().copy_text(self.json.clone());
                        self.message = locale.text("generator:jsonCopied").into();
                    }
                    if action(
                        ui,
                        locale.text("generator:exportJson"),
                        lucide::DOWNLOAD,
                        shell,
                    )
                    .clicked()
                    {
                        self.json = serde_json::to_string_pretty(&self.theme()).unwrap();
                        self.message = export_json(&self.json);
                    }
                });
                hint(
                    ui,
                    locale.text("generator:pasteACompleteUithemeJsonToImport"),
                    shell.colors.fg.subtle,
                );
                text_edit::render(
                    ui,
                    &mut self.json,
                    text_edit::Style::new_outline_sm(shell),
                    text_edit::Options::default().multiline(5),
                );
                let mut import = false;
                ui.horizontal_wrapped(|ui| {
                    import = action(
                        ui,
                        locale.text("generator:importJson"),
                        lucide::UPLOAD,
                        shell,
                    )
                    .clicked();
                    if action(
                        ui,
                        locale.text("generator:checkContrast"),
                        lucide::CONTRAST,
                        shell,
                    )
                    .clicked()
                    {
                        self.check_contrast();
                    }
                });
                hint(
                    ui,
                    locale.text("generator:checkContrastHint"),
                    shell.colors.fg.subtle,
                );
                if import {
                    match UiTheme::from_json_bytes(self.json.as_bytes()).and_then(|t| {
                        theme_gen::validate(&t).map_err(anyhow_error)?;
                        Ok(t)
                    }) {
                        Ok(theme) => {
                            let current = serde_json::to_value(theme).unwrap();
                            let generated = serde_json::to_value(self.generated()).unwrap();
                            self.overrides.clear();
                            collect_overrides(&current, &generated, "", &mut self.overrides);
                            self.message = locale
                                .text("generator:importedDifferencesAreKeptAsOverrides")
                                .into();
                        }
                        Err(e) => self.message = e.to_string(),
                    }
                }
                if !self.message.is_empty() {
                    hint(ui, &self.message, shell.colors.fg.subtle);
                }
                match &self.audit {
                    None => {}
                    Some(Err(e)) => hint(ui, e, shell.colors.red.l6),
                    Some(Ok([light, dark])) => {
                        ui.add_space(8.0);
                        for (mode, issues) in [("common:light", light), ("common:dark", dark)] {
                            field_label(ui, locale.text(mode), shell);
                            audit_report(ui, shell, issues, locale);
                            ui.add_space(4.0);
                        }
                    }
                }
            },
        );
    }
    fn preview(&mut self, ui: &mut egui::Ui, shell: &Theme, site: &UiTheme, locale: Locale) {
        ui.horizontal(|ui| {
            text::render(
                ui,
                locale.text("generator:livePreview"),
                text::Style::new_heading(shell).size(18.0),
                Default::default(),
            );
            ui.add_space(12.0);
            segmented_control::render(
                ui,
                &mut self.mode,
                &[
                    (0, "Light"),
                    (1, "Dark"),
                    (2, locale.text("generator:compare")),
                ],
                segmented_control::Style::new(shell),
                Default::default(),
            );
        });
        ui.add_space(4.0);
        let theme = self.theme();
        // Components that read the theme from the context, such as `Button`, draw the
        // preview in the theme being made; each scene picks light or dark by its visuals.
        egui_component::set_theme(ui.ctx(), theme.clone());
        if self.mode == 2 && ui.available_width() > 650.0 {
            ui.columns(2, |cols| {
                self.scene(&mut cols[0], &theme.light, false, locale);
                self.scene(&mut cols[1], &theme.dark, true, locale);
            });
        } else if self.mode == 2 {
            self.scene(ui, &theme.light, false, locale);
            ui.add_space(16.0);
            self.scene(ui, &theme.dark, true, locale);
        } else {
            self.scene(
                ui,
                if self.mode == 1 {
                    &theme.dark
                } else {
                    &theme.light
                },
                self.mode == 1,
                locale,
            );
        }
        egui_component::set_theme(ui.ctx(), site.clone());
    }
    fn scene(&mut self, ui: &mut egui::Ui, t: &Theme, dark: bool, locale: Locale) {
        ui.push_id(
            if dark {
                "dark-preview"
            } else {
                "light-preview"
            },
            |ui| {
                ui.scope(|ui| {
                    *ui.visuals_mut() = if dark {
                        egui::Visuals::dark()
                    } else {
                        egui::Visuals::light()
                    };
                    ui.visuals_mut().override_text_color = Some(t.colors.fg.base);
                    egui::Frame::new()
                        .fill(t.colors.bg.base)
                        .stroke(egui::Stroke::new(1.0_f32, t.colors.gray.l2))
                        .corner_radius(t.corner_radius.lg)
                        .inner_margin(20)
                        .show(ui, |ui| {
                            ui.set_min_width((ui.available_width() - 1.0).max(0.0));
                            text::render(
                                ui,
                                locale.text("generator:projectSettings"),
                                text::Style::new_heading(t).size(24.0),
                                Default::default(),
                            );
                            text::render(
                                ui,
                                locale.text("generator:manageYourWorkspaceAndPreferences"),
                                text::Style::new(t).color(t.colors.fg.subtle),
                                Default::default(),
                            );
                            ui.add_space(18.0);
                            card::render(
                                ui,
                                |ui| {
                                    text::render(
                                        ui,
                                        locale.text("generator:projectName"),
                                        text::Style::new(t),
                                        Default::default(),
                                    );
                                    text_edit::render(
                                        ui,
                                        &mut self.project,
                                        text_edit::Style::new_outline_md(t),
                                        Default::default(),
                                    );
                                    ui.add_space(12.0);
                                    text::render(
                                        ui,
                                        locale.text("generator:visibility"),
                                        text::Style::new(t),
                                        Default::default(),
                                    );
                                    let labels = [
                                        locale.text("generator:private"),
                                        locale.text("generator:team"),
                                    ];
                                    let id = ui.make_persistent_id("preview-visibility");
                                    let style = select::Style::new(t, None, select::SelectSize::Md)
                                        .width(Some(180.0));
                                    select::render(
                                        ui,
                                        id,
                                        labels[self.visibility],
                                        style.clone(),
                                        Default::default(),
                                        |ui| {
                                            for (index, label) in labels.into_iter().enumerate() {
                                                if select::render_item(
                                                    ui,
                                                    label,
                                                    self.visibility == index,
                                                    &style,
                                                    t,
                                                )
                                                .clicked()
                                                {
                                                    self.visibility = index;
                                                    egui::Popup::close_id(ui.ctx(), id);
                                                }
                                            }
                                        },
                                    );
                                    ui.add_space(12.0);
                                    ui.horizontal_wrapped(|ui| {
                                        text::render(
                                            ui,
                                            locale.text("generator:notifications"),
                                            text::Style::new(t),
                                            Default::default(),
                                        );
                                        switch::render(
                                            ui,
                                            &mut self.notifications,
                                            switch::Style::new(t),
                                            Default::default(),
                                        );
                                    });
                                    ui.add_space(16.0);
                                    ui.horizontal_wrapped(|ui| {
                                        if ui
                                            .add(
                                                button::Button::new(
                                                    locale.text("generator:saveChanges"),
                                                )
                                                .palette(ButtonPalette::from_theme(
                                                    ui,
                                                    ButtonVariant::Solid,
                                                    Some(t.colors.primary),
                                                )),
                                            )
                                            .clicked()
                                        {
                                            self.saved = true;
                                        }
                                        ui.add(
                                            button::Button::new(locale.text("generator:cancel"))
                                                .palette(ButtonPalette::from_theme(
                                                    ui,
                                                    ButtonVariant::Outline,
                                                    Some(t.colors.primary),
                                                )),
                                        );
                                    });
                                    if self.saved {
                                        text::render(
                                            ui,
                                            locale.text("generator:changesSaved"),
                                            text::Style::new(t).color(t.colors.green.l6),
                                            Default::default(),
                                        );
                                    }
                                },
                                card::Style::new_md(t),
                            );
                            ui.add_space(18.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.add(
                                    button::Button::new(locale.text("generator:surface"))
                                        .palette(ButtonPalette::from_theme(
                                            ui,
                                            ButtonVariant::Surface,
                                            Some(t.colors.primary),
                                        ))
                                        .metrics(ButtonMetrics::from_theme(ui, ButtonSize::Sm)),
                                );
                                ui.add(
                                    button::Button::new(locale.text("generator:ghost"))
                                        .palette(ButtonPalette::from_theme(
                                            ui,
                                            ButtonVariant::Ghost,
                                            Some(t.colors.primary),
                                        ))
                                        .metrics(ButtonMetrics::from_theme(ui, ButtonSize::Sm)),
                                );
                                ui.add_enabled_ui(false, |ui| {
                                    ui.add(
                                        button::Button::new(locale.text("generator:disabled"))
                                            .palette(ButtonPalette::from_theme(
                                                ui,
                                                ButtonVariant::Solid,
                                                Some(t.colors.primary),
                                            ))
                                            .metrics(ButtonMetrics::from_theme(ui, ButtonSize::Sm)),
                                    );
                                });
                                ui.add(
                                    button::Button::new(locale.text("generator:deleteProject"))
                                        .palette(ButtonPalette::from_theme(
                                            ui,
                                            ButtonVariant::Outline,
                                            Some(t.colors.red),
                                        ))
                                        .metrics(ButtonMetrics::from_theme(ui, ButtonSize::Sm)),
                                );
                            });
                            ui.add_space(18.0);
                            theme_details(ui, t, &self.seed_hex, locale);
                        });
                });
            },
        );
    }
}
/// The scales the drawer makes from a seed color; primary follows the brand seed.
const SEEDED_SCALES: [&str; 6] = ["gray", "red", "green", "blue", "yellow", "orange"];
fn scale_mut<'a>(theme: &'a mut Theme, name: &str) -> Option<&'a mut egui_component::theme::Color> {
    let colors = &mut theme.colors;
    Some(match name {
        "primary" => &mut colors.primary,
        "gray" => &mut colors.gray,
        "red" => &mut colors.red,
        "green" => &mut colors.green,
        "blue" => &mut colors.blue,
        "yellow" => &mut colors.yellow,
        "orange" => &mut colors.orange,
        _ => return None,
    })
}
/// A row as tall as a color picker, its contents centered on it.
fn row(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), 32.0),
        egui::Layout::left_to_right(egui::Align::Center),
        add,
    );
}
fn themed_label(ui: &mut egui::Ui, label: impl AsRef<str>, theme: &Theme) -> egui::Response {
    text::render(
        ui,
        label.as_ref(),
        text::Style::new(theme),
        Default::default(),
    )
}
const PRESETS: [(&str, &str); 4] = [
    ("Iris", "#6B65F5"),
    ("Ocean", "#1683BC"),
    ("Forest", "#24845C"),
    ("Rose", "#D44472"),
];
/// Primary palette, focus ring samples and contrast checks under the preview card.
fn theme_details(ui: &mut egui::Ui, t: &Theme, seed_hex: &str, locale: Locale) {
    let p = t.colors.primary;
    ui.horizontal(|ui| {
        field_label(ui, locale.text("generator:primaryScale"), t);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            field_label(ui, &format!("{seed_hex} → {}", hex(p.l6)), t);
        });
    });
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let levels = [p.l0, p.l1, p.l2, p.l3, p.l4, p.l5, p.l6, p.l7, p.l8, p.l9];
        let width = ((ui.available_width() - 36.0) / 10.0).clamp(18.0, 48.0);
        for (i, c) in levels.into_iter().enumerate() {
            let (rect, r) = ui.allocate_exact_size(egui::vec2(width, 28.0), egui::Sense::hover());
            ui.painter().rect_filled(rect, t.corner_radius.xs, c);
            if i == 6 {
                ui.painter().rect_stroke(
                    rect.expand(1.5),
                    t.corner_radius.xs + 1.5,
                    egui::Stroke::new(1.5, t.colors.fg.base),
                    egui::StrokeKind::Inside,
                );
            }
            r.on_hover_text(format!("l{i}: {}", hex(c)));
        }
    });
    ui.add_space(12.0);
    field_label(ui, locale.text("generator:focusSample"), t);
    ui.horizontal_wrapped(|ui| {
        focus_sample(
            ui,
            t,
            t.colors.bg.base,
            t.colors.fg.base,
            Some(t.colors.gray.l2),
            "Aa",
        );
        focus_sample(ui, t, p.l6, p.foreground, None, "Aa");
        focus_sample(ui, t, t.colors.bg.subtle, t.colors.fg.base, None, "Aa");
    });
    ui.add_space(12.0);
    field_label(ui, locale.text("generator:contrast"), t);
    let backgrounds = [t.colors.bg.base, t.colors.bg.subtle, t.colors.bg.accent];
    let min_on_bg = |c: Color32| {
        backgrounds
            .iter()
            .map(|bg| theme_gen::contrast_ratio(c, *bg))
            .fold(f32::INFINITY, f32::min)
    };
    let fg = p.foreground;
    let rows = [
        (
            locale.text("generator:primarybackground"),
            min_on_bg(p.l6),
            4.5,
        ),
        (locale.text("generator:buttonnormal"), ratio(fg, p.l6), 4.5),
        (locale.text("generator:buttonhover"), ratio(fg, p.l5), 4.5),
        (locale.text("generator:buttonactive"), ratio(fg, p.l7), 4.5),
        (
            locale.text("generator:bodytext"),
            ratio(t.colors.fg.base, t.colors.bg.base),
            4.5,
        ),
        (
            locale.text("generator:secondarytext"),
            ratio(t.colors.fg.subtle, t.colors.bg.subtle),
            4.5,
        ),
        (
            locale.text("generator:focusRingBackground"),
            min_on_bg(t.focus_ring.color),
            3.0,
        ),
        (
            locale.text("generator:focusRingSeparator"),
            ratio(t.focus_ring.color, t.focus_ring.separator_color()),
            9.0,
        ),
    ];
    ui.columns(if ui.available_width() > 480.0 { 2 } else { 1 }, |cols| {
        let n = cols.len();
        let per = rows.len().div_ceil(n);
        for (i, (label, value, min)) in rows.iter().enumerate() {
            contrast_row(&mut cols[i / per], t, label, *value, *min);
        }
    });
    ui.add_space(12.0);
    field_label(ui, locale.text("generator:audit"), t);
    audit_report(ui, t, &theme_gen::audit(t), locale);
}
/// Every failing pair from [`theme_gen::audit`], errors first. Two lines per
/// issue so long token paths fit the narrow sidebar.
fn audit_report(ui: &mut egui::Ui, t: &Theme, issues: &[theme_gen::ContrastCheck], locale: Locale) {
    let line = |ui: &mut egui::Ui, icon_source, color, label: &str| {
        ui.horizontal(|ui| {
            icon::render(
                ui,
                icon_source,
                icon::Style::new(t)
                    .box_size(16.0)
                    .icon_size(14.0)
                    .color(color),
                Default::default(),
            );
            text::render(
                ui,
                label,
                text::Style::new(t).size(13.0),
                Default::default(),
            );
        });
    };
    if issues.is_empty() {
        line(
            ui,
            lucide::CIRCLE_CHECK,
            t.colors.green.l6,
            locale.text("generator:auditPass"),
        );
        return;
    }
    for issue in issues {
        let (icon_source, color, severity) = match issue.severity {
            theme_gen::Severity::Error => (
                lucide::CIRCLE_X,
                t.colors.red.l6,
                locale.text("generator:auditError"),
            ),
            theme_gen::Severity::Warning => (
                lucide::TRIANGLE_ALERT,
                t.colors.orange.l6,
                locale.text("generator:auditWarning"),
            ),
        };
        line(
            ui,
            icon_source,
            color,
            &format!("{} / {}", issue.foreground, issue.background),
        );
        ui.horizontal(|ui| {
            ui.add_space(16.0 + ui.spacing().item_spacing.x);
            text::render(
                ui,
                &format!("{severity} · {:.2}:1 < {}:1", issue.ratio, issue.required),
                text::Style::new(t).size(12.0).color(t.colors.fg.subtle),
                Default::default(),
            );
        });
    }
}
/// `#rrggbb`, with alpha only when it is not opaque.
fn hex(color: Color32) -> String {
    let hex = color.to_hex();
    if color.a() == 255 {
        hex[..7].to_owned()
    } else {
        hex
    }
}
fn ratio(a: Color32, b: Color32) -> f32 {
    if a.a() != 255 || b.a() != 255 {
        f32::NAN
    } else {
        theme_gen::contrast_ratio(a, b)
    }
}
fn contrast_row(ui: &mut egui::Ui, t: &Theme, label: &str, value: f32, min: f32) {
    ui.horizontal(|ui| {
        let (icon, color) = if value.is_nan() {
            (lucide::INFO, t.colors.fg.subtle)
        } else if value >= min {
            (lucide::CIRCLE_CHECK, t.colors.green.l6)
        } else {
            (lucide::TRIANGLE_ALERT, t.colors.orange.l6)
        };
        icon::render(
            ui,
            icon,
            icon::Style::new(t)
                .box_size(16.0)
                .icon_size(14.0)
                .color(color),
            Default::default(),
        );
        text::render(
            ui,
            label,
            text::Style::new(t).size(13.0),
            Default::default(),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_space(12.0);
            let value = if value.is_nan() {
                "— (alpha)".to_owned()
            } else {
                format!("{value:.2}:1")
            };
            text::render(
                ui,
                &value,
                text::Style::new(t).size(13.0).color(t.colors.fg.subtle),
                Default::default(),
            );
        });
    });
}
/// A control-shaped tile painted with the theme's focus ring, as it looks on
/// keyboard focus.
fn focus_sample(
    ui: &mut egui::Ui,
    t: &Theme,
    fill: Color32,
    text_color: Color32,
    border: Option<Color32>,
    label: &str,
) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(72.0, 36.0), egui::Sense::hover());
    let radius = egui::CornerRadius::same(t.corner_radius.sm as u8);
    let painter = ui.painter();
    painter.rect_filled(rect, radius, fill);
    if let Some(border) = border {
        painter.rect_stroke(
            rect,
            radius,
            egui::Stroke::new(1.0, border),
            egui::StrokeKind::Inside,
        );
    }
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(14.0),
        text_color,
    );
    let ring = t.focus_ring;
    painter.rect_stroke(rect, radius, ring.stroke(), egui::StrokeKind::Inside);
    let inner = ring.width.round() as u8;
    painter.rect_stroke(
        rect.shrink(ring.width),
        egui::CornerRadius::same(radius.nw.saturating_sub(inner)),
        egui::Stroke::new(1.0, ring.separator_color()),
        egui::StrokeKind::Inside,
    );
}
fn section_frame(theme: &Theme) -> egui::Frame {
    egui::Frame::new()
        .fill(theme.colors.bg.base)
        .stroke(egui::Stroke::new(1.0_f32, crate::shell::line(theme)))
        .corner_radius(theme.corner_radius.xl)
        .inner_margin(egui::Margin::same(20))
}
/// A titled card grouping related settings.
fn section(
    ui: &mut egui::Ui,
    theme: &Theme,
    icon_source: egui::ImageSource<'static>,
    title: &str,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    section_frame(theme).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            icon::render(
                ui,
                icon_source,
                icon::Style::new(theme)
                    .box_size(18.0)
                    .icon_size(16.0)
                    .color(theme.colors.primary.l6),
                Default::default(),
            );
            text::render(
                ui,
                title,
                text::Style::new(theme)
                    .size(15.0)
                    .font_weight(FontWeight::SemiBold),
                Default::default(),
            );
        });
        ui.add_space(8.0);
        add_contents(ui);
    });
    ui.add_space(8.0);
}
fn field_label(ui: &mut egui::Ui, label: &str, theme: &Theme) -> egui::Response {
    text::render(
        ui,
        label,
        text::Style::new(theme)
            .size(13.0)
            .color(theme.colors.fg.subtle),
        Default::default(),
    )
}
fn hint(ui: &mut egui::Ui, label: &str, color: Color32) {
    ui.label(egui::RichText::new(label).size(12.0).color(color));
}
fn swatch(ui: &mut egui::Ui, color: Color32, size: f32, theme: &Theme) {
    let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(size), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, theme.corner_radius.xs, color);
    ui.painter().rect_stroke(
        rect,
        theme.corner_radius.xs,
        egui::Stroke::new(1.0, theme.colors.gray.l2),
        egui::StrokeKind::Inside,
    );
}
/// An outline chip that shows its preset color through the icon and label.
fn preset_chip(
    ui: &mut egui::Ui,
    label: &str,
    color: Color32,
    icon_source: egui::ImageSource<'static>,
    selected: bool,
    theme: &Theme,
) -> egui::Response {
    let mut style =
        button::Style::new_outline_sm(theme).icon_left(button::ButtonIcon::Some(icon_source));
    style.palette.text_color = color;
    style.palette.stroke = egui::Stroke::new(
        1.0_f32,
        if selected {
            color
        } else {
            theme.colors.gray.l2
        },
    );
    if selected {
        style.palette.fill = theme.colors.bg.subtle;
    }
    button::render(ui, label, style, Default::default())
}
fn slider_with_input(
    ui: &mut egui::Ui,
    id: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    theme: &Theme,
) {
    ui.horizontal(|ui| {
        slider::render(
            ui,
            value,
            range.clone(),
            slider::Style::new(theme).width(180.0),
            slider::Options::default().step(0.5),
        );
        numeric_input(
            ui,
            ui.make_persistent_id(format!("{id}-input")),
            value,
            *range.start(),
            *range.end(),
            theme,
        );
    });
}
fn action(
    ui: &mut egui::Ui,
    label: &str,
    icon_source: egui::ImageSource<'static>,
    theme: &Theme,
) -> egui::Response {
    ui.add(
        button::Button::new(label)
            .palette(ButtonPalette::from_theme(ui, ButtonVariant::Outline, None))
            .metrics(ButtonMetrics::from_theme(ui, ButtonSize::Sm))
            .icon_left(icon_source),
    )
}
// Page-specific parsing only: the widget is the same TextEdit used for ordinary text.
fn numeric_input(
    ui: &mut egui::Ui,
    id: egui::Id,
    value: &mut f32,
    min: f32,
    max: f32,
    theme: &Theme,
) -> bool {
    let before = *value;
    let mut draft = ui
        .data_mut(|data| data.get_temp::<(f32, String)>(id))
        .filter(|(old, _)| *old == *value)
        .map(|(_, text)| text)
        .unwrap_or_else(|| value.to_string());
    let response = ui
        .push_id(id, |ui| {
            text_edit::render(
                ui,
                &mut draft,
                text_edit::Style::new_outline_sm(theme).width(Some(72.0)),
                Default::default(),
            )
        })
        .inner;
    let parsed = draft
        .parse::<f32>()
        .ok()
        .filter(|n| n.is_finite() && (*n >= min && *n <= max));
    if response.changed()
        && let Some(n) = parsed
    {
        *value = n;
    }
    if response.lost_focus() && parsed.is_none() {
        draft = value.to_string();
    }
    ui.data_mut(|data| data.insert_temp(id, (*value, draft)));
    *value != before
}
// Keep import errors in the existing anyhow result without adding a gallery dependency.
fn anyhow_error(message: &'static str) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, message)
}
fn collect_overrides(
    current: &Value,
    generated: &Value,
    path: &str,
    out: &mut BTreeMap<String, Value>,
) {
    if let Value::Object(object) = current {
        for (key, value) in object {
            collect_overrides(value, &generated[&key], &format!("{path}/{key}"), out);
        }
    } else if current != generated {
        out.insert(path.into(), current.clone());
    }
}
fn edit_value(
    ui: &mut egui::Ui,
    value: &mut Value,
    generated: &Value,
    path: &str,
    overrides: &mut BTreeMap<String, Value>,
    locale: Locale,
    shell: &Theme,
) {
    match value {
        Value::Object(object) => {
            let mut keys = object.keys().cloned().collect::<Vec<_>>();
            let order = [
                "colors",
                "primary",
                "gray",
                "bg",
                "fg",
                "red",
                "green",
                "blue",
                "yellow",
                "orange",
                "focus_ring",
                "corner_radius",
                "text_size",
                "button",
                "avatar",
                "base",
                "subtle",
                "accent",
                "xxs",
                "xs",
                "sm",
                "md",
                "lg",
                "xl",
            ];
            keys.sort_by_key(|key| order.iter().position(|v| v == key).unwrap_or(order.len()));
            for key in keys {
                let value = object.get_mut(&key).unwrap();
                ui.push_id(&key, |ui| {
                    let label = if overrides.contains_key(&format!("{path}/{key}")) {
                        format!("{key} •")
                    } else {
                        key.clone()
                    };
                    if value.is_object() {
                        text::render(
                            ui,
                            &label,
                            text::Style::new_heading(shell).size(14.0),
                            Default::default(),
                        );
                        ui.indent(&key, |ui| {
                            edit_value(
                                ui,
                                value,
                                &generated[&key],
                                &format!("{path}/{key}"),
                                overrides,
                                locale,
                                shell,
                            )
                        });
                        // Groups are set apart by space, with only the line on the left.
                        ui.add_space(8.0);
                    } else {
                        // A single value: its name and its control on one row.
                        row(ui, |ui| {
                            let name = themed_label(ui, &label, shell);
                            ui.add_space((96.0 - name.rect.width()).max(0.0));
                            edit_value(
                                ui,
                                value,
                                &generated[&key],
                                &format!("{path}/{key}"),
                                overrides,
                                locale,
                                shell,
                            );
                        });
                    }
                });
            }
        }
        Value::Array(a) if a.len() == 4 => {
            if let Ok(mut c) = serde_json::from_value::<Color32>(Value::Array(a.clone())) {
                let mut changed = false;
                row(ui, |ui| {
                    changed = color_picker::render(
                        ui,
                        ui.make_persistent_id(path),
                        &mut c,
                        color_picker::Style::new(shell),
                        color_picker::Options::default().alpha(true),
                    )
                    .changed();
                    themed_label(ui, c.to_hex(), shell);
                    reset_override(ui, path, overrides, locale, shell);
                });
                if changed {
                    overrides.insert(path.into(), serde_json::to_value(c).unwrap());
                }
            }
        }
        Value::Number(n) => {
            if let Some(x) = n.as_f64() {
                let mut v = x as f32;
                let minimum = if path.contains("/text_size") || path.ends_with("/size") {
                    1.0
                } else {
                    0.0
                };
                row(ui, |ui| {
                    if numeric_input(
                        ui,
                        ui.make_persistent_id(path),
                        &mut v,
                        minimum,
                        4096.0,
                        shell,
                    ) {
                        overrides.insert(path.into(), serde_json::json!(v));
                    }
                    reset_override(ui, path, overrides, locale, shell);
                });
            }
        }
        _ => {}
    }
}
/// The two focus ring checks of [`theme_gen::contrast_checks`] for one mode,
/// shown right under its color picker.
fn focus_ring_contrast(ui: &mut egui::Ui, t: &Theme, shell: &Theme, locale: Locale) {
    let checks = theme_gen::contrast_checks(t);
    let ring: Vec<_> = checks
        .iter()
        .filter(|c| c.foreground == "focus_ring")
        .collect();
    let on_bg = ring
        .iter()
        .filter(|c| c.background.starts_with("bg."))
        .min_by(|a, b| a.ratio.total_cmp(&b.ratio));
    let on_separator = ring.iter().find(|c| c.background == "focus_ring.separator");
    ui.horizontal_wrapped(|ui| {
        ui.add_space(4.0);
        for (label, check) in [
            (locale.text("generator:focusOnBackground"), on_bg),
            (locale.text("generator:focusOnSeparator"), on_separator),
        ] {
            let Some(check) = check else { continue };
            let (icon_source, color) = if check.passes() {
                (lucide::CIRCLE_CHECK, shell.colors.green.l6)
            } else {
                (lucide::TRIANGLE_ALERT, shell.colors.orange.l6)
            };
            icon::render(
                ui,
                icon_source,
                icon::Style::new(shell)
                    .box_size(14.0)
                    .icon_size(12.0)
                    .color(color),
                Default::default(),
            );
            text::render(
                ui,
                &format!("{label} {:.2}:1", check.ratio),
                text::Style::new(shell)
                    .size(12.0)
                    .color(shell.colors.fg.subtle),
                Default::default(),
            );
            ui.add_space(8.0);
        }
    });
}
fn reset_override(
    ui: &mut egui::Ui,
    path: &str,
    overrides: &mut BTreeMap<String, Value>,
    locale: Locale,
    shell: &Theme,
) {
    if overrides.contains_key(path)
        && action(ui, locale.text("generator:auto"), lucide::ROTATE_CCW, shell)
            .on_hover_text(path)
            .clicked()
    {
        overrides.remove(path);
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn export_json(json: &str) -> String {
    // The temporary export is safe to repeat and can be moved into a project.
    let path = std::env::temp_dir().join("egui-component-theme.json");
    match std::fs::write(&path, json) {
        Ok(()) => format!("Exported: {}", path.display()),
        Err(e) => e.to_string(),
    }
}
#[cfg(target_arch = "wasm32")]
fn export_json(json: &str) -> String {
    download_theme(json);
    "Downloaded egui-component-theme.json".into()
}
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(
    inline_js = "export function download_theme(json) { const url = URL.createObjectURL(new Blob([json], {type:'application/json'})); const a = document.createElement('a'); a.href = url; a.download = 'egui-component-theme.json'; a.click(); setTimeout(() => URL.revokeObjectURL(url), 1000); }"
)]
extern "C" {
    fn download_theme(json: &str);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn color_presets_after_gallery_preset_update_both_preview_themes() {
        let base = UiTheme::from_json_bytes(include_bytes!("../../theme.json")).unwrap();
        let mut g = Generator::new(base.clone());
        // The preset keeps theme.json's colors; its focus ring follows the generator's
        // options, by default derived from primary, so theme.json may pick its own.
        let mut preset = base.clone();
        for t in [&mut preset.light, &mut preset.dark] {
            theme_gen::apply_focus_ring(t, None, g.options.focus_ring_width);
        }
        for hex in ["#6B65F5", "#1683BC", "#24845C", "#D44472"] {
            g.select_gallery_preset();
            assert_eq!(
                serde_json::to_value(g.theme()).unwrap(),
                serde_json::to_value(&preset).unwrap()
            );
            g.overrides
                .insert("/light/corner_radius/md".into(), serde_json::json!(13.0));
            g.select_seed(Color32::from_hex(hex).unwrap());
            let preview = g.theme();
            let expected = theme_gen::generate(&base, g.options);
            assert_eq!(
                serde_json::to_value(preview.light.colors.primary).unwrap(),
                serde_json::to_value(expected.light.colors.primary).unwrap()
            );
            assert_eq!(
                serde_json::to_value(preview.dark.colors.primary).unwrap(),
                serde_json::to_value(expected.dark.colors.primary).unwrap()
            );
            assert_eq!(preview.light.corner_radius.md, 13.0);
        }
    }
    #[test]
    fn preview_modes_leave_context_and_editor_colors_unchanged() {
        let ctx = egui::Context::default();
        let base = UiTheme::from_json_bytes(include_bytes!("../../theme.json")).unwrap();
        let shell = base.light.clone();
        let mut generator = Generator::new(base.clone());
        let site = base;
        let initial = ctx.global_style().visuals.clone();
        let mut left = None;
        for mode in [0, 1, 2, 0, 2, 1] {
            generator.mode = mode;
            for _ in 0..2 {
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        time: Some(1.0),
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1600.0, 1100.0),
                        )),
                        ..Default::default()
                    },
                    |ui| {
                        generator.show(ui, &shell, &site, Locale::En);
                    },
                );
                output.textures_delta.clear();
                assert_eq!(
                    ctx.global_style().visuals,
                    initial,
                    "preview changed global visuals in mode {mode}"
                );
                let colors = output
                    .shapes
                    .iter()
                    .filter_map(|s| match &s.shape {
                        egui::Shape::Text(t) if t.pos.x < 335.0 => Some((
                            t.galley.job.text.clone(),
                            t.galley
                                .job
                                .sections
                                .iter()
                                .map(|s| s.format.color)
                                .collect::<Vec<_>>(),
                        )),
                        egui::Shape::Rect(r) if r.rect.max.x <= 335.0 => {
                            Some((format!("rect {:?}", r.rect), vec![r.fill, r.stroke.color]))
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                if let Some(ref expected) = left {
                    assert_eq!(&colors, expected, "editor colors changed in mode {mode}");
                } else {
                    left = Some(colors);
                }
            }
        }
    }
    #[test]
    fn importing_theme_preserves_every_field() {
        let base = UiTheme::from_json_bytes(include_bytes!("../../theme.json")).unwrap();
        let mut imported = base.clone();
        imported.light.colors.red.foreground = Color32::from_rgb(1, 2, 3);
        imported.dark.focus_ring.width = 3.0;
        let mut g = Generator::new(base);
        let current = serde_json::to_value(&imported).unwrap();
        collect_overrides(
            &current,
            &serde_json::to_value(g.generated()).unwrap(),
            "",
            &mut g.overrides,
        );
        assert_eq!(serde_json::to_value(g.theme()).unwrap(), current);
    }
    #[test]
    fn overrides_survive_seed_changes_and_reset_individually() {
        let base = UiTheme::from_json_bytes(include_bytes!("../../theme.json")).unwrap();
        let mut g = Generator::new(base);
        let old = g.theme();
        g.overrides
            .insert("/light/corner_radius/md".into(), serde_json::json!(13.0));
        g.options.seed = Color32::RED;
        assert_eq!(g.theme().light.corner_radius.md, 13.0);
        assert_ne!(
            g.theme().light.colors.primary.l6,
            old.light.colors.primary.l6
        );
        g.overrides.clear();
        assert_eq!(g.theme().light.corner_radius.md, g.options.radius);
    }
    #[test]
    fn checking_pasted_json_reports_issues_without_importing() {
        let base = UiTheme::from_json_bytes(include_bytes!("../../theme.json")).unwrap();
        let mut pasted = base.clone();
        pasted.dark.colors.fg.subtle = pasted.dark.colors.bg.base;
        let mut g = Generator::new(base);
        let before = serde_json::to_value(g.theme()).unwrap();
        g.json = serde_json::to_string(&pasted).unwrap();
        g.check_contrast();
        let Some(Ok([light, dark])) = &g.audit else {
            panic!("pasted JSON parses");
        };
        assert!(light.is_empty());
        assert_eq!(dark[0].foreground, "fg.subtle");
        assert_eq!(dark[0].severity, theme_gen::Severity::Error);
        assert_eq!(serde_json::to_value(g.theme()).unwrap(), before);

        g.json = "{}".into();
        g.check_contrast();
        assert!(matches!(g.audit, Some(Err(_))));
    }
}
