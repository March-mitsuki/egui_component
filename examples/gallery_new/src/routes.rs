//! URLs: `/{locale}` is the home page and `/{locale}/components/{slug}` a component's
//! page. A path without a language prefix is read as English.
use crate::{i18n::Locale, pages::Component};
use egui_component_router::{PathPattern, Route};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Page {
    Home,
    Component(Component),
    NotFound(String),
}
impl Route for Page {
    fn from_path(path: &str) -> Self {
        if path == "/" {
            return Self::Home;
        }
        if path == "/components" {
            return Self::Component(Component::ALL[0]);
        }
        if let Some(params) = PathPattern::new("/components/:name")
            .unwrap()
            .match_path(path)
            && let Some(component) = Component::ALL
                .iter()
                .find(|c| Some(c.slug()) == params.get("name"))
        {
            return Self::Component(*component);
        }
        Self::NotFound(path.into())
    }
    fn to_path(&self) -> String {
        match self {
            Self::Home => "/".into(),
            Self::Component(component) => format!("/components/{}", component.slug()),
            Self::NotFound(path) => path.clone(),
        }
    }
}

/// A page in a language: the language is part of the URL.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GalleryRoute {
    pub locale: Locale,
    pub page: Page,
}
impl GalleryRoute {
    pub fn new(locale: Locale, page: Page) -> Self {
        Self { locale, page }
    }
}

/// Where the site is served from, such as `/egui_component` on GitHub Pages.
fn deployment_base() -> &'static str {
    option_env!("GALLERY_BASE_PATH")
        .unwrap_or("")
        .trim_end_matches('/')
}

impl GalleryRoute {
    fn from_deployment_path(path: &str, base: &str) -> Self {
        let base = base.trim_end_matches('/');
        let path = if base.is_empty() {
            path
        } else if path == base {
            "/"
        } else if let Some(path) = path.strip_prefix(base).filter(|p| p.starts_with('/')) {
            path
        } else {
            return Self::new(Locale::En, Page::NotFound(path.into()));
        };
        // Static hosts may append a slash to a directory URL.
        let path = if path == "/" {
            path
        } else {
            path.trim_end_matches('/')
        };
        let trimmed = path.trim_start_matches('/');
        let (prefix, tail) = trimmed.split_once('/').unwrap_or((trimmed, ""));
        match Locale::parse(prefix) {
            Some(locale) => Self::new(locale, Page::from_path(&format!("/{tail}"))),
            None => Self::new(Locale::En, Page::from_path(path)),
        }
    }
    fn to_deployment_path(&self, base: &str) -> String {
        let base = base.trim_end_matches('/');
        let page = self.page.to_path();
        let locale = self.locale.code();
        if page == "/" {
            format!("{base}/{locale}")
        } else {
            format!("{base}/{locale}{page}")
        }
    }
}
/// The address of `component`'s page as plain Markdown, which the build writes with
/// `export-md`: always with its language, such as `/en/components/button.md`.
pub fn markdown_path(locale: Locale, component: Component) -> String {
    format!(
        "{}/{}/components/{}.md",
        deployment_base(),
        locale.code(),
        component.slug()
    )
}

/// The address to send a request for a Markdown page or `llms.txt` to, when `path`
/// asks for one without a language: the same with `/en` added, such as
/// `/components/button.md` to `/en/components/button.md`. `None` for any other path,
/// and for one that already has a language, so a missing file is not asked for again.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub fn plain_text_redirect(path: &str, base: &str) -> Option<String> {
    let base = base.trim_end_matches('/');
    let rest = path.strip_prefix(base).filter(|r| r.starts_with('/'))?;
    if !(rest.ends_with(".md") || rest == "/llms.txt") {
        return None;
    }
    let first = rest.trim_start_matches('/').split('/').next().unwrap_or("");
    if Locale::parse(first).is_some() {
        return None;
    }
    Some(format!("{base}/{}{rest}", Locale::En.code()))
}

/// On the Web, opens the English Markdown page or `llms.txt` that an address without
/// a language asks for. Static hosts serve those files only under a language.
#[cfg(target_arch = "wasm32")]
pub fn open_plain_text_with_language() {
    let Some(location) = web_sys::window().map(|w| w.location()) else {
        return;
    };
    let Ok(path) = location.pathname() else {
        return;
    };
    if let Some(target) = plain_text_redirect(&path, deployment_base()) {
        let _ = location.replace(&target);
    }
}

impl Route for GalleryRoute {
    fn from_path(path: &str) -> Self {
        Self::from_deployment_path(path, deployment_base())
    }
    fn to_path(&self) -> String {
        self.to_deployment_path(deployment_base())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_without_a_language_is_sent_to_english() {
        let base = "/egui_component/nova-style";
        let to = |path: &str| plain_text_redirect(path, base);
        assert_eq!(
            to("/egui_component/nova-style/components/button.md").as_deref(),
            Some("/egui_component/nova-style/en/components/button.md")
        );
        assert_eq!(
            to("/egui_component/nova-style/llms.txt").as_deref(),
            Some("/egui_component/nova-style/en/llms.txt")
        );
        assert_eq!(to("/egui_component/nova-style/zh/components/nope.md"), None);
        assert_eq!(to("/egui_component/nova-style/components/button"), None);
        assert_eq!(to("/elsewhere/components/button.md"), None);
        assert_eq!(
            plain_text_redirect("/components/button.md", "").as_deref(),
            Some("/en/components/button.md")
        );
    }

    #[test]
    fn every_page_round_trips_in_every_language_and_base() {
        let pages =
            std::iter::once(Page::Home).chain(Component::ALL.iter().map(|c| Page::Component(*c)));
        for page in pages {
            for locale in Locale::ALL {
                for base in ["", "/egui_component"] {
                    let route = GalleryRoute::new(locale, page.clone());
                    let path = route.to_deployment_path(base);
                    assert_eq!(GalleryRoute::from_deployment_path(&path, base), route);
                    let slash = format!("{path}/");
                    assert_eq!(GalleryRoute::from_deployment_path(&slash, base), route);
                }
            }
        }
    }

    #[test]
    fn paths_without_a_language_are_english() {
        let route = GalleryRoute::from_deployment_path("/components/button", "");
        assert_eq!(route.locale, Locale::En);
        assert_eq!(route.page, Page::Component(Component::Button));
        let route = GalleryRoute::from_deployment_path("/fr/components/button", "");
        assert!(matches!(route.page, Page::NotFound(_)));
    }
}
