//! Experimental, typed ECML interpreter. See `examples/ecml_hello_world` for its deliberately small grammar.
//!
//! Component tags use the exact names of `components` modules; `layout` is built in. A View is one mounted UI instance:
//! show it once per pass, in one egui Context/viewport. Use separate Views for two mounts.
//! Setters must only assign state; external effects belong in handlers. Each frame's first
//! show submits edits immediately and then handlers in tree order. Later passes render the
//! resulting state without resubmitting interactions. This is not rollback/transaction semantics.
use super::Source;
use super::template::{
    BoolExpr, Expr, Float, FrameStyle, Kind, ModalKind, ModalNode, Node, Num, OptIcon, OptText,
    Ref, Sides, TextExpr, TextPart, TextSize, TextStyle, WidgetProp,
};
use super::widget::{Backend, Cx, PropDecl, RowWidgetBuilder, Widget, WidgetBuilder};
use super::{source, template};
use crate::{
    components::{
        button, card, checkbox, dialog, drawer, field, icon, icon_button, modal, progress,
        scroll_area, segmented_control, select, separator, slider, switch, text, text_edit,
        tooltip,
    },
    theme::Theme,
};
use std::{
    any::Any,
    collections::{HashMap, HashSet},
    fmt,
    hash::Hash,
    marker::PhantomData,
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub message: String,
}
impl Error {
    pub(super) fn at(file: &str, source: &str, offset: usize, message: impl Into<String>) -> Self {
        let before = &source[..offset.min(source.len())];
        Self {
            file: file.into(),
            line: before.bytes().filter(|b| *b == b'\n').count() + 1,
            column: before.rsplit('\n').next().unwrap_or("").chars().count() + 1,
            message: message.into(),
        }
    }
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}:{}: {}",
            self.file, self.line, self.column, self.message
        )
    }
}
impl std::error::Error for Error {}

/// The Rust type of a registration. Templates check it exactly, as Rust does: an
/// attribute that takes `i8` accepts only an `i8` binding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueKind {
    String,
    Bool,
    I8,
    U8,
    I32,
    I64,
    F32,
    /// An image for icon attributes such as button's `:icon_left`; never shown as text.
    Icon,
}
impl fmt::Display for ValueKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::String => "String",
            Self::Bool => "bool",
            Self::I8 => "i8",
            Self::U8 => "u8",
            Self::I32 => "i32",
            Self::I64 => "i64",
            Self::F32 => "f32",
            Self::Icon => "icon",
        })
    }
}
#[derive(Clone, Debug)]
pub enum Value {
    String(String),
    Bool(bool),
    I8(i8),
    U8(u8),
    I32(i32),
    I64(i64),
    F32(f32),
    Icon(egui::ImageSource<'static>),
    /// An `Option<T>` binding that holds no value; only optional attributes accept one.
    None,
}
/// Icons compare by URI, as egui loads them; textures without one are never equal.
impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::String(a), Self::String(b)) => a == b,
            (Self::Bool(a), Self::Bool(b)) => a == b,
            (Self::I8(a), Self::I8(b)) => a == b,
            (Self::U8(a), Self::U8(b)) => a == b,
            (Self::I32(a), Self::I32(b)) => a == b,
            (Self::I64(a), Self::I64(b)) => a == b,
            (Self::F32(a), Self::F32(b)) => a == b,
            (Self::Icon(a), Self::Icon(b)) => a.uri().is_some() && a.uri() == b.uri(),
            (Self::None, Self::None) => true,
            _ => false,
        }
    }
}
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::String(v) => v.fmt(f),
            Self::Bool(v) => v.fmt(f),
            Self::I8(v) => v.fmt(f),
            Self::U8(v) => v.fmt(f),
            Self::I32(v) => v.fmt(f),
            Self::I64(v) => v.fmt(f),
            Self::F32(v) => v.fmt(f),
            Self::Icon(v) => write!(f, "<icon {}>", v.uri().unwrap_or("texture")),
            Self::None => f.write_str("none"),
        }
    }
}
mod sealed {
    pub trait Sealed {}
    /// The value types themselves, which `Option` may wrap once.
    pub trait Plain {}
}
/// The prototype accepts String, bool, i8, u8, i32, i64, f32 and
/// `egui::ImageSource<'static>` (icons, such as `icon::lucide::HEART`), and `Option` of
/// any of them. Each keeps its own type: there are no coercions, so a numeric attribute
/// takes only its egui field's type. An `Option` binding is accepted only where the
/// attribute itself is optional, and `None` means the attribute is not written.
pub trait BindingValue: sealed::Sealed + Sized + 'static {
    const KIND: ValueKind;
    /// Whether this is an `Option`, which only optional attributes accept.
    const OPTIONAL: bool = false;
    fn into_value(self) -> Value;
    fn from_value(value: Value) -> Self;
}
impl<T: BindingValue + sealed::Plain> sealed::Sealed for Option<T> {}
impl<T: BindingValue + sealed::Plain> BindingValue for Option<T> {
    const KIND: ValueKind = T::KIND;
    const OPTIONAL: bool = true;
    fn into_value(self) -> Value {
        self.map_or(Value::None, T::into_value)
    }
    fn from_value(value: Value) -> Self {
        match value {
            Value::None => None,
            value => Some(T::from_value(value)),
        }
    }
}
macro_rules! value_type {
    ($ty:ty, $kind:ident) => {
        impl sealed::Sealed for $ty {}
        impl sealed::Plain for $ty {}
        impl BindingValue for $ty {
            const KIND: ValueKind = ValueKind::$kind;
            fn into_value(self) -> Value {
                Value::$kind(self)
            }
            fn from_value(value: Value) -> Self {
                match value {
                    Value::$kind(v) => v,
                    _ => unreachable!("validated binding type"),
                }
            }
        }
    };
}
value_type!(String, String);
value_type!(bool, Bool);
value_type!(i8, I8);
value_type!(u8, U8);
value_type!(i32, I32);
value_type!(i64, I64);
value_type!(f32, F32);
value_type!(egui::ImageSource<'static>, Icon);

type Getter<S> = Box<dyn Fn(&S) -> Value>;
type Setter<S> = Box<dyn Fn(&mut S, Value)>;
type Handler<S> = Box<dyn FnMut(&mut S)>;
pub(super) struct Binding<S> {
    pub(super) name: String,
    pub(super) kind: ValueKind,
    pub(super) optional: bool,
    get: Getter<S>,
    pub(super) set: Option<Setter<S>>,
}
pub(super) struct Action<S> {
    pub(super) name: String,
    handler: Handler<S>,
}
/// A row's key, type-erased so loops of different row and key types share one runtime.
/// `own` locates the row in its parent; `path` is what row handlers receive.
#[derive(Clone)]
struct RowKey {
    own: Rc<dyn Any>,
    path: Rc<dyn Any>,
    id: egui::Id,
}
/// Rows of a list for one parent (the state for root lists, else the parent row and its
/// key path): calls back once per unique key and returns the first duplicate key, if any.
type Rows<S> = Box<
    dyn for<'s> Fn(
        &'s S,
        &'s dyn Any,
        Option<&dyn Any>,
        &mut dyn FnMut(&'s dyn Any, RowKey),
    ) -> Option<String>,
>;
/// Locates a row by its own key in its parent (the state, or the parent row).
type Find = Box<dyn for<'s> Fn(&'s mut dyn Any, &dyn Any) -> Option<&'s mut dyn Any>>;
type RowGetter<S> = Box<dyn Fn(&S, &dyn Any) -> Value>;
type RowSetter = Box<dyn Fn(&mut dyn Any, Value)>;
type RowHandler<S> = Box<dyn FnMut(&mut S, &dyn Any)>;
pub(super) struct RowBinding<S> {
    pub(super) name: String,
    pub(super) kind: ValueKind,
    pub(super) optional: bool,
    get: RowGetter<S>,
    pub(super) set: Option<RowSetter>,
}
pub(super) struct RowAction<S> {
    pub(super) name: String,
    handler: RowHandler<S>,
}
pub(super) struct List<S> {
    pub(super) name: String,
    pub(super) bindings: Vec<RowBinding<S>>,
    pub(super) actions: Vec<RowAction<S>>,
    /// Child lists of each row, reached as `e-for="item in alias.name"`.
    pub(super) lists: Vec<List<S>>,
    /// Row widgets, drawn as `<x-alias.name>`.
    pub(super) widgets: Vec<Widget<S>>,
    rows: Rows<S>,
    find: Find,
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
            lists: row.lists,
            widgets: row.widgets,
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
                    let row = RowKey {
                        id: egui::Id::unique(&k),
                        path: Rc::new(path(parent_path, &k)),
                        own: Rc::new(k.clone()),
                    };
                    seen.insert(k);
                    each(item, row);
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
fn list_at<'a, S>(lists: &'a [List<S>], path: &[usize]) -> &'a List<S> {
    let (first, rest) = path.split_first().expect("nonempty list path");
    rest.iter().fold(&lists[*first], |list, i| &list.lists[*i])
}
/// Registrations for one row of a list, reached in templates as `alias.name`. `K` is the
/// key path row handlers receive: the key for root lists, `(ParentPath, Key)` for child lists.
pub struct RowBuilder<S, T, K> {
    bindings: Vec<RowBinding<S>>,
    actions: Vec<RowAction<S>>,
    lists: Vec<List<S>>,
    widgets: Vec<Widget<S>>,
    _row: PhantomData<fn(&T, &K)>,
}
impl<S, T, K> RowBuilder<S, T, K> {
    fn new() -> Self {
        Self {
            bindings: vec![],
            actions: vec![],
            lists: vec![],
            widgets: vec![],
            _row: PhantomData,
        }
    }
}
impl<S: 'static, T: 'static, K: 'static> RowBuilder<S, T, K> {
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
            get: Box::new(move |_, row| get(downcast(row)).into_value()),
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
            get: Box::new(move |s, row| get(s, downcast(row)).into_value()),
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
            handler: Box::new(move |s, key| handler(s, downcast(key))),
        });
        self
    }
}
fn downcast<T: 'static>(value: &dyn Any) -> &T {
    value.downcast_ref().expect("validated row type")
}
pub struct Builder<S> {
    bindings: Vec<Binding<S>>,
    actions: Vec<Action<S>>,
    lists: Vec<List<S>>,
    widgets: Vec<Widget<S>>,
    error_window: bool,
}
impl<S: 'static> Builder<S> {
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
    /// state through [`Cx`] and returns the Response it drew.
    pub fn widget(
        mut self,
        name: impl Into<String>,
        declare: impl FnOnce(WidgetBuilder<S>) -> Widget<S>,
    ) -> Self {
        self.widgets
            .push(declare(WidgetBuilder::new()).named(name.into()));
        self
    }
    /// Whether `show` draws the built-in floating window for replacement errors (default
    /// `true`). Disable it to present [`View::last_error`] in your own UI instead.
    pub fn error_window(mut self, show: bool) -> Self {
        self.error_window = show;
        self
    }
    pub fn load(self, source: Source) -> Result<View<S>, Error> {
        let (file, content, loader, path) = match source {
            Source::Inline {
                name,
                text,
                imports,
            } => (
                source::normalize(&name),
                text,
                source::Loader::Inline(imports.into_iter().collect()),
                None::<std::path::PathBuf>,
            ),
            #[cfg(not(target_arch = "wasm32"))]
            Source::File(path) => (
                path.display().to_string(),
                source::load(&path)?,
                source::Loader::File,
                Some(path),
            ),
        };
        let mut read = vec![(file.clone(), Ok(content.clone()))];
        let bundle = loader.bundle(&file, content, &mut read)?;
        let registry =
            template::Registry::new(&self.bindings, &self.actions, &self.lists, &self.widgets)
                .map_err(|message| Error::at(&file, "", 0, message))?;
        let root = registry.compile(&bundle)?;
        #[cfg(not(target_arch = "wasm32"))]
        let watcher = path.map(|path| source::Watcher::start(path, read));
        #[cfg(target_arch = "wasm32")]
        let _ = read;
        #[cfg(target_arch = "wasm32")]
        let _ = path;
        static NEXT_INSTANCE: AtomicU64 = AtomicU64::new(1);
        Ok(View {
            root,
            bindings: self.bindings,
            actions: self.actions,
            lists: self.lists,
            widgets: self.widgets,
            error_window: self.error_window,
            file,
            loader,
            error: None,
            runtime_error: None,
            autofocused: HashSet::new(),
            rects: HashMap::new(),
            focus_within: HashSet::new(),
            autofocus_retry: HashMap::new(),
            text_focus: HashSet::new(),
            lost_reported: HashSet::new(),
            instance: egui::Id::unique(("ecml", NEXT_INSTANCE.fetch_add(1, Ordering::Relaxed))),
            frame: None,
            responses: HashMap::new(),
            #[cfg(test)]
            row_responses: HashMap::new(),
            pending: None,
            #[cfg(not(target_arch = "wasm32"))]
            watcher,
        })
    }
}

