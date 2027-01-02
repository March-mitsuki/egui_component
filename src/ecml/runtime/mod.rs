//! Experimental, typed ECML interpreter. See `examples/ecml_hello_world` for its deliberately small grammar.
//!
//! Component tags use the exact names of `components` modules; `layout` is built in. A View is one mounted UI instance:
//! show it once per pass, in one egui Context/viewport. Use separate Views for two mounts.
//! Setters must only assign state; external effects belong in handlers. Each frame's first
//! show submits edits immediately and then handlers in tree order. Later passes render the
//! resulting state without resubmitting interactions. This is not rollback/transaction semantics.
mod bind;
mod builder;
mod controls;
mod eval;
mod form;
mod late;
#[cfg(feature = "markdown")]
mod markdown;
mod modal;
mod render;
mod rust_widget;
mod value;

use super::Source;
use super::template::Node;
use super::widget::Widget;
use super::{source, template};
pub use bind::{Bind, NoMethods, Registrations, Row, by_key, filtered};
pub(super) use builder::{Action, Binding, List, Validator};
pub use builder::{Builder, RowBuilder};
use eval::{Access, Event, Runtime};
#[cfg(test)]
use std::hash::Hash;
use std::{
    collections::{HashMap, HashSet},
    fmt,
    sync::atomic::{AtomicU64, Ordering},
};
pub use value::{BindingValue, Enum, EnumInfo, Value, ValueKind, ValueProp};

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

