//! What `#[derive(ecml::Bind)]` and `#[ecml::bind]` implement: registering a type's marked
//! fields and methods, for the state (`Builder::derived`) and for rows of lists
//! (`RowBuilder::derived`) alike.
use super::BindingValue;
use super::builder::{
    Builder, RowAction, RowBinding, RowBuilder, RowHandler, RowValidator, downcast,
};
use super::late::{Late, LateItem, Type};
use std::{any::Any, fmt, hash::Hash};

/// A struct whose fields and methods ECML templates can use, as state or as the rows of a
/// list. Derive it with `#[derive(ecml::Bind)]`, mark the fields, and mark the methods of
/// one `impl` block under `#[ecml::bind]`; templates see nothing else. Then
/// [`Builder::derived`] registers them all, each under its own name.
///
/// ```
/// use egui_component::{ecml, icon::lucide};
///
/// #[derive(Default, ecml::Bind)]
/// #[bind(trash = lucide::TRASH)] // constants, such as icons
/// struct State {
///     #[model]
///     draft: String,
///     #[model]
///     hide_done: bool,
///     #[list(filter = Self::shows)]
///     todos: Vec<Todo>,
///     next_id: u64, // not marked, so templates do not see it
/// }
///
/// #[ecml::bind]
/// impl State {
///     #[bind]
///     fn can_add(&self) -> bool {
///         !self.draft.is_empty()
///     }
///     #[model(set = Self::set_all_done)]
///     fn all_done(&self) -> bool {
///         self.todos.iter().all(|t| t.done)
///     }
///     #[on]
///     fn add(&mut self) {
///         self.next_id += 1;
///         let title = std::mem::take(&mut self.draft);
///         self.todos.push(Todo { id: self.next_id, done: false, title });
///     }
///     #[on("todos.remove")] // `todo.remove` in the template
///     fn remove(&mut self, id: &u64) {
///         self.todos.retain(|t| t.id != *id);
///     }
///
///     // Not marked: ordinary methods.
///     fn set_all_done(&mut self, done: bool) {
///         self.todos.iter_mut().for_each(|t| t.done = done);
///     }
///     fn shows(&self, todo: &Todo) -> bool {
///         !(self.hide_done && todo.done)
///     }
/// }
///
/// #[derive(ecml::Bind)]
/// struct Todo {
///     #[key]
///     id: u64,
///     #[model]
///     done: bool,
///     #[bind]
///     title: String,
/// }
///
/// #[ecml::bind]
/// impl Todo {
///     #[on]
///     fn shout(&mut self) {
///         self.title.push('!');
///     }
/// }
///
/// let view = ecml::View::<State>::builder()
///     .derived()
///     .load(ecml::Source::inline("todos.ecml", r#"
///         <layout>
///             <text_edit e-model="draft" />
///             <button :disabled="!can_add" @click="add">Add</button>
///             <checkbox e-model="all_done">All done</checkbox>
///             <layout e-for="todo in todos" id="todo">
///                 <checkbox e-model="todo.done" />
///                 <text @click="todo.shout">{{ todo.title }}</text>
///                 <button :icon_left="trash" @click="todo.remove">Delete</button>
///             </layout>
///         </layout>"#));
/// assert!(view.is_ok());
/// ```
///
/// Marks on fields:
///
/// | Mark | Registers |
/// | --- | --- |
/// | `#[model]` | a readable and writable value; `set = f`, a `fn(&mut Self, V)`, writes it another way |
/// | `#[bind]` | a read-only value |
/// | `#[list]` | a list for `e-for`, whose rows bring their own marks; `filter = f`, a `fn(&Self, &Row) -> bool`, picks those to show |
/// | `#[key]` | nothing: it is what identifies a row, and a list's rows need one |
///
/// Marks on methods:
///
/// | Mark | On | Registers |
/// | --- | --- | --- |
/// | `#[bind]` | `fn(&self) -> V` | a computed value |
/// | `#[model(set = f)]` | `fn(&self) -> V` | a computed value that templates write with `f` |
/// | `#[on]` | `fn(&mut self)` | a handler |
/// | `#[validator]` | `fn(&self) -> Result<(), String>` | a field's validator |
///
/// A method's `self` is what its `impl` is for: in a row type's, the row. A row's method that
/// needs more than its row goes on the type holding the list, with the path to it:
///
/// | Mark | On |
/// | --- | --- |
/// | `#[bind("todos.selected")]` | `fn(&self, &Todo) -> V` |
/// | `#[on("todos.remove")]` | `fn(&mut self, &Key)` |
/// | `#[validator("todos.title_ok")]` | `fn(&self, &Todo) -> Result<(), String>` |
///
/// The state can reach rows of rows, as `"projects.tasks.remove"`, whose handler receives the
/// key path, `&(ProjectKey, TaskKey)`. A string without a list, `#[model("title")]`, is
/// another name to register a field or method under.
///
/// A list's field is a `Vec`, or anything else whose `iter()` and `iter_mut()` yield its rows.
/// For a sorted list, or rows that are not in one field, call [`Builder::list`] and give the
/// rows their marks with `|row| row.derived()`.
///
/// The derive takes structs with named fields, without generics. A list's rows need a key:
///
/// ```compile_fail
/// #[derive(egui_component::ecml::Bind)]
/// struct State { #[list] todos: Vec<Todo> }
/// #[derive(egui_component::ecml::Bind)]
/// struct Todo { #[bind] title: String }
/// ```
///
/// A value has one of ECML's [value types](BindingValue):
///
/// ```compile_fail
/// #[derive(egui_component::ecml::Bind)]
/// struct State { #[bind] size: (f32, f32) }
/// ```
///
/// A key cannot be edited, as that would make it another row:
///
/// ```compile_fail
/// #[derive(egui_component::ecml::Bind)]
/// struct Tag { #[key] #[model] name: String }
/// ```
///
/// A computed model says how it is written:
///
/// ```compile_fail
/// #[derive(egui_component::ecml::Bind)]
/// struct State { #[model] name: String }
/// #[egui_component::ecml::bind]
/// impl State { #[model] fn upper(&self) -> String { self.name.to_uppercase() } }
/// ```
///
/// A type has one `#[ecml::bind]` block, and any number of others:
///
/// ```compile_fail
/// #[derive(egui_component::ecml::Bind)]
/// struct State { #[model] name: String }
/// #[egui_component::ecml::bind]
/// impl State { #[on] fn clear(&mut self) { self.name.clear() } }
/// #[egui_component::ecml::bind]
/// impl State { #[on] fn reset(&mut self) { self.name.clear() } }
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` does not say what ECML templates can use",
    note = "add `#[derive(ecml::Bind)]` to `{Self}`, and mark its fields and its methods in an `#[ecml::bind] impl` block"
)]
pub trait Bind: Sized + 'static {
    #[doc(hidden)]
    fn register<R: Registrations<Self>>(to: R) -> R;
}

