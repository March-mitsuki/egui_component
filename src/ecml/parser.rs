//! Deliberately small markup grammar; no HTML recovery or script evaluation.
use super::Error;
use std::collections::BTreeMap;

pub(super) const MAX_BYTES: usize = 256 * 1024;
/// `package/path`: a package's crate name (lowercase, digits and `_`), then a path within
/// the package that does not leave it.
pub(super) fn package_path(path: &str) -> bool {
    let Some((name, rest)) = path.split_once('/') else {
        return false;
    };
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && !rest.is_empty()
        && rest
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

#[derive(Clone, Debug)]
pub(super) struct Attribute {
    pub value: String,
    pub offset: usize,
    /// Written without a value: `e-else`, `#name`, or the bool shorthand, which reads as
    /// `"true"` and which only bool attributes accept.
    pub bare: bool,
}

#[derive(Clone, Debug)]
pub(super) struct Element {
    pub tag: String,
    pub attrs: BTreeMap<String, Attribute>,
    pub children: Vec<Element>,
    pub text: String,
    pub offset: usize,
    /// Where the text content starts in the file.
    #[cfg_attr(not(feature = "markdown"), allow(dead_code))]
    pub text_offset: usize,
}

/// `import Name from "./path.ecml"`: `name` becomes a tag in the importing file.
#[derive(Clone, Debug)]
pub(super) struct Import {
    pub name: String,
    pub path: String,
    pub offset: usize,
}
/// A prop's declared type, as written; the compiler checks the names in it.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum PropType {
    /// `String`, `bool`, `f32`, `icon`, `Color`, `Color32`, ...
    Plain(String),
    /// `&mut T`: a writable path, for e-model.
    Mut(String),
    /// `fn()`: a handler.
    Fn,
    /// `Row<todos>` or `Row<todos.children>`: one row of a registered list.
    Row(String),
    /// `List<todos>`: a whole registered list, for e-for.
    List(String),
    /// `Option<T>`: a prop the caller may leave out or set to `none`.
    Option(Box<PropType>),
}
#[derive(Clone, Debug)]
pub(super) struct Prop {
    pub name: String,
    pub ty: PropType,
    /// The literal after `=`, as written, and its offset.
    pub default: Option<(String, usize)>,
    pub offset: usize,
}
/// One entry of `define Props` or `define type`: a prop, or `..Type` spreading a type's.
#[derive(Clone, Debug)]
pub(super) enum PropEntry {
    Field(Prop),
    Spread { name: String, offset: usize },
}
/// `define type Name { ... }`: a named set of props, in a type file.
#[derive(Clone, Debug)]
pub(super) struct TypeDef {
    pub name: String,
    pub entries: Vec<PropEntry>,
    pub offset: usize,
}
/// `import type { A, B as C } from "path"`.
#[derive(Clone, Debug)]
pub(super) struct TypeImport {
    /// Each name as exported, the name this file uses for it, and where it is written.
    pub names: Vec<(String, String, usize)>,
    /// A file path, as component imports write them, or a package's name alone.
    pub path: String,
    pub offset: usize,
}
#[derive(Clone, Debug)]
pub(super) struct Slot {
    pub name: String,
    pub offset: usize,
}
/// One file: the statements before the root element, and the root. A type file has no
/// root, only `import type` lines and `define type` blocks.
#[derive(Clone, Debug)]
pub(super) struct Document {
    pub imports: Vec<Import>,
    pub type_imports: Vec<TypeImport>,
    /// `define Props { ... }`, if written.
    pub props: Option<(Vec<PropEntry>, usize)>,
    /// `define Slots { ... }`, if written.
    pub slots: Option<(Vec<Slot>, usize)>,
    pub types: Vec<TypeDef>,
    /// `None` for a type file.
    pub root: Option<Element>,
}
impl Document {
    /// The root of a component file; type files are never drawn.
    pub fn root(&self) -> &Element {
        self.root.as_ref().expect("a component file")
    }
}

