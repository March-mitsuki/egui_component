//! Imported components, their props and slots, and Rust widgets (`x-` tags).
use super::*;

impl<'r> Compiler<'r> {
    /// `<x-name>` or `<x-alias.name>`: a registered Rust widget, its props, events and slots.
    #[inline(never)]
    pub(super) fn widget(&mut self, mut e: Element, path: &str) -> Result<Kind, Error> {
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
            let Some(names) = self.names().widgets.get(name) else {
                return Err(self.error(
                    &e,
                    "",
                    if self.bundle.units[self.current().unit].package.is_some() {
                        format!(
                            "unknown Rust widget '{name}'; register it on the Package with .widget(\"{name}\", ...), since {PACKAGE_SCOPE}"
                        )
                    } else {
                        format!(
                            "unknown Rust widget '{name}'; register it with .widget(\"{name}\", ...)"
                        )
                    },
                ));
            };
            (Ref::Root(names.index), names.clone())
        };
        let props = self.widget_props(&e, &names)?;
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
            click: self.event(&e, "@click")?,
            double_click: self.event(&e, "@double_click")?,
            secondary_click: self.event(&e, "@secondary_click")?,
        })
    }
    /// The props of a Rust widget's tag, in declaration order.
    #[inline(never)]
    fn widget_props(
        &self,
        e: &Element,
        names: &WidgetNames,
    ) -> Result<Vec<Option<WidgetProp>>, Error> {
        const COMMON: &[&str] = &[
            "id",
            "visible",
            ":visible",
            "disabled",
            ":disabled",
            "@click",
            "@double_click",
            "@secondary_click",
        ];
        for attr in e.attrs.keys() {
            let prop = attr.strip_prefix(':').unwrap_or(attr);
            if !COMMON.contains(&attr.as_str())
                && !names.props.iter().any(|(name, _, _, _)| name == prop)
            {
                let declared: Vec<&str> =
                    names.props.iter().map(|(n, _, _, _)| n.as_str()).collect();
                let hint = if declared.is_empty() {
                    "it declares no props".to_owned()
                } else {
                    format!("its props are {}", declared.join(", "))
                };
                return Err(self.error(
                    e,
                    attr,
                    format!("unknown attribute '{attr}' on <{}>; {hint}", e.tag),
                ));
            }
        }
        self.bare(e, &|attr| {
            ["visible", "disabled"].contains(&attr)
                || names.props.iter().any(|(name, kind, _, access)| {
                    name == attr && *kind == ValueKind::Bool && *access == PropAccess::Read
                })
        })?;
        let mut props = vec![];
        for (name, kind, optional, access) in &names.props {
            let (name, optional) = (name.as_str(), *optional);
            if *access != PropAccess::Read {
                let dynamic = format!(":{name}");
                let Some(attr) = e.attrs.get(&dynamic) else {
                    if optional && !e.attrs.contains_key(name) {
                        props.push(None);
                        continue;
                    }
                    let what = match access {
                        PropAccess::Write => format!("&mut {kind}"),
                        _ => "fn()".into(),
                    };
                    let hint = if e.attrs.contains_key(name) {
                        format!("; pass a name with :{name}=\"...\"")
                    } else {
                        String::new()
                    };
                    return Err(self.error(
                        e,
                        name,
                        format!("<{}> needs prop '{name}' ({what}){hint}", e.tag),
                    ));
                };
                let value = attr.value.trim();
                props.push(match access {
                    PropAccess::Write => Some(WidgetProp::Model(self.binding(
                        e,
                        &dynamic,
                        value,
                        Some(*kind),
                        true,
                        false,
                    )?)),
                    _ if optional => self
                        .optional_action(e, &dynamic, value, true)?
                        .map(WidgetProp::Handler),
                    _ => Some(WidgetProp::Handler(self.action(e, &dynamic, value)?)),
                });
                continue;
            }
            if !e.attrs.contains_key(name) && !e.attrs.contains_key(&format!(":{name}")) {
                if optional {
                    props.push(None);
                    continue;
                }
                return Err(self.error(e, "", format!("<{}> needs prop '{name}' ({kind})", e.tag)));
            }
            let written = "a written prop";
            props.push(Some(match kind {
                ValueKind::String => {
                    WidgetProp::Text(self.text_attr(e, name, optional)?.expect(written))
                }
                ValueKind::Bool => {
                    // An optional one also takes none and an Option<bool> name.
                    let dynamic = format!(":{name}");
                    let lone = e.attrs.get(&dynamic).and_then(|a| {
                        leaf(a.value.trim()).and_then(|(l, rest)| match l {
                            Leaf::Name(n) if rest.trim().is_empty() => Some(n.to_owned()),
                            _ => None,
                        })
                    });
                    match lone {
                        Some(n) if optional && n == "none" => {
                            props.push(None);
                            continue;
                        }
                        Some(n)
                            if optional
                                && !n.contains('(')
                                && matches!(
                                    self.name_type(e, &dynamic, &n),
                                    Ok((ValueKind::Bool, true))
                                ) =>
                        {
                            WidgetProp::OptBool(
                                match self.scalar(
                                    e,
                                    &dynamic,
                                    &n,
                                    Some(ValueKind::Bool),
                                    false,
                                    true,
                                )? {
                                    Scalar::Ref(r) => Operand::Ref(r),
                                    Scalar::Bool(b) => Operand::Bool(Box::new(b)),
                                    Scalar::Or(r, v) => Operand::Or(r, v),
                                    Scalar::None => Operand::Lit(Value::None),
                                    Scalar::Lit(v) => Operand::Lit(v),
                                    Scalar::Text(_) => unreachable!("a bool"),
                                },
                            )
                        }
                        _ => WidgetProp::Bool(self.flag(e, name)?),
                    }
                }
                ValueKind::I8 => WidgetProp::I8(
                    self.numeric(e, name, &|_| Ok(()), optional)?
                        .expect(written),
                ),
                ValueKind::U8 => WidgetProp::U8(
                    self.numeric(e, name, &|_| Ok(()), optional)?
                        .expect(written),
                ),
                ValueKind::I32 => WidgetProp::I32(
                    self.numeric(e, name, &|_| Ok(()), optional)?
                        .expect(written),
                ),
                ValueKind::I64 => WidgetProp::I64(
                    self.numeric(e, name, &|_| Ok(()), optional)?
                        .expect(written),
                ),
                ValueKind::U64 => WidgetProp::U64(
                    self.numeric(e, name, &|_| Ok(()), optional)?
                        .expect(written),
                ),
                ValueKind::F32 => WidgetProp::F32(
                    self.numeric(e, name, &|_| Ok(()), optional)?
                        .expect(written),
                ),
                ValueKind::Icon => WidgetProp::Icon(self.icon(e, name, optional)?.expect(written)),
                ValueKind::Color => WidgetProp::Color(
                    self.optional(e, name, &|leaf| match leaf {
                        // `name="none"`, and `none` in a `:` attribute.
                        Leaf::Word("none") | Leaf::Name("none") if optional => Ok(None),
                        leaf => self.color(leaf).map(Some),
                    })?
                    .expect(written),
                ),
                ValueKind::Enum(info) => match self.enum_attr(e, name, info, optional)? {
                    Some(operand) => WidgetProp::Enum(operand),
                    None => {
                        props.push(None);
                        continue;
                    }
                },
            }));
        }
        Ok(props)
    }
    /// An enum attribute, `name="Type::Variant"` or `:name="value"`; `None` for
    /// `:name="none"` on an `optional` one.
    fn enum_attr(
        &self,
        e: &Element,
        name: &str,
        info: &'static EnumInfo,
        optional: bool,
    ) -> Result<Option<Operand>, Error> {
        let dynamic = format!(":{name}");
        let (attr, src) = match (e.attrs.get(name), e.attrs.get(&dynamic)) {
            (Some(_), Some(_)) => {
                return Err(self.error(
                    e,
                    &dynamic,
                    format!("cannot combine {name} and {dynamic}"),
                ));
            }
            (Some(a), None) => (name.to_owned(), a.value.trim()),
            (None, Some(a)) => (dynamic.clone(), a.value.trim()),
            (None, None) => unreachable!("a written prop"),
        };
        let name_leaf = match leaf(src) {
            Some((Leaf::Name(n), rest)) if rest.trim().is_empty() => Some(n),
            _ => None,
        };
        let Some(n) = name_leaf.filter(|n| attr == dynamic || n.contains("::")) else {
            return Err(self.error(
                e,
                &attr,
                format!(
                    "'{name}' is {}; write a variant, such as {name}=\"{}\", or pass a value with {dynamic}=\"...\"",
                    info.name(),
                    variant_example(info)
                ),
            ));
        };
        if optional && n == "none" {
            return Ok(None);
        }
        Ok(Some(
            match self.scalar(e, &attr, n, Some(ValueKind::Enum(info)), false, optional)? {
                Scalar::Ref(r) => Operand::Ref(r),
                Scalar::Lit(v) => Operand::Lit(v),
                Scalar::Or(r, v) => Operand::Or(r, v),
                Scalar::None => return Ok(None),
                Scalar::Text(_) | Scalar::Bool(_) => unreachable!("an enum"),
            },
        ))
    }
    /// `<Name ...>` for an imported file: checks the props and slots it is given, then
    /// compiles the file's root in a frame of its own.
    #[inline(never)]
    pub(super) fn instance(
        &mut self,
        mut e: Element,
        path: String,
        unit: usize,
    ) -> Result<Node, Error> {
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
                            } | PropTy::Option(Opt::Value(ValueKind::Bool))
                        )
                })
        })?;
        let mut props = HashMap::new();
        for (name, ty, default) in decls {
            let value = match self.prop_arg(&e, &name, ty)? {
                Some(value) => value,
                None if matches!(ty, PropTy::Option(_)) => PropValue::None,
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
        self.instantiate(e, path, unit, props, slots)
    }
    /// An instance of `unit` written as `e`, whose props and slot contents are known.
    #[inline(never)]
    pub(super) fn instantiate(
        &mut self,
        e: Element,
        path: String,
        unit: usize,
        props: HashMap<String, (PropTy<'r>, PropValue<'r>)>,
        slots: HashMap<String, Vec<Element>>,
    ) -> Result<Node, Error> {
        let caller = self.frame;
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
        let root_element = self.bundle.units[unit].doc.root().clone();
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
    #[inline(never)]
    pub(super) fn prop_arg(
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
            Scalar::None => PropValue::None,
            Scalar::Or(r, v) => PropValue::Or(r, v),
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
            PropTy::Value {
                kind: ValueKind::Enum(info),
                ..
            } => match self.enum_attr(e, name, info, false)? {
                Some(Operand::Ref(r)) => PropValue::Ref(r),
                Some(Operand::Lit(v)) => PropValue::Lit(v),
                Some(Operand::Or(r, v)) => PropValue::Or(r, v),
                _ => unreachable!("a required enum value"),
            },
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
            PropTy::Validator => {
                if !is_dynamic {
                    return needs_name("a validator");
                }
                match self.validator_ref(e, &attr, &value, false)? {
                    Some(r) => PropValue::Validator(r),
                    None => unreachable!("a required validator is never none"),
                }
            }
            PropTy::Option(Opt::Handler) => {
                if !is_dynamic {
                    return needs_name("a handler or none");
                }
                match self.optional_action(e, &attr, &value, true)? {
                    Some(r) => PropValue::Handler(r),
                    None => PropValue::None,
                }
            }
            PropTy::Option(Opt::Validator) => {
                if !is_dynamic {
                    return needs_name("a validator or none");
                }
                match self.validator_ref(e, &attr, &value, true)? {
                    Some(r) => PropValue::Validator(r),
                    None => PropValue::None,
                }
            }
            PropTy::Option(Opt::Value(kind)) => {
                // A name may be none, an Option binding or prop; anything else is passed
                // as the T it would be, which for bool is any condition.
                let lone = kind != ValueKind::Bool
                    || leaf(value.trim()).is_some_and(|(_, rest)| rest.trim().is_empty());
                if is_dynamic
                    && lone
                    && let Leaf::Name(n) = single(&value)?
                {
                    if n == "none" {
                        return Ok(Some(PropValue::None));
                    }
                    let writable = false;
                    return Ok(Some(from_scalar(self.scalar(
                        e,
                        &attr,
                        n,
                        Some(kind),
                        writable,
                        true,
                    )?)));
                }
                return self.prop_arg(
                    e,
                    name,
                    PropTy::Value {
                        kind,
                        writable: false,
                    },
                );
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
    #[inline(never)]
    pub(super) fn slot_contents(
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
    pub(super) fn fill_slots(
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
    pub(super) fn no_slot(&self, tag: &str, unit: usize, name: &str) -> String {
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
    #[inline(never)]
    pub(super) fn slot(&mut self, e: Element, path: String) -> Result<Node, Error> {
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
            kind: Box::new(Kind::Fragment { children }),
        })
    }
    /// Compiles a component no file draws, with placeholder props, so its mistakes are
    /// reported before it is used. The result is discarded.
    pub(super) fn check_unused(&mut self, unit: usize) -> Result<(), Error> {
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
                    PropTy::Validator => PropValue::Validator(Ref::Root(0)),
                    PropTy::Option(_) => PropValue::None,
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
        let root = self.bundle.units[unit].doc.root().clone();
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
