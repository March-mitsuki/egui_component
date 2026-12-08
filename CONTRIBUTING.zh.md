# 贡献指南

[English](CONTRIBUTING.md) | [中文](CONTRIBUTING.zh.md)

欢迎为 egui_component 提交错误修复、组件、文档、翻译和可复现的问题报告。
较大的 API 调整或新功能，请先通过 issue 讨论并确认范围。

修改 ECML 时，请同时阅读 [ECML 贡献者设计指南](ECML_DESIGN.zh.md)，了解该 feature 的目标、边界与行为约定。修改 Markdown 时，请阅读 [Markdown 贡献者设计指南](MARKDOWN_DESIGN.zh.md)。

## 分支与合并规则

所有修改遵循 `功能分支 → dev → main` 的流程。

- `main` 是稳定集成与发布的基础分支，要求线性历史（linear history）。
- `dev` 是集中集成和验证下一轮修改的共享分支，允许 merge commit，
  不应对它启用线性历史要求。
- 功能、修复和文档分支均从 `dev` 创建，PR 的目标是 `dev`，而非 `main`。
  外部贡献者请通过 fork 提交。

维护者通常使用 **Squash and merge** 将功能 PR 合入 `dev`，每个 PR 对应一个提交。
累计修改验证完成后，创建 `dev → main` 的 PR，同样使用 **Squash and merge**。
合并后保留 `dev` 分支。

每次 `dev → main` 合并完成后，由维护者将 `main` 普通合并回 `dev`：

```sh
git switch dev
git fetch origin
git merge origin/main
git push origin dev
```

执行前确保工作区干净、本地 `dev` 已同步远端。这里假设 `origin` 指向官方仓库。
出现冲突时先解决冲突、检查结果并重新运行相关检查，再推送。
如果 `dev` 禁止直接推送，通过允许 merge commit 的同步 PR 完成这一步。

这一步让 `main` 上的新提交成为 `dev` 的祖先。Squash 会创建新提交，
仅仅文件内容相同并不代表两条分支已经建立了这一历史关系。
后续 PR 的提交列表仍可能包含旧提交，判断本轮发布内容时应查看文件差异。
`dev` 中存在 merge commit 不影响 `main` 保持线性历史。
不要在日常协作中重置或强制推送共享的 `dev`，也不要使用
`git merge -s ours` 同步，因为它会丢弃另一侧的文件改动。

已有进行中分支的贡献者，应将更新后的 `dev` 合入自己的分支，解决冲突后再更新 PR。
发布与上传软件包由维护者处理，普通贡献者不需要运行 `publish.py`。

## 发布新版本

发布总是从 `main` 进行，不在 `dev` 上进行。这样发布的提交和版本 tag 是同一个提交，并且属于 `main`：

