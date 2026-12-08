//! Comparisons and `unwrap_or`: the expressions that follow Rust's rules. Both sides of
//! a comparison have one type, with no conversions; a value compared with an `Option`
//! is taken as `Some` of it, as optional attributes take it.
use super::*;

/// Where `pat` first occurs in `s` outside quotes and parentheses.
pub(super) fn find_top(s: &str, pat: &str) -> Option<usize> {
    let (mut quoted, mut escaped, mut depth) = (false, false, 0usize);
    for (i, c) in s.char_indices() {
        if quoted {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '\'' => quoted = false,
                _ => {}
            }
            continue;
        }
        match c {
            '\'' => quoted = true,
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 && s[i..].starts_with(pat) => return Some(i),
            _ => {}
        }
    }
    None
}
/// `s` split at every `pat` outside quotes and parentheses.
pub(super) fn split_top<'s>(mut s: &'s str, pat: &str) -> Vec<&'s str> {
    let mut parts = vec![];
    while let Some(i) = find_top(s, pat) {
        parts.push(&s[..i]);
        s = &s[i + pat.len()..];
    }
    parts.push(s);
    parts
}
/// Whether `s` has a parenthesis that is not a call's, outside quotes: conditions do
/// not group with parentheses.
pub(super) fn has_grouping(s: &str) -> bool {
    let (mut quoted, mut escaped, mut before) = (false, false, ' ');
    for c in s.chars() {
        if quoted {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '\'' => quoted = false,
                _ => {}
            }
            continue;
        }
        match c {
            '\'' => quoted = true,
            '(' if !(before.is_ascii_alphanumeric() || before == '_') => return true,
            _ => {}
        }
        if !c.is_whitespace() {
            before = c;
        }
    }
    false
}
/// `name.unwrap_or(arg)` as `(name, arg)`; `Err` for any other call, since ECML has
/// this one method. `Ok(None)` for a plain name.
pub(super) fn method(name: &str) -> Result<Option<(&str, &str)>, String> {
    let Some(open) = name.find('(') else {
        return Ok(None);
    };
    let (callee, args) = (&name[..open], &name[open + 1..]);
    match (callee.strip_suffix(".unwrap_or"), args.strip_suffix(')')) {
        (Some(base), Some(arg)) if !base.is_empty() => Ok(Some((base, arg.trim()))),
        _ => Err(format!(
            "'{name}' is not a value; ECML's one method is unwrap_or, as in name.unwrap_or('default')"
        )),
    }
}

/// A side of a comparison, before the other side gives a literal its type.
enum Arg {
    Typed {
        operand: Operand,
        kind: ValueKind,
        option: bool,
        literal: bool,
    },
    Number(String),
    None,
}

const OPS: [(&str, CmpOp); 6] = [
    ("==", CmpOp::Eq),
    ("!=", CmpOp::Ne),
    ("<=", CmpOp::Le),
    (">=", CmpOp::Ge),
    ("<", CmpOp::Lt),
    (">", CmpOp::Gt),
];

/// The first comparison operator in `s`, outside quotes and parentheses.
pub(super) fn operator(s: &str) -> Option<(usize, &'static str, CmpOp)> {
    OPS.iter()
        .filter_map(|&(text, op)| find_top(s, text).map(|i| (i, text, op)))
        // At one position `<=` is found before `<`, which `OPS` lists later.
        .min_by_key(|&(i, ..)| i)
}

