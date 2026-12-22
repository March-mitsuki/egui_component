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

pub use egui_component_style_macros::{EcmlBind as Bind, EcmlEnum as Enum, ecml_bind as bind};
pub use egui_component_style_macros::{
    ecml_package as package, ecml_source as source, ecml_sources as sources,
};
pub use package::Package;
pub use runtime::{
    Bind, BindingValue, Builder, Enum, EnumInfo, Error, Row, RowBuilder, Value, ValueKind, View,
};
#[doc(hidden)]
pub use runtime::{NoMethods, Registrations};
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