/// What identifies a row of a list. `#[derive(ecml::Bind)]` implements it for a struct with
/// a `#[key]` field; implement it yourself for a key made of several fields.
#[diagnostic::on_unimplemented(
    message = "rows of an ECML list need a key, and `{Self}` has none",
    note = "mark the field of `{Self}` that identifies a row with `#[key]`, next to `#[derive(ecml::Bind)]`"
)]
pub trait Row: 'static {
    type Key: Clone + Eq + Hash + fmt::Debug + 'static;
    fn key(&self) -> Self::Key;
}

/// What the derive calls when a type has no `#[ecml::bind]` block: the block defines an
/// associated function of this name, which Rust picks over a trait's.
#[doc(hidden)]
pub trait NoMethods: Sized {
    fn __ecml_bind_block<R>(to: R) -> R {
        to
    }
}
impl<T> NoMethods for T {}

/// Where the marks of `T` are registered: on a state's builder or a row's.
#[doc(hidden)]
pub trait Registrations<T: 'static>: Sized {
    fn add_model<V: BindingValue>(
        self,
        name: &str,
        get: impl Fn(&T) -> V + 'static,
        set: impl Fn(&mut T, V) + 'static,
    ) -> Self;
    fn add_bind<V: BindingValue>(self, name: &str, get: impl Fn(&T) -> V + 'static) -> Self;
    fn add_list<I: Row + Bind>(
        self,
        name: &str,
        read: impl for<'a> Fn(&'a T) -> Box<dyn Iterator<Item = &'a I> + 'a> + 'static,
        write: impl for<'a> Fn(&'a mut T) -> Box<dyn Iterator<Item = &'a mut I> + 'a> + 'static,
        filter: impl Fn(&T, &I) -> bool + Copy + 'static,
    ) -> Self;
    fn add_on(self, name: &str, handler: impl Fn(&mut T) + 'static) -> Self;
    fn add_validator(self, name: &str, check: impl Fn(&T) -> Result<(), String> + 'static) -> Self;
    // For rows of the lists `T` holds, named by path.
    fn add_row_bind<I: 'static, V: BindingValue>(
        self,
        path: &str,
        get: impl Fn(&T, &I) -> V + 'static,
    ) -> Self;
    fn add_row_on<K: 'static>(self, path: &str, handler: impl Fn(&mut T, &K) + 'static) -> Self;
    fn add_row_validator<I: 'static>(
        self,
        path: &str,
        check: impl Fn(&T, &I) -> Result<(), String> + 'static,
    ) -> Self;
}
/// The last segment of a path.
fn last(path: &str) -> String {
    path.rsplit('.').next().unwrap_or(path).to_owned()
}
fn downcast_mut<T: 'static>(value: &mut dyn Any) -> &mut T {
    value.downcast_mut().expect("validated row type")
}
impl<S: 'static> Registrations<S> for Builder<S> {
    fn add_model<V: BindingValue>(
        self,
        name: &str,
        get: impl Fn(&S) -> V + 'static,
        set: impl Fn(&mut S, V) + 'static,
    ) -> Self {
        self.model(name, get, set)
    }
    fn add_bind<V: BindingValue>(self, name: &str, get: impl Fn(&S) -> V + 'static) -> Self {
        self.bind(name, get)
    }
    fn add_list<I: Row + Bind>(
        self,
        name: &str,
        read: impl for<'a> Fn(&'a S) -> Box<dyn Iterator<Item = &'a I> + 'a> + 'static,
        write: impl for<'a> Fn(&'a mut S) -> Box<dyn Iterator<Item = &'a mut I> + 'a> + 'static,
        filter: impl Fn(&S, &I) -> bool + Copy + 'static,
    ) -> Self {
        self.list(
            name,
            move |s| Box::new(read(s).filter(move |row| filter(s, row))),
            move |s, key| write(s).find(|row| row.key() == *key),
            I::key,
            RowBuilder::derived,
        )
    }
    fn add_on(self, name: &str, handler: impl Fn(&mut S) + 'static) -> Self {
        self.on(name, handler)
    }
    fn add_validator(self, name: &str, check: impl Fn(&S) -> Result<(), String> + 'static) -> Self {
        self.validator(name, check)
    }
    fn add_row_bind<I: 'static, V: BindingValue>(
        mut self,
        path: &str,
        get: impl Fn(&S, &I) -> V + 'static,
    ) -> Self {
        let binding = RowBinding {
            name: last(path),
            kind: V::KIND,
            optional: V::OPTIONAL,
            get: Box::new(move |s, row| get(s, downcast(row.item)).into_value()),
            set: None,
        };
        self.late.push(Late {
            path: path.into(),
            item: LateItem::Binding(binding, Type::of::<I>()),
            of: Type::of::<S>(),
        });
        self
    }
    fn add_row_on<K: 'static>(
        mut self,
        path: &str,
        handler: impl Fn(&mut S, &K) + 'static,
    ) -> Self {
        let action = RowAction {
            name: last(path),
            handler: RowHandler::State(Box::new(move |s, key| handler(s, downcast(key)))),
        };
        self.late.push(Late {
            path: path.into(),
            item: LateItem::Action(action, Type::of::<K>()),
            of: Type::of::<S>(),
        });
        self
    }
    fn add_row_validator<I: 'static>(
        mut self,
        path: &str,
        check: impl Fn(&S, &I) -> Result<(), String> + 'static,
    ) -> Self {
        let validator = RowValidator {
            name: last(path),
            check: Box::new(move |s, row| check(s, downcast(row.item))),
        };
        self.late.push(Late {
            path: path.into(),
            item: LateItem::Validator(validator, Type::of::<I>()),
            of: Type::of::<S>(),
        });
        self
    }
}
impl<S: 'static, T: 'static, K: Clone + 'static> Registrations<T> for RowBuilder<S, T, K> {
    fn add_model<V: BindingValue>(
        self,
        name: &str,
        get: impl Fn(&T) -> V + 'static,
        set: impl Fn(&mut T, V) + 'static,
    ) -> Self {
        self.model(name, get, set)
    }
    fn add_bind<V: BindingValue>(self, name: &str, get: impl Fn(&T) -> V + 'static) -> Self {
        self.bind(name, move |_, row| get(row))
    }
    fn add_list<I: Row + Bind>(
        self,
        name: &str,
        read: impl for<'a> Fn(&'a T) -> Box<dyn Iterator<Item = &'a I> + 'a> + 'static,
        write: impl for<'a> Fn(&'a mut T) -> Box<dyn Iterator<Item = &'a mut I> + 'a> + 'static,
        filter: impl Fn(&T, &I) -> bool + Copy + 'static,
    ) -> Self {
        self.list(
            name,
            move |_, row| Box::new(read(row).filter(move |child| filter(row, child))),
            move |row, key| write(row).find(|child| child.key() == *key),
            I::key,
            RowBuilder::derived,
        )
    }
    fn add_on(mut self, name: &str, handler: impl Fn(&mut T) + 'static) -> Self {
        self.actions.push(RowAction {
            name: name.into(),
            handler: RowHandler::Row(Box::new(move |row| handler(downcast_mut(row)))),
        });
        self
    }
    fn add_validator(self, name: &str, check: impl Fn(&T) -> Result<(), String> + 'static) -> Self {
        self.validator(name, move |_, row| check(row))
    }
    fn add_row_bind<I: 'static, V: BindingValue>(
        mut self,
        path: &str,
        get: impl Fn(&T, &I) -> V + 'static,
    ) -> Self {
        let binding = RowBinding {
            name: last(path),
            kind: V::KIND,
            optional: V::OPTIONAL,
            get: Box::new(move |_, row| get(downcast(row.parent), downcast(row.item)).into_value()),
            set: None,
        };
        self.late.push(Late {
            path: path.into(),
            item: LateItem::Binding(binding, Type::of::<I>()),
            of: Type::of::<T>(),
        });
        self
    }
    fn add_row_on<C: 'static>(
        mut self,
        path: &str,
        handler: impl Fn(&mut T, &C) + 'static,
    ) -> Self {
        let action = RowAction {
            name: last(path),
            handler: RowHandler::Parent(Box::new(move |row, key| {
                handler(downcast_mut(row), downcast(key))
            })),
        };
        self.late.push(Late {
            path: path.into(),
            item: LateItem::Action(action, Type::of::<C>()),
            of: Type::of::<T>(),
        });
        self
    }
    fn add_row_validator<I: 'static>(
        mut self,
        path: &str,
        check: impl Fn(&T, &I) -> Result<(), String> + 'static,
    ) -> Self {
        let validator = RowValidator {
            name: last(path),
            check: Box::new(move |_, row| check(downcast(row.parent), downcast(row.item))),
        };
        self.late.push(Late {
            path: path.into(),
            item: LateItem::Validator(validator, Type::of::<I>()),
            of: Type::of::<T>(),
        });
        self
    }
}
