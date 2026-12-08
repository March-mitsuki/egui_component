//! Markdown documents drawn with this crate's theme and components.
//!
//! [`Doc::parse`] reads a document once: CommonMark with GitHub's tables, task lists,
//! strikethrough and alerts, an optional front matter, and code blocks that include a
//! file. [`render`] draws it every frame, and calls a mapping function for each block
//! element first, so an application can draw headings, code blocks, quotes and the rest
//! its own way, as MDX's `components` do. See `MARKDOWN_DESIGN.md` in the repository.
//!
//! Strong text and headings use the Bold weight of [`Style::text`]'s font family.
//! egui's default fonts have a single weight, so load a font with weights through
//! [`FONT_MANAGER`](crate::consts::FONT_MANAGER) for them to stand out.
//!
//! ```no_run
//! # fn show(ui: &mut egui::Ui, theme: &egui_component::theme::Theme) {
//! use egui_component::markdown;
//!
//! let doc = markdown::Doc::parse("# Hello\n\nSome *text*.", Default::default()).unwrap();
//! markdown::render(ui, "doc", &doc, markdown::Style::new(theme), Default::default(),
//!     |_, _, _| false);
//! # }
//! ```
mod parse;
mod render;
mod style;
#[cfg(test)]
mod tests;

use parse::Block;
pub use render::{Children, render, scroll_to_heading};
#[allow(unused_imports)]
pub(crate) use render::{Map, Outline, render_content, render_with_id};
pub use style::{AlertColors, Style};

/// A document, parsed once and drawn every frame with [`render`].
#[derive(Clone, Debug, PartialEq)]
pub struct Doc {
    blocks: Vec<Block>,
    headings: Vec<Heading>,
    front_matter: Vec<(String, String)>,
    imports: Vec<String>,
}

impl Doc {
    /// Parses `source`. Fails on a front matter that is not `key: value` lines, and on a
    /// `file=` code block that [`ParseOptions::include`] does not resolve.
    pub fn parse(source: &str, options: ParseOptions<'_>) -> Result<Self, Error> {
        let include = |path: &str| match options.include {
            None => Err("needs ParseOptions::include".to_owned()),
            Some(include) => include(path)
                .map(str::to_owned)
                .ok_or_else(|| "not a file ParseOptions::include knows".to_owned()),
        };
        Self::parse_with(source, &include)
    }

    /// [`Doc::parse`] with `file=` paths resolved by `include`, whose error message
    /// follows the path in the parse error.
    pub(crate) fn parse_with(source: &str, include: parse::Resolve<'_>) -> Result<Self, Error> {
        let parsed = parse::parse(source, include)?;
        Ok(Self {
            blocks: parsed.blocks,
            headings: parsed.headings,
            front_matter: parsed.front_matter,
            imports: parsed.imports,
        })
    }

    /// Every heading, in order, with a slug unique within the document, made as GitHub
    /// makes heading anchors. Use it for an outline; [`scroll_to_heading`] takes the
    /// slug.
    pub fn headings(&self) -> &[Heading] {
        &self.headings
    }

    /// The front matter's `key: value` pairs, in order, values as written (surrounding
    /// double quotes removed). Empty without a front matter.
    pub fn front_matter(&self) -> &[(String, String)] {
        &self.front_matter
    }

    /// The value of front matter key `key`, if present.
    pub fn front_matter_value(&self, key: &str) -> Option<&str> {
        self.front_matter
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// Every block element, with the elements inside it.
    #[cfg_attr(not(feature = "ecml"), allow(dead_code))]
    pub(crate) fn outline(&self) -> Vec<Outline<'_>> {
        render::outline(&self.blocks)
    }

    /// The front matter's `import` lines, as written, for ECML.
    #[allow(dead_code)]
    pub(crate) fn imports(&self) -> &[String] {
        &self.imports
    }
}

/// Resolves a `file=` path to its text; see [`ParseOptions::include`].
pub type Include<'a> = &'a dyn Fn(&str) -> Option<&'static str>;

/// How [`Doc::parse`] reads a document.
#[derive(Clone, Copy, Default)]
pub struct ParseOptions<'a> {
    /// Resolves the path of a ```` ```rust file=PATH ```` code block to the text it
    /// shows, usually from `include_str!`, so the code shown is the file the compiler
    /// checked. `None` makes every `file=` block an error.
    pub include: Option<Include<'a>>,
}

impl<'a> ParseOptions<'a> {
    pub fn include(mut self, include: Include<'a>) -> Self {
        self.include = Some(include);
        self
    }
}

/// A document that cannot be parsed, with the 1-based line of the problem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub line: usize,
    pub message: String,
}

