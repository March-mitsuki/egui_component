# Markdown 贡献者指南

[English](MARKDOWN_DESIGN.md) | [中文](MARKDOWN_DESIGN.zh.md)

本文定义可选 `markdown` feature 及其 ECML 集成的设计目标、架构边界与行为约定。修改解析器、渲染、ECML 块或 Gallery 的内容流程之前，请先阅读本文。仓库通用协作流程见[贡献指南](CONTRIBUTING.zh.md)，ECML 语言见 [ECML 设计指南](ECML_DESIGN.zh.md)。

> **状态：** 第一层（`markdown`）和第二层（Markdown 中的 ECML）已实现，第三层仍在计划中。每个阶段完成后更新相应各节。

## 目标与边界

文档用 Markdown 写：在仓库里、在 GitHub 上、在编辑器里，也是 AI 工具读写的格式。`markdown` feature 用本库的主题和组件在 egui 中绘制 Markdown 文档，并允许文档嵌入 ECML，就像 MDX 嵌入 JSX 一样，让页面在段落之间展示可编辑的实时示例。与 MDX 的 `components` 一样，应用还可以把 Markdown 自身的元素（如标题、代码块、引用块）映射为自己的绘制方式。

- 文件仍是普通的 `.md`，不新造扩展名或方言名称：嵌入的组件是 ECML 元素，而 Markdown 本来就允许内嵌 HTML。GitHub、编辑器和 AI 工具可以原样读取，看不懂的标签按文本显示。
- 分三层，每层都可以不依赖上层单独使用：
  1. `markdown`：解析并绘制 Markdown，不涉及 ECML；
  2. Markdown 中的 ECML：文档里的 ECML 元素和实时示例；
  3. Gallery：改写为 Markdown 页面，既绘制显示，也以原始 `.md` 提供。
- 与 ECML 一样，渲染器与宿主无关：接收 `egui::Ui` 和 `Theme`，复用现有组件，把窗口、输入和重绘交给宿主。
- 不是目标：渲染 HTML 或 CSS、MDX 的 JavaScript 表达式、把行内元素映射为组件（见组件映射）、从文档调用任意 Rust。文档能运行的一切都来自应用注册的内容，与 ECML 相同。

## 命名与位置

- feature 叫 `markdown`，模块是 `src/markdown`，与 `src/ecml`、`src/components` 同级。它不是单个组件：除了渲染器，还有文档模型、标题大纲和 front matter。只有 `markdown::render` 遵循组件约定（`Style`、`Options`、`render(ui, id_salt, ..., style, options)`）。
- ECML 集成放在 `src/ecml/markdown.rs`，同时启用 `ecml` 和 `markdown` 时编译。它需要 ECML 编译器的内部接口（注册表、import、诊断、热更新），因此依赖是单向的：`markdown` 不知道 ECML，`ecml` 使用 `markdown`。
- `full` 包含 `markdown`。

## 第一层：`markdown`

```rust
use egui_component::markdown;

let doc = markdown::Doc::parse(source, markdown::ParseOptions::default())?;
markdown::render(
    ui, "doc", &doc, markdown::Style::new(theme), markdown::Options::default(),
    |_, _, _| false, // 所有元素都按默认方式绘制
);
```

### 解析

