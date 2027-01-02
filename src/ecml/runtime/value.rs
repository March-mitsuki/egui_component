//! The value types bindings carry.
use std::fmt;

/// The Rust type of a registration. Templates check it exactly, as Rust does: an
/// attribute that takes `i8` accepts only an `i8` binding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ValueKind {
    String,
    Bool,
    I8,
    U8,
    I32,
    I64,
    U64,
    F32,
    /// An image for icon attributes such as button's `:icon_left`; never shown as text.
    Icon,
    /// One color, a prop of a Rust widget; never shown as text.
    Color,
    /// A Rust enum registered with `Builder::enum_type`; never shown as text.
    Enum(&'static EnumInfo),
}
impl fmt::Display for ValueKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::String => "String",
            Self::Bool => "bool",
            Self::I8 => "i8",
            Self::U8 => "u8",
            Self::I32 => "i32",
            Self::I64 => "i64",
            Self::U64 => "u64",
            Self::F32 => "f32",
            Self::Icon => "icon",
            Self::Color => "Color32",
            Self::Enum(info) => info.name,
        })
    }
}
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum Value {
    String(String),
    Bool(bool),
    I8(i8),
    U8(u8),
    I32(i32),
    I64(i64),
    U64(u64),
    F32(f32),
    Icon(egui::ImageSource<'static>),
    Color(egui::Color32),
    /// A variant of an enum, by its index in [`EnumInfo::variants`].
    Enum(&'static EnumInfo, usize),
    /// An `Option<T>` binding that holds no value; only optional attributes accept one.
    None,
}
/// Icons compare by URI, as egui loads them; textures without one are never equal.
impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::String(a), Self::String(b)) => a == b,
            (Self::Bool(a), Self::Bool(b)) => a == b,
            (Self::I8(a), Self::I8(b)) => a == b,
            (Self::U8(a), Self::U8(b)) => a == b,
            (Self::I32(a), Self::I32(b)) => a == b,
            (Self::I64(a), Self::I64(b)) => a == b,
            (Self::U64(a), Self::U64(b)) => a == b,
            (Self::F32(a), Self::F32(b)) => a == b,
            (Self::Icon(a), Self::Icon(b)) => a.uri().is_some() && a.uri() == b.uri(),
            (Self::Color(a), Self::Color(b)) => a == b,
            (Self::Enum(a, i), Self::Enum(b, j)) => a == b && i == j,
            (Self::None, Self::None) => true,
            _ => false,
        }
    }
}
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::String(v) => v.fmt(f),
            Self::Bool(v) => v.fmt(f),
            Self::I8(v) => v.fmt(f),
            Self::U8(v) => v.fmt(f),
            Self::I32(v) => v.fmt(f),
            Self::I64(v) => v.fmt(f),
            Self::U64(v) => v.fmt(f),
            Self::F32(v) => v.fmt(f),
            Self::Icon(v) => write!(f, "<icon {}>", v.uri().unwrap_or("texture")),
            Self::Color(v) => v.to_hex().fmt(f),
            Self::Enum(info, i) => write!(f, "{}::{}", info.name, info.variants[*i]),
            Self::None => f.write_str("none"),
        }
    }
}
mod sealed {
    pub trait Sealed {}
    /// The value types themselves, which `Option` may wrap once.
    pub trait Plain {}
}
/// The prototype accepts String, bool, i8, u8, i32, i64, u64, f32,
/// `egui::ImageSource<'static>` (icons, such as `icon::lucide::HEART`) and [`Enum`]s,
/// and `Option` of any of them. Each keeps its own type: there are no coercions, so a numeric attribute
/// takes only its egui field's type. An `Option` binding is accepted only where the
/// attribute itself is optional, and `None` means the attribute is not written.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not one of ECML's value types",
    note = "they are String, bool, i8, u8, i32, i64, u64, f32, egui::ImageSource<'static> and enums deriving `ecml::Enum`, and `Option` of any of them; for another type, bind a computed value of one of these"
)]
pub trait BindingValue: sealed::Sealed + Sized + 'static {
    const KIND: ValueKind;
    /// Whether this is an `Option`, which only optional attributes accept.
    const OPTIONAL: bool = false;
    fn into_value(self) -> Value;
    fn from_value(value: Value) -> Self;
}
impl<T: BindingValue + sealed::Plain> sealed::Sealed for Option<T> {}
impl<T: BindingValue + sealed::Plain> BindingValue for Option<T> {
    const KIND: ValueKind = T::KIND;
    const OPTIONAL: bool = true;
    fn into_value(self) -> Value {
        self.map_or(Value::None, T::into_value)
    }
    fn from_value(value: Value) -> Self {
        match value {
            Value::None => None,
            value => Some(T::from_value(value)),
        }
    }
}
macro_rules! value_type {
    ($ty:ty, $kind:ident) => {
        impl sealed::Sealed for $ty {}
        impl sealed::Plain for $ty {}
        impl BindingValue for $ty {
            const KIND: ValueKind = ValueKind::$kind;
            fn into_value(self) -> Value {
                Value::$kind(self)
            }
            fn from_value(value: Value) -> Self {
                match value {
                    Value::$kind(v) => v,
                    _ => unreachable!("validated binding type"),
                }
            }
        }
    };
}
value_type!(String, String);
value_type!(bool, Bool);
value_type!(i8, I8);
value_type!(u8, U8);
value_type!(i32, I32);
value_type!(i64, I64);
value_type!(u64, U64);
value_type!(f32, F32);
value_type!(egui::ImageSource<'static>, Icon);

/// What a Rust widget's prop may be: one of the [value types](BindingValue),
/// `egui::Color32`, or an `Option` of either. Colors are props only: a template passes a
/// `$theme` color, and the widget reads the one of the theme it is drawn with.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a type a Rust widget's prop can have",
    note = "props are String, bool, i8, u8, i32, i64, u64, f32, egui::ImageSource<'static>, egui::Color32 and enums deriving `ecml::Enum`, and `Option` of any of them"
)]
pub trait ValueProp: prop_sealed::Sealed + Sized + 'static {
    #[doc(hidden)]
    const PROP_KIND: ValueKind;
    #[doc(hidden)]
    const PROP_OPTIONAL: bool = false;
    #[doc(hidden)]
    fn from_prop(value: Value) -> Self;
}
mod prop_sealed {
    pub trait Sealed {}
    impl<T: super::BindingValue> Sealed for T {}
    impl Sealed for egui::Color32 {}
    impl Sealed for Option<egui::Color32> {}
}
impl<T: BindingValue> ValueProp for T {
    const PROP_KIND: ValueKind = T::KIND;
    const PROP_OPTIONAL: bool = T::OPTIONAL;
    fn from_prop(value: Value) -> Self {
        T::from_value(value)
    }
}
impl ValueProp for egui::Color32 {
    const PROP_KIND: ValueKind = ValueKind::Color;
    fn from_prop(value: Value) -> Self {
        Option::<Self>::from_prop(value).expect("validated prop type")
    }
}
impl ValueProp for Option<egui::Color32> {
    const PROP_KIND: ValueKind = ValueKind::Color;
    const PROP_OPTIONAL: bool = true;
    fn from_prop(value: Value) -> Self {
        match value {
            Value::Color(color) => Some(color),
            _ => None,
        }
    }
}

