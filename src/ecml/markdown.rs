//! Markdown files with ECML in them, loaded by [`Builder::load_markdown`]: front matter
//! `import` lines, ECML elements between the paragraphs, and ```` ```ecml preview ````
//! blocks drawn beside their code. See `MARKDOWN_DESIGN.md`.
//!
//! The file is read once by this module, which finds the ECML in it with the ECML parser,
//! and then by [`crate::markdown`], which never sees ECML: each element is replaced by a
//! `<!--ecml:N-->` comment spanning the same lines, and each preview's `preview` word by
//! `preview=N`. Both keep every line where it was, so Markdown errors keep their lines,
//! and ECML errors, found in the original text, their lines and columns.
//!
//! [`Builder::load_markdown`]: super::Builder::load_markdown
use super::{
    Error, Source,
    package::Flat,
    parser::{self, Element, Import},
    source::{Files, Loader, PackageFiles, normalize, resolve},
    template::Node,
};
use crate::markdown::{self as md, Doc};
use std::{cell::RefCell, collections::HashMap, sync::Arc};

/// What a Markdown root file holds besides its imports.
pub(super) struct MarkdownUnit {
    pub doc: Arc<Doc>,
    /// The ECML elements between the paragraphs, in order.
    pub blocks: Vec<Element>,
    /// The elements of the `ecml preview` code blocks, in order.
    pub previews: Vec<Element>,
    /// Where each line starts in the text the document was parsed from. ECML elements
    /// are replaced there by comments of their lines, so lines and the text before an
    /// element on its line are those of the file.
    lines: Vec<usize>,
}

impl MarkdownUnit {
    /// The offset in the file `text` of `offset` in the parsed text.
    pub fn file_offset(&self, text: &str, offset: usize) -> usize {
        let line = self.lines.partition_point(|&start| start <= offset) - 1;
        let column = offset - self.lines[line];
        let start = text
            .split_inclusive('\n')
            .take(line)
            .map(str::len)
            .sum::<usize>();
        (start + column).min(text.len())
    }
}

/// A Markdown root file, compiled: the document and the nodes drawn in it.
pub(in crate::ecml) struct MarkdownNode {
    pub doc: Arc<Doc>,
    pub scope: Scope,
}
/// What a mapped element's component draws in its default slot: the content of block
/// `block`, drawn by Markdown.
pub(in crate::ecml) struct ContentNode {
    pub doc: Arc<Doc>,
    pub block: usize,
    pub scope: Scope,
}
/// A `<markdown>` element: its content, and an instance of each mapped component,
/// whose props read the element being drawn.
pub(in crate::ecml) struct MarkdownText {
    pub source: MarkdownSource,
    pub mapped: std::rc::Rc<HashMap<String, Node>>,
}
pub(in crate::ecml) enum MarkdownSource {
    /// Content without interpolation, parsed when the template loads.
    Static(Arc<Doc>),
    /// Content with interpolation, parsed again when the text it makes changes.
    Dynamic(Vec<crate::ecml::template::TextPart>),
}
impl PropArg {
    /// The value a mapped component reads, as `Ref::Element`.
    pub fn value(self) -> crate::ecml::Value {
        use crate::ecml::Value;
        match self {
            Self::String(s) | Self::OptString(Some(s)) => Value::String(s),
            Self::I32(n) => Value::I32(n),
            Self::I64(n) => Value::I64(n),
            Self::OptBool(Some(b)) => Value::Bool(b),
            Self::OptString(None) | Self::OptBool(None) => Value::None,
        }
    }
}
/// The ECML a part of a document draws: the whole document, or a mapped element's
/// content. Each part owns the nodes inside it, down to the next mapped element.
#[derive(Default)]
pub(in crate::ecml) struct Scope {
    /// ECML blocks, by their number.
    pub blocks: HashMap<usize, Node>,
    /// Previews, by their number.
    pub previews: HashMap<usize, Node>,
    /// Mapped elements' instances, by block id.
    pub mapped: HashMap<usize, Node>,
}

/// The id under which a View's Markdown document keeps its egui state, inside the
/// View's own id.
pub(in crate::ecml) const DOC_KEY: &str = "markdown";
/// The tag of a mapped element's content in its component's default slot. The parser
/// rejects `#` in tag names, so no file can write it.
pub(in crate::ecml) const CONTENT_TAG: &str = "#markdown";

/// The elements `Builder::markdown_element` maps.
const ELEMENTS: &[&str] = &[
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "p",
    "hr",
    "table",
    "ul",
    "ol",
    "li",
    "pre",
    "blockquote",
    "img",
];

