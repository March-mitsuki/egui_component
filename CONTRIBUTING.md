# Contributing

[English](CONTRIBUTING.md) | [中文](CONTRIBUTING.zh.md)

Contributions to egui_component are welcome: bug fixes, components, documentation,
translations, and reproducible bug reports. Discuss substantial API changes or new
features in an issue before implementation so the scope can be agreed upon.

For ECML changes, also read the [ECML contributor design guide](ECML_DESIGN.md) for feature-specific goals, boundaries, and behavioral contracts. For Markdown changes, read the [Markdown contributor design guide](MARKDOWN_DESIGN.md).

## Branches and merge policy

Changes flow through `feature branch → dev → main`.

- `main` is the stable integration and release base. It requires linear history.
- `dev` is the shared integration branch for testing upcoming changes. Merge
  commits are allowed here; do not apply the linear-history requirement to `dev`.
- Feature, fix, and documentation branches start from `dev` and open PRs against
  `dev`, not `main`. External contributors should use a fork.

Maintainers normally **Squash and merge** feature PRs into `dev`, giving each PR
one commit. Once the accumulated changes have been verified, open a `dev → main`
PR and **Squash and merge** it. Keep `dev` after merging.

After every `dev → main` merge, a maintainer merges `main` back into `dev`:

```sh
git switch dev
git fetch origin
git merge origin/main
git push origin dev
```

Start with a clean working tree and an up-to-date local `dev`. These commands
assume `origin` is the canonical repository. Resolve any conflicts, review the
result, and rerun relevant checks before pushing. If direct pushes to `dev` are
restricted, submit the synchronization through a PR that permits a merge commit.

This synchronization records the new `main` commit in `dev`'s ancestry. Squash
merges create new commits, so file contents alone do not establish that ancestry.
Old commits can still appear in later PR commit lists; review the file diff for
the actual release changes. `main` stays linear even though `dev` has merge
commits. Do not routinely reset or force-push shared `dev`, and do not use
`git merge -s ours` for synchronization: it discards changes from the other side.

Contributors with ongoing branches should merge the updated `dev` into their
branch and resolve conflicts before the next PR update. A maintainer handles
releases and publishing; contributors do not need to run `publish.py`.

## Releasing

Releases are cut from `main`, never from `dev`, so the published commit and the
release tag are the same commit and that commit belongs to `main`:

