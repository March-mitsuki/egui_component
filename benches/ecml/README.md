# ECML performance

## Reproduce the measurements

Run from the repository root.

```sh
cargo bench --locked --features ecml --bench ecml
cargo bench --locked --features ecml-bench --bench ecml -- --alloc-todo
cargo bench --locked --features ecml-bench --bench ecml -- --load-stages
```

The first command runs the Base, Hello World, Todo, Todo in a scroll area, and
Interaction groups; `-- --scrolled` runs only the scroll area group. It
reports medians and the middle 50% of samples. Frame timings sum CPU time inside
the egui UI callback across all passes of a frame. Host input delivery,
tessellation, GPU work, and window submission are outside the timed region.
Use the plain `ecml` feature for CPU timings so the counting allocator is absent.

For stack sampling, run one mode at a time and attach a sampler to the printed
PID after warmup. The modes are `rust`, `scoped`, and `ecml`. For example, on
macOS, run the benchmark in one terminal and `sample` in another with the
benchmark PID, a five-second duration, and a one-millisecond sampling interval.

```sh
cargo bench --locked --features ecml --bench ecml -- --profile-todo ecml 1000 30
```

## Baseline

The following results were measured on arm64 macOS with the optimized Cargo
benchmark profile on 2026-12-03.

### Drawing and interaction

Hello World took **15.95 µs/frame in Rust** and **24.74 µs/frame in ECML**, a
difference of **8.79 µs**. Typing one character, toggling a switch, and clicking
Submit added about **2 µs** each on the frame handling the event.

The Todo benchmark draws every row. All three modes draw the same checkbox,
title, and delete button per row. Both Rust variants use stable row IDs. The
scope control adds the root, loop, and per-control scopes to match the ECML
structure.

| Rows | Rust | Rust + scopes | ECML | Added scopes in Rust | ECML minus Rust + scopes |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 100 | 270 µs | 355 µs | 418 µs | **85 µs** | **63 µs** |
| 1,000 | 2.75 ms | 3.61 ms | 4.32 ms | **0.86 ms** | **0.71 ms** |

The added scopes account for about **55–57% of the ECML–Rust gap** in this
workload. They are egui child `Ui`s created by the ECML renderer to provide
stable identity and layout behavior. This control estimates the cost of the
equivalent scopes in Rust and gives a starting point for experiments in ECML.

Stack samples estimate that `e-for` work outside the call that draws each row
costs about **14 µs at 100 rows** and **0.17 ms at 1,000 rows**. This includes
duplicate-key checks, row identity, and row scope bookkeeping. The separate
allocation run found about **9 additional allocation or reallocation calls per
row** over the Rust scope control. This counts allocation traffic in the UI
callback rather than retained memory. The remaining CPU difference still covers
several operations, including node dispatch, expression evaluation, string
construction, and response tracking. Their individual costs have yet to be
isolated.

### Long lists in a scroll area

Measured on 2026-12-06 on the same machine. The Todo rows sit in this crate's
`scroll_area`, 640 × 600 points, with about 20 rows in view and the view at
rest. "Virtual" puts the rows in `virtual_list` (Rust) or `<virtual_list>`
(ECML), which draw only the rows near the view.

| Rows | Rust | Rust virtual | ECML | ECML virtual |
| ---: | ---: | ---: | ---: | ---: |
| 1,000 | 2.58 ms | **78 µs** | 4.14 ms | **164 µs** |
| 10,000 | 30.4 ms | **204 µs** | 49.9 ms | **718 µs** |

Virtual lists still grow slowly with the
row count because rows out of view are still visited: the list hashes each
row's key and looks up its measured height, and in ECML the `e-for` also
evaluates the loop and checks keys for duplicates. Building a row's full key
only when the row is drawn brought ECML virtual at 10,000 rows from 1.25 ms to
0.72 ms.

### Initial template loading

| Phase | Hello World | Full Todo example, with three imports |
| --- | ---: | ---: |
| Prepare source | 0.22 µs | 0.39 µs |
| Parse and resolve imports | 12.74 µs | 45.90 µs |
| Build the binding registry | 0.64 µs | 2.79 µs |
| Validate and build the node tree | **61.45 µs** | **181.59 µs** |
| Mount and clean up | 2.26 µs | 7.51 µs |
| **Total `.load()`** | **77.31 µs** | **238.14 µs** |

The load benchmark uses in-memory sources and measures the phases inside
`.load()`. Template parsing and compilation happen on load or replacement.
The default Release and WASM source embeds template text, and Gallery's editable
demos explicitly call `View::replace()` after an edit. Build-time compilation
to the current node tree would move eligible loading work earlier. Rendering
that tree would still incur the per-pass scope and traversal work.

## Optimization order

1. **Reduce string allocations and unused bookkeeping.** Borrow static text
   from the template, reuse owned strings returned by single bindings, and
   append multipart text into one buffer. Clone responses only when storing
   them. Store previous-pass rectangles and focus data for the nodes referenced
   by `$contains_pointer` and `$contains_focus`, while preserving
   `View::response()`. Use Base and Todo to measure the change in time and
   allocation traffic. [Text evaluation](../../src/ecml/runtime/eval.rs) ·
   [Node rendering](../../src/ecml/runtime/render.rs)
2. **Measure a merged layout scope.** Start with one Todo row and test whether
   the child `Ui` that lays out the row can also carry the stable node scope.
   Check focus and editing after reordering, hidden nodes that retain their
   space, wrapping and pass counts, and response rectangles before extending
   the change to other nodes. Compare the 100- and 1,000-row results.
   [Layout rendering](../../src/ecml/runtime/render.rs)
3. **Reduce per-row allocations.** Use a single insertion to detect duplicate
   keys, then measure changes that avoid copying the enclosing row frames and
   defer owned key data where possible. Preserve duplicate handling, nested
   row identity, model writes, and queued handlers. Rows a `<virtual_list>`
   skips already build no key; the remaining per-row cost there is the
   duplicate-key set and the list's row iteration.
   [List registration](../../src/ecml/runtime/builder.rs) ·
   [Loop rendering](../../src/ecml/runtime/render.rs)
4. **Evaluate build-time compilation separately for load latency.** Use the
   load phases to measure the benefit of moving parsing and validation earlier.
   If Gallery latency is the target, measure from `replace()` to the new view's
   first rendered pass in WASM Release.
   [Load benchmark](load.rs) ·
   [Gallery template editor](../../examples/gallery/src/ecml_demos/mod.rs)

Measure each change independently against the same workloads. For long lists in
an application, use `<virtual_list>` and compare with the scroll area group
rather than the all-rows Todo baseline.