impl<S: 'static> Builder<S> {
    pub fn load(self, source: Source) -> Result<View<S>, Error> {
        self.load_inner(source, false, |_| {})
    }

    /// Loads a Markdown file with ECML in it, as `load` loads an ECML file: the front
    /// matter's `import` lines import components, an element starting a line between
    /// the paragraphs is ECML, and a ```` ```ecml preview ```` code block draws its code
    /// under it. A ```` ```rust file=PATH ```` block shows the file at `PATH`, relative to
    /// the Markdown file and read like an import. The document sees what this builder
    /// registers, as an ECML root file does. See `MARKDOWN_DESIGN.md`.
    #[cfg(feature = "markdown")]
    pub fn load_markdown(self, source: Source) -> Result<View<S>, Error> {
        self.load_inner(source, true, |_| {})
    }

    /// Draws every element of kind `element` with the ECML component in `source`, as
    /// MDX's `components` do: in the Markdown files this builder loads and in its
    /// templates' `<markdown>` elements, which need not mention it. One kind covers every
    /// heading level and both list types, as [`markdown::Element`] does; the props tell
    /// them apart. [`ElementKind::Html`] is not mapped.
    ///
    /// The component receives the element's fields it declares as props, with the types
    /// below, and, if it declares a `default` slot, the element's content in it, drawn by
    /// Markdown with each level's typography and each list's markers, so `<slot />` alone
    /// draws the element as before. `egui_component/markdown.ecml` defines each set of
    /// props as a type of the same name, for `define Props { ..Heading }`:
    ///
    /// | Kind | Props |
    /// | --- | --- |
    /// | `Heading` | `level: u8`, `slug: String`, `text: String` |
    /// | `List` | `ordered: bool`, `start: u64` |
    /// | `Item` | `task: Option<bool>` (a task list item's box) |
    /// | `CodeBlock` | `lang: Option<String>`, `code: String` |
    /// | `BlockQuote` | `kind: Option<Alert>`, from `import type { Alert } from "egui_component"` |
    /// | `Image` | `src: String`, `alt: String`, `title: Option<String>` |
    /// | `Paragraph`, `Rule`, `Table` | none |
    ///
    /// Like a package's files, the component sees only its props, `$theme` and what it
    /// imports. ECML elements and previews in the document are not mapped.
    ///
    /// [`markdown::Element`]: crate::markdown::Element
    /// [`ElementKind::Html`]: crate::markdown::ElementKind::Html
    #[cfg(feature = "markdown")]
    pub fn markdown_element(
        mut self,
        element: crate::markdown::ElementKind,
        source: Source,
    ) -> Self {
        self.markdown_elements.push((element, source));
        self
    }

    /// How the Markdown this builder's view draws behaves: the root file of
    /// `load_markdown`, the content of mapped elements and `<markdown>` elements. With
    /// [`Options::open_urls`] set to `None`, links open nothing, and an application reads
    /// them from [`View::clicked_link`], such as relative links to its other pages.
    ///
    /// [`Options::open_urls`]: crate::markdown::Options::open_urls
    #[cfg(feature = "markdown")]
    pub fn markdown_options(mut self, options: crate::markdown::Options) -> Self {
        self.markdown_options = options;
        self
    }

    #[cfg(feature = "ecml-bench")]
    #[doc(hidden)]
    pub fn load_with_stage_observer(
        self,
        source: Source,
        stage_finished: impl FnMut(&'static str),
    ) -> Result<View<S>, Error> {
        self.load_inner(source, false, stage_finished)
    }

    fn load_inner(
        self,
        source: Source,
        markdown: bool,
        mut stage_finished: impl FnMut(&'static str),
    ) -> Result<View<S>, Error> {
        profiling::function_scope!();
        #[cfg(not(feature = "markdown"))]
        let _ = markdown;
        let (file, content, app, path) = match source {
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
        let mut lists = self.lists;
        late::attach(&mut lists, self.late, None)
            .map_err(|message| Error::at(&file, "", 0, message))?;
        let mut widgets = self.widgets;
        #[allow(unused_mut)]
        let mut flat = super::package::flatten(self.packages, &mut widgets)
            .map_err(|message| Error::at(&file, "", 0, message))?;
        #[cfg(feature = "markdown")]
        let elements =
            super::markdown::register_elements(self.markdown_elements, &mut flat, widgets.len())
                .map_err(|message| Error::at(&file, "", 0, message))?;
        let resolver = source::Resolver {
            app,
            depends: flat.roots,
            packages: flat.files.into(),
            #[cfg(feature = "markdown")]
            markdown,
            #[cfg(feature = "markdown")]
            elements,
        };
        let mut read = vec![(path.clone(), Ok(content.clone()))];
        stage_finished("source");
        let bundle = resolver.bundle(&file, content, &mut read)?;
        stage_finished("parse and imports");
        let registry = template::Registry::new(
            &self.bindings,
            &self.actions,
            &self.validators,
            &lists,
            &widgets,
            &self.enums,
            &flat.scopes,
        )
        .map_err(|message| Error::at(&file, "", 0, message))?;
        stage_finished("registry");
        let root = registry.compile(&bundle)?;
        stage_finished("compile");
        #[cfg(not(target_arch = "wasm32"))]
        let watcher = path.map(|path| source::Watcher::start(path, resolver.clone(), read));
        #[cfg(target_arch = "wasm32")]
        let _ = read;
        #[cfg(target_arch = "wasm32")]
        let _ = path;
        static NEXT_INSTANCE: AtomicU64 = AtomicU64::new(1);
        let view = View {
            root,
            bindings: self.bindings,
            actions: self.actions,
            validators: self.validators,
            lists,
            widgets,
            enums: self.enums,
            package_scopes: flat.scopes,
            #[cfg(feature = "markdown")]
            markdown_options: self.markdown_options,
            #[cfg(feature = "markdown")]
            clicked_link: None,
            error_window: self.error_window,
            file,
            resolver,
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
        };
        drop(registry);
        drop(bundle);
        stage_finished("mount and cleanup");
        Ok(view)
    }
}

/// One mounted template; state is always owned by the caller.
pub struct View<S> {
    root: Node,
    bindings: Vec<Binding<S>>,
    actions: Vec<Action<S>>,
    validators: Vec<Validator<S>>,
    lists: Vec<List<S>>,
    widgets: Vec<Widget<S>>,
    enums: Vec<&'static EnumInfo>,
    /// Each package's widgets, as ranges of `widgets`, and enums.
    package_scopes: Vec<super::package::Scope>,
    #[cfg(feature = "markdown")]
    markdown_options: crate::markdown::Options,
    /// The link clicked in Markdown on the last show.
    #[cfg(feature = "markdown")]
    clicked_link: Option<String>,
    error_window: bool,
    instance: egui::Id,
    /// The root file's name; its imports resolve from it.
    file: String,
    resolver: source::Resolver,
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
            validators: vec![],
            lists: vec![],
            widgets: vec![],
            packages: vec![],
            enums: vec![],
            late: vec![],
            error_window: true,
            #[cfg(feature = "markdown")]
            markdown_elements: vec![],
            #[cfg(feature = "markdown")]
            markdown_options: Default::default(),
        }
    }
    /// A builder with everything `S` marks for `#[derive(ecml::Bind)]`; see [`Bind`].
    pub fn derived() -> Builder<S>
    where
        S: Bind,
    {
        S::register(Self::builder())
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
    /// The document of a root file loaded with [`Builder::load_markdown`], as last
    /// compiled, so it follows reloads and [`View::replace`]: its headings for an
    /// outline, and its front matter, such as a page title. `None` for an ECML root.
    #[cfg(feature = "markdown")]
    pub fn markdown(&self) -> Option<&crate::markdown::Doc> {
        match &*self.root.kind {
            template::Kind::Markdown(markdown) => Some(&markdown.doc),
            _ => None,
        }
    }
    /// The target of the link clicked on the last show, as written, in any Markdown the
    /// view draws: the root file, mapped elements' content and `<markdown>` elements.
    /// Whether it also opened follows [`Builder::markdown_options`].
    #[cfg(feature = "markdown")]
    pub fn clicked_link(&self) -> Option<&str> {
        self.clicked_link.as_deref()
    }
    /// Scrolls the Markdown root file to the heading with `slug`, from
    /// [`markdown::Doc::headings`](crate::markdown::Doc::headings), the next time the
    /// view is shown in the viewport of `ctx`. The view must be in a scroll area. A
    /// clicked `[link](#slug)` does the same unless [`Builder::markdown_options`] turns
    /// anchors off.
    #[cfg(feature = "markdown")]
    pub fn scroll_to_heading(&self, ctx: &egui::Context, slug: &str) {
        let id = markdown::instance_doc_id(self.instance.with(ctx.viewport_id()));
        crate::markdown::scroll_to_heading(ctx, id, slug);
    }
    /// Queue a replacement of the root file for the next frame; its imports are read
    /// again too. Invalid replacements preserve the current tree.
    pub fn replace(&mut self, text: impl Into<String>) {
        self.pending = Some(source::Candidate {
            parsed: self.resolver.bundle(&self.file, text.into(), &mut vec![]),
        });
    }
    /// Draws the view into `ui`, reading and writing `state`, in the theme set with
    /// [`set_theme`](crate::set_theme), light or dark as `ui` is.
    pub fn show(&mut self, ui: &mut egui::Ui, state: &mut S) {
        profiling::function_scope!();
        let theme = &crate::theme::current(ui);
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
                        &self.validators,
                        &self.lists,
                        &self.widgets,
                        &self.enums,
                        &self.package_scopes,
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
            validators: &self.validators,
            forms: vec![],
            invalid: false,
            #[cfg(feature = "markdown")]
            elements: vec![],
            #[cfg(feature = "markdown")]
            markdown_options: self.markdown_options,
            #[cfg(feature = "markdown")]
            clicked_link: None,
            windows: vec![],
            window_open: false,
        };
        render::render(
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
            #[cfg(feature = "markdown")]
            clicked_link,
            ..
        } = runtime;
        #[cfg(feature = "markdown")]
        {
            self.clicked_link = clicked_link;
        }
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
                Event::Row {
                    lists,
                    action,
                    path,
                    keys,
                } => eval::run_row_handler(&mut self.lists, state, &lists, action, &*path, &keys),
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
