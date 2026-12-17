---
title: text_edit
description: String の model にバインドする 1 行または複数行の入力欄。
---

<x-ecml of="text_edit" />

## 使い方

`text_edit` は `e-model` で `String` の `model` を編集し、`size`、`variant`（`subtle`、`outline`、`flushed`）、`color`（`$theme.colors.red` のようなカラースケール）、`width`、`placeholder`、`disabled`、`read_only`、`is_invalid` を受け付けます。

読み取り専用の入力欄はフォーカス、選択、コピーができますが、編集はできず、イベントも発火しません。`is_invalid` は `select` と同じく赤い無効状態の枠線を描き、値が無効であることをスクリーンリーダーに伝えます。

`input_type="password"` はテキストを隠し、表示切り替えボタンを追加します。`password_toggle_aria_label` でそのボタンのスクリーンリーダー向けの名前をローカライズできます（既定は "`Show` `password`"）。

`size`、`variant`、`color`、`disabled`、`read_only`、`is_invalid`、`input_type` はコロンを付けても使えます。`placeholder` と切り替えボタンの名前は補間に対応しています。`width` を指定しない場合は利用可能な幅を使います。

`@submit`、`@cancel`、`@blur`、`autofocus` にも対応しています。下の「イベント」を参照してください。`multiline` を付けると複数行の入力欄になります。

`rows` は最低限表示する行数（既定は 4）、`max_rows` は枠内でスクロールし始めるまでに伸びる行数です（既定は 5、`none` で無制限）。`input_type` と `@submit` は単一行のみです。見えるラベルがない場合は、`aria_label` でスクリーンリーダー向けの名前を付けます。

`placeholder` は入力すると消えるので名前の代わりにはなりません。編集可能なコントロールには明示的な `id` を付けると、テンプレートを編集してもフォーカスとカーソルが保たれます。

## イベント

フォーカスのある `text_edit` は、フォーカスを失うたびにイベントを 1 つ発生させます。Enter では `@submit`、`Esc` では `@cancel`、それ以外（別の場所のクリックや Tab など）では `@blur` です。

専用のイベントが登録されていない場合は `@blur` が代わりに発生するため、`@submit="save"` `@blur="save"` は一度だけ保存します。handler は引数を取らず、`todo.save` のような行 handler も使えます。

描画の後に 1 フレームにつき一度だけ実行され、同じフレームで入力したテキストを読み取れます。`@submit` を持つ入力欄は Enter の後もフォーカスを保つので、続けて次の項目を入力できます。`autofocus="true"` は入力欄が現れたときにフォーカスします。

最初の表示時、`e-if` でその分岐が選ばれたとき、その行が追加されたときです。無効な入力欄はイベントを発生させません。複数行の入力欄は Enter で改行するため `@submit` を受け付けません。Escape では引き続き `@cancel` が発生します。

<x-ecml of="text_events" />

## スタイルフィールド

コンポーネントの Rust `Style` の各フィールドは、フィールドのパスを名前とする属性になり、`size`、`variant`、`color` が作るプリセットの上に適用されます。

`Stroke` は `.width` と `.color`、`corner_radius` と余白は全体または一部（`.nw` や `.left` など）で書き、一部の指定が全体より優先されます。色は `$theme` の色、長さは `f32`、角丸は `u8`、余白は `i8` です。どのフィールドもコロンを付けて式を書けます。

`focus_ring` はテーマに任せます。このタグが受け付けるもの:

```text
padding_x
height
corner_radius (.nw, .ne, .sw, .se)
text_size
palette.normal_bg
palette.hover_bg
palette.focus_bg
palette.text_color
palette.placeholder_color
palette.border_stroke.width
palette.border_stroke.color
palette.hover_stroke.width
palette.hover_stroke.color
palette.focus_stroke.width
palette.focus_stroke.color
palette.invalid_stroke.width
palette.invalid_stroke.color
password_toggle_style.width
password_toggle_style.height
password_toggle_style.icon_size
password_toggle_style.corner_radius (.nw, .ne, .sw, .se)
password_toggle_style.palette.normal_bg
password_toggle_style.palette.hover_bg
password_toggle_style.palette.active_bg
password_toggle_style.palette.text_color
password_toggle_style.palette.stroke.width
password_toggle_style.palette.stroke.color
```
