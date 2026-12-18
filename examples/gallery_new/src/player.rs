//! The home page's music player, built from the library's components. Its text is in
//! English in every language, and what it shows follows the features picked beside it:
//! with ECML its title is a template, with Markdown each track has notes, and the
//! card's code panel edits both while the track plays on.
use eframe::egui::{self, Color32, CornerRadius, Margin, Stroke, vec2};
use egui_component::{
    animation::{self, Spring},
    components::{
        button, card, code, icon, icon_button, scroll_area, segmented_control, slider, text,
    },
    ecml,
    font::weight::FontWeight,
    icon::lucide,
    markdown,
    theme::{self, Theme},
};

/// The cover: a lake at dusk.
const COVER: egui::ImageSource<'static> = egui::include_image!("../assets/home/cover.webp");

/// The card's corner radius; the code panel rounds its bottom corners to match.
const CORNER: u8 = 24;

/// The ECML template the title is drawn from, edited in the code panel.
const TEMPLATE: &str = r#"<!-- ECML hot reload: edit this template, and the
     title redraws while the track keeps playing. -->
<layout item_spacing.y="2.0">
    <text size="xl" font_weight="bold" truncate="true">{{ title }}</text>
    <text size="sm" color="$theme.colors.fg.subtle">Chiyo Sounds · {{ genre }}</text>
</layout>
"#;

/// The features picked beside the player.
#[derive(Clone, Copy)]
pub struct Features {
    /// Draw the buttons with Lucide icons, or with words.
    pub icons: bool,
    /// Show the accent colors.
    pub theme: bool,
    /// Draw the title from an ECML template, and run the buttons in the notes.
    pub ecml: bool,
    /// Give each track notes in Markdown, on a page of their own.
    pub markdown: bool,
}

/// The card's two pages, in the order of the switch in its header.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Notes,
    Player,
}

/// The code panel's two files.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Ecml,
    Markdown,
}

/// What the title template reads.
struct TitleState {
    title: String,
    genre: String,
}

/// What the notes' ECML elements set: a button asks for the next track.
#[derive(Default)]
struct NotesState {
    play_next: bool,
}

struct Track {
    title: &'static str,
    genre: &'static str,
    /// In seconds.
    length: f32,
    /// The notes' Markdown source, as edited.
    notes: String,
    /// The notes drawn without ECML: the last source that parsed.
    doc: Option<markdown::Doc>,
    /// The notes drawn with ECML, buttons and all: the last source that loaded.
    view: Option<ecml::View<NotesState>>,
    /// Why the current source does not parse or load, if it does not.
    error: Option<String>,
    /// Whether `doc` and `view` are behind `notes`.
    stale: bool,
    liked: bool,
}

impl Track {
    fn new(title: &'static str, genre: &'static str, length: f32, notes: &str) -> Self {
        Self {
            title,
            genre,
            length,
            notes: notes.to_owned(),
            doc: None,
            view: None,
            error: None,
            stale: true,
            liked: false,
        }
    }

    /// Parses the notes again after an edit: as plain Markdown, which leaves out the
    /// lines of ECML elements, and with ECML when `ecml` is on.
    fn refresh(&mut self, ecml: bool) {
        if !self.stale && (self.view.is_some() || !ecml) {
            return;
        }
        self.stale = false;
        self.error = None;
        let plain: String = self
            .notes
            .lines()
            .filter(|line| !line.trim_start().starts_with('<'))
            .collect::<Vec<_>>()
            .join("\n");
        match markdown::Doc::parse(&plain, Default::default()) {
            Ok(doc) => self.doc = Some(doc),
            Err(error) => self.error = Some(error.to_string()),
        }
        if ecml {
            let loaded = ecml::View::<NotesState>::builder()
                .on("play_next", |s| s.play_next = true)
                .load_markdown(ecml::Source::inline("notes.md", self.notes.clone()));
            match loaded {
                Ok(view) => self.view = Some(view),
                Err(error) => self.error = Some(error.to_string()),
            }
        }
    }
}

pub struct Player {
    tracks: Vec<Track>,
    current: usize,
    playing: bool,
    /// How far into the track, in seconds.
    position: f32,
    shuffle: bool,
    repeat: bool,
    /// When the last frame was drawn, to move the position on while playing.
    last_time: Option<f64>,
    /// For the next shuffled track.
    seed: u32,
    page: Page,
    /// The player page's height last frame; the notes page takes the same.
    page_height: f32,
    tab: Tab,
    /// The title's ECML template, as edited.
    template: String,
    /// The title drawn from the last template that loaded.
    title_view: Option<ecml::View<TitleState>>,
    /// Why the current template does not load, if it does not.
    template_error: Option<String>,
    /// When the panel's Copy was last pressed.
    copied_at: Option<f64>,
}

