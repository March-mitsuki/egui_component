//! Elements and directives: `e-for`, `e-if` chains, children, and the checks every element shares.
use super::*;

impl<'r> Compiler<'r> {
    /// Compiles `<x e-for="alias in list">` as a loop whose body is the element itself.
    #[inline(never)]
    pub(super) fn repeat(
        &mut self,
        mut e: Element,
        path: String,
        root: bool,
    ) -> Result<Node, Error> {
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
        let registry: &'r Namespace = self.names();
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
            kind: Box::new(Kind::For {
                list,
                body: Box::new(body),
                file: self.file(),
                line: at.line,
                column: at.column,
            }),
        })
    }
    pub(super) fn root(&mut self, e: Element) -> Result<Node, Error> {
        self.root_at(e, "0".into())
    }
    /// A root element under `path`: a Markdown file has one per ECML block.
    pub(super) fn root_at(&mut self, e: Element, path: String) -> Result<Node, Error> {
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
            None => self.node(e, path, true),
        }
    }
    /// A component's root: like the file root, but it may repeat with e-for.
    pub(super) fn component_root(&mut self, e: Element, path: String) -> Result<Node, Error> {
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
    pub(super) fn directive(&self, e: &Element) -> Result<Option<&'static str>, Error> {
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
    pub(super) fn children(
        &mut self,
        elements: Vec<Element>,
        path: &str,
    ) -> Result<Vec<Node>, Error> {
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
                    let Some(Kind::If { branches }) = nodes.last_mut().map(|n| &mut *n.kind) else {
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
    pub(super) fn branch(
        &mut self,
        mut e: Element,
        path: String,
    ) -> Result<(Option<BoolExpr>, Node), Error> {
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
    /// Compiles an element and everything in it.
    pub(super) fn node(&mut self, e: Element, path: String, root: bool) -> Result<Node, Error> {
        if self.nesting == MAX_NESTING {
            return Err(self.error(
                &e,
                "",
                format!(
                    "elements nest more than {MAX_NESTING} deep, counting those inside components"
                ),
            ));
        }
        self.nesting += 1;
        let node = stack::grow(|| self.element(e, path, root));
        self.nesting -= 1;
        node
    }
    /// Elements recurse through here, so the checks are in functions of their own: see
    /// [`built_in`](Self::built_in).
    fn element(&mut self, mut e: Element, path: String, root: bool) -> Result<Node, Error> {
        #[cfg(feature = "markdown")]
        if e.tag == crate::ecml::markdown::CONTENT_TAG {
            return Ok(self.markdown_content(&e, path));
        }
        if e.attrs.contains_key("e-pre") {
            if !TEXT_TAGS.contains(&e.tag.as_str()) {
                return Err(self.error(
                    &e,
                    "e-pre",
                    format!(
                        "e-pre keeps text content as written, so it belongs on {}, not <{}>",
                        TEXT_TAGS.join(", "),
                        e.tag
                    ),
                ));
            }
            e.attrs.remove("e-pre");
            e.text = escape_interpolation(&e.text);
        }
        self.check_place(&e)?;
        if e.attrs.contains_key("e-for") {
            return self.repeat(e, path, root);
        }
        if let Some(&unit) = self.units[self.current().unit].tags.get(&e.tag) {
            return self.instance(e, path, unit);
        }
        if e.tag == "slot" {
            return self.slot(e, path);
        }
        let mut node = self.shared(&e, &path)?;
        *node.kind = if e.tag.starts_with("x-") {
            self.widget(e, &path)?
        } else {
            self.built_in(e, path, &node.key)?
        };
        Ok(node)
    }
    /// Whether the element may stand where it is written: choices only among choices.
    #[inline(never)]
    fn check_place(&self, e: &Element) -> Result<(), Error> {
        match self.choices {
            Some(owner) if e.tag != "template" && e.tag != super::containers::item_tag(owner) => {
                let item = super::containers::item_tag(owner);
                return Err(self.error(
                    e,
                    "",
                    format!(
                        "<{owner}> holds only <{item}> and <template> elements holding them, not <{}>",
                        e.tag
                    ),
                ));
            }
            Some(owner) => {
                if owner == "select"
                    && e.tag == "choice"
                    && let Some(attr) = ["icon", ":icon", "aria_label", ":aria_label"]
                        .into_iter()
                        .find(|a| e.attrs.contains_key(*a))
                {
                    return Err(self.error(
                        e,
                        attr,
                        format!(
                            "<choice> in <select> takes no {attr}; select's choices show text only"
                        ),
                    ));
                }
                if let Some(attr) = ["id", "visible", ":visible"]
                    .into_iter()
                    .find(|a| e.attrs.contains_key(*a))
                {
                    return Err(self.error(
                        e,
                        attr,
                        format!("<{}> among choices takes no {attr}", e.tag),
                    ));
                }
            }
            None if e.tag == "nav_item" => {
                return Err(self.error(e, "", "<nav_item> belongs in <navigation>"));
            }
            None if e.tag == "choice" => {
                return Err(self.error(
                    e,
                    "",
                    "<choice> belongs in <segmented_control> or <select>",
                ));
            }
            None => {}
        }
        Ok(())
    }
    /// What every element that draws itself shares: its attributes checked, and its id,
    /// key, visibility and style. The kind is empty, for the caller to fill in.
    #[inline(never)]
    fn shared(&mut self, e: &Element, path: &str) -> Result<Node, Error> {
        if let Some(name) = e.attrs.keys().find(|name| name.starts_with('#')) {
            return Err(self.error(
                e,
                name,
                format!("{name} names a slot to fill, so it belongs on a <template> directly inside a component's tag"),
            ));
        }
        if e.tag == "markdown" && !cfg!(feature = "markdown") {
            return Err(self.error(e, "", "<markdown> needs egui_component's markdown feature"));
        }
        let allowed: &[&str] = if e.tag.starts_with("x-") {
            // Widgets check their own attributes, which depend on their declaration.
            &[]
        } else {
            match tag_attributes(&e.tag) {
                Some(allowed) => allowed,
                None => return Err(self.error(e, "", format!("unknown component '{}'; prototype supports built-in layout, frame, template and slot, components card, scroll_area, virtual_list, separator, text, button, badge, icon_button, link, icon, avatar, progress, segmented_control, select, navigation, slider, text_edit, switch, checkbox, field, tooltip, form, dialog, drawer, markdown (no aliases), and the names this file imports", e.tag))),
            }
        };
        if matches!(e.tag.as_str(), "dialog" | "drawer")
            && let Some(attr) = ["visible", ":visible"]
                .into_iter()
                .find(|a| e.attrs.contains_key(*a))
        {
            return Err(self.error(
                e,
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
                    e,
                    name,
                    format!("unknown attribute '{name}' on <{}>", e.tag),
                ));
            }
        }
        if !widget {
            let bools = bool_attrs(&e.tag);
            self.bare(e, &|name| name == "visible" || bools.contains(&name))?;
        }
        let visible = if e.attrs.contains_key("visible") || e.attrs.contains_key(":visible") {
            Some(self.flag(e, "visible")?)
        } else {
            None
        };
        let own_id = e.attrs.get("id").map(|a| a.value.clone());
        if let Some(id) = &own_id
            && (id.trim().is_empty() || !self.frames[self.frame].ids.insert(id.clone()))
        {
            return Err(self.error(e, "id", "id must be nonempty and unique within its file"));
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
                    | "virtual_list"
                    | "segmented_control"
                    | "select"
                    | "navigation"
                    | "field"
                    | "tooltip"
                    | "form"
                    | "dialog"
                    | "drawer"
            )
            && !e.children.is_empty()
        {
            return Err(self.error(
                e,
                "",
                "only layout, frame, template, slot, card, scroll_area, virtual_list, form, dialog, drawer and components accept child elements, segmented_control and select accept choice, navigation accepts nav_item, field accepts one control, and tooltip wraps one element",
            ));
        }
        if !TEXT_TAGS.contains(&e.tag.as_str()) && !e.text.trim().is_empty() {
            return Err(self.error(
                e,
                "",
                format!(
                    "text content is only allowed inside {}",
                    TEXT_TAGS.join(", ")
                ),
            ));
        }
        let style = match schema {
            Some(schema) => self.style_sets(e, schema)?,
            None => vec![],
        };
        Ok(Node {
            key,
            explicit_id,
            visible,
            style,
            kind: Box::new(Kind::Fragment { children: vec![] }),
        })
    }
}

/// The tags that take text content, with interpolation.
const TEXT_TAGS: [&str; 8] = [
    "text", "button", "badge", "link", "checkbox", "choice", "nav_item", "markdown",
];

/// `text` escaped so that interpolation reads it back unchanged: every `{{` gets one more
/// backslash, and the backslashes before it are doubled.
fn escape_interpolation(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        let before = &rest[..start];
        let slashes = before.len() - before.trim_end_matches('\\').len();
        out.push_str(before);
        out.extend(std::iter::repeat_n('\\', slashes + 1));
        out.push_str("{{");
        rest = &rest[start + 2..];
    }
    out.push_str(rest);
    out
}

/// The attributes a built-in tag takes besides `id`, `visible`, directives and its
/// [`Style`](crate::ecml::style_fields) fields, each with its `:` form where it has one;
/// `None` for a name that is no built-in tag.
pub fn tag_attributes(tag: &str) -> Option<&'static [&'static str]> {
    Some(match tag {
        // Only id and directives, which are handled before reaching here.
        "template" => &[],
        "layout" => &[
            "main_dir",
            "main_wrap",
            ":main_wrap",
            "main_align",
            "main_justify",
            ":main_justify",
            "cross_align",
            "cross_justify",
            ":cross_justify",
            "width",
            ":width",
            "min_width",
            ":min_width",
            "max_width",
            ":max_width",
            "height",
            ":height",
            "min_height",
            ":min_height",
            "max_height",
            ":max_height",
            "take_available_width",
            ":take_available_width",
            "take_available_height",
            ":take_available_height",
            "item_spacing.x",
            ":item_spacing.x",
            "item_spacing.y",
            ":item_spacing.y",
            "disabled",
            ":disabled",
            "opacity",
            ":opacity",
        ],
        // All attributes are Style fields.
        "frame" => &[],
        "card" => &["size", ":size"],
        "scroll_area" => &[
            "framed",
            "scroll_axes",
            "max_height",
            ":max_height",
            "min_height",
            ":min_height",
            "auto_shrink",
            ":auto_shrink",
            "auto_shrink.x",
            ":auto_shrink.x",
            "auto_shrink.y",
            ":auto_shrink.y",
            "stick_to_bottom",
            ":stick_to_bottom",
        ],
        "virtual_list" => &[
            "overscan",
            ":overscan",
            "estimated_height",
            ":estimated_height",
            "anchor",
            ":anchor",
        ],
        "separator" => &["ratio", ":ratio"],
        "text" => &[
            "variant",
            ":variant",
            "size",
            ":size",
            "font.size",
            ":font.size",
            "font.weight",
            ":font.weight",
            "color",
            ":color",
            "underline",
            ":underline",
            "strikethrough",
            ":strikethrough",
            "truncate",
            ":truncate",
            "font.family",
            ":font.family",
            "selectable",
            ":selectable",
            "@click",
            "@double_click",
        ],
        "button" => &[
            "size",
            ":size",
            "variant",
            ":variant",
            "color",
            ":color",
            "icon_left",
            ":icon_left",
            "icon_right",
            ":icon_right",
            "width",
            ":width",
            "disabled",
            ":disabled",
            "loading",
            ":loading",
            "spinner_side",
            ":spinner_side",
            "aria_label",
            ":aria_label",
            "@click",
        ],
        "badge" => &[
            "variant",
            ":variant",
            "color",
            ":color",
            "icon_left",
            ":icon_left",
            "icon_right",
            ":icon_right",
            "loading",
            ":loading",
            "spinner_side",
            ":spinner_side",
            "aria_label",
            ":aria_label",
            "@click",
        ],
        "icon_button" => &[
            "icon",
            ":icon",
            "size",
            ":size",
            "variant",
            ":variant",
            "color",
            ":color",
            "aria_label",
            ":aria_label",
            "@click",
        ],
        "icon" => &[
            "icon",
            ":icon",
            "box_size",
            ":box_size",
            "icon_size",
            ":icon_size",
            "color",
            ":color",
            "aria_label",
            ":aria_label",
        ],
        "link" => &[
            "href",
            ":href",
            "open",
            ":open",
            "variant",
            ":variant",
            "size",
            ":size",
            "color",
            ":color",
            "icon_right",
            ":icon_right",
            "aria_label",
            ":aria_label",
            "@click",
        ],
        "avatar" => &[
            "name", ":name", "image", ":image", "size", ":size", "@click",
        ],
        "progress" => &[
            "value",
            ":value",
            "width",
            ":width",
            "height",
            ":height",
            "aria_label",
            ":aria_label",
        ],
        "segmented_control" => &[
            "color",
            ":color",
            "animation",
            ":animation",
            "disabled",
            ":disabled",
            "e-model",
        ],
        "choice" => &[
            "value",
            ":value",
            "icon",
            ":icon",
            "aria_label",
            ":aria_label",
        ],
        "navigation" => &[
            "e-model",
            "aria_label",
            ":aria_label",
            "current_kind",
            ":current_kind",
            "text.variant",
            ":text.variant",
            "text.size",
            ":text.size",
            "text.font.size",
            ":text.font.size",
            "text.font.weight",
            ":text.font.weight",
            "text.color",
            ":text.color",
            "text.font.family",
            ":text.font.family",
        ],
        "nav_item" => &["value", ":value"],
        "select" => &[
            "e-model",
            "size",
            ":size",
            "color",
            ":color",
            "width",
            ":width",
            "popup_max_height",
            ":popup_max_height",
            "hint_text",
            ":hint_text",
            "disabled",
            ":disabled",
            "invalid",
            ":invalid",
            "aria_label",
            ":aria_label",
        ],
        "slider" => &[
            "e-model",
            "min",
            ":min",
            "max",
            ":max",
            "step",
            ":step",
            "width",
            ":width",
            "disabled",
            ":disabled",
            "aria_label",
            ":aria_label",
        ],
        "text_edit" => &[
            "size",
            ":size",
            "variant",
            ":variant",
            "color",
            ":color",
            "width",
            ":width",
            "hint_text",
            ":hint_text",
            "disabled",
            ":disabled",
            "read_only",
            ":read_only",
            "invalid",
            ":invalid",
            "password",
            ":password",
            "password_toggle_aria_label",
            ":password_toggle_aria_label",
            "aria_label",
            ":aria_label",
            "multiline",
            "desired_rows",
            ":desired_rows",
            "max_rows",
            ":max_rows",
            "e-model",
            "autofocus",
            "@submit",
            "@cancel",
            "@blur",
        ],
        "switch" => &[
            "size",
            ":size",
            "color",
            ":color",
            "disabled",
            ":disabled",
            "aria_label",
            ":aria_label",
            "e-model",
        ],
        "checkbox" => &[
            "size",
            ":size",
            "color",
            ":color",
            "disabled",
            ":disabled",
            "indeterminate",
            ":indeterminate",
            "aria_label",
            ":aria_label",
            "e-model",
            "label_style.variant",
            ":label_style.variant",
            "label_style.size",
            ":label_style.size",
            "label_style.font.size",
            ":label_style.font.size",
            "label_style.font.weight",
            ":label_style.font.weight",
            "label_style.color",
            ":label_style.color",
            "label_style.underline",
            ":label_style.underline",
            "label_style.strikethrough",
            ":label_style.strikethrough",
            "label_style.font.family",
            ":label_style.font.family",
        ],
        "form" => &["submit_on_enter", ":submit_on_enter", "@submit", "@reset"],
        "field" => &[
            "validate",
            "label",
            ":label",
            "direction",
            ":direction",
            "label_width",
            ":label_width",
            "label_style.variant",
            ":label_style.variant",
            "label_style.size",
            ":label_style.size",
            "label_style.font.size",
            ":label_style.font.size",
            "label_style.font.weight",
            ":label_style.font.weight",
            "label_style.color",
            ":label_style.color",
            "label_style.underline",
            ":label_style.underline",
            "label_style.strikethrough",
            ":label_style.strikethrough",
            "label_style.truncate",
            ":label_style.truncate",
            "label_style.font.family",
            ":label_style.font.family",
        ],
        "tooltip" => &["text", ":text"],
        "markdown" => &[],
        "dialog" => &[
            "e-model",
            "title",
            ":title",
            "aria_label",
            ":aria_label",
            "close_aria_label",
            ":close_aria_label",
            "close_on_escape",
            ":close_on_escape",
            "close_on_backdrop",
            ":close_on_backdrop",
            "backdrop_color",
            ":backdrop_color",
            "width",
            ":width",
            "height",
            ":height",
        ],
        "drawer" => &[
            "e-model",
            "title",
            ":title",
            "aria_label",
            ":aria_label",
            "close_aria_label",
            ":close_aria_label",
            "close_on_escape",
            ":close_on_escape",
            "close_on_backdrop",
            ":close_on_backdrop",
            "backdrop_color",
            ":backdrop_color",
            "side",
            ":side",
            "width",
            ":width",
            "animation_duration",
            ":animation_duration",
        ],
        _ => return None,
    })
}