/// The name `Builder::markdown_element` maps a block by, if it maps it.
pub(in crate::ecml) fn element_name(element: &md::Element<'_>) -> Option<&'static str> {
    use md::Element::*;
    Some(match element {
        Heading { level, .. } => ELEMENTS[(*level as usize).clamp(1, 6) - 1],
        Paragraph => "p",
        Rule => "hr",
        Table { .. } => "table",
        List { ordered: false, .. } => "ul",
        List { ordered: true, .. } => "ol",
        Item { .. } => "li",
        CodeBlock { .. } => "pre",
        BlockQuote { .. } => "blockquote",
        Image { .. } => "img",
        _ => return None,
    })
}

/// A prop a mapped element passes, by type.
pub(in crate::ecml) enum PropArg {
    String(String),
    OptString(Option<String>),
    I32(i32),
    I64(i64),
    OptBool(Option<bool>),
}
impl PropArg {
    pub fn describe(&self) -> &'static str {
        match self {
            Self::String(_) => "String",
            Self::OptString(_) => "Option<String>",
            Self::I32(_) => "i32",
            Self::I64(_) => "i64",
            Self::OptBool(_) => "Option<bool>",
        }
    }
}
/// The props `element` passes, by name.
pub(in crate::ecml) fn element_props(element: &md::Element<'_>) -> Vec<(&'static str, PropArg)> {
    use md::Element::*;
    match element {
        Heading { level, slug, .. } => vec![
            ("level", PropArg::I32(*level as i32)),
            ("slug", PropArg::String((*slug).to_owned())),
        ],
        List {
            ordered: true,
            start,
        } => vec![("start", PropArg::I64(*start as i64))],
        Item { task } => vec![("task", PropArg::OptBool(*task))],
        CodeBlock { lang, code } => vec![
            ("lang", PropArg::OptString(lang.map(str::to_owned))),
            ("code", PropArg::String((*code).to_owned())),
        ],
        BlockQuote { kind } => vec![(
            "kind",
            PropArg::OptString(kind.map(|k| k.title().to_lowercase())),
        )],
        Image { src, alt, title } => vec![
            ("src", PropArg::String((*src).to_owned())),
            ("alt", PropArg::String((*alt).to_owned())),
            ("title", PropArg::OptString(title.map(str::to_owned))),
        ],
        _ => vec![],
    }
}
/// A sample of each element, for checking a mapped component's props before any
/// document uses it.
pub(in crate::ecml) fn sample(name: &str) -> md::Element<'static> {
    use md::Element::*;
    match name {
        "p" => Paragraph,
        "hr" => Rule,
        "table" => Table { alignments: &[] },
        "ul" => List {
            ordered: false,
            start: 1,
        },
        "ol" => List {
            ordered: true,
            start: 1,
        },
        "li" => Item { task: None },
        "pre" => CodeBlock {
            lang: None,
            code: "",
        },
        "blockquote" => BlockQuote { kind: None },
        "img" => Image {
            src: "",
            alt: "",
            title: None,
        },
        heading => Heading {
            level: heading[1..].parse().unwrap_or(1),
            slug: "",
            text: "",
        },
    }
}

/// Registers each mapped element's file as an anonymous package, which scopes it as a
/// package's files are scoped; returns each element's name, package and path.
pub(super) fn register_elements(
    elements: Vec<(String, Source)>,
    flat: &mut Flat,
    widgets: usize,
) -> Result<Vec<(String, usize, String)>, String> {
    let mut result: Vec<(String, usize, String)> = vec![];
    for (element, source) in elements {
        if !ELEMENTS.contains(&element.as_str()) {
            return Err(format!(
                "markdown_element(\"{element}\"): Markdown elements are {}",
                ELEMENTS.join(", ")
            ));
        }
        if result.iter().any(|(e, ..)| *e == element) {
            return Err(format!(
                "markdown_element(\"{element}\") is registered twice"
            ));
        }
        let (loader, path) = match source {
            Source::Inline {
                name,
                text,
                imports,
            } => {
                let path = normalize(&name);
                let mut files: HashMap<String, String> = imports.into_iter().collect();
                files.insert(path.clone(), text);
                (Loader::Inline(files), path)
            }
            #[cfg(not(target_arch = "wasm32"))]
            Source::File(path) => (Loader::File, path.display().to_string()),
        };
        flat.scopes.push(super::package::Scope {
            widgets: widgets..widgets,
            enums: vec![],
        });
        flat.files.push(PackageFiles {
            name: format!("<{element}> mapping"),
            loader,
            depends: flat.roots.clone(),
            anonymous: true,
        });
        result.push((element, flat.files.len() - 1, path));
    }
    Ok(result)
}

const BLOCK: &str = "<!--ecml:";
const PREVIEW: &str = "preview=";

