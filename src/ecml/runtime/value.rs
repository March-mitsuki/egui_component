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
            Self::None => f.write_str("none"),
        }
    }
}
mod sealed {
    pub trait Sealed {}
    /// The value types themselves, which `Option` may wrap once.
    pub trait Plain {}
}
/// The prototype accepts String, bool, i8, u8, i32, i64, u64, f32 and
/// `egui::ImageSource<'static>` (icons, such as `icon::lucide::HEART`), and `Option` of
/// any of them. Each keeps its own type: there are no coercions, so a numeric attribute
/// takes only its egui field's type. An `Option` binding is accepted only where the
/// attribute itself is optional, and `None` means the attribute is not written.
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
