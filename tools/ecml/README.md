# ECML editor tools

[English](README.md) | [中文](README.zh.md)

The Zed extension adds syntax highlighting for `.ecml` files. It covers elements,
attributes, comments, imports, props, slots, directives, event handlers, bindings,
and interpolation.

See the [contributor guide](../../CONTRIBUTING.md#ecml-editor-tools) for the
directory layout and contribution rules.

## Try the Zed extension locally

From the repository root, run:

```sh
uv run python tools/ecml/prepare-zed-dev.py
```

In Zed, run `zed: install dev extension` from the command palette and select the
directory printed by the script. Open an `.ecml` file, such as
[the Gallery styling example](../../examples/gallery/src/ecml_demos/templates/styling.ecml).
Zed uses the WASI SDK to compile the parser and may download it on first install.

The script stages the extension and a local Git snapshot of the generated parser
under `tmp/ecml-zed-*/` in the repository. Keep that directory while using the dev
extension. To try a new version, run the script again and install the new directory.

## Update the grammar

The [Rust parser](../../src/ecml/parser.rs) and
[ECML design guide](../../ECML_DESIGN.md) describe the language. The editing
grammar recovers from unfinished markup. The Rust runtime validates ECML
semantics when it loads a template.

When `grammar.js` changes, use Node.js and Tree-sitter CLI 0.25.x to regenerate
the checked-in parser and run the corpus. See the
[dependency and installation instructions](../../CONTRIBUTING.md#editor-tooling-dependencies).

```sh
cd tools/ecml/tree-sitter-ecml
tree-sitter generate --abi 14
tree-sitter test
```

Update the Zed queries in `zed/languages/ecml/highlights.scm` when syntax node
names or highlighting change.

## Publish the Zed extension

The extension version in `zed/extension.toml` is independent of the Rust crate
version. After pushing the generated grammar, replace the `unpublished` value of
`grammars.ecml.rev` with the full commit SHA that contains the grammar and
its generated sources. Test that pinned revision before publishing. Zed's
registry can use `tools/ecml/zed` as the extension path in this repository.