/// The Markdown file `text`, named `file`, read for ECML; `file=` paths are read through
/// `loader`, relative to the file, and recorded in `read` so a watcher sees them.
pub(super) fn unit(
    text: &str,
    file: &str,
    loader: &Loader,
    read: &mut Files,
) -> Result<(Vec<Import>, MarkdownUnit), Error> {
    if text.len() > parser::MAX_BYTES {
        return Err(Error::at(file, text, 0, "file exceeds 256 KiB"));
    }
    let prepared = prepare(text, file)?;
    let read = RefCell::new(read);
    let include = |spec: &str| {
        let path = resolve(file, spec);
        let (disk, result) = loader.read(&path);
        read.borrow_mut().push((disk, result.clone()));
        result.map_err(|message| format!("cannot read {path}: {message}"))
    };
    let doc = Doc::parse_with(&prepared.source, &include).map_err(|e| Error {
        file: file.to_owned(),
        line: e.line,
        column: 1,
        message: e.message,
    })?;
    let lines = std::iter::once(0)
        .chain(prepared.source.match_indices('\n').map(|(at, _)| at + 1))
        .collect();
    Ok((
        prepared.imports,
        MarkdownUnit {
            lines,
            doc: Arc::new(doc),
            blocks: prepared.blocks,
            previews: prepared.previews,
        },
    ))
}

#[derive(Debug)]
struct Prepared {
    /// The text with the ECML replaced as the module describes; lines are unchanged.
    source: String,
    imports: Vec<Import>,
    blocks: Vec<Element>,
    previews: Vec<Element>,
}

/// Finds the front matter's imports, the ECML elements that start a line outside code
/// blocks and comments, and the `ecml preview` code blocks.
fn prepare(text: &str, file: &str) -> Result<Prepared, Error> {
    let mut out = String::with_capacity(text.len());
    // `text[..copied]` is in `out` already.
    let mut copied = 0;
    let mut imports = vec![];
    let mut blocks = vec![];
    let mut previews = vec![];
    let mut lines = Lines { text, pos: 0 };
    if lines.peek().map(str::trim_end) == Some("---") {
        lines.next();
        while let Some((start, line)) = lines.next() {
            let trimmed = line.trim_start();
            if trimmed.trim_end() == "---" {
                break;
            }
            if trimmed.starts_with("import ") {
                let offset = start + line.len() - trimmed.len();
                imports.push(parser::import_at(text, file, offset)?);
            }
        }
    }
    // An open code fence: its character, length, and the preview it holds, with where
    // its code starts.
    let mut fence: Option<(char, usize, Option<usize>)> = None;
    let mut code_start = 0;
    let mut comment = false;
    while let Some((start, line)) = lines.next() {
        let trimmed = line.trim_start();
        let indent = line.len() - trimmed.len();
        if let Some((mark, count, preview)) = fence {
            if closes(trimmed, mark, count) {
                fence = None;
                if preview.is_some() {
                    previews.push(preview_element(text, file, code_start, start)?);
                }
            }
            continue;
        }
        if comment {
            comment = !line.contains("-->");
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("<!--") {
            comment = !rest.contains("-->");
            continue;
        }
        if let Some((mark, count)) = opens(trimmed) {
            let info = &trimmed[count..];
            let mut words = info.split_whitespace();
            let preview = (words.next() == Some("ecml") && words.any(|w| w == "preview"))
                .then_some(previews.len());
            if let Some(n) = preview {
                // `preview` becomes `preview=N`, which the drawing finds the preview by.
                let at = start + indent + count + word_at(info, "preview");
                out.push_str(&text[copied..at]);
                out.push_str(&format!("{PREVIEW}{n}"));
                copied = at + "preview".len();
            }
            fence = Some((mark, count, preview));
            code_start = start + line.len();
            continue;
        }
        if !starts_element(trimmed) {
            continue;
        }
        let offset = start + indent;
        let (element, end) = parser::element_at(text, file, offset)?;
        let line_end = text[end..].find('\n').map_or(text.len(), |i| end + i);
        if !text[end..line_end].trim().is_empty() {
            return Err(Error::at(
                file,
                text,
                end,
                "an ECML element ends its line; start the text after it on a new line",
            ));
        }
        // A comment spanning the same lines, each indented as before, so the element
        // stays in the list item or other container it was written in.
        out.push_str(&text[copied..offset]);
        out.push_str(&format!("{BLOCK}{}", blocks.len()));
        for line in text[offset..end].split('\n').skip(1) {
            out.push('\n');
            out.push_str(&line[..line.len() - line.trim_start().len()]);
        }
        out.push_str("-->");
        copied = end;
        blocks.push(element);
        lines.pos = line_end;
    }
    if let Some((_, _, Some(_))) = fence {
        previews.push(preview_element(text, file, code_start, text.len())?);
    }
    out.push_str(&text[copied..]);
    Ok(Prepared {
        source: out,
        imports,
        blocks,
        previews,
    })
}

/// The one element of a preview whose code is `text[start..end]`.
fn preview_element(text: &str, file: &str, start: usize, end: usize) -> Result<Element, Error> {
    let code = &text[start..end];
    let Some(first) = code.find(|c: char| !c.is_whitespace()) else {
        return Err(Error::at(
            file,
            text,
            start,
            "an ecml preview block is empty",
        ));
    };
    let (element, after) = parser::element_at(&text[..end], file, start + first)?;
    if !text[after..end].trim().is_empty() {
        return Err(Error::at(
            file,
            text,
            after,
            "an ecml preview block holds one element; wrap several in a <layout>",
        ));
    }
    Ok(element)
}

/// Lines with their offsets, each with its `\n`.
struct Lines<'a> {
    text: &'a str,
    pos: usize,
}
impl<'a> Lines<'a> {
    fn peek(&self) -> Option<&'a str> {
        (self.pos < self.text.len()).then(|| {
            let rest = &self.text[self.pos..];
            rest.find('\n').map_or(rest, |i| &rest[..=i])
        })
    }
    fn next(&mut self) -> Option<(usize, &'a str)> {
        let line = self.peek()?;
        let start = self.pos;
        self.pos += line.len();
        Some((start, line))
    }
}

