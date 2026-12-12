---
title: Button
description: 触发一个操作。四种变体、三种尺寸，支持禁用和加载状态，图标可以放在文字任意一侧。
---

<x-demo of="Component::Button" />

## 变体

每种变体都有 `sm`、`md`、`lg` 三个尺寸的预设，颜色取自主题的 primary 色阶。

```rust
let solid = button::Style::new_solid_md(theme);
let outline = button::Style::new_outline_md(theme);
let quiet = button::Style::new_ghost_sm(theme);
```

> [!TIP]
> `Style` 只管外观，状态和屏幕阅读器读出的名称放在 `Options` 里。所以加载中、禁用和正常时可以共用同一个 `Style`。

## Options

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `state` | `ButtonState` | `None`、`Disable` 或 `Loading` |
| `aria_label` | `Option<&str>` | 屏幕阅读器读出的名称，默认用按钮文字 |

## 在 ECML 中

`<button>` 用属性表达同样的选项：`variant`、`size`、`disabled` 和 `loading`，处理函数写在 `@click` 上。

```html
<button variant="outline" :disabled="!dirty" @click="save">Save</button>
```
