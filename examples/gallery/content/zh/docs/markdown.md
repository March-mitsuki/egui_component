---
title: Markdown
description: 按主题绘制 Markdown 文档，并像 MDX 一样用自己的组件绘制指定的元素。
---

## 打开 feature

Markdown 在 `markdown` feature 后面：

```toml
egui_component = { version = "0.5.0", features = ["markdown"] }
```

它支持 CommonMark，以及 GitHub 的表格、任务列表、删除线和 `> [!TIP]` 这样的提示块。

## 解析一次，每帧绘制

文字变化时解析一次文档，保存结果，每帧绘制：

```rust
use egui_component::markdown;

let doc = markdown::Doc::parse(include_str!("page.md"), Default::default())?;

// 每帧，通常放在滚动区域里：
markdown::render(
    ui,
    "page",
    &doc,
    markdown::Style::new(theme),
    markdown::Options::default(),
    |_, _, _| false, // 所有元素都按默认方式绘制
);
```

## 用自己的方式绘制元素

最后一个参数会在绘制每个块之前被调用。绘制这个元素并返回 `true`，或者返回 `false` 按默认方式绘制。`children.show(ui)` 绘制元素里面的内容：

```rust
markdown::render(ui, "page", &doc, markdown::Style::new(theme), markdown::Options::default(), |ui, element, children| {
    match element {
        markdown::Element::CodeBlock { lang, code } => {
            my_code_card(ui, theme, *lang, code);
            true
        }
        markdown::Element::BlockQuote { kind: Some(markdown::Alert::Warning) } => {
            my_warning(ui, theme, |ui| children.show(ui));
            true
        }
        _ => false,
    }
});
```

映射是一个 `Fn`，因为块里面的块会再次调用它。它要修改的状态请放在 `Cell` 或 `RefCell` 里。

## 标题和链接

每个标题都有一个 slug，`doc.headings()` 列出所有标题，足够做出本页旁边那样的目录。点击 `#slug` 链接会滚动到对应标题。其他链接会在浏览器里打开，除非用 `Options::default().open_urls(None)` 关掉，再从返回值的 `clicked_link` 自己处理。

## 配合 ECML

同时打开 `ecml` feature 后，Markdown 文件里可以写 [ECML](../ecml/quick-start.md) 标签和实时组件。本站的每一页都是这样：`Builder::load_markdown` 加载页面，`Builder::markdown_element` 用 ECML 组件绘制指定的元素。见仓库里的 [ECML Markdown 示例](https://github.com/March-mitsuki/egui_component/tree/main/examples)。

## 仓库里的示例

| 示例 | 内容 |
| --- | --- |
| `md_hello_world` | 最小的页面 |
| `md_component_mapping` | 用自己的组件绘制元素 |
| `md_live_editor` | 边输入边预览 |
| `md_outline` | 目录和页面之间的链接 |
| `md_includes` | 从编译器检查过的文件读取代码块 |
| `md_ecml` | 写了 ECML 的 `.md` 文件 |

```sh
cargo run --features markdown --example md_hello_world
```