/// A code fence: three or more backticks or tildes.
fn opens(line: &str) -> Option<(char, usize)> {
    let mark = line.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let count = line.chars().take_while(|c| *c == mark).count();
    (count >= 3).then_some((mark, count))
}
fn closes(line: &str, mark: char, count: usize) -> bool {
    let line = line.trim_end();
    line.len() >= count && line.chars().all(|c| c == mark)
}
/// Where the word `word` starts in `text`, which holds it.
fn word_at(text: &str, word: &str) -> usize {
    let mut at = 0;
    for part in text.split_inclusive(char::is_whitespace) {
        if part.trim_end() == word {
            return at;
        }
        at += part.len();
    }
    unreachable!("the info string holds the word")
}
/// Whether a line starts an ECML element: `<` and a tag name, not an autolink such as
/// `<https://...>` or `<name@example.com>`.
fn starts_element(line: &str) -> bool {
    let Some(rest) = line.strip_prefix('<') else {
        return false;
    };
    if !rest.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return false;
    }
    let after = rest.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || "_-.".contains(c));
    after.is_empty() || after.starts_with(|c: char| c.is_whitespace() || c == '/' || c == '>')
}

/// The ECML block a Markdown HTML block stands for, if any.
pub(in crate::ecml) fn block_index(html: &str) -> Option<usize> {
    index(html, BLOCK)
}
/// The preview a code block's info string names, if any.
pub(in crate::ecml) fn preview_index(info: &str) -> Option<usize> {
    info.split_whitespace().find_map(|w| index(w, PREVIEW))
}
fn index(text: &str, prefix: &str) -> Option<usize> {
    let rest = text.strip_prefix(prefix)?;
    let digits = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    rest[..digits].parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elements_become_comments_on_the_same_lines() {
        let text = "# Title\n\n<layout>\n  <text>Hi</text>\n</layout>\n\nAfter <b>.\n";
        let prepared = prepare(text, "page.md").unwrap();
        assert_eq!(prepared.blocks.len(), 1);
        assert_eq!(prepared.blocks[0].tag, "layout");
        assert_eq!(
            prepared.source,
            "# Title\n\n<!--ecml:0\n  \n-->\n\nAfter <b>.\n"
        );
    }

    #[test]
    fn code_comments_and_autolinks_are_not_elements() {
        let text = "```html\n<button>x</button>\n```\n\n<!--\n<button>y</button>\n-->\n\n<https://example.com>\n";
        let prepared = prepare(text, "page.md").unwrap();
        assert!(prepared.blocks.is_empty());
        assert_eq!(prepared.source, text);
    }

    #[test]
    fn previews_are_numbered_in_their_info_string() {
        let text = "```ecml preview\n<button>Go</button>\n```\n";
        let prepared = prepare(text, "page.md").unwrap();
        assert_eq!(prepared.previews[0].tag, "button");
        assert!(prepared.source.starts_with("```ecml preview=0\n"));
    }

    #[test]
    fn errors_point_into_the_markdown_file() {
        let text = "# Title\n\nText.\n\n<button>Go</buton>\n";
        let error = prepare(text, "page.md").unwrap_err();
        assert_eq!((error.file.as_str(), error.line), ("page.md", 5));
        let error = prepare("<text>a</text> b\n", "page.md").unwrap_err();
        assert_eq!((error.line, error.column), (1, 15));
    }
}
