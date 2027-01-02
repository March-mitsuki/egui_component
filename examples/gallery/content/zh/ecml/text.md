---
title: text
description: 带尺寸、字重、颜色和插值的文字。
---

<x-ecml of="text" />

## 用法

`variant` 选择预设：默认的 `body`，或大号加粗的 `heading`。`size` 接受主题字号（`xxs`、`xs`、`sm`、`md`、`lg`、`xl`），替换预设的字号。

其他字号写在 `font.size` 上：可以是 `20.0` 这样的数字、`f32` binding，或 `$theme.text_size.xl` 这样的主题字号。

`font.weight` 接受 `thin`、`extra_light`、`light`、`regular`、`medium`、`semi_bold`、`bold`、`extra_bold` 或 `black`。生效顺序固定为 `variant`、`size`、`font.*`，与书写顺序无关。`font.family` 是字体名，和 `font::set_default` 用的一样，没加载的字体用默认字体绘制。

双花括号插值可以显示任意已注册的 `model` 或 binding。文本首尾的空白会被去除，内部空白保留。`color` 接受主题颜色，例如 `$theme.colors.gray.l6`（默认为文本颜色）；`underline` 和 `strikethrough` 用文本颜色画一条 1 点宽的线。

`truncate="true"` 让文字保持一行，超出部分以省略号结尾。文字能否选中跟随 egui 的 `style.interaction.selectable_labels`（默认可以），也可以用 `selectable="false"` 或 `"true"` 单独设置。这些属性也都可以加冒号写成表达式，例如 `:size`、`:truncate`，见[动态样式](dynamic-styling.md)。

`@click` 和 `@double_click` 执行 handler，对应 egui 的 `clicked()` 和 `double_clicked()`；与浏览器一样，双击的第二次点击也会触发 `@click`，并且先于 `@double_click`。

带事件的 `text` 可以点击但永远不能选中文字，因此不能再写 `selectable`。它可以用 Tab 获得焦点，按 Space 或 Enter 触发 `@click`；双击没有对应的键盘操作，请另外提供入口，比如一个按钮。

<x-attrs of="text" />
