//! The home page's music player, built from the library's components. Its text is in
//! English in every language, and what it shows follows the features picked beside it.
use eframe::egui::{self, Color32, CornerRadius, Margin, vec2};
use egui_component::{
    components::{button, card, icon, icon_button, separator, slider, text, text_edit},
    font::weight::FontWeight,
    icon::lucide,
    markdown,
    theme::{self, Theme},
};

/// The cover: a lake at dusk.
const COVER: egui::ImageSource<'static> = egui::include_image!("../assets/home/cover.webp");

/// The features picked beside the player.
#[derive(Clone, Copy)]
pub struct Features {
    /// Draw the buttons with Lucide icons, or with words.
    pub icons: bool,
    /// Show the accent colors.
    pub theme: bool,
    /// Show the title's ECML editor.
    pub ecml: bool,
    /// Show the album notes in Markdown.
    pub markdown: bool,
}

struct Track {
    title: String,
    genre: &'static str,
    /// In seconds.
    length: f32,
    notes: Option<markdown::Doc>,
    liked: bool,
}

pub struct Player {
    tracks: Vec<Track>,
    current: usize,
    playing: bool,
    /// How far into the track, in seconds.
    position: f32,
    shuffle: bool,
    repeat: bool,
    volume: f32,
    volume_open: bool,
    /// When the last frame was drawn, to move the position on while playing.
    last_time: Option<f64>,
    /// For the next shuffled track.
    seed: u32,
}

impl Player {
    pub fn new() -> Self {
        let track = |title: &str, genre, length, notes: &str| Track {
            title: title.into(),
            genre,
            length,
            notes: markdown::Doc::parse(notes, Default::default()).ok(),
            liked: false,
        };
        Self {
            tracks: vec![
                track(
                    "Violet Horizon",
                    "Ambient",
                    226.0,
                    "**Album notes** · `notes.md`\n\nThe sun sinks into the lake, and the \
                     last of the violet lingers on the ridge.",
                ),
                track(
                    "Glasswater",
                    "Piano",
                    192.0,
                    "**Album notes** · `notes.md`\n\nA distant breeze writes a *single line* \
                     across the water.",
                ),
                track(
                    "Afterglow",
                    "Dream Pop",
                    258.0,
                    "**Album notes** · `notes.md`\n\nThe sky dims, and the **first star** \
                     lights up.",
                ),
            ],
            current: 0,
            playing: false,
            position: 78.0,
            shuffle: false,
            repeat: false,
            volume: 0.4,
            volume_open: false,
            last_time: None,
            seed: 75439,
        }
    }

