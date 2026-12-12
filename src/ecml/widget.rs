//! Rust widgets: application egui code registered with `.widget(name, ...)` and drawn from
//! templates as `<x-name>` (or `<x-alias.name>` for a row widget).
use super::{BindingValue, Value, ValueKind};
use crate::theme::Theme;
use std::{
    any::{Any, TypeId},
    marker::PhantomData,
};

/// How a widget uses a prop, which decides what templates may pass for it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum PropAccess {
    /// `T`: a value, read with [`Cx::prop`].
    Read,
    /// `&mut T`: a writable path, read with [`Cx::prop`] and written with [`Cx::set`].
    Write,
    /// `fn()`: the caller's handler, run with [`Cx::call`].
    Handler,
}
/// A declared prop: what templates may pass, and the exact Rust type `Cx::prop` reads.
pub(super) struct PropDecl {
    pub(super) name: String,
    pub(super) kind: ValueKind,
    pub(super) optional: bool,
    pub(super) access: PropAccess,
    type_id: TypeId,
    type_name: &'static str,
}
/// The type of a handler prop, as in an ECML component's `define Props`: `fn()`, which
/// every tag must pass, or `Option<fn()>`, which a tag may leave out or set to `none`.
pub trait HandlerProp: sealed::Sealed {
    #[doc(hidden)]
    const OPTIONAL: bool;
}
impl HandlerProp for fn() {
    const OPTIONAL: bool = false;
}
impl HandlerProp for Option<fn()> {
    const OPTIONAL: bool = true;
}
mod sealed {
    pub trait Sealed {}
    impl Sealed for fn() {}
    impl Sealed for Option<fn()> {}
}
type Show<S> = Box<dyn Fn(&mut egui::Ui, &mut Cx<'_, S>) -> egui::Response>;
/// A finished widget declaration, returned by [`WidgetBuilder::show`].
pub struct Widget<S> {
    pub(super) name: String,
    pub(super) props: Vec<PropDecl>,
    pub(super) slots: Vec<String>,
    pub(super) show: Show<S>,
}
impl<S> Widget<S> {
    pub(super) fn named(mut self, name: String) -> Self {
        self.name = name;
        self
    }
}
/// The interface shared by root and row widget builders.
struct Decl {
    props: Vec<PropDecl>,
    slots: Vec<String>,
}
impl Decl {
    fn prop<T: BindingValue>(&mut self, name: String, access: PropAccess) {
        self.props.push(PropDecl {
            name,
            kind: T::KIND,
            optional: T::OPTIONAL,
            access,
            type_id: TypeId::of::<T>(),
            type_name: std::any::type_name::<T>(),
        });
    }
    fn handler<H: HandlerProp + 'static>(&mut self, name: String) {
        self.props.push(PropDecl {
            name,
            // Unused: a handler prop holds no value.
            kind: ValueKind::Bool,
            optional: H::OPTIONAL,
            access: PropAccess::Handler,
            type_id: TypeId::of::<H>(),
            type_name: std::any::type_name::<H>(),
        });
    }
    fn finish<S>(self, show: Show<S>) -> Widget<S> {
        Widget {
            name: String::new(),
            props: self.props,
            slots: self.slots,
            show,
        }
    }
}
/// Declares a widget's props and slots, then its drawing function.
pub struct WidgetBuilder<S> {
    decl: Decl,
    _state: PhantomData<fn(&S)>,
}
impl<S: 'static> WidgetBuilder<S> {
    pub(super) fn new() -> Self {
        Self {
            decl: Decl {
                props: vec![],
                slots: vec![],
            },
            _state: PhantomData,
        }
    }
    /// A prop of type `T`, one of the value types or an `Option` of one. A plain `T` must
    /// be written on every tag; an `Option<T>` may be left out (or set to `none`).
    pub fn prop<T: BindingValue>(mut self, name: impl Into<String>) -> Self {
        self.decl.prop::<T>(name.into(), PropAccess::Read);
        self
    }
    /// A writable prop, like an ECML component's `&mut T`: templates pass a writable
    /// binding, row binding or `&mut` prop as `:name="path"`. Read it with [`Cx::prop`] and
    /// write it with [`Cx::set`]. `T` is a String, bool, number or enum, never an `Option`.
    pub fn model<T: BindingValue>(mut self, name: impl Into<String>) -> Self {
        self.decl.prop::<T>(name.into(), PropAccess::Write);
        self
    }
    /// A handler prop, like an ECML component's `fn()` or `Option<fn()>`: `H` is one of
    /// the two. Templates pass a handler, row handler or handler prop as
    /// `:name="handler"`; an `Option<fn()>` may be left out or passed `none`. Run it with
    /// [`Cx::call`], and ask whether an `Option<fn()>` is set with [`Cx::has_handler`].
    ///
    /// ```ignore
    /// w.handler::<fn()>("on_send").handler::<Option<fn()>>("on_reach_top")
    /// ```
    pub fn handler<H: HandlerProp + 'static>(mut self, name: impl Into<String>) -> Self {
        self.decl.handler::<H>(name.into());
        self
    }
    /// The slots templates may fill: direct children fill `default`, `<template #x>`
    /// fills `x`. [`Cx::slot`] draws them.
    pub fn slots<N: Into<String>>(mut self, names: impl IntoIterator<Item = N>) -> Self {
        self.decl.slots.extend(names.into_iter().map(Into::into));
        self
    }
    /// The drawing function. It draws into the `Ui` at the tag's position and returns the
    /// Response, which `@click`, `tooltip` and `View::response` use.
    pub fn show(
        self,
        show: impl Fn(&mut egui::Ui, &mut Cx<'_, S>) -> egui::Response + 'static,
    ) -> Widget<S> {
        self.decl.finish(Box::new(show))
    }
}
/// Declares a row widget, drawn as `<x-alias.name>` inside `e-for`; see [`WidgetBuilder`].
pub struct RowWidgetBuilder<S, T, K> {
    decl: Decl,
    _row: PhantomData<fn(&S, &T, &K)>,
}
impl<S: 'static, T: 'static, K: 'static> RowWidgetBuilder<S, T, K> {
    pub(super) fn new() -> Self {
        Self {
            decl: Decl {
                props: vec![],
                slots: vec![],
            },
            _row: PhantomData,
        }
    }
    /// See [`WidgetBuilder::prop`].
    pub fn prop<V: BindingValue>(mut self, name: impl Into<String>) -> Self {
        self.decl.prop::<V>(name.into(), PropAccess::Read);
        self
    }
    /// See [`WidgetBuilder::model`].
    pub fn model<V: BindingValue>(mut self, name: impl Into<String>) -> Self {
        self.decl.prop::<V>(name.into(), PropAccess::Write);
        self
    }
    /// See [`WidgetBuilder::handler`].
    pub fn handler<H: HandlerProp + 'static>(mut self, name: impl Into<String>) -> Self {
        self.decl.handler::<H>(name.into());
        self
    }
    /// See [`WidgetBuilder::slots`].
    pub fn slots<N: Into<String>>(mut self, names: impl IntoIterator<Item = N>) -> Self {
        self.decl.slots.extend(names.into_iter().map(Into::into));
        self
    }
    /// See [`WidgetBuilder::show`]; the function also receives the row and its key.
    pub fn show(
        self,
        show: impl Fn(&mut egui::Ui, &mut RowCx<'_, S, T, K>) -> egui::Response + 'static,
    ) -> Widget<S> {
        self.decl.finish(Box::new(move |ui, cx| {
            show(
                ui,
                &mut RowCx {
                    cx: Cx {
                        inner: &mut *cx.inner,
                    },
                    _row: PhantomData,
                },
            )
        }))
    }
}

