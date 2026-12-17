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
/// `export-md`, with its language, such as `/en/components/button.md`.
pub fn markdown_path(locale: Locale, component: Component) -> String {
    format!(
        "{}/{}/components/{}.md",
        deployment_base(),
        locale.code(),
        component.slug()
    )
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
