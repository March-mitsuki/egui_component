#[cfg(feature = "markdown")]
mod markdown;
mod package;
mod parser;
mod runtime;
mod source;
mod style;
mod template;
#[cfg(test)]
mod tests;
mod widget;

pub use egui_component_style_macros::EcmlEnum as Enum;
pub use egui_component_style_macros::{ecml_package as package, ecml_source as source};
pub use package::Package;
pub use runtime::{
    BindingValue, Builder, Enum, EnumInfo, Error, RowBuilder, Value, ValueKind, View,
};
pub use source::Source;
pub use style::style_attributes;
pub use widget::{Cx, HandlerProp, RowCx, RowWidgetBuilder, Widget, WidgetBuilder};
