# 贡献指南

[English](CONTRIBUTING.md) | [中文](CONTRIBUTING.zh.md)

欢迎为 egui_component 提交错误修复、组件、文档、翻译和可复现的问题报告。
较大的 API 调整或新功能，请先通过 issue 讨论并确认范围。

修改 ECML 时，请同时阅读 [ECML 贡献者设计指南](ECML_DESIGN.zh.md)，了解该 feature 的目标、边界与行为约定。修改 Markdown 时，请阅读 [Markdown 贡献者设计指南](MARKDOWN_DESIGN.zh.md)。

## 分支与合并规则

项目采用 GitHub Flow：所有工作都在从 `main` 创建的短期分支上进行，
每个修改都通过 PR 合入 `main`。

- `main` 是唯一的长期分支，既是开发主线，也是发布的基础分支，要求线性历史（linear history）。
- 功能、修复和文档分支均从最新的 `main` 创建，PR 的目标是 `main`。
  外部贡献者请通过 fork 提交。
- 维护者使用 **Squash and merge** 将 PR 合入 `main`，每个 PR 对应一个提交。
  合并后删除该分支。

已有进行中分支的贡献者，应将最新的 `main` 合入或变基到自己的分支，解决冲突后再更新 PR。
发布与上传软件包由维护者处理，普通贡献者不需要运行 `publish.py`。

## 发布新版本

发布总是从 `main` 进行，通过给 `main` 上的提交打 tag 来发布。这样发布的提交和版本 tag 是同一个提交：

