//! Writes the Docs, component, ECML and package pages as plain Markdown into a built
//! gallery, so that AI tools can read a page at its own address with `.md` added, such as
//! `en/docs/introduction.md` or `zh/components/accordion.md`, and writes each
//! language's `llms.txt`, such as `en/llms.txt`, which lists them by section. English
//! is also written without a language, as `components/accordion.md` and `llms.txt`, as
//! the gallery reads a page's address without one as English.
//!
//! Each `<x-demo of="Component::Button" example="sizes" />` becomes a `rust` code
//! block holding that example's function, the same code the page shows under the
//! live demo, each `<x-ecml of="button" />` an `ecml` code block holding the template
//! the page lets you edit, each `<x-package of="dnd" />` a `rust` code block holding that
//! file of `src/package_demos/`, and the front matter becomes the page's title and
//! description.
//!
//! ```sh
//! GALLERY_BASE_PATH=/egui_component/ cargo run -p egui-component-gallery --bin export-md -- dist
//! ```
//!
//! `GALLERY_BASE_PATH` is the site's base path, as for the build; it is `/` if unset.

// Only the slugs are read here; the groups are for the sidebar.
#[allow(dead_code)]
#[path = "../catalog.rs"]
mod catalog;
#[path = "../demo_source.rs"]
mod demo_source;
#[path = "../reference.rs"]
#[allow(dead_code)]
mod reference;

use std::{
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
};

const MANIFEST_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// The page languages: their folder under `content/` and on the site, the start of
/// their `llms.txt`, each section's heading there in the order of [`SECTIONS`], and the
/// note ending a page whose examples call the gallery's `with_state`.
const LANGUAGES: &[(&str, &str, [&str; 4], &str)] = &[
    (
        "en",
        "Modern UI components for egui. Each page below is plain Markdown: the guides to \
         the library, for each component what it is for, how to style it, and the Rust \
         code of every example, ECML, the markup that describes a UI in templates, and the \
         packages that add more components.",
        ["Docs", "Components", "ECML", "Packages"],
        "`with_state` in these examples is the gallery's helper: it keeps a value between \
         frames, as your app would keep it in its own state.",
    ),
    (
        "zh",
        "为 egui 打造的现代 UI 组件。下面每一页都是纯 Markdown：库的使用指南，\
         每个组件的用途、样式写法和每个示例的 Rust 代码，用模板描述界面的标记语言 ECML，\
         以及提供更多组件的包。",
        ["文档", "组件", "ECML", "包"],
        "示例里的 `with_state` 是 gallery 的辅助函数，用来在帧之间保存一个值，\
         实际应用里这个值放在你自己的状态里。",
    ),
    (
        "ja",
        "egui のためのモダンな UI コンポーネント。各ページはプレーンな Markdown で、\
         ライブラリのガイド、各コンポーネントの用途、スタイルの指定方法、すべての例の \
         Rust コード、テンプレートで UI を記述するマークアップ ECML、そしてコンポーネントを \
         追加するパッケージを載せています。",
        ["ドキュメント", "コンポーネント", "ECML", "パッケージ"],
        "例の `with_state` はギャラリーの補助関数で、フレーム間で値を保持します。\
         実際のアプリでは、その値を自分の状態に持ちます。",
    ),
];

/// The sections, by their folder under `content/{language}/` and on the site, with
/// their pages in reading order, or `None` to list a section's files by name.
const SECTIONS: [(&str, Option<&[catalog::Entry]>); 4] = [
    ("docs", Some(catalog::DOCS)),
    ("components", None),
    ("ecml", Some(catalog::ECML)),
    ("packages", Some(catalog::PACKAGES)),
];

/// One page, ready to write.
struct Page {
    /// The file name without `.md`, which is also the last part of its address.
    slug: String,
    title: String,
    description: String,
    markdown: String,
}

fn main() {
    let Some(dist) = std::env::args_os().nth(1).map(PathBuf::from) else {
        eprintln!("usage: export-md <built site folder>");
        std::process::exit(2);
    };
    let base = base_path(std::env::var("GALLERY_BASE_PATH").ok().as_deref());
    let manifest = Path::new(MANIFEST_DIR);
    if let Err(message) = export(manifest, &dist, &base) {
        eprintln!("export-md: {message}");
        std::process::exit(1);
    }
}