impl<'r> Compiler<'r> {
    /// The type of a name: a prop's, a row binding's or a root binding's, and whether it
    /// is an `Option`.
    pub(super) fn name_type(
        &self,
        e: &Element,
        attr: &str,
        name: &str,
    ) -> Result<(ValueKind, bool), Error> {
        if let Some((ty, _)) = self.current().props.get(name) {
            return match *ty {
                PropTy::Value { kind, .. } => Ok((kind, false)),
                PropTy::Option(Opt::Value(kind)) => Ok((kind, true)),
                _ => Err(self.error(
                    e,
                    attr,
                    format!("prop '{name}' is {}, which is not a value", ty.describe()),
                )),
            };
        }
        let found = if let Some((alias, field)) = name.split_once('.') {
            let (_, list) = self.row_list(e, attr, alias)?;
            list.bindings.get(field).copied()
        } else {
            self.names().bindings.get(name).copied()
        };
        match found {
            Some((_, kind, _, option)) => Ok((kind, option)),
            None => Err(self.error(e, attr, self.unknown(format!("unknown binding '{name}'")))),
        }
    }
    /// `base.unwrap_or(arg)` in a value position: `base` must be an `Option`, and `arg` a
    /// literal of its type.
    pub(super) fn unwrap_or(
        &self,
        e: &Element,
        attr: &str,
        (base, arg): (&str, &str),
        kind: Option<ValueKind>,
        writable: bool,
    ) -> Result<Scalar, Error> {
        if writable {
            return Err(self.error(
                e,
                attr,
                format!("'{base}.unwrap_or(...)' is a value, which e-model cannot write"),
            ));
        }
        let (actual, option) = self.name_type(e, attr, base)?;
        if !option {
            return Err(self.error(
                e,
                attr,
                format!("'{base}' is {actual}, not an Option, so it needs no unwrap_or"),
            ));
        }
        self.check(e, attr, &format!("'{base}'"), actual, kind)?;
        let default = self
            .literal(actual, arg)
            .map_err(|m| self.error(e, attr, format!("unwrap_or: {m}")))?;
        Ok(
            match self.scalar(e, attr, base, Some(actual), false, true)? {
                Scalar::Ref(r) => Scalar::Or(r, default),
                Scalar::None if actual == ValueKind::Bool => {
                    Scalar::Bool(BoolExpr::Literal(default == Value::Bool(true)))
                }
                Scalar::None => match default {
                    Value::String(s) => Scalar::Text(vec![TextPart::Literal(s)]),
                    v => Scalar::Lit(v),
                },
                other => other,
            },
        )
    }
    /// A literal of type `kind`, as `unwrap_or` and comparisons write them.
    fn literal(&self, kind: ValueKind, src: &str) -> Result<Value, String> {
        let shape = || format!("expected a literal {kind} such as {}", example(kind));
        if let ValueKind::Enum(info) = kind
            && let Some((Leaf::Name(n), rest)) = leaf(src)
            && n.contains("::")
            && rest.trim().is_empty()
        {
            return match self.names().variant(n)? {
                Value::Enum(actual, _) if actual != info => {
                    Err(format!("'{n}' is a {}, not a {kind}", actual.name()))
                }
                v => Ok(v),
            };
        }
        let (l, rest) = leaf(src).ok_or_else(shape)?;
        if !rest.trim().is_empty() {
            return Err(shape());
        }
        match (l, kind) {
            (Leaf::Word(w), ValueKind::String) => Ok(Value::String(unescape(w))),
            (Leaf::Name("true"), ValueKind::Bool) => Ok(Value::Bool(true)),
            (Leaf::Name("false"), ValueKind::Bool) => Ok(Value::Bool(false)),
            (Leaf::Number(n), _) => number_value(kind, n),
            (Leaf::Name("none"), _) => Err("the default is a value, not none".into()),
            (Leaf::Name(n), _) => Err(format!(
                "'{n}' is a name; the default is a literal such as {}, or compute it in a Rust getter",
                example(kind)
            )),
            _ => Err(shape()),
        }
    }
    /// `left op right`, written in a condition.
    pub(super) fn comparison(
        &self,
        e: &Element,
        attr: &str,
        src: &str,
        (at, text, op): (usize, &str, CmpOp),
    ) -> Result<BoolExpr, Error> {
        let fail = |m: String| Err(self.error(e, attr, m));
        let (left, right) = (src[..at].trim(), src[at + text.len()..].trim());
        if let Some(name) = left.strip_prefix('!') {
            return fail(format!(
                "! negates a bool, not a comparison; write {name} != {right}"
            ));
        }
        if operator(right).is_some() {
            return fail(
                "comparisons do not chain, as in Rust; join them with &&: a < b && b < c".into(),
            );
        }
        let ordering = !matches!(op, CmpOp::Eq | CmpOp::Ne);
        let side = |s: &str| self.side(e, attr, s);
        let (l, r) = (side(left)?, side(right)?);
        let describe = |kind: ValueKind, option: bool| {
            if option {
                format!("Option<{kind}>")
            } else {
                kind.to_string()
            }
        };
        let (left_op, right_op) = match (l, r) {
            (
                Arg::Typed {
                    operand: lo,
                    kind: lk,
                    option: lopt,
                    literal: llit,
                },
                Arg::Typed {
                    operand: ro,
                    kind: rk,
                    option: ropt,
                    literal: rlit,
                },
            ) => {
                if llit && rlit {
                    return self.both_literals(e, attr, src);
                }
                if lk != rk {
                    return fail(format!(
                        "cannot compare {} with {}; both sides have one type",
                        describe(lk, lopt),
                        describe(rk, ropt)
                    ));
                }
                if ordering && (lopt || ropt) {
                    let name = if lopt { left } else { right };
                    return fail(no_order(name, lk));
                }
                self.check_order(e, attr, ordering, lk)?;
                (lo, ro)
            }
            (
                Arg::Typed {
                    operand,
                    kind,
                    option,
                    literal: false,
                },
                other,
            ) => {
                let other = self.untyped(e, attr, other, (left, kind, option), ordering)?;
                (operand, other)
            }
            (
                other,
                Arg::Typed {
                    operand,
                    kind,
                    option,
                    literal: false,
                },
            ) => {
                let other = self.untyped(e, attr, other, (right, kind, option), ordering)?;
                (other, operand)
            }
            _ => return self.both_literals(e, attr, src),
        };
        let (left, right) = (left_op, right_op);
        Ok(BoolExpr::Compare(Box::new(Comparison {
            left,
            op,
            right,
            negate: false,
        })))
    }
    fn both_literals(&self, e: &Element, attr: &str, src: &str) -> Result<BoolExpr, Error> {
        Err(self.error(
            e,
            attr,
            format!("'{}' compares two literals; one side is a name", src.trim()),
        ))
    }
    /// A number literal or `none` compared with `name`, a value of type `kind`.
    fn untyped(
        &self,
        e: &Element,
        attr: &str,
        side: Arg,
        (name, kind, option): (&str, ValueKind, bool),
        ordering: bool,
    ) -> Result<Operand, Error> {
        let fail = |m: String| Err(self.error(e, attr, m));
        if ordering && option {
            return fail(no_order(name, kind));
        }
        let operand = match side {
            Arg::Number(n) if is_number(kind) => {
                Operand::Lit(number_value(kind, &n).map_err(|m| self.error(e, attr, m))?)
            }
            Arg::Number(n) => {
                let ty = if option {
                    format!("Option<{kind}>")
                } else {
                    kind.to_string()
                };
                return fail(format!(
                    "cannot compare {name}, a {ty}, with the number {n}"
                ));
            }
            Arg::None if !option => {
                return fail(format!(
                    "{name} is {kind}, not an Option, so it is never none"
                ));
            }
            Arg::None if ordering => {
                return fail("none has no order; compare it with == or !=".into());
            }
            Arg::None => Operand::Lit(Value::None),
            Arg::Typed { .. } => unreachable!("a literal of its own type"),
        };
        self.check_order(e, attr, ordering, kind)?;
        Ok(operand)
    }
    fn check_order(
        &self,
        e: &Element,
        attr: &str,
        ordering: bool,
        kind: ValueKind,
    ) -> Result<(), Error> {
        match kind {
            ValueKind::Icon => Err(self.error(e, attr, "icons cannot be compared")),
            ValueKind::Bool if ordering => Err(self.error(
                e,
                attr,
                "bools have no order here; compare them with == or !=",
            )),
            ValueKind::Enum(info) if ordering => Err(self.error(
                e,
                attr,
                format!(
                    "{} is an enum, which has no order; compare it with == or !=",
                    info.name()
                ),
            )),
            _ => Ok(()),
        }
    }
    fn side(&self, e: &Element, attr: &str, src: &str) -> Result<Arg, Error> {
        let fail = |m: String| Err(self.error(e, attr, m));
        let Some((l, rest)) = leaf(src) else {
            return fail(format!("expected a name or a literal, found '{src}'"));
        };
        if !rest.trim().is_empty() {
            return fail(format!(
                "unexpected '{}' after '{}'",
                rest.trim(),
                &src[..src.len() - rest.len()]
            ));
        }
        let typed = |operand, kind, literal| Arg::Typed {
            operand,
            kind,
            option: false,
            literal,
        };
        Ok(match l {
            Leaf::Word(w) => typed(
                Operand::Lit(Value::String(unescape(w))),
                ValueKind::String,
                true,
            ),
            Leaf::Number(n) => Arg::Number(n.to_owned()),
            Leaf::Name("none") => Arg::None,
            Leaf::Name(b @ ("true" | "false")) => typed(
                Operand::Lit(Value::Bool(b == "true")),
                ValueKind::Bool,
                true,
            ),
            Leaf::Theme(t) => {
                return fail(format!("{t} cannot be compared; comparisons take values"));
            }
            Leaf::Name(name) if name.contains("::") && !name.contains('(') => {
                let value = self
                    .names()
                    .variant(name)
                    .map_err(|m| self.error(e, attr, self.unknown(m)))?;
                let Value::Enum(info, _) = value else {
                    unreachable!("a variant")
                };
                typed(Operand::Lit(value), ValueKind::Enum(info), true)
            }
            Leaf::Name(name) => {
                let call = method(name).map_err(|m| self.error(e, attr, m))?;
                let (kind, option) = match call {
                    Some((base, _)) => (self.name_type(e, attr, base)?.0, false),
                    None => self.name_type(e, attr, name)?,
                };
                if kind == ValueKind::Icon {
                    return fail("icons cannot be compared".into());
                }
                let operand = match self.scalar(e, attr, name, Some(kind), false, true)? {
                    Scalar::Ref(r) => Operand::Ref(r),
                    Scalar::Lit(v) => Operand::Lit(v),
                    Scalar::Text(t) => Operand::Text(t),
                    Scalar::Bool(b) => Operand::Bool(Box::new(b)),
                    Scalar::None => Operand::Lit(Value::None),
                    Scalar::Or(r, v) => Operand::Or(r, v),
                };
                Arg::Typed {
                    operand,
                    kind,
                    option,
                    literal: false,
                }
            }
        })
    }
}

fn no_order(name: &str, kind: ValueKind) -> String {
    format!(
        "{name} is Option<{kind}>, which has no order here; give it a value first, as in {name}.unwrap_or({})",
        example(kind)
    )
}
fn is_number(kind: ValueKind) -> bool {
    matches!(
        kind,
        ValueKind::I8
            | ValueKind::U8
            | ValueKind::I32
            | ValueKind::I64
            | ValueKind::U64
            | ValueKind::F32
    )
}
fn example(kind: ValueKind) -> String {
    match kind {
        ValueKind::String => "''".into(),
        ValueKind::Bool => "false".into(),
        ValueKind::F32 => "0.0".into(),
        ValueKind::Icon => "an icon".into(),
        ValueKind::Enum(info) => variant_example(info),
        _ => "0".into(),
    }
}
