# ECML 编辑器工具

[English](README.md) | [中文](README.zh.md)

Zed 扩展为 `.ecml` 文件提供语法高亮，覆盖元素、属性、注释、导入、props、slot、
指令、事件处理器、绑定和插值。

目录设计和贡献规则见[贡献指南](../../CONTRIBUTING.zh.md#ecml-编辑器工具)。

## 在本地试用 Zed 扩展

在仓库根目录运行以下命令。

```sh
uv run python tools/ecml/prepare-zed-dev.py
```

在 Zed 命令面板运行 `zed: install dev extension`，选择脚本打印的目录，再打开一个
`.ecml` 文件，比如 [Gallery 样式示例](../../examples/gallery/src/ecml_demos/templates/styling.ecml)。
Zed 使用 WASI SDK 编译解析器，首次安装时可能会下载 SDK。

脚本会把扩展和生成的解析器的本地 Git 快照放到仓库下的 `tmp/ecml-zed-*/` 目录。
使用开发版扩展期间请保留该目录。
要试用新版，重新运行脚本并安装新生成的目录。

## 更新语法定义

ECML 的语法见 [Rust 解析器](../../src/ecml/parser.rs)和 [ECML 设计指南](../../ECML_DESIGN.zh.md)。
编辑器的语法规则能从未写完的标记中恢复。Rust 运行时在加载模板时校验 ECML 语义。

修改 `grammar.js` 后，使用 Node.js 和 Tree-sitter CLI 0.25.x 重新生成仓库中的解析器并运行测试用例。
依赖和安装命令见[贡献指南](../../CONTRIBUTING.zh.md#编辑器工具依赖)。

```sh
cd tools/ecml/tree-sitter-ecml
tree-sitter generate --abi 14
tree-sitter test
```

语法节点名称或高亮规则变化时，更新 `zed/languages/ecml/highlights.scm`。

## 发布 Zed 扩展

`zed/extension.toml` 中的扩展版本独立于 Rust crate 版本。推送生成的解析器后，将
`grammars.ecml.rev` 中的 `unpublished` 替换为包含语法定义和生成文件的完整 Git 提交 SHA。
发布前用 Zed 验证该提交。Zed 扩展注册表可使用本仓库的 `tools/ecml/zed` 作为扩展路径。