1. 从最新的 `main` 创建发版分支，运行[检查与代码约定](#检查与代码约定)中的全部检查，包括 `egcpkg_*` 包的测试。
   然后运行 `uv run publish.py bump <版本号>` 和 `uv run publish.py check`，
   补全该版本的 changelog，然后提交。
2. 创建以 `main` 为目标的版本号更新 PR，使用 **Squash and merge** 合并。
3. 更新本地 `main`，在 `main` 上按 `publish.py` 文档字符串中的步骤发布
   （依次为 router、style_macros、主 crate、`egcpkg_*` 包）：

   ```sh
   git switch main
   git pull --ff-only
   ```

4. 在同一个提交上创建并推送 tag，这也会部署 Gallery（见 Gallery 部署）：

   ```sh
   git tag v0.8.0
   git push origin v0.8.0
   ```

`egcpkg_*` 包的版本号始终与主 crate 相同，即使包本身没有变更也随主 crate 一起发新版本，
这样只看版本号就知道一个包对应哪个版本的 `egui_component` 和 egui。版本号由 `publish.py bump` 统一更新。
包的变更记在包自己文件夹的 `CHANGELOG.md` 里，不写进主 changelog。

不要在发版分支上发布或打 tag：squash 合并会在 `main` 上生成新的提交，
crates.io 上的版本（其 `.cargo_vcs_info.json` 记录了提交）和 tag
都会指向一个不在 `main` 上的提交。

## 开发环境

安装较新的稳定版 Rust 工具链和 Cargo，需支持 edition 2024。
如果系统需要，请安装 egui/eframe 所需的原生平台依赖。

通过 fork 贡献时，克隆自己的仓库并将官方仓库添加为 `upstream`：

```sh
git clone https://github.com/YOUR_USERNAME/egui_component.git
cd egui_component
git remote add upstream https://github.com/March-mitsuki/egui_component.git
git fetch upstream
git switch -c my-change upstream/main
```

仓库协作者可改为获取 `origin`，并从 `origin/main` 创建分支。
分支名称应能说明用途，提交保持聚焦，避免无关的格式调整。

主要目录：

- `src/`：组件、样式、字体与库 API。
- `style_macros/`：样式过程宏。
- `router/`：路由库。
- `examples/gallery/`：原生/Web Gallery 和文档站。页面是 `content/{en,zh,ja}/` 下带可运行 demo 的 Markdown，ECML 语法参考也在其中；界面文案在 `locales/`。
- `examples/ecml_*/`：ECML 应用示例，目录与 example 名统一以 `ecml_` 开头。只为完整应用场景新增示例（如 `ecml_hello_world`、`ecml_todo_app`），单个语法的演示放到 Gallery。
- `tools/ecml/` 存放 ECML 编辑器工具。目录设计和贡献流程见 [ECML 编辑器工具](#ecml-编辑器工具)。
- `examples/theme.json`：示例明暗主题。
- `tests/`：集成测试与发布工具测试。

在仓库根目录启动原生 Gallery：

```sh
cargo run -p egui-component-gallery
```

启动浏览器版 Gallery：

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
trunk serve
```

打开 <http://127.0.0.1:8080>。详细运行行为见下方的 [Gallery 开发与运行](#gallery-开发与运行)。

## 检查与代码约定

在仓库根目录，根据修改范围执行相关检查：

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --all-features
cargo test --workspace --all-features
cargo test -p egui-component-gallery
cargo test -p egcpkg_dnd --all-targets
cargo test -p egcpkg_grid_layout --all-targets
cargo test -p egcpkg_message_scroll --all-targets
```

`egcpkg_*` 包像应用一样使用主 crate。它们的示例测试驱动完整的应用，
例如在滚动惯性尚未结束时让聊天回到最新消息，能发现主 crate 自身测试遗漏的回归。
`cargo test --workspace` 只运行这些包的库测试，因此还需运行最后三条命令测试它们的示例，
发布前必须运行。这些示例及其测试使用 `examples/assets/NotoSansCJK-VF.otf.ttc` 中的 CJK 字体，
从而与实际运行的应用以相同方式排版文字；缺少该文件时回退到 egui 自带字体。

CI（`.github/workflows/ci.yml`）会在每个 PR 上用 Linux 运行上面的 `check` 和 `test` 命令。
它不检查格式，也不构建 Web 版，这两项请自行运行。

Web 相关修改还需运行 `trunk build`，并在浏览器中验证受影响页面。
UI 修改应检查明暗主题、窄窗口和相关交互状态，并在 PR 中附截图或简短录屏。

新起的名字只要能用下划线就用下划线，不用连字符，包括包、可执行程序、example、feature、
文件和目录。Gallery 的页面除外，例如 `icon-button.md`，它的文件名就是网址。
已有的带连字符的名字保持不变。

遵循周围 Rust 代码的风格以及现有组件和样式约定。
行为修复应添加回归测试，新逻辑应有有意义的测试。
公共 API 或行为变化时同步更新示例和文档，并在 PR 中说明兼容性影响。
中英文文档应保持一致。修改 Gallery 文字时，三种语言都要更新：页面在
`examples/gallery/content/{en,zh,ja}/`，界面文案在 `examples/gallery/locales/*.json`，
参考表说明在 `examples/gallery/reference/*.txt`。保留占位符。

修改 Python 发布工具时，使用 Python 3.14+ 和 [uv](https://docs.astral.sh/uv/)，运行：

```sh
uv sync
uv run python -m unittest discover -s tests -p 'test_*.py'
```

更新 Lucide 图标时，将生成的图标资源与 Rust 索引一起提交；
详见下方的 [Lucide 图标维护](#lucide-图标维护)。

## ECML 编辑器工具

编辑器扩展和共用工具统一放在 `tools/ecml/` 下。

- `tree-sitter-ecml/` 存放编辑器用的语法定义（`grammar.js`）、生成的解析器和 Tree-sitter 测试用例。
- `zed/` 存放 Zed 扩展清单、`.ecml` 文件关联，以及把语法节点映射到 Zed 主题类别的 `highlights.scm`。
- 以后支持 VS Code 时，把扩展和 TextMate 高亮规则放在 `vscode/`。多个编辑器共用的语言服务器在实现时放到 `lsp/`。

### 编辑器工具依赖

重新生成和测试语法时，需要 Node.js（确保 `PATH` 中有 `node`）、用于原生解析器测试的 C 编译器
（如 Clang 或 GCC），以及 Tree-sitter CLI 0.25.x。仓库中的解析器使用 CLI 0.25.6 生成，
可以用开发环境一节中的 Cargo 工具链安装这个版本。

```sh
cargo install tree-sitter-cli --version 0.25 --locked
tree-sitter --version
```

其他安装方式见 [Tree-sitter 安装文档](https://tree-sitter.github.io/tree-sitter/creating-parsers/1-getting-started.html)。

直接用仓库中已生成的解析器试用扩展时，需要 Git、Zed 和 [uv](https://docs.astral.sh/uv/)，
并使用仓库的 Python 3.14 环境。准备脚本由 `uv` 运行，Zed 使用 WASI SDK 编译解析器。
这个流程无需安装 Node.js 或 Tree-sitter CLI。参见[本地安装步骤](tools/ecml/README.zh.md#在本地试用-zed-扩展)。

### 修改语法与高亮

ECML 的语法以 [Rust 解析器](src/ecml/parser.rs)和 [ECML 设计指南](ECML_DESIGN.zh.md)为准。
编辑器的语法规则要能从未写完的标签、属性引号和插值中恢复，让后续代码仍可高亮。
模板及其语义由 Rust 运行时校验。

1. 改动 ECML 语法时，在同一个 PR 中按影响范围更新运行时解析器、编辑器语法和高亮查询，以及受影响的示例。若有不兼容改动，在 PR 中说明。
2. 修改编辑器解析规则时，编辑 `grammar.js`，并一起提交重新生成的 `src/` 文件。运行 `tree-sitter test`。如果现有用例没有覆盖改动后的解析或恢复行为，补一个用例。
3. 修改语法规则或高亮查询后，在 Zed 里加载开发版扩展，打开相关的 `.ecml` 示例试用。修改恢复规则时，检查未写完的语法之后的元素是否仍能正常高亮。参见[本地安装与重新生成命令](tools/ecml/README.zh.md)。

Zed 扩展在 `extension.toml` 中单独管理版本。维护者可以独立于 Rust crate 发布高亮修复。
发布扩展时，将 `grammars.ecml.rev` 固定到远端已可获取的 grammar 提交的完整 Git SHA，用 Zed 验证该版本，
并在发布说明中注明支持哪些 ECML 语法。若某种旧写法不再受支持，同时写明迁移方法。

## 组件 API 约定

组件跟随 egui 自带控件的写法，每件事只有一种写法：

- 组件是 builder：`X::new(..)` 接收必不可少的参数，其余用方法设置。只绘制一个东西的组件实现
  `egui::Widget`，用 `ui.add` 添加，返回普通的 `egui::Response`。包含其他内容的组件跟随
  `Frame` 或 `ComboBox`，以 `.show(ui, |ui| ..)` 结尾；窗口、对话框和抽屉跟随 `egui::Window`，
  在 context 上显示。
- 组件编辑的值由 `new` 接收 `&mut`，例如 `Checkbox::new(&mut checked, text)` 或
  `TextEdit::singleline(&mut text)`。文字参数接收 `impl Into<String>`，图标接收
  `impl Into<ImageSource>`。
- 外观是一个普通数据结构体 `XStyle`，公开字段沿用 egui 的命名：`fill`、`hover_fill`、
  `text_color`、`stroke`、`corner_radius`，边缘内的空白用 `inner_margin`（`egui::Margin`），
  `min_height`，部件之间的间距用 `icon_spacing` 或 `item_spacing`，不用 web 的 padding 和 gap。
  `XStyle::builder()` 接收决定外观的选项，比如 `.variant(..)`、`.size(..)` 和 `.color(..)`，
  每项都有默认值，`.build(ui)` 再按 context 里的主题解析，亮色或暗色跟随 `ui` 的 visuals；
  没有别的构造方式。用
  `.style(style)` 整体传入；builder 上没有字段的扁平副本（所有带文字组件的 `.font_family("Inter")` 除外），也没有按变体区分的构造函数。组件文字的字体是一个字段 `font: Font`（字体族、字号、字重）；颜色仍放在 palette 里，因为它跟着状态变。样式和 builder 实现了 `Clone` 和 `Debug`，不是 `Copy`，这样以后字段里放字符串或 `Vec` 也不算破坏性改动；palette 这类小的值类型仍是 `Copy`。
- 其余都是 builder 方法：内容文字（`hint_text`、`title`）、状态（`loading(bool)`、
  `invalid(bool)`、`indeterminate(bool)`）、交互（`sense`、`selectable`、`step`、关闭方式）以及
  无障碍名称（`aria_label`）。禁用用 egui 的 `ui.add_enabled`，没有单独的选项。控件没有可见文字、
  因而必须提供的名称是 `new` 的参数，例如 `IconButton::new(icon, aria_label)`。
- egui 已有的名称沿用 egui（`id_salt`、`sense`、`selectable`）。组件用
  `crate::theme::with_current` 读取主题，不接收 `&Theme`。在 ECML 中，样式属性是 `XStyle`
  字段的路径，比如按钮的 `palette.fill` 或 `metrics.min_height`，其余对应 builder 方法。

## 升级 egui 和 eframe

切换支持的 egui 版本系列时，一起更新下表中的 9 处依赖声明。
各目标原有的 feature 配置应保留，迁移需要调整时再改。

| 清单文件 | 需要更新的声明 |
| --- | --- |
| [`Cargo.toml`](Cargo.toml) | 常规依赖里的 `egui`、`egui_extras`，以及原生和 WASM 开发依赖各自的 `eframe` |
| [`examples/router/Cargo.toml`](examples/router/Cargo.toml) | 原生和 WASM 依赖各自的 `eframe` |
| [`examples/gallery/Cargo.toml`](examples/gallery/Cargo.toml) | 公共依赖里的 `egui_extras`，以及原生和 WASM 依赖各自的 `eframe` |

在仓库根目录搜索所有清单，也能查到这份清单写成后新增的声明。

```sh
rg -n '^\s*(egui|egui_extras|eframe)\s*=' -g Cargo.toml
```

1. 查阅上游发布说明中的 API 变更和最低 Rust 版本要求。如果新版本有要求，
   同步调整工具链配置。
2. 运行 `cargo check --workspace --all-targets --all-features` 解析依赖并更新
   根目录的 `Cargo.lock`。用 `cargo tree --workspace --target all -d --locked`
   检查是否解析出了多个 egui 版本系列。排查仍引入旧版本的第三方依赖，
   尤其是会与本库交换 egui 类型的依赖。
3. 执行[工作区检查](#检查与代码约定)，用 `cargo run -p egui-component-gallery --locked`
   启动原生 Gallery，用 `trunk build --release --locked` 构建浏览器版。
   验证两个版本的 Gallery，并将更新后的锁文件与依赖清单一起提交。
4. 在中英文 changelog 中记录新支持的 egui 版本系列，提醒下游应用同步升级
   会交换 `egui::Ui`、`egui::Context` 等类型的依赖。

## Gallery 开发与运行

先按[开发环境](#开发环境)中的命令启动 Gallery。

打开 <http://127.0.0.1:8080>。运行 `trunk build --release` 可在 `dist/` 生成静态网站。
Gallery 先用 egui 自带字体显示页面，再在后台切换到 Noto Sans CJK：原生版从本仓库读取，
Web 版从 GitHub 下载。Toast 显示下载进度，失败时可重试。

Gallery 也是本库的主页：Home、Docs、Components、ECML、Packages 和 Theme Generator
共用一个页头，在两个平台上都使用 `egui_component_router`。路由是以语言开头的路径，
例如 `/en/docs/introduction` 或 `/zh/components/button`；未知路径显示应用内的 404 页面。
生产环境部署时，静态资源照常提供，页面请求回退到 `index.html`；Trunk 开发服务器已启用 SPA 回退。

页面是 `examples/gallery/content/{en,zh,ja}/` 下的 Markdown 文件，通过 `<x-...>`
标签嵌入可运行的 demo 和 ECML。`<x-api>` 和 `<x-attrs>` 根据代码生成参考表，
说明文字来自 `examples/gallery/reference/*.txt`。`export-md` 程序会把每个页面导出为纯
Markdown，连同列出它们的 `llms.txt`，放到构建好的站点旁边。

### 测量性能

`profiling` feature 会加上一个窗口，显示每一帧的时间花在哪里，并在控制台输出同样的报告：
应用持续绘制时每 5 秒一次，停下来时一次，某一帧明显卡住时立刻输出。请测量发布版；
调试版会慢很多倍，窗口上会标明当前是哪一种。

```sh
cargo run --release -p egui-component-gallery --features profiling
trunk serve --release --features profiling
```

- **Interval** 是一帧到下一帧的时间，**CPU** 是这段时间里做的工作。间隔长而 CPU 时间短，
  说明时间花在 GPU 或显示器上，这部分目前测不到。应用停下来的时间不算慢。
- **Late frames** 是耗时超过显示器每帧时间 1.5 倍的帧。每帧时间取间隔的中位数，
  最多按 60 Hz 计算。
- **Own** 不包括内部其他有标记的部分。窗口自己的耗时单独列为一个阶段，测量本身的开销
  估算后写在“Load”里。
- **Record 10 s** 把 10 秒的数据收成一份报告，可以复制，例如贴到 issue 里。
- 浏览器时钟的精度约为 0.1 ms，因此在浏览器里要比较平均值，不要看单独一帧。

库里新增可能比较耗时的部分时，用 `profiling::function_scope!()` 标记。标记经由 `tracing`
到达窗口。`profiling` 同一时间只能有一个后端，所以其他工具也要从 `tracing` 接收。
窗口的代码在 `examples/gallery/src/performance/`。

## Lucide 图标维护

维护者运行 `python3 scripts/update_lucide_icons.py` 可重现固定版本，添加
`--ref main`（或 tag/commit）可更新。请一起提交生成的 `src/icon/lucide.rs`
和 `assets/lucide/`。上游 commit 记录在 `assets/lucide/source.json`，完整保留
Lucide ISC 和 Feather MIT 声明，见 [assets/lucide/LICENSE](assets/lucide/LICENSE)。

## Gallery 部署

1. 打开仓库 **Settings → Pages → Build and deployment**，将 **Source** 设置为
   **GitHub Actions**。
2. 将 `.github/workflows/gallery-pages.yml` 和 Gallery 路由修改合并到 `main`。
   在属于 `main` 的提交上创建并推送 tag，才会构建部署该 tag 对应的版本。
   普通分支推送和手动运行均不会触发部署；tag 指向的提交不属于 `main` 时会拒绝部署。
3. 打开 `github-pages` 部署显示的地址。本仓库预期地址为
   <https://march-mitsuki.github.io/egui_component/>。

例如，更新本地 `main` 后：

```sh
git switch main
git pull --ff-only
git tag v0.2.0
git push origin v0.2.0
```

如果 `github-pages` 环境配置了部署限制，还需在 **Settings → Environments →
github-pages → Deployment branches and tags** 中允许 tag 部署。

Workflow 根据 Pages 元数据同时设置 Trunk 资源路径和 `GALLERY_BASE_PATH`，再运行
`export-md`，把每个页面的 Markdown 和 `llms.txt` 放进站点。
生成的 `404.html` 支持直接打开和刷新子页面；这类回退请求仍返回 HTTP 404。
Gallery 部署不需要重新发布 crates.io，也不需要提交 `dist/` 构建产物。

本地按相同子目录构建：

```sh
GALLERY_BASE_PATH=/egui_component/ trunk build --release --locked --public-url /egui_component/
```

## Issue 与 Pull Request

提交前先搜索已有 issue 和 PR。错误报告应包含 crate 版本或 commit、
操作系统与 Rust 版本、原生/Web 目标、复现步骤或最小示例，以及预期和实际行为。
提供相关日志时，请移除凭据和私人数据。功能请求应说明使用场景和期望行为。

提交 PR 前：

- 以 `main` 为目标分支，每个 PR 聚焦一个完整目的。
- 说明解决的问题、最终行为，以及 API 或兼容性变化。
- 列出执行过的检查与结果；无法执行的检查请说明原因。
- 关联相关 issue，UI 修改附视觉效果材料。
- 更新相关测试、示例与中英文文档。

Fork 分支可通过 `git push -u origin my-change` 推送，随后创建以官方仓库
`main` 为目标的 PR。通过追加提交回应评审；重写他人正在使用的分支前请先协调。

讨论时保持尊重，提供建设性反馈。贡献遵循仓库的 [MIT 许可证](LICENSE)。
请保留第三方署名，只提交你有权贡献的代码与资源。
