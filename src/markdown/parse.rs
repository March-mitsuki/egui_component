//! Markdown source to the blocks [`Doc`](super::Doc) keeps: owned, so a document is
//! parsed once and drawn every frame.
use super::{Alert, Error, Heading};
use pulldown_cmark::{
    Alignment, BlockQuoteKind, CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd,
};
use std::ops::Range;

/// A run of text in one style; `link` is an index into [`Inlines::links`].
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Span {
    pub text: String,
    pub emphasis: bool,
    pub strong: bool,
    pub strikethrough: bool,
    pub code: bool,
    pub link: Option<usize>,
}

/// The text of a heading, a paragraph or a table cell.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Inlines {
    pub spans: Vec<Span>,
    pub links: Vec<String>,
}
impl Inlines {
    pub fn plain(&self) -> String {
        self.spans.iter().map(|s| s.text.as_str()).collect()
    }
    fn is_empty(&self) -> bool {
        self.spans.iter().all(|s| s.text.trim().is_empty())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Block {
    /// Unique within the document, in source order: ids of what a block keeps in egui.
    pub id: usize,
    /// Where the block starts in the source, front matter included.
    pub offset: usize,
    pub kind: BlockKind,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum BlockKind {
    Heading {
        level: u8,
        slug: String,
        text: Inlines,
        /// `text` without formatting.
        plain: String,
    },
    Paragraph(Inlines),
    CodeBlock {
        lang: Option<String>,
        /// The info string after the language, as written.
        info: String,
        code: String,
    },
    BlockQuote {
        kind: Option<Alert>,
        blocks: Vec<Block>,
    },
    Image {
        src: String,
        alt: String,
        title: Option<String>,
    },
    Rule,
    Table {
        alignments: Vec<Option<egui::Align>>,
        head: Vec<Inlines>,
        rows: Vec<Vec<Inlines>>,
    },
    List {
        start: Option<u64>,
        items: Vec<Block>,
    },
    Item {
        task: Option<bool>,
        blocks: Vec<Block>,
    },
    Html(String),
}

pub(super) struct Parsed {
    pub blocks: Vec<Block>,
    pub headings: Vec<Heading>,
    pub front_matter: Vec<(String, String)>,
    pub imports: Vec<String>,
}

/// Resolves a `file=` path to its text, or says why it cannot.
pub(crate) type Resolve<'a> = &'a dyn Fn(&str) -> Result<String, String>;

pub(super) fn parse(source: &str, include: Resolve<'_>) -> Result<Parsed, Error> {
    let (front_matter, imports, body_start) = front_matter(source)?;
    let body = &source[body_start..];
    let mut flags = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_GFM;
    flags.remove(Options::ENABLE_SMART_PUNCTUATION);
    let mut builder = Builder {
        events: Parser::new_ext(body, flags).into_offset_iter().collect(),
        at: 0,
        source,
        offset: body_start,
        include,
        next_id: 0,
        headings: vec![],
        slugs: Default::default(),
        image: None,
    };
    let blocks = builder.blocks(None)?;
    Ok(Parsed {
        blocks,
        headings: builder.headings,
        front_matter,
        imports,
    })
}

/// The front matter's `key: value` lines and `import` lines, and where the body starts.
#[allow(clippy::type_complexity)]
fn front_matter(source: &str) -> Result<(Vec<(String, String)>, Vec<String>, usize), Error> {
    let mut lines = source.split_inclusive('\n');
    if lines.next().map(str::trim_end) != Some("---") {
        return Ok((vec![], vec![], 0));
    }
    let mut offset = source.find('\n').map_or(source.len(), |i| i + 1);
    let (mut pairs, mut imports) = (vec![], vec![]);
    for (index, line) in lines.enumerate() {
        let number = index + 2;
        offset += line.len();
        let line = line.trim();
        if line == "---" {
            return Ok((pairs, imports, offset));
        }
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with("import ") {
            imports.push(line.to_owned());
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            return Err(Error::new(
                number,
                format!("front matter takes `key: value` lines, not `{line}`"),
            ));
        };
        let value = value.trim();
        let value = value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .unwrap_or(value);
        pairs.push((key.trim().to_owned(), value.to_owned()));
    }
    Err(Error::new(
        1,
        "front matter opened with `---` is never closed",
    ))
}

/// GitHub's heading anchors: lowercase, punctuation dropped, spaces as `-`.
pub(super) fn slug(text: &str) -> String {
    text.trim()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            '-' | '_' => Some(c),
            c if c.is_alphanumeric() => Some(c),
            _ => None,
        })
        .flat_map(char::to_lowercase)
        .collect()
}

struct Builder<'s, 'o> {
    events: Vec<(Event<'s>, Range<usize>)>,
    at: usize,
    source: &'s str,
    /// Where the body starts in `source`, after the front matter.
    offset: usize,
    include: Resolve<'o>,
    next_id: usize,
    headings: Vec<Heading>,
    slugs: std::collections::HashMap<String, usize>,
    /// An image alone in the paragraph being read, which becomes an image block.
    image: Option<BlockKind>,
}

impl Builder<'_, '_> {
    fn id(&mut self) -> usize {
        self.next_id += 1;
        self.next_id - 1
    }
    fn line(&self, range: &Range<usize>) -> usize {
        self.source[..self.offset + range.start]
            .matches('\n')
            .count()
            + 1
    }
    fn block(&mut self, kind: BlockKind, start: usize) -> Block {
        Block {
            id: self.id(),
            offset: self.offset + start,
            kind,
        }
    }

