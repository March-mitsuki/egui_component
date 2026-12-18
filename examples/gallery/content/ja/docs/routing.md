---
title: ルーティング
description: 実際の URL、履歴、パスパラメーター、クエリパラメーターを持つ型付きのページ。ネイティブと Web の両方で使えます。
---

## 別のクレート

`egui_component_router` を使うと、シングルページの Web アプリのように、URL を持つ型付きのページをアプリに持たせられます。egui にも egui_component にも依存せず、ネイティブでも Web でも同じように動きます。このサイトでも使っています。

```sh
cargo add egui_component_router
```

## ページを定義する

ページの列挙型に `Route` を実装します。パスからページを読む方法と、ページのパスを書く方法です。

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

## 移動する

アプリの起動時にルーターを 1 つ作ります。ネイティブ用の最初のページと、ブラウザの戻るボタンなどでページが変わったときに egui を起こすコールバックを受け取ります：

```rust
use egui_component_router::Router;

let ctx = cc.egui_ctx.clone();
let mut router = Router::new(Page::Home, move || ctx.request_repaint())?;

// 毎フレーム：
match router.current() {
    Page::Home => home(ui),
    Page::Component(name) => component(ui, &name),
    Page::NotFound(path) => not_found(ui, &path),
}

// クリックしたとき：
router.navigate(Page::Component("button".into()))?;
```

`navigate` は履歴を追加し、`replace` は現在の履歴を置き換えます。`back` と `forward` で履歴を移動します。Web ではブラウザ自身の履歴とアドレスバーがそのまま使われます。

## クエリパラメーターとセクション

- `search_params()` と `set_search_params(search, mode)` で `?tab=code&tag=a` を読み書きします。
- `hash()` と `set_hash(Some("sizes"), mode)` で `#` の後ろを読み書きします。ルーターは URL だけを扱い、セクションへのスクロールはアプリが行います。このサイトの見出しもそうしています。

## Web で公開する

ブラウザは `/components/button` のような URL ごとにサーバーへ問い合わせます。サーバーはそのすべてに対して URL を保ったままアプリの `index.html` を返す必要があり、そのあとルーターが正しいページを表示します。nginx の場合：

```nginx
location / {
    try_files $uri $uri/ /index.html;
}
```

GitHub Pages のようにこれができないホストでは、`404.html` を置いて、要求されたパスを持たせたままアプリに戻す方法があります。