pub(super) fn parse(source: &str, file: &str) -> Result<Document, Error> {
    let mut p = Parser {
        source,
        file,
        pos: 0,
    };
    if source.len() > MAX_BYTES {
        return Err(p.error("template exceeds 256 KiB"));
    }
    let mut imports: Vec<Import> = vec![];
    let mut type_imports: Vec<TypeImport> = vec![];
    let mut props = None;
    let mut slots = None;
    let mut types: Vec<TypeDef> = vec![];
    // Every name the file brings in or defines, for duplicates.
    let mut names: Vec<String> = vec![];
    let mut taken = |p: &mut Parser, name: &str, offset: usize| {
        if names.iter().any(|n| n == name) {
            p.pos = offset;
            return Err(p.error(format!(
                "'{name}' is imported twice, or imported and defined; a file names each type and component once"
            )));
        }
        names.push(name.to_owned());
        Ok(())
    };
    loop {
        p.space();
        if p.take("<!--") {
            p.comment()?;
        } else if p.word("import") {
            if let Some(import) = p.type_import()? {
                for (_, alias, offset) in &import.names {
                    taken(&mut p, alias, *offset)?;
                }
                type_imports.push(import);
                continue;
            }
            let import = p.import()?;
            taken(&mut p, &import.name.clone(), import.offset)?;
            imports.push(import);
        } else if p.word("define") {
            let offset = p.pos - "define".len();
            p.blank()?;
            let what = p.name(false)?;
            p.space();
            match what.as_str() {
                "Props" if props.is_none() => props = Some((p.props()?, offset)),
                "Slots" if slots.is_none() => slots = Some((p.slots()?, offset)),
                "Props" | "Slots" => {
                    p.pos = offset;
                    return Err(p.error(format!("define {what} is written twice")));
                }
                "type" => {
                    let at = p.pos;
                    let name = p.identifier("a type name")?;
                    taken(&mut p, &name, at)?;
                    p.space();
                    let entries = p.props()?;
                    types.push(TypeDef {
                        name,
                        entries,
                        offset,
                    });
                }
                "enum" => {
                    p.pos = offset;
                    return Err(p.error(
                        "templates do not define enums; write it in Rust with #[derive(ecml::Enum)] and register it with enum_type",
                    ));
                }
                _ => {
                    p.pos = offset;
                    return Err(p.error(format!(
                        "unknown definition 'define {what}'; ECML has define Props, define Slots and define type"
                    )));
                }
            }
        } else {
            break;
        }
    }
    if p.pos == source.len() && !types.is_empty() {
        // A type file: no root, so nothing to draw.
        let stray = imports
            .first()
            .map(|i| (i.offset, "imports components"))
            .or(props.as_ref().map(|(_, o)| (*o, "defines Props")))
            .or(slots.as_ref().map(|(_, o)| (*o, "defines Slots")));
        if let Some((offset, what)) = stray {
            p.pos = offset;
            return Err(p.error(format!(
                "this type file {what}, which only a component file, with a root element, does"
            )));
        }
        return Ok(Document {
            imports,
            type_imports,
            props,
            slots,
            types,
            root: None,
        });
    }
    if let Some(def) = types.first() {
        p.pos = def.offset;
        return Err(p.error(
            "define type belongs in a type file, which has no root element; move it to its own file and import it with import type",
        ));
    }
    if !p.rest().starts_with('<') {
        return Err(p.error(
            "expected import, define or the root element; a file has exactly one root element",
        ));
    }
    let root = p.element(0)?;
    loop {
        p.space();
        if !p.take("<!--") {
            break;
        }
        p.comment()?;
    }
    if p.pos != source.len() {
        return Err(p.error("expected exactly one root element"));
    }
    Ok(Document {
        imports,
        type_imports,
        props,
        slots,
        types,
        root: Some(root),
    })
}

/// The element starting at `offset` in `source`, an ECML block of a Markdown file, and
/// the offset just past it. Offsets and errors are those of the whole file.
#[cfg(feature = "markdown")]
pub(super) fn element_at(
    source: &str,
    file: &str,
    offset: usize,
) -> Result<(Element, usize), Error> {
    let mut p = Parser {
        source,
        file,
        pos: offset,
    };
    let element = p.element(0)?;
    Ok((element, p.pos))
}

