# Contributing

[English](CONTRIBUTING.md) | [中文](CONTRIBUTING.zh.md)

Contributions to egui_component are welcome: bug fixes, components, documentation,
translations, and reproducible bug reports. Discuss substantial API changes or new
features in an issue before implementation so the scope can be agreed upon.

For ECML changes, also read the [ECML contributor design guide](ECML_DESIGN.md) for feature-specific goals, boundaries, and behavioral contracts. For Markdown changes, read the [Markdown contributor design guide](MARKDOWN_DESIGN.md).

## Branches and merge policy

The project uses GitHub Flow: all work happens on short-lived branches made from
`main`, and every change reaches `main` through a pull request.

- `main` is the only long-lived branch. It is the development line and the
  release base, and it requires linear history.
- Feature, fix, and documentation branches start from the latest `main` and open
  PRs against `main`. External contributors should use a fork.
- Maintainers **Squash and merge** PRs into `main`, giving each PR one commit.
  Delete the branch after it is merged.

Contributors with ongoing branches should bring in the latest `main` (merge or
rebase their own branch) and resolve conflicts before the next PR update. A
maintainer handles releases and publishing; contributors do not need to run
`publish.py`.

## Releasing

Releases are cut from `main` by tagging a commit on `main`, so the published
commit and the release tag are the same commit:

1. On a release branch made from the latest `main`, run all the checks in
   [Checks and coding expectations](#checks-and-coding-expectations), the `egcpkg_*`
   package tests included. Then run `uv run publish.py bump <version>` and
   `uv run publish.py check`, finish the changelog entries for the version, and
   commit the result.
2. Open a PR for the version bump against `main` and **Squash and merge** it.
3. Update local `main` and publish from it, following the steps in the docstring
   of `publish.py` (router, style_macros, the main crate, then the `egcpkg_*` packages):

   ```sh
   git switch main
   git pull --ff-only
   ```

4. Tag that same commit and push the tag. This also deploys the gallery (see
   Gallery deployment):

   ```sh
   git tag v0.8.0
   git push origin v0.8.0
   ```

The `egcpkg_*` packages always have the main crate's version, and are released with it
even when nothing in them changed, so the version alone tells which `egui_component`
and egui a package is for. `publish.py bump` sets it. Their changes are recorded in the
`CHANGELOG.md` in their own folder, not in the main one.

Do not publish or tag from the release branch: the squash merge gives `main` a
new commit, so the crates.io release (its `.cargo_vcs_info.json` records the
commit) and the tag would point at a commit that is not on `main`.

## Development setup

Install a current stable Rust toolchain with Cargo (edition 2024 support is
required). Install the native platform libraries needed by egui/eframe when your
OS requires them.

For a fork, clone your fork and add the canonical repository as `upstream`:

```sh
git clone https://github.com/YOUR_USERNAME/egui_component.git
cd egui_component
git remote add upstream https://github.com/March-mitsuki/egui_component.git
git fetch upstream
git switch -c my-change upstream/main
```

Repository collaborators can instead fetch `origin` and create their branch from
`origin/main`. Use a descriptive branch name, keep commits focused, and avoid
unrelated formatting changes.

Useful locations:

- `src/`: components, styling, fonts, and library APIs.
- `style_macros/`: styling procedural macros.
- `router/`: routing library.
- `examples/gallery/`: native/Web gallery and documentation site. Pages are
  Markdown with live demos in `content/{en,zh,ja}/`, including the ECML syntax
  reference; interface strings are in `locales/`.
- `examples/ecml_*/`: ECML application examples; directories and example names
  start with `ecml_`. Add one only for a complete application scenario (such as
  `ecml_hello_world` or `ecml_todo_app`); single-syntax demos belong in the gallery.
- `tools/ecml/`: ECML editor tooling. See [ECML editor tools](#ecml-editor-tools)
  for the layout and contribution workflow.
- `examples/theme.json`: example light and dark themes.
- `tests/`: integration tests and publishing-tool tests.

Run the native gallery from the repository root:

```sh
cargo run -p egui-component-gallery
```

For the browser gallery:

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
trunk serve
```

Open <http://127.0.0.1:8080>. See [Gallery development](#gallery-development) below for runtime behavior.

## Checks and coding expectations

Run checks appropriate to the change from the repository root:

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --all-features
cargo test --workspace --all-features
cargo test -p egui-component-gallery
cargo test -p egcpkg_dnd --all-targets
cargo test -p egcpkg_grid_layout --all-targets
cargo test -p egcpkg_message_scroll --all-targets
```

The `egcpkg_*` packages use the main crate the way an app does. Their example tests drive whole apps, such as the chat returning to
its latest message while a scroll's momentum is still running, and catch main-crate
regressions its own tests miss. `cargo test --workspace` runs only the packages'
library tests, so run the last three commands for their examples too, and always before
a release. These examples and their tests use the CJK font in
`examples/assets/NotoSansCJK-VF.otf.ttc`, so they lay out text as the running apps do;
without the file, they fall back to egui's fonts.

CI (`.github/workflows/ci.yml`) runs the `check` and `test` commands above on Linux for
every pull request. It does not check formatting or the Web build, so run those yourself.

For Web changes, also run `trunk build` and exercise the affected page in a
browser. For UI changes, check light/dark themes, narrow windows, and relevant
interaction states; include screenshots or a short recording in the PR.

Name new things with underscores, not hyphens, wherever both work: packages, binaries,
examples, features, files and folders. The gallery's pages are an exception, as in
`icon-button.md`: the file name is the page's URL. Leave existing names with hyphens as
they are.

Follow surrounding Rust style and existing component/styling conventions. Add
regression tests for behavior fixes and meaningful tests for new logic. Update
examples and documentation when public APIs or behavior change, and explain
compatibility breaks in the PR. Keep English and Chinese documentation aligned.
For gallery text, update all three languages: pages in
`examples/gallery/content/{en,zh,ja}/`, interface strings in
`examples/gallery/locales/*.json`, and reference descriptions in
`examples/gallery/reference/*.txt`. Preserve placeholders.

For changes to Python publishing tools, use Python 3.14+ and
[uv](https://docs.astral.sh/uv/), then run:

```sh
uv sync
uv run python -m unittest discover -s tests -p 'test_*.py'
```

Commit generated Lucide assets and their Rust index together when updating icons;
see [Lucide icon maintenance](#lucide-icon-maintenance) below.

## ECML editor tools

Keep shared tooling and editor extensions under `tools/ecml/`.

- `tree-sitter-ecml/` owns the editing grammar (`grammar.js`), its generated
  parser, and its Tree-sitter test corpus.
- `zed/` owns the Zed extension manifest, the `.ecml` file association, and the
  `highlights.scm` queries that map syntax nodes to Zed theme categories.
- Put a future VS Code extension and its TextMate grammar in `vscode/`. Put a
  language server shared by editors in `lsp/` when one is added.

### Editor tooling dependencies

To regenerate and test the grammar, install Node.js (`node` on `PATH`), a C
compiler such as Clang or GCC for the native parser tests, and Tree-sitter CLI
0.25.x. The checked-in parser was generated with CLI 0.25.6. Install that
version with the Cargo toolchain from the development setup above.

```sh
cargo install tree-sitter-cli --version 0.25.6 --locked
tree-sitter --version
```

See the [Tree-sitter installation guide](https://tree-sitter.github.io/tree-sitter/creating-parsers/1-getting-started.html)
for other installation methods.

To try the extension with the checked-in parser, use Git, Zed, and
[uv](https://docs.astral.sh/uv/) with the repository's Python 3.14 environment.
The helper runs through `uv`, and Zed handles compilation with the WASI SDK.
This workflow needs neither Node.js nor the Tree-sitter CLI. See the
[local installation steps](tools/ecml/README.md#try-the-zed-extension-locally).

### Grammar and highlighting changes

Use the [Rust parser](src/ecml/parser.rs) and the [ECML design guide](ECML_DESIGN.md)
as the reference for ECML syntax. The editing grammar should recover from unfinished
tags, quoted attributes, and interpolation so later code can still be highlighted.
The Rust runtime is responsible for validating templates and their semantics.

1. When ECML syntax changes, update the runtime parser, editor grammar and queries,
   and affected examples in the same PR as applicable. Explain any compatibility
   break in the PR.
2. Edit `grammar.js` for parser changes and commit the regenerated `src/` files
   with it. Run `tree-sitter test` and add a corpus case when changing parsing or
   recovery behavior that the existing cases do not cover.
3. For grammar or highlight changes, try the dev extension in Zed on a relevant
   `.ecml` example. For recovery changes, check that the elements following the
   unfinished syntax still highlight correctly. See the [local setup and regeneration commands](tools/ecml/README.md).

The Zed extension has its own version in `extension.toml`. Maintainers can ship
highlighting fixes independently of the Rust crate. For an extension release, pin
`grammars.ecml.rev` to the full Git SHA of the published grammar, verify that revision
in Zed, and record which ECML syntax the release supports. If the release drops
support for an older form, include the migration in the release notes.

## Component API conventions

Components follow egui's own widgets, so one way of writing each thing:

- A component is a builder: `X::new(..)` takes what it cannot do without, and
  methods set the rest. A component that draws one thing implements
  `egui::Widget` and is added with `ui.add`, returning a plain `egui::Response`.
  One that holds other content follows `Frame` or `ComboBox` and ends with
  `.show(ui, |ui| ..)`; a window, dialog or drawer follows `egui::Window` and
  shows on the context.
- A value the component edits is a `&mut` taken by `new`, as `Checkbox::new(&mut
  checked, text)` or `TextEdit::singleline(&mut text)`. Text parameters take
  `impl Into<String>` and icons `impl Into<ImageSource>`.
- The look is one plain-data struct, `XStyle`, with public fields named as egui
  names them: `fill`, `hover_fill`, `text_color`, `stroke`, `corner_radius`,
  `inner_margin` (an `egui::Margin`) for the space inside an edge, `min_height`,
  and `icon_spacing` or `item_spacing` for the space between parts, where the web
  would say padding and gap. `XStyle::builder()` takes what picks a look, such as
  `.variant(..)`, `.size(..)` and `.color(..)`, each with a default, and
  `.build(ui)` resolves it against the theme in the context, light or dark as
  `ui`'s visuals are; there is no other constructor. A style is passed whole with
  `.style(style)`; the builder has no flat copies of its fields, apart from
  `.font_family("Inter")` on every component with text, and there are no
  per-variant constructors. A component's text font is one field, `font: Font`
  (family, size, weight); its colors stay in the palette, which changes them by
  state. Styles and builders are `Clone` and `Debug`, not `Copy`, so a later field
  may hold a string or a `Vec` without a breaking change; small value types such as
  palettes stay `Copy`.
- Everything else is a builder method: content text (`hint_text`, `title`),
  state (`loading(bool)`, `invalid(bool)`, `indeterminate(bool)`), interaction
  (`sense`, `selectable`, `step`, close behavior) and accessible names
  (`aria_label`). Disabled is egui's `ui.add_enabled`, with no option of its own.
  A name a control cannot do without, because it shows no text, is an argument of
  `new`, as in `IconButton::new(icon, aria_label)`.
- Use egui's names where egui has one (`id_salt`, `sense`, `selectable`). A
  component reads the theme with `crate::theme::with_current`; nothing takes a
  `&Theme`. In ECML, styling attributes are the paths of the `XStyle` fields, such
  as `palette.fill` or `metrics.min_height` on a button, and the rest are the builder
  methods.

## Upgrading egui and eframe

Update all nine dependency declarations below together when changing the supported
egui release series. Keep the existing feature flags for each target unless the
migration requires changing them.

| Manifest | Declarations to update |
| --- | --- |
| [`Cargo.toml`](Cargo.toml) | `egui` and `egui_extras` in dependencies, plus `eframe` in both native and WASM dev-dependencies |
| [`examples/router/Cargo.toml`](examples/router/Cargo.toml) | `eframe` in both native and WASM dependencies |
| [`examples/gallery/Cargo.toml`](examples/gallery/Cargo.toml) | `egui_extras` in shared dependencies, plus `eframe` in both native and WASM dependencies |

Scan all manifests for these declarations, including any added since this list
was written.

```sh
rg -n '^\s*(egui|egui_extras|eframe)\s*=' -g Cargo.toml
```

1. Check the upstream release notes for API changes and the minimum Rust version.
   Update toolchain settings if the new release requires it.
2. Run `cargo check --workspace --all-targets --all-features` to resolve the
   dependencies and refresh the root `Cargo.lock`. Check
   `cargo tree --workspace --target all -d --locked` for multiple egui release
   series. Review third-party dependencies that still pull in the old series,
   especially those that exchange egui types with this library.
3. Run the [workspace checks](#checks-and-coding-expectations), launch the native
   gallery with `cargo run -p egui-component-gallery --locked`, and build the browser
   gallery with `trunk build --release --locked`. Exercise both galleries and
   commit the updated lockfile with the manifests.
4. Record the new supported egui series in both changelogs and note that downstream
   applications must align dependencies that exchange egui types, such as
   `egui::Ui` and `egui::Context`.

## Gallery development

Start the gallery using the commands in [Development setup](#development-setup).

Open <http://127.0.0.1:8080>. `trunk build --release` produces a static website in `dist/`.
The gallery starts with egui's fonts and switches to Noto Sans CJK in the background:
the native build reads it from this repository, and the Web build downloads it from
GitHub. A toast shows download progress and offers retry on failure.

The gallery is also the library's homepage: Home, Docs, Components, ECML,
Packages and the Theme Generator share a header and use `egui_component_router` on both platforms.
Routes are paths with the language first, such as `/en/docs/introduction` or
`/zh/components/button`; unknown paths show an application 404 page. For production
hosting, serve assets normally and fall back to `index.html` for page requests;
Trunk's development SPA fallback is already enabled.

Pages are Markdown files under `examples/gallery/content/{en,zh,ja}/`, with live
demos and ECML embedded through `<x-...>` tags. `<x-api>` and `<x-attrs>` write
out reference tables from the code, with descriptions from
`examples/gallery/reference/*.txt`. The `export-md` binary writes each page as plain
Markdown, with an `llms.txt` that lists them, next to a built site.

### Measuring performance

The `profiling` feature adds a window that shows where each frame's time goes, and
prints the same report to the console: every five seconds while the app draws, when it
comes to rest, and at once when a frame stalls. Measure release builds; a debug build
is many times slower, and the window says which one it is.

```sh
cargo run --release -p egui-component-gallery --features profiling
trunk serve --release --features profiling
```

- **Interval** is the time from one frame to the next, **CPU** the work in between. A
  long interval with little CPU time points to the GPU or the display, whose time is not
  measured. Time at rest does not count as slow.
- **Late frames** took over 1.5 times what the display gives a frame. That time is taken
  from the median interval, and is never more than at 60 Hz.
- **Own** time leaves out the marked parts inside. The window's own time is a stage of its
  own, and what measuring costs is estimated under "Load".
- **Record 10 s** collects one report over ten seconds to copy, such as for an issue.
- A browser's clock has steps of about 0.1 ms, so there compare averages, not single
  frames.

Mark a new part of the library that can take long with `profiling::function_scope!()`.
The marks reach the window through `tracing`. `profiling` has room for one backend at a
time, so another tool has to listen to `tracing` as well. The window is in
`examples/gallery/src/performance/`.

## Lucide icon maintenance

Maintainers can run `python3 scripts/update_lucide_icons.py` to reproduce the pinned
revision, or add `--ref main` (or a tag/commit) to update. Commit the generated
`src/icon/lucide.rs` and `assets/lucide/` together. The upstream revision is recorded
in `assets/lucide/source.json`; Lucide's ISC and Feather's MIT notices are retained
in [assets/lucide/LICENSE](assets/lucide/LICENSE).

## Gallery deployment

1. In the repository's **Settings → Pages → Build and deployment**, set **Source**
   to **GitHub Actions**.
2. Merge `.github/workflows/gallery-pages.yml` and the gallery routing changes into
   `main`. Create and push a tag on a commit belonging to `main` to deploy that
   tagged version. Branch pushes and manual runs do not trigger deployment.
   The workflow refuses tags whose commits are not contained in `main`.
3. Open the URL shown by the `github-pages` deployment. For this repository it is
   <https://march-mitsuki.github.io/egui_component/>.

For example, after updating local `main`:

```sh
git switch main
git pull --ff-only
git tag v0.2.0
git push origin v0.2.0
```

If `github-pages` has environment deployment rules, allow tags under **Settings →
Environments → github-pages → Deployment branches and tags** as well.

The workflow sets both Trunk's asset URL and `GALLERY_BASE_PATH` from Pages
metadata, then runs `export-md` to put each page's Markdown and `llms.txt` in the
site. A `404.html` copy of the app supports opening or refreshing deep links;
GitHub Pages still returns HTTP 404 for these fallback requests. No crates.io
release is needed for gallery deployments. Do not commit generated `dist/` files.

To build the same project-site paths locally:

```sh
GALLERY_BASE_PATH=/egui_component/ trunk build --release --locked --public-url /egui_component/
```

## Issues and pull requests

Search existing issues and PRs first. A bug report should include the crate
version or commit, OS and Rust version, native/Web target, reproduction steps or
a minimal example, and expected versus actual behavior. Include relevant logs
without credentials or private data. Feature requests should describe the use
case and proposed behavior.

Before opening a PR:

- Target `main` and keep one coherent purpose per PR.
- Explain the problem, resulting behavior, and any API or compatibility changes.
- List checks performed and their results; explain checks you could not run.
- Link related issues and include visual evidence for UI changes.
- Update relevant tests, examples, and both documentation languages.

For a fork, push with `git push -u origin my-change`, then open a PR with the
canonical repository's `main` as the base. Respond to review with additional
commits; coordinate before rewriting a branch that others use.

Keep discussions respectful and constructive. Contributions are made under the
repository's [MIT license](LICENSE). Preserve third-party attribution and only
include code and assets you have permission to contribute.
