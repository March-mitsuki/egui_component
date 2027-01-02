//! The compiled tree the runtime draws: nodes, their kinds, and the expressions in attributes.
use super::*;

/// The look of a `<link>`: the Rust `link::Style::new`, `new_subtle`, or a button's.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::ecml) enum LinkVariant {
    Text,
    Subtle,
    Button(ButtonVariant),
}
/// A `<link>`'s `open`: the Rust `link::Options::open`, `none` opening nothing.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::ecml) enum LinkOpen {
    SameTab,
    NewTab,
    None,
}
/// A resolved name: a root registration, or a registration of the list of the loop
/// at `depth` in the enclosing loops (0 is the outermost).
#[derive(Clone, Copy)]
pub(in crate::ecml) enum Ref {
    Root(usize),
    Row {
        depth: usize,
        index: usize,
    },
    /// A prop of the Markdown element a template's `<markdown>` is drawing, which only
    /// its mapped component reads. It is only ever a value.
    #[cfg(feature = "markdown")]
    Element(&'static str),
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
pub(in crate::ecml) enum BoolExpr {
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
    /// `a == b`, `a < b` and the other comparisons, between values of one type.
    Compare(Box<Comparison>),
}
/// A comparison, checked when loading: both sides have one type, ordering takes
/// numbers and text only, and `none` or an `Option` side only `==` and `!=`.
#[derive(Clone)]
pub(in crate::ecml) struct Comparison {
    pub left: Operand,
    pub op: CmpOp,
    pub right: Operand,
    pub negate: bool,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::ecml) enum CmpOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}
/// One side of a comparison.
#[derive(Clone)]
pub(in crate::ecml) enum Operand {
    /// A literal; [`Value::None`] for `none` or an unset `Option` prop.
    Lit(Value),
    Ref(Ref),
    /// `name.unwrap_or(value)`.
    Or(Ref, Value),
    Text(Vec<TextPart>),
    Bool(Box<BoolExpr>),
}
/// An attribute value: a constant, or `cond ? then : otherwise` from a `:` attribute.
#[derive(Clone)]
pub(in crate::ecml) enum Expr<T> {
    Const(T),
    If(BoolExpr, T, Box<Expr<T>>),
}
impl<T> Expr<T> {
    pub(super) fn map<U>(self, f: &impl Fn(T) -> U) -> Expr<U> {
        match self {
            Self::Const(v) => Expr::Const(f(v)),
            Self::If(c, then, otherwise) => Expr::If(c, f(then), Box::new(otherwise.map(f))),
        }
    }
}
/// The value of a required attribute, compiled with the optional path's types.
pub(super) fn required<T>(expr: Expr<Option<T>>) -> Expr<T> {
    expr.map(&|v| v.expect("required attributes reject none"))
}
/// One value of a numeric attribute: a literal, or a binding of the attribute's type.
/// `None` is `none`, which only optional attributes accept.
#[derive(Clone, Copy)]
pub(in crate::ecml) enum Num<T> {
    Lit(T),
    Bind(Ref),
    /// `name.unwrap_or(value)` on an `Option` binding.
    Or(Ref, T),
    None,
    /// A `$theme` number, which only `font.size` takes; see `Compiler::font_size`.
    Theme(fn(&Theme) -> T),
}
/// An `f32` attribute that egui restricts further, such as a nonnegative width. Literals
/// are checked when loading; a binding outside `min..=max` is clamped when drawing and
/// reported at `line`/`column`.
/// A child Ui: `egui::Layout`'s fields, `Ui` sizing (applied as `Ui::set_*`), spacing and state.
pub(in crate::ecml) struct LayoutNode {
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
pub(in crate::ecml) struct Float {
    pub expr: Expr<Num<f32>>,
    pub attr: String,
    pub min: f32,
    pub max: f32,
    pub file: Rc<str>,
    pub line: usize,
    pub column: usize,
}
/// Text with `{{ }}` interpolation, or `cond ? 'text' : 'text'` from a `:` attribute.
pub(in crate::ecml) type TextExpr = Expr<Vec<TextPart>>;
/// The text of an optional attribute: `None` is `none`, and a lone binding of an `Option`
/// type holding no value also leaves the attribute unset.
pub(in crate::ecml) type OptText = Expr<Option<Vec<TextPart>>>;
/// An optional icon attribute: `None` is `none`; the binding may be an `Option` too.
pub(in crate::ecml) type OptIcon = Expr<Option<Ref>>;
#[derive(Clone)]
pub(in crate::ecml) enum TextPart {
    Literal(String),
    Binding(Ref),
    /// `name.unwrap_or(value)`: the binding, or the default when it holds no value.
    Or(Ref, String),
}
pub(in crate::ecml) struct Node {
    pub key: String,
    pub explicit_id: Option<String>,
    /// `visible`/`:visible`: when false the element keeps its space but is not drawn and
    /// does not respond, like egui's `Ui::set_invisible`.
    pub visible: Option<BoolExpr>,
    /// The `Style` field attributes of a built-in tag (see [`style`]), applied over its
    /// preset; empty for everything else.
    pub style: StyleSets,
    /// Boxed: it is large, and compiling moves nodes through deeply nested calls.
    pub kind: Box<Kind>,
}
/// A `Style` field attribute's value, by the field's [`Ty`].
pub(in crate::ecml) enum StyleExpr {
    Length(Float),
    U8(Expr<Num<u8>>),
    I8(Expr<Num<i8>>),
    Color(Expr<ThemeColor>),
    Align(Expr<egui::Align>),
    Shadow(Expr<ThemeShadow>),
    FontSize(Float),
    FontWeight(Expr<FontWeight>),
    Text(OptText),
}
/// Written `Style` fields: the field's index in its tag's schema, in application order.
pub(in crate::ecml) type StyleSets = Vec<(usize, StyleExpr)>;
pub(in crate::ecml) enum Kind {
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
        /// `ScrollAreaStyle::builder().framed(true).build(ui)`: inside the theme's card frame.
        with_frame: bool,
        /// `vertical`, `horizontal` or `both`.
        scroll_axes: &'static str,
        max_height: Option<Float>,
        min_height: Option<Float>,
        auto_shrink: [BoolExpr; 2],
        /// `ScrollArea::stick_to_bottom`.
        stick_to_bottom: BoolExpr,
        children: Vec<Node>,
    },
    /// Children whose `e-for` loops draw only the rows near the view of the enclosing
    /// scroll area, like the Rust `virtual_list` component.
    VirtualList {
        overscan: Option<Float>,
        estimated_height: Option<Float>,
        anchor: BoolExpr,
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
        spinner_side: Expr<crate::components::Side>,
        aria_label: Option<OptText>,
        click: Option<Ref>,
    },
    /// A badge, like the Rust `badge` component: a small rounded label.
    Badge {
        text: Vec<TextPart>,
        variant: Expr<crate::theme::BadgeVariant>,
        color: Option<Expr<ThemeScale>>,
        icon_left: Option<OptIcon>,
        icon_right: Option<OptIcon>,
        loading: BoolExpr,
        spinner_side: Expr<crate::components::Side>,
        aria_label: Option<OptText>,
        /// Makes the badge a button, as on avatar.
        click: Option<Ref>,
    },
    /// An icon-only button, like the Rust `icon_button` component; `aria_label` names it.
    IconButton {
        icon: Expr<Ref>,
        size: Expr<ButtonSize>,
        variant: Expr<ButtonVariant>,
        color: Option<Expr<ThemeScale>>,
        aria_label: TextExpr,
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
    /// A link, like the Rust `link` component: `text` opens `href` when clicked.
    Link {
        text: Vec<TextPart>,
        href: TextExpr,
        open: Expr<LinkOpen>,
        variant: Expr<LinkVariant>,
        /// The button size of a button variant.
        size: Expr<ButtonSize>,
        color: Option<Expr<ThemeScale>>,
        icon_right: Option<OptIcon>,
        aria_label: Option<OptText>,
        click: Option<Ref>,
    },
    /// A round image of a person, like the Rust `avatar` component: the first letter of
    /// `name` until `url` loads, or without one. `name` is what screen readers announce.
    Avatar {
        name: TextExpr,
        url: Option<OptText>,
        size: Expr<AvatarSize>,
        click: Option<Ref>,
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
        /// The indicator's color scale; primary when unset.
        color: Option<Expr<ThemeScale>>,
        /// How the indicator slides: a spring preset, or `None` to move at once. Unset
        /// keeps the style's default.
        animation: Option<Expr<Option<crate::animation::Spring>>>,
        disabled: BoolExpr,
        /// Where the element is written, for duplicate values found when drawing.
        file: Rc<str>,
        line: usize,
        column: usize,
    },
    /// One option of a segmented_control or select: the String the model takes, and the
    /// label. Only drawn by its container. In a segmented_control, `icon` shows before the
    /// label, or alone when the label is empty, and `aria_label` names an icon-only choice.
    Choice {
        value: TextExpr,
        label: Vec<TextPart>,
        icon: Option<OptIcon>,
        aria_label: Option<OptText>,
    },
    /// A dropdown, like the Rust `select` component, writing the chosen choice's value to
    /// a String or `Option<String>` model.
    /// Navigation items, like the Rust `navigation` component: a `Navigation` named by
    /// `aria_label`, holding one `NavigationItem` per `<nav_item>`, the
    /// current one being the item whose value is the model's.
    Navigation {
        model: Ref,
        items: Vec<Node>,
        aria_label: TextExpr,
        current_kind: Expr<crate::components::navigation::Current>,
        text_style: TextStyle,
        file: Rc<str>,
        line: usize,
        column: usize,
    },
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
        /// `password`: hides the text behind a show/hide toggle.
        password: BoolExpr,
        password_toggle_aria_label: Option<OptText>,
        aria_label: Option<OptText>,
        /// `Some` draws a multiline input with these rows. Boxed: most inputs are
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
    /// `<tooltip>`: shows `text` while the one element it wraps is hovered or
    /// keyboard-focused, and draws that element in its place.
    Tooltip {
        text: OptText,
        child: Box<Node>,
    },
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
    /// A Markdown root file: its document, ECML blocks and previews.
    #[cfg(feature = "markdown")]
    Markdown(Box<crate::ecml::markdown::MarkdownNode>),
    /// A mapped Markdown element's content, in its component's default slot.
    #[cfg(feature = "markdown")]
    MarkdownContent(Box<crate::ecml::markdown::ContentNode>),
    /// `<markdown>`: Markdown written in the template, parsed once if it interpolates
    /// nothing.
    #[cfg(feature = "markdown")]
    MarkdownText(Box<crate::ecml::markdown::MarkdownText>),
    /// In a component a `<markdown>` maps an element to: the content of the element
    /// being drawn, in the default slot.
    #[cfg(feature = "markdown")]
    MarkdownSlot,
    Switch {
        model: Ref,
        size: Expr<&'static str>,
        color: Option<Expr<ThemeScale>>,
        disabled: BoolExpr,
        aria_label: Option<OptText>,
    },
    /// A Rust widget (`<x-name>`, or `<x-alias.name>` for a row widget): the application's
    /// egui code, given its props and slots and wrapped in `disabled`.
    Widget {
        widget: Ref,
        /// The tag as written, for panic messages from `Cx`.
        tag: String,
        /// Each declared prop, in declaration order; `None` is an unset optional prop.
        props: Vec<Option<WidgetProp>>,
        /// Filled slots and their content, compiled in the caller's frame.
        slots: Vec<(String, Vec<Node>)>,
        disabled: BoolExpr,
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
/// `label_style.` for a component's nested `text::TextStyle`. Each applies over a base style;
/// unwritten ones keep it.
pub(in crate::ecml) struct ModalNode {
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
pub(in crate::ecml) enum ModalKind {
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
pub(in crate::ecml) struct TextStyle {
    /// Sets the size and the weight, before the fields below.
    pub variant: Option<Expr<TextVariant>>,
    pub size: Option<Expr<TextSize>>,
    pub font_size: Option<Float>,
    pub font_weight: Option<Expr<FontWeight>>,
    pub color: Option<Expr<ThemeColor>>,
    pub underline: BoolExpr,
    pub strikethrough: BoolExpr,
    pub truncate: BoolExpr,
    /// A font name, as [`font::set_default`](crate::font::set_default) takes; an unknown one
    /// draws in the default fonts.
    pub font_family: Option<OptText>,
}
/// The rows of a multiline text_edit.
pub(in crate::ecml) struct Multiline {
    pub rows: Expr<Num<u8>>,
    /// `None` keeps the Style's default; `Num::None` lets it grow without a limit.
    pub max_rows: Option<Expr<Num<u8>>>,
}
/// A Rust widget prop's value, by its declared type.
pub(in crate::ecml) enum WidgetProp {
    Text(OptText),
    Bool(BoolExpr),
    /// An `Option<bool>` prop given an `Option<bool>` binding or prop.
    OptBool(Operand),
    I8(Expr<Num<i8>>),
    U8(Expr<Num<u8>>),
    I32(Expr<Num<i32>>),
    I64(Expr<Num<i64>>),
    U64(Expr<Num<u64>>),
    F32(Expr<Num<f32>>),
    Icon(OptIcon),
    /// `None` is `none`, which only an `Option` prop takes.
    Color(Expr<Option<ThemeColor>>),
    Enum(Operand),
    /// A `&mut` prop: the caller's writable binding.
    Model(Ref),
    /// A `fn()` prop: the caller's handler.
    Handler(Ref),
}