/// The `import` line starting at `offset` in `source`, in a Markdown file's front matter.
#[cfg(feature = "markdown")]
pub(super) fn import_at(source: &str, file: &str, offset: usize) -> Result<Import, Error> {
    let mut p = Parser {
        source,
        file,
        pos: offset,
    };
    if !p.word("import") {
        return Err(p.error("expected import"));
    }
    p.import()
}

struct Parser<'a> {
    source: &'a str,
    file: &'a str,
    pos: usize,
}

impl Parser<'_> {
    fn error(&self, message: impl Into<String>) -> Error {
        Error::at(self.file, self.source, self.pos, message)
    }
    fn rest(&self) -> &str {
        &self.source[self.pos..]
    }
    fn space(&mut self) {
        while let Some(c) = self.rest().chars().next().filter(|c| c.is_whitespace()) {
            self.pos += c.len_utf8();
        }
    }
    fn take(&mut self, token: &str) -> bool {
        if self.rest().starts_with(token) {
            self.pos += token.len();
            true
        } else {
            false
        }
    }
    /// Skips a comment whose `<!--` was just taken.
    fn comment(&mut self) -> Result<(), Error> {
        let Some(end) = self.rest().find("-->") else {
            return Err(self.error("unterminated comment"));
        };
        self.pos += end + 3;
        Ok(())
    }
    /// Takes `keyword` when a space follows it, so `important` is not `import`.
    fn word(&mut self, keyword: &str) -> bool {
        let rest = self.rest();
        if rest.starts_with(keyword)
            && rest[keyword.len()..]
                .chars()
                .next()
                .is_some_and(char::is_whitespace)
        {
            self.pos += keyword.len();
            true
        } else {
            false
        }
    }
    /// Whitespace and comments.
    fn gap(&mut self) -> Result<(), Error> {
        loop {
            self.space();
            if !self.take("<!--") {
                return Ok(());
            }
            self.comment()?;
        }
    }
    /// At least one space, without crossing a line.
    fn blank(&mut self) -> Result<(), Error> {
        let start = self.pos;
        while let Some(c) = self
            .rest()
            .chars()
            .next()
            .filter(|c| c.is_whitespace() && *c != '\n')
        {
            self.pos += c.len_utf8();
        }
        if self.pos == start {
            return Err(self.error("expected a space"));
        }
        Ok(())
    }
    /// A name usable in expressions: a letter or '_', then letters, digits and '_'.
    fn identifier(&mut self, what: &str) -> Result<String, Error> {
        let start = self.pos;
        if !self
            .rest()
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        {
            return Err(self.error(format!("expected {what}")));
        }
        while self
            .rest()
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            self.pos += 1;
        }
        Ok(self.source[start..self.pos].into())
    }
    /// A quoted string, `"..."` or `'...'`, without escapes; returns its contents.
    fn string(&mut self) -> Result<String, Error> {
        let quote = if self.take("\"") {
            '"'
        } else if self.take("'") {
            '\''
        } else {
            return Err(self.error("expected a quoted string"));
        };
        let Some(end) = self.rest().find(quote) else {
            return Err(self.error("unterminated string"));
        };
        let text = self.rest()[..end].to_owned();
        if text.contains('\n') {
            return Err(self.error("unterminated string"));
        }
        self.pos += end + 1;
        Ok(text)
    }
    /// `import Name from "./file.ecml"`, after `import`; the rest of the line stays empty.
    fn import(&mut self) -> Result<Import, Error> {
        let offset = self.pos - "import".len();
        self.blank()?;
        let name = self.name(false)?;
        self.blank()?;
        if !self.word("from") {
            return Err(self.error("expected 'from' after the imported name"));
        }
        self.blank()?;
        let at = self.pos;
        let path = self.string()?;
        if !(path.starts_with("./") || path.starts_with("../") || package_path(&path)) {
            self.pos = at;
            return Err(self.error(format!(
                "import paths start with ./ or ../ for a file next to this one, as in \"./{path}\", or with a package name, as in \"egcpkg_dnd/list.ecml\""
            )));
        }
        self.line_end("import")?;
        Ok(Import { name, path, offset })
    }
    /// `import type { A, B as C } from "path"`, after `import`; `None`, with nothing
    /// taken, for a component import.
    fn type_import(&mut self) -> Result<Option<TypeImport>, Error> {
        let offset = self.pos - "import".len();
        let start = self.pos;
        self.blank()?;
        if !self.word("type") {
            self.pos = start;
            return Ok(None);
        }
        self.space();
        if !self.rest().starts_with('{') {
            self.pos = start;
            return Ok(None);
        }
        let names = self.entries(|p| {
            let at = p.pos;
            let name = p.identifier("a type name")?;
            p.gap()?;
            let alias = if p.word("as") {
                p.gap()?;
                p.identifier("a name after 'as'")?
            } else {
                name.clone()
            };
            Ok((name, alias, at))
        })?;
        if names.is_empty() {
            return Err(self.error("import type names at least one type"));
        }
        self.blank()?;
        if !self.word("from") {
            return Err(self.error("expected 'from' after the imported types"));
        }
        self.blank()?;
        let at = self.pos;
        let path = self.string()?;
        let package = path.starts_with(|c: char| c.is_ascii_lowercase())
            && path
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if !(path.starts_with("./") || path.starts_with("../") || package_path(&path) || package) {
            self.pos = at;
            return Err(self.error(format!(
                "import type takes a type file, as in \"./types.ecml\" or \"egcpkg_ui/types.ecml\", or a package's name for the enums it registers, as in \"egcpkg_ui\"; found \"{path}\""
            )));
        }
        self.line_end("import")?;
        Ok(Some(TypeImport {
            names,
            path,
            offset,
        }))
    }
    /// The end of a statement's line.
    fn line_end(&mut self, what: &str) -> Result<(), Error> {
        while let Some(c) = self
            .rest()
            .chars()
            .next()
            .filter(|c| c.is_whitespace() && *c != '\n')
        {
            self.pos += c.len_utf8();
        }
        if !(self.rest().is_empty() || self.take("\n")) {
            return Err(self.error(format!("write one {what} per line, without a semicolon")));
        }
        Ok(())
    }
    /// `{ name: Type = default, ..Spread, ... }`; a trailing comma is optional.
    fn props(&mut self) -> Result<Vec<PropEntry>, Error> {
        self.entries(|p| {
            let offset = p.pos;
            if p.take("..") {
                let name = p.identifier("a type name after '..'")?;
                return Ok(PropEntry::Spread { name, offset });
            }
            let name = p.identifier("a prop name")?;
            p.gap()?;
            if !p.take(":") {
                return Err(p.error(format!(
                    "expected ':' and a type after '{name}', such as {name}: String"
                )));
            }
            p.gap()?;
            let ty = p.prop_type()?;
            p.gap()?;
            let default = if p.take("=") {
                p.gap()?;
                Some(p.literal()?)
            } else {
                None
            };
            Ok(PropEntry::Field(Prop {
                name,
                ty,
                default,
                offset,
            }))
        })
    }
    /// `{ default, header, ... }`; a trailing comma is optional.
    fn slots(&mut self) -> Result<Vec<Slot>, Error> {
        self.entries(|p| {
            let offset = p.pos;
            let name = p.identifier("a slot name")?;
            Ok(Slot { name, offset })
        })
    }
    fn entries<T>(
        &mut self,
        mut entry: impl FnMut(&mut Self) -> Result<T, Error>,
    ) -> Result<Vec<T>, Error> {
        if !self.take("{") {
            return Err(self.error("expected '{'"));
        }
        let mut found = vec![];
        loop {
            self.gap()?;
            if self.take("}") {
                return Ok(found);
            }
            found.push(entry(self)?);
            self.gap()?;
            if self.take("}") {
                return Ok(found);
            }
            if !self.take(",") {
                return Err(self.error("expected ',' or '}'"));
            }
        }
    }
    fn prop_type(&mut self) -> Result<PropType, Error> {
        if self.take("&") {
            self.space();
            if !self.word("mut") {
                return Err(self.error("expected '&mut T'; read-only props are written T"));
            }
            self.space();
            return Ok(PropType::Mut(self.identifier("a type")?));
        }
        let at = self.pos;
        let name = self.identifier("a type, such as String, bool, f32 or Row<todos>")?;
        match name.as_str() {
            "fn" => {
                self.space();
                if !self.take("()") {
                    return Err(self.error("handlers take no arguments: write fn()"));
                }
                Ok(PropType::Fn)
            }
            "Row" | "List" => {
                self.space();
                if !self.take("<") {
                    return Err(self.error(format!("expected {name}<list>, such as {name}<todos>")));
                }
                self.space();
                let start = self.pos;
                loop {
                    self.identifier("a list name")?;
                    if !self.take(".") {
                        break;
                    }
                }
                let path = self.source[start..self.pos].to_owned();
                self.space();
                if !self.take(">") {
                    return Err(self.error("expected '>'"));
                }
                Ok(if name == "Row" {
                    PropType::Row(path)
                } else {
                    PropType::List(path)
                })
            }
            "Option" => {
                self.space();
                if !self.take("<") {
                    return Err(self.error("expected Option<T>, such as Option<String>"));
                }
                self.space();
                let inner = self.prop_type()?;
                self.space();
                if !self.take(">") {
                    return Err(self.error("expected '>'"));
                }
                Ok(PropType::Option(Box::new(inner)))
            }
            _ => {
                if self.rest().starts_with('<') {
                    self.pos = at;
                    return Err(self.error(format!("'{name}' takes no type parameters")));
                }
                Ok(PropType::Plain(name))
            }
        }
    }
    /// A default: a quoted string (kept with its quotes), or a word such as `false`, `4`,
    /// `8.0` or `$theme.colors.red`.
    fn literal(&mut self) -> Result<(String, usize), Error> {
        let offset = self.pos;
        if self.rest().starts_with(['"', '\'']) {
            self.string()?;
            return Ok((self.source[offset..self.pos].to_owned(), offset));
        }
        let end = self
            .rest()
            .find(|c: char| c.is_whitespace() || c == ',' || c == '}' || c == '<')
            .unwrap_or(self.rest().len());
        if end == 0 {
            return Err(self.error("expected a default value"));
        }
        self.pos += end;
        Ok((self.source[offset..self.pos].to_owned(), offset))
    }
    /// The `[1]` after a segment of an attribute, such as `shadow.offset[1]`, if any. It is
    /// part of the name, so it holds digits alone.
    fn index(&mut self) -> Result<(), Error> {
        if !self.take("[") {
            return Ok(());
        }
        let digits = self.rest().bytes().take_while(u8::is_ascii_digit).count();
        self.pos += digits;
        if digits == 0 || !self.take("]") {
            return Err(self.error("expected a number and ']', as in shadow.offset[1]"));
        }
        Ok(())
    }
    fn name(&mut self, attribute: bool) -> Result<String, Error> {
        let start = self.pos;
        if attribute
            && (self.rest().starts_with(':')
                || self.rest().starts_with('@')
                || self.rest().starts_with('#'))
        {
            self.pos += 1;
        }
        loop {
            if !self
                .rest()
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            {
                return Err(self.error("expected a name segment starting with a letter or '_'"));
            }
            self.pos += 1;
            while let Some(c) = self.rest().chars().next() {
                if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                    self.pos += 1;
                } else {
                    break;
                }
            }
            if attribute {
                self.index()?;
            }
            if !attribute || !self.take(".") {
                break;
            }
        }
        Ok(self.source[start..self.pos].into())
    }
    /// A tag name. Rust widget tags may name a row widget, as in `x-todo.avatar`.
    fn tag(&mut self) -> Result<String, Error> {
        let start = self.pos;
        let name = self.name(false)?;
        if name.starts_with("x-") {
            while self.take(".") {
                self.name(false)?;
            }
        }
        Ok(self.source[start..self.pos].into())
    }
    fn element(&mut self, depth: usize) -> Result<Element, Error> {
        if depth >= 64 {
            return Err(self.error("nesting exceeds 64 levels"));
        }
        let offset = self.pos;
        if !self.take("<") {
            return Err(self.error("expected '<'"));
        }
        let tag = self.tag()?;
        let mut attrs = BTreeMap::new();
        loop {
            let before = self.pos;
            self.space();
            if self.take("/>") {
                return Ok(Element {
                    tag,
                    attrs,
                    children: vec![],
                    text: String::new(),
                    offset,
                    text_offset: self.pos,
                });
            }
            if self.take(">") {
                break;
            }
            if self.pos == before {
                return Err(self.error("expected whitespace before attribute"));
            }
            let offset = self.pos;
            let name = self.name(true)?;
            let after_name = self.pos;
            self.space();
            if name == "e-else" || name == "e-pre" || name.starts_with('#') {
                // Bare attributes: e-else ends a conditional chain, e-pre keeps the text
                // content literal, and `#name` names the slot a <template> fills. None has
                // a value.
                if self.rest().starts_with('=') {
                    return Err(self.error(format!("{name} takes no value")));
                }
                self.pos = after_name;
                if attrs
                    .insert(
                        name.clone(),
                        Attribute {
                            value: String::new(),
                            offset,
                            bare: true,
                        },
                    )
                    .is_some()
                {
                    return Err(self.error(format!("duplicate attribute '{name}'")));
                }
                continue;
            }
            if !self.rest().starts_with('=') {
                // The bool shorthand: `disabled` means `disabled="true"`.
                if name.starts_with([':', '@']) || name.starts_with("e-") || name == "id" {
                    self.pos = offset;
                    return Err(self.error(format!("{name} needs a value")));
                }
                self.pos = after_name;
                if attrs
                    .insert(
                        name.clone(),
                        Attribute {
                            value: "true".into(),
                            offset,
                            bare: true,
                        },
                    )
                    .is_some()
                {
                    return Err(self.error(format!("duplicate attribute '{name}'")));
                }
                continue;
            }
            self.take("=");
            self.space();
            let quote = if self.take("\"") {
                '"'
            } else if self.take("'") {
                '\''
            } else {
                return Err(self.error("attribute values must be quoted"));
            };
            let start = self.pos;
            let Some(end) = self.rest().find(quote) else {
                return Err(self.error("unterminated attribute"));
            };
            self.pos += end;
            let value = decode(&self.source[start..self.pos]).map_err(|m| self.error(m))?;
            self.pos += 1;
            if attrs
                .insert(
                    name.clone(),
                    Attribute {
                        value,
                        offset,
                        bare: false,
                    },
                )
                .is_some()
            {
                return Err(self.error(format!("duplicate attribute '{name}'")));
            }
        }
        let mut children = vec![];
        let mut text = String::new();
        let text_offset = self.pos;
        if tag == "markdown" {
            // Raw text, like HTML's <script>: Markdown is read as written, up to the
            // closing tag, so `<`, `&` and comments belong to it.
            let Some(count) = self.rest().find("</markdown") else {
                return Err(self.error("missing </markdown>"));
            };
            text.push_str(&self.rest()[..count]);
            self.pos += count;
        }
        loop {
            if self.take("</") {
                let closing = self.tag()?;
                self.space();
                if closing != tag || !self.take(">") {
                    return Err(self.error(format!("expected </{tag}>")));
                }
                break;
            }
            if self.rest().is_empty() {
                return Err(self.error(format!("missing </{tag}>")));
            }
            if self.take("<!--") {
                self.comment()?;
            } else if self.rest().starts_with('<') {
                children.push(self.element(depth + 1)?);
            } else {
                let count = self.rest().find('<').unwrap_or(self.rest().len());
                text.push_str(&decode(&self.rest()[..count]).map_err(|m| self.error(m))?);
                self.pos += count;
            }
        }
        Ok(Element {
            tag,
            attrs,
            children,
            text,
            offset,
            text_offset,
        })
    }
}

fn decode(text: &str) -> Result<String, &'static str> {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        // As in HTML, '&' that does not start `&name;` is literal, so `a && b` needs no
        // escaping.
        let name_len = rest[1..]
            .find(|c: char| !c.is_ascii_alphanumeric() && c != '#')
            .unwrap_or(rest.len() - 1);
        let end = name_len + 1;
        if name_len == 0 || !rest[end..].starts_with(';') {
            out.push('&');
            rest = &rest[1..];
            continue;
        }
        out.push(match &rest[..=end] {
            "&amp;" => '&',
            "&lt;" => '<',
            "&gt;" => '>',
            "&quot;" => '"',
            "&apos;" => '\'',
            _ => return Err("unsupported entity (supported: amp, lt, gt, quot, apos)"),
        });
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    Ok(out)
}
