//! The home page's music player, built from the library's components. Its text is in
//! English in every language, and what it shows follows the features picked beside it:
//! with ECML its title is a template, with Markdown each track has notes, and the
//! card's code panel edits both while the track plays on.
use eframe::egui::{self, Color32, CornerRadius, Key, Margin, Modifiers, Stroke, vec2};
use egui_component::font::Font;
use egui_component::{
    animation::{self, Spring},
    components::{
        button::{Button, ButtonStyle},
        card::{Card, CardStyle},
        code::{Code, CodeStyle},
        icon::{Icon, IconStyle},
        icon_button::{IconButton, IconButtonStyle},
        scroll_area::ScrollArea,
        segmented_control::{Choice, SegmentedControl},
        slider::{Slider, SliderStyle},
        text::{Text, TextStyle},
    },
    ecml,
    font::FontWeight,
    icon::lucide,
    markdown::{self, Markdown, MarkdownStyle},
    theme::{self, ButtonSize, ButtonVariant, CardSize, Theme},
};

/// The cover: a lake at dusk.
const COVER: egui::ImageSource<'static> = egui::include_image!("../assets/home/cover.webp");

/// The card's corner radius; the code panel rounds its bottom corners to match.
const CORNER: u8 = 24;

/// The ECML template the title is drawn from, edited in the code panel.
const TEMPLATE: &str = r#"<!-- ECML hot reload: edit this template, and the
     title redraws while the track keeps playing. -->
