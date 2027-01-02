---
title: 动态样式
description: 属性可以写常量，也可以加冒号写成绘制时求值的表达式。
---

<x-ecml of="styling" />

## 用法

样式属性可以写常量，也可以加冒号写表达式。常量是一个单词，如 `variant="ghost"`，或一个主题路径，如 `color="$theme.colors.gray.l6"`。

`$theme` 是保留关键字，它的路径与 Rust 的 `Theme` 字段一致（`$theme.colors.<色阶>.<foreground|l0..l9>`、`$theme.colors.<bg|fg>.<base|subtle|accent>`，需要整个色阶时用 `$theme.colors.<色阶>`；`font.size` 用 `$theme.text_size.<xxs..xl>`，`shadow` 用 `$theme.shadow.<popover|dialog>`），在编译模板时检查，不做反射。

在 :属性 中，单词要加引号，并可以用 `cond ? 值 : 值` 选择，其中 `cond` 与 `e-if` 的条件相同：`true`、`false` 或已注册的 `bool`，可以用 `!` 取反，并用 `&&` 和 `||` 连接。

条件可以连写，如 `:variant="a ? 'solid' : b ? 'surface' : 'ghost'"`，取第一个为真的分支。`:strikethrough` 这类 `bool` 属性直接写条件。

`width`、`item_spacing.y`、`inner_margin` 这类数值属性接受与 egui 字段类型一致的 Rust 字面量：`f32` 字段要写 `8.0` 而不是 8，边距接受 4 或 `4_i8` 这样的 `i8` 整数，写了后缀就必须匹配。

加冒号时还可以写类型完全一致的 binding，例如 `:inner_margin.left="indent"`，其中 `indent` 注册为 `i8`；这样由 Rust 计算数值，模板直接使用。binding 的值超出 egui 允许的范围（例如负的宽度）时会被截断并报告。

文字属性（`hint_text`、`aria_label`、`password_toggle_aria_label`，以及带字体的标签上的 `font.family`）接受带引号的文字，插值方式与 `text` 元素相同，例如 `:hint_text="enabled ? 'Your name' : 'Typing is off'"`；引号内的单引号写成 `\'`。

不支持算术、比较和函数调用，这些计算放在 Rust 的 `bind` getter 里。同一元素上的常量属性和对应的 :属性 不能同时使用。

条件也可以写 `$contains_pointer.<id>`：鼠标在该元素上时为真，对应 egui 的 `contains_pointer()`，所以鼠标在其中的子按钮上也算。它读取该元素上一帧的区域，因此前面的元素也可以依赖后面的元素，只是晚一帧。

`id` 在当前位置必须对应唯一的元素：要么在循环外，要么在同一行里。`$contains_focus.<id>` 在键盘焦点位于该元素内的控件上时为真，类似 CSS 的 `:focus-within`。

悬停时才显示的控件可以写 `:visible="$contains_pointer.row || $contains_focus.row"`，这样 Tab 也能到达它：焦点进入这一行的第一个控件时它就会显示，再按一次 Tab 就会落到它上面。

所有元素都支持 `visible` 或 `:visible`：为 `false` 时仍占位置，但不绘制也不响应，而 `e-if` 会直接移除元素。依赖 `hover` 的变化不要让被 `hover` 的元素移动（用 `visible` 而不是 `e-if`，并保持尺寸不变），否则它会离开鼠标，导致每帧来回闪烁。
