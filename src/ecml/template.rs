use super::{
    Error, ValueKind,
    parser::Element,
    runtime::{Action, Binding, List},
};
use crate::theme::{
    self, ButtonSize, ButtonVariant, SetColor, TextEditSize, TextEditVariant, Theme,
};
use crate::{components::text_edit::InputType, font::weight::FontWeight};
use egui::Color32;
use std::collections::{HashMap, HashSet};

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
    Row { depth: usize, index: usize },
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
/// One value of a numeric attribute: a literal, or a binding of the attribute's type.
#[derive(Clone, Copy)]
pub(super) enum Num<T> {
    Lit(T),
    Bind(Ref),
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
}
impl Numeric for i8 {
    const KIND: ValueKind = ValueKind::I8;
    const FLOAT: bool = false;
    const EXAMPLE: &'static str = "4";
    const RANGE: &'static str = "an integer from -128 to 127";
    fn parse(digits: &str) -> Option<Self> {
        digits.parse().ok()
    }
}
impl Numeric for u8 {
    const KIND: ValueKind = ValueKind::U8;
    const FLOAT: bool = false;
    const EXAMPLE: &'static str = "4";
    const RANGE: &'static str = "an integer from 0 to 255";
    fn parse(digits: &str) -> Option<Self> {
        digits.parse().ok()
    }
}
impl Numeric for f32 {
    const KIND: ValueKind = ValueKind::F32;
    const FLOAT: bool = true;
    const EXAMPLE: &'static str = "8.0";
    const RANGE: &'static str = "a finite number";
    fn parse(digits: &str) -> Option<Self> {
        digits.parse().ok().filter(|v: &f32| v.is_finite())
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
    pub line: usize,
    pub column: usize,
}
/// The four sides of an `egui::Margin` or the four corners of an `egui::CornerRadius`,
/// in field order.
pub(super) type Sides<T> = [Expr<Num<T>>; 4];
/// Text with `{{ }}` interpolation, or `cond ? 'text' : 'text'` from a `:` attribute.
pub(super) type TextExpr = Expr<Vec<TextPart>>;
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
const MARGIN_SIDES: [&str; 4] = ["left", "right", "top", "bottom"];
const CORNERS: [&str; 4] = ["nw", "ne", "sw", "se"];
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
    pub kind: Kind,
}
pub(super) enum Kind {
    /// A conditional chain: draws the first branch whose condition holds (`None` is e-else).
    If {
        branches: Vec<(Option<BoolExpr>, Node)>,
    },
    /// Children drawn directly into the parent Ui, without a layout of their own.
    Fragment {
        children: Vec<Node>,
    },
    /// Repeats `body` once per list row; `line`/`column` locate the e-for attribute.
    For {
        /// A root list, or a child list (`Row::index`) of the row at `Row::depth`.
        list: Ref,
        body: Box<Node>,
        line: usize,
        column: usize,
    },
    Layout(Box<LayoutNode>),
    /// An `egui::Frame` around children, which keep the parent's layout. Every field
    /// defaults to `Frame::new()`'s: no margin, fill, stroke or rounding.
    Frame {
        inner_margin: Box<Sides<i8>>,
        outer_margin: Box<Sides<i8>>,
        fill: Option<Expr<ThemeColor>>,
        stroke_width: Option<Float>,
        stroke_color: Option<Expr<ThemeColor>>,
        corner_radius: Box<Sides<u8>>,
        children: Vec<Node>,
    },
    /// A themed frame around children stacked top-down, like the Rust `card` component.
    Card {
        size: Expr<theme::CardSize>,
        children: Vec<Node>,
    },
    /// A line across the parent's main axis, like the Rust `separator` component.
    Separator {
        ratio: Option<Float>,
    },
    Text {
        text: Vec<TextPart>,
        size: Expr<TextSize>,
        font_weight: Option<Expr<FontWeight>>,
        color: Option<Expr<ThemeColor>>,
        underline: BoolExpr,
        strikethrough: BoolExpr,
        truncate: BoolExpr,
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
        icon_left: Option<Expr<Ref>>,
        icon_right: Option<Expr<Ref>>,
        width: Option<Float>,
        disabled: BoolExpr,
        loading: BoolExpr,
        aria_label: Option<TextExpr>,
        tooltip: Option<TextExpr>,
        click: Option<Ref>,
    },
    /// An icon-only button, like the Rust `icon_button` component; `aria_label` names it.
    IconButton {
        icon: Expr<Ref>,
        size: Expr<ButtonSize>,
        variant: Expr<ButtonVariant>,
        color: Option<Expr<ThemeScale>>,
        aria_label: TextExpr,
        tooltip: Option<TextExpr>,
        click: Option<Ref>,
    },
    /// A themed image, like the Rust `icon` component: decorative unless `aria_label` names it.
    Icon {
        icon: Expr<Ref>,
        box_size: Option<Float>,
        icon_size: Option<Float>,
        color: Option<Expr<ThemeColor>>,
        aria_label: Option<TextExpr>,
    },
    /// A progress bar, like the Rust `progress` component; no `value` is indeterminate.
    Progress {
        value: Option<Float>,
        width: Option<Float>,
        height: Option<Float>,
        aria_label: Option<TextExpr>,
    },
    /// A single-select group, like the Rust `segmented_control` component. Each
    /// `<choice>` is a value written to the String model and its label.
    SegmentedControl {
        model: Ref,
        choices: Vec<(String, Vec<TextPart>)>,
        disabled: BoolExpr,
    },
    TextEdit {
        model: Ref,
        size: Expr<TextEditSize>,
        variant: Expr<TextEditVariant>,
        color: Option<Expr<ThemeScale>>,
        width: Option<Float>,
        placeholder: Option<TextExpr>,
        disabled: BoolExpr,
        read_only: BoolExpr,
        input_type: Expr<InputType>,
        password_toggle_aria_label: Option<TextExpr>,
        autofocus: bool,
        /// Handlers for losing focus by Enter, by Escape, and otherwise.
        submit: Option<Ref>,
        cancel: Option<Ref>,
        blur: Option<Ref>,
    },
    Switch {
        model: Ref,
        size: Expr<&'static str>,
        color: Option<Expr<ThemeScale>>,
        disabled: BoolExpr,
        aria_label: Option<TextExpr>,
    },
    Checkbox {
        model: Ref,
        label: Vec<TextPart>,
        size: Expr<&'static str>,
        color: Option<Expr<ThemeScale>>,
        disabled: BoolExpr,
        indeterminate: BoolExpr,
        aria_label: Option<TextExpr>,
    },
}
type Names = HashMap<String, (usize, ValueKind, bool)>;
struct ListNames {
    index: usize,
    bindings: Names,
    actions: HashMap<String, usize>,
    lists: HashMap<String, ListNames>,
}
impl ListNames {
    fn new<S>(index: usize, list: &List<S>) -> Result<Self, String> {
        let mut names = Self {
            index,
            bindings: HashMap::new(),
            actions: HashMap::new(),
            lists: HashMap::new(),
        };
        for (i, b) in list.bindings.iter().enumerate() {
            if !identifier(&b.name)
                || names
                    .bindings
                    .insert(b.name.clone(), (i, b.kind, b.set.is_some()))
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
        names.lists = lists(&list.lists, &names.bindings, &names.actions)?;
        Ok(names)
    }
}
/// Lists at one level; their names share a namespace with that level's bindings and handlers.
fn lists<S>(
    lists: &[List<S>],
    bindings: &Names,
    actions: &HashMap<String, usize>,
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
        result.insert(list.name.clone(), ListNames::new(index, list)?);
    }
    Ok(result)
}
/// One enclosing loop; scopes form a chain from the outermost loop inwards.
struct Scope<'a> {
    alias: String,
    names: &'a ListNames,
    /// Source offset of the loop's element, which identifies the loop.
    offset: usize,
}
/// An element with an explicit id, as `$contains_pointer.<id>` sees it.
struct Target {
    key: String,
    fragment: bool,
    /// Offsets of the loops the element is drawn in, outermost first.
    loops: Vec<usize>,
}
/// Every explicit id in the template, so a reference may point at a later element.
fn targets(e: &Element, loops: &mut Vec<usize>, found: &mut HashMap<String, Target>) {
    let looped = e.attrs.contains_key("e-for");
    if looped {
        loops.push(e.offset);
    }
    if let Some(id) = e.attrs.get("id") {
        found.entry(id.value.clone()).or_insert_with(|| Target {
            key: format!("id:{}:{}", id.value, e.tag),
            fragment: e.tag == "fragment",
            loops: loops.clone(),
        });
    }
    for child in &e.children {
        targets(child, loops, found);
    }
    if looped {
        loops.pop();
    }
}
pub(super) struct Registry {
    bindings: Names,
    actions: HashMap<String, usize>,
    lists: HashMap<String, ListNames>,
}
impl Registry {
    pub fn new<S>(
        bindings: &[Binding<S>],
        actions: &[Action<S>],
        lists: &[List<S>],
    ) -> Result<Self, String> {
        let mut result = Self {
            bindings: HashMap::new(),
            actions: HashMap::new(),
            lists: HashMap::new(),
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
                .insert(b.name.clone(), (i, b.kind, b.set.is_some()))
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
        result.lists = self::lists(lists, &result.bindings, &result.actions)?;
        Ok(result)
    }
    pub fn compile(&self, root: Element, source: &str, file: &str) -> Result<Node, Error> {
        let mut found = HashMap::new();
        targets(&root, &mut vec![], &mut found);
        Compiler {
            registry: self,
            source,
            file,
            ids: HashSet::new(),
            scopes: vec![],
            targets: found,
        }
        .root(root)
    }
}
const CONDITIONS: [&str; 3] = ["e-if", "e-else-if", "e-else"];
fn chain((condition, node): (Option<BoolExpr>, Node)) -> Node {
    Node {
        key: node.key.clone(),
        explicit_id: None,
        visible: None,
        kind: Kind::If {
            branches: vec![(condition, node)],
        },
    }
}
/// A registered or template name. `true` and `false` are reserved for literals.
fn identifier(s: &str) -> bool {
    let mut chars = s.chars();
    !RESERVED.contains(&s)
        && chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}
const RESERVED: &[&str] = &["true", "false"];
/// Why `name` failed [`identifier`], when it is a reserved word.
fn reserved_hint(name: &str) -> &'static str {
    if RESERVED.contains(&name) {
        "; true and false are reserved for bool literals"
    } else {
        ""
    }
}
struct Compiler<'a> {
    registry: &'a Registry,
    source: &'a str,
    file: &'a str,
    ids: HashSet<String>,
    scopes: Vec<Scope<'a>>,
    targets: HashMap<String, Target>,
}
impl<'r> Compiler<'r> {
    fn error(&self, element: &Element, attr: &str, message: impl Into<String>) -> Error {
        let offset = element.attrs.get(attr).map_or(element.offset, |a| a.offset);
        Error::at(self.file, self.source, offset, message)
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
    fn numeric<T: Numeric>(
        &self,
        e: &Element,
        name: &str,
        check: &dyn Fn(T) -> Result<(), String>,
    ) -> Result<Option<Expr<Num<T>>>, Error> {
        let dynamic = format!(":{name}");
        self.optional(e, name, &|leaf| match leaf {
            Leaf::Number(n) => {
                let value = number_literal::<T>(n)?;
                check(value).map(|()| Num::Lit(value))
            }
            Leaf::Name(n) => self
                .binding(e, &dynamic, n, Some(T::KIND), false)
                .map(Num::Bind)
                .map_err(|error| error.message),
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
    /// An `f32` attribute limited to `min..=max`.
    fn float(&self, e: &Element, name: &str, min: f32, max: f32) -> Result<Option<Float>, Error> {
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
        let Some(expr) = self.numeric::<f32>(e, name, &check)? else {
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
            line: at.line,
            column: at.column,
        }))
    }
    /// A nonnegative, finite `f32`, such as a width or spacing.
    fn length(&self, e: &Element, name: &str) -> Result<Option<Float>, Error> {
        self.float(e, name, 0.0, f32::MAX)
    }
    /// `name` sets all four parts and `name.<part>` overrides one, as for `egui::Margin`
    /// (left, right, top, bottom) and `egui::CornerRadius` (nw, ne, sw, se).
    fn sides<T: Numeric>(
        &self,
        e: &Element,
        name: &str,
        parts: [&str; 4],
        zero: T,
    ) -> Result<Sides<T>, Error> {
        let all = self
            .numeric::<T>(e, name, &|_| Ok(()))?
            .unwrap_or(Expr::Const(Num::Lit(zero)));
        let part = |p: &str| -> Result<Expr<Num<T>>, Error> {
            Ok(self
                .numeric::<T>(e, &format!("{name}.{p}"), &|_| Ok(()))?
                .unwrap_or_else(|| all.clone()))
        };
        Ok([
            part(parts[0])?,
            part(parts[1])?,
            part(parts[2])?,
            part(parts[3])?,
        ])
    }
    fn binding(
        &self,
        e: &Element,
        attr: &str,
        name: &str,
        kind: Option<ValueKind>,
        writable: bool,
    ) -> Result<Ref, Error> {
        let (r, actual, can_write) = if let Some((alias, field)) = name.split_once('.') {
            let (depth, list) = self.row_list(e, attr, alias)?;
            let Some(&(index, kind, can_write)) = list.bindings.get(field) else {
                return Err(self.error(
                    e,
                    attr,
                    format!("unknown row binding '{field}' for '{alias}'"),
                ));
            };
            (Ref::Row { depth, index }, kind, can_write)
        } else {
            let Some(&(index, kind, can_write)) = self.registry.bindings.get(name) else {
                return Err(self.error(e, attr, format!("unknown binding '{name}'")));
            };
            (Ref::Root(index), kind, can_write)
        };
        if kind.is_none() && actual == ValueKind::Icon {
            return Err(self.error(
                e,
                attr,
                format!("binding '{name}' is an icon and cannot be shown as text"),
            ));
        }
        if kind.is_some_and(|k| k != actual) {
            return Err(self.error(
                e,
                attr,
                format!(
                    "binding '{name}' has type {actual}, but this attribute takes {}",
                    kind.unwrap()
                ),
            ));
        }
        if writable && !can_write {
            return Err(self.error(
                e,
                attr,
                format!("binding '{name}' is read-only; e-model requires .model()"),
            ));
        }
        Ok(r)
    }
    /// The depth and list of the loop whose alias is `alias`; aliases exist only inside
    /// their loop, including inside loops nested in it.
    fn row_list(
        &self,
        e: &Element,
        attr: &str,
        alias: &str,
    ) -> Result<(usize, &'r ListNames), Error> {
        self.scopes
            .iter()
            .rposition(|scope| scope.alias == alias)
            .map(|depth| (depth, self.scopes[depth].names))
            .ok_or_else(|| self.error(e, attr, format!("'{alias}' is not a loop alias in scope")))
    }
    /// The handler named by an optional event attribute such as `@click`.
    fn event(&self, e: &Element, attr: &str) -> Result<Option<Ref>, Error> {
        e.attrs
            .get(attr)
            .map(|a| self.action(e, attr, a.value.trim()))
            .transpose()
    }
    fn action(&self, e: &Element, attr: &str, name: &str) -> Result<Ref, Error> {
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
    /// Compiles `<x e-for="alias in list">` as a loop whose body is the element itself.
    /// `list` is a root list, or `outer.list` for a child list of an enclosing row.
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
        let (outer, field) = match list.split_once('.') {
            Some((outer, field)) => (Some(outer), field),
            None => (None, list),
        };
        if !identifier(alias) || !identifier(field) || outer.is_some_and(|o| !identifier(o)) {
            return Err(self.error(
                &e,
                "e-for",
                format!(
                    "e-for alias and list must be plain names{}",
                    reserved_hint(alias)
                ),
            ));
        }
        let registry: &'r Registry = self.registry;
        let (list, names) = match outer {
            None => {
                let Some(names) = registry.lists.get(field) else {
                    return Err(self.error(&e, "e-for", format!("unknown list '{field}'")));
                };
                (Ref::Root(names.index), names)
            }
            Some(outer) => {
                let (depth, parent) = self.row_list(&e, "e-for", outer)?;
                let Some(names) = parent.lists.get(field) else {
                    return Err(self.error(
                        &e,
                        "e-for",
                        format!("unknown row list '{field}' for '{outer}'"),
                    ));
                };
                (
                    Ref::Row {
                        depth,
                        index: names.index,
                    },
                    names,
                )
            }
        };
        if registry.bindings.contains_key(alias)
            || registry.actions.contains_key(alias)
            || registry.lists.contains_key(alias)
            || self.scopes.iter().any(|scope| scope.alias == alias)
        {
            return Err(self.error(
                &e,
                "e-for",
                format!("loop alias '{alias}' collides with a registered name or outer alias"),
            ));
        }
        let at = self.error(&e, "e-for", "");
        let alias = alias.to_owned();
        e.attrs.remove("e-for");
        self.scopes.push(Scope {
            alias,
            names,
            offset: e.offset,
        });
        let body = self.node(e, path, false);
        self.scopes.pop();
        let body = body?;
        Ok(Node {
            key: body.key.clone(),
            explicit_id: None,
            visible: None,
            kind: Kind::For {
                list,
                body: Box::new(body),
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
                format!("{directive} cannot be combined with e-for; nest them, using a fragment if no layout is wanted"),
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
        Ok(BoolExpr::Binding(
            self.binding(e, attr, name, Some(ValueKind::Bool), false)?,
            negate,
        ))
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
        let Some(target) = self.targets.get(id) else {
            return Err(self.error(e, attr, format!("no element has id '{id}'")));
        };
        if target.fragment {
            return Err(self.error(
                e,
                attr,
                format!("'{id}' is a fragment, which has no area of its own"),
            ));
        }
        let enclosing: Vec<_> = self.scopes.iter().map(|scope| scope.offset).collect();
        if !enclosing.starts_with(&target.loops) {
            return Err(self.error(
                e,
                attr,
                format!("'{id}' is drawn once per row of a loop that does not enclose this element, so it is not one element here"),
            ));
        }
        Ok(BoolExpr::Contains {
            focus,
            depth: target.loops.len().checked_sub(1),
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
    /// Icons come only from bindings, so the static form is rejected.
    fn icon(&self, e: &Element, name: &str) -> Result<Option<Expr<Ref>>, Error> {
        let dynamic = format!(":{name}");
        self.optional(e, name, &|leaf| match leaf {
            Leaf::Name(n) => self
                .binding(e, &dynamic, n, Some(ValueKind::Icon), false)
                .map_err(|error| error.message),
            Leaf::Word(w) | Leaf::Theme(w) | Leaf::Number(w) => Err(format!(
                "'{w}' is not an icon; write {dynamic}=\"my_icon\" with an icon registered by .bind"
            )),
        })
    }
    /// A text attribute such as `aria_label="Delete {{ todo.title }}"`, or with a colon
    /// `'text'` (interpolated too), a binding shown as text, or `cond ? 'a' : 'b'`. Static
    /// text is taken as written, so it may start with `$` or a digit.
    fn text_attr(&self, e: &Element, name: &str) -> Result<Option<TextExpr>, Error> {
        let dynamic = format!(":{name}");
        match (e.attrs.get(name), e.attrs.get(&dynamic)) {
            (Some(_), Some(_)) => {
                Err(self.error(e, &dynamic, format!("cannot combine {name} and {dynamic}")))
            }
            (Some(a), None) => Ok(Some(Expr::Const(self.text(e, name, &a.value)?))),
            (None, Some(a)) => self
                .expr(e, &dynamic, &a.value, &|leaf| match leaf {
                    Leaf::Word(w) => self
                        .text(e, &dynamic, &unescape(w))
                        .map_err(|error| error.message),
                    Leaf::Name(n) => self
                        .binding(e, &dynamic, n, None, false)
                        .map(|r| vec![TextPart::Binding(r)])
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
            parts.push(TextPart::Binding(self.binding(e, attr, name, None, false)?));
            remaining = &remaining[end + 2..];
        }
        parts.push(TextPart::Literal(remaining.into()));
        Ok(parts)
    }
    fn node(&mut self, e: Element, path: String, root: bool) -> Result<Node, Error> {
        if e.attrs.contains_key("e-for") {
            return self.repeat(e, path, root);
        }
        let allowed: &[&str] = match e.tag.as_str() {
            // Only id and directives, which are handled before reaching here.
            "fragment" => &[],
            "layout" => &["main_dir", "main_wrap", ":main_wrap", "main_align", "main_justify", ":main_justify", "cross_align", "cross_justify", ":cross_justify", "width", ":width", "min_width", ":min_width", "max_width", ":max_width", "height", ":height", "min_height", ":min_height", "max_height", ":max_height", "take_available_width", ":take_available_width", "take_available_height", ":take_available_height", "item_spacing.x", ":item_spacing.x", "item_spacing.y", ":item_spacing.y", "disabled", ":disabled", "opacity", ":opacity"],
            "frame" => &[
                "inner_margin", ":inner_margin", "inner_margin.left", ":inner_margin.left", "inner_margin.right", ":inner_margin.right",
                "inner_margin.top", ":inner_margin.top", "inner_margin.bottom", ":inner_margin.bottom",
                "outer_margin", ":outer_margin", "outer_margin.left", ":outer_margin.left", "outer_margin.right", ":outer_margin.right",
                "outer_margin.top", ":outer_margin.top", "outer_margin.bottom", ":outer_margin.bottom",
                "fill", ":fill", "stroke.width", ":stroke.width", "stroke.color", ":stroke.color",
                "corner_radius", ":corner_radius", "corner_radius.nw", ":corner_radius.nw", "corner_radius.ne", ":corner_radius.ne",
                "corner_radius.sw", ":corner_radius.sw", "corner_radius.se", ":corner_radius.se",
            ],
            "card" => &["size", ":size"],
            "separator" => &["ratio", ":ratio"],
            "text" => &["size", ":size", "font_weight", ":font_weight", "color", ":color", "underline", ":underline", "strikethrough", ":strikethrough", "truncate", ":truncate", "selectable", ":selectable", "@click", "@double_click"],
            "button" => &["size", ":size", "variant", ":variant", "color", ":color", "icon_left", ":icon_left", "icon_right", ":icon_right", "width", ":width", "disabled", ":disabled", "loading", ":loading", "aria_label", ":aria_label", "tooltip", ":tooltip", "@click"],
            "icon_button" => &["icon", ":icon", "size", ":size", "variant", ":variant", "color", ":color", "aria_label", ":aria_label", "tooltip", ":tooltip", "@click"],
            "icon" => &["icon", ":icon", "box_size", ":box_size", "icon_size", ":icon_size", "color", ":color", "aria_label", ":aria_label"],
            "progress" => &["value", ":value", "width", ":width", "height", ":height", "aria_label", ":aria_label"],
            "segmented_control" => &["disabled", ":disabled", "e-model"],
            "text_edit" => &["size", ":size", "variant", ":variant", "color", ":color", "width", ":width", "placeholder", ":placeholder", "disabled", ":disabled", "read_only", ":read_only", "input_type", ":input_type", "password_toggle_aria_label", ":password_toggle_aria_label", "e-model", "autofocus", "@submit", "@cancel", "@blur"],
            "switch" => &["size", ":size", "color", ":color", "disabled", ":disabled", "aria_label", ":aria_label", "e-model"],
            "checkbox" => &["size", ":size", "color", ":color", "disabled", ":disabled", "indeterminate", ":indeterminate", "aria_label", ":aria_label", "e-model"],
            _ => return Err(self.error(&e, "", format!("unknown component '{}'; prototype supports built-in layout, frame and fragment and components card, separator, text, button, icon_button, icon, progress, segmented_control, text_edit, switch, checkbox (no aliases)", e.tag))),
        };
        // Every element may be hidden while keeping its space.
        for name in e.attrs.keys() {
            if !["id", "visible", ":visible"].contains(&name.as_str())
                && !allowed.contains(&name.as_str())
            {
                return Err(self.error(
                    &e,
                    name,
                    format!("unknown attribute '{name}' on <{}>", e.tag),
                ));
            }
        }
        let visible = if e.attrs.contains_key("visible") || e.attrs.contains_key(":visible") {
            Some(self.flag(&e, "visible")?)
        } else {
            None
        };
        let explicit_id = e.attrs.get("id").map(|a| a.value.clone());
        if let Some(id) = &explicit_id
            && (id.trim().is_empty() || !self.ids.insert(id.clone()))
        {
            return Err(self.error(&e, "id", "id must be nonempty and unique within the View"));
        }
        // Include tag so a type change never inherits another widget's editing state.
        let key = match &explicit_id {
            Some(id) => format!("id:{id}:{}", e.tag),
            None => format!("path:{path}:{}", e.tag),
        };
        if !matches!(
            e.tag.as_str(),
            "layout" | "frame" | "fragment" | "card" | "segmented_control"
        ) && !e.children.is_empty()
        {
            return Err(self.error(
                &e,
                "",
                "only layout, frame, fragment and card accept child components, and segmented_control accepts choice",
            ));
        }
        if !matches!(e.tag.as_str(), "text" | "button" | "checkbox") && !e.text.trim().is_empty() {
            return Err(self.error(
                &e,
                "",
                "text content is only allowed inside text, button and checkbox",
            ));
        }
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
                    opacity: self.float(&e, "opacity", 0.0, 1.0)?,
                    children: self.children(e.children, &path)?,
                }))
            }
            "frame" => Kind::Frame {
                inner_margin: Box::new(self.sides(&e, "inner_margin", MARGIN_SIDES, 0)?),
                outer_margin: Box::new(self.sides(&e, "outer_margin", MARGIN_SIDES, 0)?),
                fill: self.optional(&e, "fill", &color)?,
                stroke_width: self.length(&e, "stroke.width")?,
                stroke_color: self.optional(&e, "stroke.color", &color)?,
                corner_radius: Box::new(self.sides(&e, "corner_radius", CORNERS, 0)?),
                children: self.children(e.children, &path)?,
            },
            "fragment" => Kind::Fragment {
                children: self.children(e.children, &path)?,
            },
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
                ratio: self.float(&e, "ratio", 0.0, 1.0)?,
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
                    size: self.value(
                        &e,
                        "size",
                        TextSize::Md,
                        &words(
                            "size",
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
                        &e,
                        "font_weight",
                        &words("font_weight", FONT_WEIGHTS),
                    )?,
                    color: self.optional(&e, "color", &color)?,
                    underline: self.flag(&e, "underline")?,
                    strikethrough: self.flag(&e, "strikethrough")?,
                    truncate: self.flag(&e, "truncate")?,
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
                let icon_left = self.icon(&e, "icon_left")?;
                let icon_right = self.icon(&e, "icon_right")?;
                let aria_label = self.text_attr(&e, "aria_label")?;
                if (icon_left.is_some() || icon_right.is_some())
                    && e.text.trim().is_empty()
                    && aria_label.is_none()
                {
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
                    color: self.optional(&e, "color", &color_scale)?,
                    icon_left,
                    icon_right,
                    click,
                    width: self.length(&e, "width")?,
                    disabled: self.flag(&e, "disabled")?,
                    loading: self.flag(&e, "loading")?,
                    aria_label,
                    tooltip: self.text_attr(&e, "tooltip")?,
                }
            }
            "icon_button" => {
                let Some(icon) = self.icon(&e, "icon")? else {
                    return Err(self.error(
                        &e,
                        "",
                        "<icon_button> needs :icon=\"my_icon\" with an icon registered by .bind",
                    ));
                };
                let Some(aria_label) = self.text_attr(&e, "aria_label")? else {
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
                    color: self.optional(&e, "color", &color_scale)?,
                    aria_label,
                    tooltip: self.text_attr(&e, "tooltip")?,
                    click: self.event(&e, "@click")?,
                }
            }
            "icon" => {
                let Some(icon) = self.icon(&e, "icon")? else {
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
                    color: self.optional(&e, "color", &color)?,
                    aria_label: self.text_attr(&e, "aria_label")?,
                }
            }
            "progress" => Kind::Progress {
                value: self.float(&e, "value", 0.0, 1.0)?,
                width: self.length(&e, "width")?,
                height: self.length(&e, "height")?,
                aria_label: self.text_attr(&e, "aria_label")?,
            },
            "segmented_control" => {
                let model = self.binding(
                    &e,
                    "e-model",
                    self.attr(&e, "e-model", ""),
                    Some(ValueKind::String),
                    true,
                )?;
                let mut choices: Vec<(String, Vec<TextPart>)> = vec![];
                for child in &e.children {
                    if child.tag != "choice" {
                        return Err(self.error(
                            child,
                            "",
                            format!(
                                "<segmented_control> accepts only <choice>, not <{}>",
                                child.tag
                            ),
                        ));
                    }
                    if let Some(name) = child.attrs.keys().find(|name| *name != "value") {
                        return Err(self.error(
                            child,
                            name,
                            format!("unknown attribute '{name}' on <choice>; it takes only value"),
                        ));
                    }
                    if !child.children.is_empty() {
                        return Err(self.error(child, "", "<choice> holds only its label text"));
                    }
                    let Some(value) = child.attrs.get("value") else {
                        return Err(self.error(
                            child,
                            "",
                            "<choice> needs value, the String the model takes when it is selected",
                        ));
                    };
                    if choices.iter().any(|(v, _)| *v == value.value) {
                        return Err(self.error(
                            child,
                            "value",
                            format!("duplicate choice value '{}'", value.value),
                        ));
                    }
                    choices.push((
                        value.value.clone(),
                        self.text(child, "", child.text.trim())?,
                    ));
                }
                if choices.is_empty() {
                    return Err(self.error(
                        &e,
                        "",
                        "<segmented_control> needs at least one <choice value=\"...\">",
                    ));
                }
                Kind::SegmentedControl {
                    model,
                    choices,
                    disabled: self.flag(&e, "disabled")?,
                }
            }
            "text_edit" => {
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
                    )?,
                    size,
                    variant,
                    color: self.optional(&e, "color", &color_scale)?,
                    placeholder: self.text_attr(&e, "placeholder")?,
                    width: self.length(&e, "width")?,
                    disabled: self.flag(&e, "disabled")?,
                    read_only: self.flag(&e, "read_only")?,
                    input_type: self.value(
                        &e,
                        "input_type",
                        InputType::Text,
                        &words(
                            "input_type",
                            &[("text", InputType::Text), ("password", InputType::Password)],
                        ),
                    )?,
                    password_toggle_aria_label: self.text_attr(&e, "password_toggle_aria_label")?,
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
                )?,
                size: self.value(
                    &e,
                    "size",
                    "md",
                    &words("size", &[("sm", "sm"), ("md", "md"), ("lg", "lg")]),
                )?,
                color: self.optional(&e, "color", &color_scale)?,
                disabled: self.flag(&e, "disabled")?,
                aria_label: self.text_attr(&e, "aria_label")?,
            },
            "checkbox" => Kind::Checkbox {
                model: self.binding(
                    &e,
                    "e-model",
                    self.attr(&e, "e-model", ""),
                    Some(ValueKind::Bool),
                    true,
                )?,
                label: self.text(&e, "", e.text.trim())?,
                size: self.value(
                    &e,
                    "size",
                    "md",
                    &words("size", &[("sm", "sm"), ("md", "md"), ("lg", "lg")]),
                )?,
                color: self.optional(&e, "color", &color_scale)?,
                disabled: self.flag(&e, "disabled")?,
                indeterminate: self.flag(&e, "indeterminate")?,
                aria_label: self.text_attr(&e, "aria_label")?,
            },
            _ => unreachable!(),
        };
        Ok(Node {
            key,
            explicit_id,
            visible,
            kind,
        })
    }
}
