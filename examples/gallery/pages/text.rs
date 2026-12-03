use crate::i18n::Locale;
use std::sync::mpsc::{self, Receiver, TryRecvError};

use eframe::egui;
use egui_component::{
    components::{button, switch, text, text_edit},
    consts::{DEFAULT_FONT_FAMILY_ALIAS, FONT_MANAGER},
    font::weight::FontWeight,
    theme::Theme,
};

const GOOGLE_FONT_URL: &str =
    "https://fonts.gstatic.com/s/blackopsone/v21/qWcsB6-ypo7xBdr6Xshe96H3aDvbtw.woff2";
const MAX_FONT_BYTES: usize = 50 * 1024 * 1024;

struct Download {
    response: Receiver<ehttp::Result<ehttp::Response>>,
}

pub struct FontDemo {
    primary: &'static str,
    cjk_fallback: bool,
    status: FontStatus,
    font_url: String,
    download: Option<Download>,
    double_clicks: u32,
}

impl Default for FontDemo {
    fn default() -> Self {
        Self {
            primary: "demo.text:fallback",
            cjk_fallback: true,
            status: FontStatus::new("demo.text:initial"),
            font_url: GOOGLE_FONT_URL.into(),
            download: None,
            double_clicks: 0,
        }
    }
}

impl FontDemo {
    // Run even when another Gallery page is visible. Network callbacks only deliver
    // data; the UI thread validates and commits it before applying the catalog.
    pub fn poll_download(&mut self, ctx: &egui::Context) {
        let Some(download) = &self.download else {
            return;
        };
        let result = match download.response.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err("The font download was interrupted.".into()),
        };
        self.download = None;
        match result.and_then(|response| apply_download(&FONT_MANAGER, response)) {
            Ok(downloaded_bytes) => {
                self.primary = "demo.text:downloaded";
                self.status =
                    FontStatus::with("demo.text:loaded", "bytes", downloaded_bytes.to_string());
            }
            Err(error) => self.status = FontStatus::with("demo.text:failed", "error", error),
        }
        ctx.request_repaint();
    }

    fn start_download(&mut self, ctx: &egui::Context) {
        let url = self.font_url.trim().to_owned();
        if !(url.starts_with("https://") || url.starts_with("http://")) {
            self.status = FontStatus::new("demo.text:invalidUrl");
            return;
        }
        let (sender, response) = mpsc::channel();
        self.download = Some(Download { response });
        self.status = FontStatus::new("demo.text:downloading");
        let ctx = ctx.clone();
        let request =
            ehttp::Request::get(url).with_timeout(Some(std::time::Duration::from_secs(30)));
        ehttp::fetch(request, move |result| {
            let _ = sender.send(result);
            ctx.request_repaint();
        });
    }

    pub fn show(&mut self, ui: &mut egui::Ui, theme: &Theme, locale: Locale) {
        text::render(
            ui,
            locale.text("demo.text:heading"),
            text::Style::new_heading(theme),
            Default::default(),
        );
        text::render(
            ui,
            locale.text("demo.text:description"),
            text::Style::new(theme),
            Default::default(),
        );
        ui.horizontal(|ui| {
            for (label, font_name) in [
                ("demo.text:sans", "Ubuntu-Light"),
                ("demo.text:monospace", "Hack"),
            ] {
                if button::render(
                    ui,
                    locale.text(label),
                    button::Style::new_outline_sm(theme),
                    Default::default(),
                )
                .clicked()
                {
                    // These bytes could also come from an asynchronous download.
                    let fonts = egui::FontDefinitions::default();
                    let data = &fonts.font_data[font_name];
                    self.download = None; // A newer user choice supersedes any in-flight download.
                    match FONT_MANAGER
                        .replace_family(DEFAULT_FONT_FAMILY_ALIAS, &[(data.font.clone(), 0)])
                    {
                        Ok(()) => {
                            self.primary = label;
                            self.status =
                                FontStatus::with("demo.text:queued", "label", label.into());
                        }
                        Err(error) => {
                            self.status =
                                FontStatus::with("demo.text:failed", "error", error.to_string())
                        }
                    }
                    ui.ctx().request_repaint();
                }
            }
            if button::render(
                ui,
                locale.text("demo.text:clear"),
                button::Style::new_outline_sm(theme),
                Default::default(),
            )
            .clicked()
            {
                self.download = None;
                FONT_MANAGER.remove_family(DEFAULT_FONT_FAMILY_ALIAS);
                self.primary = "demo.text:fallback";
                self.status = FontStatus::new("demo.text:removed");
                ui.ctx().request_repaint();
            }
            if button::render(
                ui,
                locale.text("demo.text:invalid"),
                button::Style::new_outline_sm(theme),
                Default::default(),
            )
            .clicked()
            {
                let error = FONT_MANAGER
                    .replace_family(
                        DEFAULT_FONT_FAMILY_ALIAS,
                        &[(std::sync::Arc::new(b"invalid font"), 0)],
                    )
                    .expect_err("Invalid data must be rejected");
                self.status = FontStatus::with("demo.text:rejected", "error", error.to_string());
                ui.ctx().request_repaint();
            }
        });
        ui.add_space(8.0);
        text::render(
            ui,
            locale.text("demo.text:url"),
            text::Style::new(theme),
            Default::default(),
        );
        let loading = self.download.is_some();
        let submit = ui
            .horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let state = if loading {
                        button::ButtonState::Loading
                    } else {
                        button::ButtonState::None
                    };
                    let clicked = button::render(
                        ui,
                        locale.text("demo.text:load"),
                        button::Style::new_solid_sm(theme),
                        button::Options::default().state(state),
                    )
                    .clicked();
                    let input = ui
                        .push_id("download_font_url", |ui| {
                            text_edit::render(
                                ui,
                                &mut self.font_url,
                                text_edit::Style::new_outline_sm(theme)
                                    .width(Some(ui.available_width())),
                                text_edit::Options::default()
                                    .placeholder("https://example.com/font.woff2"),
                            )
                        })
                        .inner;
                    let enter =
                        input.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
                    !loading && (enter || clicked)
                })
                .inner
            })
            .inner;
        if submit {
            self.start_download(ui.ctx());
        }
        text::render(
            ui,
            locale.text("demo.text:help"),
            text::Style::new(theme),
            Default::default(),
        );
        if self.download.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                text::render(
                    ui,
                    locale.text("demo.text:downloading"),
                    text::Style::new(theme),
                    Default::default(),
                );
                if button::render(
                    ui,
                    locale.text("common:cancel"),
                    button::Style::new_outline_sm(theme),
                    Default::default(),
                )
                .clicked()
                {
                    // Dropping the receiver prevents a late response from changing the font.
                    self.download = None;
                    self.status = FontStatus::new("demo.text:canceled");
                }
            });
        }
        ui.horizontal(|ui| {
            if switch::render(
                ui,
                &mut self.cjk_fallback,
                switch::Style::new_sm(theme),
                Default::default(),
            )
            .changed()
            {
                FONT_MANAGER.set_fallback_chain(if self.cjk_fallback {
                    &["gallery-cjk"]
                } else {
                    &[]
                });
                ui.ctx().request_repaint();
            }
            text::render(
                ui,
                locale.text("demo.text:fallbackToggle"),
                text::Style::new(theme),
                Default::default(),
            );
        });
        text::render(
            ui,
            &locale.format(
                "demo.text:primary",
                &[("primary", locale.text(self.primary))],
            ),
            text::Style::new(theme),
            Default::default(),
        );
        text::render(
            ui,
            &self.status.render(locale),
            text::Style::new(theme).truncate(true),
            Default::default(),
        );
        ui.add_space(16.0);
        text::render(
            ui,
            "BLACK OPS ONE",
            text::Style::new(theme).size(32.0),
            Default::default(),
        );
        ui.add_space(8.0);
        for (label, weight) in [
            (locale.text("demo.text:regular"), FontWeight::Regular),
            (locale.text("demo.text:bold"), FontWeight::Bold),
        ] {
            text::render(ui, label, text::Style::new(theme), Default::default());
            text::render(
                ui,
                "Hello, dynamic fonts! 0123456789 — 中文字体回退",
                text::Style::new(theme).size(24.0).font_weight(weight),
                Default::default(),
            );
        }
        ui.add_space(16.0);
        text::render(
            ui,
            locale.text("demo.text:decorations"),
            text::Style::new(theme),
            Default::default(),
        );
        // Lines take an egui Stroke, as in TextFormat: width and color of their own.
        let primary = theme.colors.primary.l6;
        let muted = theme.colors.gray.l6;
        text::render(
            ui,
            locale.text("demo.text:underline"),
            text::Style::new(theme).underline(egui::Stroke::new(1.0, primary)),
            Default::default(),
        );
        text::render(
            ui,
            locale.text("demo.text:strikethrough"),
            text::Style::new(theme)
                .color(muted)
                .strikethrough(egui::Stroke::new(1.0, muted)),
            Default::default(),
        );
        text::render(
            ui,
            locale.text("demo.text:bothLines"),
            text::Style::new(theme)
                .underline(egui::Stroke::new(2.0, primary))
                .strikethrough(egui::Stroke::new(1.0, theme.colors.red.l6)),
            Default::default(),
        );
        ui.add_space(16.0);
        text::render(
            ui,
            locale.text("demo.text:clickable"),
            text::Style::new(theme),
            Default::default(),
        );
        // Sense, as in egui's Label: not selectable, so a double click does not select a word.
        let count = self.double_clicks.to_string();
        let response = text::render(
            ui,
            &locale.format("demo.text:doubleClick", &[("count", &count)]),
            text::Style::new(theme),
            text::Options::default()
                .selectable(false)
                .sense(egui::Sense::click()),
        );
        if response.double_clicked() {
            self.double_clicks += 1;
        }
        ui.add_space(12.0);
        text::render(
            ui,
            locale.text("demo.text:fallbackHelp"),
            text::Style::new(theme),
            Default::default(),
        );
    }
}