/// `path` with one slash at each end, `/` when unset or empty.
fn base_path(path: Option<&str>) -> String {
    let trimmed = path.unwrap_or("").trim_matches('/');
    if trimmed.is_empty() {
        "/".to_owned()
    } else {
        format!("/{trimmed}/")
    }
}

fn export(manifest: &Path, dist: &Path, base: &str) -> Result<(), String> {
    for &(language, summary, headings, state_note) in LANGUAGES {
        let folder = dist.join(language);
        let mut index = format!("# egui_component\n\n> {summary}\n");
        for ((section, order), heading) in SECTIONS.into_iter().zip(headings) {
            let pages = read_pages(manifest, language, section, order, state_note)?;
            let out = folder.join(section);
            fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
            let _ = write!(index, "\n## {heading}\n\n");
            for page in pages {
                let path = out.join(format!("{}.md", page.slug));
                fs::write(&path, &page.markdown).map_err(|e| format!("{}: {e}", path.display()))?;
                let _ = writeln!(
                    index,
                    "- [{}]({base}{language}/{section}/{}.md): {}",
                    page.title, page.slug, page.description
                );
            }
        }
        let path = folder.join("llms.txt");
        fs::write(&path, index).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    copy_folder(&dist.join("en"), dist)
}

/// Copies the files in `from` into `to`, keeping the folders they are in.
fn copy_folder(from: &Path, to: &Path) -> Result<(), String> {
    for entry in fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        let target = to.join(path.file_name().unwrap_or_default());
        if path.is_dir() {
            fs::create_dir_all(&target).map_err(|e| format!("{}: {e}", target.display()))?;
            copy_folder(&path, &target)?;
        } else {
            fs::copy(&path, &target).map_err(|e| format!("{}: {e}", target.display()))?;
        }
    }
    Ok(())
}

/// The pages of `section` in `language`, in the order of `order`, or by file name
/// without one. `state_note` ends each page whose examples call `with_state`.
fn read_pages(
    manifest: &Path,
    language: &str,
    section: &str,
    order: Option<&[catalog::Entry]>,
    state_note: &str,
) -> Result<Vec<Page>, String> {
    let folder = manifest.join("content").join(language).join(section);
    let files: Vec<PathBuf> = match order {
        Some(entries) => entries
            .iter()
            .map(|entry| folder.join(format!("{}.md", entry.slug)))
            .collect(),
        None => {
            let mut files: Vec<PathBuf> = fs::read_dir(&folder)
                .map_err(|e| format!("{}: {e}", folder.display()))?
                .filter_map(|entry| entry.ok().map(|e| e.path()))
                .filter(|path| path.extension().is_some_and(|e| e == "md"))
                .collect();
            files.sort();
            files
        }
    };
    files
        .iter()
        .map(|path| {
            let source =
                fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
            let source = reference::expand(&source, language)
                .map_err(|message| format!("{}: {message}", path.display()))?;
            let slug = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .to_owned();
            let mut page = page(&slug, &source, &|file| {
                let path = manifest.join("src").join(file);
                fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
            })
            .map_err(|message| format!("{}: {message}", path.display()))?;
            if page.markdown.contains("with_state(") {
                page.markdown = format!("{}\n\n> {state_note}\n", page.markdown.trim_end());
            }
            Ok(page)
        })
        .collect()
}

/// The page `slug` from its source: the front matter turned into a title and a
/// description, and each demo into its code. `read` reads a file under `src/`, such as
/// `demos/icon_button.rs`.
fn page(
    slug: &str,
    source: &str,
    read: &dyn Fn(&str) -> Result<String, String>,
) -> Result<Page, String> {
    let (front, body) = front_matter(source).ok_or("no front matter")?;
    let field = |key: &str| {
        front
            .lines()
            .find_map(|line| line.strip_prefix(key)?.strip_prefix(':'))
            .map(|value| value.trim().trim_matches('"').to_owned())
            .ok_or(format!("no `{key}` in the front matter"))
    };
    let (title, description) = (field("title")?, field("description")?);
    let mut markdown = format!("# {title}\n\n{description}\n");
    let mut rest = body;
    let next = |rest: &str| {
        ["<x-demo ", "<x-ecml ", "<x-package ", "<x-actions "]
            .iter()
            .filter_map(|t| rest.find(t))
            .min()
    };
    while let Some(start) = next(rest) {
        let end = rest[start..].find("/>").map(|i| start + i + 2).ok_or(
            "an `<x-demo`, `<x-ecml`, `<x-package` or `<x-actions` never closes with `/>`",
        )?;
        let tag = &rest[start..end];
        markdown.push_str(&rest[..start]);
        if tag.starts_with("<x-ecml") {
            markdown.push_str(&ecml_block(tag, read)?);
        } else if tag.starts_with("<x-package") {
            markdown.push_str(&package_block(tag, read)?);
        } else if tag.starts_with("<x-actions") {
            markdown.push_str(&actions_links(tag)?);
        } else {
            markdown.push_str(&demo_block(tag, read)?);
        }
        rest = &rest[end..];
    }
    markdown.push_str(rest);
    Ok(Page {
        slug: slug.to_owned(),
        title,
        description,
        markdown,
    })
}