    /// Draws the player. Returns the accent color picked, an index into `accents`.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        features: Features,
        accent: usize,
        accents: &[theme::Color],
    ) -> Option<usize> {
        self.advance(ui);
        let mut picked = None;
        let style = card::Style::new_lg(theme)
            .fill(theme.colors.bg.base)
            .corner_radius(CornerRadius::same(24))
            .inner_margin(Margin {
                left: 18,
                right: 18,
                top: 4,
                bottom: 4,
            })
            .shadow(egui::Shadow {
                offset: [0, 20],
                blur: 48,
                spread: 0,
                color: Color32::from_black_alpha(26),
            });
        card::render(
            ui,
            |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 0.0;
                self.header(ui, theme, features);
                let width = ui.available_width();
                ui.add(
                    egui::Image::new(COVER)
                        .fit_to_exact_size(vec2(width, (width / 1.95).round()))
                        .corner_radius(CornerRadius::same(14))
                        .alt_text("A lake at dusk below violet mountains"),
                );
                ui.add_space(18.0);
                self.now_playing(ui, theme, features);
                ui.add_space(10.0);
                self.seek(ui, theme);
                ui.add_space(8.0);
                self.controls(ui, theme, features);
                ui.add_space(16.0);
                if features.theme {
                    separator::render(ui, 1.0);
                    picked = section(ui, |ui| swatches(ui, theme, accent, accents));
                }
                if features.ecml {
                    separator::render(ui, 1.0);
                    section(ui, |ui| self.editor(ui, theme));
                }
                if features.markdown {
                    separator::render(ui, 1.0);
                    section(ui, |ui| self.notes(ui, theme, features));
                }
            },
            style,
        );
        picked
    }

    /// Moves the position on while playing, to the next track at the end.
    fn advance(&mut self, ui: &egui::Ui) {
        let now = ui.input(|i| i.time);
        let elapsed = self.last_time.map_or(0.0, |last| (now - last) as f32);
        self.last_time = Some(now);
        if !self.playing {
            return;
        }
        // A long pause between frames, such as a hidden tab, does not skip tracks.
        self.position += elapsed.min(0.5);
        if self.position >= self.track().length {
            if self.repeat {
                self.position = 0.0;
            } else {
                self.next();
            }
        }
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(250));
    }

    fn track(&self) -> &Track {
        &self.tracks[self.current]
    }

    fn next(&mut self) {
        self.current = if self.shuffle {
            self.seed = self.seed.wrapping_mul(16807) % 2_147_483_647;
            let others = self.tracks.len() - 1;
            (self.current + 1 + self.seed as usize % others) % self.tracks.len()
        } else {
            (self.current + 1) % self.tracks.len()
        };
        self.position = 0.0;
    }

    fn previous(&mut self) {
        // Back to the start first, as most players do, then to the track before.
        if self.position > 3.0 {
            self.position = 0.0;
        } else {
            self.current = (self.current + self.tracks.len() - 1) % self.tracks.len();
            self.position = 0.0;
        }
    }

    fn header(&mut self, ui: &mut egui::Ui, theme: &Theme, features: Features) {
        ui.horizontal(|ui| {
            ui.set_min_height(52.0);
            ui.spacing_mut().item_spacing.x = 8.0;
            if features.icons {
                icon::render(
                    ui,
                    lucide::AUDIO_WAVEFORM,
                    icon::Style::new(theme)
                        .box_size(18.0)
                        .icon_size(18.0)
                        .color(theme.colors.primary.l6),
                    Default::default(),
                );
            }
            text::render(
                ui,
                "Live preview",
                text::Style::new(theme).font_weight(FontWeight::SemiBold),
                text::Options::default().selectable(false),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let clicked = if features.icons {
                    let glyph = if self.volume <= 0.0 {
                        lucide::VOLUME_X
                    } else {
                        lucide::VOLUME_2
                    };
                    icon_button::render(
                        ui,
                        glyph,
                        "Volume",
                        icon_button::Style::new_ghost_sm(theme),
                    )
                    .clicked()
                } else {
                    button::render(
                        ui,
                        "Volume",
                        button::Style::new_ghost_sm(theme),
                        Default::default(),
                    )
                    .clicked()
                };
                if clicked {
                    self.volume_open = !self.volume_open;
                }
            });
        });
        if self.volume_open {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                let label = format!("{:.0}%", self.volume * 100.0);
                let width = ui.available_width() - 48.0;
                slider::render(
                    ui,
                    &mut self.volume,
                    0.0..=1.0,
                    slider::Style::new(theme).width(width),
                    slider::Options::default().aria_label("Volume"),
                );
                text::render(
                    ui,
                    &label,
                    text::Style::new(theme)
                        .size(13.0)
                        .color(theme.colors.fg.subtle),
                    text::Options::default().selectable(false),
                );
            });
            ui.add_space(8.0);
        }
    }

    fn now_playing(&mut self, ui: &mut egui::Ui, theme: &Theme, features: Features) {
        ui.horizontal(|ui| {
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.set_width(ui.available_width() - 48.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                text::render(
                    ui,
                    &self.track().title,
                    text::Style::new(theme)
                        .size(24.0)
                        .font_weight(FontWeight::Bold)
                        .truncate(true),
                    Default::default(),
                );
                text::render(
                    ui,
                    &format!("Chiyo Sounds · {}", self.track().genre),
                    text::Style::new(theme)
                        .size(14.0)
                        .color(theme.colors.fg.subtle),
                    Default::default(),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let liked = self.track().liked;
                let label = if liked { "Saved" } else { "Save" };
                let clicked = if features.icons {
                    let style = if liked {
                        icon_button::Style::new_ghost_md_color(theme, theme.colors.red)
                    } else {
                        icon_button::Style::new_ghost_md(theme)
                    };
                    icon_button::render(ui, lucide::HEART, label, style.icon_size(20.0)).clicked()
                } else {
                    button::render(
                        ui,
                        label,
                        button::Style::new_ghost_sm(theme),
                        Default::default(),
                    )
                    .clicked()
                };
                if clicked {
                    let current = self.current;
                    self.tracks[current].liked = !liked;
                }
            });
        });
    }

    fn seek(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        let length = self.track().length;
        slider::render(
            ui,
            &mut self.position,
            0.0..=length,
            slider::Style::new(theme).width(ui.available_width()),
            slider::Options::default()
                .step(5.0)
                .aria_label("Playback position"),
        );
        ui.horizontal(|ui| {
            let time = text::Style::new(theme)
                .size(13.0)
                .color(theme.colors.fg.subtle);
            text::render(
                ui,
                &clock(self.position),
                time.clone(),
                text::Options::default().selectable(false),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                text::render(
                    ui,
                    &clock(length),
                    time,
                    text::Options::default().selectable(false),
                );
            });
        });
    }

    /// Shuffle, previous, play, next and repeat, spread across the card.
    fn controls(&mut self, ui: &mut egui::Ui, theme: &Theme, features: Features) {
        let play = if self.playing { "Pause" } else { "Play" };
        let toggled = |on: bool| {
            if on {
                icon_button::Style::new_surface_md_color(theme, theme.colors.primary)
            } else {
                icon_button::Style::new_ghost_md(theme)
            }
        };
        let big = 56.0;
        // The play button is the tallest; the others are centered on it.
        let (main, other) = if features.icons {
            (big, theme.button.md.size)
        } else {
            (big - 16.0, theme.button.sm.size)
        };
        ui.columns(5, |columns| {
            let mut pressed = [false; 5];
            for (i, ui) in columns.iter_mut().enumerate() {
                ui.vertical_centered(|ui| {
                    if i != 2 {
                        ui.add_space((main - other) / 2.0);
                    }
                    let (glyph, label, style) = match i {
                        0 => (lucide::SHUFFLE, "Shuffle", toggled(self.shuffle)),
                        1 => (
                            lucide::SKIP_BACK,
                            "Previous",
                            icon_button::Style::new_ghost_md(theme),
                        ),
                        2 => (
                            if self.playing {
                                lucide::PAUSE
                            } else {
                                lucide::PLAY
                            },
                            play,
                            icon_button::Style::new_solid_lg_color(theme, theme.colors.primary)
                                .size(big)
                                .icon_size(24.0)
                                .corner_radius(CornerRadius::same(255)),
                        ),
                        3 => (
                            lucide::SKIP_FORWARD,
                            "Next",
                            icon_button::Style::new_ghost_md(theme),
                        ),
                        _ => (lucide::REPEAT, "Repeat", toggled(self.repeat)),
                    };
                    pressed[i] = if features.icons {
                        icon_button::render(ui, glyph, label, style).clicked()
                    } else {
                        let style = match i {
                            2 => button::Style::new_solid_md_color(theme, theme.colors.primary)
                                .height(main),
                            0 if self.shuffle => {
                                button::Style::new_surface_sm_color(theme, theme.colors.primary)
                            }
                            4 if self.repeat => {
                                button::Style::new_surface_sm_color(theme, theme.colors.primary)
                            }
                            _ => button::Style::new_ghost_sm(theme),
                        };
                        let short = match i {
                            0 => "Mix",
                            1 => "Prev",
                            4 => "Loop",
                            _ => label,
                        };
                        button::render(
                            ui,
                            short,
                            style,
                            button::Options::default().aria_label(label),
                        )
                        .clicked()
                    };
                });
            }
            if pressed[0] {
                self.shuffle = !self.shuffle;
            }
            if pressed[1] {
                self.previous();
            }
            if pressed[2] {
                self.playing = !self.playing;
            }
            if pressed[3] {
                self.next();
            }
            if pressed[4] {
                self.repeat = !self.repeat;
            }
        });
    }

    /// The title as an ECML text node, edited in place while the track plays on.
    fn editor(&mut self, ui: &mut egui::Ui, theme: &Theme) {
        let tag = text::Style::new(theme)
            .size(13.0)
            .color(theme.colors.primary.l6);
        ui.horizontal(|ui| {
            // As tall as the field, so the tags are centered on it.
            ui.set_min_height(theme.button.md.size);
            ui.spacing_mut().item_spacing.x = 8.0;
            text::render(ui, "<text>", tag.clone(), Default::default());
            let width = ui.available_width() - 56.0;
            let current = self.current;
            text_edit::render(
                ui,
                &mut self.tracks[current].title,
                text_edit::Style::new_outline_sm(theme).width(Some(width)),
                text_edit::Options::default().aria_label("Track title"),
            );
            text::render(ui, "</text>", tag, Default::default());
        });
        ui.add_space(6.0);
        text::render(
            ui,
            "ECML hot reload: edit the title, and the track keeps playing.",
            text::Style::new(theme)
                .size(13.0)
                .color(theme.colors.fg.subtle),
            Default::default(),
        );
    }

    /// The album notes in Markdown, with a button in them when ECML is on too.
    fn notes(&mut self, ui: &mut egui::Ui, theme: &Theme, features: Features) {
        if let Some(doc) = &self.track().notes {
            let mut style = markdown::Style::new(theme);
            style.text = style.text.size(14.0);
            markdown::render(
                ui,
                ("player-notes", self.current),
                doc,
                style,
                Default::default(),
                |_, _, _| false,
            );
        }
        if features.ecml {
            ui.add_space(8.0);
            let style = button::Style::new_outline_sm(theme);
            let style = if features.icons {
                style.icon_left(button::ButtonIcon::Some(lucide::SKIP_FORWARD))
            } else {
                style
            };
            if button::render(ui, "Play next track", style, Default::default()).clicked() {
                self.next();
                self.playing = true;
            }
        }
    }
}

