mod parser;
mod runtime;
mod source;
mod template;
#[cfg(test)]
mod tests;

pub use egui_component_style_macros::ecml_source as source;
pub use runtime::{BindingValue, Builder, Error, RowBuilder, Value, ValueKind, View};
pub use source::Source;