1. 在 `dev` 上运行[检查与代码约定](#检查与代码约定)中的全部检查，包括 `egcpkg_*` 包的测试。
   然后运行 `uv run publish.py bump <版本号>` 和 `uv run publish.py check`，
   补全该版本的 changelog，然后提交。
2. 创建 `dev → main` 的 PR，使用 **Squash and merge** 合并。
3. 更新本地 `main`，在 `main` 上按 `publish.py` 文档字符串中的步骤发布
   （依次为 router、style_macros、主 crate）：

   ```sh
   git switch main
   git pull --ff-only
   ```

4. 在同一个提交上创建并推送 tag，这也会部署 Gallery（见 Gallery 部署）：

   ```sh
   git tag v0.4.0
   git push origin v0.4.0
   ```

5. 按上文的方法将 `main` 合并回 `dev`。

不要在 `dev` 上发布或打 tag：squash 合并会在 `main` 上生成新的提交，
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
git switch -c my-change upstream/dev
```

仓库协作者可改为获取 `origin`，并从 `origin/dev` 创建分支。
分支名称应能说明用途，提交保持聚焦，避免无关的格式调整。

主要目录：

- `src/`：组件、样式、字体与库 API。
- `style_macros/`：样式过程宏。
- `router/`：路由库。
- `examples/gallery/`：原生/Web Gallery、文档与翻译。ECML 语法参考和可交互 demo 也放在这里。
- `examples/ecml_*/`：ECML 应用示例，目录与 example 名统一以 `ecml_` 开头。只为完整应用场景新增示例（如 `ecml_hello_world`、`ecml_todo_app`），单个语法的演示放到 Gallery。
- `tools/ecml/` 存放 ECML 编辑器工具。目录设计和贡献流程见 [ECML 编辑器工具](#ecml-编辑器工具)。
- `examples/theme.json`：示例明暗主题。
- `tests/`：集成测试与发布工具测试。

在仓库根目录启动原生 Gallery：

```sh
cargo run --example gallery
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
cargo test --example gallery
cargo test -p egcpkg_dnd --all-targets
cargo test -p egcpkg_message_scroll --all-targets
```

`egcpkg_*` 包不随主 crate 发布，但它们像应用一样使用主 crate。它们的示例测试驱动完整的应用，
例如在滚动惯性尚未结束时让聊天回到最新消息，能发现主 crate 自身测试遗漏的回归。
`cargo test --workspace` 只运行这些包的库测试，因此还需运行最后两条命令测试它们的示例，
发布前必须运行。这些示例及其测试使用 `examples/assets/NotoSansCJK-VF.otf.ttc` 中的 CJK 字体，
从而与实际运行的应用以相同方式排版文字；缺少该文件时回退到 egui 自带字体。

Web 相关修改还需运行 `trunk build`，并在浏览器中验证受影响页面。
UI 修改应检查明暗主题、窄窗口和相关交互状态，并在 PR 中附截图或简短录屏。

遵循周围 Rust 代码的风格以及现有组件和样式约定。
行为修复应添加回归测试，新逻辑应有有意义的测试。
公共 API 或行为变化时同步更新示例和文档，并在 PR 中说明兼容性影响。
中英文文档应保持一致。修改 Gallery 文案时，更新所有支持的语言并保留占位符，
详见[翻译指南](examples/gallery/locales/README.md)。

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

每个组件模块提供 `render(ui, ..., style: Style, options: Options)`。只有外观可配置的组件（如 `card`、`progress`）在有行为设置之前不接收 `Options`：

- `Style` 只包含外观：颜色、尺寸、间距、字体、frame、对齐、动画时长，以及内容的排版方式（如
  `truncate`、`max_rows`）。用基于主题的构造函数（`new_*`）和构建方法设置。
- 其余都放在 `Options` 中：交互（`disabled`、`read_only`、`sense`、`selectable`、`step`、
  关闭方式）、状态（`indeterminate`、`is_invalid`、按钮的 loading、初始展开状态、位置或滚动偏移）、
  内容文字（`placeholder`、`title`、`description`），以及语义和无障碍名称（`aria_label`、
  `current_kind`）。
- `Options` 实现 `Default`，默认值保持原有行为，并提供构建方法，因此大多数调用直接传
  `Default::default()`。字符串使用借用的 `&'a str`；字段允许时派生 `Clone, Copy, Debug`。
- 主 `render` 接收 `Options`；其他公开函数使用自己的 `<函数名>Options`，例如 `render_header` 的
  `HeaderOptions`。`Options` 放在 `style` 之后、末尾的内容闭包之前。
- 控件没有可见文字、因而必须提供的名称，改用位置参数，例如
  `icon_button::render(ui, icon, aria_label, style)`。
- egui 已有的名称沿用 egui（`sense`、`selectable`）。在 ECML 中，样式属性对应 `Style`，其余对应
  `Options`。

## 升级 egui 和 eframe

切换支持的 egui 版本系列时，一起更新下表中的 9 处依赖声明。
各目标原有的 feature 配置应保留，迁移需要调整时再改。

| 清单文件 | 需要更新的声明 |
| --- | --- |
| [`Cargo.toml`](Cargo.toml) | 常规依赖里的 `egui`、`egui_extras`，以及原生和 WASM 开发依赖各自的 `eframe` |
| [`examples/router/Cargo.toml`](examples/router/Cargo.toml) | 原生和 WASM 依赖各自的 `eframe` |
| [`examples/gallery/web/Cargo.toml`](examples/gallery/web/Cargo.toml) | 公共依赖里的 `egui_extras`，以及原生和 WASM 依赖各自的 `eframe` |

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
3. 执行[工作区检查](#检查与代码约定)，用 `cargo run --example gallery --locked`
   启动原生 Gallery，用 `trunk build --release --locked` 构建浏览器版。
   验证两个版本的 Gallery，并将更新后的锁文件与依赖清单一起提交。
4. 在中英文 changelog 中记录新支持的 egui 版本系列，提醒下游应用同步升级
   会交换 `egui::Ui`、`egui::Context` 等类型的依赖。

## Gallery 开发与运行

先按[开发环境](#开发环境)中的命令启动 Gallery。

打开 <http://127.0.0.1:8080>。运行 `trunk build --release` 可在 `dist/` 生成静态网站。
Web Gallery 使用 WebGL，先以默认字体显示页面，再从 GitHub 异步下载多语言字体。右下角 Toast 显示下载进度，失败时可重试；桌面版使用相同的后台下载、进度提示和失败重试流程。
桌面版本使用 `cargo run --example gallery` 运行。

### 字体交互示例

Gallery 的 **Text** 页面可以运行时切换字体、开关中文 fallback、删除主字体，以及尝试加载错误字体。

该页面也支持输入 HTTP(S) 字体文件直链，通过 `ehttp` 异步下载。默认使用 Google Fonts 的 Black Ops One Latin 字体地址：粘贴字体 URL，再点击 **Load font**。Gallery 使用 `wuff` 将 WOFF2 解压为 OpenType，再调用 `replace_family`；这些依赖仅用于示例。TTF/OTF/TTC 字节直接交给管理器。下载或解析失败时保留当前字体；取消或切换其他字体后，迟到的下载结果不会覆盖新选择。Web 下载需要字体服务器允许 CORS。Google Fonts 的链接可能只包含部分字符，缺少的字符仍会使用配置的 fallback 链。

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

Workflow 根据 Pages 元数据同时设置 Trunk 资源路径和 `GALLERY_BASE_PATH`。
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

- 以 `dev` 为目标分支，每个 PR 聚焦一个完整目的。
- 说明解决的问题、最终行为，以及 API 或兼容性变化。
- 列出执行过的检查与结果；无法执行的检查请说明原因。
- 关联相关 issue，UI 修改附视觉效果材料。
- 更新相关测试、示例与中英文文档。

Fork 分支可通过 `git push -u origin my-change` 推送，随后创建以官方仓库
`dev` 为目标的 PR。通过追加提交回应评审；重写他人正在使用的分支前请先协调。

讨论时保持尊重，提供建设性反馈。贡献遵循仓库的 [MIT 许可证](LICENSE)。
请保留第三方署名，只提交你有权贡献的代码与资源。