/// The front matter between the `---` lines at the top, and the text after it.
fn front_matter(source: &str) -> Option<(&str, &str)> {
    let rest = source.strip_prefix("---\n")?;
    let end = rest.find("\n---\n")?;
    Some((&rest[..end], &rest[end + 5..]))
}

/// The value of the attribute `name` in `tag`.
fn attribute<'t>(tag: &'t str, name: &str) -> Option<&'t str> {
    let head = format!(" {name}=\"");
    let start = tag.find(&head)? + head.len();
    let end = tag[start..].find('"')? + start;
    Some(&tag[start..end])
}

/// The `rust` code block of one `<x-demo ... />` tag.
fn demo_block(tag: &str, read: &dyn Fn(&str) -> Result<String, String>) -> Result<String, String> {
    let attribute = |name: &str| attribute(tag, name);
    let component = attribute("of")
        .and_then(|of| of.strip_prefix("Component::"))
        .ok_or(format!("`{tag}` has no `of=\"Component::...\"`"))?;
    let example = attribute("example").unwrap_or("preview");
    let file = read(&format!("demos/{}.rs", snake_case(component)))?;
    let code = demo_source::function_source(&file, example)
        .ok_or(format!("no example `{example}` for {component}"))?;
    Ok(format!("```rust\n{code}\n```"))
}

/// The `ecml` code block of one `<x-ecml of="button" />` tag: the template as shipped.
fn ecml_block(tag: &str, read: &dyn Fn(&str) -> Result<String, String>) -> Result<String, String> {
    let name = attribute(tag, "of").ok_or(format!("`{tag}` has no `of`"))?;
    let template = read(&format!("ecml_demos/templates/{name}.ecml"))?;
    Ok(format!("```ecml\n{}\n```", template.trim_end()))
}

/// The `rust` code block of one `<x-package of="dnd" />` tag: the whole file.
fn package_block(
    tag: &str,
    read: &dyn Fn(&str) -> Result<String, String>,
) -> Result<String, String> {
    let name = attribute(tag, "of").ok_or(format!("`{tag}` has no `of`"))?;
    let file = read(&format!("package_demos/{name}.rs"))?;
    Ok(format!("```rust\n{}\n```", demo_source::shown(&file)))
}

/// The buttons of one `<x-actions ... />` tag, as links on one line; the second is
/// optional.
fn actions_links(tag: &str) -> Result<String, String> {
    let link = |label: &str, href: &str| -> Result<String, String> {
        let label = attribute(tag, label).ok_or(format!("`{tag}` has no `{label}`"))?;
        let href = attribute(tag, href).ok_or(format!("`{tag}` has no `{href}`"))?;
        Ok(format!("[{label}]({href})"))
    };
    let primary = link("primary", "primary_href")?;
    if attribute(tag, "secondary").is_none() {
        return Ok(primary);
    }
    Ok(format!(
        "{primary} · {}",
        link("secondary", "secondary_href")?
    ))
}