impl Player {
    pub fn new() -> Self {
        let notes = |about: &str, points: [&str; 2]| {
            format!(
                "### About this track\n\n{about}\n\n- {}\n- {}\n\n<button size=\"sm\" \
                 variant=\"outline\" @click=\"play_next\">Play next track</button>\n",
                points[0], points[1]
            )
        };
        let mut player = Self {
            tracks: vec![
                Track::new(
                    "Violet Horizon",
                    "Ambient",
                    226.0,
                    &notes(
                        "The sun sinks into the lake, and the last of the **violet** lingers \
                         on the ridge.",
                        [
                            "Recorded at dusk on the shore",
                            "Field sounds: wind, water, a far bell",
                        ],
                    ),
                ),
                Track::new(
                    "Glasswater",
                    "Piano",
                    192.0,
                    &notes(
                        "A distant breeze writes a *single line* across the water.",
                        ["One take, one microphone", "Felt piano, no pedal"],
                    ),
                ),
                Track::new(
                    "Afterglow",
                    "Dream Pop",
                    258.0,
                    &notes(
                        "The sky dims, and the **first star** lights up.",
                        ["Tape delay on every voice", "Mixed after midnight"],
                    ),
                ),
            ],
            current: 0,
            playing: false,
            position: 78.0,
            shuffle: false,
            repeat: false,
            last_time: None,
            seed: 75439,
            page: Page::Player,
            page_height: 0.0,
            tab: Tab::Ecml,
            template: TEMPLATE.to_owned(),
            title_view: None,
            template_error: None,
            copied_at: None,
        };
        player.load_template();
        player
    }

    /// Loads the title template again after an edit; a template that does not load
    /// keeps the last one that did.
    fn load_template(&mut self) {
        let loaded = ecml::View::<TitleState>::builder()
            .bind("title", |s| s.title.clone())
            .bind("genre", |s| s.genre.clone())
            .load(ecml::Source::inline("title.ecml", self.template.clone()));
        match loaded {
            Ok(view) => {
                self.title_view = Some(view);
                self.template_error = None;
            }
            Err(error) => self.template_error = Some(error.to_string()),
        }
    }

