---
title: link
description: 打开网址或执行 handler 的文字。
---

<x-ecml of="link" />

## 用法

`link` 使用 Rust `link` 组件：标签之间的文字被点击时打开 `href`（鼠标点击，或 Tab 聚焦后按 Enter），读屏器读作链接。`open` 为 `same_tab`（默认）、`new_tab` 或 `none`。

在 Web 上，`same_tab` 会替换当前页面，正在运行的应用也随之离开，所以离开应用的链接请用 `new_tab`；原生应用总是在系统浏览器里打开链接，两者效果相同；按住 `Cmd` 或 `Ctrl` 点击时总在新标签页打开。`none` 不打开任何东西，改为处理 `@click`，用于应用内的路由。

`variant` 为 `text`（默认）、`subtle`（更安静，悬停时才显示下划线），或按钮的 `solid`、`surface`、`outline`、`ghost`，按钮样式还接受 `size`；`color` 接受主题色阶，例如 `$theme.colors.green`，对所有 `variant` 都有效。

`:icon_right` 在文字后加一个图标，`aria_label` 为读屏器命名，没有文字时必填。无论是否打开链接，`@click` 都会运行。

<x-attrs of="link" />