impl Error {
    fn new(line: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for Error {}

/// A heading of a [`Doc`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heading {
    /// 1 to 6, as `#` to `######`.
    pub level: u8,
    /// The heading's text, without formatting.
    pub text: String,
    /// Its anchor, unique within the document.
    pub slug: String,
}

/// The kind of a GitHub alert, `> [!NOTE]` and its siblings. With the `ecml` feature,
/// templates import it as `import type { Alert } from "egui_component"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "ecml", derive(crate::ecml::Enum))]
pub enum Alert {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}

impl Alert {
    /// The title drawn above the alert's content, as on GitHub.
    pub fn title(self) -> &'static str {
        match self {
            Self::Note => "Note",
            Self::Tip => "Tip",
            Self::Important => "Important",
            Self::Warning => "Warning",
            Self::Caution => "Caution",
        }
    }
}

/// A block element, as the mapping function of [`render`] receives it. Names follow
/// MDX's and HTML's: `Heading` is `h1`–`h6`, `CodeBlock` is `pre`, and so on.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Element<'a> {
    /// `h1`–`h6`.
    Heading {
        level: u8,
        slug: &'a str,
        /// The heading's text, without formatting.
        text: &'a str,
    },
    /// `p`.
    Paragraph,
    /// `pre`: a fenced or indented code block, after includes.
    CodeBlock {
        lang: Option<&'a str>,
        code: &'a str,
    },
    /// `blockquote`; `kind` is set for a GitHub alert.
    BlockQuote { kind: Option<Alert> },
    /// `img`: an image alone in its paragraph. Images among text show their
    /// description.
    Image {
        src: &'a str,
        alt: &'a str,
        title: Option<&'a str>,
    },
    /// `hr`.
    Rule,
    /// `table`, with each column's alignment (`None` when not given).
    Table {
        alignments: &'a [Option<egui::Align>],
    },
    /// `ul` and `ol`.
    List { ordered: bool, start: u64 },
    /// `li`; `task` is the checkbox of a task list item.
    Item { task: Option<bool> },
    /// Raw HTML, drawn as its source unless mapped.
    Html { source: &'a str },
}

impl Element<'_> {
    /// Which element this is, without its data.
    pub fn kind(&self) -> ElementKind {
        match self {
            Self::Heading { .. } => ElementKind::Heading,
            Self::Paragraph => ElementKind::Paragraph,
            Self::CodeBlock { .. } => ElementKind::CodeBlock,
            Self::BlockQuote { .. } => ElementKind::BlockQuote,
            Self::Image { .. } => ElementKind::Image,
            Self::Rule => ElementKind::Rule,
            Self::Table { .. } => ElementKind::Table,
            Self::List { .. } => ElementKind::List,
            Self::Item { .. } => ElementKind::Item,
            Self::Html { .. } => ElementKind::Html,
        }
    }
}

/// An [`Element`] without its data, as [`std::io::ErrorKind`] is to
/// [`std::io::Error`]: what ECML's `Builder::markdown_element` maps. One kind covers
/// every heading level and both list types; the element's fields tell them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ElementKind {
    Heading,
    Paragraph,
    CodeBlock,
    BlockQuote,
    Image,
    Rule,
    Table,
    List,
    Item,
    Html,
}

/// Behavior of [`render`], separate from visual styling.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// Whether text can be selected and copied. Defaults to `true`.
    pub selectable: bool,
    /// Whether a clicked `#slug` link scrolls to that heading, as [`scroll_to_heading`]
    /// does. Defaults to `true`. Either way the link is reported in
    /// [`Response::clicked_link`].
    pub open_anchors: bool,
    /// Where any other clicked link opens, as [`link::Options::open`]: a new tab with a
    /// modifier key held, and on native the system browser either way. `None` opens
    /// nothing, to handle links yourself from [`Response::clicked_link`], such as
    /// relative links to other pages of an application. Defaults to
    /// `Some(Target::SameTab)`.
    ///
    /// [`link::Options::open`]: crate::components::link::Options::open
    pub open_urls: Option<crate::components::link::Target>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            selectable: true,
            open_anchors: true,
            open_urls: Some(crate::components::link::Target::SameTab),
        }
    }
}

impl Options {
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }
    pub fn open_anchors(mut self, open_anchors: bool) -> Self {
        self.open_anchors = open_anchors;
        self
    }
    pub fn open_urls(mut self, open_urls: Option<crate::components::link::Target>) -> Self {
        self.open_urls = open_urls;
        self
    }
}

/// What [`render`] returns.
pub struct Response {
    /// The whole document. Its id is the same every frame: [`scroll_to_heading`] takes
    /// it.
    pub response: egui::Response,
    /// The target of the link clicked this frame, as written in the document.
    pub clicked_link: Option<String>,
}
