use super::{
    Error, Value, ValueKind,
    parser::{Element, PropType},
    runtime::{Action, Binding, List, Validator},
    source::Bundle,
    style::{self, StyleNames, Ty},
    widget::Widget,
};
use crate::theme::{
    self, ButtonSize, ButtonVariant, SetColor, TextEditSize, TextEditVariant, Theme,
};
use crate::{
    components::{drawer::Side, field::FieldDirection, select::SelectSize, text_edit::InputType},
    font::weight::FontWeight,
};
use egui::Color32;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// A text `size`: a theme text size, or `heading` (the heading preset: large and bold).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum TextSize {
    Xxs,
    Xs,
    Sm,
    Md,
    Lg,
    Xl,
    Heading,
}
const FONT_WEIGHTS: &[(&str, FontWeight)] = &[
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

/// A resolved name: a root registration, or a registration of the list of the loop
/// at `depth` in the enclosing loops (0 is the outermost).
#[derive(Clone, Copy)]
pub(super) enum Ref {
    Root(usize),
    Row {
        depth: usize,
        index: usize,
    },
    /// The built-in `$close` handler, which closes the enclosing dialog or drawer. It is
    /// only ever a handler, never a value.
    Close,
    /// The built-in `$submit` or `$reset` handler, for the enclosing form or
    /// `$submit.<id>`'s. `depth` is the loop row the form is drawn in (`None` outside
    /// loops), `key` its node key's hash; like `$close`, only ever a handler.
    Form {
        reset: bool,
        depth: Option<usize>,
        key: egui::Id,
    },
}
#[derive(Clone)]
pub(super) enum BoolExpr {
    Literal(bool),
    Binding(Ref, bool),
    /// `$contains_pointer.<id>` or `$contains_focus.<id>`: whether the pointer is over the
    /// element's area, or keyboard focus is on a control inside it, as of the last frame.
    /// `depth` is the loop row the element is drawn in (`None` outside loops), `key` its
    /// node key; the bool negates.
    Contains {
        focus: bool,
        depth: Option<usize>,
        key: String,
        negate: bool,
    },
    /// `a || b`, and `a && b`, which binds tighter.
    Any(Vec<BoolExpr>),
    All(Vec<BoolExpr>),
}
/// An attribute value: a constant, or `cond ? then : otherwise` from a `:` attribute.
#[derive(Clone)]
pub(super) enum Expr<T> {
    Const(T),
    If(BoolExpr, T, Box<Expr<T>>),
}
impl<T> Expr<T> {
    fn map<U>(self, f: &impl Fn(T) -> U) -> Expr<U> {
        match self {
            Self::Const(v) => Expr::Const(f(v)),
            Self::If(c, then, otherwise) => Expr::If(c, f(then), Box::new(otherwise.map(f))),
        }
    }
}
/// The value of a required attribute, compiled with the optional path's types.
fn required<T>(expr: Expr<Option<T>>) -> Expr<T> {
    expr.map(&|v| v.expect("required attributes reject none"))
}
/// One value of a numeric attribute: a literal, or a binding of the attribute's type.
/// `None` is `none`, which only optional attributes accept.
#[derive(Clone, Copy)]
pub(super) enum Num<T> {
    Lit(T),
    Bind(Ref),
    None,
}
/// The Rust type of an egui field a numeric attribute sets. Literals and bindings must
/// have exactly this type, as in Rust: `i8` fields take `5` or `5_i8`, `f32` fields `8.0`.
pub(super) trait Numeric: Copy + 'static {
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
const SUFFIXES: &[&str] = &[
    "i128", "isize", "u128", "usize", "i16", "i32", "i64", "u16", "u32", "u64", "f32", "f64", "i8",
    "u8",
];
/// Parses a Rust decimal literal such as `5`, `-4_i8`, `1_000` or `8.0_f32` as `T`.
fn number_literal<T: Numeric>(raw: &str) -> Result<T, String> {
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
/// An `f32` attribute that egui restricts further, such as a nonnegative width. Literals
/// are checked when loading; a binding outside `min..=max` is clamped when drawing and
/// reported at `line`/`column`.
/// A child Ui: `egui::Layout`'s fields, `Ui` sizing (applied as `Ui::set_*`), spacing and state.
pub(super) struct LayoutNode {
    /// `main_dir`, `main_align` and `cross_align`; the bools below are evaluated each pass.
    pub layout: egui::Layout,
    pub main_wrap: BoolExpr,
    pub main_justify: BoolExpr,
    pub cross_justify: BoolExpr,
    pub width: Option<Float>,
    pub min_width: Option<Float>,
    /// Caps the layout's width; the parent's `cross_align` places the narrower box.
    pub max_width: Option<Float>,
    pub height: Option<Float>,
    pub min_height: Option<Float>,
    pub max_height: Option<Float>,
    pub take_available_width: BoolExpr,
    pub take_available_height: BoolExpr,
    pub item_spacing_x: Option<Float>,
    pub item_spacing_y: Option<Float>,
    pub disabled: BoolExpr,
    pub opacity: Option<Float>,
    pub children: Vec<Node>,
}
pub(super) struct Float {
    pub expr: Expr<Num<f32>>,
    pub attr: String,
    pub min: f32,
    pub max: f32,
    pub file: Rc<str>,
    pub line: usize,
    pub column: usize,
}
/// Text with `{{ }}` interpolation, or `cond ? 'text' : 'text'` from a `:` attribute.
pub(super) type TextExpr = Expr<Vec<TextPart>>;
/// The text of an optional attribute: `None` is `none`, and a lone binding of an `Option`
/// type holding no value also leaves the attribute unset.
pub(super) type OptText = Expr<Option<Vec<TextPart>>>;
/// An optional icon attribute: `None` is `none`; the binding may be an `Option` too.
pub(super) type OptIcon = Expr<Option<Ref>>;
/// A `$theme.colors.<scale>.<level>` or `$theme.colors.<bg|fg>.<tone>` color, looked up
/// in the theme being drawn with. Paths mirror the Rust `Theme` fields; nothing is reflected.
#[derive(Clone, Copy)]
pub(super) enum ThemeColor {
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
pub(super) struct ThemeScale(pub fn(&Theme) -> &theme::Color);
const SCALES: &str = "primary, gray, red, green, blue, yellow, orange";
fn scale(name: &str) -> Option<fn(&Theme) -> &theme::Color> {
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
fn level(name: &str) -> Option<fn(&theme::Color) -> Color32> {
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
fn set(name: &str) -> Option<fn(&Theme) -> &SetColor> {
    Some(match name {
        "bg" => |t| &t.colors.bg,
        "fg" => |t| &t.colors.fg,
        _ => return None,
    })
}
fn tone(name: &str) -> Option<fn(&SetColor) -> Color32> {
    Some(match name {
        "base" => |c| c.base,
        "subtle" => |c| c.subtle,
        "accent" => |c| c.accent,
        _ => return None,
    })
}
/// The part of a theme path after `$theme.colors.`, split at dots.
fn theme_path(path: &str) -> Result<Vec<&str>, String> {
    let rest = path.strip_prefix("$theme.colors.").ok_or_else(|| {
        format!("unknown theme value '{path}'; only $theme.colors.… is available")
    })?;
    Ok(rest.split('.').collect())
}
fn theme_color(path: &str) -> Result<ThemeColor, String> {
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
fn theme_scale(path: &str) -> Result<ThemeScale, String> {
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
/// One value in an attribute: a word (`ghost` statically, `'ghost'` in a `:` attribute),
/// a `$theme` path, or in a `:` attribute a registered name such as `my_icon`.
#[derive(Clone, Copy)]
enum Leaf<'a> {
    Word(&'a str),
    Theme(&'a str),
    Name(&'a str),
    /// A Rust numeric literal such as `4`, `-4_i8` or `8.0`.
    Number(&'a str),
}
/// The error for a registered name where only constants are allowed.
fn not_a_name(name: &str) -> String {
    format!("'{name}' is a name; expected a quoted value like '{name}' or a $theme path")
}
type LeafFn<'f, T> = &'f dyn Fn(Leaf) -> Result<T, String>;
fn words<T: Copy>(name: &str, options: &[(&str, T)]) -> impl Fn(Leaf) -> Result<T, String> {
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
const BUTTON_SIZES: &[(&str, ButtonSize)] = &[
    ("xs", ButtonSize::Xs),
    ("sm", ButtonSize::Sm),
    ("md", ButtonSize::Md),
    ("lg", ButtonSize::Lg),
];
const BUTTON_VARIANTS: &[(&str, ButtonVariant)] = &[
    ("solid", ButtonVariant::Solid),
    ("surface", ButtonVariant::Surface),
    ("outline", ButtonVariant::Outline),
    ("ghost", ButtonVariant::Ghost),
];
fn color(leaf: Leaf) -> Result<ThemeColor, String> {
    match leaf {
        Leaf::Theme(path) => theme_color(path),
        Leaf::Word(w) | Leaf::Number(w) => Err(format!(
            "'{w}' is not a color; use a theme path such as $theme.colors.gray.l6"
        )),
        Leaf::Name(n) => Err(not_a_name(n)),
    }
}
fn color_scale(leaf: Leaf) -> Result<ThemeScale, String> {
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
fn leaf(s: &str) -> Option<(Leaf<'_>, &str)> {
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
        let end = s
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.'))
            .unwrap_or(s.len());
        Some((Leaf::Name(&s[..end]), &s[end..]))
    } else {
        None
    }
}
/// Undoes `\'` and `\\` in a quoted value.
fn unescape(quoted: &str) -> String {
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
#[derive(Clone)]
pub(super) enum TextPart {
    Literal(String),
    Binding(Ref),
}
pub(super) struct Node {
    pub key: String,
    pub explicit_id: Option<String>,
    /// `visible`/`:visible`: when false the element keeps its space but is not drawn and
    /// does not respond, like egui's `Ui::set_invisible`.
    pub visible: Option<BoolExpr>,
    /// The `Style` field attributes of a built-in tag (see [`style`]), applied over its
    /// preset; empty for everything else.
    pub style: StyleSets,
    pub kind: Kind,
}
/// A `Style` field attribute's value, by the field's [`Ty`].
pub(super) enum StyleExpr {
    Length(Float),
    U8(Expr<Num<u8>>),
    I8(Expr<Num<i8>>),
    Color(Expr<ThemeColor>),
    Align(Expr<egui::Align>),
}
/// Written `Style` fields: the field's index in its tag's schema, in application order.
pub(super) type StyleSets = Vec<(usize, StyleExpr)>;
pub(super) enum Kind {
    /// A conditional chain: draws the first branch whose condition holds (`None` is e-else).
    If {
        branches: Vec<(Option<BoolExpr>, Node)>,
    },
    /// Children drawn directly into the parent Ui, without a layout of their own: a
    /// `<template>`, or a `<slot>` with what fills it.
    Fragment {
        children: Vec<Node>,
    },
    /// Repeats `body` once per list row; `line`/`column` locate the e-for attribute.
    For {
        /// A root list, or a child list (`Row::index`) of the row at `Row::depth`.
        list: Ref,
        body: Box<Node>,
        file: Rc<str>,
        line: usize,
        column: usize,
    },
    Layout(Box<LayoutNode>),
    /// An `egui::Frame` around children, which keep the parent's layout. Its fields are
    /// the node's style, over `Frame::new()`: no margin, fill, stroke or rounding.
    Frame {
        children: Vec<Node>,
    },
    /// A themed frame around children stacked top-down, like the Rust `card` component.
    Card {
        size: Expr<theme::CardSize>,
        children: Vec<Node>,
    },
    /// A scrolled viewport around children, like the Rust `scroll_area` component.
    ScrollArea {
        /// `Style::new_with_frame` rather than `Style::new`.
        with_frame: bool,
        /// `vertical`, `horizontal` or `both`.
        scroll_axes: &'static str,
        max_height: Option<Float>,
        min_height: Option<Float>,
        auto_shrink: [BoolExpr; 2],
        children: Vec<Node>,
    },
    /// A line across the parent's main axis, like the Rust `separator` component.
    Separator {
        ratio: Option<Float>,
    },
    Text {
        text: Vec<TextPart>,
        style: TextStyle,
        /// `None` keeps the default: selectable unless an event makes the text clickable.
        selectable: Option<BoolExpr>,
        /// Handlers for egui's `clicked()` and `double_clicked()`; either makes the text
        /// clickable and not selectable.
        click: Option<Ref>,
        double_click: Option<Ref>,
    },
    Button {
        text: Vec<TextPart>,
        size: Expr<ButtonSize>,
        variant: Expr<ButtonVariant>,
        color: Option<Expr<ThemeScale>>,
        /// Registered icon bindings, picked per pass like any `:` value.
        icon_left: Option<OptIcon>,
        icon_right: Option<OptIcon>,
        width: Option<Float>,
        disabled: BoolExpr,
        loading: BoolExpr,
        aria_label: Option<OptText>,
        tooltip: Option<OptText>,
        click: Option<Ref>,
    },
    /// An icon-only button, like the Rust `icon_button` component; `aria_label` names it.
    IconButton {
        icon: Expr<Ref>,
        size: Expr<ButtonSize>,
        variant: Expr<ButtonVariant>,
        color: Option<Expr<ThemeScale>>,
        aria_label: TextExpr,
        tooltip: Option<OptText>,
        click: Option<Ref>,
    },
    /// A themed image, like the Rust `icon` component: decorative unless `aria_label` names it.
    Icon {
        icon: Expr<Ref>,
        box_size: Option<Float>,
        icon_size: Option<Float>,
        color: Option<Expr<ThemeColor>>,
        aria_label: Option<OptText>,
    },
    /// A progress bar, like the Rust `progress` component; no `value` is indeterminate.
    Progress {
        value: Option<Float>,
        width: Option<Float>,
        height: Option<Float>,
        aria_label: Option<OptText>,
    },
    /// A single-select group, like the Rust `segmented_control` component. Each
    /// `<choice>` is a value written to the String model and its label.
    SegmentedControl {
        model: Ref,
        /// `Choice` nodes, possibly inside loops, conditionals and templates.
        choices: Vec<Node>,
        disabled: BoolExpr,
        /// Where the element is written, for duplicate values found when drawing.
        file: Rc<str>,
        line: usize,
        column: usize,
    },
    /// One option of a segmented_control or select: the String the model takes, and the
    /// label. Only drawn by its container.
    Choice {
        value: TextExpr,
        label: Vec<TextPart>,
    },
    /// A dropdown, like the Rust `select` component, writing the chosen choice's value to
    /// a String or `Option<String>` model.
    Select {
        model: Ref,
        choices: Vec<Node>,
        size: Expr<SelectSize>,
        color: Option<Expr<ThemeScale>>,
        width: Option<Float>,
        popup_max_height: Option<Float>,
        placeholder: Option<OptText>,
        disabled: BoolExpr,
        is_invalid: BoolExpr,
        aria_label: Option<OptText>,
        file: Rc<str>,
        line: usize,
        column: usize,
    },
    /// A slider, like the Rust `slider` component, writing an f32 model within
    /// `min..=max`.
    Slider {
        model: Ref,
        min: Float,
        max: Float,
        step: Option<Float>,
        width: Option<Float>,
        disabled: BoolExpr,
        aria_label: Option<OptText>,
        /// Where the element is written, for a bound range that is empty.
        file: Rc<str>,
        line: usize,
        column: usize,
    },
    TextEdit {
        model: Ref,
        size: Expr<TextEditSize>,
        variant: Expr<TextEditVariant>,
        color: Option<Expr<ThemeScale>>,
        width: Option<Float>,
        placeholder: Option<OptText>,
        disabled: BoolExpr,
        read_only: BoolExpr,
        is_invalid: BoolExpr,
        input_type: Expr<InputType>,
        password_toggle_aria_label: Option<OptText>,
        aria_label: Option<OptText>,
        /// `Some` draws `render_multiline` with these rows. Boxed: most inputs are
        /// single-line, and it would make this the largest `Kind` by far.
        multiline: Option<Box<Multiline>>,
        autofocus: bool,
        /// Handlers for losing focus by Enter, by Escape, and otherwise.
        submit: Option<Ref>,
        cancel: Option<Ref>,
        blur: Option<Ref>,
    },
    /// A form, like the Rust `Form` with borrowed data: the state is the draft, and its
    /// fields validate with registered validators. `key` is the node key's hash, which
    /// `$submit.<id>` also computes.
    Form {
        key: egui::Id,
        submit_on_enter: BoolExpr,
        submit: Option<Ref>,
        reset: Option<Ref>,
        children: Vec<Node>,
    },
    /// A label and one control, like the Rust `field` component: the label names the
    /// control for screen readers, and clicking it focuses or toggles the control.
    /// Inside a form, `validate` names its validator.
    Field {
        validate: Option<Ref>,
        label: OptText,
        direction: Expr<FieldDirection>,
        label_width: Option<Float>,
        label_style: TextStyle,
        control: Box<Node>,
    },
    /// A dialog or drawer: drawn over the screen, taking no space in its parent.
    Modal(Box<ModalNode>),
    Switch {
        model: Ref,
        size: Expr<&'static str>,
        color: Option<Expr<ThemeScale>>,
        disabled: BoolExpr,
        aria_label: Option<OptText>,
    },
    /// A Rust widget (`<x-name>`, or `<x-alias.name>` for a row widget): the application's
    /// egui code, given its props and slots and wrapped in `disabled` and `tooltip`.
    Widget {
        widget: Ref,
        /// The tag as written, for panic messages from `Cx`.
        tag: String,
        /// Each declared prop, in declaration order; `None` is an unset optional prop.
        props: Vec<Option<WidgetProp>>,
        /// Filled slots and their content, compiled in the caller's frame.
        slots: Vec<(String, Vec<Node>)>,
        disabled: BoolExpr,
        tooltip: Option<OptText>,
        click: Option<Ref>,
        double_click: Option<Ref>,
        secondary_click: Option<Ref>,
    },
    Checkbox {
        model: Ref,
        label: Vec<TextPart>,
        /// `label_style.*`, over the size preset's label style.
        label_style: TextStyle,
        size: Expr<&'static str>,
        color: Option<Expr<ThemeScale>>,
        disabled: BoolExpr,
        indeterminate: BoolExpr,
        aria_label: Option<OptText>,
    },
}
/// Text styling: `<text>`'s attributes, and the same attributes under a prefix such as
/// `label_style.` for a component's nested `text::Style`. Each applies over a base style;
/// unwritten ones keep it.
pub(super) struct ModalNode {
    /// The bool that opens it; any close request writes false.
    pub model: Ref,
    pub kind: ModalKind,
    /// Draws `modal::render_header`, which also names the modal.
    pub title: Option<OptText>,
    pub close_aria_label: Option<OptText>,
    pub aria_label: Option<OptText>,
    pub close_on_escape: BoolExpr,
    pub close_on_backdrop: BoolExpr,
    pub backdrop_color: Option<Expr<ThemeColor>>,
    /// The `#header` slot, drawn when there is no title.
    pub header: Vec<Node>,
    pub body: Vec<Node>,
    pub footer: Vec<Node>,
}
pub(super) enum ModalKind {
    /// `None` keeps the style's size; a `none` value is 0.0, sized by content.
    Dialog {
        width: Option<Float>,
        height: Option<Float>,
    },
    Drawer {
        side: Expr<Side>,
        width: Option<Float>,
        animation_duration: Option<Float>,
    },
}
pub(super) struct TextStyle {
    /// `heading` also sets the heading preset's weight, which `font_weight` overrides.
    pub size: Option<Expr<TextSize>>,
    pub font_weight: Option<Expr<FontWeight>>,
    pub color: Option<Expr<ThemeColor>>,
    pub underline: BoolExpr,
    pub strikethrough: BoolExpr,
    pub truncate: BoolExpr,
    /// A family registered with `FontManager`; an unknown one draws in the default family.
    pub font_family: Option<OptText>,
}
/// The rows of a multiline text_edit.
pub(super) struct Multiline {
    pub rows: Expr<Num<u8>>,
    /// `None` keeps the Style's default; `Num::None` lets it grow without a limit.
    pub max_rows: Option<Expr<Num<u8>>>,
}
/// A Rust widget prop's value, by its declared type.
pub(super) enum WidgetProp {
    Text(OptText),
    Bool(BoolExpr),
    I8(Expr<Num<i8>>),
    U8(Expr<Num<u8>>),
    I32(Expr<Num<i32>>),
    I64(Expr<Num<i64>>),
    F32(Expr<Num<f32>>),
    Icon(OptIcon),
}
/// What templates may write on a registered widget's tag.
#[derive(Clone)]
struct WidgetNames {
    index: usize,
    /// Declared props: name, type and whether it is an `Option`.
    props: Vec<(String, ValueKind, bool)>,
    slots: Vec<String>,
}
/// Attributes every widget tag takes, which its props cannot be named.
const WIDGET_ATTRS: &[&str] = &["id", "visible", "disabled", "tooltip"];
fn widget_names<S>(
    widgets: &[Widget<S>],
    scope: &str,
) -> Result<HashMap<String, WidgetNames>, String> {
    let mut result = HashMap::new();
    for (index, widget) in widgets.iter().enumerate() {
        if !identifier(&widget.name) {
            return Err(format!(
                "invalid widget name '{}'{scope}{}",
                widget.name,
                reserved_hint(&widget.name)
            ));
        }
        let mut props = vec![];
        for prop in &widget.props {
            if !identifier(&prop.name) || WIDGET_ATTRS.contains(&prop.name.as_str()) {
                return Err(format!(
                    "invalid prop name '{}' on widget '{}'; props are identifiers other than {}{}",
                    prop.name,
                    widget.name,
                    WIDGET_ATTRS.join(", "),
                    reserved_hint(&prop.name)
                ));
            }
            if props.iter().any(|(name, _, _)| *name == prop.name) {
                return Err(format!(
                    "prop '{}' is declared twice on widget '{}'",
                    prop.name, widget.name
                ));
            }
            props.push((prop.name.clone(), prop.kind, prop.optional));
        }
        let mut slots: Vec<String> = vec![];
        for slot in &widget.slots {
            if !identifier(slot) || slots.contains(slot) {
                return Err(format!(
                    "invalid or duplicate slot '{slot}' on widget '{}'",
                    widget.name
                ));
            }
            slots.push(slot.clone());
        }
        let names = WidgetNames {
            index,
            props,
            slots,
        };
        if result.insert(widget.name.clone(), names).is_some() {
            return Err(format!("duplicate widget '{}'{scope}", widget.name));
        }
    }
    Ok(result)
}
/// A registered value: its index, type, whether `.model()` made it writable, and whether
/// it is an `Option`.
type Names = HashMap<String, (usize, ValueKind, bool, bool)>;

struct ListNames {
    index: usize,
    /// `todos`, or `projects.tasks` for a child list, as `Row<...>` and `List<...>` name it.
    path: String,
    bindings: Names,
    actions: HashMap<String, usize>,
    validators: HashMap<String, usize>,
    lists: HashMap<String, ListNames>,
    widgets: HashMap<String, WidgetNames>,
}
impl ListNames {
    fn new<S>(index: usize, list: &List<S>, path: String) -> Result<Self, String> {
        let mut names = Self {
            index,
            path,
            bindings: HashMap::new(),
            actions: HashMap::new(),
            validators: HashMap::new(),
            lists: HashMap::new(),
            widgets: widget_names(&list.widgets, &format!(" in list '{}'", list.name))?,
        };
        for (i, v) in list.validators.iter().enumerate() {
            if !identifier(&v.name) || names.validators.insert(v.name.clone(), i).is_some() {
                return Err(format!(
                    "invalid or duplicate row validator '{}' in list '{}'{}",
                    v.name,
                    list.name,
                    reserved_hint(&v.name)
                ));
            }
        }
        for (i, b) in list.bindings.iter().enumerate() {
            if !identifier(&b.name)
                || names
                    .bindings
                    .insert(b.name.clone(), (i, b.kind, b.set.is_some(), b.optional))
                    .is_some()
            {
                return Err(format!(
                    "invalid or duplicate row binding '{}' in list '{}'{}",
                    b.name,
                    list.name,
                    reserved_hint(&b.name)
                ));
            }
        }
        for (i, a) in list.actions.iter().enumerate() {
            if !identifier(&a.name) || names.actions.insert(a.name.clone(), i).is_some() {
                return Err(format!(
                    "invalid or duplicate row handler '{}' in list '{}'{}",
                    a.name,
                    list.name,
                    reserved_hint(&a.name)
                ));
            }
        }
        names.lists = lists(
            &list.lists,
            &names.bindings,
            &names.actions,
            &format!("{}.", names.path),
        )?;
        Ok(names)
    }
}
/// Lists at one level; their names share a namespace with that level's bindings and handlers.
fn lists<S>(
    lists: &[List<S>],
    bindings: &Names,
    actions: &HashMap<String, usize>,
    prefix: &str,
) -> Result<HashMap<String, ListNames>, String> {
    let mut result = HashMap::new();
    for (index, list) in lists.iter().enumerate() {
        if !identifier(&list.name) {
            return Err(format!(
                "invalid list name '{}'{}",
                list.name,
                reserved_hint(&list.name)
            ));
        }
        if bindings.contains_key(&list.name)
            || actions.contains_key(&list.name)
            || result.contains_key(&list.name)
        {
            return Err(format!(
                "list '{}' collides with another registration",
                list.name
            ));
        }
        let path = format!("{prefix}{}", list.name);
        result.insert(list.name.clone(), ListNames::new(index, list, path)?);
    }
    Ok(result)
}
/// One enclosing loop; scopes form a chain from the outermost loop inwards.
struct Scope<'a> {
    alias: String,
    names: &'a ListNames,
    /// Source offset of the loop's element, which identifies the loop in its file.
    offset: usize,
    /// The frame whose file wrote the loop; only that frame sees the alias.
    frame: usize,
}
/// An element with an explicit id, as `$contains_pointer.<id>` sees it.
struct Target {
    key: String,
    /// A `<form>`, which `$submit.<id>` and `$reset.<id>` may name.
    form: bool,
    /// A template, slot or component without an area of its own.
    fragment: bool,
    /// Offsets of the loops the element is drawn in within its frame, outermost first.
    loops: Vec<usize>,
}
/// A prop's declared type, with list names resolved.
#[derive(Clone, Copy)]
enum PropTy<'r> {
    /// `T`, or `&mut T` when writable.
    Value {
        kind: ValueKind,
        writable: bool,
    },
    /// `Color`: a color scale such as `$theme.colors.red`, as button's `color` takes.
    Scale,
    /// `Color32`: one color such as `$theme.colors.gray.l7`.
    Color,
    Handler,
    Row(&'r ListNames),
    List(&'r ListNames),
}
impl PropTy<'_> {
    fn describe(&self) -> String {
        match self {
            Self::Value { kind, writable } => {
                format!("{}{kind}", if *writable { "&mut " } else { "" })
            }
            Self::Scale => "Color".into(),
            Self::Color => "Color32".into(),
            Self::Handler => "fn()".into(),
            Self::Row(list) => format!("Row<{}>", list.path),
            Self::List(list) => format!("List<{}>", list.path),
        }
    }
}
/// What a prop stands for in one instance. Props are aliases: a name keeps pointing at the
/// caller's binding, so a `&mut` prop writes back and a handler prop runs the caller's.
#[derive(Clone)]
enum PropValue<'r> {
    /// A binding, row binding or prop of the caller.
    Ref(Ref),
    /// A literal number.
    Lit(Value),
    /// Text, possibly interpolating the caller's bindings.
    Text(Vec<TextPart>),
    /// A bool prop: any condition, evaluated where the prop is used.
    Bool(BoolExpr),
    Scale(ThemeScale),
    Color(ThemeColor),
    Handler(Ref),
    Row {
        depth: usize,
        names: &'r ListNames,
    },
    List {
        list: Ref,
        names: &'r ListNames,
    },
}
#[derive(Clone)]
struct PropDecl<'r> {
    name: String,
    ty: PropTy<'r>,
    default: Option<PropValue<'r>>,
}
/// What the compiler knows about one file before drawing anything from it.
struct UnitInfo<'r> {
    /// Imported names, as tags, and the unit each one names.
    tags: HashMap<String, usize>,
    props: Vec<PropDecl<'r>>,
    /// `define Slots`, if written.
    slots: Option<Vec<String>>,
    file: Rc<str>,
}
/// Where an instance is written, for its slots and for error locations.
struct Usage {
    frame: usize,
    offset: usize,
    tag: String,
    /// The instance's structural path in the caller, under which its slot contents are keyed.
    path: String,
}
/// One file being compiled: the root file, or one instance of a component. Names, loop
/// aliases and ids resolve within the frame they are written in.
struct Frame<'r> {
    unit: usize,
    props: HashMap<String, (PropTy<'r>, PropValue<'r>)>,
    /// What the instance's tag holds, by slot name.
    slots: HashMap<String, Vec<Element>>,
    usage: Option<Usage>,
    targets: HashMap<String, Target>,
    ids: HashSet<String>,
    /// Put before the ids written in this frame, so two instances never share one.
    prefix: String,
    /// Scopes on the stack when the frame began; its own loops come after.
    base: usize,
    /// Units being instantiated, outermost first, so recursion is found.
    chain: Vec<usize>,
    /// The explicit id and key the root element takes from the instance's own id.
    root: Option<(String, String)>,
    /// Slots already drawn; each is drawn at most once.
    drawn: HashSet<String>,
}
/// The bool attributes of a built-in tag, which take the bool shorthand (`disabled` for
/// `disabled="true"`); `visible` is shared by every element.
fn bool_attrs(tag: &str) -> &'static [&'static str] {
    match tag {
        "layout" => &[
            "main_wrap",
            "main_justify",
            "cross_justify",
            "take_available_width",
            "take_available_height",
            "disabled",
        ],
        "text" => &["underline", "strikethrough", "truncate", "selectable"],
        "button" => &["disabled", "loading"],
        "text_edit" => &[
            "disabled",
            "read_only",
            "is_invalid",
            "autofocus",
            "multiline",
        ],
        "switch" | "segmented_control" | "slider" => &["disabled"],
        "select" => &["disabled", "is_invalid"],
        "checkbox" => &[
            "disabled",
            "indeterminate",
            "label_style.underline",
            "label_style.strikethrough",
        ],
        "field" => &[
            "label_style.underline",
            "label_style.strikethrough",
            "label_style.truncate",
        ],
        "dialog" | "drawer" => &["close_on_escape", "close_on_backdrop"],
        "form" => &["submit_on_enter"],
        "scroll_area" => &[
            "with_frame",
            "auto_shrink",
            "auto_shrink.x",
            "auto_shrink.y",
        ],
        _ => &[],
    }
}
/// Built-in tags; imported names may not shadow them.
const BUILT_INS: &[&str] = &[
    "layout",
    "frame",
    "template",
    "slot",
    "choice",
    "card",
    "scroll_area",
    "separator",
    "text",
    "button",
    "icon_button",
    "icon",
    "progress",
    "segmented_control",
    "select",
    "slider",
    "text_edit",
    "switch",
    "checkbox",
    "field",
    "form",
    "dialog",
    "drawer",
];
/// Deeper instantiation, or more instances in all, is reported as an error.
const MAX_DEPTH: usize = 32;
const MAX_INSTANCES: usize = 4096;
pub(super) struct Registry {
    bindings: Names,
    actions: HashMap<String, usize>,
    validators: HashMap<String, usize>,
    lists: HashMap<String, ListNames>,
    widgets: HashMap<String, WidgetNames>,
}
impl Registry {
    pub fn new<S>(
        bindings: &[Binding<S>],
        actions: &[Action<S>],
        validators: &[Validator<S>],
        lists: &[List<S>],
        widgets: &[Widget<S>],
    ) -> Result<Self, String> {
        let mut result = Self {
            bindings: HashMap::new(),
            actions: HashMap::new(),
            validators: HashMap::new(),
            lists: HashMap::new(),
            widgets: widget_names(widgets, "")?,
        };
        for (i, b) in bindings.iter().enumerate() {
            if !identifier(&b.name) {
                return Err(format!(
                    "invalid binding name '{}'{}",
                    b.name,
                    reserved_hint(&b.name)
                ));
            }
            if result
                .bindings
                .insert(b.name.clone(), (i, b.kind, b.set.is_some(), b.optional))
                .is_some()
            {
                return Err(format!("duplicate binding '{}'", b.name));
            }
        }
        for (i, a) in actions.iter().enumerate() {
            if !identifier(&a.name) {
                return Err(format!(
                    "invalid handler name '{}'{}",
                    a.name,
                    reserved_hint(&a.name)
                ));
            }
            if result.actions.insert(a.name.clone(), i).is_some() {
                return Err(format!("duplicate handler '{}'", a.name));
            }
        }
        // Validators have their own namespace: only `validate` names them.
        for (i, v) in validators.iter().enumerate() {
            if !identifier(&v.name) {
                return Err(format!(
                    "invalid validator name '{}'{}",
                    v.name,
                    reserved_hint(&v.name)
                ));
            }
            if result.validators.insert(v.name.clone(), i).is_some() {
                return Err(format!("duplicate validator '{}'", v.name));
            }
        }
        result.lists = self::lists(lists, &result.bindings, &result.actions, "")?;
        Ok(result)
    }
    pub fn compile(&self, bundle: &Bundle) -> Result<Node, Error> {
        let mut units = vec![];
        for (i, unit) in bundle.units.iter().enumerate() {
            units.push(self.unit_info(bundle, i, unit)?);
        }
        let mut compiler = Compiler {
            registry: self,
            bundle,
            units,
            frames: vec![],
            frame: 0,
            scopes: vec![],
            instances: 0,
            used: HashSet::new(),
            choices: None,
            modals: 0,
            form: None,
            checking_unused: false,
        };
        let root = bundle.units[0].doc.root.clone();
        compiler.push_frame(
            0,
            HashMap::new(),
            HashMap::new(),
            None,
            String::new(),
            vec![0],
            None,
        );
        let node = compiler.root(root)?;
        compiler.frames.pop();
        // Check components that are imported but never drawn, as if drawn once with
        // placeholder props, so their mistakes surface before they are used.
        for unit in 1..bundle.units.len() {
            if !compiler.used.contains(&unit) {
                compiler.check_unused(unit)?;
            }
        }
        Ok(node)
    }
    fn unit_info<'r>(
        &'r self,
        bundle: &Bundle,
        index: usize,
        unit: &super::source::Unit,
    ) -> Result<UnitInfo<'r>, Error> {
        let at =
            |offset: usize, message: String| Error::at(&unit.name, &unit.text, offset, message);
        let mut tags = HashMap::new();
        for (import, &target) in unit.doc.imports.iter().zip(&unit.imports) {
            if import.name.starts_with("x-") {
                return Err(at(
                    import.offset,
                    format!(
                        "'{}' starts with x-, which marks Rust widgets; import the file under another name",
                        import.name
                    ),
                ));
            }
            if BUILT_INS.contains(&import.name.as_str()) {
                return Err(at(
                    import.offset,
                    format!(
                        "'{}' is a built-in tag; import the file under another name",
                        import.name
                    ),
                ));
            }
            tags.insert(import.name.clone(), target);
        }
        if index == 0 {
            if let Some((_, offset)) = &unit.doc.props {
                return Err(at(*offset, "the root file is drawn by View::show, which passes no props; define Props belongs in imported files".into()));
            }
            if let Some((_, offset)) = &unit.doc.slots {
                return Err(at(*offset, "the root file is drawn by View::show, which fills no slots; define Slots belongs in imported files".into()));
            }
        }
        let mut props: Vec<PropDecl> = vec![];
        for prop in unit.doc.props.iter().flat_map(|(props, _)| props) {
            if !identifier(&prop.name) {
                return Err(at(
                    prop.offset,
                    format!(
                        "invalid prop name '{}'{}",
                        prop.name,
                        reserved_hint(&prop.name)
                    ),
                ));
            }
            if props.iter().any(|p| p.name == prop.name) {
                return Err(at(
                    prop.offset,
                    format!("prop '{}' is defined twice", prop.name),
                ));
            }
            let ty = self.prop_type(&prop.ty).map_err(|m| at(prop.offset, m))?;
            let default = match &prop.default {
                None => None,
                Some((raw, offset)) => Some(default_value(ty, raw).map_err(|m| at(*offset, m))?),
            };
            props.push(PropDecl {
                name: prop.name.clone(),
                ty,
                default,
            });
        }
        let mut slots: Option<Vec<String>> = None;
        if let Some((declared, _)) = &unit.doc.slots {
            let mut names: Vec<String> = vec![];
            for slot in declared {
                if names.contains(&slot.name) {
                    return Err(at(
                        slot.offset,
                        format!("slot '{}' is defined twice", slot.name),
                    ));
                }
                names.push(slot.name.clone());
            }
            slots = Some(names);
        }
        let _ = bundle;
        Ok(UnitInfo {
            tags,
            props,
            slots,
            file: unit.name.as_str().into(),
        })
    }
    fn prop_type(&self, ty: &PropType) -> Result<PropTy<'_>, String> {
        let list = |path: &str| -> Result<&ListNames, String> {
            let mut parts = path.split('.');
            let first = parts.next().unwrap_or_default();
            let mut found = self
                .lists
                .get(first)
                .ok_or_else(|| format!("unknown list '{first}'"))?;
            for part in parts {
                found = found
                    .lists
                    .get(part)
                    .ok_or_else(|| format!("unknown row list '{part}' in '{path}'"))?;
            }
            Ok(found)
        };
        let kind = |name: &str| -> Result<PropTy, String> {
            Ok(match name {
                "String" => PropTy::Value {
                    kind: ValueKind::String,
                    writable: false,
                },
                "bool" => PropTy::Value {
                    kind: ValueKind::Bool,
                    writable: false,
                },
                "i8" => PropTy::Value {
                    kind: ValueKind::I8,
                    writable: false,
                },
                "u8" => PropTy::Value {
                    kind: ValueKind::U8,
                    writable: false,
                },
                "i32" => PropTy::Value {
                    kind: ValueKind::I32,
                    writable: false,
                },
                "i64" => PropTy::Value {
                    kind: ValueKind::I64,
                    writable: false,
                },
                "f32" => PropTy::Value {
                    kind: ValueKind::F32,
                    writable: false,
                },
                "icon" => PropTy::Value {
                    kind: ValueKind::Icon,
                    writable: false,
                },
                "Color" => PropTy::Scale,
                "Color32" => PropTy::Color,
                _ => {
                    return Err(format!(
                        "unknown type '{name}'; props take String, bool, i8, u8, i32, i64, f32, icon, Color, Color32, &mut T, fn(), Row<list> or List<list>"
                    ));
                }
            })
        };
        Ok(match ty {
            PropType::Plain(name) => kind(name)?,
            PropType::Mut(name) => match kind(name)? {
                PropTy::Value { kind, .. } if kind != ValueKind::Icon => PropTy::Value {
                    kind,
                    writable: true,
                },
                _ => {
                    return Err(format!(
                        "'&mut {name}' is not writable; &mut takes String, bool or a number"
                    ));
                }
            },
            PropType::Fn => PropTy::Handler,
            PropType::Row(path) => PropTy::Row(list(path)?),
            PropType::List(path) => PropTy::List(list(path)?),
        })
    }
}
const CONDITIONS: [&str; 3] = ["e-if", "e-else-if", "e-else"];
fn chain((condition, node): (Option<BoolExpr>, Node)) -> Node {
    Node {
        key: node.key.clone(),
        explicit_id: None,
        visible: None,
        style: vec![],
        kind: Kind::If {
            branches: vec![(condition, node)],
        },
    }
}
/// A registered or template name. `true`, `false` and `none` are reserved for literals.
fn identifier(s: &str) -> bool {
    let mut chars = s.chars();
    !RESERVED.contains(&s)
        && chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}
const RESERVED: &[&str] = &["true", "false", "none"];
/// Why `name` failed [`identifier`], when it is a reserved word.
fn reserved_hint(name: &str) -> &'static str {
    if RESERVED.contains(&name) {
        "; true, false and none are reserved for literals"
    } else {
        ""
    }
}
/// A prop default: a literal of the prop's type.
fn default_value<'r>(ty: PropTy<'r>, raw: &str) -> Result<PropValue<'r>, String> {
    let quoted = raw.len() >= 2
        && (raw.starts_with('"') && raw.ends_with('"')
            || raw.starts_with('\'') && raw.ends_with('\''));
    match ty {
        PropTy::Value {
            kind: ValueKind::String,
            writable: false,
        } if quoted => Ok(PropValue::Text(vec![TextPart::Literal(
            raw[1..raw.len() - 1].to_owned(),
        )])),
        PropTy::Value {
            kind: ValueKind::String,
            writable: false,
        } => Err(format!("'{raw}' is not a String; quote it: \"{raw}\"")),
        PropTy::Value {
            kind: ValueKind::Bool,
            writable: false,
        } => match raw {
            "true" => Ok(PropValue::Bool(BoolExpr::Literal(true))),
            "false" => Ok(PropValue::Bool(BoolExpr::Literal(false))),
            _ => Err(format!("'{raw}' is not a bool; write true or false")),
        },
        PropTy::Value {
            kind,
            writable: false,
        } if kind != ValueKind::Icon => number_value(kind, raw).map(PropValue::Lit),
        PropTy::Scale => theme_scale(raw).map(PropValue::Scale),
        PropTy::Color => theme_color(raw).map(PropValue::Color),
        ty => Err(format!(
            "a {} prop takes no default; the caller always passes it",
            ty.describe()
        )),
    }
}
/// A Rust numeric literal of type `kind`.
fn number_value(kind: ValueKind, raw: &str) -> Result<Value, String> {
    Ok(match kind {
        ValueKind::I8 => number_literal::<i8>(raw)?.into_value(),
        ValueKind::U8 => number_literal::<u8>(raw)?.into_value(),
        ValueKind::I32 => number_literal::<i32>(raw)?.into_value(),
        ValueKind::I64 => number_literal::<i64>(raw)?.into_value(),
        ValueKind::F32 => number_literal::<f32>(raw)?.into_value(),
        _ => return Err(format!("'{raw}' is not a {kind}")),
    })
}
/// `!expr`, pushing the negation down to the terms.
fn negate(expr: BoolExpr) -> BoolExpr {
    match expr {
        BoolExpr::Literal(b) => BoolExpr::Literal(!b),
        BoolExpr::Binding(r, n) => BoolExpr::Binding(r, !n),
        BoolExpr::Contains {
            focus,
            depth,
            key,
            negate,
        } => BoolExpr::Contains {
            focus,
            depth,
            key,
            negate: !negate,
        },
        BoolExpr::Any(terms) => BoolExpr::All(terms.into_iter().map(negate).collect()),
        BoolExpr::All(terms) => BoolExpr::Any(terms.into_iter().map(negate).collect()),
    }
}
/// A name resolved for use in a value position.
enum Scalar {
    Ref(Ref),
    Lit(Value),
    Text(Vec<TextPart>),
    Bool(BoolExpr),
}
struct Compiler<'r> {
    registry: &'r Registry,
    bundle: &'r Bundle,
    units: Vec<UnitInfo<'r>>,
    /// The root file's frame, then one per instance being compiled, innermost last.
    frames: Vec<Frame<'r>>,
    /// The frame names resolve in: the innermost, or a caller's while filling a slot.
    frame: usize,
    scopes: Vec<Scope<'r>>,
    instances: usize,
    /// Units drawn at least once.
    used: HashSet<usize>,
    /// The tag whose choices are being compiled (segmented_control or select), where only
    /// `<choice>` and `<template>` may appear.
    choices: Option<&'static str>,
    /// How many dialogs and drawers enclose the element being compiled, for `$close`.
    modals: usize,
    /// The form enclosing the element being compiled, for `$submit`, `$reset` and
    /// `validate`: its loop depth and key hash.
    form: Option<(Option<usize>, egui::Id)>,
    /// Compiling a component no file draws, with placeholder props.
    checking_unused: bool,
}
impl<'r> Compiler<'r> {
    #[allow(clippy::too_many_arguments)]
    fn push_frame(
        &mut self,
        unit: usize,
        props: HashMap<String, (PropTy<'r>, PropValue<'r>)>,
        slots: HashMap<String, Vec<Element>>,
        usage: Option<Usage>,
        prefix: String,
        chain: Vec<usize>,
        root: Option<(String, String)>,
    ) {
        let element = &self.bundle.units[unit].doc.root;
        let mut targets = HashMap::new();
        self.targets(unit, element, &prefix, &mut vec![], &mut targets);
        // The root's own id names the same element as the instance's id.
        if let (Some((_, key)), Some(id)) = (&root, element.attrs.get("id"))
            && let Some(target) = targets.get_mut(&id.value)
        {
            target.key = key.clone();
        }
        self.frames.push(Frame {
            unit,
            props,
            slots,
            usage,
            targets,
            ids: HashSet::new(),
            prefix,
            base: self.scopes.len(),
            chain,
            root,
            drawn: HashSet::new(),
        });
        self.frame = self.frames.len() - 1;
    }
    /// Every explicit id in a file, so a reference may point at a later element.
    fn targets(
        &self,
        unit: usize,
        e: &Element,
        prefix: &str,
        loops: &mut Vec<usize>,
        found: &mut HashMap<String, Target>,
    ) {
        let looped = e.attrs.contains_key("e-for");
        if looped {
            loops.push(e.offset);
        }
        if let Some(id) = e.attrs.get("id") {
            let fragment = match self.units[unit].tags.get(&e.tag) {
                Some(&component) => !self.has_area(component, &mut HashSet::new()),
                None => matches!(e.tag.as_str(), "template" | "slot"),
            };
            found.entry(id.value.clone()).or_insert_with(|| Target {
                key: format!("id:{prefix}{}:{}", id.value, e.tag),
                form: e.tag == "form",
                fragment,
                loops: loops.clone(),
            });
        }
        for child in &e.children {
            self.targets(unit, child, prefix, loops, found);
        }
        if looped {
            loops.pop();
        }
    }
    /// Whether a component's root is one element with an area: not a template, a slot, a
    /// loop, or a component without one.
    fn has_area(&self, unit: usize, seen: &mut HashSet<usize>) -> bool {
        let root = &self.bundle.units[unit].doc.root;
        if !seen.insert(unit) || root.attrs.contains_key("e-for") {
            return false;
        }
        match self.units[unit].tags.get(&root.tag) {
            Some(&component) => self.has_area(component, seen),
            None => !matches!(root.tag.as_str(), "template" | "slot"),
        }
    }
    fn current(&self) -> &Frame<'r> {
        &self.frames[self.frame]
    }
    fn file(&self) -> Rc<str> {
        self.units[self.current().unit].file.clone()
    }
    fn error(&self, element: &Element, attr: &str, message: impl Into<String>) -> Error {
        let offset = element.attrs.get(attr).map_or(element.offset, |a| a.offset);
        self.error_at(self.frame, offset, message)
    }
    /// An error in `frame`'s file, followed by where each enclosing instance is written.
    /// Rejects the bool shorthand on attributes that are not bool, the only ones where
    /// leaving out the value means `"true"`.
    fn bare(&self, e: &Element, is_bool: &dyn Fn(&str) -> bool) -> Result<(), Error> {
        match e.attrs.iter().find(|(name, a)| {
            a.bare && !is_bool(name) && *name != "e-else" && !name.starts_with('#')
        }) {
            Some((name, _)) => Err(self.error(
                e,
                name,
                format!("'{name}' needs a value; only bool attributes may be written without one"),
            )),
            None => Ok(()),
        }
    }
    fn error_at(&self, frame: usize, offset: usize, message: impl Into<String>) -> Error {
        let unit = &self.bundle.units[self.frames[frame].unit];
        let mut error = Error::at(&unit.name, &unit.text, offset, message);
        let mut at = frame;
        while let Some(usage) = &self.frames[at].usage {
            let caller = &self.bundle.units[self.frames[usage.frame].unit];
            let place = Error::at(&caller.name, &caller.text, usage.offset, "");
            error.message += &format!(
                " (in <{}> at {}:{}:{})",
                usage.tag, place.file, place.line, place.column
            );
            at = usage.frame;
        }
        error
    }
    fn attr<'a>(&self, e: &'a Element, name: &str, default: &'a str) -> &'a str {
        e.attrs.get(name).map_or(default, |a| a.value.as_str())
    }
    fn choice<'a>(
        &self,
        e: &'a Element,
        name: &str,
        default: &'a str,
        choices: &[&str],
    ) -> Result<&'a str, Error> {
        let value = self.attr(e, name, default);
        if choices.contains(&value) {
            Ok(value)
        } else {
            Err(self.error(
                e,
                name,
                format!("'{name}' must be one of {}", choices.join(", ")),
            ))
        }
    }
    /// A numeric attribute of egui type `T`: a literal (`name="4"`), or with a colon a
    /// literal, a `T` binding, or `cond ? a : b`. `check` restricts literals further.
    /// An `optional` attribute also takes `none` and `Option<T>` bindings.
    fn numeric<T: Numeric>(
        &self,
        e: &Element,
        name: &str,
        check: &dyn Fn(T) -> Result<(), String>,
        optional: bool,
    ) -> Result<Option<Expr<Num<T>>>, Error> {
        let dynamic = format!(":{name}");
        self.optional(e, name, &|leaf| match leaf {
            Leaf::Number(n) => {
                let value = number_literal::<T>(n)?;
                check(value).map(|()| Num::Lit(value))
            }
            Leaf::Name("none") if optional => Ok(Num::None),
            Leaf::Name(n) => match self.scalar(e, &dynamic, n, Some(T::KIND), false, optional) {
                Ok(Scalar::Ref(r)) => Ok(Num::Bind(r)),
                Ok(Scalar::Lit(v)) => Ok(Num::Lit(T::from_value(&v).expect("checked type"))),
                Ok(_) => unreachable!("numeric props hold numbers"),
                Err(error) => Err(error.message),
            },
            Leaf::Word(w) if !e.attrs.contains_key(&dynamic) => Err(format!(
                "'{w}' is not a number; write {} such as {}, or {dynamic}=\"{w}\" for a binding",
                T::KIND,
                T::EXAMPLE
            )),
            Leaf::Word(w) | Leaf::Theme(w) => {
                Err(format!("'{w}' is not a number; write numbers unquoted"))
            }
        })
    }
    /// An `f32` attribute limited to `min..=max`; an `optional` one also takes `none`.
    fn float(
        &self,
        e: &Element,
        name: &str,
        min: f32,
        max: f32,
        optional: bool,
    ) -> Result<Option<Float>, Error> {
        let range = if max == f32::MAX {
            format!("'{name}' must be at least {min:?}")
        } else {
            format!("'{name}' must be from {min:?} to {max:?}")
        };
        let check = |v: f32| {
            if (min..=max).contains(&v) {
                Ok(())
            } else {
                Err(range.clone())
            }
        };
        let Some(expr) = self.numeric::<f32>(e, name, &check, optional)? else {
            return Ok(None);
        };
        let attr = if e.attrs.contains_key(name) {
            name.to_owned()
        } else {
            format!(":{name}")
        };
        let at = self.error(e, &attr, "");
        Ok(Some(Float {
            expr,
            attr,
            min,
            max,
            file: self.file(),
            line: at.line,
            column: at.column,
        }))
    }
    /// A nonnegative, finite `f32`, such as a width or spacing.
    fn length(&self, e: &Element, name: &str) -> Result<Option<Float>, Error> {
        self.float(e, name, 0.0, f32::MAX, false)
    }
    /// A length that is an `Option` in Rust, such as button's `width`.
    fn optional_length(&self, e: &Element, name: &str) -> Result<Option<Float>, Error> {
        self.float(e, name, 0.0, f32::MAX, true)
    }
    fn binding(
        &self,
        e: &Element,
        attr: &str,
        name: &str,
        kind: Option<ValueKind>,
        writable: bool,
        optional: bool,
    ) -> Result<Ref, Error> {
        match self.scalar(e, attr, name, kind, writable, optional)? {
            Scalar::Ref(r) | Scalar::Bool(BoolExpr::Binding(r, false)) => Ok(r),
            _ => Err(self.error(
                e,
                attr,
                format!("prop '{name}' holds a literal or a condition here, so it cannot be used as a binding"),
            )),
        }
    }
    /// A name in a value position: a prop of the current frame, a row binding
    /// `alias.name`, or a root binding. `kind` is the type required; `None` takes anything
    /// shown as text. Only an `optional` attribute accepts a binding of an `Option` type.
    fn scalar(
        &self,
        e: &Element,
        attr: &str,
        name: &str,
        kind: Option<ValueKind>,
        writable: bool,
        optional: bool,
    ) -> Result<Scalar, Error> {
        if name == "none" {
            return Err(self.error(
                e,
                attr,
                "none leaves an optional attribute unset, and this one is required",
            ));
        }
        if let Some((ty, value)) = self.current().props.get(name) {
            let PropTy::Value {
                kind: actual,
                writable: can_write,
            } = *ty
            else {
                return Err(self.error(
                    e,
                    attr,
                    format!(
                        "prop '{name}' is {}, which cannot be used here",
                        ty.describe()
                    ),
                ));
            };
            self.check(e, attr, &format!("prop '{name}'"), actual, kind)?;
            if writable && !can_write {
                return Err(self.error(
                    e,
                    attr,
                    format!("prop '{name}' is read-only; declare it as {name}: &mut {actual} to use it with e-model"),
                ));
            }
            return Ok(match value {
                PropValue::Ref(r) => Scalar::Ref(*r),
                PropValue::Lit(v) => Scalar::Lit(v.clone()),
                PropValue::Text(t) => Scalar::Text(t.clone()),
                PropValue::Bool(b) => Scalar::Bool(b.clone()),
                _ => unreachable!("value props hold values"),
            });
        }
        let (r, actual, can_write, is_option) = if let Some((alias, field)) = name.split_once('.') {
            let (depth, list) = self.row_list(e, attr, alias)?;
            let Some(&(index, kind, can_write, is_option)) = list.bindings.get(field) else {
                return Err(self.error(
                    e,
                    attr,
                    format!("unknown row binding '{field}' for '{alias}'"),
                ));
            };
            (Ref::Row { depth, index }, kind, can_write, is_option)
        } else {
            let Some(&(index, kind, can_write, is_option)) = self.registry.bindings.get(name)
            else {
                return Err(self.error(e, attr, format!("unknown binding '{name}'")));
            };
            (Ref::Root(index), kind, can_write, is_option)
        };
        self.check(e, attr, &format!("binding '{name}'"), actual, kind)?;
        if is_option && !optional {
            return Err(self.error(
                e,
                attr,
                if writable {
                    format!("binding '{name}' is a model of Option<{actual}>, which only select's e-model accepts")
                } else {
                    format!("binding '{name}' is Option<{actual}>, which only optional attributes accept; decide what to show for None in the Rust getter")
                },
            ));
        }
        if writable && !can_write {
            return Err(self.error(
                e,
                attr,
                format!("binding '{name}' is read-only; e-model requires .model()"),
            ));
        }
        Ok(Scalar::Ref(r))
    }
    fn check(
        &self,
        e: &Element,
        attr: &str,
        what: &str,
        actual: ValueKind,
        kind: Option<ValueKind>,
    ) -> Result<(), Error> {
        if kind.is_none() && actual == ValueKind::Icon {
            return Err(self.error(
                e,
                attr,
                format!("{what} is an icon and cannot be shown as text"),
            ));
        }
        if let Some(kind) = kind
            && kind != actual
        {
            return Err(self.error(
                e,
                attr,
                format!("{what} has type {actual}, but this attribute takes {kind}"),
            ));
        }
        Ok(())
    }
    /// A name shown as text: `{{ name }}`, or `:aria_label="name"`, where an `optional`
    /// attribute also takes an `Option` binding.
    fn text_parts(
        &self,
        e: &Element,
        attr: &str,
        name: &str,
        optional: bool,
    ) -> Result<Vec<TextPart>, Error> {
        Ok(match self.scalar(e, attr, name, None, false, optional)? {
            Scalar::Ref(r) | Scalar::Bool(BoolExpr::Binding(r, false)) => {
                vec![TextPart::Binding(r)]
            }
            Scalar::Lit(v) => vec![TextPart::Literal(v.to_string())],
            Scalar::Text(t) => t,
            Scalar::Bool(BoolExpr::Literal(b)) => vec![TextPart::Literal(b.to_string())],
            Scalar::Bool(_) => {
                return Err(self.error(
                    e,
                    attr,
                    format!("prop '{name}' is given a condition, which can be tested but not shown as text"),
                ));
            }
        })
    }
    /// The depth and list of the loop whose alias is `alias`, or of a `Row` prop. Aliases
    /// exist only inside their loop, including inside loops nested in it, and only in the
    /// file that writes the loop.
    fn row_list(
        &self,
        e: &Element,
        attr: &str,
        alias: &str,
    ) -> Result<(usize, &'r ListNames), Error> {
        if let Some(depth) = self
            .scopes
            .iter()
            .rposition(|scope| scope.frame == self.frame && scope.alias == alias)
        {
            return Ok((depth, self.scopes[depth].names));
        }
        match self.current().props.get(alias) {
            Some((_, PropValue::Row { depth, names })) => Ok((*depth, names)),
            Some((ty, _)) => Err(self.error(
                e,
                attr,
                format!("prop '{alias}' is {}, not a Row", ty.describe()),
            )),
            None => Err(self.error(e, attr, format!("'{alias}' is not a loop alias in scope"))),
        }
    }
    /// The handler named by an optional event attribute such as `@click`.
    fn event(&self, e: &Element, attr: &str) -> Result<Option<Ref>, Error> {
        let Some(a) = e.attrs.get(attr) else {
            return Ok(None);
        };
        let name = a.value.trim();
        // A component no file draws is checked without its callers, which may put it
        // inside a dialog.
        if name == "$close" && self.modals == 0 && !self.checking_unused {
            return Err(self.error(
                e,
                attr,
                "$close closes the dialog or drawer it is drawn in, so it belongs inside <dialog> or <drawer>",
            ));
        }
        self.action(e, attr, name).map(Some)
    }
    fn action(&self, e: &Element, attr: &str, name: &str) -> Result<Ref, Error> {
        if name == "$close" {
            return Ok(Ref::Close);
        }
        if let Some(rest) = name
            .strip_prefix("$submit")
            .map(|rest| (false, rest))
            .or_else(|| name.strip_prefix("$reset").map(|rest| (true, rest)))
        {
            return self.form_handler(e, attr, name, rest);
        }
        if let Some((ty, value)) = self.current().props.get(name) {
            return match value {
                PropValue::Handler(r) => Ok(*r),
                _ => Err(self.error(
                    e,
                    attr,
                    format!("prop '{name}' is {}, not fn()", ty.describe()),
                )),
            };
        }
        let found = if let Some((alias, field)) = name.split_once('.') {
            let (depth, list) = self.row_list(e, attr, alias)?;
            list.actions
                .get(field)
                .map(|&index| Ref::Row { depth, index })
        } else {
            self.registry.actions.get(name).map(|i| Ref::Root(*i))
        };
        found.ok_or_else(|| self.error(e, attr, format!("unknown handler '{name}'")))
    }
    /// `$submit` or `$reset` for the enclosing form, or `$submit.<id>` or `$reset.<id>`
    /// for the form with that id, which must be the same one wherever this is drawn.
    fn form_handler(
        &self,
        e: &Element,
        attr: &str,
        name: &str,
        (reset, rest): (bool, &str),
    ) -> Result<Ref, Error> {
        let built_in = if reset { "$reset" } else { "$submit" };
        if rest.is_empty() {
            return match self.form {
                Some((depth, key)) => Ok(Ref::Form { reset, depth, key }),
                // A component no file draws is checked without its callers.
                None if self.checking_unused => Ok(Ref::Form {
                    reset,
                    depth: None,
                    key: egui::Id::NULL,
                }),
                None => Err(self.error(
                    e,
                    attr,
                    format!("{built_in} acts on the <form> it is drawn in; outside one, name the form: {built_in}.<id>"),
                )),
            };
        }
        let Some(id) = rest.strip_prefix('.') else {
            return Err(self.error(e, attr, format!("unknown handler '{name}'")));
        };
        let frame = self.current();
        let Some(target) = frame.targets.get(id) else {
            return Err(self.error(e, attr, format!("no element has id '{id}'")));
        };
        if !target.form {
            return Err(self.error(e, attr, format!("'{id}' is not a <form>")));
        }
        let enclosing: Vec<_> = self
            .scopes
            .iter()
            .filter(|scope| scope.frame == self.frame)
            .map(|scope| scope.offset)
            .collect();
        if !enclosing.starts_with(&target.loops) {
            return Err(self.error(
                e,
                attr,
                format!("'{id}' is drawn once per row of a loop that does not enclose this element, so it is not one form here"),
            ));
        }
        Ok(Ref::Form {
            reset,
            depth: (frame.base + target.loops.len()).checked_sub(1),
            key: egui::Id::unique(&target.key),
        })
    }
    /// A list named in `e-for` or passed to a `List` prop: a root list, a `List` prop, or
    /// `outer.list` for a child list of an enclosing row.
    fn list_ref(&self, e: &Element, attr: &str, list: &str) -> Result<(Ref, &'r ListNames), Error> {
        let (outer, field) = match list.split_once('.') {
            Some((outer, field)) => (Some(outer), field),
            None => (None, list),
        };
        if !identifier(field) || outer.is_some_and(|o| !identifier(o)) {
            return Err(self.error(e, attr, format!("'{list}' is not a list name")));
        }
        let registry: &'r Registry = self.registry;
        match outer {
            None => {
                if let Some((ty, value)) = self.current().props.get(field) {
                    return match value {
                        PropValue::List { list, names } => Ok((*list, names)),
                        _ => Err(self.error(
                            e,
                            attr,
                            format!("prop '{field}' is {}, not a List", ty.describe()),
                        )),
                    };
                }
                let Some(names) = registry.lists.get(field) else {
                    return Err(self.error(e, attr, format!("unknown list '{field}'")));
                };
                Ok((Ref::Root(names.index), names))
            }
            Some(outer) => {
                let (depth, parent) = self.row_list(e, attr, outer)?;
                let Some(names) = parent.lists.get(field) else {
                    return Err(self.error(
                        e,
                        attr,
                        format!("unknown row list '{field}' for '{outer}'"),
                    ));
                };
                Ok((
                    Ref::Row {
                        depth,
                        index: names.index,
                    },
                    names,
                ))
            }
        }
    }
    /// Compiles `<x e-for="alias in list">` as a loop whose body is the element itself.
    fn repeat(&mut self, mut e: Element, path: String, root: bool) -> Result<Node, Error> {
        if root {
            return Err(self.error(&e, "e-for", "e-for is not allowed on the root element"));
        }
        let value = self.attr(&e, "e-for", "");
        let parts: Vec<_> = value.split_whitespace().collect();
        let [alias, "in", list] = parts[..] else {
            return Err(self.error(
                &e,
                "e-for",
                "e-for must be written as \"<alias> in <list>\"",
            ));
        };
        if !identifier(alias) {
            return Err(self.error(
                &e,
                "e-for",
                format!(
                    "e-for alias and list must be plain names{}",
                    reserved_hint(alias)
                ),
            ));
        }
        let (list, names) = self.list_ref(&e, "e-for", list)?;
        let registry: &'r Registry = self.registry;
        if registry.bindings.contains_key(alias)
            || registry.actions.contains_key(alias)
            || registry.lists.contains_key(alias)
            || self.current().props.contains_key(alias)
            || self
                .scopes
                .iter()
                .any(|scope| scope.frame == self.frame && scope.alias == alias)
        {
            return Err(self.error(
                &e,
                "e-for",
                format!(
                    "loop alias '{alias}' collides with a registered name, prop or outer alias"
                ),
            ));
        }
        let at = self.error(&e, "e-for", "");
        let alias = alias.to_owned();
        e.attrs.remove("e-for");
        self.scopes.push(Scope {
            alias,
            names,
            offset: e.offset,
            frame: self.frame,
        });
        let body = self.node(e, path, false);
        self.scopes.pop();
        let body = body?;
        Ok(Node {
            key: body.key.clone(),
            explicit_id: None,
            visible: None,
            style: vec![],
            kind: Kind::For {
                list,
                body: Box::new(body),
                file: self.file(),
                line: at.line,
                column: at.column,
            },
        })
    }
    fn root(&mut self, e: Element) -> Result<Node, Error> {
        match self.directive(&e)? {
            Some("e-if") => {
                let branch = self.branch(e, "0".into())?;
                Ok(chain(branch))
            }
            Some(d) => Err(self.error(
                &e,
                d,
                format!("{d} must follow an element with e-if or e-else-if; the root has none"),
            )),
            None => self.node(e, "0".into(), true),
        }
    }
    /// A component's root: like the file root, but it may repeat with e-for.
    fn component_root(&mut self, e: Element, path: String) -> Result<Node, Error> {
        match self.directive(&e)? {
            Some("e-if") => {
                let branch = self.branch(e, path)?;
                Ok(chain(branch))
            }
            Some(d) => Err(self.error(
                &e,
                d,
                format!("{d} must follow an element with e-if or e-else-if; the root has none"),
            )),
            None => self.node(e, path, false),
        }
    }
    /// The conditional directive on an element, if any; at most one is allowed.
    fn directive(&self, e: &Element) -> Result<Option<&'static str>, Error> {
        let mut found = CONDITIONS.into_iter().filter(|d| e.attrs.contains_key(*d));
        let first = found.next();
        if let Some(second) = found.next() {
            return Err(self.error(
                e,
                second,
                "an element takes only one of e-if, e-else-if and e-else",
            ));
        }
        Ok(first)
    }
    /// Child elements, grouping e-if/e-else-if/e-else siblings into chains. Every branch
    /// keeps its own structural path, so branch selection never shifts sibling identity.
    fn children(&mut self, elements: Vec<Element>, path: &str) -> Result<Vec<Node>, Error> {
        let mut nodes: Vec<Node> = vec![];
        let mut open = false;
        for (i, child) in elements.into_iter().enumerate() {
            let child_path = format!("{path}/{i}");
            match self.directive(&child)? {
                Some("e-if") => {
                    let branch = self.branch(child, child_path)?;
                    nodes.push(chain(branch));
                    open = true;
                }
                Some(d) => {
                    if !open {
                        return Err(self.error(
                            &child,
                            d,
                            format!("{d} must directly follow an element with e-if or e-else-if"),
                        ));
                    }
                    open = d == "e-else-if";
                    let branch = self.branch(child, child_path)?;
                    let Some(Node {
                        kind: Kind::If { branches },
                        ..
                    }) = nodes.last_mut()
                    else {
                        unreachable!("an open chain ends the node list")
                    };
                    branches.push(branch);
                }
                None => {
                    nodes.push(self.node(child, child_path, false)?);
                    open = false;
                }
            }
        }
        Ok(nodes)
    }
    fn branch(&mut self, mut e: Element, path: String) -> Result<(Option<BoolExpr>, Node), Error> {
        let directive = self.directive(&e)?.expect("conditional element");
        if e.attrs.contains_key("e-for") {
            return Err(self.error(
                &e,
                directive,
                format!("{directive} cannot be combined with e-for; nest them, using a template if no layout is wanted"),
            ));
        }
        let condition = if directive == "e-else" {
            None
        } else {
            Some(self.condition(&e, directive)?)
        };
        e.attrs.remove(directive);
        Ok((condition, self.node(e, path, false)?))
    }
    /// Terms joined by `||` and `&&` (tighter), without parentheses. A term is `true`,
    /// `false`, a bool name, `$contains_pointer.<id>` or `$contains_focus.<id>`, optionally
    /// negated with `!`: the condition syntax of :disabled, e-if and styling expressions.
    fn condition(&self, e: &Element, attr: &str) -> Result<BoolExpr, Error> {
        self.condition_in(e, attr, self.attr(e, attr, ""))
    }
    fn condition_in(&self, e: &Element, attr: &str, expr: &str) -> Result<BoolExpr, Error> {
        if expr.contains(['(', ')']) {
            return Err(self.error(
                e,
                attr,
                "conditions have no parentheses; && binds tighter than ||",
            ));
        }
        let join = |terms: Vec<BoolExpr>, all: bool| match terms.len() {
            1 => terms.into_iter().next().expect("one term"),
            _ if all => BoolExpr::All(terms),
            _ => BoolExpr::Any(terms),
        };
        let any = expr
            .split("||")
            .map(|part| {
                let all = part
                    .split("&&")
                    .map(|term| self.term(e, attr, term))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(join(all, true))
            })
            .collect::<Result<Vec<_>, Error>>()?;
        Ok(join(any, false))
    }
    fn term(&self, e: &Element, attr: &str, expr: &str) -> Result<BoolExpr, Error> {
        let expr = expr.trim();
        let (name, negate) = expr
            .strip_prefix('!')
            .map_or((expr, false), |n| (n.trim(), true));
        if name.is_empty() {
            return Err(self.error(e, attr, format!("{attr} needs a registered bool name")));
        }
        match name {
            "true" => return Ok(BoolExpr::Literal(!negate)),
            "false" => return Ok(BoolExpr::Literal(negate)),
            _ => {}
        }
        if name.starts_with('$') {
            return self.contains(e, attr, name, negate);
        }
        Ok(
            match self.scalar(e, attr, name, Some(ValueKind::Bool), false, false)? {
                Scalar::Ref(r) => BoolExpr::Binding(r, negate),
                Scalar::Bool(expr) if negate => self::negate(expr),
                Scalar::Bool(expr) => expr,
                Scalar::Lit(_) | Scalar::Text(_) => unreachable!("bool props hold conditions"),
            },
        )
    }
    /// `$contains_pointer.<id>` or `$contains_focus.<id>`. The element must be the same one
    /// wherever this is drawn: outside loops, or in a loop that also encloses this element
    /// (the same row).
    fn contains(
        &self,
        e: &Element,
        attr: &str,
        name: &str,
        negate: bool,
    ) -> Result<BoolExpr, Error> {
        let (focus, id) = match name.strip_prefix("$contains_pointer.") {
            Some(id) => (false, id),
            None => match name.strip_prefix("$contains_focus.") {
                Some(id) => (true, id),
                None => return Err(self.error(
                    e,
                    attr,
                    format!("unknown built-in '{name}'; conditions take a registered bool, $contains_pointer.<id> or $contains_focus.<id>"),
                )),
            },
        };
        let frame = self.current();
        let Some(target) = frame.targets.get(id) else {
            return Err(self.error(e, attr, format!("no element has id '{id}'")));
        };
        if target.fragment {
            return Err(self.error(
                e,
                attr,
                format!("'{id}' is a template, slot or component without one root element, so it has no area of its own"),
            ));
        }
        let enclosing: Vec<_> = self
            .scopes
            .iter()
            .filter(|scope| scope.frame == self.frame)
            .map(|scope| scope.offset)
            .collect();
        if !enclosing.starts_with(&target.loops) {
            return Err(self.error(
                e,
                attr,
                format!("'{id}' is drawn once per row of a loop that does not enclose this element, so it is not one element here"),
            ));
        }
        Ok(BoolExpr::Contains {
            focus,
            depth: (frame.base + target.loops.len()).checked_sub(1),
            key: target.key.clone(),
            negate,
        })
    }
    /// A bool attribute such as `disabled`: `true`/`false`, or `:name` with a condition.
    fn flag(&self, e: &Element, name: &str) -> Result<BoolExpr, Error> {
        let dynamic = format!(":{name}");
        if e.attrs.contains_key(name) && e.attrs.contains_key(&dynamic) {
            return Err(self.error(e, &dynamic, format!("cannot combine {name} and {dynamic}")));
        }
        if e.attrs.contains_key(&dynamic) {
            self.condition(e, &dynamic)
        } else {
            Ok(BoolExpr::Literal(
                self.choice(e, name, "false", &["true", "false"])? == "true",
            ))
        }
    }
    /// A styling attribute: a constant `name="value"`, or `:name` with an expression.
    fn value<T>(
        &self,
        e: &Element,
        name: &str,
        default: T,
        leaf: LeafFn<T>,
    ) -> Result<Expr<T>, Error> {
        Ok(self
            .optional(e, name, leaf)?
            .unwrap_or(Expr::Const(default)))
    }
    fn optional<T>(
        &self,
        e: &Element,
        name: &str,
        leaf: LeafFn<T>,
    ) -> Result<Option<Expr<T>>, Error> {
        let dynamic = format!(":{name}");
        match (e.attrs.get(name), e.attrs.get(&dynamic)) {
            (Some(_), Some(_)) => {
                Err(self.error(e, &dynamic, format!("cannot combine {name} and {dynamic}")))
            }
            (Some(a), None) => {
                let value = a.value.trim();
                let parsed = if value.starts_with('$') {
                    Leaf::Theme(value)
                } else if value.starts_with(|c: char| c.is_ascii_digit() || c == '-') {
                    Leaf::Number(value)
                } else {
                    Leaf::Word(value)
                };
                leaf(parsed)
                    .map(|v| Some(Expr::Const(v)))
                    .map_err(|m| self.error(e, name, m))
            }
            (None, Some(a)) => self.expr(e, &dynamic, &a.value, leaf).map(Some),
            (None, None) => Ok(None),
        }
    }
    fn leaf_value<'s, T>(
        &self,
        e: &Element,
        attr: &str,
        s: &'s str,
        leaf: LeafFn<T>,
        shape: &str,
    ) -> Result<(T, &'s str), Error> {
        let (l, rest) = self::leaf(s.trim_start()).ok_or_else(|| self.error(e, attr, shape))?;
        Ok((
            leaf(l).map_err(|m| self.error(e, attr, m))?,
            rest.trim_start(),
        ))
    }
    /// `value` or `cond ? value : expr`, where a value is `'word'` or a `$theme` path and
    /// `cond` is a bool name, optionally negated with `!`.
    fn expr<T>(
        &self,
        e: &Element,
        attr: &str,
        src: &str,
        leaf: LeafFn<T>,
    ) -> Result<Expr<T>, Error> {
        const SHAPE: &str = "expected a quoted value like 'ghost', a $theme path, a number, a registered name, or cond ? value : value";
        let src = src.trim();
        let value = |s| self.leaf_value(e, attr, s, leaf, SHAPE);
        // Without `?` the whole expression is one value. With it, a condition goes first,
        // which may start with a `$` name such as $contains_pointer.
        if src.starts_with('\'') || src.starts_with("$theme") || !src.contains('?') {
            let (v, rest) = value(src)?;
            if !rest.is_empty() {
                return Err(self.error(
                    e,
                    attr,
                    format!("unexpected '{rest}'; a condition goes first: cond ? value : value"),
                ));
            }
            return Ok(Expr::Const(v));
        }
        let Some((condition, rest)) = src.split_once('?') else {
            return Err(self.error(e, attr, SHAPE));
        };
        let condition = self.condition_in(e, attr, condition)?;
        let (then, rest) = value(rest)?;
        let Some(otherwise) = rest.strip_prefix(':') else {
            return Err(self.error(
                e,
                attr,
                "expected ':' after the value chosen when the condition holds",
            ));
        };
        Ok(Expr::If(
            condition,
            then,
            Box::new(self.expr(e, attr, otherwise, leaf)?),
        ))
    }
    /// `:icon_left="my_icon"`: an icon binding, or `cond ? a : b` choosing between them.
    /// Icons come only from bindings, so the static form is rejected. An `optional`
    /// attribute also takes `none` and `Option` icon bindings.
    fn icon(&self, e: &Element, name: &str, optional: bool) -> Result<Option<OptIcon>, Error> {
        let dynamic = format!(":{name}");
        self.optional(e, name, &|leaf| match leaf {
            Leaf::Name("none") if optional => Ok(None),
            Leaf::Name(n) => self
                .binding(e, &dynamic, n, Some(ValueKind::Icon), false, optional)
                .map(Some)
                .map_err(|error| error.message),
            Leaf::Word(w) | Leaf::Theme(w) | Leaf::Number(w) => Err(format!(
                "'{w}' is not an icon; write {dynamic}=\"my_icon\" with an icon registered by .bind"
            )),
        })
    }
    /// A text attribute such as `aria_label="Delete {{ todo.title }}"`, or with a colon
    /// `'text'` (interpolated too), a binding shown as text, or `cond ? 'a' : 'b'`. Static
    /// text is taken as written, so it may start with `$` or a digit.
    /// An `optional` one also takes `none` and a lone `Option` binding.
    fn text_attr(&self, e: &Element, name: &str, optional: bool) -> Result<Option<OptText>, Error> {
        let dynamic = format!(":{name}");
        match (e.attrs.get(name), e.attrs.get(&dynamic)) {
            (Some(_), Some(_)) => {
                Err(self.error(e, &dynamic, format!("cannot combine {name} and {dynamic}")))
            }
            (Some(a), None) => Ok(Some(Expr::Const(Some(self.text(e, name, &a.value)?)))),
            (None, Some(a)) => self
                .expr(e, &dynamic, &a.value, &|leaf| match leaf {
                    Leaf::Word(w) => self
                        .text(e, &dynamic, &unescape(w))
                        .map(Some)
                        .map_err(|error| error.message),
                    Leaf::Name("none") if optional => Ok(None),
                    Leaf::Name(n) => self
                        .text_parts(e, &dynamic, n, optional)
                        .map(Some)
                        .map_err(|error| error.message),
                    Leaf::Theme(w) | Leaf::Number(w) => {
                        Err(format!("'{w}' is not text; quote it: '{w}'"))
                    }
                })
                .map(Some),
            (None, None) => Ok(None),
        }
    }
    fn text(&self, e: &Element, attr: &str, raw: &str) -> Result<Vec<TextPart>, Error> {
        let mut parts = vec![];
        let mut remaining = raw;
        while let Some(start) = remaining.find("{{") {
            parts.push(TextPart::Literal(remaining[..start].into()));
            remaining = &remaining[start + 2..];
            let Some(end) = remaining.find("}}") else {
                return Err(self.error(e, attr, "unclosed text interpolation"));
            };
            let name = remaining[..end].trim();
            parts.extend(self.text_parts(e, attr, name, false)?);
            remaining = &remaining[end + 2..];
        }
        parts.push(TextPart::Literal(remaining.into()));
        Ok(parts)
    }
    fn node(&mut self, e: Element, path: String, root: bool) -> Result<Node, Error> {
        match self.choices {
            Some(owner) if !matches!(e.tag.as_str(), "choice" | "template") => {
                return Err(self.error(
                    &e,
                    "",
                    format!(
                        "<{owner}> holds only <choice> and <template> elements holding choices, not <{}>",
                        e.tag
                    ),
                ));
            }
            Some(_) => {
                if let Some(attr) = ["id", "visible", ":visible"]
                    .into_iter()
                    .find(|a| e.attrs.contains_key(*a))
                {
                    return Err(self.error(
                        &e,
                        attr,
                        format!("<{}> among choices takes no {attr}", e.tag),
                    ));
                }
            }
            None if e.tag == "choice" => {
                return Err(self.error(
                    &e,
                    "",
                    "<choice> belongs in <segmented_control> or <select>",
                ));
            }
            None => {}
        }
        if e.attrs.contains_key("e-for") {
            return self.repeat(e, path, root);
        }
        if let Some(&unit) = self.units[self.current().unit].tags.get(&e.tag) {
            return self.instance(e, path, unit);
        }
        if e.tag == "slot" {
            return self.slot(e, path);
        }
        if let Some(name) = e.attrs.keys().find(|name| name.starts_with('#')) {
            return Err(self.error(
                &e,
                name,
                format!("{name} names a slot to fill, so it belongs on a <template> directly inside a component's tag"),
            ));
        }
        let allowed: &[&str] = match e.tag.as_str() {
            // Widgets check their own attributes, which depend on their declaration.
            tag if tag.starts_with("x-") => &[],
            // Only id and directives, which are handled before reaching here.
            "template" => &[],
            "layout" => &["main_dir", "main_wrap", ":main_wrap", "main_align", "main_justify", ":main_justify", "cross_align", "cross_justify", ":cross_justify", "width", ":width", "min_width", ":min_width", "max_width", ":max_width", "height", ":height", "min_height", ":min_height", "max_height", ":max_height", "take_available_width", ":take_available_width", "take_available_height", ":take_available_height", "item_spacing.x", ":item_spacing.x", "item_spacing.y", ":item_spacing.y", "disabled", ":disabled", "opacity", ":opacity"],
            // All attributes are Style fields.
            "frame" => &[],
            "card" => &["size", ":size"],
            "scroll_area" => &[
                "with_frame", "scroll_axes", "max_height", ":max_height", "min_height", ":min_height",
                "auto_shrink", ":auto_shrink", "auto_shrink.x", ":auto_shrink.x", "auto_shrink.y", ":auto_shrink.y",
            ],
            "separator" => &["ratio", ":ratio"],
            "text" => &["size", ":size", "font_weight", ":font_weight", "color", ":color", "underline", ":underline", "strikethrough", ":strikethrough", "truncate", ":truncate", "font_family", ":font_family", "selectable", ":selectable", "@click", "@double_click"],
            "button" => &["size", ":size", "variant", ":variant", "color", ":color", "icon_left", ":icon_left", "icon_right", ":icon_right", "width", ":width", "disabled", ":disabled", "loading", ":loading", "aria_label", ":aria_label", "tooltip", ":tooltip", "@click"],
            "icon_button" => &["icon", ":icon", "size", ":size", "variant", ":variant", "color", ":color", "aria_label", ":aria_label", "tooltip", ":tooltip", "@click"],
            "icon" => &["icon", ":icon", "box_size", ":box_size", "icon_size", ":icon_size", "color", ":color", "aria_label", ":aria_label"],
            "progress" => &["value", ":value", "width", ":width", "height", ":height", "aria_label", ":aria_label"],
            "segmented_control" => &["disabled", ":disabled", "e-model"],
            "choice" => &["value", ":value"],
            "select" => &[
                "e-model", "size", ":size", "color", ":color", "width", ":width",
                "popup_max_height", ":popup_max_height", "placeholder", ":placeholder",
                "disabled", ":disabled", "is_invalid", ":is_invalid", "aria_label", ":aria_label",
            ],
            "slider" => &[
                "e-model", "min", ":min", "max", ":max", "step", ":step", "width", ":width",
                "disabled", ":disabled", "aria_label", ":aria_label",
            ],
            "text_edit" => &["size", ":size", "variant", ":variant", "color", ":color", "width", ":width", "placeholder", ":placeholder", "disabled", ":disabled", "read_only", ":read_only", "is_invalid", ":is_invalid", "input_type", ":input_type", "password_toggle_aria_label", ":password_toggle_aria_label", "aria_label", ":aria_label", "multiline", "rows", ":rows", "max_rows", ":max_rows", "e-model", "autofocus", "@submit", "@cancel", "@blur"],
            "switch" => &["size", ":size", "color", ":color", "disabled", ":disabled", "aria_label", ":aria_label", "e-model"],
            "checkbox" => &[
                "size", ":size", "color", ":color", "disabled", ":disabled", "indeterminate", ":indeterminate",
                "aria_label", ":aria_label", "e-model",
                "label_style.size", ":label_style.size", "label_style.font_weight", ":label_style.font_weight",
                "label_style.color", ":label_style.color", "label_style.underline", ":label_style.underline",
                "label_style.strikethrough", ":label_style.strikethrough",
                "label_style.font_family", ":label_style.font_family",
            ],
            "form" => &["submit_on_enter", ":submit_on_enter", "@submit", "@reset"],
            "field" => &[
                "validate", "label", ":label", "direction", ":direction", "label_width", ":label_width",
                "label_style.size", ":label_style.size", "label_style.font_weight", ":label_style.font_weight",
                "label_style.color", ":label_style.color", "label_style.underline", ":label_style.underline",
                "label_style.strikethrough", ":label_style.strikethrough", "label_style.truncate", ":label_style.truncate",
                "label_style.font_family", ":label_style.font_family",
            ],
            "dialog" => &[
                "e-model", "title", ":title", "aria_label", ":aria_label", "close_aria_label", ":close_aria_label",
                "close_on_escape", ":close_on_escape", "close_on_backdrop", ":close_on_backdrop",
                "backdrop_color", ":backdrop_color", "width", ":width", "height", ":height",
            ],
            "drawer" => &[
                "e-model", "title", ":title", "aria_label", ":aria_label", "close_aria_label", ":close_aria_label",
                "close_on_escape", ":close_on_escape", "close_on_backdrop", ":close_on_backdrop",
                "backdrop_color", ":backdrop_color", "side", ":side", "width", ":width",
                "animation_duration", ":animation_duration",
            ],
            _ => return Err(self.error(&e, "", format!("unknown component '{}'; prototype supports built-in layout, frame, template and slot, components card, scroll_area, separator, text, button, icon_button, icon, progress, segmented_control, select, slider, text_edit, switch, checkbox, field, form, dialog, drawer (no aliases), and the names this file imports", e.tag))),
        };
        if matches!(e.tag.as_str(), "dialog" | "drawer")
            && let Some(attr) = ["visible", ":visible"]
                .into_iter()
                .find(|a| e.attrs.contains_key(*a))
        {
            return Err(self.error(
                &e,
                attr,
                format!("<{}> takes no space to hide, so it takes no {attr}; e-model opens and closes it, and e-if removes it", e.tag),
            ));
        }
        let widget = e.tag.starts_with("x-");
        let schema = if widget { None } else { style::for_tag(&e.tag) };
        // Every element may be hidden while keeping its space.
        for name in e.attrs.keys() {
            if !widget
                && !["id", "visible", ":visible"].contains(&name.as_str())
                && !allowed.contains(&name.as_str())
                && !schema.is_some_and(|s| s.find(name.trim_start_matches(':')).is_some())
            {
                return Err(self.error(
                    &e,
                    name,
                    format!("unknown attribute '{name}' on <{}>", e.tag),
                ));
            }
        }
        if !widget {
            let bools = bool_attrs(&e.tag);
            self.bare(&e, &|name| name == "visible" || bools.contains(&name))?;
        }
        let visible = if e.attrs.contains_key("visible") || e.attrs.contains_key(":visible") {
            Some(self.flag(&e, "visible")?)
        } else {
            None
        };
        let own_id = e.attrs.get("id").map(|a| a.value.clone());
        if let Some(id) = &own_id
            && (id.trim().is_empty() || !self.frames[self.frame].ids.insert(id.clone()))
        {
            return Err(self.error(&e, "id", "id must be nonempty and unique within its file"));
        }
        // A component's root takes the id written on the instance, so the caller's
        // `$contains_pointer` and View::response see it.
        let (explicit_id, key) = match self.frames[self.frame].root.take() {
            Some((id, key)) => (Some(id), key),
            None => {
                let prefix = &self.current().prefix;
                // Include tag so a type change never inherits another widget's editing state.
                match &own_id {
                    Some(id) => (
                        Some(format!("{prefix}{id}")),
                        format!("id:{prefix}{id}:{}", e.tag),
                    ),
                    None => (None, format!("path:{path}:{}", e.tag)),
                }
            }
        };
        if !widget
            && !matches!(
                e.tag.as_str(),
                "layout"
                    | "frame"
                    | "template"
                    | "card"
                    | "scroll_area"
                    | "segmented_control"
                    | "select"
                    | "field"
                    | "form"
                    | "dialog"
                    | "drawer"
            )
            && !e.children.is_empty()
        {
            return Err(self.error(
                &e,
                "",
                "only layout, frame, template, slot, card, scroll_area, form, dialog, drawer and components accept child elements, segmented_control and select accept choice, and field accepts one control",
            ));
        }
        if !matches!(e.tag.as_str(), "text" | "button" | "checkbox" | "choice")
            && !e.text.trim().is_empty()
        {
            return Err(self.error(
                &e,
                "",
                "text content is only allowed inside text, button, checkbox and choice",
            ));
        }
        let style = match schema {
            Some(schema) => self.style_sets(&e, schema)?,
            None => vec![],
        };
        let kind = if widget {
            self.widget(e, &path)?
        } else {
            self.built_in(e, path, &key)?
        };
        Ok(Node {
            key,
            explicit_id,
            visible,
            style,
            kind,
        })
    }
    /// The kind of a built-in element, whose attributes `node` has checked.
    fn built_in(&mut self, e: Element, path: String, key: &str) -> Result<Kind, Error> {
        let kind = match e.tag.as_str() {
            "layout" => {
                let main_dir = match self.choice(
                    &e,
                    "main_dir",
                    "top_down",
                    &["top_down", "bottom_up", "left_to_right", "right_to_left"],
                )? {
                    "bottom_up" => egui::Direction::BottomUp,
                    "left_to_right" => egui::Direction::LeftToRight,
                    "right_to_left" => egui::Direction::RightToLeft,
                    _ => egui::Direction::TopDown,
                };
                let align = |name: &str| -> Result<egui::Align, Error> {
                    Ok(
                        match self.choice(&e, name, "min", &["min", "center", "max"])? {
                            "center" => egui::Align::Center,
                            "max" => egui::Align::Max,
                            _ => egui::Align::Min,
                        },
                    )
                };
                let layout =
                    egui::Layout::from_main_dir_and_cross_align(main_dir, align("cross_align")?)
                        .with_main_align(align("main_align")?);
                Kind::Layout(Box::new(LayoutNode {
                    layout,
                    main_wrap: self.flag(&e, "main_wrap")?,
                    main_justify: self.flag(&e, "main_justify")?,
                    cross_justify: self.flag(&e, "cross_justify")?,
                    width: self.length(&e, "width")?,
                    min_width: self.length(&e, "min_width")?,
                    max_width: self.length(&e, "max_width")?,
                    height: self.length(&e, "height")?,
                    min_height: self.length(&e, "min_height")?,
                    max_height: self.length(&e, "max_height")?,
                    take_available_width: self.flag(&e, "take_available_width")?,
                    take_available_height: self.flag(&e, "take_available_height")?,
                    item_spacing_x: self.length(&e, "item_spacing.x")?,
                    item_spacing_y: self.length(&e, "item_spacing.y")?,
                    disabled: self.flag(&e, "disabled")?,
                    opacity: self.float(&e, "opacity", 0.0, 1.0, false)?,
                    children: self.children(e.children, &path)?,
                }))
            }
            "frame" => Kind::Frame {
                children: self.children(e.children, &path)?,
            },
            "template" => Kind::Fragment {
                children: self.children(e.children, &path)?,
            },
            "choice" => {
                let Some(value) = self.text_attr(&e, "value", false)?.map(required) else {
                    return Err(self.error(
                        &e,
                        "",
                        "<choice> needs value, the String the model takes when it is chosen",
                    ));
                };
                Kind::Choice {
                    value,
                    label: self.text(&e, "", e.text.trim())?,
                }
            }
            "select" => {
                let at = self.error(&e, "", "");
                let model = self.binding(
                    &e,
                    "e-model",
                    self.attr(&e, "e-model", ""),
                    Some(ValueKind::String),
                    true,
                    true,
                )?;
                Kind::Select {
                    model,
                    choices: self.choice_children(&e, "select", &path)?,
                    size: self.value(
                        &e,
                        "size",
                        SelectSize::Md,
                        &words(
                            "size",
                            &[
                                ("xs", SelectSize::Xs),
                                ("sm", SelectSize::Sm),
                                ("md", SelectSize::Md),
                                ("lg", SelectSize::Lg),
                            ],
                        ),
                    )?,
                    color: self.optional(&e, "color", &|l| self.scale(l))?,
                    width: self.optional_length(&e, "width")?,
                    popup_max_height: self.length(&e, "popup_max_height")?,
                    placeholder: self.text_attr(&e, "placeholder", true)?,
                    disabled: self.flag(&e, "disabled")?,
                    is_invalid: self.flag(&e, "is_invalid")?,
                    aria_label: self.text_attr(&e, "aria_label", true)?,
                    file: self.file(),
                    line: at.line,
                    column: at.column,
                }
            }
            "scroll_area" => {
                let flag_or = |name: &str, default: BoolExpr| -> Result<BoolExpr, Error> {
                    if e.attrs.contains_key(name) || e.attrs.contains_key(&format!(":{name}")) {
                        self.flag(&e, name)
                    } else {
                        Ok(default)
                    }
                };
                let shrink = flag_or("auto_shrink", BoolExpr::Literal(true))?;
                Kind::ScrollArea {
                    with_frame: self.choice(&e, "with_frame", "false", &["true", "false"])?
                        == "true",
                    scroll_axes: match self.choice(
                        &e,
                        "scroll_axes",
                        "vertical",
                        &["vertical", "horizontal", "both"],
                    )? {
                        "horizontal" => "horizontal",
                        "both" => "both",
                        _ => "vertical",
                    },
                    max_height: self.optional_length(&e, "max_height")?,
                    min_height: self.optional_length(&e, "min_height")?,
                    auto_shrink: [
                        flag_or("auto_shrink.x", shrink.clone())?,
                        flag_or("auto_shrink.y", shrink)?,
                    ],
                    children: self.children(e.children, &path)?,
                }
            }
            "card" => Kind::Card {
                size: self.value(
                    &e,
                    "size",
                    theme::CardSize::Md,
                    &words(
                        "size",
                        &[
                            ("sm", theme::CardSize::Sm),
                            ("md", theme::CardSize::Md),
                            ("lg", theme::CardSize::Lg),
                        ],
                    ),
                )?,
                children: self.children(e.children, &path)?,
            },
            "separator" => Kind::Separator {
                ratio: self.float(&e, "ratio", 0.0, 1.0, false)?,
            },
            "text" => {
                let click = self.event(&e, "@click")?;
                let double_click = self.event(&e, "@double_click")?;
                let selectable = if e.attrs.contains_key("selectable")
                    || e.attrs.contains_key(":selectable")
                {
                    if click.is_some() || double_click.is_some() {
                        let attr = if e.attrs.contains_key("selectable") {
                            "selectable"
                        } else {
                            ":selectable"
                        };
                        return Err(self.error(
                            &e,
                            attr,
                            "text with @click or @double_click is never selectable; remove selectable",
                        ));
                    }
                    Some(self.flag(&e, "selectable")?)
                } else {
                    None
                };
                Kind::Text {
                    text: self.text(&e, "", e.text.trim())?,
                    style: self.text_style(&e, "")?,
                    selectable,
                    click,
                    double_click,
                }
            }
            "button" => {
                let size = self.value(&e, "size", ButtonSize::Md, &words("size", BUTTON_SIZES))?;
                let variant = self.value(
                    &e,
                    "variant",
                    ButtonVariant::Solid,
                    &words("variant", BUTTON_VARIANTS),
                )?;
                let click = self.event(&e, "@click")?;
                let icon_left = self.icon(&e, "icon_left", true)?;
                let icon_right = self.icon(&e, "icon_right", true)?;
                // An icon-only button must always be named, so its label cannot be none.
                let icon_only =
                    (icon_left.is_some() || icon_right.is_some()) && e.text.trim().is_empty();
                let aria_label = self.text_attr(&e, "aria_label", !icon_only)?;
                if icon_only && aria_label.is_none() {
                    return Err(self.error(
                        &e,
                        "",
                        "a button with only an icon needs aria_label, so screen readers can name it",
                    ));
                }
                Kind::Button {
                    text: self.text(&e, "", e.text.trim())?,
                    size,
                    variant,
                    color: self.optional(&e, "color", &|l| self.scale(l))?,
                    icon_left,
                    icon_right,
                    click,
                    width: self.optional_length(&e, "width")?,
                    disabled: self.flag(&e, "disabled")?,
                    loading: self.flag(&e, "loading")?,
                    aria_label,
                    tooltip: self.text_attr(&e, "tooltip", true)?,
                }
            }
            "icon_button" => {
                let Some(icon) = self.icon(&e, "icon", false)?.map(required) else {
                    return Err(self.error(
                        &e,
                        "",
                        "<icon_button> needs :icon=\"my_icon\" with an icon registered by .bind",
                    ));
                };
                let Some(aria_label) = self.text_attr(&e, "aria_label", false)?.map(required)
                else {
                    return Err(self.error(
                        &e,
                        "",
                        "<icon_button> needs aria_label, so screen readers can name it",
                    ));
                };
                Kind::IconButton {
                    icon,
                    size: self.value(&e, "size", ButtonSize::Md, &words("size", BUTTON_SIZES))?,
                    variant: self.value(
                        &e,
                        "variant",
                        ButtonVariant::Solid,
                        &words("variant", BUTTON_VARIANTS),
                    )?,
                    color: self.optional(&e, "color", &|l| self.scale(l))?,
                    aria_label,
                    tooltip: self.text_attr(&e, "tooltip", true)?,
                    click: self.event(&e, "@click")?,
                }
            }
            "icon" => {
                let Some(icon) = self.icon(&e, "icon", false)?.map(required) else {
                    return Err(self.error(
                        &e,
                        "",
                        "<icon> needs :icon=\"my_icon\" with an icon registered by .bind",
                    ));
                };
                Kind::Icon {
                    icon,
                    box_size: self.length(&e, "box_size")?,
                    icon_size: self.length(&e, "icon_size")?,
                    color: self.optional(&e, "color", &|l| self.color(l))?,
                    aria_label: self.text_attr(&e, "aria_label", true)?,
                }
            }
            "progress" => Kind::Progress {
                value: self.float(&e, "value", 0.0, 1.0, true)?,
                width: self.length(&e, "width")?,
                height: self.length(&e, "height")?,
                aria_label: self.text_attr(&e, "aria_label", true)?,
            },
            "segmented_control" => {
                let model = self.binding(
                    &e,
                    "e-model",
                    self.attr(&e, "e-model", ""),
                    Some(ValueKind::String),
                    true,
                    false,
                )?;
                let at = self.error(&e, "", "");
                let choices = self.choice_children(&e, "segmented_control", &path)?;
                Kind::SegmentedControl {
                    model,
                    choices,
                    disabled: self.flag(&e, "disabled")?,
                    file: self.file(),
                    line: at.line,
                    column: at.column,
                }
            }
            "slider" => {
                let model = self.binding(
                    &e,
                    "e-model",
                    self.attr(&e, "e-model", ""),
                    Some(ValueKind::F32),
                    true,
                    false,
                )?;
                let bound = |name: &str| -> Result<Float, Error> {
                    self.float(&e, name, f32::MIN, f32::MAX, false)?
                        .ok_or_else(|| {
                            self.error(
                                &e,
                                "",
                                format!("<slider> needs '{name}', like egui's Slider range"),
                            )
                        })
                };
                let (min, max) = (bound("min")?, bound("max")?);
                if let (Expr::Const(Num::Lit(lo)), Expr::Const(Num::Lit(hi))) =
                    (&min.expr, &max.expr)
                    && hi <= lo
                {
                    return Err(self.error(
                        &e,
                        &max.attr,
                        format!("'max' is {hi:?}, but must be greater than 'min' ({lo:?})"),
                    ));
                }
                let step = self.float(&e, "step", 0.0, f32::MAX, false)?;
                if let Some(Expr::Const(Num::Lit(v))) = step.as_ref().map(|s| &s.expr)
                    && *v == 0.0
                {
                    return Err(self.error(&e, "step", "'step' must be greater than 0"));
                }
                let at = self.error(&e, "", "");
                Kind::Slider {
                    model,
                    min,
                    max,
                    step,
                    width: self.length(&e, "width")?,
                    disabled: self.flag(&e, "disabled")?,
                    aria_label: self.text_attr(&e, "aria_label", true)?,
                    file: self.file(),
                    line: at.line,
                    column: at.column,
                }
            }
            "text_edit" => {
                let multiline =
                    self.choice(&e, "multiline", "false", &["true", "false"])? == "true";
                let multiline = if multiline {
                    for name in ["input_type", "password_toggle_aria_label", "@submit"] {
                        if let Some(attr) = [name.to_owned(), format!(":{name}")]
                            .into_iter()
                            .find(|a| e.attrs.contains_key(a))
                        {
                            let why = if name == "@submit" {
                                "Enter starts a new line"
                            } else {
                                "passwords are single-line"
                            };
                            return Err(self.error(
                                &e,
                                &attr,
                                format!(
                                    "'{attr}' is not allowed on a multiline <text_edit>: {why}"
                                ),
                            ));
                        }
                    }
                    let at_least_one = |v: u8| {
                        if v >= 1 {
                            Ok(())
                        } else {
                            Err("'rows' must be at least 1".to_owned())
                        }
                    };
                    let rows = self
                        .numeric::<u8>(&e, "rows", &at_least_one, false)?
                        .unwrap_or(Expr::Const(Num::Lit(4)));
                    let max_rows = self.numeric::<u8>(&e, "max_rows", &|_| Ok(()), true)?;
                    if let (Expr::Const(Num::Lit(rows)), Some(Expr::Const(Num::Lit(max)))) =
                        (&rows, &max_rows)
                        && max < rows
                    {
                        let attr = if e.attrs.contains_key("max_rows") {
                            "max_rows"
                        } else {
                            ":max_rows"
                        };
                        return Err(self.error(
                            &e,
                            attr,
                            format!("'max_rows' is {max}, but must be at least 'rows' ({rows})"),
                        ));
                    }
                    Some(Box::new(Multiline { rows, max_rows }))
                } else {
                    for name in ["rows", "max_rows"] {
                        if let Some(attr) = [name.to_owned(), format!(":{name}")]
                            .into_iter()
                            .find(|a| e.attrs.contains_key(a))
                        {
                            return Err(self.error(
                                &e,
                                &attr,
                                format!("'{attr}' needs a multiline <text_edit>; add 'multiline'"),
                            ));
                        }
                    }
                    None
                };
                let size = self.value(
                    &e,
                    "size",
                    TextEditSize::Md,
                    &words(
                        "size",
                        &[
                            ("xs", TextEditSize::Xs),
                            ("sm", TextEditSize::Sm),
                            ("md", TextEditSize::Md),
                            ("lg", TextEditSize::Lg),
                        ],
                    ),
                )?;
                let variant = self.value(
                    &e,
                    "variant",
                    TextEditVariant::Outline,
                    &words(
                        "variant",
                        &[
                            ("subtle", TextEditVariant::Subtle),
                            ("outline", TextEditVariant::Outline),
                            ("flushed", TextEditVariant::Flushed),
                        ],
                    ),
                )?;
                Kind::TextEdit {
                    model: self.binding(
                        &e,
                        "e-model",
                        self.attr(&e, "e-model", ""),
                        Some(ValueKind::String),
                        true,
                        false,
                    )?,
                    size,
                    variant,
                    color: self.optional(&e, "color", &|l| self.scale(l))?,
                    placeholder: self.text_attr(&e, "placeholder", true)?,
                    width: self.optional_length(&e, "width")?,
                    disabled: self.flag(&e, "disabled")?,
                    read_only: self.flag(&e, "read_only")?,
                    is_invalid: self.flag(&e, "is_invalid")?,
                    input_type: self.value(
                        &e,
                        "input_type",
                        InputType::Text,
                        &words(
                            "input_type",
                            &[("text", InputType::Text), ("password", InputType::Password)],
                        ),
                    )?,
                    password_toggle_aria_label: self.text_attr(
                        &e,
                        "password_toggle_aria_label",
                        true,
                    )?,
                    aria_label: self.text_attr(&e, "aria_label", true)?,
                    multiline,
                    autofocus: self.choice(&e, "autofocus", "false", &["true", "false"])? == "true",
                    submit: self.event(&e, "@submit")?,
                    cancel: self.event(&e, "@cancel")?,
                    blur: self.event(&e, "@blur")?,
                }
            }
            "switch" => Kind::Switch {
                model: self.binding(
                    &e,
                    "e-model",
                    self.attr(&e, "e-model", ""),
                    Some(ValueKind::Bool),
                    true,
                    false,
                )?,
                size: self.value(
                    &e,
                    "size",
                    "md",
                    &words("size", &[("sm", "sm"), ("md", "md"), ("lg", "lg")]),
                )?,
                color: self.optional(&e, "color", &|l| self.scale(l))?,
                disabled: self.flag(&e, "disabled")?,
                aria_label: self.text_attr(&e, "aria_label", true)?,
            },
            "checkbox" => Kind::Checkbox {
                model: self.binding(
                    &e,
                    "e-model",
                    self.attr(&e, "e-model", ""),
                    Some(ValueKind::Bool),
                    true,
                    false,
                )?,
                label: self.text(&e, "", e.text.trim())?,
                label_style: {
                    if e.text.trim().is_empty()
                        && let Some(attr) = e
                            .attrs
                            .keys()
                            .find(|a| a.trim_start_matches(':').starts_with("label_style."))
                    {
                        return Err(self.error(
                            &e,
                            attr,
                            format!(
                                "'{attr}' styles the checkbox's text, so it needs text content"
                            ),
                        ));
                    }
                    self.text_style(&e, "label_style.")?
                },
                size: self.value(
                    &e,
                    "size",
                    "md",
                    &words("size", &[("sm", "sm"), ("md", "md"), ("lg", "lg")]),
                )?,
                color: self.optional(&e, "color", &|l| self.scale(l))?,
                disabled: self.flag(&e, "disabled")?,
                indeterminate: self.flag(&e, "indeterminate")?,
                aria_label: self.text_attr(&e, "aria_label", true)?,
            },
            "field" => self.field(e, &path)?,
            "form" => self.form(e, &path, key)?,
            "dialog" | "drawer" => self.modal(e, &path)?,
            _ => unreachable!(),
        };
        Ok(kind)
    }
    /// The `Style` field attributes `e` writes, in the order `schema` applies them.
    fn style_sets(&self, e: &Element, schema: &dyn StyleNames) -> Result<StyleSets, Error> {
        let mut written: Vec<(usize, Ty, &str)> = vec![];
        for attr in e.attrs.keys() {
            let name = attr.trim_start_matches(':');
            if let Some((index, ty)) = schema.find(name)
                && !written.iter().any(|(i, ..)| *i == index)
            {
                written.push((index, ty, name));
            }
        }
        written.sort_by_key(|(index, ..)| *index);
        written
            .into_iter()
            .map(|(index, ty, name)| {
                let expr = match ty {
                    Ty::Length => self.length(e, name)?.map(StyleExpr::Length),
                    Ty::U8 => self
                        .numeric::<u8>(e, name, &|_| Ok(()), false)?
                        .map(StyleExpr::U8),
                    Ty::I8 => self
                        .numeric::<i8>(e, name, &|_| Ok(()), false)?
                        .map(StyleExpr::I8),
                    Ty::Color => self
                        .optional(e, name, &|l| self.color(l))?
                        .map(StyleExpr::Color),
                    Ty::Align => self
                        .optional(
                            e,
                            name,
                            &words(
                                name,
                                &[
                                    ("min", egui::Align::Min),
                                    ("center", egui::Align::Center),
                                    ("max", egui::Align::Max),
                                ],
                            ),
                        )?
                        .map(StyleExpr::Align),
                };
                Ok((index, expr.expect("the attribute is written")))
            })
            .collect()
    }
    /// `<text>`'s styling attributes under `prefix`: `""` for text itself, or a nested
    /// style's field name such as `"label_style."`. Attributes the tag does not list are
    /// rejected before this, so absent ones read as unset.
    fn text_style(&self, e: &Element, prefix: &str) -> Result<TextStyle, Error> {
        let name = |n: &str| format!("{prefix}{n}");
        Ok(TextStyle {
            size: self.optional(
                e,
                &name("size"),
                &words(
                    &name("size"),
                    &[
                        ("xxs", TextSize::Xxs),
                        ("xs", TextSize::Xs),
                        ("sm", TextSize::Sm),
                        ("md", TextSize::Md),
                        ("lg", TextSize::Lg),
                        ("xl", TextSize::Xl),
                        ("heading", TextSize::Heading),
                    ],
                ),
            )?,
            font_weight: self.optional(
                e,
                &name("font_weight"),
                &words(&name("font_weight"), FONT_WEIGHTS),
            )?,
            color: self.optional(e, &name("color"), &|l| self.color(l))?,
            underline: self.flag(e, &name("underline"))?,
            strikethrough: self.flag(e, &name("strikethrough"))?,
            truncate: self.flag(e, &name("truncate"))?,
            font_family: self.text_attr(e, &name("font_family"), false)?,
        })
    }
    /// A bool attribute that defaults to `default` when unwritten.
    fn flag_or(&self, e: &Element, name: &str, default: bool) -> Result<BoolExpr, Error> {
        if e.attrs.contains_key(name) || e.attrs.contains_key(&format!(":{name}")) {
            self.flag(e, name)
        } else {
            Ok(BoolExpr::Literal(default))
        }
    }
    /// `<dialog>` and `<drawer>`: an `e-model` bool that opens them, the `#header`,
    /// default (body) and `#footer` slots, and a title or aria_label naming them.
    fn modal(&mut self, mut e: Element, path: &str) -> Result<Kind, Error> {
        let tag = e.tag.clone();
        if !e.attrs.contains_key("e-model") {
            return Err(self.error(
                &e,
                "",
                format!(
                    "<{tag}> needs e-model, the bool that opens it and that closing sets to false"
                ),
            ));
        }
        let model = self.binding(
            &e,
            "e-model",
            self.attr(&e, "e-model", ""),
            Some(ValueKind::Bool),
            true,
            false,
        )?;
        let title = self.text_attr(&e, "title", true)?;
        let aria_label = self.text_attr(&e, "aria_label", true)?;
        let close_aria_label = self.text_attr(&e, "close_aria_label", true)?;
        let written = |name: &str| {
            [name.to_owned(), format!(":{name}")]
                .into_iter()
                .find(|a| e.attrs.contains_key(a))
        };
        if title.is_none() && close_aria_label.is_some() {
            let attr = written("close_aria_label").expect("written");
            return Err(self.error(
                &e,
                &attr,
                "'close_aria_label' names the close button that 'title' draws, so it needs 'title'; a #header draws its own buttons",
            ));
        }
        let kind = if tag == "dialog" {
            ModalKind::Dialog {
                width: self.optional_length(&e, "width")?,
                height: self.optional_length(&e, "height")?,
            }
        } else {
            ModalKind::Drawer {
                side: self.value(
                    &e,
                    "side",
                    Side::Right,
                    &words("side", &[("left", Side::Left), ("right", Side::Right)]),
                )?,
                width: self.length(&e, "width")?,
                animation_duration: self.length(&e, "animation_duration")?,
            }
        };
        let close_on_escape = self.flag_or(&e, "close_on_escape", true)?;
        let close_on_backdrop = self.flag_or(&e, "close_on_backdrop", true)?;
        let backdrop_color = self.optional(&e, "backdrop_color", &|l| self.color(l))?;
        let at = self.error(&e, "", "");
        let title_attr = written("title");
        let mut slots = self.fill_slots(
            &mut e,
            &["default".into(), "header".into(), "footer".into()],
            &|name| format!("<{tag}> has no slot '{name}'; its slots are header, default (its body) and footer"),
        )?;
        let header = slots.remove("header");
        if let (Some(_), Some(attr)) = (&header, title_attr) {
            return Err(self.error(
                &e,
                &attr,
                format!("<{tag}> takes either 'title', which draws the standard header, or a #header, not both"),
            ));
        }
        if title.is_none() && aria_label.is_none() {
            return Err(Error {
                message: format!(
                    "<{tag}> needs a name for screen readers: 'title', or with a #header, 'aria_label'"
                ),
                ..at
            });
        }
        self.modals += 1;
        let mut section = |name: &str| -> Result<Vec<Node>, Error> {
            let elements = if name == "header" {
                header.clone().unwrap_or_default()
            } else {
                slots.remove(name).unwrap_or_default()
            };
            self.children(elements, &format!("{path}#{name}"))
        };
        let result =
            (|| Ok::<_, Error>((section("header")?, section("default")?, section("footer")?)))();
        self.modals -= 1;
        let (header, body, footer) = result?;
        Ok(Kind::Modal(Box::new(ModalNode {
            model,
            kind,
            title,
            close_aria_label,
            aria_label,
            close_on_escape,
            close_on_backdrop,
            backdrop_color,
            header,
            body,
            footer,
        })))
    }
    /// `<form @submit="save">`: its fields validate with registered validators, and
    /// `$submit` and `$reset` inside it, or `$submit.<id>` anywhere, request a submit
    /// or reset. `@submit` runs once every field passes; `@reset` lets Rust restore
    /// the draft, since the state is the draft.
    fn form(&mut self, e: Element, path: &str, key: &str) -> Result<Kind, Error> {
        if self.form.is_some() {
            return Err(self.error(
                &e,
                "",
                "<form> cannot be inside another <form>; each field belongs to one form",
            ));
        }
        let submit_on_enter = self.flag_or(&e, "submit_on_enter", true)?;
        let submit = self.event(&e, "@submit")?;
        let reset = self.event(&e, "@reset")?;
        let key = egui::Id::unique(key);
        self.form = Some((self.scopes.len().checked_sub(1), key));
        let children = self.children(e.children, path);
        self.form = None;
        Ok(Kind::Form {
            key,
            submit_on_enter,
            submit,
            reset,
            children: children?,
        })
    }
    /// A field's `validate`: a registered validator, or `alias.name` for a row's.
    fn validator(&self, e: &Element) -> Result<Option<Ref>, Error> {
        let Some(a) = e.attrs.get("validate") else {
            return Ok(None);
        };
        if self.form.is_none() && !self.checking_unused {
            return Err(self.error(
                e,
                "validate",
                "'validate' reports the field's error to its form, so the <field> belongs inside <form>",
            ));
        }
        let name = a.value.trim();
        let found = if let Some((alias, field)) = name.split_once('.') {
            let (depth, list) = self.row_list(e, "validate", alias)?;
            list.validators
                .get(field)
                .map(|&index| Ref::Row { depth, index })
        } else {
            self.registry.validators.get(name).map(|i| Ref::Root(*i))
        };
        found
            .map(Some)
            .ok_or_else(|| self.error(e, "validate", format!("unknown validator '{name}'")))
    }
    /// `<field label="Name"><text_edit e-model="name" /></field>`: a label and exactly one
    /// control, which is drawn every pass so the field always has its response.
    fn field(&mut self, mut e: Element, path: &str) -> Result<Kind, Error> {
        let Some(label) = self.text_attr(&e, "label", false)? else {
            return Err(self.error(&e, "", "<field> needs 'label', the text naming its control"));
        };
        let direction = self.value(
            &e,
            "direction",
            FieldDirection::Horizontal,
            &words(
                "direction",
                &[
                    ("horizontal", FieldDirection::Horizontal),
                    ("vertical", FieldDirection::Vertical),
                ],
            ),
        )?;
        let label_width = self.length(&e, "label_width")?;
        if label_width.is_some() && matches!(direction, Expr::Const(FieldDirection::Vertical)) {
            let attr = if e.attrs.contains_key("label_width") {
                "label_width"
            } else {
                ":label_width"
            };
            return Err(self.error(
                &e,
                attr,
                "'label_width' only applies to a horizontal <field>; a vertical label sits above its control",
            ));
        }
        let label_style = self.text_style(&e, "label_style.")?;
        const CONTROLS: &[&str] = &[
            "text_edit",
            "select",
            "slider",
            "switch",
            "checkbox",
            "segmented_control",
        ];
        if e.children.len() != 1 {
            return Err(self.error(
                &e,
                "",
                format!(
                    "<field> holds exactly one control, such as <text_edit>, but has {} elements",
                    e.children.len()
                ),
            ));
        }
        let control = e.children.pop().expect("one child");
        if !CONTROLS.contains(&control.tag.as_str()) && !control.tag.starts_with("x-") {
            return Err(self.error(
                &control,
                "",
                format!(
                    "<field> labels a control: one of {} or a Rust widget (x- tag), not <{}>",
                    CONTROLS.join(", "),
                    control.tag
                ),
            ));
        }
        if let Some(attr) = ["e-if", "e-else-if", "e-else", "e-for"]
            .into_iter()
            .find(|a| control.attrs.contains_key(*a))
        {
            return Err(self.error(
                &control,
                attr,
                format!("a field's control is always drawn, so it takes no {attr}; put it on the <field>"),
            ));
        }
        let validate = self.validator(&e)?;
        let control = self.node(control, format!("{path}/0"), false)?;
        Ok(Kind::Field {
            validate,
            label,
            direction,
            label_width,
            label_style,
            control: Box::new(control),
        })
    }
    /// The choices of a segmented_control or select: `<choice>` elements, possibly
    /// repeated or conditional, and `<template>` elements grouping them.
    fn choice_children(
        &mut self,
        e: &Element,
        owner: &'static str,
        path: &str,
    ) -> Result<Vec<Node>, Error> {
        fn has_choice(elements: &[Element]) -> bool {
            elements
                .iter()
                .any(|c| c.tag == "choice" || (c.tag == "template" && has_choice(&c.children)))
        }
        if !has_choice(&e.children) {
            return Err(self.error(
                e,
                "",
                format!("<{owner}> needs at least one <choice value=\"...\">"),
            ));
        }
        // Constant values of unconditional choices are checked now; the rest when drawn.
        fn constants<'e>(elements: &'e [Element], out: &mut Vec<&'e Element>) {
            for child in elements {
                if ["e-for", "e-if", "e-else-if", "e-else"]
                    .iter()
                    .any(|d| child.attrs.contains_key(*d))
                {
                    continue;
                }
                match child.tag.as_str() {
                    "choice" => out.push(child),
                    "template" => constants(&child.children, out),
                    _ => {}
                }
            }
        }
        let mut fixed = vec![];
        constants(&e.children, &mut fixed);
        let mut seen: Vec<&str> = vec![];
        for choice in fixed {
            if let Some(value) = choice.attrs.get("value")
                && !value.value.contains("{{")
            {
                if seen.contains(&value.value.as_str()) {
                    return Err(self.error(
                        choice,
                        "value",
                        format!("duplicate choice value '{}'", value.value),
                    ));
                }
                seen.push(&value.value);
            }
        }
        let outer = self.choices.replace(owner);
        let result = self.children(e.children.clone(), path);
        self.choices = outer;
        result
    }
    /// `<x-name>` or `<x-alias.name>`: a registered Rust widget, its props, events and slots.
    fn widget(&mut self, mut e: Element, path: &str) -> Result<Kind, Error> {
        let name = &e.tag["x-".len()..];
        let (widget, names) = if let Some((alias, field)) = name.split_once('.') {
            let (depth, list) = self.row_list(&e, "", alias)?;
            let Some(names) = list.widgets.get(field) else {
                return Err(self.error(
                    &e,
                    "",
                    format!("unknown row widget '{field}' for '{alias}'; register it on the list's rows with .widget(\"{field}\", ...)"),
                ));
            };
            (
                Ref::Row {
                    depth,
                    index: names.index,
                },
                names.clone(),
            )
        } else {
            let Some(names) = self.registry.widgets.get(name) else {
                return Err(self.error(
                    &e,
                    "",
                    format!(
                        "unknown Rust widget '{name}'; register it with .widget(\"{name}\", ...)"
                    ),
                ));
            };
            (Ref::Root(names.index), names.clone())
        };
        const COMMON: &[&str] = &[
            "id",
            "visible",
            ":visible",
            "disabled",
            ":disabled",
            "tooltip",
            ":tooltip",
            "@click",
            "@double_click",
            "@secondary_click",
        ];
        for attr in e.attrs.keys() {
            let prop = attr.strip_prefix(':').unwrap_or(attr);
            if !COMMON.contains(&attr.as_str())
                && !names.props.iter().any(|(name, _, _)| name == prop)
            {
                let declared: Vec<&str> = names.props.iter().map(|(n, _, _)| n.as_str()).collect();
                let hint = if declared.is_empty() {
                    "it declares no props".to_owned()
                } else {
                    format!("its props are {}", declared.join(", "))
                };
                return Err(self.error(
                    &e,
                    attr,
                    format!("unknown attribute '{attr}' on <{}>; {hint}", e.tag),
                ));
            }
        }
        self.bare(&e, &|attr| {
            ["visible", "disabled"].contains(&attr)
                || names
                    .props
                    .iter()
                    .any(|(name, kind, _)| name == attr && *kind == ValueKind::Bool)
        })?;
        let mut props = vec![];
        for (name, kind, optional) in &names.props {
            let (name, optional) = (name.as_str(), *optional);
            if !e.attrs.contains_key(name) && !e.attrs.contains_key(&format!(":{name}")) {
                if optional {
                    props.push(None);
                    continue;
                }
                return Err(self.error(
                    &e,
                    "",
                    format!("<{}> needs prop '{name}' ({kind})", e.tag),
                ));
            }
            let written = "a written prop";
            props.push(Some(match kind {
                ValueKind::String => {
                    WidgetProp::Text(self.text_attr(&e, name, optional)?.expect(written))
                }
                ValueKind::Bool => WidgetProp::Bool(self.flag(&e, name)?),
                ValueKind::I8 => WidgetProp::I8(
                    self.numeric(&e, name, &|_| Ok(()), optional)?
                        .expect(written),
                ),
                ValueKind::U8 => WidgetProp::U8(
                    self.numeric(&e, name, &|_| Ok(()), optional)?
                        .expect(written),
                ),
                ValueKind::I32 => WidgetProp::I32(
                    self.numeric(&e, name, &|_| Ok(()), optional)?
                        .expect(written),
                ),
                ValueKind::I64 => WidgetProp::I64(
                    self.numeric(&e, name, &|_| Ok(()), optional)?
                        .expect(written),
                ),
                ValueKind::F32 => WidgetProp::F32(
                    self.numeric(&e, name, &|_| Ok(()), optional)?
                        .expect(written),
                ),
                ValueKind::Icon => WidgetProp::Icon(self.icon(&e, name, optional)?.expect(written)),
            }));
        }
        let tag = e.tag.clone();
        let no_slot = |slot: &str| {
            if names.slots.is_empty() {
                format!("<{tag}> takes no content; the widget declares no slots")
            } else {
                format!(
                    "<{tag}> has no slot '{slot}'; its slots are {}",
                    names.slots.join(", ")
                )
            }
        };
        let mut filled = self.fill_slots(&mut e, &names.slots, &no_slot)?;
        let mut slots = vec![];
        for slot in &names.slots {
            if let Some(children) = filled.remove(slot) {
                let content = self.children(children, &format!("{path}/#{slot}"))?;
                slots.push((slot.clone(), content));
            }
        }
        Ok(Kind::Widget {
            widget,
            tag,
            props,
            slots,
            disabled: self.flag(&e, "disabled")?,
            tooltip: self.text_attr(&e, "tooltip", true)?,
            click: self.event(&e, "@click")?,
            double_click: self.event(&e, "@double_click")?,
            secondary_click: self.event(&e, "@secondary_click")?,
        })
    }
    /// A color: a `$theme` path, or in a `:` attribute a `Color32` prop.
    fn color(&self, leaf: Leaf) -> Result<ThemeColor, String> {
        match (leaf, leaf_prop(self, leaf)) {
            (_, Some((_, PropValue::Color(c)))) => Ok(*c),
            (Leaf::Name(n), Some((ty, _))) => {
                Err(format!("prop '{n}' is {}, not Color32", ty.describe()))
            }
            _ => color(leaf),
        }
    }
    /// A color scale: a `$theme` path, or in a `:` attribute a `Color` prop.
    fn scale(&self, leaf: Leaf) -> Result<ThemeScale, String> {
        match (leaf, leaf_prop(self, leaf)) {
            (_, Some((_, PropValue::Scale(c)))) => Ok(*c),
            (Leaf::Name(n), Some((ty, _))) => {
                Err(format!("prop '{n}' is {}, not Color", ty.describe()))
            }
            _ => color_scale(leaf),
        }
    }
    /// `<Name ...>` for an imported file: checks the props and slots it is given, then
    /// compiles the file's root in a frame of its own.
    fn instance(&mut self, mut e: Element, path: String, unit: usize) -> Result<Node, Error> {
        let caller = self.frame;
        let chain = &self.frames[caller].chain;
        if let Some(start) = chain.iter().position(|u| *u == unit) {
            let names: Vec<&str> = chain[start..]
                .iter()
                .chain([&unit])
                .map(|u| self.bundle.units[*u].name.as_str())
                .collect();
            return Err(self.error(
                &e,
                "",
                format!(
                    "<{}> draws itself: {}; a component cannot contain itself, directly or through others",
                    e.tag,
                    names.join(" → ")
                ),
            ));
        }
        if chain.len() >= MAX_DEPTH {
            return Err(self.error(
                &e,
                "",
                format!("components nest more than {MAX_DEPTH} deep"),
            ));
        }
        self.instances += 1;
        if self.instances > MAX_INSTANCES {
            return Err(self.error(
                &e,
                "",
                format!("the template expands to more than {MAX_INSTANCES} component instances"),
            ));
        }
        self.used.insert(unit);
        let decls: Vec<(String, PropTy<'r>, Option<PropValue<'r>>)> = self.units[unit]
            .props
            .iter()
            .map(|p| (p.name.clone(), p.ty, p.default.clone()))
            .collect();
        for name in e.attrs.keys() {
            if ["id", "visible", ":visible"].contains(&name.as_str()) {
                continue;
            }
            if name.starts_with('@') {
                return Err(self.error(
                    &e,
                    name,
                    format!("<{}> has no events; pass a handler to one of its fn() props instead, such as :on_click=\"handler\"", e.tag),
                ));
            }
            let prop = name.strip_prefix(':').unwrap_or(name);
            if !decls.iter().any(|(n, ..)| n == prop) {
                let known: Vec<_> = decls.iter().map(|(n, ..)| n.as_str()).collect();
                return Err(self.error(
                    &e,
                    name,
                    if known.is_empty() {
                        format!("<{}> takes no props", e.tag)
                    } else {
                        format!(
                            "<{}> has no prop '{prop}'; it takes {}",
                            e.tag,
                            known.join(", ")
                        )
                    },
                ));
            }
        }
        self.bare(&e, &|attr| {
            attr == "visible"
                || decls.iter().any(|(name, ty, _)| {
                    name == attr
                        && matches!(
                            ty,
                            PropTy::Value {
                                kind: ValueKind::Bool,
                                writable: false
                            }
                        )
                })
        })?;
        let mut props = HashMap::new();
        for (name, ty, default) in decls {
            let value = match self.prop_arg(&e, &name, ty)? {
                Some(value) => value,
                None => default.ok_or_else(|| {
                    self.error(
                        &e,
                        "",
                        format!("<{}> needs prop '{name}' ({})", e.tag, ty.describe()),
                    )
                })?,
            };
            props.insert(name, (ty, value));
        }
        let slots = self.slot_contents(&mut e, unit)?;
        let visible = if e.attrs.contains_key("visible") || e.attrs.contains_key(":visible") {
            Some(self.flag(&e, "visible")?)
        } else {
            None
        };
        let caller_prefix = self.frames[caller].prefix.clone();
        let own_id = e.attrs.get("id").map(|a| a.value.clone());
        if let Some(id) = &own_id
            && (id.trim().is_empty() || !self.frames[caller].ids.insert(id.clone()))
        {
            return Err(self.error(&e, "id", "id must be nonempty and unique within its file"));
        }
        // An instance that is itself a component's root keeps that component's id.
        let inherited = self.frames[caller].root.take();
        let (prefix, root) = match &own_id {
            Some(id) => (
                format!("{caller_prefix}{id}."),
                inherited.or_else(|| {
                    Some((
                        format!("{caller_prefix}{id}"),
                        format!("id:{caller_prefix}{id}:{}", e.tag),
                    ))
                }),
            ),
            None => (format!("{caller_prefix}@{path}."), inherited),
        };
        let usage = Usage {
            frame: caller,
            offset: e.offset,
            tag: e.tag.clone(),
            path: path.clone(),
        };
        let mut chain = self.frames[caller].chain.clone();
        chain.push(unit);
        let root_element = self.bundle.units[unit].doc.root.clone();
        self.push_frame(unit, props, slots, Some(usage), prefix, chain, root);
        let node = self.component_root(root_element, format!("{path}/c"));
        self.frames.pop();
        self.frame = caller;
        let mut node = node?;
        if let Some(visible) = visible {
            add_visible(&mut node, visible);
        }
        Ok(node)
    }
    /// The value an instance passes for one prop, or `None` when it passes none.
    fn prop_arg(
        &self,
        e: &Element,
        name: &str,
        ty: PropTy<'r>,
    ) -> Result<Option<PropValue<'r>>, Error> {
        let dynamic = format!(":{name}");
        let (attr, value, is_dynamic) = match (e.attrs.get(name), e.attrs.get(&dynamic)) {
            (Some(_), Some(_)) => {
                return Err(self.error(
                    e,
                    &dynamic,
                    format!("cannot combine {name} and {dynamic}"),
                ));
            }
            (Some(a), None) => (name.to_owned(), a.value.clone(), false),
            (None, Some(a)) => (dynamic.clone(), a.value.trim().to_owned(), true),
            (None, None) => return Ok(None),
        };
        let fail = |message: String| Err(self.error(e, &attr, message));
        let needs_name = |what: &str| {
            Err(self.error(
                e,
                &attr,
                format!(
                    "'{name}' is {}; pass {what} with {dynamic}=\"...\"",
                    ty.describe()
                ),
            ))
        };
        // A whole `:` value as one leaf; conditional values are computed in Rust.
        fn single<'s>(
            c: &Compiler,
            e: &Element,
            attr: &str,
            name: &str,
            src: &'s str,
        ) -> Result<Leaf<'s>, Error> {
            match leaf(src) {
                Some((l, rest)) if rest.trim().is_empty() => Ok(l),
                _ => Err(c.error(
                    e,
                    attr,
                    format!("pass {name} a single value; compute choices in a Rust bind and pass its name"),
                )),
            }
        }
        let single = |src| single(self, e, &attr, name, src);
        let from_scalar = |s: Scalar| match s {
            Scalar::Ref(r) => PropValue::Ref(r),
            Scalar::Lit(v) => PropValue::Lit(v),
            Scalar::Text(t) => PropValue::Text(t),
            Scalar::Bool(b) => PropValue::Bool(b),
        };
        Ok(Some(match ty {
            PropTy::Value {
                kind,
                writable: true,
            } => {
                if !is_dynamic {
                    return needs_name("a writable binding, row binding or &mut prop");
                }
                PropValue::Ref(self.binding(e, &attr, &value, Some(kind), true, false)?)
            }
            PropTy::Value {
                kind: ValueKind::Bool,
                ..
            } => {
                if is_dynamic {
                    PropValue::Bool(self.condition(e, &attr)?)
                } else {
                    match value.trim() {
                        "true" => PropValue::Bool(BoolExpr::Literal(true)),
                        "false" => PropValue::Bool(BoolExpr::Literal(false)),
                        _ => {
                            return fail(format!(
                                "'{name}' is bool; write true or false, or {dynamic}=\"condition\""
                            ));
                        }
                    }
                }
            }
            PropTy::Value {
                kind: ValueKind::String,
                ..
            } => {
                if !is_dynamic {
                    PropValue::Text(self.text(e, &attr, &value)?)
                } else {
                    match single(&value)? {
                        Leaf::Word(w) => PropValue::Text(self.text(e, &attr, &unescape(w))?),
                        Leaf::Name(n) => from_scalar(self.scalar(
                            e,
                            &attr,
                            n,
                            Some(ValueKind::String),
                            false,
                            false,
                        )?),
                        Leaf::Theme(w) | Leaf::Number(w) => {
                            return fail(format!("'{w}' is not text; quote it: '{w}'"));
                        }
                    }
                }
            }
            PropTy::Value {
                kind: ValueKind::Icon,
                ..
            } => {
                if !is_dynamic {
                    return needs_name("an icon binding");
                }
                PropValue::Ref(self.binding(
                    e,
                    &attr,
                    &value,
                    Some(ValueKind::Icon),
                    false,
                    false,
                )?)
            }
            PropTy::Value { kind, .. } => {
                let raw = if is_dynamic {
                    match single(&value)? {
                        Leaf::Name(n) => {
                            return Ok(Some(from_scalar(self.scalar(
                                e,
                                &attr,
                                n,
                                Some(kind),
                                false,
                                false,
                            )?)));
                        }
                        Leaf::Number(n) => n.to_owned(),
                        Leaf::Word(w) | Leaf::Theme(w) => {
                            return fail(format!("'{w}' is not a number; write numbers unquoted"));
                        }
                    }
                } else {
                    value.trim().to_owned()
                };
                PropValue::Lit(number_value(kind, &raw).map_err(|m| self.error(e, &attr, m))?)
            }
            PropTy::Scale => {
                let l = if is_dynamic {
                    single(&value)?
                } else {
                    Leaf::Theme(value.trim())
                };
                PropValue::Scale(self.scale(l).map_err(|m| self.error(e, &attr, m))?)
            }
            PropTy::Color => {
                let l = if is_dynamic {
                    single(&value)?
                } else {
                    Leaf::Theme(value.trim())
                };
                PropValue::Color(self.color(l).map_err(|m| self.error(e, &attr, m))?)
            }
            PropTy::Handler => {
                if !is_dynamic {
                    return needs_name("a handler");
                }
                PropValue::Handler(self.action(e, &attr, &value)?)
            }
            PropTy::Row(want) => {
                if !is_dynamic {
                    return needs_name("a loop alias or Row prop");
                }
                let (depth, names) = self.row_list(e, &attr, &value)?;
                if !std::ptr::eq(names, want) {
                    return fail(format!(
                        "'{value}' is a row of list '{}', but '{name}' is Row<{}>",
                        names.path, want.path
                    ));
                }
                PropValue::Row { depth, names }
            }
            PropTy::List(want) => {
                if !is_dynamic {
                    return needs_name("a list");
                }
                let (list, names) = self.list_ref(e, &attr, &value)?;
                if !std::ptr::eq(names, want) {
                    return fail(format!(
                        "'{value}' is list '{}', but '{name}' is List<{}>",
                        names.path, want.path
                    ));
                }
                PropValue::List { list, names }
            }
        }))
    }
    /// Splits an instance's children into the slots they fill: `<template #name>` fills
    /// `name`, and everything else fills `default`.
    fn slot_contents(
        &self,
        e: &mut Element,
        unit: usize,
    ) -> Result<HashMap<String, Vec<Element>>, Error> {
        let declared = self.units[unit].slots.clone().unwrap_or_default();
        let tag = e.tag.clone();
        self.fill_slots(e, &declared, &|name| self.no_slot(&tag, unit, name))
    }
    /// Splits a tag's children by the slot they fill: `<template #x>` fills `x`, and other
    /// children fill `default`. `no_slot` explains a slot that is not in `declared`.
    fn fill_slots(
        &self,
        e: &mut Element,
        declared: &[String],
        no_slot: &dyn Fn(&str) -> String,
    ) -> Result<HashMap<String, Vec<Element>>, Error> {
        if !e.text.trim().is_empty() {
            return Err(self.error(
                e,
                "",
                format!(
                    "text inside <{}> belongs in an element, such as <text>",
                    e.tag
                ),
            ));
        }
        let mut slots: HashMap<String, Vec<Element>> = HashMap::new();
        let mut loose = vec![];
        for child in std::mem::take(&mut e.children) {
            let named: Vec<String> = child
                .attrs
                .keys()
                .filter(|k| k.starts_with('#'))
                .cloned()
                .collect();
            let Some(attr) = named.first() else {
                loose.push(child);
                continue;
            };
            if child.tag != "template" {
                return Err(self.error(
                    &child,
                    attr,
                    format!("{attr} belongs on a <template> directly inside <{}>", e.tag),
                ));
            }
            if let Some(other) = child.attrs.keys().find(|k| *k != attr) {
                return Err(self.error(
                    &child,
                    other,
                    format!("<template {attr}> takes no other attributes"),
                ));
            }
            if !child.text.trim().is_empty() {
                return Err(self.error(
                    &child,
                    "",
                    "text inside a slot belongs in an element, such as <text>",
                ));
            }
            let name = attr[1..].to_owned();
            if !declared.contains(&name) {
                return Err(self.error(&child, attr, no_slot(&name)));
            }
            if slots.contains_key(&name) {
                return Err(self.error(&child, attr, format!("slot '{name}' is filled twice")));
            }
            slots.insert(name, child.children);
        }
        if let Some(first) = loose.first() {
            if !declared.iter().any(|s| s == "default") {
                return Err(self.error(first, "", no_slot("default")));
            }
            if slots.contains_key("default") {
                return Err(self.error(
                    first,
                    "",
                    "the default slot is filled by <template #default>, so other content cannot fill it too",
                ));
            }
            slots.insert("default".into(), loose);
        }
        Ok(slots)
    }
    fn no_slot(&self, tag: &str, unit: usize, name: &str) -> String {
        match &self.units[unit].slots {
            Some(slots) if !slots.is_empty() => {
                format!(
                    "<{tag}> has no slot '{name}'; its slots are {}",
                    slots.join(", ")
                )
            }
            _ => format!("<{tag}> takes no content; its file declares no slots with define Slots"),
        }
    }
    /// `<slot>` in a component: the caller's content for that slot, compiled where the
    /// caller wrote it, or the slot's own children when the caller gives none.
    fn slot(&mut self, e: Element, path: String) -> Result<Node, Error> {
        let frame = self.frame;
        let unit = self.frames[frame].unit;
        if unit == 0 {
            return Err(self.error(
                &e,
                "",
                "<slot> belongs in imported files; the root file has no caller to fill it",
            ));
        }
        for name in e.attrs.keys() {
            if !["name", "visible", ":visible"].contains(&name.as_str()) {
                return Err(self.error(&e, name, format!("unknown attribute '{name}' on <slot>")));
            }
        }
        self.bare(&e, &|name| name == "visible")?;
        let name = self.attr(&e, "name", "default").to_owned();
        if !self.units[unit]
            .slots
            .as_ref()
            .is_some_and(|s| s.contains(&name))
        {
            return Err(self.error(
                &e,
                "name",
                format!("slot '{name}' is not declared; add it to define Slots"),
            ));
        }
        if self.scopes.len() > self.frames[frame].base {
            return Err(self.error(
                &e,
                "",
                "a slot cannot be inside e-for in its component, which would draw the caller's content once per row",
            ));
        }
        if !self.frames[frame].drawn.insert(name.clone()) {
            return Err(self.error(
                &e,
                "",
                format!("slot '{name}' is drawn twice; draw each slot once"),
            ));
        }
        let visible = if e.attrs.contains_key("visible") || e.attrs.contains_key(":visible") {
            Some(self.flag(&e, "visible")?)
        } else {
            None
        };
        self.frames[frame].root = None;
        let children = match self.frames[frame].slots.remove(&name) {
            Some(content) => {
                let usage = self.frames[frame]
                    .usage
                    .as_ref()
                    .expect("filled slots have a caller");
                let (caller, base) = (usage.frame, format!("{}/s:{name}", usage.path));
                self.frame = caller;
                let children = self.children(content, &base);
                self.frame = frame;
                children?
            }
            None => self.children(e.children, &path)?,
        };
        Ok(Node {
            key: format!("path:{path}:slot"),
            explicit_id: None,
            visible,
            style: vec![],
            kind: Kind::Fragment { children },
        })
    }
    /// Compiles a component no file draws, with placeholder props, so its mistakes are
    /// reported before it is used. The result is discarded.
    fn check_unused(&mut self, unit: usize) -> Result<(), Error> {
        let gray = scale("gray").expect("gray is a scale");
        let props = self.units[unit]
            .props
            .iter()
            .map(|p| {
                let value = match p.ty {
                    PropTy::Value { .. } => PropValue::Ref(Ref::Root(0)),
                    PropTy::Scale => PropValue::Scale(ThemeScale(gray)),
                    PropTy::Color => PropValue::Color(ThemeColor::Scale(gray, |c| c.l0)),
                    PropTy::Handler => PropValue::Handler(Ref::Root(0)),
                    PropTy::Row(names) => PropValue::Row { depth: 0, names },
                    PropTy::List(names) => PropValue::List {
                        list: Ref::Root(names.index),
                        names,
                    },
                };
                (p.name.clone(), (p.ty, value))
            })
            .collect();
        self.used.insert(unit);
        self.checking_unused = true;
        let root = self.bundle.units[unit].doc.root.clone();
        self.push_frame(
            unit,
            props,
            HashMap::new(),
            None,
            "?.".into(),
            vec![unit],
            None,
        );
        let result = self.component_root(root, "?".into());
        self.checking_unused = false;
        self.frames.pop();
        result.map(|_| ())
    }
}
/// The prop a `:` attribute's bare name refers to, if it is one.
fn leaf_prop<'c, 'r>(
    compiler: &'c Compiler<'r>,
    leaf: Leaf,
) -> Option<&'c (PropTy<'r>, PropValue<'r>)> {
    match leaf {
        Leaf::Name(n) => compiler.current().props.get(n),
        _ => None,
    }
}
/// Hides an instance's root while `visible` is false; a chain hides each branch.
fn add_visible(node: &mut Node, visible: BoolExpr) {
    if let Kind::If { branches } = &mut node.kind {
        for (_, branch) in branches {
            add_visible(branch, visible.clone());
        }
        return;
    }
    node.visible = Some(match node.visible.take() {
        Some(inner) => BoolExpr::All(vec![visible, inner]),
        None => visible,
    });
}