/// A Rust enum templates can use: its variants have no fields, and templates write them
/// as in Rust, `Status::Published`. Derive it with `#[derive(ecml::Enum)]` and register
/// the type with `Builder::enum_type`; it then works as a binding, a row binding, a prop
/// and a Rust widget prop, and as `Option` of it.
///
/// ```
/// use egui_component::ecml::{self, Enum};
///
/// #[derive(Clone, Copy, PartialEq, ecml::Enum)]
/// enum Status { Draft, Published }
///
/// assert_eq!(Status::INFO.variants(), ["Draft", "Published"]);
/// ```
///
/// The derive takes enums whose variants have no fields, without generics:
///
/// ```compile_fail
/// #[derive(Clone, Copy, egui_component::ecml::Enum)]
/// enum Shape { Circle(f32), Square }
/// ```
///
/// ```compile_fail
/// #[derive(Clone, Copy, egui_component::ecml::Enum)]
/// enum Never {}
/// ```
///
/// ```compile_fail
/// #[derive(Clone, Copy, egui_component::ecml::Enum)]
/// struct NotAnEnum;
/// ```
pub trait Enum: Copy + 'static {
    /// The type's name and variants.
    const INFO: &'static EnumInfo;
    /// The variant's index in [`EnumInfo::variants`].
    fn variant(self) -> usize;
    /// The variant at `index` in [`EnumInfo::variants`].
    fn from_variant(index: usize) -> Self;
}
/// An enum's name and its variants' names, in declaration order.
#[derive(Debug, PartialEq, Eq)]
pub struct EnumInfo {
    name: &'static str,
    variants: &'static [&'static str],
}
impl EnumInfo {
    #[doc(hidden)]
    pub const fn new(name: &'static str, variants: &'static [&'static str]) -> Self {
        Self { name, variants }
    }
    /// The type's name, as templates write it.
    pub fn name(&self) -> &'static str {
        self.name
    }
    /// The variants' names, in declaration order.
    pub fn variants(&self) -> &'static [&'static str] {
        self.variants
    }
}
impl<T: Enum> sealed::Sealed for T {}
impl<T: Enum> sealed::Plain for T {}
impl<T: Enum> BindingValue for T {
    const KIND: ValueKind = ValueKind::Enum(T::INFO);
    fn into_value(self) -> Value {
        Value::Enum(T::INFO, self.variant())
    }
    fn from_value(value: Value) -> Self {
        match value {
            Value::Enum(_, i) => T::from_variant(i),
            _ => unreachable!("validated binding type"),
        }
    }
}