1. On `dev`, run all the checks in
   [Checks and coding expectations](#checks-and-coding-expectations), the `egcpkg_*`
   package tests included. Then run `uv run publish.py bump <version>` and
   `uv run publish.py check`, finish the changelog entries for the version, and
   commit the result.
2. Open a `dev → main` PR and **Squash and merge** it.
3. Update local `main` and publish from it, following the steps in the docstring
   of `publish.py` (router, then style_macros, then the main crate):

   ```sh
   git switch main
   git pull --ff-only
   ```

4. Tag that same commit and push the tag. This also deploys the gallery (see
   Gallery deployment):

   ```sh
   git tag v0.4.0
   git push origin v0.4.0
   ```

5. Merge `main` back into `dev` as described above.

Do not publish or tag on `dev`: a squash merge gives `main` a new commit, so the
crates.io release (its `.cargo_vcs_info.json` records the commit) and the tag would
point at a commit that is not on `main`.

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
git switch -c my-change upstream/dev
```

Repository collaborators can instead fetch `origin` and create their branch from
`origin/dev`. Use a descriptive branch name, keep commits focused, and avoid
unrelated formatting changes.

Useful locations:

- `src/`: components, styling, fonts, and library APIs.
- `style_macros/`: styling procedural macros.
- `router/`: routing library.
- `examples/gallery/`: native/Web gallery, documentation, and translations,
  including the ECML syntax reference and interactive demos.
- `examples/ecml_*/`: ECML application examples; directories and example names
  start with `ecml_`. Add one only for a complete application scenario (such as
  `ecml_hello_world` or `ecml_todo_app`); single-syntax demos belong in the gallery.
- `tools/ecml/`: ECML editor tooling. See [ECML editor tools](#ecml-editor-tools)
  for the layout and contribution workflow.
- `examples/theme.json`: example light and dark themes.
- `tests/`: integration tests and publishing-tool tests.

Run the native gallery from the repository root:

```sh
cargo run --example gallery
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
cargo test --example gallery
cargo test -p egcpkg_dnd --all-targets
cargo test -p egcpkg_message_scroll --all-targets
```

The `egcpkg_*` packages are not published with the main crate, but they use it the
way an app does. Their example tests drive whole apps, such as the chat returning to
its latest message while a scroll's momentum is still running, and catch main-crate
regressions its own tests miss. `cargo test --workspace` runs only the packages'
library tests, so run the last two commands for their examples too, and always before
a release. These examples and their tests use the CJK font in
`examples/assets/NotoSansCJK-VF.otf.ttc`, so they lay out text as the running apps do;
without the file, they fall back to egui's fonts.

For Web changes, also run `trunk build` and exercise the affected page in a
browser. For UI changes, check light/dark themes, narrow windows, and relevant
interaction states; include screenshots or a short recording in the PR.

Follow surrounding Rust style and existing component/styling conventions. Add
regression tests for behavior fixes and meaningful tests for new logic. Update
examples and documentation when public APIs or behavior change, and explain
compatibility breaks in the PR. Keep English and Chinese documentation aligned.
For gallery strings, update all supported locales and preserve placeholders;
see the [translation guide](examples/gallery/locales/README.md).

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

Each component module exposes `render(ui, ..., style: Style, options: Options)`.
A component with nothing but appearance to configure, such as `card` or
`progress`, takes no `Options` until it gains a behavior setting:

- `Style` holds appearance only: colors, sizes, spacing, fonts, frames,
  alignment, animation timing, and how content is laid out (such as `truncate`
  or `max_rows`). Theme-based constructors (`new_*`) and builders set it.
- `Options` holds everything else: interaction (`disabled`, `read_only`,
  `sense`, `selectable`, `step`, close behavior), state (`indeterminate`,
  `is_invalid`, a loading button, the initial open state, position or scroll
  offset), content text (`placeholder`, `title`, `description`), and semantics
  and accessible names (`aria_label`, `current_kind`).
- `Options` implements `Default` with the previous behavior and has builders, so
  most calls pass `Default::default()`. Strings are borrowed `&'a str`; derive
  `Clone, Copy, Debug` when the fields allow it.
- The main `render` takes `Options`; another public function takes its own
  `<Function>Options`, such as `HeaderOptions` for `render_header`. `Options`
  comes after `style`, and before a trailing content closure.
- A name that a control cannot do without, because it has no visible text, is a
  positional parameter instead, as in `icon_button::render(ui, icon, aria_label,
  style)`.
- Use egui's names where egui has one (`sense`, `selectable`). In ECML, styling
  attributes map to `Style` and the rest to `Options`.

## Upgrading egui and eframe

Update all nine dependency declarations below together when changing the supported
egui release series. Keep the existing feature flags for each target unless the
migration requires changing them.

| Manifest | Declarations to update |
| --- | --- |
| [`Cargo.toml`](Cargo.toml) | `egui` and `egui_extras` in dependencies, plus `eframe` in both native and WASM dev-dependencies |
| [`examples/router/Cargo.toml`](examples/router/Cargo.toml) | `eframe` in both native and WASM dependencies |
| [`examples/gallery/web/Cargo.toml`](examples/gallery/web/Cargo.toml) | `egui_extras` in shared dependencies, plus `eframe` in both native and WASM dependencies |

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
   gallery with `cargo run --example gallery --locked`, and build the browser
   gallery with `trunk build --release --locked`. Exercise both galleries and
   commit the updated lockfile with the manifests.
4. Record the new supported egui series in both changelogs and note that downstream
   applications must align dependencies that exchange egui types, such as
   `egui::Ui` and `egui::Context`.

## Gallery development

Start the gallery using the commands in [Development setup](#development-setup).

Open <http://127.0.0.1:8080>. `trunk build --release` produces a static website in `dist/`.
The Web gallery uses WebGL and starts with default fonts, then asynchronously downloads its CJK fallback from GitHub. A persistent toast shows download progress and offers retry on failure. The native gallery uses the same background download and progress toast.
Native gallery: `cargo run --example gallery`.

The gallery is also the library's homepage: Home, Docs, and Components share a
header and use `egui_component_router` on both platforms. Desktop documentation
pages have a sidebar, scrollable content, and a page outline. Smaller windows
collapse the sidebar into Browse pages and move the outline above the content.
Try `/docs/getting-started`, `/components/button`, or
`/components/button?section=usage`. Unknown paths show an application 404 page.
For production hosting, serve assets normally and fall back to `index.html` for
page requests; Trunk's development SPA fallback is already enabled.

### Font interaction example

Open the Gallery's **Text** page to switch fonts, toggle CJK fallback, remove the primary family, and try an invalid font at runtime.

The same page accepts a direct HTTP(S) font URL and downloads it asynchronously with `ehttp`. It includes Google Fonts Black Ops One as the default URL: paste a font URL and click **Load font**. The Gallery converts WOFF2 to OpenType with `wuff` before calling `replace_family`; these dependencies are confined to the example. TTF/OTF/TTC bytes are passed directly. Failed downloads or invalid fonts preserve the current font, and selecting another font or canceling discards late results. Web downloads require the font server to allow CORS. Google Fonts URLs may contain only a character subset; missing characters still use the configured fallback chain.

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
metadata. A `404.html` copy of the app supports opening or refreshing deep links;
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

- Target `dev` and keep one coherent purpose per PR.
- Explain the problem, resulting behavior, and any API or compatibility changes.
- List checks performed and their results; explain checks you could not run.
- Link related issues and include visual evidence for UI changes.
- Update relevant tests, examples, and both documentation languages.

For a fork, push with `git push -u origin my-change`, then open a PR with the
canonical repository's `dev` as the base. Respond to review with additional
commits; coordinate before rewriting a branch that others use.

Keep discussions respectful and constructive. Contributions are made under the
repository's [MIT license](LICENSE). Preserve third-party attribution and only
include code and assets you have permission to contribute.
