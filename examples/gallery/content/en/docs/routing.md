---
title: Routing
description: Typed pages with real URLs, history, path and search parameters, for native and Web apps.
---

## A separate crate

`egui_component_router` gives an app typed pages with URLs, as a single-page web app has. It has no dependency on egui or egui_component, and works the same on native and the Web. This site uses it.

```sh
cargo add egui_component_router
```

## Describe your pages

Implement `Route` for an enum of your pages: how to read one from a path, and how to write its path.

```rust
use egui_component_router::{PathPattern, Route};

#[derive(Clone, PartialEq)]
enum Page {
    Home,
    Component(String),
    NotFound(String),
}

impl Route for Page {
    fn from_path(path: &str) -> Self {
        if path == "/" {
            return Self::Home;
        }
        let pattern = PathPattern::new("/components/:name").unwrap();
        match pattern.match_path(path) {
            Some(params) => Self::Component(params.get("name").unwrap_or_default().to_owned()),
            None => Self::NotFound(path.to_owned()),
        }
    }
    fn to_path(&self) -> String {
        match self {
            Self::Home => "/".into(),
            Self::Component(name) => format!("/components/{name}"),
            Self::NotFound(path) => path.clone(),
        }
    }
}
```

## Navigate

Create one router when the app starts. It takes the first page for native apps, and a callback that wakes egui when the page changes, such as after the browser's back button:

```rust
use egui_component_router::Router;

let ctx = cc.egui_ctx.clone();
let mut router = Router::new(Page::Home, move || ctx.request_repaint())?;

// Each frame:
match router.current() {
    Page::Home => home(ui),
    Page::Component(name) => component(ui, &name),
    Page::NotFound(path) => not_found(ui, &path),
}

// On a click:
router.navigate(Page::Component("button".into()))?;
```

`navigate` adds a history entry and `replace` changes the current one. `back` and `forward` move through history. On the Web these are the browser's own history and address bar.

## Search parameters and sections

- `search_params()` and `set_search_params(search, mode)` read and change `?tab=code&tag=a`.
- `hash()` and `set_hash(Some("sizes"), mode)` read and change the part after `#`. The router keeps the URL; your app scrolls to the section, as this site does for each heading.

## Hosting on the Web

A browser asks the server for every URL, such as `/components/button`. The server must answer each of them with the app's `index.html`, keeping the URL, and the router then shows the right page. With nginx:

```nginx
location / {
    try_files $uri $uri/ /index.html;
}
```

Hosts without this, such as GitHub Pages, can serve a `404.html` that sends the browser back to the app with the path it asked for.
