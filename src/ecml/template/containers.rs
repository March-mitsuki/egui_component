//! Tags that hold other elements under rules of their own: dialog and drawer, form, field, and choices.
use super::*;

impl<'r> Compiler<'r> {
    /// `<dialog>` and `<drawer>`: an `e-model` bool that opens them, the `#header`,
    /// default (body) and `#footer` slots, and a title or aria_label naming them.
    #[inline(never)]
    pub(super) fn modal(&mut self, mut e: Element, path: &str) -> Result<Kind, Error> {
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
    #[inline(never)]
    pub(super) fn form(&mut self, e: Element, path: &str, key: &str) -> Result<Kind, Error> {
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
    /// A field's `validate`: a registered validator, `alias.name` for a row's, or a
    /// `Validator` prop; an unset `Option<Validator>` prop leaves the field unvalidated.
    pub(super) fn validator(&self, e: &Element) -> Result<Option<Ref>, Error> {
        let Some(a) = e.attrs.get("validate") else {
            return Ok(None);
        };
        let name = a.value.trim();
        if name == "none" {
            return Err(self.error(e, "validate", "leave out validate for a field without one"));
        }
        let Some(found) = self.validator_ref(e, "validate", name, true)? else {
            // An unset Option<Validator> prop: the field is not validated.
            return Ok(None);
        };
        if self.form.is_none() && !self.checking_unused {
            return Err(self.error(
                e,
                "validate",
                "'validate' reports the field's error to its form, so the <field> belongs inside <form>",
            ));
        }
        Ok(Some(found))
    }
    /// `<field label="Name"><text_edit e-model="name" /></field>`: a label and exactly one
    /// control, which is drawn every pass so the field always has its response.
    #[inline(never)]
    pub(super) fn field(&mut self, mut e: Element, path: &str) -> Result<Kind, Error> {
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
    /// `<tooltip text>` around exactly one element, which it draws in its place.
    #[inline(never)]
    pub(super) fn tooltip(&mut self, mut e: Element, path: &str) -> Result<Kind, Error> {
        let Some(text) = self.text_attr(&e, "text", true)? else {
            return Err(self.error(
                &e,
                "",
                "<tooltip> needs text, shown while the element it wraps is hovered or focused",
            ));
        };
        if e.children.len() != 1 {
            return Err(self.error(
                &e,
                "",
                format!(
                    "<tooltip> wraps exactly one element, such as <button>, but has {}",
                    e.children.len()
                ),
            ));
        }
        let child = e.children.pop().expect("one child");
        const WRAPPERS: &[&str] = &["template", "slot", "dialog", "drawer"];
        if WRAPPERS.contains(&child.tag.as_str()) {
            return Err(self.error(
                &child,
                "",
                format!(
                    "<tooltip> attaches to the element it wraps, so it cannot wrap <{}>, which takes no place of its own",
                    child.tag
                ),
            ));
        }
        if let Some(attr) = ["e-if", "e-else-if", "e-else", "e-for"]
            .into_iter()
            .find(|a| child.attrs.contains_key(*a))
        {
            return Err(self.error(
                &child,
                attr,
                format!("a tooltip's element is always drawn, so it takes no {attr}; put it on the <tooltip>"),
            ));
        }
        let child = self.node(child, format!("{path}/0"), false)?;
        Ok(Kind::Tooltip {
            text,
            child: Box::new(child),
        })
    }
    /// The choices of a segmented_control or select, or the items of a navigation:
    /// `<choice>` (or `<nav_item>`) elements, possibly repeated or conditional, and
    /// `<template>` elements grouping them.
    pub(super) fn choice_children(
        &mut self,
        e: &Element,
        owner: &'static str,
        path: &str,
    ) -> Result<Vec<Node>, Error> {
        let item = item_tag(owner);
        fn has_item(elements: &[Element], item: &str) -> bool {
            elements
                .iter()
                .any(|c| c.tag == item || (c.tag == "template" && has_item(&c.children, item)))
        }
        if !has_item(&e.children, item) {
            return Err(self.error(
                e,
                "",
                format!("<{owner}> needs at least one <{item} value=\"...\">"),
            ));
        }
        // Constant values of unconditional items are checked now; the rest when drawn.
        fn constants<'e>(elements: &'e [Element], item: &str, out: &mut Vec<&'e Element>) {
            for child in elements {
                if ["e-for", "e-if", "e-else-if", "e-else"]
                    .iter()
                    .any(|d| child.attrs.contains_key(*d))
                {
                    continue;
                }
                if child.tag == item {
                    out.push(child);
                } else if child.tag == "template" {
                    constants(&child.children, item, out);
                }
            }
        }
        let mut fixed = vec![];
        constants(&e.children, item, &mut fixed);
        let mut seen: Vec<&str> = vec![];
        for choice in fixed {
            if let Some(value) = choice.attrs.get("value")
                && !value.value.contains("{{")
            {
                if seen.contains(&value.value.as_str()) {
                    return Err(self.error(
                        choice,
                        "value",
                        format!("duplicate {item} value '{}'", value.value),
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
}

/// The child tag that holds one option of `owner`: `<nav_item>` in a navigation,
/// `<choice>` in a segmented_control or select.
pub(super) fn item_tag(owner: &str) -> &'static str {
    if owner == "navigation" {
        "nav_item"
    } else {
        "choice"
    }
}