    /// Blocks up to the end of `until`, or of the document; text outside a paragraph,
    /// as in a tight list item, becomes one.
    fn blocks(&mut self, until: Option<TagEnd>) -> Result<Vec<Block>, Error> {
        let mut blocks = vec![];
        while self.at < self.events.len() {
            let (event, range) = self.events[self.at].clone();
            match event {
                Event::End(end) if Some(end) == until => {
                    self.at += 1;
                    return Ok(blocks);
                }
                Event::Start(tag) if is_block(&tag) => {
                    self.at += 1;
                    let block = self.start(tag, range)?;
                    blocks.extend(block);
                }
                Event::Rule => {
                    self.at += 1;
                    blocks.push(self.block(BlockKind::Rule, range.start));
                }
                Event::Html(_) => {
                    let mut html = String::new();
                    while let Some((Event::Html(text), _)) = self.events.get(self.at) {
                        html.push_str(text);
                        self.at += 1;
                    }
                    let html = html.trim_end().to_owned();
                    blocks.push(self.block(BlockKind::Html(html), range.start));
                }
                Event::TaskListMarker(_) => self.at += 1,
                _ => {
                    // Inline content outside a paragraph.
                    let at = self.at;
                    let inlines = self.inlines(None);
                    if self.at == at {
                        // An end that is not ours: skip it.
                        self.at += 1;
                    }
                    if !inlines.is_empty() {
                        blocks.push(self.paragraph(inlines, range.start));
                    }
                }
            }
        }
        Ok(blocks)
    }

