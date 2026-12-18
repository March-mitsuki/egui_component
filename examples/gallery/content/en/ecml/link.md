---
title: link
description: Text that opens an address or runs a handler.
---

<x-ecml of="link" />

## Usage

`link` draws the Rust link component: the text between its tags opens `href` when clicked, by mouse or by Enter once Tab reaches it, and screen readers announce a link. open is `same_tab` (default), `new_tab` or `none`.

On the Web, `same_tab` replaces the page and with it the running app, so use `new_tab` for links that leave it; native apps open every link in the system browser, so both work the same there, and a click with Cmd or Ctrl held always opens a new tab. `none` opens nothing: handle `@click` instead, for a route inside the app.

`variant` is text (default) or subtle, quieter and underlined only on hover, or a button's `solid`, `surface`, `outline` or `ghost`, which also take `size`; `color` takes a theme scale such as `$theme.colors.green` for every `variant`. `:icon_right` adds an icon after the text, and `aria_label` names the link for screen readers, required when it has no text. `@click` runs whether or not the link opens.

<x-attrs of="link" />
