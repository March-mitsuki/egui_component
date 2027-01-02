//! Syntax-highlighted code, read-only or editable with [`Code`]. Language names and
//! extensions (e.g. `Rust` or `rs`) are supported; unknown languages are displayed as
//! plain text.

use egui::{Label, Response, TextBuffer, Ui, Widget};
use egui_extras::syntax_highlighting::{self, CodeTheme};

use crate::theme::Theme;

/// How [`Code`] looks.
#[derive(Clone, PartialEq)]
pub struct CodeStyle {
    /// The font size.
    pub size: f32,
    /// The syntax palette; `None` (default) follows the UI's color mode.
    pub syntax_theme: Option<CodeTheme>,
}
style_builder! {
    /// The theme's body text size, with the syntax palette following the color mode.
    CodeStyle => CodeStyleBuilder {
    }
    |theme, b| CodeStyle::of(theme)
}

impl CodeStyle {
    pub(crate) fn of(theme: &Theme) -> Self {
        Self {
            size: theme.text_size.md,
            syntax_theme: None,
        }
    }
}

/// Highlighted code, without wrapping: place it inside a horizontal scroll area when
/// long lines should scroll. Highlighting results are cached by `egui_extras`.
///
/// Like egui's `TextEdit`, the buffer decides whether the code can be edited. Pass a
/// `&mut &str` (such as `&mut code.as_str()` for a `String`) to draw it read-only, and a
/// `&mut String` to edit it in place, highlighted again as it changes. The editor has no
/// frame or background, so it takes the look of what holds it, and Tab inserts a tab
/// instead of moving focus. It is a text field, not an editor: there are no line
/// numbers, completion or indentation rules.
///
/// ```ignore
/// ui.add(Code::new(&mut source, "rs"));
/// ```
#[must_use = "add it with `ui.add(..)`"]
pub struct Code<'t> {
    code: &'t mut dyn TextBuffer,
    language: String,
    style: Option<CodeStyle>,
    selectable: Option<bool>,
    rows: usize,
    aria_label: Option<String>,
}
impl<'t> Code<'t> {
    /// `language` is a name or an extension, such as `Rust` or `rs`; unknown languages
    /// are drawn as plain text.
    pub fn new(code: &'t mut dyn TextBuffer, language: impl Into<String>) -> Self {
        Self {
            code,
            language: language.into(),
            style: None,
            selectable: None,
            rows: 1,
            aria_label: None,
        }
    }

    /// Defaults to `CodeStyle::builder().build(ui)`.
    pub fn style(mut self, style: CodeStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Whether read-only code can be selected and copied. Unless set, the `ui`'s
    /// `style.interaction.selectable_labels` decides, which egui turns on. Editable code
    /// is always selectable.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = Some(selectable);
        self
    }

    /// Editable code only: rows shown while the code has fewer lines. Defaults to 1.
    pub fn desired_rows(mut self, desired_rows: usize) -> Self {
        self.rows = desired_rows;
        self
    }

    /// Editable code only: the name screen readers announce for the editor, when no
    /// visible label names it.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}
impl Widget for Code<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| CodeStyle::builder().build(ui));
        draw(ui, self, style)
    }
}

fn draw(ui: &mut Ui, options: Code<'_>, style: CodeStyle) -> Response {
    profiling::function_scope!();
    let Code {
        code,
        language,
        selectable,
        rows,
        aria_label,
        ..
    } = options;
    let language = language.as_str();
    let syntax_theme = style
        .syntax_theme
        .unwrap_or_else(|| CodeTheme::from_style(ui.style()))
        .with_font_size(style.size);
    if !code.is_mutable() {
        let mut job = syntax_highlighting::highlight(
            ui.ctx(),
            ui.style(),
            &syntax_theme,
            code.as_str(),
            language,
        );
        code_fonts(ui.ctx(), &mut job);
        let mut label = Label::new(job).extend();
        if let Some(selectable) = selectable {
            label = label.selectable(selectable);
        }
        return ui.add(label);
    }
    let mut layouter = |ui: &Ui, text: &dyn TextBuffer, _wrap_width: f32| {
        let mut job = syntax_highlighting::highlight(
            ui.ctx(),
            ui.style(),
            &syntax_theme,
            text.as_str(),
            language,
        );
        code_fonts(ui.ctx(), &mut job);
        job.wrap.max_width = f32::INFINITY;
        ui.fonts_mut(|fonts| fonts.layout_job(job))
    };
    // In a sideways scroll area the room is unbounded; the editor then fills what is in
    // view, and grows with its longest line.
    let width = match ui.available_width() {
        width if width.is_finite() => width,
        _ => (ui.clip_rect().right() - ui.cursor().left()).max(0.0),
    };
    let response = ui.add(
        egui::TextEdit::multiline(code)
            .code_editor()
            .frame(egui::Frame::NONE)
            .margin(egui::Margin::ZERO)
            .desired_rows(rows.max(1))
            .desired_width(width)
            .layouter(&mut layouter),
    );
    if let Some(label) = aria_label.filter(|label| !label.is_empty()) {
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_label(label));
    }
    response
}

