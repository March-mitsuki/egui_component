//! Rust widgets: application egui code registered with `.widget(name, ...)` and drawn from
//! templates as `<x-name>` (or `<x-alias.name>` for a row widget).
use super::{BindingValue, Value, ValueKind};
use crate::theme::Theme;
use std::{
    any::{Any, TypeId},
    marker::PhantomData,
};

/// A declared prop: what templates may pass, and the exact Rust type `Cx::prop` reads.
pub(super) struct PropDecl {
    pub(super) name: String,
    pub(super) kind: ValueKind,
    pub(super) optional: bool,
    type_id: TypeId,
    type_name: &'static str,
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
    fn prop<T: BindingValue>(&mut self, name: String) {
        self.props.push(PropDecl {
            name,
            kind: T::KIND,
            optional: T::OPTIONAL,
            type_id: TypeId::of::<T>(),
            type_name: std::any::type_name::<T>(),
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
        self.decl.prop::<T>(name.into());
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
        self.decl.prop::<V>(name.into());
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
    fn update(&mut self, update: Box<dyn FnOnce(&mut S)>);
    /// The row and its key path, for row widgets.
    fn row(&self) -> (&dyn Any, &dyn Any);
    fn invalid(&self) -> bool;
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
    /// The value the template passed for prop `name`. `T` must be the declared type.
    ///
    /// # Panics
    /// If no prop `name` is declared, or it is declared with another type.
    pub fn prop<T: BindingValue>(&self, name: &str) -> T {
        let props = self.inner.props();
        let Some(index) = props.iter().position(|p| p.name == name) else {
            let declared: Vec<&str> = props.iter().map(|p| p.name.as_str()).collect();
            panic!(
                "<{}> declares no prop '{name}'; it declares: {}",
                self.inner.tag(),
                declared.join(", ")
            );
        };
        let decl = &props[index];
        if decl.type_id != TypeId::of::<T>() {
            panic!(
                "<{}> declares prop '{name}' as {}, but it is read as {}",
                self.inner.tag(),
                decl.type_name,
                std::any::type_name::<T>()
            );
        }
        T::from_value(self.inner.prop(index))
    }
    /// Draws what the template put in slot `name` inside `ui`; an unfilled slot draws
    /// nothing. Each slot may be drawn once per call of the drawing function.
    ///
    /// # Panics
    /// If the slot is not declared, or is drawn twice.
    pub fn slot(&mut self, name: &str, ui: &mut egui::Ui) -> egui::Response {
        self.inner.slot(name, ui)
    }
    /// Queues a change to the state. It runs after the traversal with the event handlers,
    /// in tree order, and only in each frame's first pass.
    /// Whether the widget is the control of a `<field validate="...">` that shows its
    /// error, like the `invalid` that [`FormUi::field`](crate::form::FormUi::field)
    /// passes to its closure: draw the control invalid, as `text_edit` does with
    /// `Options::is_invalid`. Always `false` outside such a field.
    pub fn invalid(&self) -> bool {
        self.inner.invalid()
    }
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