fn apply_download(
    manager: &egui_component::font::manager::FontManager,
    response: ehttp::Response,
) -> Result<usize, String> {
    if !response.ok {
        return Err(format!("HTTP {} {}", response.status, response.status_text));
    }
    let downloaded_bytes = response.bytes.len();
    let bytes = decode_font(response.bytes)?;
    manager
        .replace_family(
            DEFAULT_FONT_FAMILY_ALIAS,
            &[(std::sync::Arc::new(bytes), 0)],
        )
        .map_err(|error| format!("Invalid font file ({error}); use a direct font file URL"))?;
    Ok(downloaded_bytes)
}

// The catalog accepts uncompressed OpenType bytes. WOFF2 is a transport format,
// so decompression belongs to this download example rather than the component library.
fn decode_font(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    if bytes.len() > MAX_FONT_BYTES {
        return Err("Font exceeds the 50 MiB size limit".into());
    }
    let decoded = if bytes.starts_with(b"wOF2") {
        if let Some(size) = bytes.get(16..20) {
            let declared_size = u32::from_be_bytes(size.try_into().unwrap()) as usize;
            if declared_size > MAX_FONT_BYTES {
                return Err("Decompressed font exceeds the 50 MiB size limit".into());
            }
        }
        wuff::decompress_woff2(&bytes).map_err(|error| format!("Invalid WOFF2 font ({error:?})"))?
    } else {
        bytes
    };
    if decoded.len() > MAX_FONT_BYTES {
        return Err("Decompressed font exceeds the 50 MiB size limit".into());
    }
    Ok(decoded)
}