/// What a drawing function can reach; implemented by the runtime.
pub(super) trait Backend<S> {
    fn state(&self) -> &S;
    fn theme(&self) -> &Theme;
    /// The value of the declared prop at `index` (`Value::None` for an unset optional one).
    fn prop(&self, index: usize) -> Value;
    fn props(&self) -> &[PropDecl];
    fn tag(&self) -> &str;
    fn slot(&mut self, name: &str, ui: &mut egui::Ui) -> egui::Response;
    /// Whether the template filled the declared slot `name`.
    fn has_slot(&self, name: &str) -> bool;
    /// Whether the template passed the prop at `index`.
    fn passed(&self, index: usize) -> bool;
    fn update(&mut self, update: Box<dyn FnOnce(&mut S)>);
    /// Writes the `&mut` prop at `index`.
    fn set(&mut self, index: usize, value: Value);
    /// Runs the `fn()` prop at `index`.
    fn call(&mut self, index: usize);
    /// The row and its key path, for row widgets.
    fn row(&self) -> (&dyn Any, &dyn Any);
    fn invalid(&self) -> bool;
    fn id(&self) -> egui::Id;
}
/// Passed to a widget's drawing function: state, theme, props and slots.
pub struct Cx<'c, S> {
    pub(super) inner: &'c mut dyn Backend<S>,
}
impl<S: 'static> Cx<'_, S> {
    /// The state, read-only: change it with [`Cx::update`].
    pub fn state(&self) -> &S {
        self.inner.state()
    }
    /// The theme passed to `View::show`.
    pub fn theme(&self) -> &Theme {
        self.inner.theme()
    }
    /// The value the template passed for prop `name`, declared with
    /// [`WidgetBuilder::prop`] or [`WidgetBuilder::model`]. `T` must be the declared type.
    ///
    /// # Panics
    /// If no such prop `name` is declared, or it is declared with another type.
    pub fn prop<T: BindingValue>(&self, name: &str) -> T {
        let index = self.declared::<T>(name, &[PropAccess::Read, PropAccess::Write]);
        T::from_value(self.inner.prop(index))
    }
    /// Writes `value` to the `&mut` prop `name`, declared with [`WidgetBuilder::model`]:
    /// the caller's binding, as an `e-model` control writes it. Writes take effect like a
    /// built-in control's, in each frame's first pass only.
    ///
    /// # Panics
    /// If no model prop `name` is declared, or it is declared with another type.
    pub fn set<T: BindingValue>(&mut self, name: &str, value: T) {
        let index = self.declared::<T>(name, &[PropAccess::Write]);
        self.inner.set(index, value.into_value());
    }
    /// Runs the caller's handler passed for the handler prop `name`, declared with
    /// [`WidgetBuilder::handler`]; an unset `Option<fn()>` runs nothing. Like `@click`, it
    /// runs after the traversal, in tree order, and only in each frame's first pass.
    ///
    /// # Panics
    /// If no handler prop `name` is declared.
    pub fn call(&mut self, name: &str) {
        let index = self.find(name, &[PropAccess::Handler]);
        if self.inner.passed(index) {
            self.inner.call(index);
        }
    }
    /// Whether the template passed a handler for the handler prop `name`: always for a
    /// `fn()`, and for an `Option<fn()>` unless it is left out or `none`. Use it to leave
    /// out what only the handler needs, such as watching for the top of a list.
    ///
    /// # Panics
    /// If no handler prop `name` is declared.
    pub fn has_handler(&self, name: &str) -> bool {
        let index = self.find(name, &[PropAccess::Handler]);
        self.inner.passed(index)
    }
    /// The index of prop `name`, which must be declared with one of `access`.
    fn find(&self, name: &str, access: &[PropAccess]) -> usize {
        let props = self.inner.props();
        let Some(index) = props
            .iter()
            .position(|p| p.name == name && access.contains(&p.access))
        else {
            let declared: Vec<&str> = props
                .iter()
                .filter(|p| access.contains(&p.access))
                .map(|p| p.name.as_str())
                .collect();
            let what = match access {
                [PropAccess::Write] => "model prop",
                [PropAccess::Handler] => "handler prop",
                _ => "prop",
            };
            panic!(
                "<{}> declares no {what} '{name}'; it declares: {}",
                self.inner.tag(),
                declared.join(", ")
            );
        };
        index
    }
    /// [`Self::find`], also checking that the prop is declared as `T`.
    fn declared<T: BindingValue>(&self, name: &str, access: &[PropAccess]) -> usize {
        let index = self.find(name, access);
        let decl = &self.inner.props()[index];
        if decl.type_id != TypeId::of::<T>() {
            panic!(
                "<{}> declares prop '{name}' as {}, but it is used as {}",
                self.inner.tag(),
                decl.type_name,
                std::any::type_name::<T>()
            );
        }
        index
    }
    /// Draws what the template put in slot `name` inside `ui`; an unfilled slot draws
    /// nothing. Each slot may be drawn once per call of the drawing function.
    ///
    /// # Panics
    /// If the slot is not declared, or is drawn twice.
    pub fn slot(&mut self, name: &str, ui: &mut egui::Ui) -> egui::Response {
        self.inner.slot(name, ui)
    }
    /// Whether the template filled slot `name`, so the widget can leave out the room
    /// around an empty one, such as the gap beside an avatar. Content under `e-if`
    /// counts only while its branch for the current values draws something.
    ///
    /// # Panics
    /// If the slot is not declared.
    pub fn has_slot(&self, name: &str) -> bool {
        self.inner.has_slot(name)
    }
    /// Whether the widget is the control of a `<field validate="...">` that shows its
    /// error, like the `invalid` that [`FormUi::field`](crate::form::FormUi::field)
    /// passes to its closure: draw the control invalid, as `text_edit` does with
    /// `Options::is_invalid`. Always `false` outside such a field.
    pub fn invalid(&self) -> bool {
        self.inner.invalid()
    }
    /// A stable id for this tag: the same every frame, unique within the View, and per row
    /// inside `e-for`, like the ids ECML gives its built-in controls. Use it, or ids
    /// derived from it, for the egui state the widget keeps.
    pub fn id(&self) -> egui::Id {
        self.inner.id()
    }
    /// Queues a change to the state. It runs after the traversal with the event handlers,
    /// in tree order, and only in each frame's first pass.
    pub fn update(&mut self, update: impl FnOnce(&mut S) + 'static) {
        self.inner.update(Box::new(update));
    }
}
/// A row widget's [`Cx`], with the row it is drawn for.
pub struct RowCx<'c, S, T, K> {
    cx: Cx<'c, S>,
    _row: PhantomData<fn(&T, &K)>,
}
impl<S: 'static, T: 'static, K: 'static> RowCx<'_, S, T, K> {
    /// The row the widget is drawn for.
    pub fn row(&self) -> &T {
        self.cx.inner.row().0.downcast_ref().expect("row type")
    }
    /// The row's key path, as the row's `.on()` handlers receive it.
    pub fn key(&self) -> &K {
        self.cx.inner.row().1.downcast_ref().expect("key type")
    }
}
impl<'c, S, T, K> std::ops::Deref for RowCx<'c, S, T, K> {
    type Target = Cx<'c, S>;
    fn deref(&self) -> &Self::Target {
        &self.cx
    }
}
impl<S, T, K> std::ops::DerefMut for RowCx<'_, S, T, K> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.cx
    }
}
