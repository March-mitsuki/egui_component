---
title: ECML
description: 用运行时可以重新加载的模板描述界面，状态留在 Rust 里。
---

ECML（egui_component Markup Language）用模板描述界面，模板里的标签就是本库的组件。状态由 Rust 保存，用户的操作也由 Rust 处理，`View` 把模板画进任意 egui `Ui`。

```ecml
<layout main_dir="left_to_right" item_spacing.x="8.0" cross_align="center">
    <text_edit id="name" e-model="name" placeholder="Your name" />
    <button :disabled="!can_save" @click="save">Save</button>
</layout>
```

## 为什么用它

在 egui 里，界面的每一处改动都是 Rust 代码的改动，需要编译、重启，应用的状态也会丢失。用 ECML 时，编辑并保存模板，正在运行的应用下一帧就会显示改动，状态保持不变。

- **Rust 说了算。** 模板只能访问 Rust 注册的值、处理函数和列表，没有脚本。
- **标签就是组件。** 属性就是各组件的 builder 方法和它的样式结构体（比如 `ButtonStyle`）的字段。
- **报错清楚。** 出错时会给出文件、行号和列号，屏幕上保留最后一个有效的界面。

> [!WARNING]
> ECML 还处在早期阶段，语法和 API 在版本之间仍可能变化。

<x-actions primary="开始使用" primary_href="../ecml/quick-start.md" secondary="查看详情" secondary_href="../ecml/introduction.md" />
