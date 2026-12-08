//! Names registered in Rust, and `Registry::compile`, which turns parsed files into a tree.
use super::*;

/// What templates may write on a registered widget's tag.
#[derive(Clone)]
pub(super) struct WidgetNames {
    pub(super) index: usize,
    /// Declared props: name, type, whether it is an `Option`, and how the widget uses it.
    pub(super) props: Vec<(String, ValueKind, bool, PropAccess)>,
    pub(super) slots: Vec<String>,
}
/// Attributes every widget tag takes, which its props cannot be named.
pub(super) const WIDGET_ATTRS: &[&str] = &["id", "visible", "disabled", "tooltip"];
/// The names of `widgets`, whose indices count from `offset`.
pub(super) fn widget_names<S>(
    widgets: &[Widget<S>],
    offset: usize,
    scope: &str,
) -> Result<HashMap<String, WidgetNames>, String> {
    let mut result = HashMap::new();
    for (index, widget) in widgets.iter().enumerate() {
        let index = offset + index;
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
            if prop.access == PropAccess::Write && (prop.optional || prop.kind == ValueKind::Icon) {
                return Err(format!(
                    "model prop '{}' on widget '{}' is {}; a model takes String, bool, a number or an enum",
                    prop.name,
                    widget.name,
                    if prop.optional {
                        "an Option"
                    } else {
                        "an icon"
                    }
                ));
            }
            if props.iter().any(|(name, _, _, _)| *name == prop.name) {
                return Err(format!(
                    "prop '{}' is declared twice on widget '{}'",
                    prop.name, widget.name
                ));
            }
            props.push((prop.name.clone(), prop.kind, prop.optional, prop.access));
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
/// The enums one set of files sees, by name.
fn enum_names(
    enums: &[&'static EnumInfo],
    scope: &str,
) -> Result<HashMap<&'static str, &'static EnumInfo>, String> {
    let mut result = HashMap::new();
    for &info in enums {
        if !identifier(info.name()) {
            return Err(format!("invalid enum name '{}'{scope}", info.name()));
        }
        if let Some(old) = result.insert(info.name(), info) {
            return Err(if old == info {
                format!("enum '{}' is registered twice{scope}", info.name())
            } else {
                format!("two different enums are named '{}'{scope}", info.name())
            });
        }
    }
    Ok(result)
}
/// Checks with `registered` that every enum the widgets' props use is registered.
type Registered<'a> = dyn Fn(ValueKind, &dyn Fn() -> String) -> Result<(), String> + 'a;
fn check_widgets<S>(
    widgets: &[Widget<S>],
    scope: &str,
    registered: &Registered,
) -> Result<(), String> {
    for w in widgets {
        for p in &w.props {
            registered(p.kind, &|| {
                format!("prop '{}' of widget '{}'{scope}", p.name, w.name)
            })?;
        }
    }
    Ok(())
}
/// [`check_widgets`] for lists, their row bindings and row widgets, and their child lists.
fn check_lists<S>(lists: &[List<S>], registered: &Registered) -> Result<(), String> {
    for list in lists {
        for b in &list.bindings {
            registered(b.kind, &|| {
                format!("row binding '{}' in list '{}'", b.name, list.name)
            })?;
        }
        check_widgets(
            &list.widgets,
            &format!(" in list '{}'", list.name),
            registered,
        )?;
        check_lists(&list.lists, registered)?;
    }
    Ok(())
}
/// A registered value: its index, type, whether `.model()` made it writable, and whether
/// it is an `Option`.
pub(super) type Names = HashMap<String, (usize, ValueKind, bool, bool)>;

pub(super) struct ListNames {
    pub(super) index: usize,
    /// `todos`, or `projects.tasks` for a child list, as `Row<...>` and `List<...>` name it.
    pub(super) path: String,
    pub(super) bindings: Names,
    pub(super) actions: HashMap<String, usize>,
    pub(super) validators: HashMap<String, usize>,
    pub(super) lists: HashMap<String, ListNames>,
    pub(super) widgets: HashMap<String, WidgetNames>,
}
impl ListNames {
    pub(super) fn new<S>(index: usize, list: &List<S>, path: String) -> Result<Self, String> {
        let mut names = Self {
            index,
            path,
            bindings: HashMap::new(),
            actions: HashMap::new(),
            validators: HashMap::new(),
            lists: HashMap::new(),
            widgets: widget_names(&list.widgets, 0, &format!(" in list '{}'", list.name))?,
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
pub(super) fn lists<S>(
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
/// Built-in tags; imported names may not shadow them.
pub(super) const BUILT_INS: &[&str] = &[
    "layout",
    "frame",
    "template",
    "slot",
    "choice",
    "card",
    "scroll_area",
    "virtual_list",
    "separator",
    "text",
    "button",
    "icon_button",
    "link",
    "icon",
    "avatar",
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
pub(super) const MAX_DEPTH: usize = 32;
pub(super) const MAX_INSTANCES: usize = 4096;
/// The names one set of files sees: the application's registrations, or a package's
/// widgets alone.
#[derive(Default)]
pub(super) struct Namespace {
    pub(super) bindings: Names,
    pub(super) actions: HashMap<String, usize>,
    pub(super) validators: HashMap<String, usize>,
    pub(super) lists: HashMap<String, ListNames>,
    pub(super) widgets: HashMap<String, WidgetNames>,
    /// Enums registered with `enum_type`, by name.
    pub(super) enums: HashMap<&'static str, &'static EnumInfo>,
}
pub(in crate::ecml) struct Registry {
    pub(super) app: Namespace,
    /// Each package's namespace, by package index.
    pub(super) packages: Vec<Namespace>,
}
impl Registry {
    /// `widgets` holds the application's widgets, then each package's, at the ranges
    /// `packages` gives.
    pub fn new<S>(
        bindings: &[Binding<S>],
        actions: &[Action<S>],
        validators: &[Validator<S>],
        lists: &[List<S>],
        widgets: &[Widget<S>],
        enums: &[&'static EnumInfo],
        packages: &[crate::ecml::package::Scope],
    ) -> Result<Self, String> {
        let own = packages
            .first()
            .map_or(widgets.len(), |scope| scope.widgets.start);
        let mut result = Namespace {
            bindings: HashMap::new(),
            actions: HashMap::new(),
            validators: HashMap::new(),
            lists: HashMap::new(),
            widgets: widget_names(&widgets[..own], 0, "")?,
            enums: enum_names(enums, "")?,
        };
        let registered = |kind: ValueKind, what: &dyn Fn() -> String| match kind {
            // An enum the application registers, or one a registered package exports.
            ValueKind::Enum(info)
                if result.enums.get(info.name()) != Some(&info)
                    && !packages.iter().any(|p| p.enums.contains(&info)) =>
            {
                Err(format!(
                    "{} has type {}, an enum that neither the application registers nor a package exports; add .enum_type::<{}>()",
                    what(),
                    info.name(),
                    info.name()
                ))
            }
            _ => Ok(()),
        };
        for b in bindings {
            registered(b.kind, &|| format!("binding '{}'", b.name))?;
        }
        check_widgets(&widgets[..own], "", &registered)?;
        check_lists(lists, &registered)?;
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
        let mut namespaces = vec![];
        for scope in packages {
            let names = Namespace {
                widgets: widget_names(
                    &widgets[scope.widgets.clone()],
                    scope.widgets.start,
                    " in a package",
                )?,
                enums: enum_names(&scope.enums, " in a package")?,
                ..Namespace::default()
            };
            let registered = |kind: ValueKind, what: &dyn Fn() -> String| match kind {
                ValueKind::Enum(info) if names.enums.get(info.name()) != Some(&info) => {
                    Err(format!(
                        "{} in a package has type {}, an enum the package does not register; add .enum_type::<{}>() to the package",
                        what(),
                        info.name(),
                        info.name()
                    ))
                }
                _ => Ok(()),
            };
            check_widgets(&widgets[scope.widgets.clone()], "", &registered)?;
            namespaces.push(names);
        }
        Ok(Self {
            app: result,
            packages: namespaces,
        })
    }
    /// The namespace of the application's files, or of `package`'s.
    pub(super) fn namespace(&self, package: Option<usize>) -> &Namespace {
        match package {
            None => &self.app,
            Some(p) => &self.packages[p],
        }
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
            #[cfg(feature = "markdown")]
            markdown_contents: HashMap::new(),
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
        #[cfg(feature = "markdown")]
        for (name, unit) in &bundle.elements {
            compiler.check_mapping(name, *unit)?;
        }
        #[cfg(feature = "markdown")]
        let node = match &bundle.units[0].markdown {
            Some(markdown) => compiler.markdown(markdown)?,
            None => compiler.root(root)?,
        };
        #[cfg(not(feature = "markdown"))]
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
    pub(super) fn unit_info<'r>(
        &'r self,
        bundle: &Bundle,
        index: usize,
        unit: &crate::ecml::source::Unit,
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
            let ty = self
                .namespace(unit.package)
                .prop_type(&prop.ty)
                .map_err(|m| match unit.package {
                    Some(_) if m.starts_with("unknown list") => {
                        at(prop.offset, format!("{m}; {PACKAGE_SCOPE}"))
                    }
                    _ => at(prop.offset, m),
                })?;
            let default = match &prop.default {
                None => None,
                Some((raw, offset)) => Some(
                    default_value(self.namespace(unit.package), ty, raw)
                        .map_err(|m| at(*offset, m))?,
                ),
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
}
impl Namespace {
    /// `Type::Variant`: an enum's variant, as a value of that enum.
    pub(super) fn variant(&self, path: &str) -> Result<Value, String> {
        let (ty, variant) = path.split_once("::").unwrap_or((path, ""));
        let Some(info) = self.enums.get(ty) else {
            return Err(format!(
                "unknown enum '{ty}'; register it with enum_type::<{ty}>()"
            ));
        };
        match info.variants().iter().position(|v| *v == variant) {
            Some(index) => Ok(Value::Enum(info, index)),
            None => Err(format!(
                "{ty} has no variant '{variant}'; its variants are {}",
                info.variants().join(", ")
            )),
        }
    }
    pub(super) fn prop_type(&self, ty: &PropType) -> Result<PropTy<'_>, String> {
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
                "u64" => PropTy::Value {
                    kind: ValueKind::U64,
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
                "Validator" => PropTy::Validator,
                _ => match self.enums.get(name) {
                    Some(info) => PropTy::Value {
                        kind: ValueKind::Enum(info),
                        writable: false,
                    },
                    None => {
                        return Err(format!(
                            "unknown type '{name}'; props take String, bool, i8, u8, i32, i64, u64, f32, icon, Color, Color32, an enum registered with enum_type, &mut T, fn(), Validator, Row<list>, List<list> or Option<T>"
                        ));
                    }
                },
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
                        "'&mut {name}' is not writable; &mut takes String, bool, a number or an enum"
                    ));
                }
            },
            PropType::Fn => PropTy::Handler,
            PropType::Row(path) => PropTy::Row(list(path)?),
            PropType::List(path) => PropTy::List(list(path)?),
            PropType::Option(inner) => PropTy::Option(match self.prop_type(inner)? {
                PropTy::Value {
                    kind,
                    writable: false,
                } => Opt::Value(kind),
                PropTy::Handler => Opt::Handler,
                PropTy::Validator => Opt::Validator,
                other => {
                    return Err(format!(
                        "Option<{}> is not a prop type; Option takes String, bool, a number, an enum, icon, fn() or Validator",
                        other.describe()
                    ));
                }
            }),
        })
    }
}
/// A registered or template name. `true`, `false` and `none` are reserved for literals.
pub(super) fn identifier(s: &str) -> bool {
    let mut chars = s.chars();
    !RESERVED.contains(&s)
        && chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}
pub(super) const RESERVED: &[&str] = &["true", "false", "none"];
/// Why `name` failed [`identifier`], when it is a reserved word.
pub(super) fn reserved_hint(name: &str) -> &'static str {
    if RESERVED.contains(&name) {
        "; true, false and none are reserved for literals"
    } else {
        ""
    }
}
