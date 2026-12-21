---
title: フォント
description: egui の既定フォントを使うか、自分のフォントを追加します。すべての太さ、ほかの文字のフォールバック、実行時に取得するフォントに対応します。
---

## フォントはコンテキストにある

フォントはテーマと同じく egui の `Context` に属します。egui 自身のフォント表が唯一のカタログです。`font::add` で入れることも、egui の `ctx.set_fonts` や `ctx.add_font` で入れることもでき、コンポーネントが使うフォントは名前で選びます。変更は次のパスの始めに反映され、毎フレーム呼ぶものはありません。フォントを何も追加しなければ、コンポーネントは egui の既定フォントを使います。

```rust
use egui_component::font::{self, FontFace};

font::add(ctx, "Inter", FontFace::new(inter_bytes))?;
font::add(ctx, "Noto Sans SC", FontFace::new(cjk_bytes).index(2))?;
font::set_default(ctx, ["Inter", "Noto Sans SC"]);
```

## ファミリーを追加する

フォントファイルはディスク、バイナリ、ネットワークなどから自分で読み込み、バイト列を渡します。`Vec<u8>`、`include_bytes!(..)`、共有の `Blob` のどれでも構いません。バイト列は共有され、コピーされません。`add` はファミリーにフェイスを 1 つ、ファイルが宣言する太さとスタイルの位置に入れます。`set_family` はファミリーのフェイスをまとめて置き換えます。

```rust
font::set_family(ctx, "Inter", [
    FontFace::new(regular_bytes),
    FontFace::new(bold_bytes),
])?;
ctx.request_repaint(); // バックグラウンドで読み込んだ後、待機中のアプリを起こす
```

`wght` 軸を持つ可変フォントはすべての太さを描けるので、1 つのファイルで Thin から Black までのファミリーになります。同じフェイスをもう一度追加しても何も変わらないため、毎フレーム `add` を呼んでも負担はわずかです。`font::remove(ctx, "Inter")` でファミリーを外せます。

## 既定のフォントとフォールバック

`set_default` はコンポーネントが使うフォントを先頭から順に並べます。前のフォントにない文字（中国語や日本語など）は次のフォントが描きます。

```rust
// コレクションファイルは 1 回だけ読み、各フェイスがバイト列を共有する。ネイティブのみ。
let cjk = FontFace::from_path("/fonts/NotoSansCJK-VF.otf.ttc")?;
font::add(ctx, "Noto Sans SC", cjk.clone().index(2))?; // フェイス 2：簡体字中国語
font::set_default(ctx, ["Inter", "Noto Sans SC"]);
```

`set_default` を呼ばなければ、`add` で追加したすべてのファミリーを追加した順に使います。名前には、アプリが自分で egui のフォント表に入れたフォントのキー（egui 自身の `"Hack"` など）も使えます：`set_default(ctx, ["MyFont", "Noto Sans SC"])`。

CJK フォントコレクションの各フェイスは同じ文字を、地域ごとの字形で描きます（Noto Sans CJK では 0 日本語、1 韓国語、2 簡体字中国語、3 繁体字中国語、4 香港）。UI の言語に合うものを使ってください。このサイトはページの言語に合わせて切り替えます。

## ファミリーを使う

テキストスタイルでファミリーを指定できます。`None` は既定のフォントです。

```rust
let mut style = TextStyle::builder().build(ui);
style.font_family = Some("Noto Sans SC".into());
ui.add(Text::new("你好").style(style));
```

指定したファミリーが先に描き、足りない文字は既定のフォントが補います。読み込まれていない名前は既定のフォントで描きます。egui で自分でレイアウトするテキストには、UI パスの中でファミリーを取得します。

```rust
let family = font::egui_family(ui.ctx(), Some("Inter"), FontWeight::Bold, false);
let font = egui::FontId::new(16.0, family);
```

## egui 自身のウィジェット

egui の `Proportional` と `Monospace` はそのままなので、`ui.label` は egui のフォントのままです。egui のウィジェットにも自分のフォントを使わせるには、egui のファミリーの先頭に入れます。egui 自身のフォントは後ろに残り、足りない文字を描きます。

```rust
font::set_egui_family(ctx, egui::FontFamily::Proportional, ["Inter", "Noto Sans SC"]);
font::set_egui_family(ctx, egui::FontFamily::Monospace, ["JetBrains Mono", "Noto Sans SC"]);
```

egui のファミリーには太さがないため、各フォントの標準の太さが入ります。Markdown のコードと `code` コンポーネントは「egui の `Monospace` + 既定のフォント」を使うので、`Monospace` を変えなくてもコメント中の中国語が表示されます。

## アプリ自身の `ctx.set_fonts`

アプリが後で `ctx.set_fonts` で egui のフォント表を置き換えると、アプリの表が優先されます。`font::add` で追加したフェイスのうち新しい表にないものは消え、`set_egui_family` による変更も同様です。既定のフォントは新しい表から選び直され、コンポーネントには引き続き適用されます。`ctx.set_fonts` は毎フレームではなくフォントが変わったときに呼んでください。毎フレーム呼ぶと、コンポーネント側と互いの変更を上書きし続けます。

## Web では

ファイルやシステムフォントの読み込み（`FontFace::from_path`、`FontFace::system`）はネイティブのみです。ブラウザでは `ehttp` などでフォントのバイト列を自分でダウンロードし、届いたら `FontFace::new` に渡してください。

> [!NOTE]
> アセンダーの高いフォント（多くの CJK フォント）はアイコンの横で低く見えます。`FontFace::new(bytes).y_offset(-0.1)` で行の高さを変えずに字形を上へ移せます。
