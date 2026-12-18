// Lets macros that expand to `::egui_component::...` work inside this crate too.
extern crate self as egui_component;

pub mod animation;
pub mod components;
pub mod consts;
pub mod font;
pub mod form;
pub mod icon;
pub mod theme;
pub mod theme_gen;
pub mod toast;

#[cfg(feature = "ecml")]
pub mod ecml;
#[cfg(feature = "markdown")]
pub mod markdown;

/// Sets the theme that components such as [`Button`](components::button::Button) read
/// from `ctx`. Call it once at startup, and again whenever the theme changes; each
/// `Ui` uses `theme.dark` or `theme.light` as its visuals are dark or light. Until it
/// is called, components use the bundled `examples/theme.json`.
pub fn set_theme(ctx: &egui::Context, theme: theme::UiTheme) {
    theme::store(ctx, theme);
}
