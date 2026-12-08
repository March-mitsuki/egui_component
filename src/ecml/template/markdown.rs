//! A Markdown root file: its ECML blocks and previews as root elements of the file, and
//! the instances of the components its elements are mapped to.
use super::*;
use crate::ecml::markdown::{
    CONTENT_TAG, ContentNode, MarkdownNode, MarkdownSource, MarkdownText, MarkdownUnit, PropArg,
    Scope, block_index, element_name, element_props, preview_index, sample,
};
use crate::markdown::Outline;
use std::sync::Arc;

impl<'r> Compiler<'r> {
    pub(super) fn markdown(&mut self, markdown: &MarkdownUnit) -> Result<Node, Error> {
        let mapped: HashMap<String, usize> = self.bundle.elements.iter().cloned().collect();
        let outline = markdown.doc.outline();
        let scope = self.markdown_scope(&outline, markdown, &mapped)?;
        Ok(Node {
            key: crate::ecml::markdown::DOC_KEY.into(),
            explicit_id: None,
            visible: None,
            style: vec![],
            kind: Kind::Markdown(Box::new(MarkdownNode {
                doc: markdown.doc.clone(),
                scope,
            })),
        })
    }

    /// Each prop the mapped component declares is one its element passes, with the
    /// same type.
    pub(super) fn check_mapping(&self, name: &str, unit: usize) -> Result<(), Error> {
        let file = &self.bundle.units[unit];
        if file.doc.root.is_none() {
            return Err(Error::at(
                &file.name,
                &file.text,
                0,
                format!(
                    "the <{name}> mapping is a type file, with nothing to draw; map a component file"
                ),
            ));
        }
        let passed = element_props(&sample(name));
        for prop in &self.units[unit].props {
            // A prop may be spread from a type file; the error points where it is written.
            let written = &self.bundle.units[prop.at.0];
            let at = |message: String| Error::at(&written.name, &written.text, prop.at.1, message);
            let Some((_, arg)) = passed.iter().find(|(n, _)| *n == prop.name) else {
                let names: Vec<_> = passed
                    .iter()
                    .map(|(n, a)| format!("{n}: {}", a.describe()))
                    .collect();
                return Err(at(if names.is_empty() {
                    format!("<{name}> passes no props, so its mapping declares none")
                } else {
                    format!(
                        "<{name}> passes no prop '{}'; it passes {}",
                        prop.name,
                        names.join(", ")
                    )
                }));
            };
            let declared = Some(prop.ty);
            let fits = matches!(
                (arg, declared),
                (
                    PropArg::String(_),
                    Some(PropTy::Value {
                        kind: ValueKind::String,
                        writable: false
                    })
                ) | (
                    PropArg::OptString(_),
                    Some(PropTy::Option(Opt::Value(ValueKind::String)))
                ) | (
                    PropArg::I32(_),
                    Some(PropTy::Value {
                        kind: ValueKind::I32,
                        writable: false
                    })
                ) | (
                    PropArg::I64(_),
                    Some(PropTy::Value {
                        kind: ValueKind::I64,
                        writable: false
                    })
                ) | (
                    PropArg::OptBool(_),
                    Some(PropTy::Option(Opt::Value(ValueKind::Bool)))
                )
            );
            if !fits {
                return Err(at(format!(
                    "<{name}> passes '{}' as {}; declare it with that type",
                    prop.name,
                    arg.describe()
                )));
            }
        }
        Ok(())
    }

