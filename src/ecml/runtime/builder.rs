//! Registrations: bindings, handlers, lists and widgets, and the builders that collect them.
use super::late::{Late, RowType};
use super::{Bind, BindingValue, Value, ValueKind};
use crate::ecml::package::Package;
use crate::ecml::widget::{RowWidgetBuilder, Widget, WidgetBuilder};
use std::{any::Any, collections::HashSet, fmt, hash::Hash, marker::PhantomData, rc::Rc};

type Getter<S> = Box<dyn Fn(&S) -> Value>;
type Setter<S> = Box<dyn Fn(&mut S, Value)>;
type Handler<S> = Box<dyn FnMut(&mut S)>;
pub(in crate::ecml) struct Binding<S> {
    pub(in crate::ecml) name: String,
    pub(in crate::ecml) kind: ValueKind,
    pub(in crate::ecml) optional: bool,
    pub(super) get: Getter<S>,
    pub(in crate::ecml) set: Option<Setter<S>>,
}
pub(in crate::ecml) struct Action<S> {
    pub(in crate::ecml) name: String,
    pub(super) handler: Handler<S>,
}
type Check<S> = Box<dyn Fn(&S) -> Result<(), String>>;
type RowCheck<S> = Box<dyn Fn(&S, RowRef) -> Result<(), String>>;
/// A validator for `<field validate="name">`: the field's error, if any.
pub(in crate::ecml) struct Validator<S> {
    pub(in crate::ecml) name: String,
    pub(super) check: Check<S>,
}
pub(in crate::ecml) struct RowValidator<S> {
    pub(in crate::ecml) name: String,
    pub(super) check: RowCheck<S>,
}
/// A row being drawn, type-erased, and what its list is in: another row, or the state.
#[derive(Clone, Copy)]
pub(super) struct RowRef<'a> {
    pub(super) item: &'a dyn Any,
    pub(super) parent: &'a dyn Any,
}
/// A row's key, type-erased so loops of different row and key types share one runtime.
/// `own` locates the row in its parent; `path` is what row handlers receive.
#[derive(Clone)]
pub(super) struct RowKey {
    pub(super) own: Rc<dyn Any>,
    pub(super) path: Rc<dyn Any>,
    /// The row's identity; tests use it to find a row's responses.
    #[cfg(test)]
    pub(super) id: egui::Id,
}
/// Rows of a list for one parent (the state for root lists, else the parent row and its
/// key path): calls back once per unique key and returns the first duplicate key, if any.
/// Each call gets the row's identity and makes its full key only if asked, so a row a
/// `<virtual_list>` skips costs no allocation.
type Rows<S> = Box<
    dyn for<'s> Fn(
        &'s S,
        &'s dyn Any,
        Option<&dyn Any>,
        &mut dyn FnMut(&'s dyn Any, egui::Id, &dyn Fn() -> RowKey),
    ) -> Option<String>,
