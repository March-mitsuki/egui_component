//! Syntax-highlighted code, read-only or editable with [`render`]. Language names and
//! extensions (e.g. `Rust` or `rs`) are supported; unknown languages are displayed as
//! plain text.

use egui::{Label, Response, TextBuffer, Ui};
use egui_extras::syntax_highlighting::{self, CodeTheme};

use crate::theme::Theme;

#[derive(Clone)]
pub struct Style {
    pub size: f32,
    /// Override the syntax palette. By default it follows the UI's color mode.
    pub syntax_theme: Option<CodeTheme>,
}

impl Style {
    pub fn new(theme: &Theme) -> Self {
        Self {
            size: theme.text_size.md,
            syntax_theme: None,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn syntax_theme(mut self, syntax_theme: CodeTheme) -> Self {
        self.syntax_theme = Some(syntax_theme);
        self
    }
}

/// Behavior of [`render`], separate from visual styling.
#[derive(Clone, Copy, Debug)]
pub struct Options<'a> {
    /// Whether read-only code can be selected and copied. Defaults to `true`.
    /// Editable code is always selectable.
    pub selectable: bool,
    /// Editable code only: rows shown while the code has fewer lines. Defaults to 1.
    pub rows: usize,
    /// Editable code only: the name screen readers announce for the editor, when no
    /// visible label names it.
    pub aria_label: Option<&'a str>,
}
impl Default for Options<'_> {
    fn default() -> Self {
        Self {
            selectable: true,
            rows: 1,
            aria_label: None,
        }
    }
}
impl<'a> Options<'a> {
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows;
        self
    }

    pub fn aria_label(mut self, aria_label: &'a str) -> Self {
        self.aria_label = Some(aria_label);
        self
    }
}

/// Render highlighted code, without wrapping: place it inside a horizontal scroll area
/// when long lines should scroll. Highlighting results are cached by `egui_extras`.
///
/// Like egui's `TextEdit`, the buffer decides whether the code can be edited. Pass a
/// `&mut &str` (such as `&mut code.as_str()` for a `String`) to draw it read-only, and a
/// `&mut String` to edit it in place, highlighted again as it changes. The editor has no frame or
/// background, so it takes the look of what holds it, and Tab inserts a tab instead
/// of moving focus. It is a text field, not an editor: there are no line numbers,
/// completion or indentation rules.
pub fn render(
    ui: &mut Ui,
    code: &mut dyn TextBuffer,
    language: &str,
    style: Style,
    options: Options<'_>,
) -> Response {
    let syntax_theme = style
        .syntax_theme
        .unwrap_or_else(|| CodeTheme::from_style(ui.style()))
        .with_font_size(style.size);
    if !code.is_mutable() {
        let job = syntax_highlighting::highlight(
            ui.ctx(),
            ui.style(),
            &syntax_theme,
            code.as_str(),
            language,
        );
        return ui.add(Label::new(job).selectable(options.selectable).extend());
    }
    let mut layouter = |ui: &Ui, text: &dyn TextBuffer, _wrap_width: f32| {
        let mut job = syntax_highlighting::highlight(
            ui.ctx(),
            ui.style(),
            &syntax_theme,
            text.as_str(),
            language,
        );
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
            .desired_rows(options.rows.max(1))
            .desired_width(width)
            .layouter(&mut layouter),
    );
    if let Some(label) = options.aria_label.filter(|label| !label.is_empty()) {
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_label(label));
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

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
                    let response = render(
                        ui,
                        &mut code,
                        "rs",
                        Style::new(&theme.light),
                        Options::default().aria_label("Code"),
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
            let response = render(
                ui,
                &mut code.as_str(),
                "rs",
                Style::new(&theme.light),
                Options::default(),
            );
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
                    crate::components::scroll_area::render(
                        ui,
                        "code",
                        crate::components::scroll_area::ScrollAxes::Horizontal,
                        |ui| {
                            let response = render(
                                ui,
                                &mut code,
                                "rs",
                                Style::new(&theme.light),
                                Options::default(),
                            );
                            focused = response.has_focus();
                        },
                        crate::components::scroll_area::Style::new(&theme.light),
                        Default::default(),
                    );
                },
            )
            .textures_delta
            .clear();
        }
        assert!(focused, "the click focuses the editor");
        assert!(code.contains('Z'), "typing reaches it: {code}");
    }
}
