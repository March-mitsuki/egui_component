//! Attribute values: lengths, numbers, conditions, `:` expressions, text, and `Style` fields.
use super::*;

impl<'r> Compiler<'r> {
    /// A numeric attribute of egui type `T`: a literal (`name="4"`), or with a colon a
    /// literal, a `T` binding, or `cond ? a : b`. `check` restricts literals further.
    /// An `optional` attribute also takes `none` and `Option<T>` bindings.
    pub(super) fn numeric<T: Numeric>(
        &self,
        e: &Element,
        name: &str,
        check: &dyn Fn(T) -> Result<(), String>,
        optional: bool,
    ) -> Result<Option<Expr<Num<T>>>, Error> {
        self.optional(e, name, &|leaf| self.number(e, name, check, optional, leaf))
    }
    /// One value of a numeric attribute.
    fn number<T: Numeric>(
        &self,
        e: &Element,
        name: &str,
        check: &dyn Fn(T) -> Result<(), String>,
        optional: bool,
        leaf: Leaf,
    ) -> Result<Num<T>, String> {
        let dynamic = format!(":{name}");
        match leaf {
            Leaf::Number(n) => {
                let value = number_literal::<T>(n)?;
                check(value).map(|()| Num::Lit(value))
            }
            Leaf::Name("none") if optional => Ok(Num::None),
            Leaf::Name(n) => match self.scalar(e, &dynamic, n, Some(T::KIND), false, optional) {
                Ok(Scalar::Ref(r)) => Ok(Num::Bind(r)),
                Ok(Scalar::Or(r, v)) => Ok(Num::Or(r, T::from_value(&v).expect("checked type"))),
                Ok(Scalar::Lit(v)) => Ok(Num::Lit(T::from_value(&v).expect("checked type"))),
                Ok(Scalar::None) => Ok(Num::None),
                Ok(_) => unreachable!("numeric props hold numbers"),
                Err(error) => Err(error.message),
            },
            Leaf::Word(w) if !e.attrs.contains_key(&dynamic) => Err(format!(
                "'{w}' is not a number; write {} such as {}, or {dynamic}=\"{w}\" for a binding",
                T::KIND,
                T::EXAMPLE
            )),
            Leaf::Word(w) => Err(format!("'{w}' is not a number; write numbers unquoted")),
            Leaf::Theme(w) => Err(format!("'{w}' is not a number '{name}' takes")),
        }
    }
    /// An `f32` attribute limited to `min..=max`; an `optional` one also takes `none`.
    pub(super) fn float(
        &self,
        e: &Element,
        name: &str,
        min: f32,
        max: f32,
        optional: bool,
    ) -> Result<Option<Float>, Error> {
        let expr = self.numeric::<f32>(e, name, &|v| in_range(name, v, min, max), optional)?;
        Ok(expr.map(|expr| self.located(e, name, expr, min, max)))
    }
    /// `expr` with the range it is clamped to when drawn, and where it is written.
    fn located(&self, e: &Element, name: &str, expr: Expr<Num<f32>>, min: f32, max: f32) -> Float {
        let attr = if e.attrs.contains_key(name) {
            name.to_owned()
        } else {
            format!(":{name}")
        };
        let at = self.error(e, &attr, "");
        Float {
            expr,
            attr,
            min,
            max,
            file: self.file(),
            line: at.line,
            column: at.column,
        }
    }
    /// A font size: a length, which may also be a `$theme.text_size` one.
    pub(super) fn font_size(&self, e: &Element, name: &str) -> Result<Option<Float>, Error> {
        let (min, max) = (0.0, f32::MAX);
        let expr = self.optional(e, name, &|leaf| match leaf {
            Leaf::Theme(path) => theme_text_size(path).map(Num::Theme),
            leaf => self.number(e, name, &|v| in_range(name, v, min, max), false, leaf),
        })?;
        Ok(expr.map(|expr| self.located(e, name, expr, min, max)))
    }
    /// A nonnegative, finite `f32`, such as a width or spacing.
    pub(super) fn length(&self, e: &Element, name: &str) -> Result<Option<Float>, Error> {
        self.float(e, name, 0.0, f32::MAX, false)
    }
    /// A length that is an `Option` in Rust, such as button's `width`.
    pub(super) fn optional_length(&self, e: &Element, name: &str) -> Result<Option<Float>, Error> {
        self.float(e, name, 0.0, f32::MAX, true)
    }
    /// Terms joined by `||` and `&&` (tighter), without parentheses. A term is `true`,
    /// `false`, a bool name, `$contains_pointer.<id>` or `$contains_focus.<id>`, optionally
    /// negated with `!`: the condition syntax of :disabled, e-if and styling expressions.
    pub(super) fn condition(&self, e: &Element, attr: &str) -> Result<BoolExpr, Error> {
        self.condition_in(e, attr, self.attr(e, attr, ""))
    }
    pub(super) fn condition_in(
        &self,
        e: &Element,
        attr: &str,
        expr: &str,
    ) -> Result<BoolExpr, Error> {
        if has_grouping(expr) {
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
        let any = split_top(expr, "||")
            .into_iter()
            .map(|part| {
                let all = split_top(part, "&&")
                    .into_iter()
                    .map(|term| self.term(e, attr, term))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(join(all, true))
            })
            .collect::<Result<Vec<_>, Error>>()?;
        Ok(join(any, false))
    }
    pub(super) fn term(&self, e: &Element, attr: &str, expr: &str) -> Result<BoolExpr, Error> {
        let expr = expr.trim();
        if let Some(op) = operator(expr) {
            return self.comparison(e, attr, expr, op);
        }
        if let Some(i) = find_top(expr, "=") {
            return Err(self.error(
                e,
                attr,
                format!("'{}' assigns; compare with ==", expr[..i].trim()),
            ));
        }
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
        if !name.contains('(')
            && let Ok((ValueKind::Bool, true)) = self.name_type(e, attr, name)
        {
            return Err(self.error(
                e,
                attr,
                format!("'{name}' is Option<bool>, which is none, true or false, so it is not a condition itself; compare it, as in {name} == true, or write {name}.unwrap_or(false)"),
            ));
        }
        let expr = match self.scalar(e, attr, name, Some(ValueKind::Bool), false, false)? {
            Scalar::Ref(r) => BoolExpr::Binding(r, false),
            Scalar::Bool(expr) => expr,
            Scalar::Or(r, default) => BoolExpr::Compare(Box::new(Comparison {
                left: Operand::Or(r, default),
                op: CmpOp::Eq,
                right: Operand::Lit(Value::Bool(true)),
                negate: false,
            })),
            Scalar::Lit(_) | Scalar::Text(_) | Scalar::None => {
                unreachable!("bool props hold conditions")
            }
        };
        Ok(if negate { self::negate(expr) } else { expr })
    }
    /// `$contains_pointer.<id>` or `$contains_focus.<id>`. The element must be the same one
    /// wherever this is drawn: outside loops, or in a loop that also encloses this element
    /// (the same row).
    pub(super) fn contains(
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
    pub(super) fn flag(&self, e: &Element, name: &str) -> Result<BoolExpr, Error> {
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
    pub(super) fn value<T>(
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
    pub(super) fn optional<T>(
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
    pub(super) fn leaf_value<'s, T>(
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
    pub(super) fn expr<T>(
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
        let Some(mark) = find_top(src, "?") else {
            let (v, rest) = value(src)?;
            if !rest.is_empty() {
                return Err(self.error(
                    e,
                    attr,
                    format!("unexpected '{rest}'; a condition goes first: cond ? value : value"),
                ));
            }
            return Ok(Expr::Const(v));
        };
        let (condition, rest) = (&src[..mark], &src[mark + 1..]);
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
    pub(super) fn icon(
        &self,
        e: &Element,
        name: &str,
        optional: bool,
    ) -> Result<Option<OptIcon>, Error> {
        let dynamic = format!(":{name}");
        self.optional(e, name, &|leaf| match leaf {
            Leaf::Name("none") if optional => Ok(None),
            Leaf::Name(n) => {
                match self.scalar(e, &dynamic, n, Some(ValueKind::Icon), false, optional) {
                    Ok(Scalar::Ref(r)) => Ok(Some(r)),
                    Ok(Scalar::None) => Ok(None),
                    Ok(_) => unreachable!("icon props hold bindings"),
                    Err(error) => Err(error.message),
                }
            }
            Leaf::Word(w) | Leaf::Theme(w) | Leaf::Number(w) => Err(format!(
                "'{w}' is not an icon; write {dynamic}=\"my_icon\" with an icon registered by .bind"
            )),
        })
    }
    /// A text attribute such as `aria_label="Delete {{ todo.title }}"`, or with a colon
    /// `'text'` (interpolated too), a binding shown as text, or `cond ? 'a' : 'b'`. Static
    /// text is taken as written, so it may start with `$` or a digit.
    /// An `optional` one also takes `none` and a lone `Option` binding.
    pub(super) fn text_attr(
        &self,
        e: &Element,
        name: &str,
        optional: bool,
    ) -> Result<Option<OptText>, Error> {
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
                        .map_err(|error| error.message),
                    Leaf::Theme(w) | Leaf::Number(w) => {
                        Err(format!("'{w}' is not text; quote it: '{w}'"))
                    }
                })
                .map(Some),
            (None, None) => Ok(None),
        }
    }
    /// Text with `{{ name }}` interpolations. Backslashes right before `{{` escape it, as
    /// in Handlebars: each pair is one backslash, and an odd one left over makes the `{{`
    /// literal, so `\{{` is `{{` and `\\{{ x }}` is a backslash and then `x`.
    pub(super) fn text(&self, e: &Element, attr: &str, raw: &str) -> Result<Vec<TextPart>, Error> {
        let mut parts = vec![];
        let mut literal = String::new();
        let mut remaining = raw;
        while let Some(start) = remaining.find("{{") {
            let before = &remaining[..start];
            let slashes = before.len() - before.trim_end_matches('\\').len();
            literal.push_str(&before[..start - slashes]);
            literal.extend(std::iter::repeat_n('\\', slashes / 2));
            remaining = &remaining[start + 2..];
            if slashes % 2 == 1 {
                literal.push_str("{{");
                continue;
            }
            parts.push(TextPart::Literal(std::mem::take(&mut literal)));
            let Some(end) = remaining.find("}}") else {
                return Err(self.error(e, attr, "unclosed text interpolation"));
            };
            let name = remaining[..end].trim();
            parts.extend(
                self.text_parts(e, attr, name, false)?
                    .expect("required text is never none"),
            );
            remaining = &remaining[end + 2..];
        }
        literal.push_str(remaining);
        parts.push(TextPart::Literal(literal));
        Ok(parts)
    }
    /// The `Style` field attributes `e` writes, in the order `schema` applies them.
    pub(super) fn style_sets(
        &self,
        e: &Element,
        schema: &dyn StyleNames,
    ) -> Result<StyleSets, Error> {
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
                    Ty::Shadow => self.optional(e, name, &shadow)?.map(StyleExpr::Shadow),
                    Ty::FontSize => self.font_size(e, name)?.map(StyleExpr::FontSize),
                    Ty::FontWeight => self
                        .optional(e, name, &words(name, FONT_WEIGHTS))?
                        .map(StyleExpr::FontWeight),
                    Ty::Text => self.text_attr(e, name, false)?.map(StyleExpr::Text),
                };
                Ok((index, expr.expect("the attribute is written")))
            })
            .collect()
    }
    /// `<text>`'s styling attributes under `prefix`: `""` for text itself, or a nested
    /// style's field name such as `"label_style."`. Attributes the tag does not list are
    /// rejected before this, so absent ones read as unset.
    pub(super) fn text_style(&self, e: &Element, prefix: &str) -> Result<TextStyle, Error> {
        let name = |n: &str| format!("{prefix}{n}");
        Ok(TextStyle {
            variant: self.optional(e, &name("variant"), &words(&name("variant"), TEXT_VARIANTS))?,
            size: self.optional(e, &name("size"), &words(&name("size"), TEXT_SIZES))?,
            font_size: self.font_size(e, &name("font.size"))?,
            font_weight: self.optional(
                e,
                &name("font.weight"),
                &words(&name("font.weight"), FONT_WEIGHTS),
            )?,
            color: self.optional(e, &name("color"), &|l| self.color(l))?,
            underline: self.flag(e, &name("underline"))?,
            strikethrough: self.flag(e, &name("strikethrough"))?,
            truncate: self.flag(e, &name("truncate"))?,
            font_family: self.text_attr(e, &name("font.family"), false)?,
        })
    }
    /// A bool attribute that defaults to `default` when unwritten.
    pub(super) fn flag_or(
        &self,
        e: &Element,
        name: &str,
        default: bool,
    ) -> Result<BoolExpr, Error> {
        if e.attrs.contains_key(name) || e.attrs.contains_key(&format!(":{name}")) {
            self.flag(e, name)
        } else {
            Ok(BoolExpr::Literal(default))
        }
    }
    /// A color: a `$theme` path, or in a `:` attribute a `Color32` prop.
    pub(super) fn color(&self, leaf: Leaf) -> Result<ThemeColor, String> {
        match (leaf, leaf_prop(self, leaf)) {
            (_, Some((_, PropValue::Color(c)))) => Ok(*c),
            (Leaf::Name(n), Some((ty, _))) => {
                Err(format!("prop '{n}' is {}, not Color32", ty.describe()))
            }
            _ => color(leaf),
        }
    }
    /// A color scale: a `$theme` path, or in a `:` attribute a `Color` prop.
    pub(super) fn scale(&self, leaf: Leaf) -> Result<ThemeScale, String> {
        match (leaf, leaf_prop(self, leaf)) {
            (_, Some((_, PropValue::Scale(c)))) => Ok(*c),
            (Leaf::Name(n), Some((ty, _))) => {
                Err(format!("prop '{n}' is {}, not Color", ty.describe()))
            }
            _ => color_scale(leaf),
        }
    }
}
/// Whether the literal `v` of attribute `name` is in `min..=max`, or why it is not.
fn in_range(name: &str, v: f32, min: f32, max: f32) -> Result<(), String> {
    if (min..=max).contains(&v) {
        Ok(())
    } else if max == f32::MAX {
        Err(format!("'{name}' must be at least {min:?}"))
    } else {
        Err(format!("'{name}' must be from {min:?} to {max:?}"))
    }
}