/// Draws egui's monospace text with the code family of [`crate::font`], so characters
/// egui's monospace fonts lack, such as Chinese in a comment, come from the default fonts.
fn code_fonts(ctx: &egui::Context, job: &mut egui::text::LayoutJob) {
    let family = crate::font::code_family(ctx);
    for section in &mut job.sections {
        if section.format.font_id.family == egui::FontFamily::Monospace {
            section.format.font_id.family = family.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_only_code_is_selectable_as_the_ui_says_unless_set() {
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap();
        let drags = |labels: bool, selectable: Option<bool>| {
            let mut drags = false;
            egui::Context::default()
                .run_ui(Default::default(), |ui| {
                    ui.style_mut().interaction.selectable_labels = labels;
                    let mut source = "let a = 1;";
                    let mut code = Code::new(&mut source, "rs").style(CodeStyle::of(&theme.light));
                    if let Some(selectable) = selectable {
                        code = code.selectable(selectable);
                    }
                    drags = ui.add(code).sense.senses_drag();
                })
                .textures_delta
                .clear();
            drags
        };
        assert!(drags(true, None));
        assert!(!drags(false, None));
        assert!(drags(false, Some(true)));
        assert!(!drags(true, Some(false)));
    }

    #[test]
    fn editable_code_takes_typing_and_tab_and_keeps_its_lines_whole() {
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap();
        let ctx = egui::Context::default();
        let mut code = String::from("fn main() {}");
        let mut width = 0.0;
        for events in [
            vec![],
            vec![
                egui::Event::Key {
                    key: egui::Key::Tab,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Default::default(),
                },
                egui::Event::Text(" // a long comment that runs past the editor's width".into()),
            ],
        ] {
            ctx.run_ui(
                egui::RawInput {
                    events,
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(200.0, 200.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    let response = ui.add(
                        Code::new(&mut code, "rs")
                            .style(CodeStyle::of(&theme.light))
                            .aria_label("Code"),
                    );
                    response.request_focus();
                    width = response.rect.width();
                },
            )
            .textures_delta
            .clear();
        }
        assert!(code.ends_with("\t // a long comment that runs past the editor's width"));
        assert!(
            !code.contains('\n'),
            "a long line does not wrap into the text"
        );
        assert!(width > 200.0, "the line stays whole: {width}");
    }
    #[test]
    fn a_str_buffer_draws_read_only_code_that_is_not_focusable() {
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap();
        let ctx = egui::Context::default();
        let code = String::from("fn main() {}");
        let mut focusable = true;
        ctx.run_ui(Default::default(), |ui| {
            let response =
                ui.add(Code::new(&mut code.as_str(), "rs").style(CodeStyle::of(&theme.light)));
            focusable = response.sense.is_focusable();
        })
        .textures_delta
        .clear();
        assert!(!focusable, "read-only code is a label, not an editor");
    }
    #[test]
    fn a_click_in_a_sideways_scroll_area_focuses_the_editor() {
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap();
        let ctx = egui::Context::default();
        let mut code = String::from("fn main() {}\nlet x = 1;");
        let at = egui::pos2(20.0, 8.0);
        let click = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        let mut focused = false;
        for events in [
            vec![egui::Event::PointerMoved(at)],
            vec![click(true)],
            vec![click(false)],
            vec![],
            vec![egui::Event::Text("Z".into())],
            vec![],
        ] {
            ctx.run_ui(
                egui::RawInput {
                    events,
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(200.0, 200.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    crate::components::scroll_area::ScrollArea::horizontal()
                        .id_salt("code")
                        .show(ui, |ui| {
                            let response = ui
                                .add(Code::new(&mut code, "rs").style(CodeStyle::of(&theme.light)));
                            focused = response.has_focus();
                        });
                },
            )
            .textures_delta
            .clear();
        }
        assert!(focused, "the click focuses the editor");
        assert!(code.contains('Z'), "typing reaches it: {code}");
    }
}