    fn markdown_scope(
        &mut self,
        items: &[Outline<'_>],
        markdown: &MarkdownUnit,
        mapped: &HashMap<String, usize>,
    ) -> Result<Scope, Error> {
        let mut scope = Scope::default();
        for item in items {
            self.markdown_item(item, markdown, mapped, &mut scope)?;
        }
        Ok(scope)
    }

    fn markdown_item(
        &mut self,
        item: &Outline<'_>,
        markdown: &MarkdownUnit,
        mapped: &HashMap<String, usize>,
        scope: &mut Scope,
    ) -> Result<(), Error> {
        match item.element {
            crate::markdown::Element::Html { source } => {
                if let Some(n) = block_index(source) {
                    let node = self.root_at(markdown.blocks[n].clone(), format!("md{n}"))?;
                    scope.blocks.insert(n, node);
                }
                return Ok(());
            }
            crate::markdown::Element::CodeBlock { .. } => {
                if let Some(n) = preview_index(item.info) {
                    let node = self.root_at(markdown.previews[n].clone(), format!("preview{n}"))?;
                    scope.previews.insert(n, node);
                    return Ok(());
                }
            }
            _ => {}
        }
        let mapping =
            element_name(&item.element).and_then(|name| mapped.get(name).map(|&unit| (name, unit)));
        let Some((name, unit)) = mapping else {
            for child in &item.children {
                self.markdown_item(child, markdown, mapped, scope)?;
            }
            return Ok(());
        };
        let content = self.markdown_scope(&item.children, markdown, mapped)?;
        let node = self.mapped_instance(item, name, unit, content, markdown)?;
        scope.mapped.insert(item.id, node);
        Ok(())
    }

    /// An instance of the component `name` is mapped to, for one element.
    fn mapped_instance(
        &mut self,
        item: &Outline<'_>,
        name: &str,
        unit: usize,
        content: Scope,
        markdown: &MarkdownUnit,
    ) -> Result<Node, Error> {
        self.instances += 1;
        if self.instances > MAX_INSTANCES {
            return Err(self.error_at(
                self.frame,
                markdown.file_offset(&self.bundle.units[0].text, item.offset),
                format!("the document expands to more than {MAX_INSTANCES} component instances"),
            ));
        }
        self.used.insert(unit);
        let args = element_props(&item.element);
        let mut props = HashMap::new();
        for decl in self.units[unit].props.clone() {
            let Some((_, arg)) = args.iter().find(|(n, _)| *n == decl.name) else {
                continue;
            };
            let value = match arg {
                PropArg::String(s) | PropArg::OptString(Some(s)) => {
                    PropValue::Text(vec![TextPart::Literal(s.clone())])
                }
                PropArg::OptString(None) => PropValue::None,
                PropArg::I32(n) => PropValue::Lit(Value::I32(*n)),
                PropArg::I64(n) => PropValue::Lit(Value::I64(*n)),
                PropArg::OptBool(Some(b)) => PropValue::Bool(BoolExpr::Literal(*b)),
                PropArg::OptBool(None) => PropValue::None,
            };
            props.insert(decl.name, (decl.ty, value));
        }
        let offset = markdown.file_offset(&self.bundle.units[0].text, item.offset);
        let e = Element {
            tag: name.to_owned(),
            attrs: Default::default(),
            children: vec![],
            text: String::new(),
            offset,
            text_offset: 0,
        };
        // The content goes to the default slot, if the component has one.
        let mut slots = HashMap::new();
        let declared = self.units[unit].slots.as_ref();
        if declared.is_some_and(|slots| slots.iter().any(|s| s == "default")) {
            let mut attrs = std::collections::BTreeMap::new();
            attrs.insert(
                "block".to_owned(),
                crate::ecml::parser::Attribute {
                    value: item.id.to_string(),
                    offset: 0,
                    bare: false,
                },
            );
            slots.insert(
                "default".to_owned(),
                vec![Element {
                    tag: CONTENT_TAG.to_owned(),
                    attrs,
                    children: vec![],
                    text: String::new(),
                    offset: 0,
                    text_offset: 0,
                }],
            );
            self.markdown_contents.insert(
                item.id,
                ContentNode {
                    doc: Arc::clone(&markdown.doc),
                    block: item.id,
                    scope: content,
                },
            );
        }
        self.instantiate(e, format!("element{}", item.id), unit, props, slots)
    }

    /// A mapped element's content, where its component's default slot draws it.
    pub(super) fn markdown_content(&mut self, e: &Element, path: String) -> Node {
        if e.attrs.contains_key("element") {
            return Node {
                key: path,
                explicit_id: None,
                visible: None,
                style: vec![],
                kind: Kind::MarkdownSlot,
            };
        }
        let block: usize = e.attrs["block"]
            .value
            .parse()
            .expect("written by the compiler");
        let content = self
            .markdown_contents
            .remove(&block)
            .expect("each slot is drawn at most once");
        Node {
            key: path,
            explicit_id: None,
            visible: None,
            style: vec![],
            kind: Kind::MarkdownContent(Box::new(content)),
        }
    }
}

impl Compiler<'_> {
    /// `<markdown>`: its content, dedented. Content without interpolation is parsed now,
    /// so its errors point into the template.
    pub(super) fn markdown_text(&mut self, e: &Element, path: &str) -> Result<Kind, Error> {
        let (source, lines) = dedent(&e.text);
        let parts = self.text(e, "", &source)?;
        let text = match parts.as_slice() {
            [TextPart::Literal(source)] => {
                let doc = crate::markdown::Doc::parse_with(source, &|_| {
                    Err("is not available in <markdown>, which shows no files".to_owned())
                })
                .map_err(|error| {
                    let line = error.line.clamp(1, lines.len().max(1)) - 1;
                    let at = e.text_offset + lines.get(line).copied().unwrap_or(0);
                    self.error_at(self.frame, at, error.message)
                })?;
                MarkdownSource::Static(Arc::new(doc))
            }
            _ => MarkdownSource::Dynamic(parts),
        };
        let mut mapped = HashMap::new();
        for (name, unit) in self.bundle.elements.clone() {
            let node = self.element_instance(e, &name, unit, path)?;
            mapped.insert(name, node);
        }
        Ok(Kind::MarkdownText(Box::new(MarkdownText {
            source: text,
            mapped: std::rc::Rc::new(mapped),
        })))
    }

