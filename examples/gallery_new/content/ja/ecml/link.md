---
title: link
description: アドレスを開くか handler を実行するテキスト。
---

<x-ecml of="link" />

## 使い方

`link` は Rust の `link` コンポーネントを描画します。タグの間のテキストをクリックすると（マウス、または Tab でフォーカスして Enter）`href` を開き、スクリーンリーダーにはリンクとして読まれます。

`open` は `same_tab`（既定）、`new_tab`、`none` のいずれかです。Web では `same_tab` はページを置き換え、実行中のアプリも離れてしまうため、アプリの外へのリンクには `new_tab` を使います。

ネイティブアプリではどちらもシステムのブラウザで開くため同じ動作になり、`Cmd` か `Ctrl` を押しながらクリックすると常に新しいタブで開きます。`none` は何も開かないので、代わりに `@click` でアプリ内のルーティングを処理します。

`variant` は `text`（既定）、ホバー時だけ下線が出る控えめな `subtle`、またはボタンの `solid`、`surface`、`outline`、`ghost` で、ボタンのスタイルは `size` も受け付けます。

`color` は `$theme.colors.green` のようなテーマのカラースケールで、すべての `variant` に使えます。`:icon_right` はテキストの後にアイコンを付け、`aria_label` はスクリーンリーダー向けの名前で、テキストがない場合は必須です。

`@click` はリンクを開くかどうかに関係なく実行されます。

<x-attrs of="link" />
