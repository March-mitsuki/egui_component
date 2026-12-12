//! `<x-name>` tags: the application's egui code, reached through `Cx`.
use super::Value;
use super::builder::list_at;
use super::controls::show_tooltip;
use super::eval::{Access, Event, Runtime};
use super::render::render as render_node;
use crate::ecml::template::{Kind, Node, Ref, WidgetProp};
use crate::ecml::widget::{Backend, Cx, PropDecl, Widget};
use crate::theme::Theme;
use std::any::Any;

pub(super) fn render<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::Widget {
        widget,
        tag,
        props,
        slots,
        disabled,
        tooltip,
        click,
        double_click,
        secondary_click,
    } = &node.kind
    else {
        unreachable!()
    };
    let (widgets, lists) = (rt.widgets, rt.lists);
    let (decl, row) = match *widget {
        Ref::Root(i) => (&widgets[i], None),
        Ref::Row { depth, index } => {
            let path = access.frame(depth).lists.clone();
            (&list_at(lists, &path).widgets[index], Some(depth))
        }
        Ref::Close | Ref::Form { .. } => unreachable!("widgets are never built-ins"),
        #[cfg(feature = "markdown")]
        Ref::Element(_) => unreachable!("element props are values"),
    };
    let disabled = rt.boolean(access, disabled);
    // Taken, so controls in the widget's slots are not drawn invalid too.
    let invalid = std::mem::take(&mut rt.invalid);
    // The element's own id names the Ui the widget is drawn in, so the widget's differs.
    let id = rt.instance.with(&node.key).with("ecml_widget");
    let response = ui
        .add_enabled_ui(!disabled, |ui| {
            let mut backend = WidgetBackend {
                rt: &mut *rt,
                access: &mut *access,
                theme,
                widget: decl,
                tag,
                props,
                slots,
                drawn: vec![],
                row,
                invalid,
                id,
            };
            (decl.show)(
                ui,
                &mut Cx {
                    inner: &mut backend,
                },
            )
        })
        .inner;
    show_tooltip(&response, tooltip.as_ref(), theme, rt, access);
    if rt.first {
        for (happened, handler) in [
            (response.clicked(), click),
            (response.double_clicked(), double_click),
            (response.secondary_clicked(), secondary_click),
        ] {
            if happened && let Some(handler) = handler {
                rt.handle(access, *handler);
            }
        }
    }
    Some(response)
}