/// A part of the card below a line.
fn section<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::NONE
        .inner_margin(Margin::symmetric(4, 14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// "Accent" and a round button for each color, the one in use checked and ringed.
fn swatches(
    ui: &mut egui::Ui,
    theme: &Theme,
    accent: usize,
    accents: &[theme::Color],
) -> Option<usize> {
    let mut picked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        icon::render(
            ui,
            lucide::PALETTE,
            icon::Style::new(theme)
                .box_size(18.0)
                .icon_size(18.0)
                .color(theme.colors.fg.subtle),
            Default::default(),
        );
        text::render(
            ui,
            "Accent",
            text::Style::new(theme)
                .size(14.0)
                .font_weight(FontWeight::Medium),
            text::Options::default().selectable(false),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            for (i, scale) in accents.iter().enumerate().rev() {
                let mut style = icon_button::Style::new_solid_xs_color(theme, *scale)
                    .size(24.0)
                    .icon_size(14.0)
                    .corner_radius(CornerRadius::same(255));
                let chosen = i == accent;
                if !chosen {
                    style.palette.text_color = Color32::TRANSPARENT;
                }
                let name = crate::home::ACCENTS
                    .get(i)
                    .map_or("Accent", |(name, _)| name);
                let response = icon_button::render(ui, lucide::CHECK, name, style);
                if chosen {
                    ui.painter().circle_stroke(
                        response.rect.center(),
                        response.rect.width() / 2.0 + 3.5,
                        egui::Stroke::new(2.0, scale.l6),
                    );
                }
                if response.clicked() {
                    picked = Some(i);
                }
            }
        });
    });
    picked
}

/// `m:ss`.
fn clock(seconds: f32) -> String {
    let seconds = seconds.max(0.0) as u32;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
