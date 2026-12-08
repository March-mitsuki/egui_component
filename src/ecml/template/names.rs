//! Resolving names: bindings, props, row values, handlers (including `$close`, `$submit`, `$reset`) and lists.
use super::*;

impl<'r> Compiler<'r> {
    pub(super) fn binding(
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
    pub(super) fn scalar(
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
        if let Some(call) = method(name).map_err(|m| self.error(e, attr, m))? {
            return self.unwrap_or(e, attr, call, kind, writable);
        }
        if name.contains("::") {
            let value = self
                .names()
                .variant(name)
                .map_err(|m| self.error(e, attr, self.unknown(m)))?;
            let Value::Enum(info, _) = value else {
                unreachable!("a variant")
            };
            self.check(e, attr, &format!("'{name}'"), ValueKind::Enum(info), kind)?;
            if writable {
                return Err(self.error(
                    e,
                    attr,
                    format!("'{name}' is a variant, which e-model cannot write"),
                ));
            }
            return Ok(Scalar::Lit(value));
        }
        if let Some((ty, value)) = self.current().props.get(name) {
            if let PropTy::Option(Opt::Value(actual)) = *ty {
                self.check(e, attr, &format!("prop '{name}'"), actual, kind)?;
                if writable {
                    return Err(self.error(
                        e,
                        attr,
                        format!("prop '{name}' is {}, which e-model cannot write; declare it as &mut {actual}", ty.describe()),
                    ));
                }
                if !optional {
                    return Err(self.error(
                        e,
                        attr,
                        format!("prop '{name}' is {}, which only optional attributes and Option props accept; declare it as {actual}, with a default if callers may leave it out", ty.describe()),
                    ));
                }
                return Ok(match value {
                    PropValue::Ref(r) => Scalar::Ref(*r),
                    PropValue::Lit(v) => Scalar::Lit(v.clone()),
                    PropValue::Text(t) => Scalar::Text(t.clone()),
                    PropValue::Bool(b) => Scalar::Bool(b.clone()),
                    PropValue::Or(r, v) => Scalar::Or(*r, v.clone()),
                    PropValue::None => Scalar::None,
                    _ => unreachable!("Option value props hold values"),
                });
            }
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
                PropValue::Or(r, v) => Scalar::Or(*r, v.clone()),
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
            let Some(&(index, kind, can_write, is_option)) = self.names().bindings.get(name) else {
                return Err(self.error(e, attr, self.unknown(format!("unknown binding '{name}'"))));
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
    pub(super) fn check(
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
        if kind.is_none()
            && let ValueKind::Enum(info) = actual
        {
            return Err(self.error(
                e,
                attr,
                format!(
                    "{what} is the enum {} and cannot be shown as text; branch with e-if, or return text from a Rust getter",
                    info.name()
                ),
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
    /// attribute also takes an `Option` binding or prop; `None` is an unset `Option` prop.
    pub(super) fn text_parts(
        &self,
        e: &Element,
        attr: &str,
        name: &str,
        optional: bool,
    ) -> Result<Option<Vec<TextPart>>, Error> {
        Ok(Some(
            match self.scalar(e, attr, name, None, false, optional)? {
                Scalar::None => return Ok(None),
                Scalar::Ref(r) | Scalar::Bool(BoolExpr::Binding(r, false)) => {
                    vec![TextPart::Binding(r)]
                }
                Scalar::Lit(v) => vec![TextPart::Literal(v.to_string())],
                Scalar::Or(r, v) => vec![TextPart::Or(r, v.to_string())],
                Scalar::Text(t) => t,
                Scalar::Bool(BoolExpr::Literal(b)) => vec![TextPart::Literal(b.to_string())],
                Scalar::Bool(_) => {
                    return Err(self.error(
                    e,
                    attr,
                    format!("prop '{name}' is given a condition, which can be tested but not shown as text"),
                ));
                }
            },
        ))
    }
    /// The depth and list of the loop whose alias is `alias`, or of a `Row` prop. Aliases
    /// exist only inside their loop, including inside loops nested in it, and only in the
    /// file that writes the loop.
    pub(super) fn row_list(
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
    pub(super) fn event(&self, e: &Element, attr: &str) -> Result<Option<Ref>, Error> {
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
        self.optional_action(e, attr, name, false)
    }
    /// A handler for an optional place: an event, or an `Option<fn()>` prop. `None` is an
    /// unset `Option<fn()>` prop, or with `literal` the word `none`.
    pub(super) fn optional_action(
        &self,
        e: &Element,
        attr: &str,
        name: &str,
        literal: bool,
    ) -> Result<Option<Ref>, Error> {
        if literal && name == "none" {
            return Ok(None);
        }
        match self.current().props.get(name) {
            Some((PropTy::Option(Opt::Handler), PropValue::Handler(r))) => Ok(Some(*r)),
            Some((PropTy::Option(Opt::Handler), _)) => Ok(None),
            _ => self.action(e, attr, name).map(Some),
        }
    }
    /// A validator: a prop, `alias.name` for a row's, or a registered one. `None` is an
    /// unset `Option<Validator>` prop, or the word `none`; only an `optional` place takes them.
    pub(super) fn validator_ref(
        &self,
        e: &Element,
        attr: &str,
        name: &str,
        optional: bool,
    ) -> Result<Option<Ref>, Error> {
        if name == "none" {
            return if optional {
                Ok(None)
            } else {
                Err(self.error(
                    e,
                    attr,
                    "this prop is Validator, so it cannot be none; declare it as Option<Validator>",
                ))
            };
        }
        if let Some((ty, value)) = self.current().props.get(name) {
            return match (ty, value) {
                (PropTy::Validator, PropValue::Validator(r)) => Ok(Some(*r)),
                (PropTy::Option(Opt::Validator), _) if !optional => Err(self.error(
                    e,
                    attr,
                    format!("prop '{name}' is Option<Validator>, which may be none; pass it to an Option<Validator> prop or use it in validate"),
                )),
                (PropTy::Option(Opt::Validator), PropValue::Validator(r)) => Ok(Some(*r)),
                (PropTy::Option(Opt::Validator), _) => Ok(None),
                _ => Err(self.error(
                    e,
                    attr,
                    format!("prop '{name}' is {}, not Validator", ty.describe()),
                )),
            };
        }
        let found = if let Some((alias, field)) = name.split_once('.') {
            let (depth, list) = self.row_list(e, attr, alias)?;
            list.validators
                .get(field)
                .map(|&index| Ref::Row { depth, index })
        } else {
            self.names().validators.get(name).map(|i| Ref::Root(*i))
        };
        found
            .map(Some)
            .ok_or_else(|| self.error(e, attr, self.unknown(format!("unknown validator '{name}'"))))
    }
    pub(super) fn action(&self, e: &Element, attr: &str, name: &str) -> Result<Ref, Error> {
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
            return match (ty, value) {
                (PropTy::Handler, PropValue::Handler(r)) => Ok(*r),
                (PropTy::Option(Opt::Handler), _) => Err(self.error(
                    e,
                    attr,
                    format!("prop '{name}' is Option<fn()>, which may be none; use it in an event such as @click, or pass it to an Option<fn()> prop"),
                )),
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
            self.names().actions.get(name).map(|i| Ref::Root(*i))
        };
        found.ok_or_else(|| self.error(e, attr, self.unknown(format!("unknown handler '{name}'"))))
    }
    /// `$submit` or `$reset` for the enclosing form, or `$submit.<id>` or `$reset.<id>`
    /// for the form with that id, which must be the same one wherever this is drawn.
    pub(super) fn form_handler(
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
    pub(super) fn list_ref(
        &self,
        e: &Element,
        attr: &str,
        list: &str,
    ) -> Result<(Ref, &'r ListNames), Error> {
        let (outer, field) = match list.split_once('.') {
            Some((outer, field)) => (Some(outer), field),
            None => (None, list),
        };
        if !identifier(field) || outer.is_some_and(|o| !identifier(o)) {
            return Err(self.error(e, attr, format!("'{list}' is not a list name")));
        }
        let registry: &'r Namespace = self.names();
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
                    return Err(self.error(
                        e,
                        attr,
                        self.unknown(format!("unknown list '{field}'")),
                    ));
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
}