    /// The instance of the component `name` is mapped to that draws every such element
    /// of a `<markdown>`: its props read the element being drawn.
    fn element_instance(
        &mut self,
        e: &Element,
        name: &str,
        unit: usize,
        path: &str,
    ) -> Result<Node, Error> {
        self.instances += 1;
        if self.instances > MAX_INSTANCES {
            return Err(self.error(
                e,
                "",
                format!("the template expands to more than {MAX_INSTANCES} component instances"),
            ));
        }
        self.used.insert(unit);
        let passed = element_props(&sample(name));
        let mut props = HashMap::new();
        for decl in self.units[unit].props.clone() {
            if let Some(&(prop, _)) = passed.iter().find(|(n, _)| *n == decl.name) {
                props.insert(decl.name, (decl.ty, PropValue::Ref(Ref::Element(prop))));
            }
        }
        let mut slots = HashMap::new();
        let declared = self.units[unit].slots.as_ref();
        if declared.is_some_and(|slots| slots.iter().any(|s| s == "default")) {
            let mut attrs = std::collections::BTreeMap::new();
            attrs.insert(
                "element".to_owned(),
                crate::ecml::parser::Attribute {
                    value: String::new(),
                    offset: 0,
                    bare: true,
                },
            );
            slots.insert(
                "default".to_owned(),
                vec![Element {
                    tag: CONTENT_TAG.to_owned(),
                    attrs,
                    children: vec![],
                    text: String::new(),
                    offset: 0,
                    text_offset: 0,
                }],
            );
        }
        let instance = Element {
            tag: name.to_owned(),
            attrs: Default::default(),
            children: vec![],
            text: String::new(),
            offset: e.offset,
            text_offset: 0,
        };
        self.instantiate(instance, format!("{path}.{name}"), unit, props, slots)
    }
}

/// `text` without the indent all its nonblank lines share and without blank lines at
/// either end, as `indoc!` does; and, for each line left, where it starts in `text`.
fn dedent(text: &str) -> (String, Vec<usize>) {
    let mut lines = vec![];
    let mut start = 0;
    for line in text.split('\n') {
        lines.push((start, line.strip_suffix('\r').unwrap_or(line)));
        start += line.len() + 1;
    }
    let blank = |line: &str| line.trim().is_empty();
    let first = lines
        .iter()
        .position(|(_, l)| !blank(l))
        .unwrap_or(lines.len());
    let last = lines
        .iter()
        .rposition(|(_, l)| !blank(l))
        .map_or(first, |i| i + 1);
    let lines = &lines[first..last];
    let indent = lines
        .iter()
        .filter(|(_, l)| !blank(l))
        .map(|(_, l)| l.len() - l.trim_start_matches([' ', '\t']).len())
        .min()
        .unwrap_or(0);
    let mut out = String::new();
    let mut starts = vec![];
    for (i, (start, line)) in lines.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let cut = if blank(line) { line.len() } else { indent };
        out.push_str(&line[cut..]);
        starts.push(start + cut);
    }
    (out, starts)
}
