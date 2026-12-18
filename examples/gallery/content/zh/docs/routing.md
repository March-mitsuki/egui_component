---
title: 路由
description: 带真实 URL、历史记录、路径参数和查询参数的类型化页面，原生和 Web 都能用。
---

## 单独的 crate

`egui_component_router` 让应用像单页网页应用一样，拥有带 URL 的类型化页面。它不依赖 egui 或 egui_component，在原生和 Web 上用法相同。本站就在用它。

```sh
cargo add egui_component_router
```

## 描述你的页面

为页面枚举实现 `Route`：怎样从路径读出页面，怎样写出页面的路径。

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

## 跳转

应用启动时创建一个路由器。它接收原生应用的第一个页面，以及页面变化时唤醒 egui 的回调，比如按了浏览器的后退按钮之后：

```rust
use egui_component_router::Router;

let ctx = cc.egui_ctx.clone();
let mut router = Router::new(Page::Home, move || ctx.request_repaint())?;

// 每帧：
match router.current() {
    Page::Home => home(ui),
    Page::Component(name) => component(ui, &name),
    Page::NotFound(path) => not_found(ui, &path),
}

// 点击时：
router.navigate(Page::Component("button".into()))?;
```

`navigate` 新增一条历史记录，`replace` 替换当前这条。`back` 和 `forward` 在历史里前后移动。在 Web 上，这些就是浏览器自己的历史记录和地址栏。

## 查询参数和段落

- `search_params()` 和 `set_search_params(search, mode)` 读取和修改 `?tab=code&tag=a`。
- `hash()` 和 `set_hash(Some("sizes"), mode)` 读取和修改 `#` 后面的部分。路由器只负责 URL，滚动到对应段落由应用完成，本站的每个标题就是这样。

## 在 Web 上部署

浏览器会向服务器请求每个 URL，比如 `/components/button`。服务器需要对每个这样的 URL 都返回应用的 `index.html`，并保留 URL，路由器再显示正确的页面。nginx 的写法：

```nginx
location / {
    try_files $uri $uri/ /index.html;
}
```

GitHub Pages 这类做不到的托管，可以提供一个 `404.html`，把浏览器带回应用，并带上它请求的路径。