    fn start(&mut self, tag: Tag<'_>, range: Range<usize>) -> Result<Option<Block>, Error> {
        Ok(Some(match tag {
            Tag::Heading { level, .. } => {
                let text = self.inlines(Some(TagEnd::Heading(level)));
                let level = heading_level(level);
                let plain = text.plain();
                let base = slug(&plain);
                let count = self.slugs.entry(base.clone()).or_insert(0);
                let slug = if *count == 0 {
                    base
                } else {
                    format!("{base}-{count}")
                };
                *count += 1;
                self.headings.push(Heading {
                    level,
                    text: plain.clone(),
                    slug: slug.clone(),
                });
                self.block(
                    BlockKind::Heading {
                        level,
                        slug,
                        text,
                        plain,
                    },
                    range.start,
                )
            }
            Tag::Paragraph => {
                let inlines = self.inlines(Some(TagEnd::Paragraph));
                if inlines.is_empty() && self.image.is_none() {
                    return Ok(None);
                }
                if let Some(image) = self.image.take()
                    && inlines.is_empty()
                {
                    return Ok(Some(self.block(image, range.start)));
                }
                self.image = None;
                self.paragraph(inlines, range.start)
            }
            Tag::CodeBlock(kind) => {
                let mut code = String::new();
                while let Some((Event::Text(text), _)) = self.events.get(self.at) {
                    code.push_str(text);
                    self.at += 1;
                }
                self.at += 1; // the end
                let (lang, info, file) = match kind {
                    CodeBlockKind::Indented => (None, String::new(), None),
                    CodeBlockKind::Fenced(info) => info_string(&info),
                };
                if let Some(path) = file {
                    let line = self.line(&range);
                    code = (self.include)(&path)
                        .map_err(|message| Error::new(line, format!("`file={path}`: {message}")))?;
                }
                if code.ends_with('\n') {
                    code.pop();
                }
                self.block(BlockKind::CodeBlock { lang, info, code }, range.start)
            }
            Tag::BlockQuote(kind) => {
                let blocks = self.blocks(Some(TagEnd::BlockQuote(kind)))?;
                let kind = kind.map(|kind| match kind {
                    BlockQuoteKind::Note => Alert::Note,
                    BlockQuoteKind::Tip => Alert::Tip,
                    BlockQuoteKind::Important => Alert::Important,
                    BlockQuoteKind::Warning => Alert::Warning,
                    BlockQuoteKind::Caution => Alert::Caution,
                });
                self.block(BlockKind::BlockQuote { kind, blocks }, range.start)
            }
            Tag::List(start) => {
                let items = self.blocks(Some(TagEnd::List(start.is_some())))?;
                self.block(BlockKind::List { start, items }, range.start)
            }
            Tag::Item => {
                // In a loose list the marker opens the item's first paragraph.
                let marker = match self.events.get(self.at) {
                    Some((Event::Start(Tag::Paragraph), _)) => self.at + 1,
                    _ => self.at,
                };
                let task = match self.events.get(marker) {
                    Some((Event::TaskListMarker(checked), _)) => Some(*checked),
                    _ => None,
                };
                let blocks = self.blocks(Some(TagEnd::Item))?;
                self.block(BlockKind::Item { task, blocks }, range.start)
            }
            Tag::Table(alignments) => {
                let alignments = alignments
                    .into_iter()
                    .map(|a| match a {
                        Alignment::None => None,
                        Alignment::Left => Some(egui::Align::Min),
                        Alignment::Center => Some(egui::Align::Center),
                        Alignment::Right => Some(egui::Align::Max),
                    })
                    .collect();
                let (mut head, mut rows) = (vec![], vec![]);
                while let Some((event, _)) = self.events.get(self.at).cloned() {
                    self.at += 1;
                    match event {
                        Event::Start(Tag::TableHead) => head = self.cells(TagEnd::TableHead),
                        Event::Start(Tag::TableRow) => rows.push(self.cells(TagEnd::TableRow)),
                        Event::End(TagEnd::Table) => break,
                        _ => {}
                    }
                }
                self.block(
                    BlockKind::Table {
                        alignments,
                        head,
                        rows,
                    },
                    range.start,
                )
            }
            Tag::HtmlBlock => {
                let mut html = String::new();
                while let Some((event, _)) = self.events.get(self.at) {
                    self.at += 1;
                    match event {
                        Event::End(TagEnd::HtmlBlock) => break,
                        Event::Html(text) | Event::Text(text) => html.push_str(text),
                        _ => {}
                    }
                }
                self.block(BlockKind::Html(html.trim_end().to_owned()), range.start)
            }
            // Footnotes, definition lists and metadata are not enabled; skip what is
            // inside.
            other => {
                let end = other.to_end();
                let mut depth = 1;
                while let Some((event, _)) = self.events.get(self.at) {
                    self.at += 1;
                    match event {
                        Event::Start(t) if t.to_end() == end => depth += 1,
                        Event::End(e) if *e == end => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                return Ok(None);
            }
        }))
    }

    fn paragraph(&mut self, inlines: Inlines, start: usize) -> Block {
        self.block(BlockKind::Paragraph(inlines), start)
    }

    fn cells(&mut self, until: TagEnd) -> Vec<Inlines> {
        let mut cells = vec![];
        while let Some((event, _)) = self.events.get(self.at).cloned() {
            self.at += 1;
            match event {
                Event::Start(Tag::TableCell) => cells.push(self.inlines(Some(TagEnd::TableCell))),
                Event::End(end) if end == until => break,
                _ => {}
            }
        }
        cells
    }

    /// Inline events up to the end of `until`, or, with `None`, up to the next block.
    /// An image alone in a paragraph is left in `self.image` for the paragraph to become.
    fn inlines(&mut self, until: Option<TagEnd>) -> Inlines {
        let mut out = Inlines::default();
        let (mut emphasis, mut strong, mut strikethrough) = (0, 0, 0);
        let mut link: Option<usize> = None;
        let mut image: Option<(String, String, Option<String>)> = None;
        let mut only_image = true;
        while let Some((event, _)) = self.events.get(self.at).cloned() {
            match &event {
                Event::End(end) if Some(*end) == until => {
                    self.at += 1;
                    break;
                }
                Event::Start(tag) if until.is_none() && is_block(tag) => break,
                Event::End(end) if until.is_none() && !is_inline_end(end) => break,
                Event::Html(_) | Event::Rule if until.is_none() => break,
                _ => {}
            }
            self.at += 1;
            let push = |out: &mut Inlines, text: &str, code: bool| {
                out.spans.push(Span {
                    text: text.to_owned(),
                    emphasis: emphasis > 0,
                    strong: strong > 0,
                    strikethrough: strikethrough > 0,
                    code,
                    link,
                });
            };
            match event {
                Event::Text(text) => {
                    if let Some((_, alt, _)) = &mut image {
                        alt.push_str(&text);
                    } else {
                        only_image &= text.trim().is_empty();
                        push(&mut out, &text, false);
                    }
                }
                Event::Code(text) => {
                    only_image = false;
                    push(&mut out, &text, true);
                }
                Event::InlineHtml(text) | Event::Html(text) => {
                    only_image = false;
                    push(&mut out, &text, false);
                }
                Event::SoftBreak => push(&mut out, " ", false),
                Event::HardBreak => push(&mut out, "\n", false),
                Event::Start(Tag::Emphasis) => emphasis += 1,
                Event::End(TagEnd::Emphasis) => emphasis -= 1,
                Event::Start(Tag::Strong) => strong += 1,
                Event::End(TagEnd::Strong) => strong -= 1,
                Event::Start(Tag::Strikethrough) => strikethrough += 1,
                Event::End(TagEnd::Strikethrough) => strikethrough -= 1,
                Event::Start(Tag::Link { dest_url, .. }) => {
                    only_image = false;
                    out.links.push(dest_url.to_string());
                    link = Some(out.links.len() - 1);
                }
                Event::End(TagEnd::Link) => link = None,
                Event::Start(Tag::Image {
                    dest_url, title, ..
                }) => {
                    let title = (!title.is_empty()).then(|| title.to_string());
                    image = Some((dest_url.to_string(), String::new(), title));
                }
                Event::End(TagEnd::Image) => {
                    if let Some((src, alt, title)) = image.take() {
                        if only_image && until == Some(TagEnd::Paragraph) && self.image.is_none() {
                            self.image = Some(BlockKind::Image { src, alt, title });
                        } else {
                            only_image = false;
                            // An image among text shows its description.
                            push(&mut out, &alt, false);
                        }
                    }
                }
                _ => {}
            }
        }
        if !only_image && let Some(BlockKind::Image { alt, .. }) = self.image.take() {
            out.spans.insert(
                0,
                Span {
                    text: alt,
                    ..Default::default()
                },
            );
        }
        out
    }
}

fn is_block(tag: &Tag<'_>) -> bool {
    !matches!(
        tag,
        Tag::Emphasis
            | Tag::Strong
            | Tag::Strikethrough
            | Tag::Link { .. }
            | Tag::Image { .. }
            | Tag::Superscript
            | Tag::Subscript
    )
}

/// The end of an inline tag, which text outside a paragraph reads through.
fn is_inline_end(end: &TagEnd) -> bool {
    matches!(
        end,
        TagEnd::Emphasis
            | TagEnd::Strong
            | TagEnd::Strikethrough
            | TagEnd::Link
            | TagEnd::Image
            | TagEnd::Superscript
            | TagEnd::Subscript
    )
}

fn heading_level(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

/// A fenced block's language, its first word; the rest of its info string; and its
/// `file=` attribute.
fn info_string(info: &str) -> (Option<String>, String, Option<String>) {
    let info = info.trim();
    let lang = info
        .split_whitespace()
        .next()
        .filter(|w| !w.contains('='))
        .map(str::to_owned);
    let rest = match &lang {
        Some(lang) => info[lang.len()..].trim_start(),
        None => info,
    };
    let file = info
        .split_whitespace()
        .find_map(|w| w.strip_prefix("file="))
        .map(|p| p.trim_matches('"').to_owned());
    (lang, rest.to_owned(), file)
}
