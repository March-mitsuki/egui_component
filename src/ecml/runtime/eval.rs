//! One pass's interpreter state: reading bindings and attribute expressions, buffering
//! model writes inside loops, and queuing handlers.
use super::BindingValue;
use super::builder::{Binding, List, RowHandler, RowKey, RowRef, Validator, list_at};
use super::{Error, Value};
use crate::ecml::style::{self, Schema};
use crate::ecml::template::{
    BoolExpr, CmpOp, Expr, Float, Kind, Node, Num, Operand, OptIcon, OptText, Ref, StyleExpr,
    StyleSets, TextExpr, TextPart, TextStyle,
};
use crate::ecml::widget::Widget;
use crate::{components::text, theme::Theme};
use std::{
    any::Any,
    collections::{HashMap, HashSet},
    rc::Rc,
};

/// One choice of a segmented_control or select, evaluated this pass.
pub(super) struct ChoiceItem {
    /// The String the model takes when it is chosen.
    pub value: String,
    /// The text shown, or that names an icon-only choice.
    pub label: String,
    /// Shown before the label, or alone when `icon_only`.
    pub icon: Option<egui::ImageSource<'static>>,
    pub icon_only: bool,
}

pub(super) enum Event<S> {
    Root(usize),
    Row {
        lists: Rc<[usize]>,
        action: usize,
        /// The key path its handler may take, and the key of each row down to this one.
        path: Rc<dyn Any>,
        keys: Vec<Rc<dyn Any>>,
    },
    /// A Rust widget's `Cx::update`.
    Update(Box<dyn FnOnce(&mut S)>),
}
/// A model write inside a loop, committed in tree order once the outermost loop finishes.
pub(super) enum Write {
    Root(usize, Value),
    /// `lists` and `keys` lead from the state to the row, one level at a time.
    Row {
        lists: Rc<[usize]>,
        keys: Vec<Rc<dyn Any>>,
        binding: usize,
        value: Value,
    },
}
/// One row of an enclosing loop. `lists` is the list's index path from the root lists;
/// `parent` is the frame of the row the list belongs to, for child lists.
#[derive(Clone)]
pub(super) struct Frame<'s> {
    pub(super) item: &'s dyn Any,
    pub(super) key: RowKey,
    pub(super) lists: Rc<[usize]>,
    pub(super) parent: Option<usize>,
}
/// Outside loops the renderer may write state directly. Inside loops the lists'
/// iterators borrow the state, so writes are buffered and rows are read-only.
pub(super) enum Access<'s, S> {
    Root(&'s mut S),
    Rows {
        state: &'s S,
        frames: Vec<Frame<'s>>,
    },
}
impl<S: 'static> Access<'_, S> {
    pub(super) fn state(&self) -> &S {
        match self {
            Self::Root(state) => state,
            Self::Rows { state, .. } => state,
        }
    }
    pub(super) fn frame(&self, depth: usize) -> &Frame<'_> {
        match self {
            Self::Rows { frames, .. } => &frames[depth],
            Self::Root(_) => unreachable!("row names resolve only inside loops"),
        }
    }
    /// The row at `depth`, as its registrations read it.
    fn row(&self, depth: usize) -> RowRef<'_> {
        let frame = self.frame(depth);
        RowRef {
            item: frame.item,
            parent: match frame.parent {
                Some(parent) => self.frame(parent).item,
                None => self.state(),
            },
        }
    }
    /// The own keys leading from the state to the row at `depth`.
    fn keys(&self, depth: usize) -> Vec<Rc<dyn Any>> {
        let mut keys = vec![];
        let mut at = Some(depth);
        while let Some(depth) = at {
            let frame = self.frame(depth);
            keys.push(frame.key.own.clone());
            at = frame.parent;
        }
        keys.reverse();
        keys
    }
}
/// The row that `keys` lead to through the lists at `path`, or `None` if it was removed
/// since it was drawn. With an empty path, `target` itself.
fn locate<'s, S>(
    mut lists: &[List<S>],
    mut target: &'s mut dyn Any,
    path: &[usize],
    keys: &[Rc<dyn Any>],
) -> Option<&'s mut dyn Any> {
    for (i, key) in path.iter().zip(keys) {
        let list = &lists[*i];
        target = (list.find)(target, &**key)?;
        lists = &list.lists;
    }
    Some(target)
}
/// Runs a row handler, unless the row it changes was removed since it was drawn.
pub(super) fn run_row_handler<S: 'static>(
    lists: &mut [List<S>],
    state: &mut S,
    at: &[usize],
    action: usize,
    path: &dyn Any,
    keys: &[Rc<dyn Any>],
) {
    let (own, parents) = keys.split_last().expect("nonempty list path");
    // What the handler changes is found before the handler, which borrows the lists.
    let to = match list_at(lists, at).actions[action].handler {
        RowHandler::State(_) => &[],
        RowHandler::Row(_) => keys,
        RowHandler::Parent(_) => parents,
    };
    let Some(target) = locate(lists, state, &at[..to.len()], to) else {
        return;
    };
    let mut list = &mut lists[at[0]];
    for i in &at[1..] {
        list = &mut list.lists[*i];
    }
    match &mut list.actions[action].handler {
        RowHandler::State(handler) => handler(target.downcast_mut().expect("the state"), path),
        RowHandler::Row(handler) => handler(target),
        RowHandler::Parent(handler) => handler(target, &**own),
    }
}
pub(super) struct Runtime<'a, S> {
    pub(super) bindings: &'a [Binding<S>],
    pub(super) lists: &'a [List<S>],
    pub(super) widgets: &'a [Widget<S>],
    pub(super) first: bool,
    pub(super) events: Vec<Event<S>>,
    pub(super) writes: Vec<Write>,
    pub(super) instance: egui::Id,
    /// The identity outside loops and of each enclosing row, outermost first.
    pub(super) root: egui::Id,
    pub(super) rows: Vec<egui::Id>,
    pub(super) ctx: egui::Context,
    pub(super) rects: &'a HashMap<egui::Id, (egui::Rect, egui::LayerId)>,
    pub(super) rects_now: HashMap<egui::Id, (egui::Rect, egui::LayerId)>,
    pub(super) focus_within: &'a HashSet<egui::Id>,
    pub(super) focus_within_now: HashSet<egui::Id>,
    /// Whether the node being drawn holds the focused control so far.
    pub(super) focus_inside: bool,
    pub(super) responses: &'a mut HashMap<String, egui::Response>,
    #[cfg(test)]
    pub(super) row_responses: &'a mut HashMap<(String, egui::Id), egui::Response>,
    pub(super) changed: bool,
    pub(super) runtime_error: Option<Error>,
    /// Autofocus controls drawn on the previous frame, and those drawn on this one.
    pub(super) autofocused: &'a HashSet<egui::Id>,
    pub(super) autofocus_now: HashSet<egui::Id>,
    /// Autofocus controls that appeared on the previous frame (node -> widget id), whose
    /// focus request is repeated once before they are drawn; and those appearing now.
    pub(super) autofocus_retry: &'a HashMap<egui::Id, egui::Id>,
    pub(super) autofocus_retry_now: HashMap<egui::Id, egui::Id>,
    /// Text edits focused when last drawn, and those focused on this frame.
    pub(super) text_focus: &'a HashSet<egui::Id>,
    pub(super) text_focus_now: HashSet<egui::Id>,
    /// Text edits whose focus loss was reported on the previous frame, and on this one.
    pub(super) lost_reported: &'a HashSet<egui::Id>,
    pub(super) lost_now: HashSet<egui::Id>,
    /// `$close` ran while drawing the innermost dialog or drawer's content.
    pub(super) close_requested: bool,
    pub(super) validators: &'a [Validator<S>],
    /// The forms being drawn, by memory id, innermost last; a field drawing takes its
    /// form off the stack.
    pub(super) forms: Vec<(egui::Id, crate::form::FormUi)>,
    /// Whether the control being drawn is in a field showing its error.
    pub(super) invalid: bool,
    /// The Markdown elements a `<markdown>` is drawing with mapped components,
    /// innermost last.
    #[cfg(feature = "markdown")]
    pub(super) elements: Vec<super::markdown::Drawing>,
    /// How Markdown is drawn, from [`Builder::markdown_options`].
    ///
    /// [`Builder::markdown_options`]: super::Builder::markdown_options
    #[cfg(feature = "markdown")]
    pub(super) markdown_options: crate::markdown::Options,
    /// The link clicked in Markdown on this pass, for [`View::clicked_link`].
    ///
    /// [`View::clicked_link`]: super::View::clicked_link
    #[cfg(feature = "markdown")]
    pub(super) clicked_link: Option<String>,
    /// The `<virtual_list>`s being drawn, innermost last.
    pub(super) windows: Vec<crate::components::virtual_list::Window>,
    /// The loop being reached belongs to the innermost `<virtual_list>`: nothing but
    /// transparent nodes (chains, fragments, slots) stands between them.
    pub(super) window_open: bool,
}
impl<S: 'static> Runtime<'_, S> {
    pub(super) fn get(&self, access: &Access<'_, S>, r: Ref) -> Value {
        match r {
            Ref::Root(i) => (self.bindings[i].get)(access.state()),
            Ref::Row { depth, index } => {
                let frame = access.frame(depth);
                (list_at(self.lists, &frame.lists).bindings[index].get)(
                    access.state(),
                    access.row(depth),
                )
            }
            #[cfg(feature = "markdown")]
            Ref::Element(name) => super::markdown::element_prop(self, name),
            Ref::Close | Ref::Form { .. } => unreachable!("built-in handlers are only handlers"),
        }
    }
    /// Runs a field's validator against the state as drawn.
    pub(super) fn check(&self, access: &Access<'_, S>, r: Ref) -> Result<(), String> {
        match r {
            Ref::Root(i) => (self.validators[i].check)(access.state()),
            Ref::Row { depth, index } => {
                let frame = access.frame(depth);
                (list_at(self.lists, &frame.lists).validators[index].check)(
                    access.state(),
                    access.row(depth),
                )
            }
            Ref::Close | Ref::Form { .. } => unreachable!("validators are never built-ins"),
            #[cfg(feature = "markdown")]
            Ref::Element(_) => unreachable!("element props are values"),
        }
    }
    pub(super) fn write(&mut self, access: &mut Access<'_, S>, r: Ref, value: Value) {
        if !self.first {
            return;
        }
        self.changed = true;
        match (r, access) {
            (Ref::Root(i), Access::Root(state)) => {
                (self.bindings[i].set.as_ref().expect("validated model"))(state, value)
            }
            (Ref::Root(i), Access::Rows { .. }) => self.writes.push(Write::Root(i, value)),
            (Ref::Row { depth, index }, access @ Access::Rows { .. }) => {
                self.writes.push(Write::Row {
                    lists: access.frame(depth).lists.clone(),
                    keys: access.keys(depth),
                    binding: index,
                    value,
                })
            }
            (Ref::Row { .. }, Access::Root(_)) => {
                unreachable!("row names resolve only inside loops")
            }
            (Ref::Close | Ref::Form { .. }, _) => {
                unreachable!("built-in handlers are only handlers")
            }
            #[cfg(feature = "markdown")]
            (Ref::Element(_), _) => unreachable!("element props are read-only"),
        }
    }
    pub(super) fn commit(&mut self, state: &mut S) {
        for write in std::mem::take(&mut self.writes) {
            match write {
                Write::Root(i, value) => {
                    (self.bindings[i].set.as_ref().expect("validated model"))(state, value)
                }
                Write::Row {
                    lists,
                    keys,
                    binding,
                    value,
                } => {
                    // A row removed since drawing simply drops the write.
                    if let Some(row) = locate(self.lists, state, &lists, &keys) {
                        let model = &list_at(self.lists, &lists).bindings[binding];
                        (model.set.as_ref().expect("validated model"))(row, value);
                    }
                }
            }
        }
    }
    /// Queues a handler to run after the traversal, in tree order.
    pub(super) fn handle(&mut self, access: &Access<'_, S>, r: Ref) {
        self.events.push(match r {
            Ref::Close => {
                self.close_requested = true;
                return;
            }
            Ref::Form { reset, depth, key } => {
                let base = depth.map_or(self.root, |depth| self.rows[depth]);
                super::form::request(self, reset, super::form::state_id(base, key));
                return;
            }
            Ref::Root(i) => Event::Root(i),
            Ref::Row { depth, index } => {
                let frame = access.frame(depth);
                Event::Row {
                    lists: frame.lists.clone(),
                    action: index,
                    path: frame.key.path.clone(),
                    keys: access.keys(depth),
                }
            }
            #[cfg(feature = "markdown")]
            Ref::Element(_) => unreachable!("element props are values"),
        });
    }
    /// Makes an explicitly identified element's response available to `View::response`.
    pub(super) fn record_response(
        &mut self,
        access: &Access<'_, S>,
        id: &str,
        response: egui::Response,
    ) {
        match access {
            Access::Root(_) => {
                self.responses.insert(id.to_owned(), response);
            }
            // Keyed by the innermost row's own key; tests keep keys distinct.
            #[cfg(test)]
            Access::Rows { frames, .. } => {
                let key = frames.last().expect("rows have a frame").key.id;
                self.row_responses.insert((id.to_owned(), key), response);
            }
            #[cfg(not(test))]
            Access::Rows { .. } => {}
        }
    }
    /// The written `Style` fields of a node over `base`, its component's preset.
    pub(super) fn style<T>(
        &mut self,
        access: &Access<'_, S>,
        theme: &Theme,
        mut base: T,
        schema: &Schema<T>,
        sets: &StyleSets,
    ) -> T {
        for (index, expr) in sets {
            let value = match expr {
                StyleExpr::Length(length) => style::Value::F32(self.float(access, length)),
                StyleExpr::U8(expr) => style::Value::U8(self.number(access, expr)),
                StyleExpr::I8(expr) => style::Value::I8(self.number(access, expr)),
                StyleExpr::Color(color) => {
                    style::Value::Color(self.value(access, color).get(theme))
                }
                StyleExpr::Align(align) => style::Value::Align(self.value(access, align)),
                StyleExpr::Shadow(shadow) => {
                    style::Value::Shadow((self.value(access, shadow).0)(theme))
                }
                StyleExpr::FontSize(size) => style::Value::F32(self.font_size(access, theme, size)),
                StyleExpr::FontWeight(weight) => {
                    style::Value::FontWeight(self.value(access, weight))
                }
                StyleExpr::Text(text) => match self.optional_text(access, Some(text)) {
                    Some(text) => style::Value::Text(text),
                    None => continue,
                },
            };
            schema.fields[*index].set(&mut base, value);
        }
        base
    }
    pub(super) fn boolean(&self, access: &Access<'_, S>, expr: &BoolExpr) -> bool {
        match expr {
            BoolExpr::Literal(v) => *v,
            BoolExpr::Binding(r, not) => matches!(self.get(access, *r), Value::Bool(true)) ^ not,
            BoolExpr::Contains {
                focus,
                depth,
                key,
                negate,
            } => {
                let scope = depth.map_or(self.root, |depth| self.rows[depth]).with(key);
                let inside = if *focus {
                    self.focus_within.contains(&scope)
                } else {
                    // Last show's area against this frame's pointer; nothing while unseen.
                    self.rects
                        .get(&scope)
                        .is_some_and(|(rect, layer)| self.ctx.rect_contains_pointer(*layer, *rect))
                };
                inside ^ negate
            }
            BoolExpr::Any(terms) => terms.iter().any(|t| self.boolean(access, t)),
            BoolExpr::All(terms) => terms.iter().all(|t| self.boolean(access, t)),
            BoolExpr::Compare(c) => {
                let (left, right) = (
                    self.operand(access, &c.left),
                    self.operand(access, &c.right),
                );
                let holds = match c.op {
                    CmpOp::Eq => left == right,
                    CmpOp::Ne => left != right,
                    op => {
                        use std::cmp::Ordering::*;
                        let order = match (&left, &right) {
                            (Value::String(a), Value::String(b)) => Some(a.cmp(b)),
                            (Value::I8(a), Value::I8(b)) => Some(a.cmp(b)),
                            (Value::U8(a), Value::U8(b)) => Some(a.cmp(b)),
                            (Value::I32(a), Value::I32(b)) => Some(a.cmp(b)),
                            (Value::I64(a), Value::I64(b)) => Some(a.cmp(b)),
                            (Value::U64(a), Value::U64(b)) => Some(a.cmp(b)),
                            (Value::F32(a), Value::F32(b)) => a.partial_cmp(b),
                            _ => unreachable!("ordering is checked to take numbers and text"),
                        };
                        // NaN compares false either way, as in Rust.
                        match op {
                            CmpOp::Lt => order == Some(Less),
                            CmpOp::Le => matches!(order, Some(Less | Equal)),
                            CmpOp::Gt => order == Some(Greater),
                            _ => matches!(order, Some(Greater | Equal)),
                        }
                    }
                };
                holds ^ c.negate
            }
        }
    }
    pub(super) fn operand(&self, access: &Access<'_, S>, operand: &Operand) -> Value {
        match operand {
            Operand::Lit(v) => v.clone(),
            Operand::Ref(r) => self.get(access, *r),
            Operand::Or(r, default) => match self.get(access, *r) {
                Value::None => default.clone(),
                value => value,
            },
            Operand::Text(parts) => Value::String(self.text(access, parts)),
            Operand::Bool(expr) => Value::Bool(self.boolean(access, expr)),
        }
    }
    /// The value an expression picks this pass.
    pub(super) fn pick<'e, T>(&self, access: &Access<'_, S>, expr: &'e Expr<T>) -> &'e T {
        match expr {
            Expr::Const(v) => v,
            Expr::If(condition, then, otherwise) => {
                if self.boolean(access, condition) {
                    then
                } else {
                    self.pick(access, otherwise)
                }
            }
        }
    }
    pub(super) fn value<T: Copy>(&self, access: &Access<'_, S>, expr: &Expr<T>) -> T {
        *self.pick(access, expr)
    }
    /// A numeric attribute: its literal, or its binding, whose type matches the field.
    pub(super) fn number<T: BindingValue + Copy>(
        &self,
        access: &Access<'_, S>,
        expr: &Expr<Num<T>>,
    ) -> T {
        self.optional_number(access, expr)
            .expect("required attributes reject none")
    }
    /// A numeric attribute that may be `none`, or an `Option` binding holding no value.
    pub(super) fn optional_number<T: BindingValue + Copy>(
        &self,
        access: &Access<'_, S>,
        expr: &Expr<Num<T>>,
    ) -> Option<T> {
        match self.value(access, expr) {
            Num::Lit(v) => Some(v),
            Num::Bind(r) => match self.get(access, r) {
                Value::None => None,
                value => Some(T::from_value(value)),
            },
            Num::Or(r, default) => match self.get(access, r) {
                Value::None => Some(default),
                value => Some(T::from_value(value)),
            },
            Num::None => None,
            Num::Theme(_) => unreachable!("only font.size takes $theme numbers"),
        }
    }
    /// A `font.size`: an `f32`, or one of `theme`'s text sizes.
    pub(super) fn font_size(&mut self, access: &Access<'_, S>, theme: &Theme, size: &Float) -> f32 {
        match self.value(access, &size.expr) {
            Num::Theme(size) => size(theme),
            _ => self.float(access, size),
        }
    }
    /// An `f32` attribute; a binding outside the range egui allows is clamped and reported.
    pub(super) fn float(&mut self, access: &Access<'_, S>, float: &Float) -> f32 {
        self.optional_float(access, float)
            .expect("required attributes reject none")
    }
    /// An `f32` attribute that is an `Option` in Rust, such as button's `width`.
    pub(super) fn optional_float(&mut self, access: &Access<'_, S>, float: &Float) -> Option<f32> {
        let value = self.optional_number(access, &float.expr)?;
        let clamped = if value.is_nan() {
            float.min
        } else {
            value.clamp(float.min, float.max)
        };
        if clamped != value && self.runtime_error.is_none() {
            let range = if float.max == f32::MAX {
                format!("a finite number of at least {:?}", float.min)
            } else {
                format!("from {:?} to {:?}", float.min, float.max)
            };
            self.runtime_error = Some(Error {
                file: float.file.to_string(),
                line: float.line,
                column: float.column,
                message: format!(
                    "'{}' is {value:?}, but must be {range}; drawn as {clamped:?}",
                    float.attr
                ),
            });
        }
        Some(clamped)
    }
    /// The image an optional icon attribute picks this pass, if any.
    pub(super) fn optional_icon(
        &self,
        access: &Access<'_, S>,
        expr: &OptIcon,
    ) -> Option<egui::ImageSource<'static>> {
        match self.get(access, self.value(access, expr)?) {
            Value::Icon(source) => Some(source),
            Value::None => None,
            _ => unreachable!("validated icon binding"),
        }
    }
    /// The text an optional attribute picks this pass: `None` for `none`, or for a lone
    /// `Option` binding holding no value (only optional attributes accept one).
    pub(super) fn optional_text(
        &self,
        access: &Access<'_, S>,
        expr: Option<&OptText>,
    ) -> Option<String> {
        let parts = self.pick(access, expr?).as_ref()?;
        let mut text = String::new();
        for part in parts {
            match part {
                TextPart::Literal(s) => text.push_str(s),
                TextPart::Binding(r) => match self.get(access, *r) {
                    Value::None => return None,
                    value => text.push_str(&value.to_string()),
                },
                TextPart::Or(r, default) => match self.get(access, *r) {
                    Value::None => text.push_str(default),
                    value => text.push_str(&value.to_string()),
                },
            }
        }
        Some(text)
    }
    /// The image an icon attribute picks this pass.
    pub(super) fn icon(
        &self,
        access: &Access<'_, S>,
        expr: &Expr<Ref>,
    ) -> egui::ImageSource<'static> {
        match self.get(access, self.value(access, expr)) {
            Value::Icon(source) => source,
            _ => unreachable!("validated icon binding"),
        }
    }
    /// The choices of a segmented_control or select this pass, as `(value, label)`:
    /// loops and conditionals expand, and a duplicate value keeps only its first choice
    /// and is reported at `at`.
    pub(super) fn choices(
        &mut self,
        access: &Access<'_, S>,
        nodes: &[Node],
        at: (&Rc<str>, usize, usize),
        item: &str,
    ) -> Vec<ChoiceItem> {
        let mut out = vec![];
        let mut duplicate = None;
        self.collect_choices(access, nodes, &mut out, &mut duplicate);
        if let Some(value) = duplicate
            && self.runtime_error.is_none()
        {
            self.runtime_error = Some(Error {
                file: at.0.to_string(),
                line: at.1,
                column: at.2,
                message: format!(
                    "duplicate {item} value '{value}'; only the first {item} with it is shown"
                ),
            });
        }
        out
    }
    pub(super) fn collect_choices(
        &self,
        access: &Access<'_, S>,
        nodes: &[Node],
        out: &mut Vec<ChoiceItem>,
        duplicate: &mut Option<String>,
    ) {
        for node in nodes {
            match &*node.kind {
                Kind::Choice {
                    value,
                    label,
                    icon,
                    aria_label,
                } => {
                    let value = self.text_expr(access, value);
                    if out.iter().any(|c| c.value == value) {
                        duplicate.get_or_insert(value);
                    } else {
                        let text = self.text(access, label);
                        let icon = icon.as_ref().and_then(|i| self.optional_icon(access, i));
                        // With no text the choice shows its icon alone, named by its
                        // aria_label; when the icon is none this pass, it shows that
                        // label as text instead.
                        let icon_only = text.is_empty() && icon.is_some();
                        let label = if text.is_empty() {
                            self.optional_text(access, aria_label.as_ref())
                                .unwrap_or_default()
                        } else {
                            text
                        };
                        out.push(ChoiceItem {
                            value,
                            label,
                            icon,
                            icon_only,
                        });
                    }
                }
                Kind::Fragment { children } => {
                    self.collect_choices(access, children, out, duplicate)
                }
                Kind::If { branches } => {
                    if let Some((_, branch)) = branches.iter().find(|(condition, _)| {
                        condition
                            .as_ref()
                            .is_none_or(|condition| self.boolean(access, condition))
                    }) {
                        self.collect_choices(access, std::slice::from_ref(branch), out, duplicate);
                    }
                }
                Kind::For { list, body, .. } => {
                    let (path, parent): (Rc<[usize]>, _) = match *list {
                        Ref::Root(i) => (Rc::from([i]), None),
                        Ref::Row { depth, index } => {
                            let mut path = access.frame(depth).lists.to_vec();
                            path.push(index);
                            (path.into(), Some(depth))
                        }
                        Ref::Close | Ref::Form { .. } => unreachable!("lists are never built-ins"),
                        #[cfg(feature = "markdown")]
                        Ref::Element(_) => unreachable!("element props are values"),
                    };
                    let target = list_at(self.lists, &path);
                    let body = std::slice::from_ref(&**body);
                    let (state, frames): (&S, &[Frame<'_>]) = match access {
                        Access::Root(state) => (state, &[]),
                        Access::Rows { state, frames } => (state, frames),
                    };
                    let (parent_item, parent_path): (&dyn Any, Option<&dyn Any>) = match parent {
                        Some(depth) => (frames[depth].item, Some(&*frames[depth].key.path)),
                        None => (state, None),
                    };
                    // Duplicate keys only repeat rows; the loop shows the first anyway.
                    let _ = (target.rows)(state, parent_item, parent_path, &mut |item, _, key| {
                        let mut frames = frames.to_vec();
                        frames.push(Frame {
                            item,
                            key: key(),
                            lists: path.clone(),
                            parent,
                        });
                        self.collect_choices(&Access::Rows { state, frames }, body, out, duplicate);
                    });
                }
                _ => unreachable!("only choices, templates and directives hold choices"),
            }
        }
    }
    /// Applies `<text>`'s styling attributes, or a nested `label_style.*`, over `base`.
    pub(super) fn text_style(
        &mut self,
        access: &Access<'_, S>,
        theme: &Theme,
        mut base: text::TextStyle,
        style: &TextStyle,
    ) -> text::TextStyle {
        // As `TextStyle::builder()`: the variant, the size over it, then single fields.
        if let Some(variant) = &style.variant {
            let preset = text::TextStyle::of(theme, self.value(access, variant)).font;
            base.font.size = preset.size;
            base.font.weight = preset.weight;
        }
        if let Some(size) = &style.size {
            base.font.size = theme.text_size.get(self.value(access, size));
        }
        if let Some(size) = &style.font_size {
            base.font.size = self.font_size(access, theme, size);
        }
        if let Some(weight) = &style.font_weight {
            base.font.weight = self.value(access, weight);
        }
        if self.boolean(access, &style.truncate) {
            base.truncate = true;
        }
        if let Some(color) = &style.color {
            base.color = self.value(access, color).get(theme);
        }
        if let Some(family) = self.optional_text(access, style.font_family.as_ref()) {
            base.font.family = Some(family.into());
        }
        // Lines take the text's color, as egui's RichText decorations do.
        let line = egui::Stroke::new(1.0, base.color);
        if self.boolean(access, &style.underline) {
            base.underline = line;
        }
        if self.boolean(access, &style.strikethrough) {
            base.strikethrough = line;
        }
        base
    }
    pub(super) fn text_expr(&self, access: &Access<'_, S>, expr: &TextExpr) -> String {
        self.text(access, self.pick(access, expr))
    }
    pub(super) fn text(&self, access: &Access<'_, S>, parts: &[TextPart]) -> String {
        parts
            .iter()
            .map(|p| match p {
                TextPart::Literal(s) => s.clone(),
                TextPart::Binding(r) => self.get(access, *r).to_string(),
                TextPart::Or(r, default) => match self.get(access, *r) {
                    Value::None => default.clone(),
                    value => value.to_string(),
                },
            })
            .collect()
    }
}