/// Store semantic messages so a language change also updates existing feedback.
struct FontStatus {
    key: &'static str,
    argument: Option<(&'static str, String)>,
}
impl FontStatus {
    fn new(key: &'static str) -> Self {
        Self {
            key,
            argument: None,
        }
    }
    fn with(key: &'static str, name: &'static str, value: String) -> Self {
        Self {
            key,
            argument: Some((name, value)),
        }
    }
    fn render(&self, locale: Locale) -> String {
        match &self.argument {
            Some(("label", key)) => locale.format(self.key, &[("label", locale.text(key))]),
            Some((name, value)) => locale.format(self.key, &[(name, value)]),
            None => locale.text(self.key).into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_component::font::manager::FontManager;

    fn response(status: u16, bytes: Vec<u8>) -> ehttp::Response {
        ehttp::Response {
            url: GOOGLE_FONT_URL.into(),
            ok: (200..300).contains(&status),
            status,
            status_text: String::new(),
            headers: Default::default(),
            bytes,
        }
    }

    #[test]
    fn google_woff2_download_decodes_and_registers() {
        let bytes = include_bytes!("../../assets/font-fixtures/BlackOpsOne-latin.woff2");
        let manager = FontManager::with_base_fonts(egui::FontDefinitions::empty());
        assert_eq!(
            apply_download(&manager, response(200, bytes.to_vec())).unwrap(),
            bytes.len()
        );
        let ctx = egui::Context::default();
        assert!(manager.apply(&ctx));
        ctx.begin_pass(Default::default());
        let family = manager.default_egui_font_family(&ctx);
        assert_ne!(family, egui::FontFamily::Proportional);
        // The reconstructed OpenType file must also be accepted by egui's renderer.
        ctx.fonts_mut(|fonts| {
            let font = egui::FontId::new(24.0, family);
            assert!(fonts.has_glyph(&font, 'A'));
            assert!(fonts.has_glyph(&font, 'H'));
            assert!(fonts.has_glyph(&font, '0'));
        });
        ctx.end_pass().textures_delta.clear();
    }

    #[test]
    fn http_errors_and_invalid_fonts_preserve_the_current_catalog() {
        let manager = FontManager::new();
        let ctx = egui::Context::default();
        let fonts = egui::FontDefinitions::default();
        let regular = fonts.font_data["Hack"].as_ref().as_ref().to_vec();
        apply_download(&manager, response(200, regular)).unwrap();
        manager.apply(&ctx);
        for (status, data) in [
            (404, b"not found".to_vec()),
            (200, b"<html>not a font</html>".to_vec()),
            (200, b"wOF2".to_vec()),
        ] {
            assert!(apply_download(&manager, response(status, data)).is_err());
            assert!(!manager.apply(&ctx));
        }
    }

    #[test]
    fn rejects_oversized_woff2_before_decompression() {
        let mut bytes = vec![0; 48];
        bytes[..4].copy_from_slice(b"wOF2");
        bytes[16..20].copy_from_slice(&((MAX_FONT_BYTES + 1) as u32).to_be_bytes());
        assert!(decode_font(bytes).unwrap_err().contains("size limit"));
    }
}
