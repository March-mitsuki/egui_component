//! The compiler's state: frames (the root file or one component instance), loop scopes and ids.
use super::*;

/// One enclosing loop; scopes form a chain from the outermost loop inwards.
pub(super) struct Scope<'a> {
    pub(super) alias: String,
    pub(super) names: &'a ListNames,
    /// Source offset of the loop's element, which identifies the loop in its file.
    pub(super) offset: usize,
    /// The frame whose file wrote the loop; only that frame sees the alias.
    pub(super) frame: usize,
}
/// An element with an explicit id, as `$contains_pointer.<id>` sees it.
pub(super) struct Target {
    pub(super) key: String,
    /// A `<form>`, which `$submit.<id>` and `$reset.<id>` may name.
    pub(super) form: bool,
    /// A template, slot or component without an area of its own.
    pub(super) fragment: bool,
    /// Offsets of the loops the element is drawn in within its frame, outermost first.
    pub(super) loops: Vec<usize>,
}
/// A prop's declared type, with list names resolved.
#[derive(Clone, Copy)]
pub(super) enum PropTy<'r> {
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
    /// `Validator`: a validator for `<field validate>`.
    Validator,
    Row(&'r ListNames),
    List(&'r ListNames),
    /// `Option<T>`: left out or `none`, it is unset.
    Option(Opt),
}
/// What an `Option` prop holds when it is set.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Opt {
    /// A value other than bool: the caller's binding (`Option` too), literal or text.
    Value(ValueKind),
    Handler,
    Validator,
}
impl PropTy<'_> {
    pub(super) fn describe(&self) -> String {
        match self {
            Self::Value { kind, writable } => {
                format!("{}{kind}", if *writable { "&mut " } else { "" })
            }
            Self::Scale => "Color".into(),
            Self::Color => "Color32".into(),
            Self::Handler => "fn()".into(),
            Self::Validator => "Validator".into(),
            Self::Row(list) => format!("Row<{}>", list.path),
            Self::List(list) => format!("List<{}>", list.path),
            Self::Option(Opt::Value(kind)) => format!("Option<{kind}>"),
            Self::Option(Opt::Handler) => "Option<fn()>".into(),
            Self::Option(Opt::Validator) => "Option<Validator>".into(),
        }
    }
}
/// What a prop stands for in one instance. Props are aliases: a name keeps pointing at the
/// caller's binding, so a `&mut` prop writes back and a handler prop runs the caller's.
#[derive(Clone)]
pub(super) enum PropValue<'r> {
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
    Validator(Ref),
    /// An `Option` prop left unset.
    None,
    /// `name.unwrap_or(value)` on the caller's `Option` binding.
    Or(Ref, Value),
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
pub(super) struct PropDecl<'r> {
    pub(super) name: String,
    pub(super) ty: PropTy<'r>,
    pub(super) default: Option<PropValue<'r>>,
    /// Where it is written: the unit, which may be a type file it is spread from, and
    /// the offset.
    pub(super) at: (usize, usize),
}
/// What the compiler knows about one file before drawing anything from it.
pub(super) struct UnitInfo<'r> {
    /// Imported names, as tags, and the unit each one names.
    pub(super) tags: HashMap<String, usize>,
    pub(super) props: Vec<PropDecl<'r>>,
    /// `define Slots`, if written.
    pub(super) slots: Option<Vec<String>>,
    /// The enums the file names.
    pub(super) enums: Enums,
    pub(super) file: Rc<str>,
}
/// Where an instance is written, for its slots and for error locations.
pub(super) struct Usage {
    pub(super) frame: usize,
    pub(super) offset: usize,
    pub(super) tag: String,
    /// The instance's structural path in the caller, under which its slot contents are keyed.
    pub(super) path: String,
}
/// One file being compiled: the root file, or one instance of a component. Names, loop
/// aliases and ids resolve within the frame they are written in.
pub(super) struct Frame<'r> {
    pub(super) unit: usize,
    pub(super) props: HashMap<String, (PropTy<'r>, PropValue<'r>)>,
    /// What the instance's tag holds, by slot name.
    pub(super) slots: HashMap<String, Vec<Element>>,
    pub(super) usage: Option<Usage>,
    pub(super) targets: HashMap<String, Target>,
    pub(super) ids: HashSet<String>,
    /// Put before the ids written in this frame, so two instances never share one.
    pub(super) prefix: String,
    /// Scopes on the stack when the frame began; its own loops come after.
    pub(super) base: usize,
    /// Units being instantiated, outermost first, so recursion is found.
    pub(super) chain: Vec<usize>,
    /// The explicit id and key the root element takes from the instance's own id.
    pub(super) root: Option<(String, String)>,
    /// Slots already drawn; each is drawn at most once.
    pub(super) drawn: HashSet<String>,
}
/// The bool attributes of a built-in tag, which take the bool shorthand (`disabled` for
/// `disabled="true"`); `visible` is shared by every element.
pub(super) fn bool_attrs(tag: &str) -> &'static [&'static str] {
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
        "badge" => &["loading"],
        "text_edit" => &[
            "disabled",
            "read_only",
            "invalid",
            "password",
            "autofocus",
            "multiline",
        ],
        "switch" | "segmented_control" | "slider" => &["disabled"],
        "select" => &["disabled", "invalid"],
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
        "virtual_list" => &["anchor"],
        "scroll_area" => &[
            "framed",
            "auto_shrink",
            "auto_shrink.x",
            "auto_shrink.y",
            "stick_to_bottom",
        ],
        _ => &[],
    }
}
/// Why a package's file does not see a name the application registered.
pub(super) const PACKAGE_SCOPE: &str = "a package's files see only their props, the package's own widgets and enums, and $theme, so pass the application's values in as props";
pub(super) const CONDITIONS: [&str; 3] = ["e-if", "e-else-if", "e-else"];
pub(super) fn chain((condition, node): (Option<BoolExpr>, Node)) -> Node {
    Node {
        key: node.key.clone(),
        explicit_id: None,
        visible: None,
        style: vec![],
        kind: Box::new(Kind::If {
            branches: vec![(condition, node)],
        }),
    }
}
/// A prop default: a literal of the prop's type.
pub(super) fn default_value<'r>(
    enums: &Enums,
    ty: PropTy<'r>,
    raw: &str,
) -> Result<PropValue<'r>, String> {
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
            kind: kind @ ValueKind::Enum(info),
            writable: false,
        } => {
            if !raw.contains("::") {
                return Err(format!(
                    "'{raw}' is not a {kind}; write a variant, such as {}",
                    variant_example(info)
                ));
            }
            let value = variant(enums, raw)?;
            match value {
                Value::Enum(actual, _) if actual == info => Ok(PropValue::Lit(value)),
                _ => Err(format!("'{raw}' is not a {kind}")),
            }
        }
        PropTy::Value {
            kind,
            writable: false,
        } if kind != ValueKind::Icon => number_value(kind, raw).map(PropValue::Lit),
        PropTy::Scale => theme_scale(raw).map(PropValue::Scale),
        PropTy::Color => theme_color(raw).map(PropValue::Color),
        PropTy::Option(_) => Err(format!(
            "an {} prop takes no default; left out, it is none",
            ty.describe()
        )),
        ty => Err(format!(
            "a {} prop takes no default; the caller always passes it",
            ty.describe()
        )),
    }
}
/// `Name::FirstVariant`, for messages.
pub(super) fn variant_example(info: &EnumInfo) -> String {
    format!(
        "{}::{}",
        info.name(),
        info.variants().first().copied().unwrap_or_default()
    )
}
/// A Rust numeric literal of type `kind`.
pub(super) fn number_value(kind: ValueKind, raw: &str) -> Result<Value, String> {
    Ok(match kind {
        ValueKind::I8 => number_literal::<i8>(raw)?.into_value(),
        ValueKind::U8 => number_literal::<u8>(raw)?.into_value(),
        ValueKind::I32 => number_literal::<i32>(raw)?.into_value(),
        ValueKind::I64 => number_literal::<i64>(raw)?.into_value(),
        ValueKind::U64 => number_literal::<u64>(raw)?.into_value(),
        ValueKind::F32 => number_literal::<f32>(raw)?.into_value(),
        _ => return Err(format!("'{raw}' is not a {kind}")),
    })
}
/// `!expr`, pushing the negation down to the terms.
pub(super) fn negate(expr: BoolExpr) -> BoolExpr {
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
        BoolExpr::Compare(mut c) => {
            c.negate = !c.negate;
            BoolExpr::Compare(c)
        }
    }
}
/// A name resolved for use in a value position.
pub(super) enum Scalar {
    Ref(Ref),
    Lit(Value),
    Text(Vec<TextPart>),
    Bool(BoolExpr),
    /// An `Option` prop left unset, which only optional attributes accept.
    None,
    /// `name.unwrap_or(value)` on an `Option` binding.
    Or(Ref, Value),
}
pub(super) struct Compiler<'r> {
    pub(super) registry: &'r Registry,
    pub(super) bundle: &'r Bundle,
    pub(super) units: Vec<UnitInfo<'r>>,
    /// The root file's frame, then one per instance being compiled, innermost last.
    pub(super) frames: Vec<Frame<'r>>,
    /// The frame names resolve in: the innermost, or a caller's while filling a slot.
    pub(super) frame: usize,
    pub(super) scopes: Vec<Scope<'r>>,
    pub(super) instances: usize,
    /// How many elements enclose the one being compiled, those in components included.
    pub(super) nesting: usize,
    /// Units drawn at least once.
    pub(super) used: HashSet<usize>,
    /// The tag whose choices are being compiled (segmented_control or select), where only
    /// `<choice>` and `<template>` may appear.
    pub(super) choices: Option<&'static str>,
    /// How many dialogs and drawers enclose the element being compiled, for `$close`.
    pub(super) modals: usize,
    /// The form enclosing the element being compiled, for `$submit`, `$reset` and
    /// `validate`: its loop depth and key hash.
    pub(super) form: Option<(Option<usize>, egui::Id)>,
    /// Compiling a component no file draws, with placeholder props.
    pub(super) checking_unused: bool,
    /// The content of each mapped Markdown element being compiled, by block id, until
    /// its component's default slot draws it.
    #[cfg(feature = "markdown")]
    pub(super) markdown_contents: HashMap<usize, crate::ecml::markdown::ContentNode>,
}
/// The prop a `:` attribute's bare name refers to, if it is one.
pub(super) fn leaf_prop<'c, 'r>(
    compiler: &'c Compiler<'r>,
    leaf: Leaf,
) -> Option<&'c (PropTy<'r>, PropValue<'r>)> {
    match leaf {
        Leaf::Name(n) => compiler.current().props.get(n),
        _ => None,
    }
}
/// Hides an instance's root while `visible` is false; a chain hides each branch.
pub(super) fn add_visible(node: &mut Node, visible: BoolExpr) {
    if let Kind::If { branches } = &mut *node.kind {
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
impl<'r> Compiler<'r> {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn push_frame(
        &mut self,
        unit: usize,
        props: HashMap<String, (PropTy<'r>, PropValue<'r>)>,
        slots: HashMap<String, Vec<Element>>,
        usage: Option<Usage>,
        prefix: String,
        chain: Vec<usize>,
        root: Option<(String, String)>,
    ) {
        let element = &self.bundle.units[unit].doc.root();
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
    pub(super) fn targets(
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
    pub(super) fn has_area(&self, unit: usize, seen: &mut HashSet<usize>) -> bool {
        let root = &self.bundle.units[unit].doc.root();
        if !seen.insert(unit) || root.attrs.contains_key("e-for") {
            return false;
        }
        match self.units[unit].tags.get(&root.tag) {
            Some(&component) => self.has_area(component, seen),
            None => !matches!(root.tag.as_str(), "template" | "slot"),
        }
    }
    pub(super) fn current(&self) -> &Frame<'r> {
        &self.frames[self.frame]
    }
    /// `message`, explaining why a name is unknown when the current file is a package's.
    pub(super) fn unknown(&self, message: String) -> String {
        if self.bundle.units[self.current().unit].package.is_some() {
            format!("{message}; {PACKAGE_SCOPE}")
        } else {
            message
        }
    }
    /// `Type::Variant` as the current frame's file names it.
    pub(super) fn variant(&self, path: &str) -> Result<Value, String> {
        variant(&self.units[self.current().unit].enums, path)
    }
    /// The names the current frame's file sees: the application's, or its package's.
    pub(super) fn names(&self) -> &'r Namespace {
        let registry: &'r Registry = self.registry;
        let bundle: &'r Bundle = self.bundle;
        registry.namespace(bundle.units[self.current().unit].package)
    }
    pub(super) fn file(&self) -> Rc<str> {
        self.units[self.current().unit].file.clone()
    }
    pub(super) fn error(&self, element: &Element, attr: &str, message: impl Into<String>) -> Error {
        let offset = element.attrs.get(attr).map_or(element.offset, |a| a.offset);
        self.error_at(self.frame, offset, message)
    }
    /// An error in `frame`'s file, followed by where each enclosing instance is written.
    /// Rejects the bool shorthand on attributes that are not bool, the only ones where
    /// leaving out the value means `"true"`.
    pub(super) fn bare(&self, e: &Element, is_bool: &dyn Fn(&str) -> bool) -> Result<(), Error> {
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
    pub(super) fn error_at(
        &self,
        frame: usize,
        offset: usize,
        message: impl Into<String>,
    ) -> Error {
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
    pub(super) fn attr<'a>(&self, e: &'a Element, name: &str, default: &'a str) -> &'a str {
        e.attrs.get(name).map_or(default, |a| a.value.as_str())
    }
    pub(super) fn choice<'a>(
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
}