/// One mounted template; state is always owned by the caller.
pub struct View<S> {
    root: Node,
    bindings: Vec<Binding<S>>,
    actions: Vec<Action<S>>,
    lists: Vec<List<S>>,
    widgets: Vec<Widget<S>>,
    error_window: bool,
    instance: egui::Id,
    /// The root file's name; its imports resolve from it.
    file: String,
    loader: source::Loader,
    /// The last invalid template; the previous valid tree stays visible.
    error: Option<Error>,
    /// A problem found while drawing, such as a duplicate list key; recomputed each pass.
    runtime_error: Option<Error>,
    /// Autofocus controls drawn on the last frame, so they are focused only on appearing.
    autofocused: HashSet<egui::Id>,
    /// Areas of elements with an id, from the last show, for `$contains_pointer`.
    rects: HashMap<egui::Id, (egui::Rect, egui::LayerId)>,
    /// Elements with an id holding the focused control on the last show, for
    /// `$contains_focus`.
    focus_within: HashSet<egui::Id>,
    autofocus_retry: HashMap<egui::Id, egui::Id>,
    /// Text edits focused when last drawn and those whose focus loss was reported on the
    /// last frame, so each loss fires one handler (see the text_edit renderer).
    text_focus: HashSet<egui::Id>,
    lost_reported: HashSet<egui::Id>,
    frame: Option<(egui::ViewportId, u64)>,
    responses: HashMap<String, egui::Response>,
    /// Explicitly named controls inside loops, by id and row key, for tests.
    #[cfg(test)]
    row_responses: HashMap<(String, egui::Id), egui::Response>,
    pending: Option<source::Candidate>,
    #[cfg(not(target_arch = "wasm32"))]
    watcher: Option<source::Watcher>,
}
impl<S: 'static> View<S> {
    pub fn builder() -> Builder<S> {
        Builder {
            bindings: vec![],
            actions: vec![],
            lists: vec![],
            widgets: vec![],
            error_window: true,
        }
    }
    /// The current template error, otherwise a problem found while drawing the last pass.
    pub fn last_error(&self) -> Option<&Error> {
        self.error.as_ref().or(self.runtime_error.as_ref())
    }
    /// Response for an explicitly named component from the most recent show.
    /// Components inside `e-for` loops are not included.
    pub fn response(&self, id: &str) -> Option<&egui::Response> {
        self.responses.get(id)
    }
    #[cfg(test)]
    pub(super) fn row_response(
        &self,
        id: &str,
        key: &(impl Hash + fmt::Debug),
    ) -> Option<&egui::Response> {
        self.row_responses
            .get(&(id.to_owned(), egui::Id::unique(key)))
    }
    /// Queue a replacement of the root file for the next frame; its imports are read
    /// again too. Invalid replacements preserve the current tree.
    pub fn replace(&mut self, text: impl Into<String>) {
        self.pending = Some(source::Candidate {
            parsed: self.loader.bundle(&self.file, text.into(), &mut vec![]),
        });
    }
    pub fn show(&mut self, ui: &mut egui::Ui, theme: &Theme, state: &mut S) {
        let stamp = (ui.ctx().viewport_id(), ui.ctx().cumulative_frame_nr());
        let first = self.frame != Some(stamp);
        if first {
            self.frame = Some(stamp);
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(watcher) = &self.watcher
                && let Some(candidate) = watcher.poll(ui.ctx())
            {
                self.pending = Some(candidate);
            }
            if let Some(candidate) = self.pending.take() {
                let result = candidate.parsed.and_then(|bundle| {
                    template::Registry::new(
                        &self.bindings,
                        &self.actions,
                        &self.lists,
                        &self.widgets,
                    )
                    .map_err(|m| Error::at(&self.file, "", 0, m))?
                    .compile(&bundle)
                });
                match result {
                    Ok(root) => {
                        self.root = root;
                        self.error = None;
                    }
                    Err(error) => self.error = Some(error),
                }
            }
        }
        self.responses.clear();
        #[cfg(test)]
        self.row_responses.clear();
        let mut runtime = Runtime {
            bindings: &self.bindings,
            lists: &self.lists,
            widgets: &self.widgets,
            first,
            events: vec![],
            writes: vec![],
            instance: self.instance.with(stamp.0),
            root: self.instance.with(stamp.0),
            rows: vec![],
            ctx: ui.ctx().clone(),
            rects: &self.rects,
            rects_now: HashMap::new(),
            focus_within: &self.focus_within,
            focus_within_now: HashSet::new(),
            focus_inside: false,
            responses: &mut self.responses,
            #[cfg(test)]
            row_responses: &mut self.row_responses,
            changed: false,
            runtime_error: None,
            autofocused: &self.autofocused,
            autofocus_now: HashSet::new(),
            autofocus_retry: &self.autofocus_retry,
            autofocus_retry_now: HashMap::new(),
            text_focus: &self.text_focus,
            text_focus_now: HashSet::new(),
            lost_reported: &self.lost_reported,
            lost_now: HashSet::new(),
            close_requested: false,
        };
        render(
            &self.root,
            ui,
            theme,
            &mut runtime,
            &mut Access::Root(state),
        );
        let Runtime {
            changed,
            events,
            runtime_error,
            autofocus_now,
            autofocus_retry_now,
            text_focus_now,
            lost_now,
            rects_now,
            focus_within_now,
            ..
        } = runtime;
        self.rects = rects_now;
        self.focus_within = focus_within_now;
        self.runtime_error = runtime_error;
        if first {
            self.autofocused = autofocus_now;
            self.autofocus_retry = autofocus_retry_now;
            self.text_focus = text_focus_now;
            self.lost_reported = lost_now;
        }
        let handled = !events.is_empty();
        for event in events {
            match event {
                Event::Root(action) => (self.actions[action].handler)(state),
                Event::Row { lists, action, key } => {
                    let mut list = &mut self.lists[lists[0]];
                    for i in &lists[1..] {
                        list = &mut list.lists[*i];
                    }
                    (list.actions[action].handler)(state, &*key)
                }
                Event::Update(update) => update(state),
            }
        }
        if changed || handled {
            ui.ctx().request_repaint();
        }
        if self.error_window {
            let (title, error, hint) = match (&self.error, &self.runtime_error) {
                (Some(error), _) => (
                    "ECML template error",
                    error,
                    "Showing the last valid template. Save a correction to recover.",
                ),
                (None, Some(error)) => (
                    "ECML runtime error",
                    error,
                    "Only the first row with each key is shown.",
                ),
                (None, None) => return,
            };
            egui::Window::new(title)
                .id(self.instance.with("error"))
                .show(ui.ctx(), |ui| {
                    ui.colored_label(egui::Color32::LIGHT_RED, error.to_string());
                    ui.label(hint);
                });
        }
    }
}
enum Event<S> {
    Root(usize),
    Row {
        lists: Rc<[usize]>,
        action: usize,
        key: Rc<dyn Any>,
    },
    /// A Rust widget's `Cx::update`.
    Update(Box<dyn FnOnce(&mut S)>),
}
/// A model write inside a loop, committed in tree order once the outermost loop finishes.
enum Write {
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
struct Frame<'s> {
    item: &'s dyn Any,
    key: RowKey,
    lists: Rc<[usize]>,
    parent: Option<usize>,
}
/// Outside loops the renderer may write state directly. Inside loops the lists'
/// iterators borrow the state, so writes are buffered and rows are read-only.
enum Access<'s, S> {
    Root(&'s mut S),
    Rows {
        state: &'s S,
        frames: Vec<Frame<'s>>,
    },
}
impl<S> Access<'_, S> {
    fn state(&self) -> &S {
        match self {
            Self::Root(state) => state,
            Self::Rows { state, .. } => state,
        }
    }
    fn frame(&self, depth: usize) -> &Frame<'_> {
        match self {
            Self::Rows { frames, .. } => &frames[depth],
            Self::Root(_) => unreachable!("row names resolve only inside loops"),
        }
    }
}
struct Runtime<'a, S> {
    bindings: &'a [Binding<S>],
    lists: &'a [List<S>],
    widgets: &'a [Widget<S>],
    first: bool,
    events: Vec<Event<S>>,
    writes: Vec<Write>,
    instance: egui::Id,
    /// The identity outside loops and of each enclosing row, outermost first.
    root: egui::Id,
    rows: Vec<egui::Id>,
    ctx: egui::Context,
    rects: &'a HashMap<egui::Id, (egui::Rect, egui::LayerId)>,
    rects_now: HashMap<egui::Id, (egui::Rect, egui::LayerId)>,
    focus_within: &'a HashSet<egui::Id>,
    focus_within_now: HashSet<egui::Id>,
    /// Whether the node being drawn holds the focused control so far.
    focus_inside: bool,
    responses: &'a mut HashMap<String, egui::Response>,
    #[cfg(test)]
    row_responses: &'a mut HashMap<(String, egui::Id), egui::Response>,
    changed: bool,
    runtime_error: Option<Error>,
    /// Autofocus controls drawn on the previous frame, and those drawn on this one.
    autofocused: &'a HashSet<egui::Id>,
    autofocus_now: HashSet<egui::Id>,
    /// Autofocus controls that appeared on the previous frame (node -> widget id), whose
    /// focus request is repeated once before they are drawn; and those appearing now.
    autofocus_retry: &'a HashMap<egui::Id, egui::Id>,
    autofocus_retry_now: HashMap<egui::Id, egui::Id>,
    /// Text edits focused when last drawn, and those focused on this frame.
    text_focus: &'a HashSet<egui::Id>,
    text_focus_now: HashSet<egui::Id>,
    /// Text edits whose focus loss was reported on the previous frame, and on this one.
    lost_reported: &'a HashSet<egui::Id>,
    lost_now: HashSet<egui::Id>,
    /// `$close` ran while drawing the innermost dialog or drawer's content.
    close_requested: bool,
}
impl<S: 'static> Runtime<'_, S> {
    fn get(&self, access: &Access<'_, S>, r: Ref) -> Value {
        match r {
            Ref::Root(i) => (self.bindings[i].get)(access.state()),
            Ref::Row { depth, index } => {
                let frame = access.frame(depth);
                (list_at(self.lists, &frame.lists).bindings[index].get)(access.state(), frame.item)
            }
            Ref::Close => unreachable!("$close is only a handler"),
        }
    }
    fn write(&mut self, access: &mut Access<'_, S>, r: Ref, value: Value) {
        if !self.first {
            return;
        }
        self.changed = true;
        match (r, access) {
            (Ref::Root(i), Access::Root(state)) => {
                (self.bindings[i].set.as_ref().expect("validated model"))(state, value)
            }
            (Ref::Root(i), Access::Rows { .. }) => self.writes.push(Write::Root(i, value)),
            (Ref::Row { depth, index }, Access::Rows { frames, .. }) => {
                let mut keys = vec![];
                let mut at = Some(depth);
                while let Some(d) = at {
                    keys.push(frames[d].key.own.clone());
                    at = frames[d].parent;
                }
                keys.reverse();
                self.writes.push(Write::Row {
                    lists: frames[depth].lists.clone(),
                    keys,
                    binding: index,
                    value,
                })
            }
            (Ref::Row { .. }, Access::Root(_)) => {
                unreachable!("row names resolve only inside loops")
            }
            (Ref::Close, _) => unreachable!("$close is only a handler"),
        }
    }
    fn commit(&mut self, state: &mut S) {
        'writes: for write in std::mem::take(&mut self.writes) {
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
                    let mut target: &mut dyn Any = state;
                    let mut level = self.lists;
                    let mut list = None;
                    for (i, key) in lists.iter().zip(&keys) {
                        let l = &level[*i];
                        // A row removed since drawing simply drops the write.
                        match (l.find)(target, &**key) {
                            Some(row) => target = row,
                            None => continue 'writes,
                        }
                        level = &l.lists;
                        list = Some(l);
                    }
                    let list = list.expect("nonempty list path");
                    (list.bindings[binding]
                        .set
                        .as_ref()
                        .expect("validated model"))(target, value);
                }
            }
        }
    }
    /// Queues a handler to run after the traversal, in tree order.
    fn handle(&mut self, access: &Access<'_, S>, r: Ref) {
        self.events.push(match r {
            Ref::Close => {
                self.close_requested = true;
                return;
            }
            Ref::Root(i) => Event::Root(i),
            Ref::Row { depth, index } => {
                let frame = access.frame(depth);
                Event::Row {
                    lists: frame.lists.clone(),
                    action: index,
                    key: frame.key.path.clone(),
                }
            }
        });
    }
    /// Makes an explicitly identified element's response available to `View::response`.
    fn record_response(&mut self, access: &Access<'_, S>, id: &str, response: egui::Response) {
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
    /// `frame.*` attributes over a component's frame: written fields replace its own.
    fn frame_style(
        &mut self,
        access: &Access<'_, S>,
        theme: &Theme,
        mut frame: egui::Frame,
        style: &FrameStyle,
    ) -> egui::Frame {
        let margin = |rt: &Self, sides: &[Option<Expr<Num<i8>>>; 4], old: egui::Margin| {
            let [left, right, top, bottom] = [old.left, old.right, old.top, old.bottom];
            let [left, right, top, bottom] = [(0, left), (1, right), (2, top), (3, bottom)]
                .map(|(i, old)| sides[i].as_ref().map_or(old, |e| rt.number(access, e)));
            egui::Margin {
                left,
                right,
                top,
                bottom,
            }
        };
        frame.inner_margin = margin(self, &style.inner_margin, frame.inner_margin);
        frame.outer_margin = margin(self, &style.outer_margin, frame.outer_margin);
        let old = frame.corner_radius;
        let [nw, ne, sw, se] =
            [(0, old.nw), (1, old.ne), (2, old.sw), (3, old.se)].map(|(i, old)| {
                style.corner_radius[i]
                    .as_ref()
                    .map_or(old, |e| self.number(access, e))
            });
        frame.corner_radius = egui::CornerRadius { nw, ne, sw, se };
        if let Some(fill) = &style.fill {
            frame.fill = self.value(access, fill).get(theme);
        }
        if let Some(color) = &style.stroke_color {
            frame.stroke.color = self.value(access, color).get(theme);
        }
        if let Some(width) = &style.stroke_width {
            frame.stroke.width = self.float(access, width);
        }
        frame
    }
    fn boolean(&self, access: &Access<'_, S>, expr: &BoolExpr) -> bool {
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
        }
    }
    /// The value an expression picks this pass.
    fn pick<'e, T>(&self, access: &Access<'_, S>, expr: &'e Expr<T>) -> &'e T {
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
    fn value<T: Copy>(&self, access: &Access<'_, S>, expr: &Expr<T>) -> T {
        *self.pick(access, expr)
    }
    /// A numeric attribute: its literal, or its binding, whose type matches the field.
    fn number<T: BindingValue + Copy>(&self, access: &Access<'_, S>, expr: &Expr<Num<T>>) -> T {
        self.optional_number(access, expr)
            .expect("required attributes reject none")
    }
    /// A numeric attribute that may be `none`, or an `Option` binding holding no value.
    fn optional_number<T: BindingValue + Copy>(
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
            Num::None => None,
        }
    }
    fn sides<T: BindingValue + Copy>(&self, access: &Access<'_, S>, sides: &Sides<T>) -> [T; 4] {
        sides.each_ref().map(|side| self.number(access, side))
    }
    /// An `f32` attribute; a binding outside the range egui allows is clamped and reported.
    fn float(&mut self, access: &Access<'_, S>, float: &Float) -> f32 {
        self.optional_float(access, float)
            .expect("required attributes reject none")
    }
    /// An `f32` attribute that is an `Option` in Rust, such as button's `width`.
    fn optional_float(&mut self, access: &Access<'_, S>, float: &Float) -> Option<f32> {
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
    fn optional_icon(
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
    fn optional_text(&self, access: &Access<'_, S>, expr: Option<&OptText>) -> Option<String> {
        let parts = self.pick(access, expr?).as_ref()?;
        let mut text = String::new();
        for part in parts {
            match part {
                TextPart::Literal(s) => text.push_str(s),
                TextPart::Binding(r) => match self.get(access, *r) {
                    Value::None => return None,
                    value => text.push_str(&value.to_string()),
                },
            }
        }
        Some(text)
    }
    /// The image an icon attribute picks this pass.
    fn icon(&self, access: &Access<'_, S>, expr: &Expr<Ref>) -> egui::ImageSource<'static> {
        match self.get(access, self.value(access, expr)) {
            Value::Icon(source) => source,
            _ => unreachable!("validated icon binding"),
        }
    }
    /// The choices of a segmented_control or select this pass, as `(value, label)`:
    /// loops and conditionals expand, and a duplicate value keeps only its first choice
    /// and is reported at `at`.
    fn choices(
        &mut self,
        access: &Access<'_, S>,
        nodes: &[Node],
        at: (&Rc<str>, usize, usize),
    ) -> Vec<(String, String)> {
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
                    "duplicate choice value '{value}'; only the first choice with it is shown"
                ),
            });
        }
        out
    }
    fn collect_choices(
        &self,
        access: &Access<'_, S>,
        nodes: &[Node],
        out: &mut Vec<(String, String)>,
        duplicate: &mut Option<String>,
    ) {
        for node in nodes {
            match &node.kind {
                Kind::Choice { value, label } => {
                    let value = self.text_expr(access, value);
                    if out.iter().any(|(v, _)| *v == value) {
                        duplicate.get_or_insert(value);
                    } else {
                        out.push((value, self.text(access, label)));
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
                        Ref::Close => unreachable!("lists are never $close"),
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
                    let _ = (target.rows)(state, parent_item, parent_path, &mut |item, key| {
                        let mut frames = frames.to_vec();
                        frames.push(Frame {
                            item,
                            key,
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
    fn text_style(
        &self,
        access: &Access<'_, S>,
        theme: &Theme,
        mut base: text::Style,
        style: &TextStyle,
    ) -> text::Style {
        if let Some(size) = &style.size {
            let sizes = &theme.text_size;
            base = match self.value(access, size) {
                // The heading preset's size and weight; font_weight below overrides it.
                TextSize::Heading => {
                    let heading = text::Style::new_heading(theme);
                    base.size(heading.size).font_weight(heading.font_weight)
                }
                TextSize::Xxs => base.size(sizes.xxs),
                TextSize::Xs => base.size(sizes.xs),
                TextSize::Sm => base.size(sizes.sm),
                TextSize::Md => base.size(sizes.md),
                TextSize::Lg => base.size(sizes.lg),
                TextSize::Xl => base.size(sizes.xl),
            };
        }
        if let Some(weight) = &style.font_weight {
            base = base.font_weight(self.value(access, weight));
        }
        if self.boolean(access, &style.truncate) {
            base = base.truncate(true);
        }
        if let Some(color) = &style.color {
            base = base.color(self.value(access, color).get(theme));
        }
        // Lines take the text's color, as egui's RichText decorations do.
        let line = egui::Stroke::new(1.0, base.color);
        if self.boolean(access, &style.underline) {
            base = base.underline(line);
        }
        if self.boolean(access, &style.strikethrough) {
            base = base.strikethrough(line);
        }
        base
    }
    fn text_expr(&self, access: &Access<'_, S>, expr: &TextExpr) -> String {
        self.text(access, self.pick(access, expr))
    }
    fn text(&self, access: &Access<'_, S>, parts: &[TextPart]) -> String {
        parts
            .iter()
            .map(|p| match p {
                TextPart::Literal(s) => s.clone(),
                TextPart::Binding(r) => self.get(access, *r).to_string(),
            })
            .collect()
    }
}
/// Draws `body` once per row of `list` for one parent; returns a duplicate key, if any.
#[allow(clippy::too_many_arguments)]
fn repeat<'s, S: 'static>(
    node: &Node,
    body: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    list: &List<S>,
    path: &Rc<[usize]>,
    parent: Option<usize>,
    state: &'s S,
    parent_item: &'s dyn Any,
    parent_path: Option<&dyn Any>,
    frames: &[Frame<'s>],
) -> Option<String> {
    let base = rt.instance;
    let duplicate = (list.rows)(state, parent_item, parent_path, &mut |item, key| {
        // Row identity: loop identity plus key, so rows keep state when moved.
        rt.instance = base.with(&node.key).with(key.id);
        rt.rows.push(rt.instance);
        let mut frames = frames.to_vec();
        frames.push(Frame {
            item,
            key,
            lists: path.clone(),
            parent,
        });
        render(body, ui, theme, rt, &mut Access::Rows { state, frames });
        rt.rows.pop();
    });
    rt.instance = base;
    duplicate
}
/// Draws `node` and returns its control's response: what `View::response` records, which
/// a field labels. Chains, fragments and loops have none.
/// A dialog or drawer, drawn over the screen and taking no space in `ui`. Every close
/// request, including `$close` in its content, writes false to its model, whose setter
/// may keep it open instead.
fn render_modal<S: 'static>(
    node: &Node,
    modal: &ModalNode,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) {
    let Value::Bool(open) = rt.get(access, modal.model) else {
        unreachable!("validated bool model")
    };
    let id = rt.instance.with(&node.key);
    let title = modal
        .title
        .as_ref()
        .and_then(|t| rt.optional_text(access, Some(t)));
    let close_aria_label = rt.optional_text(access, modal.close_aria_label.as_ref());
    let aria_label = rt.optional_text(access, modal.aria_label.as_ref());
    let close_on_escape = rt.boolean(access, &modal.close_on_escape);
    let close_on_backdrop = rt.boolean(access, &modal.close_on_backdrop);
    let backdrop = modal
        .backdrop_color
        .as_ref()
        .map(|c| rt.value(access, c).get(theme));
    enum Style {
        Dialog(dialog::Style),
        Drawer(drawer::Style),
    }
    let style = match &modal.kind {
        ModalKind::Dialog { width, height } => {
            let mut style = dialog::Style::new(theme);
            if let Some(width) = width {
                style.size.0 = rt.optional_float(access, width).unwrap_or(0.0);
            }
            if let Some(height) = height {
                style.size.1 = rt.optional_float(access, height).unwrap_or(0.0);
            }
            style.frame = rt.frame_style(access, theme, style.frame, &modal.frame);
            if let Some(color) = backdrop {
                style.backdrop_color = color;
            }
            Style::Dialog(style)
        }
        ModalKind::Drawer {
            side,
            width,
            animation_duration,
        } => {
            let mut style = drawer::Style::new(theme).side(rt.value(access, side));
            if let Some(width) = width {
                style.width = rt.float(access, width);
            }
            if let Some(duration) = animation_duration {
                style.animation_duration = rt.float(access, duration);
            }
            style.frame = rt.frame_style(access, theme, style.frame, &modal.frame);
            if let Some(color) = backdrop {
                style.backdrop_color = color;
            }
            Style::Drawer(style)
        }
    };
    let outer_close = std::mem::replace(&mut rt.close_requested, false);
    let focus_before = std::mem::take(&mut rt.focus_inside);
    // The slots are drawn one after another, each needing the runtime.
    let cell = std::cell::RefCell::new((&mut *rt, &mut *access));
    let draw = |nodes: &[Node], ui: &mut egui::Ui| {
        let mut guard = cell.borrow_mut();
        let (rt, access) = &mut *guard;
        for node in nodes {
            render(node, ui, theme, rt, access);
        }
    };
    let header = title.as_deref().map(|title| {
        let options = modal::HeaderOptions {
            close_aria_label: close_aria_label.as_deref().unwrap_or("Close"),
        };
        (title, options)
    });
    let sections = [&modal.header[..], &modal.body[..], &modal.footer[..]];
    let (should_close, response) = match style {
        Style::Dialog(style) => {
            let options = dialog::Options {
                aria_label: aria_label.as_deref(),
                close_on_escape,
                close_on_backdrop,
            };
            let r = dialog::render(
                ui.ctx(),
                id,
                open,
                |slots| fill_slots(slots, theme, header, sections, &draw),
                style,
                options,
            );
            (r.should_close(), r.response)
        }
        Style::Drawer(style) => {
            let options = drawer::Options {
                aria_label: aria_label.as_deref(),
                close_on_escape,
                close_on_backdrop,
            };
            let r = drawer::render(
                ui.ctx(),
                id,
                open,
                |slots| fill_slots(slots, theme, header, sections, &draw),
                style,
                options,
            );
            (r.should_close(), r.response)
        }
    };
    let requested = std::mem::replace(&mut rt.close_requested, outer_close);
    if open && (should_close || requested) {
        rt.write(access, modal.model, Value::Bool(false));
    }
    if let (Some(name), Some(response)) = (&node.explicit_id, response) {
        rt.rects_now.insert(id, (response.rect, response.layer_id));
        if rt.focus_inside {
            rt.focus_within_now.insert(id);
        }
        rt.record_response(access, name, response);
    }
    rt.focus_inside |= focus_before;
}
/// The standard header from a title, or the `#header` slot's nodes; then the body
/// and footer, each registered only when it has content.
fn fill_slots<'a>(
    slots: &mut modal::Slots<'a>,
    theme: &'a Theme,
    title: Option<(&'a str, modal::HeaderOptions<'a>)>,
    [header, body, footer]: [&'a [Node]; 3],
    draw: &'a dyn Fn(&[Node], &mut egui::Ui),
) {
    if let Some((title, options)) = title {
        slots.header(move |ui| {
            modal::render_header(ui, theme, title, options);
        });
    } else if !header.is_empty() {
        slots.header(move |ui| draw(header, ui));
    }
    if !body.is_empty() {
        slots.body(move |ui| draw(body, ui));
    }
    if !footer.is_empty() {
        slots.footer(move |ui| draw(footer, ui));
    }
}
fn render<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    // Chains and fragments are transparent: they draw straight into the parent Ui.
    match &node.kind {
        Kind::If { branches } => {
            let chosen = branches.iter().find(|(condition, _)| {
                condition
                    .as_ref()
                    .is_none_or(|condition| rt.boolean(access, condition))
            });
            return chosen.and_then(|(_, branch)| render(branch, ui, theme, rt, access));
        }
        Kind::Fragment { children } => {
            let Some(visible) = &node.visible else {
                for child in children {
                    render(child, ui, theme, rt, access);
                }
                return None;
            };
            // Hiding needs a scope, so it does not leak to later siblings.
            let visible = rt.boolean(access, visible);
            ui.scope(|ui| {
                if !visible {
                    ui.set_invisible();
                }
                for child in children {
                    render(child, ui, theme, rt, access);
                }
            });
            return None;
        }
        Kind::Modal(modal) => {
            render_modal(node, modal, ui, theme, rt, access);
            return None;
        }
        _ => {}
    }
    let focus_before = std::mem::take(&mut rt.focus_inside);
    let size_id = rt.instance.with(&node.key).with("ecml_wrap_size");
    let wrapping = ui.layout().main_wrap();
    if wrapping {
        wrap_before(ui, size_id);
    }
    // Explicit scope_id keeps auto-allocated IDs inside existing components stable too.
    let scope = ui.scope_builder(
        egui::UiBuilder::new().scope_id(rt.instance.with(&node.key)),
        |ui| {
            if let Some(visible) = &node.visible
                && !rt.boolean(access, visible)
            {
                ui.set_invisible();
            }
            let response = match &node.kind {
                Kind::If { .. } | Kind::Fragment { .. } | Kind::Modal(_) => {
                    unreachable!("drawn above")
                }
                Kind::For {
                    list,
                    body,
                    file,
                    line,
                    column,
                } => {
                    let lists = rt.lists;
                    let (path, parent): (Rc<[usize]>, _) = match *list {
                        Ref::Root(i) => (Rc::from([i]), None),
                        Ref::Row { depth, index } => {
                            let mut path = access.frame(depth).lists.to_vec();
                            path.push(index);
                            (path.into(), Some(depth))
                        }
                        Ref::Close => unreachable!("lists are never $close"),
                    };
                    let target = list_at(lists, &path);
                    let duplicate = match access {
                        Access::Root(state) => {
                            let shared: &S = state;
                            let duplicate = repeat(
                                node,
                                body,
                                ui,
                                theme,
                                rt,
                                target,
                                &path,
                                None,
                                shared,
                                shared,
                                None,
                                &[],
                            );
                            // Only the outermost loop can write; inner loops buffer into it.
                            rt.commit(state);
                            duplicate
                        }
                        Access::Rows { state, frames } => {
                            let state: &S = state;
                            let parent_frame = &frames[parent.expect("child list")];
                            repeat(
                                node,
                                body,
                                ui,
                                theme,
                                rt,
                                target,
                                &path,
                                parent,
                                state,
                                parent_frame.item,
                                Some(&*parent_frame.key.path),
                                frames,
                            )
                        }
                    };
                    if let Some(key) = duplicate
                        && rt.runtime_error.is_none()
                    {
                        rt.runtime_error = Some(Error {
                            file: file.to_string(),
                            line: *line,
                            column: *column,
                            message: format!(
                                "list '{}' has duplicate key {key}; later rows with it are skipped",
                                target.name
                            ),
                        });
                    }
                    None
                }
                Kind::Layout(node) => {
                    let template::LayoutNode {
                        layout,
                        main_wrap,
                        main_justify,
                        cross_justify,
                        width,
                        min_width,
                        max_width,
                        height,
                        min_height,
                        max_height,
                        take_available_width,
                        take_available_height,
                        item_spacing_x,
                        item_spacing_y,
                        disabled,
                        opacity,
                        children,
                    } = &**node;
                    let mut float =
                        |f: &Option<template::Float>| f.as_ref().map(|f| rt.float(access, f));
                    let (width, min_width, max_width) =
                        (float(width), float(min_width), float(max_width));
                    let (height, min_height, max_height) =
                        (float(height), float(min_height), float(max_height));
                    let (spacing_x, spacing_y, opacity) =
                        (float(item_spacing_x), float(item_spacing_y), float(opacity));
                    let layout = layout
                        .with_main_wrap(rt.boolean(access, main_wrap))
                        .with_main_justify(rt.boolean(access, main_justify))
                        .with_cross_justify(rt.boolean(access, cross_justify));
                    let take_width = rt.boolean(access, take_available_width);
                    let take_height = rt.boolean(access, take_available_height);
                    let disabled = rt.boolean(access, disabled);
                    // This Ui is already scoped to the node. Overrides inherit into descendants,
                    // never into siblings or the parent. Missing axes retain host spacing.
                    if let Some(x) = spacing_x {
                        ui.spacing_mut().item_spacing.x = x;
                    }
                    if let Some(y) = spacing_y {
                        ui.spacing_mut().item_spacing.y = y;
                    }
                    let available = ui.available_size_before_wrap();
                    let horizontal = layout.main_dir().is_horizontal();
                    // The box the parent places (by its cross_align), capped by width or max_width.
                    let cap_width = width.or(max_width).map(|w| w.min(available.x));
                    let box_height = match height.or(max_height) {
                        Some(h) => Some(h.min(available.y)),
                        // Match Ui::horizontal's initial height, not all remaining height.
                        None if horizontal => Some(ui.spacing().interact_size.y),
                        None => None,
                    };
                    let contents = |ui: &mut egui::Ui| {
                        // egui's own calls, in this order: set_width, set_min_*, set_max_*.
                        if let Some(w) = width {
                            ui.set_width(w);
                        }
                        if let Some(h) = height {
                            ui.set_height(h);
                        }
                        if let Some(w) = min_width {
                            ui.set_min_width(w);
                        }
                        if let Some(h) = min_height {
                            ui.set_min_height(h);
                        }
                        if let Some(w) = max_width {
                            ui.set_max_width(w);
                        }
                        if let Some(h) = max_height {
                            ui.set_max_height(h);
                        }
                        if take_width {
                            ui.take_available_width();
                        }
                        if take_height {
                            ui.take_available_height();
                        }
                        if disabled {
                            ui.disable();
                        }
                        if let Some(opacity) = opacity {
                            ui.multiply_opacity(opacity);
                        }
                        for child in children {
                            render(child, ui, theme, rt, access);
                        }
                    };
                    let inner = if cap_width.is_some() || box_height.is_some() {
                        let size = egui::vec2(
                            cap_width.unwrap_or(available.x),
                            box_height.unwrap_or(available.y),
                        );
                        ui.allocate_ui_with_layout(size, layout, contents)
                    } else {
                        ui.with_layout(layout, contents)
                    };
                    Some(inner.response)
                }
                Kind::Frame {
                    inner_margin,
                    outer_margin,
                    fill,
                    stroke_width,
                    stroke_color,
                    corner_radius,
                    children,
                } => {
                    let color = |c: &Option<Expr<template::ThemeColor>>| {
                        c.as_ref().map_or(egui::Color32::TRANSPARENT, |c| {
                            rt.value(access, c).get(theme)
                        })
                    };
                    let margin = |[left, right, top, bottom]: [i8; 4]| egui::Margin {
                        left,
                        right,
                        top,
                        bottom,
                    };
                    let [nw, ne, sw, se] = rt.sides(access, corner_radius);
                    let frame = egui::Frame::new()
                        .inner_margin(margin(rt.sides(access, inner_margin)))
                        .outer_margin(margin(rt.sides(access, outer_margin)))
                        .fill(color(fill))
                        .corner_radius(egui::CornerRadius { nw, ne, sw, se });
                    let stroke_color = color(stroke_color);
                    let stroke_width = stroke_width.as_ref().map_or(0.0, |w| rt.float(access, w));
                    let frame = frame.stroke(egui::Stroke::new(stroke_width, stroke_color));
                    // Frame's content Ui keeps the parent's layout, as in egui.
                    let inner = frame.show(ui, |ui| {
                        for child in children {
                            render(child, ui, theme, rt, access);
                        }
                    });
                    Some(inner.response)
                }
                Kind::Card { size, children } => {
                    // Like a block element: in a vertical parent the card spans the width;
                    // in a row it fits its content.
                    let fill = ui.layout().main_dir().is_vertical();
                    let style = card::Style::new(theme, rt.value(access, size));
                    let inner = card::render(
                        ui,
                        |ui| {
                            if fill {
                                ui.set_min_width(ui.available_width());
                            }
                            ui.vertical(|ui| {
                                for child in children {
                                    render(child, ui, theme, rt, access);
                                }
                            });
                        },
                        style,
                    );
                    Some(inner.response)
                }
                Kind::ScrollArea {
                    with_frame,
                    scroll_axes,
                    max_height,
                    min_height,
                    auto_shrink,
                    padding,
                    children,
                } => {
                    let mut style = if *with_frame {
                        scroll_area::Style::new_with_frame(theme)
                    } else {
                        scroll_area::Style::new(theme)
                    };
                    if let Some(h) = max_height
                        .as_ref()
                        .and_then(|h| rt.optional_float(access, h))
                    {
                        style = style.max_height(h);
                    }
                    if let Some(h) = min_height
                        .as_ref()
                        .and_then(|h| rt.optional_float(access, h))
                    {
                        style = style.min_height(h);
                    }
                    style =
                        style.auto_shrink(auto_shrink.each_ref().map(|b| rt.boolean(access, b)));
                    if padding.iter().any(Option::is_some) {
                        let base = style.inner_frame.inner_margin;
                        let [left, right, top, bottom] = padding
                            .each_ref()
                            .map(|side| side.as_ref().map(|side| rt.number(access, side)));
                        style = style.padding(egui::Margin {
                            left: left.unwrap_or(base.left),
                            right: right.unwrap_or(base.right),
                            top: top.unwrap_or(base.top),
                            bottom: bottom.unwrap_or(base.bottom),
                        });
                    }
                    let axes = match *scroll_axes {
                        "horizontal" => scroll_area::ScrollAxes::Horizontal,
                        "both" => scroll_area::ScrollAxes::Both,
                        _ => scroll_area::ScrollAxes::Vertical,
                    };
                    // The element's identity keeps the scroll position with the element.
                    let id = rt.instance.with(&node.key).with("ecml_scroll_area");
                    let inner = ui.scope(|ui| {
                        scroll_area::render(
                            ui,
                            id,
                            axes,
                            |ui| {
                                for child in children {
                                    render(child, ui, theme, rt, access);
                                }
                            },
                            style,
                            Default::default(),
                        )
                    });
                    Some(inner.response)
                }
                Kind::Separator { ratio } => {
                    let ratio = ratio.as_ref().map_or(1.0, |r| rt.float(access, r));
                    separator::render(ui, ratio);
                    None
                }
                Kind::Text {
                    text: parts,
                    style,
                    selectable,
                    click,
                    double_click,
                } => {
                    let style = rt.text_style(access, theme, text::Style::new(theme), style);
                    let mut options = text::Options::default();
                    if let Some(selectable) = selectable {
                        options = options.selectable(rt.boolean(access, selectable));
                    }
                    if click.is_some() || double_click.is_some() {
                        // A double click would otherwise also select a word.
                        options = options.selectable(false).sense(egui::Sense::click());
                    }
                    let response = text::render(ui, &rt.text(access, parts), style, options);
                    if rt.first {
                        // egui reports the second release of a double click as a click too,
                        // as browsers do; the click handler runs first.
                        if let (true, Some(click)) = (response.clicked(), click) {
                            rt.handle(access, *click);
                        }
                        if let (true, Some(double_click)) =
                            (response.double_clicked(), double_click)
                        {
                            rt.handle(access, *double_click);
                        }
                    }
                    Some(response)
                }
                Kind::Button {
                    text,
                    size,
                    variant,
                    color,
                    icon_left,
                    icon_right,
                    width,
                    disabled,
                    loading,
                    aria_label,
                    tooltip,
                    click,
                } => {
                    let icon = |expr: &Option<OptIcon>| match expr
                        .as_ref()
                        .and_then(|expr| rt.optional_icon(access, expr))
                    {
                        Some(source) => button::ButtonIcon::Some(source),
                        None => button::ButtonIcon::None,
                    };
                    let style = button::Style::new(
                        theme,
                        color.as_ref().map(|c| *(rt.value(access, c).0)(theme)),
                        rt.value(access, size),
                        rt.value(access, variant),
                        icon(icon_left),
                        icon(icon_right),
                    );
                    let style =
                        style.width(width.as_ref().and_then(|w| rt.optional_float(access, w)));
                    let aria_label = rt.optional_text(access, aria_label.as_ref());
                    let options = button::Options {
                        // Disabled wins over loading: neither can be activated, but only a
                        // loading button keeps focus.
                        state: if rt.boolean(access, disabled) {
                            button::ButtonState::Disable
                        } else if rt.boolean(access, loading) {
                            button::ButtonState::Loading
                        } else {
                            button::ButtonState::None
                        },
                        aria_label: aria_label.as_deref(),
                    };
                    let response = button::render(ui, &rt.text(access, text), style, options);
                    show_tooltip(&response, tooltip.as_ref(), theme, rt, access);
                    if rt.first
                        && response.clicked()
                        && let Some(click) = click
                    {
                        rt.handle(access, *click);
                    }
                    Some(response)
                }
                Kind::IconButton {
                    icon,
                    size,
                    variant,
                    color,
                    aria_label,
                    tooltip,
                    click,
                } => {
                    let style = icon_button::Style::new(
                        theme,
                        color.as_ref().map(|c| *(rt.value(access, c).0)(theme)),
                        rt.value(access, size),
                        rt.value(access, variant),
                    );
                    let source = rt.icon(access, icon);
                    let aria_label = rt.text_expr(access, aria_label);
                    let response = icon_button::render(ui, source, &aria_label, style);
                    show_tooltip(&response, tooltip.as_ref(), theme, rt, access);
                    if rt.first
                        && response.clicked()
                        && let Some(click) = click
                    {
                        rt.handle(access, *click);
                    }
                    Some(response)
                }
                Kind::Icon {
                    icon,
                    box_size,
                    icon_size,
                    color,
                    aria_label,
                } => {
                    let mut style = icon::Style::new(theme);
                    if let Some(size) = box_size {
                        style = style.box_size(rt.float(access, size));
                    }
                    if let Some(size) = icon_size {
                        style = style.icon_size(rt.float(access, size));
                    }
                    if let Some(color) = color {
                        style = style.color(rt.value(access, color).get(theme));
                    }
                    let aria_label = rt.optional_text(access, aria_label.as_ref());
                    let mut options = icon::Options::default();
                    if let Some(label) = &aria_label {
                        options = options.aria_label(label);
                    }
                    Some(icon::render(ui, rt.icon(access, icon), style, options))
                }
                Kind::Progress {
                    value,
                    width,
                    height,
                    aria_label,
                } => {
                    let mut style = progress::Style::new(theme);
                    if let Some(width) = width {
                        style = style.width(rt.float(access, width));
                    }
                    if let Some(height) = height {
                        style = style.height(rt.float(access, height));
                    }
                    let value = value.as_ref().and_then(|v| rt.optional_float(access, v));
                    let aria_label = rt.optional_text(access, aria_label.as_ref());
                    let mut options = progress::Options::default();
                    if let Some(label) = &aria_label {
                        options = options.aria_label(label);
                    }
                    Some(progress::render(ui, value, style, options))
                }
                Kind::SegmentedControl {
                    model,
                    choices,
                    disabled,
                    file,
                    line,
                    column,
                } => {
                    let choices = rt.choices(access, choices, (file, *line, *column));
                    let Value::String(current) = rt.get(access, *model) else {
                        unreachable!()
                    };
                    // Choices are told apart by index; a model matching none selects none.
                    let mut selected = choices
                        .iter()
                        .position(|(value, _)| *value == current)
                        .unwrap_or(usize::MAX);
                    let items: Vec<(usize, &str)> = choices
                        .iter()
                        .map(|(_, label)| label.as_str())
                        .enumerate()
                        .collect();
                    let options = segmented_control::Options::default()
                        .disabled(rt.boolean(access, disabled));
                    let response = segmented_control::render(
                        ui,
                        &mut selected,
                        &items,
                        segmented_control::Style::new(theme),
                        options,
                    );
                    if response.changed()
                        && let Some((value, _)) = choices.get(selected)
                    {
                        rt.write(access, *model, Value::String(value.clone()));
                    }
                    Some(response)
                }
                Kind::Choice { .. } => unreachable!("choices are drawn by their container"),
                Kind::Select {
                    model,
                    choices,
                    size,
                    color,
                    width,
                    popup_max_height,
                    placeholder,
                    disabled,
                    is_invalid,
                    aria_label,
                    file,
                    line,
                    column,
                } => {
                    let choices = rt.choices(access, choices, (file, *line, *column));
                    let current = match rt.get(access, *model) {
                        Value::String(value) => Some(value),
                        _ => None,
                    };
                    let selected = choices
                        .iter()
                        .position(|(value, _)| Some(value) == current.as_ref());
                    let mut style = select::Style::new(
                        theme,
                        color.as_ref().map(|c| *(rt.value(access, c).0)(theme)),
                        rt.value(access, size),
                    );
                    style = style.width(width.as_ref().and_then(|w| rt.optional_float(access, w)));
                    if let Some(height) = popup_max_height {
                        style = style.popup_max_height(rt.float(access, height));
                    }
                    let placeholder = rt.optional_text(access, placeholder.as_ref());
                    let aria_label = rt.optional_text(access, aria_label.as_ref());
                    let mut options = select::Options::default()
                        .disabled(rt.boolean(access, disabled))
                        .is_invalid(rt.boolean(access, is_invalid));
                    options.aria_label = aria_label.as_deref();
                    if let Some(placeholder) = &placeholder {
                        options = options.placeholder(placeholder);
                    }
                    // The popup belongs to this element, so selects never share one.
                    let id = rt.instance.with(&node.key).with("ecml_select");
                    let label = selected.map_or("", |i| choices[i].1.as_str());
                    let mut chosen = None;
                    let item_style = style.clone();
                    let response = select::render(ui, id, label, style, options, |ui| {
                        for (i, (_, label)) in choices.iter().enumerate() {
                            if select::render_item(
                                ui,
                                label,
                                selected == Some(i),
                                &item_style,
                                theme,
                            )
                            .clicked()
                            {
                                chosen = Some(i);
                                egui::Popup::close_id(ui.ctx(), id);
                            }
                        }
                    });
                    if let Some(i) = chosen
                        && selected != Some(i)
                    {
                        rt.write(access, *model, Value::String(choices[i].0.clone()));
                    }
                    Some(response)
                }
                Kind::TextEdit {
                    model,
                    size,
                    variant,
                    color,
                    width,
                    placeholder,
                    disabled,
                    read_only,
                    input_type,
                    password_toggle_aria_label,
                    aria_label,
                    multiline,
                    autofocus,
                    submit,
                    cancel,
                    blur,
                } => {
                    let Value::String(mut value) = rt.get(access, *model) else {
                        unreachable!()
                    };
                    let disabled = rt.boolean(access, disabled);
                    // Repeat the focus request of the frame it appeared in, before drawing:
                    // on the web a field that draws unfocused can lose a late request.
                    let node_id = rt.instance.with(&node.key);
                    if rt.first
                        && !disabled
                        && let Some(widget) = rt.autofocus_retry.get(&node_id)
                    {
                        ui.memory_mut(|m| m.request_focus(*widget));
                    }
                    let style = text_edit::Style::new(
                        theme,
                        color.as_ref().map(|c| *(rt.value(access, c).0)(theme)),
                        rt.value(access, size),
                        rt.value(access, variant),
                    );
                    let style =
                        style.width(width.as_ref().and_then(|w| rt.optional_float(access, w)));
                    let read_only = rt.boolean(access, read_only);
                    let placeholder = rt
                        .optional_text(access, placeholder.as_ref())
                        .unwrap_or_default();
                    let toggle_label =
                        rt.optional_text(access, password_toggle_aria_label.as_ref());
                    let aria_label = rt.optional_text(access, aria_label.as_ref());
                    let mut options = text_edit::Options::default()
                        .placeholder(&placeholder)
                        .input_type(rt.value(access, input_type))
                        .disabled(disabled)
                        // Later passes of a frame must not apply the same typing again.
                        .read_only(read_only || !rt.first);
                    if let Some(label) = &toggle_label {
                        options = options.password_toggle_aria_label(label);
                    }
                    options.aria_label = aria_label.as_deref();
                    let response = match multiline {
                        Some(lines) => {
                            let rows = rt.number(access, &lines.rows);
                            let style = match &lines.max_rows {
                                Some(max) => style.max_rows(
                                    rt.optional_number(access, max).map(usize::from),
                                ),
                                None => style,
                            };
                            text_edit::render_multiline(
                                ui,
                                &mut value,
                                usize::from(rows),
                                style,
                                options,
                            )
                        }
                        None => text_edit::render(ui, &mut value, style, options),
                    };
                    if response.changed() {
                        rt.write(access, *model, Value::String(value));
                    }
                    if rt.first && !disabled {
                        if *autofocus {
                            // Focus only when the control appears, not on every frame.
                            if !rt.autofocused.contains(&response.id) {
                                response.request_focus();
                                rt.autofocus_retry_now.insert(node_id, response.id);
                            }
                            rt.autofocus_now.insert(response.id);
                        }
                        // egui keeps lost_focus() true for two frames, so with one pass per
                        // frame one loss would fire twice. Skip a loss already reported on
                        // the previous frame, unless the field was focused again since.
                        let id = response.id;
                        if response.has_focus() {
                            rt.text_focus_now.insert(id);
                        }
                        if response.lost_focus()
                            && (rt.text_focus.contains(&id) || !rt.lost_reported.contains(&id))
                        {
                            rt.lost_now.insert(id);
                            // egui ends single-line editing on Enter and Escape; each focus
                            // loss fires exactly one handler.
                            let (enter, escape) = ui.input(|i| {
                                (
                                    i.key_pressed(egui::Key::Enter),
                                    i.key_pressed(egui::Key::Escape),
                                )
                            });
                            let handler = match (enter, escape) {
                                (true, _) if submit.is_some() => {
                                    // Keep typing in an entry field after submitting.
                                    response.request_focus();
                                    rt.text_focus_now.insert(response.id);
                                    *submit
                                }
                                (false, true) if cancel.is_some() => *cancel,
                                _ => *blur,
                            };
                            // A read-only field reports nothing, like a disabled one.
                            if let (false, Some(handler)) = (read_only, handler) {
                                rt.handle(access, handler);
                            }
                        }
                    }
                    Some(response)
                }
                Kind::Slider {
                    model,
                    min,
                    max,
                    step,
                    width,
                    disabled,
                    aria_label,
                    file,
                    line,
                    column,
                } => {
                    let Value::F32(mut value) = rt.get(access, *model) else {
                        unreachable!()
                    };
                    let (lo, hi) = (rt.float(access, min), rt.float(access, max));
                    if hi <= lo && rt.runtime_error.is_none() {
                        rt.runtime_error = Some(Error {
                            file: file.to_string(),
                            line: *line,
                            column: *column,
                            message: format!(
                                "'max' is {hi:?}, but must be greater than 'min' ({lo:?}); the slider does not respond"
                            ),
                        });
                    }
                    let mut style = slider::Style::new(theme);
                    if let Some(width) = width {
                        style = style.width(rt.float(access, width));
                    }
                    let aria_label = rt.optional_text(access, aria_label.as_ref());
                    let mut options =
                        slider::Options::default().disabled(rt.boolean(access, disabled));
                    if let Some(step) = step {
                        let step = rt.float(access, step);
                        if step == 0.0 && rt.runtime_error.is_none() {
                            rt.runtime_error = Some(Error {
                                file: file.to_string(),
                                line: *line,
                                column: *column,
                                message: "'step' is 0.0, but must be greater than 0; one hundredth of the range is used".into(),
                            });
                        }
                        if step > 0.0 {
                            options = options.step(step);
                        }
                    }
                    options.aria_label = aria_label.as_deref();
                    let response = slider::render(ui, &mut value, lo..=hi, style, options);
                    if response.changed() {
                        rt.write(access, *model, Value::F32(value));
                    }
                    Some(response)
                }
                Kind::Switch {
                    model,
                    size,
                    color,
                    disabled,
                    aria_label,
                } => {
                    let Value::Bool(mut value) = rt.get(access, *model) else {
                        unreachable!()
                    };
                    let color = color
                        .as_ref()
                        .map_or(theme.colors.primary, |c| *(rt.value(access, c).0)(theme));
                    let style = match rt.value(access, size) {
                        "sm" => switch::Style::new_sm_color(theme, color),
                        "lg" => switch::Style::new_lg_color(theme, color),
                        _ => switch::Style::new_md_color(theme, color),
                    };
                    let aria_label = rt.optional_text(access, aria_label.as_ref());
                    let options = switch::Options {
                        disabled: rt.boolean(access, disabled),
                        aria_label: aria_label.as_deref(),
                    };
                    let response = switch::render(ui, &mut value, style, options);
                    if response.changed() {
                        rt.write(access, *model, Value::Bool(value));
                    }
                    Some(response)
                }
                Kind::Widget {
                    widget,
                    tag,
                    props,
                    slots,
                    disabled,
                    tooltip,
                    click,
                    double_click,
                    secondary_click,
                } => {
                    let (widgets, lists) = (rt.widgets, rt.lists);
                    let (decl, row) = match *widget {
                        Ref::Root(i) => (&widgets[i], None),
                        Ref::Row { depth, index } => {
                            let path = access.frame(depth).lists.clone();
                            (&list_at(lists, &path).widgets[index], Some(depth))
                        }
                        Ref::Close => unreachable!("widgets are never $close"),
                    };
                    let disabled = rt.boolean(access, disabled);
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
                Kind::Field {
                    label,
                    direction,
                    label_width,
                    label_style,
                    control,
                } => {
                    let label = rt.optional_text(access, Some(label)).unwrap_or_default();
                    let mut style = field::Style::new(theme).direction(rt.value(access, direction));
                    if let Some(width) = label_width {
                        style = style.label_width(rt.float(access, width));
                    }
                    let base = std::mem::replace(&mut style.label_style, text::Style::new(theme));
                    style.label_style = rt.text_style(access, theme, base, label_style);
                    let inner = field::render(
                        ui,
                        &label,
                        |ui| {
                            render(control, ui, theme, rt, access)
                                .expect("a field's control is always drawn and has a response")
                        },
                        style,
                    );
                    Some(inner.response)
                }
                Kind::Checkbox {
                    model,
                    label,
                    label_style,
                    size,
                    color,
                    disabled,
                    indeterminate,
                    aria_label,
                } => {
                    let Value::Bool(mut value) = rt.get(access, *model) else {
                        unreachable!()
                    };
                    let color = color
                        .as_ref()
                        .map_or(theme.colors.primary, |c| *(rt.value(access, c).0)(theme));
                    let mut style = match rt.value(access, size) {
                        "sm" => checkbox::Style::new_sm_color(theme, color),
                        "lg" => checkbox::Style::new_lg_color(theme, color),
                        _ => checkbox::Style::new_md_color(theme, color),
                    };
                    let base = std::mem::replace(&mut style.label_style, text::Style::new(theme));
                    style.label_style = rt.text_style(access, theme, base, label_style);
                    let aria_label = rt.optional_text(access, aria_label.as_ref());
                    let options = checkbox::Options {
                        disabled: rt.boolean(access, disabled),
                        indeterminate: rt.boolean(access, indeterminate),
                        aria_label: aria_label.as_deref(),
                    };
                    let label = rt.text(access, label);
                    let response = if label.is_empty() {
                        checkbox::render(ui, &mut value, style, options)
                    } else {
                        checkbox::render_with_label(ui, &mut value, &label, style, options)
                    };
                    if response.changed() {
                        rt.write(access, *model, Value::Bool(value));
                    }
                    Some(response)
                }
            };
            if response.as_ref().is_some_and(egui::Response::has_focus) {
                rt.focus_inside = true;
            }
            if let (Some(id), Some(response)) = (&node.explicit_id, response.clone()) {
                rt.record_response(access, id, response);
            }
            response
        },
    );
    if wrapping {
        wrap_after(ui, size_id, scope.response.rect.size());
    }
    // A loop's element records each row's area itself, under the row's identity.
    if node.explicit_id.is_some() && !matches!(node.kind, Kind::For { .. }) {
        let id = rt.instance.with(&node.key);
        rt.rects_now
            .insert(id, (scope.response.rect, ui.layer_id()));
        if rt.focus_inside {
            rt.focus_within_now.insert(id);
        }
    }
    rt.focus_inside |= focus_before;
    scope.inner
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
            WidgetProp::I8(n) => rt.optional_number(access, n).map(Value::I8),
            WidgetProp::U8(n) => rt.optional_number(access, n).map(Value::U8),
            WidgetProp::I32(n) => rt.optional_number(access, n).map(Value::I32),
            WidgetProp::I64(n) => rt.optional_number(access, n).map(Value::I64),
            WidgetProp::F32(n) => rt.optional_number(access, n).map(Value::F32),
            WidgetProp::Icon(icon) => rt.optional_icon(access, icon).map(Value::Icon),
        };
        value.unwrap_or(Value::None)
    }
    fn slot(&mut self, name: &str, ui: &mut egui::Ui) -> egui::Response {
        if !self.widget.slots.iter().any(|s| s == name) {
            panic!(
                "<{}> declares no slot '{name}'; it declares: {}",
                self.tag,
                self.widget.slots.join(", ")
            );
        }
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
                render(node, ui, self.theme, self.rt, self.access);
            }
        })
        .response
    }
    fn update(&mut self, update: Box<dyn FnOnce(&mut S)>) {
        if self.rt.first {
            self.rt.events.push(Event::Update(update));
        }
    }
    fn row(&self) -> (&dyn Any, &dyn Any) {
        let frame = self
            .access
            .frame(self.row.expect("row widgets are drawn in loops"));
        (frame.item, &*frame.key.path)
    }
}
/// Shows a `tooltip` attribute's text while `target` is hovered or keyboard-focused.
fn show_tooltip<S: 'static>(
    target: &egui::Response,
    tooltip: Option<&OptText>,
    theme: &Theme,
    rt: &Runtime<'_, S>,
    access: &Access<'_, S>,
) {
    let Some(content) = rt.optional_text(access, tooltip) else {
        return;
    };
    tooltip::render(
        target,
        |ui| {
            text::render(ui, &content, text::Style::new(theme), Default::default());
        },
        &tooltip::Style::new(theme),
        Default::default(),
    );
}
/// Each node draws in its own child Ui (for stable IDs), and egui wraps only what is
/// allocated straight into a `main_wrap` Ui. So, as egui's placer would, start a new row
/// with `Ui::end_row` when the node's size from the previous pass does not fit the rest
/// of this row and the row already holds something.
fn wrap_before(ui: &mut egui::Ui, size_id: egui::Id) {
    let Some(size) = ui.ctx().data(|d| d.get_temp::<egui::Vec2>(size_id)) else {
        return;
    };
    let available = ui.available_size_before_wrap();
    let full = ui.max_rect().size();
    let (needed, left, row) = if ui.layout().is_horizontal() {
        (size.x, available.x, full.x)
    } else {
        (size.y, available.y, full.y)
    };
    if needed > left && left < row {
        ui.end_row();
    }
}
/// Remembers the node's size for the next pass; a new or changed size redraws the
/// pass so the first frame already wraps.
fn wrap_after(ui: &egui::Ui, size_id: egui::Id, size: egui::Vec2) {
    let before = ui.ctx().data_mut(|d| {
        let before = d.get_temp::<egui::Vec2>(size_id);
        d.insert_temp(size_id, size);
        before
    });
    if before != Some(size) {
        ui.ctx().request_discard("ECML main_wrap measured a node");
    }
}