/// `IconButton` as `icon_button`, the name of its demo module.
fn snake_case(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demos_become_their_code_and_the_front_matter_a_title() {
        let source = "---\ntitle: Button\ndescription: Starts an action.\n---\n\n\
                      <x-demo of=\"Component::IconButton\" />\n\n## Sizes\n\n\
                      <x-demo of=\"Component::IconButton\" example=\"sizes\" />\n";
        let demos = |file: &str| {
            assert_eq!(file, "demos/icon_button.rs");
            Ok("pub fn preview(ui: &mut Ui) {\n    a();\n}\n\n\
                pub fn sizes(ui: &mut Ui) {\n    b();\n}\n"
                .to_owned())
        };
        let page = page("icon-button", source, &demos).unwrap();
        assert_eq!(page.title, "Button");
        assert_eq!(
            page.markdown,
            "# Button\n\nStarts an action.\n\n\
             ```rust\npub fn preview(ui: &mut Ui) {\n    a();\n}\n```\n\n## Sizes\n\n\
             ```rust\npub fn sizes(ui: &mut Ui) {\n    b();\n}\n```\n"
        );
    }

    #[test]
    fn a_demo_that_is_not_there_is_an_error() {
        let source = "---\ntitle: A\ndescription: B\n---\n<x-demo of=\"Component::Card\" example=\"nope\" />\n";
        let demos = |_: &str| Ok("pub fn preview() {\n}\n".to_owned());
        assert!(page("card", source, &demos).is_err());
    }

    #[test]
    fn every_page_exports_in_every_language() {
        let dist = std::env::temp_dir().join(format!("gallery-export-md-{}", std::process::id()));
        export(Path::new(MANIFEST_DIR), &dist, "/egui_component/").unwrap();
        let page = fs::read_to_string(dist.join("zh/components/button.md")).unwrap();
        assert!(page.starts_with("# Button\n"));
        assert!(page.contains("pub fn sizes("));
        assert!(!page.contains("<x-demo"));
        let ecml = fs::read_to_string(dist.join("ja/ecml/button.md")).unwrap();
        assert!(ecml.starts_with("# button\n"));
        assert!(ecml.contains("```ecml\n<layout"));
        assert!(!ecml.contains("<x-ecml"));
        let accordion = fs::read_to_string(dist.join("en/components/accordion.md")).unwrap();
        assert!(accordion.ends_with("in its own state.\n"));
        let english = fs::read_to_string(dist.join("en/llms.txt")).unwrap();
        assert!(english.contains("(/egui_component/en/components/button.md)"));
        // Docs come first, in reading order.
        let docs =
            english.find("\n## Docs\n\n- [Introduction](/egui_component/en/docs/introduction.md)");
        let components = english.find("\n## Components\n");
        assert!(docs.is_some() && docs < components, "{english}");
        // Then ECML, the language before the tags.
        let ecml =
            english.find("\n## ECML\n\n- [Introduction](/egui_component/en/ecml/introduction.md)");
        assert!(ecml.is_some() && components < ecml, "{english}");
        // Packages come last, with their demos' whole files.
        let packages = english
            .find("\n## Packages\n\n- [Introduction](/egui_component/en/packages/introduction.md)");
        assert!(packages.is_some() && ecml < packages, "{english}");
        let dnd = fs::read_to_string(dist.join("ja/packages/drag-and-drop.md")).unwrap();
        assert!(dnd.contains("```rust\n//! ") && dnd.contains("pub fn preview("));
        assert!(!dnd.contains("<x-package") && !dnd.contains("#[cfg(test)]"));
        // Buttons that go to other pages become links.
        let guide = fs::read_to_string(dist.join("zh/docs/ecml.md")).unwrap();
        assert!(
            guide.contains("[开始使用](../ecml/quick-start.md) · [查看详情]"),
            "{guide}"
        );
        let styling = fs::read_to_string(dist.join("ja/docs/styling.md")).unwrap();
        assert!(styling.contains("pub fn custom("));
        assert!(!english.contains("/ja/"));
        let japanese = fs::read_to_string(dist.join("ja/llms.txt")).unwrap();
        assert!(japanese.contains("(/egui_component/ja/components/accordion.md)"));
        // English is also there without a language.
        assert_eq!(fs::read_to_string(dist.join("llms.txt")).unwrap(), english);
        assert_eq!(
            fs::read_to_string(dist.join("components/accordion.md")).unwrap(),
            accordion
        );
        fs::remove_dir_all(dist).unwrap();
    }

    #[test]
    fn base_paths_get_one_slash_at_each_end() {
        assert_eq!(base_path(None), "/");
        assert_eq!(base_path(Some("/")), "/");
        assert_eq!(
            base_path(Some("/egui_component/nova-style/")),
            "/egui_component/nova-style/"
        );
        assert_eq!(base_path(Some("egui_component")), "/egui_component/");
    }
}
