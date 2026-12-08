//! A Markdown root file: its ECML blocks and previews as root elements of the file, and
//! the instances of the components its elements are mapped to.
use super::*;
use crate::ecml::markdown::{
    CONTENT_TAG, ContentNode, MarkdownNode, MarkdownUnit, PropArg, Scope, block_index,
    element_name, element_props, preview_index, sample,
};
use crate::markdown::Outline;
use std::sync::Arc;

impl<'r> Compiler<'r> {
    pub(super) fn markdown(&mut self, markdown: &MarkdownUnit) -> Result<Node, Error> {
        let mapped: HashMap<String, usize> = self.bundle.elements.iter().cloned().collect();
        for (name, &unit) in &mapped {
            self.check_mapping(name, unit)?;
        }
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
    fn check_mapping(&self, name: &str, unit: usize) -> Result<(), Error> {
        let file = &self.bundle.units[unit];
        let passed = element_props(&sample(name));
        for prop in file.doc.props.iter().flat_map(|(props, _)| props) {
            let at = |message: String| Error::at(&file.name, &file.text, prop.offset, message);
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
            let declared = self.units[unit]
                .props
                .iter()
                .find(|p| p.name == prop.name)
                .map(|p| p.ty);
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
