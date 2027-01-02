---
title: インストール
description: egui_component を Rust プロジェクトに追加し、必要なオプション feature を選び、画像ローダーを有効にします。
---

## クレートを追加する

プロジェクトで次のコマンドを実行するか、`Cargo.toml` に 1 行追加します：

```sh
cargo add egui_component
```

```toml
[dependencies]
egui_component = "0.8.0"
```

最新の変更を追いたい場合は、main ブランチに依存します：

```toml
[dependencies]
egui_component = { git = "https://github.com/March-mitsuki/egui_component", branch = "main" }
```

## egui のバージョン

各リリースは 1 つの egui バージョンに基づいています。アプリでも同じ egui を使ってください。

| egui_component | egui |
| --- | --- |
| 0.8.x | 0.38 |
| 0.7.x | 0.38 |
| 0.6.x | 0.37 |
| 0.5.x | 0.37 |
| 0.4.x | 0.37 |
| 0.3.x | 0.34 |
| 0.2.x | 0.34 |

## オプション feature

コアのコンポーネントに feature は要りません。使うものだけ有効にします：

```toml
egui_component = { version = "0.8.0", features = ["calendar", "lucide_icon"] }
```

| Feature | 追加されるもの | 追加の依存 |
| --- | --- | --- |
| `calendar` | `calendar` と `date_picker` | `time` |
| `code` | シンタックスハイライト付きの `code` | `egui_extras` 経由の `syntect` |
| `lucide_icon` | クレートに同梱された Lucide アイコン全種 | なし |
| `markdown` | Markdown 文書とコンポーネントの割り当て | `pulldown-cmark` |
| `ecml` | ECML マークアップのランタイム（実験的） | なし |
| `full` | 上記すべて | 上記すべて |

feature を有効にしなければ、そのコンポーネントも依存もコンパイルされません。

## 画像ローダー

アイコンは SVG 画像なので、egui の画像ローダーが必要です。アプリの起動時に一度呼び出します：

```rust
egui_extras::install_image_loaders(&cc.egui_ctx);
```

egui_component が有効にするのは `egui_extras` の SVG ローダーだけです。URL やファイルから読む `avatar` など、ほかの画像を読み込むには、自分の `egui_extras` 依存で対応するローダーを有効にします：

```toml
egui_extras = { version = "0.38", features = ["http", "file", "image"] }
```

## ルーター

このサイトで使っているルーターは別のクレート `egui_component_router` で、egui に依存しません。[ルーティング](routing.md)を参照してください。

```sh
cargo add egui_component_router
```
