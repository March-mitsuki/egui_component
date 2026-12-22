#[cfg(feature = "markdown")]
mod markdown;
mod package;
mod parser;
mod runtime;
mod source;
mod stack;
mod style;
mod template;
#[cfg(test)]
mod tests;
mod widget;

pub use egui_component_style_macros::EcmlEnum as Enum;
pub use egui_component_style_macros::{
    ecml_package as package, ecml_source as source, ecml_sources as sources,
};
pub use package::Package;
pub use runtime::{
    BindingValue, Builder, Enum, EnumInfo, Error, RowBuilder, Value, ValueKind, View,
};
pub use source::{Source, Sources};
pub use style::{style_attributes, style_fields};
pub use template::tag_attributes;
pub use widget::{Cx, HandlerProp, RowCx, RowWidgetBuilder, Widget, WidgetBuilder};

/// The enums egui_component registers itself, which templates import with
/// `import type { Alert } from "egui_component"`.
pub(crate) fn built_in_enums() -> Vec<&'static EnumInfo> {
    vec![
        #[cfg(feature = "markdown")]
        <crate::markdown::Alert as Enum>::INFO,
    ]
}
