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

<x-attrs of="text_edit" />
