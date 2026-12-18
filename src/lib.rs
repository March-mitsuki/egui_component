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