impl<S> WidgetBackend<'_, '_, '_, S> {
    fn declared_slot(&self, name: &str) {
        if !self.widget.slots.iter().any(|s| s == name) {
            panic!(
                "<{}> declares no slot '{name}'; it declares: {}",
                self.tag,
                self.widget.slots.join(", ")
            );
        }
    }
}
/// Whether slot content draws nothing this frame: no nodes, or only fragments that
/// hold nothing, such as a component's `<slot>` its own caller left unfilled, and
/// `e-if` chains whose branch for the current values, if any, holds nothing.
fn unfilled<S: 'static>(nodes: &[Node], rt: &Runtime<'_, S>, access: &Access<'_, S>) -> bool {
    nodes.iter().all(|n| match &n.kind {
        Kind::Fragment { children } => unfilled(children, rt, access),
        Kind::If { branches } => branches
            .iter()
            .find(|(condition, _)| {
                condition
                    .as_ref()
                    .is_none_or(|condition| rt.boolean(access, condition))
            })
            .is_none_or(|(_, branch)| unfilled(std::slice::from_ref(branch), rt, access)),
        _ => false,
    })
}
/// What a Rust widget's drawing function reaches through [`Cx`] while it is drawn.
struct WidgetBackend<'c, 'r, 's, S> {
    rt: &'c mut Runtime<'r, S>,
    access: &'c mut Access<'s, S>,
    theme: &'c Theme,
    widget: &'c Widget<S>,
    tag: &'c str,
    props: &'c [Option<WidgetProp>],
    slots: &'c [(String, Vec<Node>)],
    /// Slots drawn so far in this call; each is drawn at most once, so ids stay unique.
    drawn: Vec<String>,
    /// The loop depth of a row widget's row.
    row: Option<usize>,
    /// The widget is a validated field's control showing its error.
    invalid: bool,
    id: egui::Id,
}
impl<S: 'static> Backend<S> for WidgetBackend<'_, '_, '_, S> {
    fn state(&self) -> &S {
        self.access.state()
    }
    fn theme(&self) -> &Theme {
        self.theme
    }
    fn props(&self) -> &[PropDecl] {
        &self.widget.props
    }
    fn tag(&self) -> &str {
        self.tag
    }
    fn prop(&self, index: usize) -> Value {
        let (rt, access) = (&*self.rt, &*self.access);
        let Some(prop) = &self.props[index] else {
            return Value::None;
        };
        let value = match prop {
            WidgetProp::Text(text) => rt.optional_text(access, Some(text)).map(Value::String),
            WidgetProp::Bool(b) => Some(Value::Bool(rt.boolean(access, b))),
            WidgetProp::OptBool(operand) => Some(rt.operand(access, operand)),
            WidgetProp::I8(n) => rt.optional_number(access, n).map(Value::I8),
            WidgetProp::U8(n) => rt.optional_number(access, n).map(Value::U8),
            WidgetProp::I32(n) => rt.optional_number(access, n).map(Value::I32),
            WidgetProp::I64(n) => rt.optional_number(access, n).map(Value::I64),
            WidgetProp::U64(n) => rt.optional_number(access, n).map(Value::U64),
            WidgetProp::F32(n) => rt.optional_number(access, n).map(Value::F32),
            WidgetProp::Icon(icon) => rt.optional_icon(access, icon).map(Value::Icon),
            WidgetProp::Enum(operand) => Some(rt.operand(access, operand)),
            WidgetProp::Model(r) => Some(rt.get(access, *r)),
            WidgetProp::Handler(_) => unreachable!("Cx::prop reads no handler props"),
        };
        value.unwrap_or(Value::None)
    }
    fn has_slot(&self, name: &str) -> bool {
        self.declared_slot(name);
        self.slots
            .iter()
            .any(|(slot, nodes)| slot == name && !unfilled(nodes, self.rt, self.access))
    }
    fn passed(&self, index: usize) -> bool {
        self.props[index].is_some()
    }
    fn slot(&mut self, name: &str, ui: &mut egui::Ui) -> egui::Response {
        self.declared_slot(name);
        if self.drawn.iter().any(|s| s == name) {
            panic!(
                "<{}> draws slot '{name}' twice; each slot is drawn at most once",
                self.tag
            );
        }
        self.drawn.push(name.to_owned());
        let content = self
            .slots
            .iter()
            .find(|(slot, _)| slot == name)
            .map_or(&[][..], |(_, nodes)| nodes);
        ui.scope(|ui| {
            for node in content {
                render_node(node, ui, self.theme, self.rt, self.access);
            }
        })
        .response
    }
    fn update(&mut self, update: Box<dyn FnOnce(&mut S)>) {
        if self.rt.first {
            self.rt.events.push(Event::Update(update));
        }
    }
    fn set(&mut self, index: usize, value: Value) {
        let Some(WidgetProp::Model(r)) = self.props[index] else {
            unreachable!("Cx::set writes only model props")
        };
        self.rt.write(self.access, r, value);
    }
    fn call(&mut self, index: usize) {
        let Some(WidgetProp::Handler(r)) = self.props[index] else {
            unreachable!("Cx::call runs only handler props")
        };
        if self.rt.first {
            self.rt.handle(self.access, r);
        }
    }
    fn row(&self) -> (&dyn Any, &dyn Any) {
        let frame = self
            .access
            .frame(self.row.expect("row widgets are drawn in loops"));
        (frame.item, &*frame.key.path)
    }
    fn id(&self) -> egui::Id {
        self.id
    }
    fn invalid(&self) -> bool {
        self.invalid
    }
}