- 使用 [pulldown-cmark](https://crates.io/crates/pulldown-cmark)，作为该 feature 的可选依赖：纯 Rust、体积小，可以编译到 wasm。支持 CommonMark 以及 GitHub 扩展：表格、任务列表、删除线、自动链接和提示块。提示块（`> [!NOTE]` 以及同类的 `TIP`、`IMPORTANT`、`WARNING`、`CAUTION`）是带 `kind` 的引用块，所以 callout 不需要自造语法，GitHub 上也能正常显示。
- 解析一次，每帧绘制：`Doc` 持有解析后的块。应用保存它，只在源文本变化时重新解析。
- `Doc::headings()` 列出每个标题的级别、文字和 slug。slug 在文档内唯一，生成规则与 GitHub 相同。宿主用它做锚点和「On this page」大纲。
- Front matter：文件最开头两行 `---` 之间的可选块，按 `key: value` 逐行读取，`Doc::front_matter()` 以字符串返回。它是 YAML 的一个小子集，不是 YAML：不支持嵌套、列表和类型，也不引入 YAML 依赖。ECML 的 `import` 行也写在这里（见第二层）。
- 引入文件：info string 带 `file=PATH` 的代码块，内容来自 `ParseOptions::include`，即一个 `|path| -> Option<&'static str>` 函数。应用用 `include_str!` 填充它，所以显示的代码就是编译器检查过的文件。函数不认识的路径会报错并指出行号。代码块自身的内容会被忽略。

  ````md
  ```rust file=pages/icon_button.rs
  ```
  ````

### 渲染

| Markdown | 绘制方式 |
| --- | --- |
| 段落、强调、加粗、删除线、行内代码 | `text`，使用主题的文字样式 |
| 标题 | `text`，使用主题的标题字号 |
| 围栏代码块和缩进代码块 | 启用 `code` feature 时用 `code`；否则用等宽 `text` |
| 列表和任务列表 | 带标记的 `text`；任务项显示只读的 checkbox |
| 引用块 | 带强调色边框的 `frame`；提示块使用对应类型的颜色和标题（“Note”“Tip”等） |
| 表格 | egui 的 grid，使用主题颜色 |
| 比文档宽的代码块和表格 | `scroll_area`，横向滚动（`Style::scroll_area`） |
| 分隔线 | `separator` |
| 图片 | `egui::Image`，通过应用安装的加载器加载 |
| 链接 | 在文字中按 `link` 的颜色和下划线（`Style::link`）绘制；见下文 |
| 内嵌 HTML | 第一层按文本显示源码；第二层作为 ECML |

- 链接：被点击的链接目标写入 `Response::clicked_link`。另有两个默认开启的开关：`Options::open_anchors` 让 `#slug` 链接滚动到对应标题，`Options::open_urls`（`Option<link::Target>`）让其他链接在当前或新标签页打开，与 `link` 组件的 `Options::open` 相同。只把 `open_urls` 设为 `None` 时页内跳转照常工作，其余链接（比如指向应用其他页面的相对链接）由应用自己处理。`markdown::scroll_to_heading(ctx, response.id, slug)` 可以从 Rust 以同样方式滚动（用于目录）；文档需要放在滚动区域里。
- 文字可选中，与 `text` 的默认行为一致。
- `Style::new(theme)` 从主题生成所有尺寸和颜色；字段与其他组件的 `Style` 一样是公开的。

### 组件映射

`render` 的最后一个参数把元素映射为调用方自己的绘制，与 MDX 的 `components` 相同。每个块级元素在默认绘制之前调用它一次，返回是否已经画了这个元素；返回 `false` 则按默认方式绘制。

```rust
markdown::render(ui, "doc", &doc, style, options, |ui, element, children| match element {
    markdown::Element::Heading { level: 2, slug, .. } => {
        my_heading(ui, slug, children);
        true
    }
    markdown::Element::BlockQuote { kind: Some(markdown::Alert::Warning) } => {
        my_callout(ui, |ui| children.show(ui));
        true
    }
    _ => false,
});
```

- 元素沿用 MDX 和 HTML 的名字，`Element` 的变体与之对应：

  | 名字 | `Element` | 携带的信息 |
  | --- | --- | --- |
  | `h1`–`h6` | `Heading` | `level`、`slug`、`text` |
  | `p` | `Paragraph` | |
  | `pre` | `CodeBlock` | `lang`、`code`（展开引入之后） |
  | `blockquote` | `BlockQuote` | `kind: Option<Alert>` |
  | `img` | `Image` | `src`、`alt`、`title` |
  | `hr` | `Rule` | |
  | `table` | `Table` | 各列的对齐方式 |
  | `ul`、`ol` | `List` | `ordered`、`start` |
  | `li` | `Item` | `task: Option<bool>`，任务项的勾选状态 |
  | 内嵌 HTML | `Html` | `source` |

  `Element` 标为 `#[non_exhaustive]`，以后新增类型不会破坏调用方。
- `children.show(ui)` 绘制元素包含的内容：标题或段落的文字、引用块或列表项里的块、表格的行。映射后的容器可以包住原来的内容，相当于 MDX 的 `children`。没有子内容的元素（`pre`、`img`、`hr`）拿到的 `children` 为空。
- 映射函数是 `Fn` 而不是 `FnMut`：`children.show` 会为里面的块再次调用它。需要修改的状态请放进 `Cell` 或 `RefCell`。
- 只映射块级元素。egui 把一个段落排成一个 galley，在其中插入控件会打断换行；行内元素（链接、强调、行内代码）通过 `Style` 调整样式，链接点击写入 `Response::clicked_link`。
- 第一层中，内嵌 HTML 除非被映射绘制，否则按源码显示，所以 Rust 应用不用 ECML 也能给某个标签赋予自己的含义。

### Gallery 之外的用途

渲染器可以单独使用，例如在 `egcpkg_message_scroll` 的聊天示例里渲染助手的回复。

## 第二层：Markdown 中的 ECML

````md
---
title: icon_button
import IconButtonDemo from "./demos/icon_button.ecml"
---

# icon_button

只有图标的按钮。`aria_label` 必填。

<IconButtonDemo />

```ecml preview
<icon_button :icon="heart" aria_label="Like" @click="like" />
```
````

- 入口：`Builder::load_markdown(source)` 返回一个普通的 `View`。文档能使用的就是 builder 上注册的 binding、handler、列表、组件、包和 `x-` Rust 控件，没有别的。
- Front matter 里的 `import` 行遵循 ECML 的 import 规则，路径相对于 `.md` 文件。
- 位于行首、且不在代码块和 HTML 注释中的元素是 ECML：与 `.ecml` 文件一样只有一个根元素，在它所在的位置绘制。元素内可以有空行；它最后一行的结尾不能再有其他内容。它在 Markdown 解析之前被找出，所以列表项中缩进的行也算，而块引用中的行以 `>` 开头，不算。其他 HTML（例如注释）不绘制。
- ECML 和 Markdown 的错误都指向 `.md` 文件中的行和列。
- ` ```ecml preview ` 代码块显示代码，并在下方显示同一段代码的实时效果。没有 `preview` 时只是高亮的代码。预览不作为 `pre` 参与映射。
- `file=` 代码块与 import 一样，相对于 `.md` 文件、从源的文件中读取，不使用 `ParseOptions::include`。
- 源文件与 `ecml::source!` 相同（它也接受 `.md` 文件）：release 和 wasm 构建中嵌入二进制，原生 debug 构建中保存时重新加载，被 import 的文件、`file=` 文件和映射的组件也一样。
- 反过来，模板用 `<markdown>` 元素绘制 Markdown，可以直接写在里面，也可以插值，例如 `<markdown>{{ m.text }}</markdown>`；见 [ECML_DESIGN.zh.md](ECML_DESIGN.zh.md) 的"markdown 元素"。里面没有 ECML，但和文档一样映射元素。
- 第一版不包括：正文中的 `{{ }}` 插值、段落内的行内元素、`<markdown>` 中的 ECML，以及在 builder 上注册组件、让文档不写 import 就能使用（MDX 的 provider 也有这个作用；ECML 的组件只来自 import 和包）。

### ECML 中的组件映射

builder 为它加载的所有文档把元素映射为 ECML 组件，与 MDX 的 `MDXProvider` 相同。文档本身不需要写任何东西，原始 `.md` 仍是普通的 Markdown。

```rust
View::<State>::builder()
    .markdown_element("h2", ecml::source!("docs/heading.ecml"))
    .markdown_element("blockquote", ecml::source!("docs/callout.ecml"))
    .load_markdown(ecml::source!("content/en/components/icon-button.md"))
```

```html
<!-- docs/callout.ecml -->
define Props { kind: Option<String> }
define Slots { default }
<frame inner_margin="12"
       :fill="kind == 'warning' ? $theme.colors.yellow.l1 : $theme.colors.bg.accent">
  <text font_weight="bold">{{ kind.unwrap_or('note') }}</text>
  <slot />
</frame>
```

- 名字与 Rust 映射相同。未知的名字或重复映射同一个名字都会报错。
- 每种元素传入固定的 prop；组件声明了默认 slot（`define Slots { default }`）时，元素内容传入该 slot，否则内容不绘制：

  | 名字 | Props |
  | --- | --- |
  | `h1`–`h6` | `level: i32`、`slug: String` |
  | `p`、`hr`、`table`、`ul` | 无 |
  | `ol` | `start: i64` |
  | `li` | `task: Option<bool>`：不是任务项时为 none，否则表示是否勾选 |
  | `pre` | `lang: Option<String>`、`code: String` |
  | `blockquote` | `kind: Option<String>`（`note`、`tip`、`important`、`warning`、`caution`） |
  | `img` | `src: String`、`alt: String`、`title: Option<String>` |

  组件声明自己用到的 prop，是上表的子集。声明了列表之外的 prop 或类型不符时，builder 加载时报错，并指出组件文件。组件用 ECML 的比较判断 `Option` prop，例如 `e-if="kind == 'warning'"` 或 `e-if="task == true"`，用 `unwrap_or` 显示它们。
- 映射的组件是普通的 ECML 组件：与包里的文件一样，只能看到自己的 prop 和 `$theme`，也可以 import 其他组件。组件内的错误会指出文档中的元素，例如 `(in <li> at docs/page.md:3:3)`。
- 映射元素内容中的 ECML（例如列表项中的元素）与文档其他位置一样运行。
- ECML 元素和 HTML 不参与映射。
- 模板中的 `<markdown>` 元素以同样的方式映射元素，内容无论是直接写的还是插值的都一样，例如聊天里绘制的 `<markdown>{{ m.text }}</markdown>`。它的内容要到绘制时才知道，所以组件的 prop 读取正在绘制的元素，而不是在模板加载时固定下来。

### 计划：按元素种类映射

ECML 类型设计的第 3 阶段（见 [ECML_DESIGN.zh.md](ECML_DESIGN.zh.md) 的"类型：enum 与类型文件"）把上面的名字换成 Rust 的形状，使 ECML 和 Rust 的映射用同样的方式选择和描述元素：

```rust
.markdown_element(markdown::ElementKind::Heading, ecml::source!("docs/heading.ecml"))
```

```html
<!-- docs/heading.ecml -->
import type { Heading } from "egui_component/markdown.ecml"
define Props { ..Heading }
define Slots { default }
<layout main_dir="left_to_right" item_spacing.x="8.0">
  <text e-if="level == 2">§</text>
  <slot />
</layout>
```

- `markdown::ElementKind` 是去掉数据的 `markdown::Element`，就像 `io::ErrorKind` 之于 `io::Error`，由 `Element::kind()` 得到：`Heading`、`Paragraph`、`CodeBlock`、`BlockQuote`、`Image`、`Rule`、`Table`、`List`、`Item`。一个映射涵盖所有级别或所有列表类型；默认 slot 保留每个级别的排版和每种列表的标记，所以只写 `<slot />` 时元素和原来一样。
- prop 跟随 `Element` 的字段，以同名内置类型的形式放在 `egui_component/markdown.ecml` 中：`Heading { level: u8, slug: String, text: String }`、`List { ordered: bool, start: u64 }`、`Item { task: Option<bool> }`、`CodeBlock { lang: Option<String>, code: String }`、`BlockQuote { kind: Option<Alert> }` 和 `Image { src: String, alt: String, title: Option<String> }`。`Paragraph`、`Rule` 和 `Table` 不传 prop（ECML 没有表示表格对齐方式的类型）。组件仍然可以只声明用到的 prop，或者展开整个类型。
- `Alert` 就是 Rust 的 `markdown::Alert`，开启 `ecml` feature 时它 derive `ecml::Enum`；egui_component 把它导出为 `import type { Alert } from "egui_component"`。展开 `..BlockQuote` 得到的 `kind: Option<Alert>` prop 不需要这行 import；组件只有在写出 `Alert` 时才需要 import，例如 `kind == Alert::Warning`。映射的组件看不到应用和包的名字，所以写出的每个类型都要 import。

## 第三层：Gallery

- 页面改为 `examples/gallery/content/{en,zh,ja}/` 下的文件，例如 `content/en/components/icon-button.md`。它们取代 `locales/*.json` 中较长的 `:body` 文本和 `Section` 表；界面上的短文案仍留在语言文件中。
- URL 加上语言前缀：`/en/components/icon-button` 绘制页面，`/en/components/icon-button.md` 返回原始文件。不带前缀的旧 URL 重定向到当前语言的页面。
- 原始文件不需要应用代码处理：Gallery 是静态站点，构建时把 Markdown 复制到 `dist/`，由静态服务器提供。Trunk 的 `pre_build` hook 运行一个脚本，在复制时展开所有 `file=` 代码块，使对外提供的 `.md` 包含真实代码，而不是空代码块。
- 构建时还会生成 `llms.txt`，列出每个页面的 `.md` 地址，这是向 AI 工具提供文档的通行做法。
- 页面之间的相对链接，例如 `./button.md`，映射为 Gallery 路由，例如 `/en/components/button`。
- Gallery 把元素映射为自己的样式：带锚点链接的标题、带 Copy 按钮的代码块、以 callout 显示的提示块。
- 有一个测试遍历所有 `.md` 文件，检查每个 `file=` 路径都能在 Gallery 的引入表中找到，确保绘制的页面和对外提供的文件内容一致。
- 迁移顺序：先 Docs 页面，再 ECML 指南，最后组件页面。

## 阶段

1. 已完成：`src/markdown` 和 `markdown` feature：解析、`Doc`、渲染、引入文件、组件映射、测试和 CHANGELOG 条目。`egcpkg_message_scroll` 的 `rust_chat` 示例用它渲染回复。
2. 已完成：`src/ecml/markdown.rs`：front matter 中的 import、ECML 块、`ecml preview` 和 `Builder::markdown_element`，写入 [ECML_DESIGN.zh.md](ECML_DESIGN.zh.md)。`md_ecml` 示例用它们绘制一个页面。
3. Gallery：语言前缀和重定向、`content/`、展开引入后的原始 `.md`、`llms.txt`，然后迁移页面。