    /// Draws the player.
    pub fn show(&mut self, ui: &mut egui::Ui, theme: &Theme, features: Features) {
        self.advance(ui);
        if !features.markdown {
            self.page = Page::Player;
        }
        let style = card::Style::new_lg(theme)
            .fill(theme.colors.bg.base)
            .corner_radius(CornerRadius::same(CORNER))
            .inner_margin(Margin::ZERO)
            .shadow(shadow());
        card::render(
            ui,
            |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 0.0;
                egui::Frame::NONE
                    .inner_margin(Margin {
                        left: 18,
                        right: 18,
                        top: 4,
                        bottom: 18,
                    })
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 0.0;
                        self.header(ui, theme, features);
                        self.pages(ui, theme, features);
                    });
                if features.ecml || features.markdown {
                    self.code_panel(ui, theme, features);
                }
            },
            style,
        );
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

    /// "Live preview", and with Markdown a switch between the notes and the player.
    fn header(&mut self, ui: &mut egui::Ui, theme: &Theme, features: Features) {
        ui.horizontal(|ui| {
            ui.set_min_height(56.0);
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
            if !features.markdown {
                return;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let style = segmented_control::Style::new(theme);
                if features.icons {
                    segmented_control::render(
                        ui,
                        &mut self.page,
                        &[
                            segmented_control::Choice::icon_only(
                                Page::Notes,
                                lucide::LIBRARY,
                                "Track notes",
                            ),
                            segmented_control::Choice::icon_only(
                                Page::Player,
                                lucide::DISC_3,
                                "Player",
                            ),
                        ],
                        style,
                        Default::default(),
                    );
                } else {
                    segmented_control::render(
                        ui,
                        &mut self.page,
                        &[(Page::Notes, "Notes"), (Page::Player, "Player")],
                        style,
                        Default::default(),
                    );
                }
            });
        });
    }

    /// The notes and the player side by side, the one picked in view; switching slides
    /// them across. Both are as tall as the player.
    fn pages(&mut self, ui: &mut egui::Ui, theme: &Theme, features: Features) {
        let at = animation::animate(
            ui.ctx(),
            egui::Id::unique("home-player-page"),
            match self.page {
                Page::Notes => 0.0,
                Page::Player => 1.0,
            },
            Spring::new(0.45, 0.1),
        );
        let width = ui.available_width();
        // The first frame has not measured the player yet; it is redrawn once it has.
        let height = self.page_height.max(1.0);
        let (rect, _) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
        // Pages slide under the card's edges, not past them.
        let clip = ui.clip_rect().intersect(rect.expand2(vec2(18.0, 8.0)));
        let stride = width + 36.0;
        let mut measured = None;
        for (index, page) in [Page::Notes, Page::Player].into_iter().enumerate() {
            let offset = (index as f32 - at) * stride;
            if offset.abs() >= stride - 0.5 {
                continue;
            }
            let mut page_rect = rect.translate(vec2(offset, 0.0));
            if page == Page::Player {
                page_rect.max.y = f32::INFINITY;
            }
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt(("player-page", index))
                    .max_rect(page_rect)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            child.set_clip_rect(clip);
            child.spacing_mut().item_spacing.y = 0.0;
            match page {
                Page::Player => {
                    self.player_page(&mut child, theme, features);
                    measured = Some(child.min_rect().height());
                }
                Page::Notes => self.notes_page(&mut child, theme, features, height),
            }
        }
        if let Some(measured) = measured
            && (measured - self.page_height).abs() > 0.5
        {
            self.page_height = measured;
            ui.ctx().request_discard("player page height");
        }
    }

    fn player_page(&mut self, ui: &mut egui::Ui, theme: &Theme, features: Features) {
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
    }

    /// The track and its notes, scrolling when they run longer than the player.
    fn notes_page(&mut self, ui: &mut egui::Ui, theme: &Theme, features: Features, height: f32) {
        let current = self.current;
        self.tracks[current].refresh(features.ecml);
        ui.set_height(height);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            ui.add(
                egui::Image::new(COVER)
                    .fit_to_exact_size(vec2(64.0, 64.0))
                    .maintain_aspect_ratio(false)
                    .corner_radius(CornerRadius::same(10))
                    .alt_text("A lake at dusk below violet mountains"),
            );
            ui.vertical(|ui| {
                ui.add_space(10.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                let track = self.track();
                text::render(
                    ui,
                    track.title,
                    text::Style::new(theme)
                        .size(theme.text_size.lg)
                        .font_weight(FontWeight::Bold)
                        .truncate(true),
                    Default::default(),
                );
                text::render(
                    ui,
                    &format!("Chiyo Sounds · {} · {}", track.genre, clock(track.length)),
                    text::Style::new(theme)
                        .size(13.0)
                        .color(theme.colors.fg.subtle),
                    Default::default(),
                );
            });
        });
        ui.add_space(12.0);
        let mut play_next = false;
        scroll_area::render(
            ui,
            ("player-notes", current),
            scroll_area::ScrollAxes::Vertical,
            |ui| {
                ui.set_width(ui.available_width());
                let track = &mut self.tracks[current];
                if features.ecml {
                    if let Some(view) = &mut track.view {
                        let mut state = NotesState::default();
                        view.show(ui, theme, &mut state);
                        play_next = state.play_next;
                    }
                } else if let Some(doc) = &track.doc {
                    let mut style = markdown::Style::new(theme);
                    style.text = style.text.size(14.0);
                    markdown::render(
                        ui,
                        ("player-notes-doc", current),
                        doc,
                        style,
                        Default::default(),
                        |_, _, _| false,
                    );
                }
            },
            scroll_area::Style::new(theme),
            Default::default(),
        );
        if play_next {
            self.next();
            self.playing = true;
        }
    }

    fn now_playing(&mut self, ui: &mut egui::Ui, theme: &Theme, features: Features) {
        ui.horizontal(|ui| {
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.set_width(ui.available_width() - 48.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                let track = &self.tracks[self.current];
                match &mut self.title_view {
                    Some(view) if features.ecml => {
                        let mut state = TitleState {
                            title: track.title.to_owned(),
                            genre: track.genre.to_owned(),
                        };
                        view.show(ui, theme, &mut state);
                    }
                    _ => {
                        text::render(
                            ui,
                            track.title,
                            text::Style::new(theme)
                                .size(theme.text_size.xl)
                                .font_weight(FontWeight::Bold)
                                .truncate(true),
                            Default::default(),
                        );
                        text::render(
                            ui,
                            &format!("Chiyo Sounds · {}", track.genre),
                            text::Style::new(theme)
                                .size(theme.text_size.sm)
                                .color(theme.colors.fg.subtle),
                            Default::default(),
                        );
                    }
                }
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

    /// The code behind the card, editable: the title's ECML template and the current
    /// track's Markdown notes, under a bar to switch between them and copy.
    fn code_panel(&mut self, ui: &mut egui::Ui, theme: &Theme, features: Features) {
        self.tab = match (features.ecml, features.markdown) {
            (true, false) => Tab::Ecml,
            (false, true) => Tab::Markdown,
            _ => self.tab,
        };
        let response = egui::Frame::NONE
            .fill(theme.colors.bg.subtle)
            .corner_radius(CornerRadius {
                nw: 0,
                ne: 0,
                sw: CORNER,
                se: CORNER,
            })
            .inner_margin(Margin {
                left: 18,
                right: 10,
                top: 8,
                bottom: 16,
            })
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 10.0;
                ui.horizontal(|ui| {
                    ui.set_min_height(theme.button.md.size);
                    if features.ecml && features.markdown {
                        segmented_control::render(
                            ui,
                            &mut self.tab,
                            &[(Tab::Ecml, "ecml"), (Tab::Markdown, "md")],
                            segmented_control::Style::new(theme),
                            Default::default(),
                        );
                    } else {
                        let name = match self.tab {
                            Tab::Ecml => "ecml",
                            Tab::Markdown => "md",
                        };
                        text::render(
                            ui,
                            name,
                            text::Style::new(theme)
                                .size(12.0)
                                .color(theme.colors.fg.subtle),
                            text::Options::default().selectable(false),
                        );
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        self.copy_button(ui, theme, features);
                    });
                });
                let current = self.current;
                let tab = self.tab;
                let (source, language, label) = match tab {
                    Tab::Ecml => (&mut self.template, "html", "Title template"),
                    Tab::Markdown => (&mut self.tracks[current].notes, "md", "Track notes"),
                };
                let mut changed = false;
                scroll_area::render(
                    ui,
                    ("player-code", tab as u8),
                    scroll_area::ScrollAxes::Horizontal,
                    |ui| {
                        changed = code::render_editable(
                            ui,
                            source,
                            language,
                            code::Style::new(theme).size(13.0),
                            code::EditOptions::default().aria_label(label),
                        )
                        .changed();
                    },
                    scroll_area::Style::new(theme),
                    Default::default(),
                );
                if changed {
                    match tab {
                        Tab::Ecml => self.load_template(),
                        Tab::Markdown => self.tracks[current].stale = true,
                    }
                }
                let error = match tab {
                    Tab::Ecml => self.template_error.as_deref(),
                    Tab::Markdown => {
                        self.tracks[current].refresh(features.ecml);
                        self.tracks[current].error.as_deref()
                    }
                };
                if let Some(error) = error {
                    text::render(
                        ui,
                        error,
                        text::Style::new(theme)
                            .size(12.0)
                            .color(theme.colors.red.l6),
                        Default::default(),
                    );
                }
            });
        let rect = response.response.rect;
        ui.painter().hline(
            rect.x_range(),
            rect.top(),
            Stroke::new(1.0, theme.colors.gray.l1),
        );
    }

    fn copy_button(&mut self, ui: &mut egui::Ui, theme: &Theme, features: Features) {
        let now = ui.input(|i| i.time);
        let copied = self.copied_at.is_some_and(|at| now - at < 1.5);
        let label = if copied { "Copied" } else { "Copy" };
        let mut style = button::Style::new_ghost_sm(theme);
        if features.icons {
            let glyph = if copied { lucide::CHECK } else { lucide::COPY };
            style = style.icon_left(button::ButtonIcon::Some(glyph));
        }
        if button::render(ui, label, style, Default::default()).clicked() {
            let source = match self.tab {
                Tab::Ecml => &self.template,
                Tab::Markdown => &self.track().notes,
            };
            ui.ctx().copy_text(source.clone());
            self.copied_at = Some(now);
        }
        if copied {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(250));
        }
    }
}

/// The player card's soft shadow.
fn shadow() -> egui::Shadow {
    egui::Shadow {
        offset: [0, 20],
        blur: 48,
        spread: 0,
        color: Color32::from_black_alpha(26),
    }
}

/// The theme generator, beside the player rather than in it: "Accent" and a round
/// button for each color, the one in use checked and ringed. Returns the one picked.
pub fn accent_card(
    ui: &mut egui::Ui,
    theme: &Theme,
    accent: usize,
    accents: &[theme::Color],
) -> Option<usize> {
    let mut picked = None;
    let style = card::Style::new_lg(theme)
        .fill(theme.colors.bg.base)
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::symmetric(18, 12))
        .shadow(egui::Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: Color32::from_black_alpha(16),
        });
    card::render(
        ui,
        |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.set_min_height(32.0);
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
                                Stroke::new(2.0, scale.l6),
                            );
                        }
                        if response.clicked() {
                            picked = Some(i);
                        }
                    }
                });
            });
        },
        style,
    );
    picked
}

/// `m:ss`.
fn clock(seconds: f32) -> String {
    let seconds = seconds.max(0.0) as u32;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