>;
/// Locates a row by its own key in its parent (the state, or the parent row).
type Find = Box<dyn for<'s> Fn(&'s mut dyn Any, &dyn Any) -> Option<&'s mut dyn Any>>;
type RowGetter<S> = Box<dyn Fn(&S, RowRef) -> Value>;
type RowSetter = Box<dyn Fn(&mut dyn Any, Value)>;
type StateHandler<S> = Box<dyn FnMut(&mut S, &dyn Any)>;
type OwnHandler = Box<dyn FnMut(&mut dyn Any)>;
type ParentHandler = Box<dyn FnMut(&mut dyn Any, &dyn Any)>;
/// A row handler, by what it changes.
pub(super) enum RowHandler<S> {
    /// The state; it is given the row's key path.
    State(StateHandler<S>),
    /// The row itself.
    Row(OwnHandler),
    /// The row that the row's list is in; it is given the row's own key.
    Parent(ParentHandler),
}
pub(in crate::ecml) struct RowBinding<S> {
    pub(in crate::ecml) name: String,
    pub(in crate::ecml) kind: ValueKind,
    pub(in crate::ecml) optional: bool,
    pub(super) get: RowGetter<S>,
    pub(in crate::ecml) set: Option<RowSetter>,
}
pub(in crate::ecml) struct RowAction<S> {
    pub(in crate::ecml) name: String,
    pub(super) handler: RowHandler<S>,
}
pub(in crate::ecml) struct List<S> {
    pub(in crate::ecml) name: String,
    pub(in crate::ecml) bindings: Vec<RowBinding<S>>,
    pub(in crate::ecml) actions: Vec<RowAction<S>>,
    pub(in crate::ecml) validators: Vec<RowValidator<S>>,
    /// Child lists of each row, reached as `e-for="item in alias.name"`.
    pub(in crate::ecml) lists: Vec<List<S>>,
    /// Row widgets, drawn as `<x-alias.name>`.
    pub(in crate::ecml) widgets: Vec<Widget<S>>,
    pub(super) rows: Rows<S>,
    pub(super) find: Find,
    /// What `late` registrations on this list are checked against.
    pub(super) row_type: RowType,
    /// Registrations for rows of this list's own child lists, made on its row type.
    pub(super) late: Vec<Late<S>>,
}
impl<S: 'static> List<S> {
    /// Erases a list whose rows `T` live in a parent `P` and are handled with key path `Path`.
    fn new<P: 'static, T: 'static, K: Clone + Eq + Hash + fmt::Debug + 'static, Path: 'static>(
        name: String,
        read: impl for<'a> Fn(&'a S, &'a P) -> Box<dyn Iterator<Item = &'a T> + 'a> + 'static,
        find: impl for<'a, 'b> Fn(&'a mut P, &'b K) -> Option<&'a mut T> + 'static,
        key: impl Fn(&T) -> K + 'static,
        path: impl Fn(Option<&dyn Any>, &K) -> Path + 'static,
        row: RowBuilder<S, T, Path>,
    ) -> Self {
        Self {
            name,
            bindings: row.bindings,
            actions: row.actions,
            validators: row.validators,
            lists: row.lists,
            widgets: row.widgets,
            row_type: RowType::of::<T, K, Path>(),
            late: row.late,
            rows: Box::new(move |s, parent, parent_path, each| {
                // Duplicates are checked among the rows of one parent only.
                let mut seen = HashSet::new();
                let mut duplicate = None;
                for item in read(s, downcast(parent)) {
                    let k = key(item);
                    if seen.contains(&k) {
                        duplicate.get_or_insert_with(|| format!("{k:?}"));
                        continue;
                    }
                    let id = egui::Id::unique(&k);
                    let row = || RowKey {
                        #[cfg(test)]
                        id,
                        path: Rc::new(path(parent_path, &k)),
                        own: Rc::new(k.clone()),
                    };
                    each(item, id, &row);
                    seen.insert(k);
                }
                duplicate
            }),
            find: Box::new(move |parent, k| {
                find(
                    parent.downcast_mut().expect("validated parent type"),
                    downcast(k),
                )
                .map(|t| t as &mut dyn Any)
            }),
        }
    }
}
pub(super) fn list_at<'a, S>(lists: &'a [List<S>], path: &[usize]) -> &'a List<S> {
    let (first, rest) = path.split_first().expect("nonempty list path");
    rest.iter().fold(&lists[*first], |list, i| &list.lists[*i])
}
/// Registrations for one row of a list, reached in templates as `alias.name`. `K` is the
/// key path row handlers receive: the key for root lists, `(ParentPath, Key)` for child lists.
pub struct RowBuilder<S, T, K> {
    pub(super) bindings: Vec<RowBinding<S>>,
    pub(super) actions: Vec<RowAction<S>>,
    pub(super) validators: Vec<RowValidator<S>>,
    pub(super) lists: Vec<List<S>>,
    pub(super) widgets: Vec<Widget<S>>,
    pub(super) late: Vec<Late<S>>,
    _row: PhantomData<fn(&T, &K)>,
}
impl<S, T, K> RowBuilder<S, T, K> {
    fn new() -> Self {
        Self {
            bindings: vec![],
            actions: vec![],
            validators: vec![],
            lists: vec![],
            widgets: vec![],
            late: vec![],
            _row: PhantomData,
        }
    }
}
impl<S: 'static, T: 'static, K: 'static> RowBuilder<S, T, K> {
    /// Registers everything the row type marks for `#[derive(ecml::Bind)]`; see [`Bind`].
    /// The rows of a `#[list]` field have it already.
    pub fn derived(self) -> Self
    where
        T: Bind,
        K: Clone,
    {
        T::register(self)
    }
    /// A writable row value. The getter returns the value (clone a field, or compute it);
    /// the setter receives only the row.
    pub fn model<V: BindingValue>(
        mut self,
        name: impl Into<String>,
        get: impl Fn(&T) -> V + 'static,
        set: impl Fn(&mut T, V) + 'static,
    ) -> Self {
        self.bindings.push(RowBinding {
            name: name.into(),
            kind: V::KIND,
            optional: V::OPTIONAL,
            get: Box::new(move |_, row| get(downcast(row.item)).into_value()),
            set: Some(Box::new(move |row, v| {
                set(row.downcast_mut().expect("row type"), V::from_value(v))
            })),
        });
        self
    }
    /// A read-only row value, which may also depend on the whole state.
    pub fn bind<V: BindingValue>(
        mut self,
        name: impl Into<String>,
        get: impl Fn(&S, &T) -> V + 'static,
    ) -> Self {
        self.bindings.push(RowBinding {
            name: name.into(),
            kind: V::KIND,
            optional: V::OPTIONAL,
            get: Box::new(move |s, row| get(s, downcast(row.item)).into_value()),
            set: None,
        });
        self
    }
    /// A child list of each row, for `e-for="item in alias.name"`. `read` receives the
    /// parent row, and `find` locates a child by its own key in the mutable parent row.
    /// Child rows are handled with the key path `(K, IK)`.
    pub fn list<I: 'static, IK: Clone + Eq + Hash + fmt::Debug + 'static>(
        mut self,
        name: impl Into<String>,
        read: impl for<'a> Fn(&'a S, &'a T) -> Box<dyn Iterator<Item = &'a I> + 'a> + 'static,
        find: impl for<'a, 'b> Fn(&'a mut T, &'b IK) -> Option<&'a mut I> + 'static,
        key: impl Fn(&I) -> IK + 'static,
        rows: impl FnOnce(RowBuilder<S, I, (K, IK)>) -> RowBuilder<S, I, (K, IK)>,
    ) -> Self
    where
        K: Clone,
    {
        self.lists.push(List::new(
            name.into(),
            read,
            find,
            key,
            |parent: Option<&dyn Any>, k: &IK| {
                let parent: &K = downcast(parent.expect("child rows have a parent"));
                (parent.clone(), k.clone())
            },
            rows(RowBuilder::new()),
        ));
        self
    }
    /// A row widget, drawn as `<x-alias.name>` inside the loop; its drawing function also
    /// receives the row and its key path. See [`Builder::widget`].
    pub fn widget(
        mut self,
        name: impl Into<String>,
        declare: impl FnOnce(RowWidgetBuilder<S, T, K>) -> Widget<S>,
    ) -> Self {
        self.widgets
            .push(declare(RowWidgetBuilder::new()).named(name.into()));
        self
    }
    /// A row handler; it receives the key path of the row whose control was clicked.
    pub fn on(
        mut self,
        name: impl Into<String>,
        mut handler: impl FnMut(&mut S, &K) + 'static,
    ) -> Self {
        self.actions.push(RowAction {
            name: name.into(),
            handler: RowHandler::State(Box::new(move |s, key| handler(s, downcast(key)))),
        });
        self
    }
    /// A row validator for `<field validate="alias.name">` inside the loop; see
    /// [`Builder::validator`]. It also receives the whole state.
    pub fn validator(
        mut self,
        name: impl Into<String>,
        check: impl Fn(&S, &T) -> Result<(), String> + 'static,
    ) -> Self {
        self.validators.push(RowValidator {
            name: name.into(),
            check: Box::new(move |s, row| check(s, downcast(row.item))),
        });
        self
    }
}
pub(super) fn downcast<T: 'static>(value: &dyn Any) -> &T {
    value.downcast_ref().expect("validated row type")
}
pub struct Builder<S> {
    pub(super) bindings: Vec<Binding<S>>,
    pub(super) actions: Vec<Action<S>>,
    pub(super) validators: Vec<Validator<S>>,
    pub(super) lists: Vec<List<S>>,
    pub(super) widgets: Vec<Widget<S>>,
    pub(super) packages: Vec<Package<S>>,
    pub(super) enums: Vec<&'static super::EnumInfo>,
    pub(super) late: Vec<Late<S>>,
    pub(super) error_window: bool,
    /// Markdown elements drawn by ECML components, for `load_markdown`.
    #[cfg(feature = "markdown")]
    pub(super) markdown_elements: Vec<(crate::markdown::ElementKind, super::Source)>,
    #[cfg(feature = "markdown")]
    pub(super) markdown_options: crate::markdown::Options,
}
impl<S: 'static> Builder<S> {
    /// Registers everything the state type marks for `#[derive(ecml::Bind)]`: its fields and
    /// the methods of its `#[ecml::bind]` block, and those of its lists' rows. See [`Bind`].
    pub fn derived(self) -> Self
    where
        S: Bind,
    {
        S::register(self)
    }
    /// A readable and writable value for `e-model`. The getter returns the value: clone a
    /// field, or compute one (such as "all done", with a setter that applies it to all).
    pub fn model<T: BindingValue>(
        mut self,
        name: impl Into<String>,
        get: impl Fn(&S) -> T + 'static,
        set: impl Fn(&mut S, T) + 'static,
    ) -> Self {
        self.bindings.push(Binding {
            name: name.into(),
            kind: T::KIND,
            optional: T::OPTIONAL,
            get: Box::new(move |s| get(s).into_value()),
            set: Some(Box::new(move |s, v| set(s, T::from_value(v)))),
        });
        self
    }
    pub fn bind<T: BindingValue>(
        mut self,
        name: impl Into<String>,
        get: impl Fn(&S) -> T + 'static,
    ) -> Self {
        self.bindings.push(Binding {
            name: name.into(),
            kind: T::KIND,
            optional: T::OPTIONAL,
            get: Box::new(move |s| get(s).into_value()),
            set: None,
        });
        self
    }
    pub fn on(mut self, name: impl Into<String>, handler: impl FnMut(&mut S) + 'static) -> Self {
        self.actions.push(Action {
            name: name.into(),
            handler: Box::new(handler),
        });
        self
    }
    /// A validator for `<field validate="name">` inside a `<form>`, like the
    /// closure of [`FormField::validate`](crate::form::FormField::validate): `Err`
    /// holds the message the field shows. It reads the whole state, so it can
    /// compare fields, and runs every pass, so it must not have side effects.
    pub fn validator(
        mut self,
        name: impl Into<String>,
        check: impl Fn(&S) -> Result<(), String> + 'static,
    ) -> Self {
        self.validators.push(Validator {
            name: name.into(),
            check: Box::new(check),
        });
        self
    }
    /// A list for `e-for="alias in name"`. `read` yields the rows to show, in order (filter
    /// and sort in Rust). `find` locates a row by key for model writes; `None` drops the
    /// write. `key` identifies rows, so focus and editing state follow the row, not its
    /// position. Only the first row for each key is shown; duplicates are reported.
    pub fn list<T: 'static, K: Clone + Eq + Hash + fmt::Debug + 'static>(
        mut self,
        name: impl Into<String>,
        read: impl for<'a> Fn(&'a S) -> Box<dyn Iterator<Item = &'a T> + 'a> + 'static,
        find: impl for<'a, 'b> Fn(&'a mut S, &'b K) -> Option<&'a mut T> + 'static,
        key: impl Fn(&T) -> K + 'static,
        rows: impl FnOnce(RowBuilder<S, T, K>) -> RowBuilder<S, T, K>,
    ) -> Self {
        self.lists.push(List::new(
            name.into(),
            move |s, _: &S| read(s),
            find,
            key,
            |_, k: &K| k.clone(),
            rows(RowBuilder::new()),
        ));
        self
    }
    /// A Rust widget, drawn as `<x-name>`: egui code for anything ECML has no tag for.
    /// `declare` names its props and slots and gives the drawing function, which reads
    /// state through [`Cx`](crate::ecml::Cx) and returns the Response it drew.
    pub fn widget(
        mut self,
        name: impl Into<String>,
        declare: impl FnOnce(WidgetBuilder<S>) -> Widget<S>,
    ) -> Self {
        self.widgets
            .push(declare(WidgetBuilder::new()).named(name.into()));
        self
    }
    /// An enum the application's templates name as a type and write as `Type::Variant`,
    /// such as `status == Status::Published`. Derive [`ecml::Enum`](crate::ecml::Enum)
    /// for it. Every enum a binding, list or widget uses is registered here.
    pub fn enum_type<T: super::Enum>(mut self) -> Self {
        self.enums.push(T::INFO);
        self
    }
    /// A package whose files the application's templates import as
    /// `import Name from "package/path.ecml"`, usually `.package(egcpkg_name::package())`.
    /// Its dependencies come with it, once however many packages need them.
    pub fn package(mut self, package: Package<S>) -> Self {
        self.packages.push(package);
        self
    }
    /// Whether `show` draws the built-in floating window for replacement errors (default
    /// `true`). Disable it to present [`View::last_error`](crate::ecml::View::last_error) in your own UI instead.
    pub fn error_window(mut self, show: bool) -> Self {
        self.error_window = show;
        self
    }
}
