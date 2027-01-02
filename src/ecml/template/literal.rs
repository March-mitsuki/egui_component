//! Literal attribute values: numbers, theme colors and scales, and the `Leaf` values expressions are made of.
use super::*;

pub(super) const FONT_WEIGHTS: &[(&str, FontWeight)] = &[
    ("thin", FontWeight::Thin),
    ("extra_light", FontWeight::ExtraLight),
    ("light", FontWeight::Light),
    ("regular", FontWeight::Regular),
    ("medium", FontWeight::Medium),
    ("semi_bold", FontWeight::SemiBold),
    ("bold", FontWeight::Bold),
    ("extra_bold", FontWeight::ExtraBold),
    ("black", FontWeight::Black),
];

/// The Rust type of an egui field a numeric attribute sets. Literals and bindings must
/// have exactly this type, as in Rust: `i8` fields take `5` or `5_i8`, `f32` fields `8.0`.
pub(in crate::ecml) trait Numeric: Copy + 'static {
    const KIND: ValueKind;
    const FLOAT: bool;
    /// A literal of this type, for error messages.
    const EXAMPLE: &'static str;
    /// What `parse` accepts, for error messages.
    const RANGE: &'static str;
    fn parse(digits: &str) -> Option<Self>;
    /// The value of a literal prop of this type.
    fn from_value(value: &Value) -> Option<Self>;
    fn into_value(self) -> Value;
}
impl Numeric for i8 {
    fn from_value(value: &Value) -> Option<Self> {
        match value {
            Value::I8(v) => Some(*v),
            _ => None,
        }
    }
    fn into_value(self) -> Value {
        Value::I8(self)
    }
    const KIND: ValueKind = ValueKind::I8;
    const FLOAT: bool = false;
    const EXAMPLE: &'static str = "4";
    const RANGE: &'static str = "an integer from -128 to 127";
    fn parse(digits: &str) -> Option<Self> {
        digits.parse().ok()
    }
}
impl Numeric for u8 {
    fn from_value(value: &Value) -> Option<Self> {
        match value {
            Value::U8(v) => Some(*v),
            _ => None,
        }
    }
    fn into_value(self) -> Value {
        Value::U8(self)
    }
    const KIND: ValueKind = ValueKind::U8;
    const FLOAT: bool = false;
    const EXAMPLE: &'static str = "4";
    const RANGE: &'static str = "an integer from 0 to 255";
    fn parse(digits: &str) -> Option<Self> {
        digits.parse().ok()
    }
}
impl Numeric for f32 {
    fn from_value(value: &Value) -> Option<Self> {
        match value {
            Value::F32(v) => Some(*v),
            _ => None,
        }
    }
    fn into_value(self) -> Value {
        Value::F32(self)
    }
    const KIND: ValueKind = ValueKind::F32;
    const FLOAT: bool = true;
    const EXAMPLE: &'static str = "8.0";
    const RANGE: &'static str = "a finite number";
    fn parse(digits: &str) -> Option<Self> {
        digits.parse().ok().filter(|v: &f32| v.is_finite())
    }
}
impl Numeric for i32 {
    fn from_value(value: &Value) -> Option<Self> {
        match value {
            Value::I32(v) => Some(*v),
            _ => None,
        }
    }
    fn into_value(self) -> Value {
        Value::I32(self)
    }
    const KIND: ValueKind = ValueKind::I32;
    const FLOAT: bool = false;
    const EXAMPLE: &'static str = "4";
    const RANGE: &'static str = "a 32-bit integer";
    fn parse(digits: &str) -> Option<Self> {
        digits.parse().ok()
    }
}
impl Numeric for i64 {
    fn from_value(value: &Value) -> Option<Self> {
        match value {
            Value::I64(v) => Some(*v),
            _ => None,
        }
    }
    fn into_value(self) -> Value {
        Value::I64(self)
    }
    const KIND: ValueKind = ValueKind::I64;
    const FLOAT: bool = false;
    const EXAMPLE: &'static str = "4";
    const RANGE: &'static str = "a 64-bit integer";
    fn parse(digits: &str) -> Option<Self> {
        digits.parse().ok()
    }
}
impl Numeric for u64 {
    fn from_value(value: &Value) -> Option<Self> {
        match value {
            Value::U64(v) => Some(*v),
            _ => None,
        }
    }
    fn into_value(self) -> Value {
        Value::U64(self)
    }
    const KIND: ValueKind = ValueKind::U64;
    const FLOAT: bool = false;
    const EXAMPLE: &'static str = "4";
    const RANGE: &'static str = "a nonnegative 64-bit integer";
    fn parse(digits: &str) -> Option<Self> {
        digits.parse().ok()
    }
}
pub(super) const SUFFIXES: &[&str] = &[
    "i128", "isize", "u128", "usize", "i16", "i32", "i64", "u16", "u32", "u64", "f32", "f64", "i8",
    "u8",
];
/// Parses a Rust decimal literal such as `5`, `-4_i8`, `1_000` or `8.0_f32` as `T`.
pub(super) fn number_literal<T: Numeric>(raw: &str) -> Result<T, String> {
    let ty = T::KIND;
    let mut body = raw;
    for suffix in SUFFIXES {
        if let Some(rest) = raw.strip_suffix(suffix)
            && rest.ends_with(|c: char| c.is_ascii_digit() || c == '_' || c == '.')
        {
            if *suffix != ty.to_string() {
                return Err(format!(
                    "'{raw}' is {suffix}, but this attribute takes {ty}; drop the suffix or write {ty}"
                ));
            }
            body = rest;
            break;
        }
    }
    let digits: String = body.chars().filter(|c| *c != '_').collect();
    let float = digits.contains(['.', 'e', 'E']);
    if float && !T::FLOAT {
        return Err(format!(
            "'{raw}' is a float, but this attribute takes {ty}; write an integer such as 4"
        ));
    }
    if !float && T::FLOAT {
        return Err(format!(
            "'{raw}' is an integer, but this attribute takes f32; write {digits}.0"
        ));
    }
    T::parse(&digits).ok_or_else(|| format!("'{raw}' must be {} ({ty})", T::RANGE))
}
/// A `$theme.colors.<scale>.<level>` or `$theme.colors.<bg|fg>.<tone>` color, looked up
/// in the theme being drawn with. Paths mirror the Rust `Theme` fields; nothing is reflected.
#[derive(Clone, Copy)]
pub(in crate::ecml) enum ThemeColor {
    Scale(fn(&Theme) -> &theme::Color, fn(&theme::Color) -> Color32),
    Set(fn(&Theme) -> &SetColor, fn(&SetColor) -> Color32),
}
impl ThemeColor {
    pub fn get(self, theme: &Theme) -> Color32 {
        match self {
            Self::Scale(scale, level) => level(scale(theme)),
            Self::Set(set, tone) => tone(set(theme)),
        }
    }
}
/// A `$theme.colors.<scale>` color scale, as taken by button's `color`.
#[derive(Clone, Copy)]
pub(in crate::ecml) struct ThemeScale(pub fn(&Theme) -> &theme::Color);
pub(super) const SCALES: &str = "primary, gray, red, green, blue, yellow, orange";
pub(super) fn scale(name: &str) -> Option<fn(&Theme) -> &theme::Color> {
    Some(match name {
        "primary" => |t| &t.colors.primary,
        "gray" => |t| &t.colors.gray,
        "red" => |t| &t.colors.red,
        "green" => |t| &t.colors.green,
        "blue" => |t| &t.colors.blue,
        "yellow" => |t| &t.colors.yellow,
        "orange" => |t| &t.colors.orange,
        _ => return None,
    })
}
pub(super) fn level(name: &str) -> Option<fn(&theme::Color) -> Color32> {
    Some(match name {
        "foreground" => |c| c.foreground,
        "l0" => |c| c.l0,
        "l1" => |c| c.l1,
        "l2" => |c| c.l2,
        "l3" => |c| c.l3,
        "l4" => |c| c.l4,
        "l5" => |c| c.l5,
        "l6" => |c| c.l6,
        "l7" => |c| c.l7,
        "l8" => |c| c.l8,
        "l9" => |c| c.l9,
        _ => return None,
    })
}
pub(super) fn set(name: &str) -> Option<fn(&Theme) -> &SetColor> {
    Some(match name {
        "bg" => |t| &t.colors.bg,
        "fg" => |t| &t.colors.fg,
        _ => return None,
    })
}
pub(super) fn tone(name: &str) -> Option<fn(&SetColor) -> Color32> {
    Some(match name {
        "base" => |c| c.base,
        "subtle" => |c| c.subtle,
        "accent" => |c| c.accent,
        _ => return None,
    })
}
/// The part of a theme path after `$theme.colors.`, split at dots.
pub(super) fn theme_path(path: &str) -> Result<Vec<&str>, String> {
    let rest = path
        .strip_prefix("$theme.colors.")
        .ok_or_else(|| format!("'{path}' is not a color; colors are $theme.colors.…"))?;
    Ok(rest.split('.').collect())
}
pub(super) fn theme_color(path: &str) -> Result<ThemeColor, String> {
    let found = match theme_path(path)?[..] {
        [s, l] => scale(s)
            .zip(level(l))
            .map(|(s, l)| ThemeColor::Scale(s, l))
            .or_else(|| set(s).zip(tone(l)).map(|(s, t)| ThemeColor::Set(s, t))),
        _ => None,
    };
    found.ok_or_else(|| {
        format!(
            "unknown theme color '{path}'; use $theme.colors.<scale>.<foreground|l0..l9> with scale one of {SCALES}, or $theme.colors.<bg|fg>.<base|subtle|accent>"
        )
    })
}
pub(super) fn theme_scale(path: &str) -> Result<ThemeScale, String> {
    match theme_path(path)?[..] {
        [s] => scale(s).map(ThemeScale),
        _ => None,
    }
    .ok_or_else(|| {
        format!(
            "unknown color scale '{path}'; use $theme.colors.<scale> with scale one of {SCALES}"
        )
    })
}
/// A whole shadow: one of the theme's, or `none`.
#[derive(Clone, Copy)]
pub(in crate::ecml) struct ThemeShadow(pub fn(&Theme) -> Shadow);
pub(super) fn shadow(leaf: Leaf) -> Result<ThemeShadow, String> {
    const USE: &str = "use $theme.shadow.popover, $theme.shadow.dialog or none";
    Ok(ThemeShadow(match leaf {
        Leaf::Theme("$theme.shadow.popover") => |t| t.shadow.popover,
        Leaf::Theme("$theme.shadow.dialog") => |t| t.shadow.dialog,
        // `shadow="none"`, and `none` in a `:` attribute.
        Leaf::Word("none") | Leaf::Name("none") => |_| Shadow::NONE,
        Leaf::Theme(w) | Leaf::Word(w) | Leaf::Number(w) | Leaf::Name(w) => {
            return Err(format!("'{w}' is not a shadow; {USE}"));
        }
    }))
}
/// A `$theme.text_size.<size>` in points, as `font.size` takes it.
pub(super) fn theme_text_size(path: &str) -> Result<fn(&Theme) -> f32, String> {
    Ok(match path.strip_prefix("$theme.text_size.") {
        Some("xxs") => |t| t.text_size.xxs,
        Some("xs") => |t| t.text_size.xs,
        Some("sm") => |t| t.text_size.sm,
        Some("md") => |t| t.text_size.md,
        Some("lg") => |t| t.text_size.lg,
        Some("xl") => |t| t.text_size.xl,
        _ => {
            return Err(format!(
                "'{path}' is not a font size; use $theme.text_size.<xxs|xs|sm|md|lg|xl>"
            ));
        }
    })
}
/// One value in an attribute: a word (`ghost` statically, `'ghost'` in a `:` attribute),
/// a `$theme` path, or in a `:` attribute a registered name such as `my_icon`.
#[derive(Clone, Copy)]
pub(super) enum Leaf<'a> {
    Word(&'a str),
    Theme(&'a str),
    Name(&'a str),
    /// A Rust numeric literal such as `4`, `-4_i8` or `8.0`.
    Number(&'a str),
}
/// The error for a registered name where only constants are allowed.
pub(super) fn not_a_name(name: &str) -> String {
    format!("'{name}' is a name; expected a quoted value like '{name}' or a $theme path")
}
pub(super) type LeafFn<'f, T> = &'f dyn Fn(Leaf) -> Result<T, String>;
pub(super) fn words<T: Copy>(
    name: &str,
    options: &[(&str, T)],
) -> impl Fn(Leaf) -> Result<T, String> {
    let message = format!(
        "'{name}' must be one of {}",
        options
            .iter()
            .map(|(w, _)| *w)
            .collect::<Vec<_>>()
            .join(", ")
    );
    let options = options.to_vec();
    move |leaf| match leaf {
        Leaf::Word(w) => options
            .iter()
            .find(|(o, _)| *o == w)
            .map(|(_, v)| *v)
            .ok_or_else(|| message.clone()),
        Leaf::Theme(_) | Leaf::Number(_) => Err(message.clone()),
        Leaf::Name(n) => Err(not_a_name(n)),
    }
}
pub(super) const TEXT_VARIANTS: &[(&str, TextVariant)] = &[
    ("body", TextVariant::Body),
    ("heading", TextVariant::Heading),
];
pub(super) const TEXT_SIZES: &[(&str, TextSize)] = &[
    ("xxs", TextSize::Xxs),
    ("xs", TextSize::Xs),
    ("sm", TextSize::Sm),
    ("md", TextSize::Md),
    ("lg", TextSize::Lg),
    ("xl", TextSize::Xl),
];
pub(super) const BUTTON_SIZES: &[(&str, ButtonSize)] = &[
    ("xs", ButtonSize::Xs),
    ("sm", ButtonSize::Sm),
    ("md", ButtonSize::Md),
    ("lg", ButtonSize::Lg),
];
pub(super) const AVATAR_SIZES: &[(&str, AvatarSize)] = &[
    ("sm", AvatarSize::Sm),
    ("md", AvatarSize::Md),
    ("lg", AvatarSize::Lg),
];
pub(super) const LINK_VARIANTS: &[(&str, LinkVariant)] = &[
    ("text", LinkVariant::Text),
    ("subtle", LinkVariant::Subtle),
    ("solid", LinkVariant::Button(ButtonVariant::Solid)),
    ("surface", LinkVariant::Button(ButtonVariant::Surface)),
    ("outline", LinkVariant::Button(ButtonVariant::Outline)),
    ("ghost", LinkVariant::Button(ButtonVariant::Ghost)),
];
pub(super) const LINK_OPENS: &[(&str, LinkOpen)] = &[
    ("same_tab", LinkOpen::SameTab),
    ("new_tab", LinkOpen::NewTab),
    ("none", LinkOpen::None),
];
pub(super) const BUTTON_VARIANTS: &[(&str, ButtonVariant)] = &[
    ("solid", ButtonVariant::Solid),
    ("surface", ButtonVariant::Surface),
    ("outline", ButtonVariant::Outline),
    ("ghost", ButtonVariant::Ghost),
];
pub(super) const BADGE_VARIANTS: &[(&str, crate::theme::BadgeVariant)] = &[
    ("solid", crate::theme::BadgeVariant::Solid),
    ("surface", crate::theme::BadgeVariant::Surface),
    ("outline", crate::theme::BadgeVariant::Outline),
];
pub(super) const CURRENT_KINDS: &[(&str, crate::components::navigation::Current)] = &[
    ("page", crate::components::navigation::Current::Page),
    ("location", crate::components::navigation::Current::Location),
    ("step", crate::components::navigation::Current::Step),
];
pub(super) const SPINNER_SIDES: &[(&str, crate::components::Side)] = &[
    ("start", crate::components::Side::Start),
    ("end", crate::components::Side::End),
];
pub(super) fn color(leaf: Leaf) -> Result<ThemeColor, String> {
    match leaf {
        Leaf::Theme(path) => theme_color(path),
        Leaf::Word(w) | Leaf::Number(w) => Err(format!(
            "'{w}' is not a color; use a theme path such as $theme.colors.gray.l6"
        )),
        Leaf::Name(n) => Err(not_a_name(n)),
    }
}
pub(super) fn color_scale(leaf: Leaf) -> Result<ThemeScale, String> {
    match leaf {
        Leaf::Theme(path) => theme_scale(path),
        Leaf::Word(w) | Leaf::Number(w) => Err(format!(
            "'{w}' is not a color scale; use a theme path such as $theme.colors.red"
        )),
        Leaf::Name(n) => Err(not_a_name(n)),
    }
}
/// Splits the leading value off `s`: `'word'` (where `\'` and `\\` escape a quote and a
/// backslash), a `$theme` path, a number, or a name (`a` or `alias.a`).
pub(super) fn leaf(s: &str) -> Option<(Leaf<'_>, &str)> {
    if let Some(rest) = s.strip_prefix('\'') {
        let mut escaped = false;
        let end = rest.char_indices().find_map(|(i, c)| {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '\'' {
                return Some(i);
            }
            None
        })?;
        Some((Leaf::Word(&rest[..end]), &rest[end + 1..]))
    } else if s.starts_with(|c: char| c.is_ascii_digit() || c == '-') {
        let bytes = s.as_bytes();
        let end = (1..s.len())
            .find(|&i| {
                let c = bytes[i];
                let sign_after_exponent =
                    matches!(c, b'+' | b'-') && matches!(bytes[i - 1], b'e' | b'E');
                !(c.is_ascii_alphanumeric() || c == b'_' || c == b'.' || sign_after_exponent)
            })
            .unwrap_or(s.len());
        Some((Leaf::Number(&s[..end]), &s[end..]))
    } else if let Some(path) = s.strip_prefix('$') {
        let end = path
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.'))
            .map_or(s.len(), |i| i + 1);
        Some((Leaf::Theme(&s[..end]), &s[end..]))
    } else if s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') {
        // `Type::Variant` is one name, as in Rust.
        let mut end = 0;
        while let Some(c) = s[end..].chars().next() {
            if c.is_ascii_alphanumeric() || c == '_' || c == '.' {
                end += 1;
            } else if s[end..].starts_with("::") {
                end += 2;
            } else {
                break;
            }
        }
        // A call, `name.unwrap_or(...)`, is part of the name.
        if s[end..].starts_with('(') {
            end = super::expr::find_top(&s[end + 1..], ")").map_or(s.len(), |i| end + i + 2);
        }
        Some((Leaf::Name(&s[..end]), &s[end..]))
    } else {
        None
    }
}
/// Undoes `\'` and `\\` in a quoted value.
pub(super) fn unescape(quoted: &str) -> String {
    let mut out = String::with_capacity(quoted.len());
    let mut chars = quoted.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.extend(chars.next()),
            c => out.push(c),
        }
    }
    out
}