<layout item_spacing.y="2.0">
    <text size="xl" font.weight="bold" truncate="true">{{ title }}</text>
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
                "### About this track\n\n{about}\n\n- {}\n- {}\n\n\
                 <!-- The button below is ECML. With ECML off, these notes are plain \
                 Markdown, which leaves its line out. -->\n<button size=\"sm\" \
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
        let mut style = CardStyle::builder().size(CardSize::Lg).build(ui);
        style.frame = style
            .frame
            .fill(theme.colors.bg.base)
            .corner_radius(CornerRadius::same(CORNER))
            .inner_margin(Margin::ZERO)
            .shadow(shadow());
        Card::new().style(style).show(ui, |ui| {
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
        });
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
                let style = IconStyle {
                    box_size: 18.0,
                    icon_size: 18.0,
                    color: theme.colors.primary.l6,
                    ..IconStyle::builder().build(ui)
                };
                ui.add(Icon::new(lucide::AUDIO_WAVEFORM).style(style));
            }
            let mut style = TextStyle::builder().build(ui);
            style.font.weight = FontWeight::SemiBold;
            ui.add(Text::new("Live preview").style(style).selectable(false));
            if !features.markdown {
                return;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if features.icons {
                    let choices = [
                        Choice::icon_only(Page::Notes, lucide::LIBRARY, "Track notes"),
                        Choice::icon_only(Page::Player, lucide::DISC_3, "Player"),
                    ];
                    ui.add(SegmentedControl::new(&mut self.page, choices));
                } else {
                    let choices = [(Page::Notes, "Notes"), (Page::Player, "Player")];
                    ui.add(SegmentedControl::new(&mut self.page, choices));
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
                ui.add(Text::new(track.title).style(TextStyle {
                    font: Font::new(theme.text_size.lg, FontWeight::Bold),
                    truncate: true,
                    ..TextStyle::builder().build(ui)
                }));
                ui.add(
                    Text::new(format!(
                        "Chiyo Sounds · {} · {}",
                        track.genre,
                        clock(track.length)
                    ))
                    .style(TextStyle {
                        font: Font::new(13.0, FontWeight::Regular),
                        color: theme.colors.fg.subtle,
                        ..TextStyle::builder().build(ui)
                    }),
                );
            });
        });
        ui.add_space(12.0);
        let mut play_next = false;
        ScrollArea::vertical()
            .id_salt(("player-notes", current))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let track = &mut self.tracks[current];
                if features.ecml {
                    if let Some(view) = &mut track.view {
                        let mut state = NotesState::default();
                        view.show(ui, &mut state);
                        play_next = state.play_next;
                    }
                } else if let Some(doc) = &track.doc {
                    let mut style = MarkdownStyle::builder().build(ui);
                    style.text.font.size = 14.0;
                    Markdown::new(("player-notes-doc", current), doc)
                        .style(style)
                        .show(ui);
                }
            });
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
                        view.show(ui, &mut state);
                    }
                    _ => {
                        ui.add(Text::new(track.title).style(TextStyle {
                            font: Font::new(theme.text_size.xl, FontWeight::Bold),
                            truncate: true,
                            ..TextStyle::builder().build(ui)
                        }));
                        ui.add(Text::new(format!("Chiyo Sounds · {}", track.genre)).style(
                            TextStyle {
                                font: Font::new(theme.text_size.sm, FontWeight::Regular),
                                color: theme.colors.fg.subtle,
                                ..TextStyle::builder().build(ui)
                            },
                        ));
                    }
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let liked = self.track().liked;
                let label = if liked { "Saved" } else { "Save" };
                let clicked = if features.icons {
                    let color = liked.then_some(theme.colors.red);
                    let mut style = IconButtonStyle::builder()
                        .variant(ButtonVariant::Ghost)
                        .color(color)
                        .build(ui);
                    style.icon_size = 20.0;
                    ui.add(IconButton::new(lucide::HEART, label).style(style))
                        .clicked()
                } else {
                    let ghost = ButtonStyle::builder()
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .build(ui);
                    ui.add(Button::new(label).style(ghost)).clicked()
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
        let style = SliderStyle {
            width: ui.available_width(),
            ..SliderStyle::builder().build(ui)
        };
        // The slider's own arrow keys move by a hundredth of the track. Taken before it is
        // drawn, the left and right ones skip 5 seconds instead; dragging stays free.
        let slider_id = ui.next_auto_id();
        if ui.memory(|memory| memory.has_focus(slider_id)) {
            ui.input_mut(|input| {
                let mut presses = |key| input.count_and_consume_key(Modifiers::NONE, key) as f32;
                self.position += 5.0 * (presses(Key::ArrowRight) - presses(Key::ArrowLeft));
            });
        }
        let slider = Slider::new(&mut self.position, 0.0..=length)
            .style(style)
            .aria_label("Playback position");
        ui.add(slider);
        ui.horizontal(|ui| {
            let time = TextStyle {
                font: Font::new(13.0, FontWeight::Regular),
                color: theme.colors.fg.subtle,
                ..TextStyle::builder().build(ui)
            };
            ui.add(
                Text::new(clock(self.position))
                    .style(time.clone())
                    .selectable(false),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(Text::new(clock(length)).style(time).selectable(false));
            });
        });
    }

    /// Shuffle, previous, play, next and repeat, spread across the card.
    fn controls(&mut self, ui: &mut egui::Ui, theme: &Theme, features: Features) {
        let play = if self.playing { "Pause" } else { "Play" };
        let primary = theme.colors.primary;
        let ghost = IconButtonStyle::builder()
            .variant(ButtonVariant::Ghost)
            .build(ui);
        let surface = IconButtonStyle::builder()
            .variant(ButtonVariant::Surface)
            .color(primary)
            .build(ui);
        let toggled = |on: bool| if on { surface.clone() } else { ghost.clone() };
        let mut play_style = IconButtonStyle::builder()
            .color(primary)
            .size(ButtonSize::Lg)
            .build(ui);
        play_style.width = 56.0;
        play_style.height = 56.0;
        play_style.icon_size = 24.0;
        play_style.corner_radius = CornerRadius::same(255);
        let text_ghost = ButtonStyle::builder()
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .build(ui);
        let text_on = ButtonStyle::builder()
            .variant(ButtonVariant::Surface)
            .color(primary)
            .size(ButtonSize::Sm)
            .build(ui);
        let mut text_play = ButtonStyle::builder().color(primary).build(ui);
        let big = 56.0;
        // The play button is the tallest; the others are centered on it.
        let (main, other) = if features.icons {
            (big, theme.button.md.min_height)
        } else {
            (big - 16.0, theme.button.sm.min_height)
        };
        text_play.metrics.min_height = main;
        ui.columns(5, |columns| {
            let mut pressed = [false; 5];
            for (i, ui) in columns.iter_mut().enumerate() {
                ui.vertical_centered(|ui| {
                    if i != 2 {
                        ui.add_space((main - other) / 2.0);
                    }
                    let (glyph, label, style) = match i {
                        0 => (lucide::SHUFFLE, "Shuffle", toggled(self.shuffle)),
                        1 => (lucide::SKIP_BACK, "Previous", ghost.clone()),
                        2 => (
                            if self.playing {
                                lucide::PAUSE
                            } else {
                                lucide::PLAY
                            },
                            play,
                            play_style.clone(),
                        ),
                        3 => (lucide::SKIP_FORWARD, "Next", ghost.clone()),
                        _ => (lucide::REPEAT, "Repeat", toggled(self.repeat)),
                    };
                    pressed[i] = if features.icons {
                        ui.add(IconButton::new(glyph, label).style(style)).clicked()
                    } else {
                        let style = match i {
                            2 => text_play.clone(),
                            0 if self.shuffle => text_on.clone(),
                            4 if self.repeat => text_on.clone(),
                            _ => text_ghost.clone(),
                        };
                        let short = match i {
                            0 => "Mix",
                            1 => "Prev",
                            4 => "Loop",
                            _ => label,
                        };
                        ui.add(Button::new(short).style(style).aria_label(label))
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
                    ui.set_min_height(theme.button.md.min_height);
                    if features.ecml && features.markdown {
                        let choices = [(Tab::Ecml, "ecml"), (Tab::Markdown, "md")];
                        ui.add(SegmentedControl::new(&mut self.tab, choices));
                    } else {
                        let name = match self.tab {
                            Tab::Ecml => "ecml",
                            Tab::Markdown => "md",
                        };
                        ui.add(
                            Text::new(name)
                                .style(TextStyle {
                                    font: Font::new(12.0, FontWeight::Regular),
                                    color: theme.colors.fg.subtle,
                                    ..TextStyle::builder().build(ui)
                                })
                                .selectable(false),
                        );
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        self.copy_button(ui, features);
                    });
                });
                let current = self.current;
                let tab = self.tab;
                let (source, language, label) = match tab {
                    Tab::Ecml => (&mut self.template, "html", "Title template"),
                    Tab::Markdown => (&mut self.tracks[current].notes, "md", "Track notes"),
                };
                let mut changed = false;
                let style = CodeStyle {
                    size: 13.0,
                    ..CodeStyle::builder().build(ui)
                };
                ScrollArea::horizontal()
                    .id_salt(("player-code", tab as u8))
                    .show(ui, |ui| {
                        let code = Code::new(source, language).style(style).aria_label(label);
                        changed = ui.add(code).changed();
                    });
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
                    ui.add(Text::new(error).style(TextStyle {
                        font: Font::new(12.0, FontWeight::Regular),
                        color: theme.colors.red.l6,
                        ..TextStyle::builder().build(ui)
                    }));
                }
            });
        let rect = response.response.rect;
        ui.painter().hline(
            rect.x_range(),
            rect.top(),
            Stroke::new(1.0, theme.colors.gray.l1),
        );
    }

    fn copy_button(&mut self, ui: &mut egui::Ui, features: Features) {
        let now = ui.input(|i| i.time);
        let copied = self.copied_at.is_some_and(|at| now - at < 1.5);
        let label = if copied { "Copied" } else { "Copy" };
        let ghost = ButtonStyle::builder()
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .build(ui);
        let mut button = Button::new(label).style(ghost);
        if features.icons {
            let glyph = if copied { lucide::CHECK } else { lucide::COPY };
            button = button.icon_left(glyph);
        }
        if ui.add(button).clicked() {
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
    let mut style = CardStyle::builder().size(CardSize::Lg).build(ui);
    style.frame = style
        .frame
        .fill(theme.colors.bg.base)
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::symmetric(18, 12))
        .shadow(egui::Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: Color32::from_black_alpha(16),
        });
    Card::new().style(style).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.set_min_height(32.0);
            ui.spacing_mut().item_spacing.x = 8.0;
            let style = IconStyle {
                box_size: 18.0,
                icon_size: 18.0,
                color: theme.colors.fg.subtle,
                ..IconStyle::builder().build(ui)
            };
            ui.add(Icon::new(lucide::PALETTE).style(style));
            ui.add(
                Text::new("Accent")
                    .style(TextStyle {
                        font: Font::new(14.0, FontWeight::Medium),
                        ..TextStyle::builder().build(ui)
                    })
                    .selectable(false),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                for (i, scale) in accents.iter().enumerate().rev() {
                    let mut style = IconButtonStyle::builder()
                        .color(*scale)
                        .size(ButtonSize::Xs)
                        .build(ui);
                    style.width = 24.0;
                    style.height = 24.0;
                    style.icon_size = 14.0;
                    style.corner_radius = CornerRadius::same(255);
                    let chosen = i == accent;
                    if !chosen {
                        style.palette.text_color = Color32::TRANSPARENT;
                    }
                    let name = crate::home::ACCENTS
                        .get(i)
                        .map_or("Accent", |(name, _)| name);
                    let response = ui.add(IconButton::new(lucide::CHECK, name).style(style));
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
    });
    picked
}

/// `m:ss`.
fn clock(seconds: f32) -> String {
    let seconds = seconds.max(0.0) as u32;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrow_keys_on_the_position_skip_five_seconds() {
        let ctx = egui::Context::default();
        egui_component::set_theme(&ctx, crate::theme());
        let mut player = Player::new();
        player.position = 60.0;
        let mut press = |keys: &[Key]| {
            let events = keys.iter().map(|&key| egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            });
            let input = egui::RawInput {
                events: events.collect(),
                ..Default::default()
            };
            ctx.run_ui(input, |ui| {
                let slider = ui.next_auto_id();
                player.seek(ui, &theme::current(ui));
                ui.memory_mut(|memory| memory.request_focus(slider));
            })
            .drop_without_applying_deltas();
            player.position
        };
        assert_eq!(press(&[]), 60.0);
        assert_eq!(press(&[Key::ArrowRight]), 65.0);
        assert_eq!(press(&[Key::ArrowLeft]), 60.0);
        // Two presses may arrive in one frame.
        assert_eq!(press(&[Key::ArrowRight, Key::ArrowRight]), 70.0);
        for _ in 0..20 {
            press(&[Key::ArrowLeft]);
        }
        assert_eq!(press(&[]), 0.0);
    }
}
