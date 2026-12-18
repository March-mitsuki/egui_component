---
title: Identity and diagnostics
description: Errors point to a file, line and column, and the last valid tree stays on screen.
---

## Usage

load returns an error for an invalid initial template. An invalid replacement keeps the last valid interface and reports the file, line, column and reason through `last_error`, and through a floating window unless it is `disabled`. A valid replacement clears the error.

Explicit ids must be unique within a `View`; controls with ids keep their focus and editing state when moved, while automatic ids may change with structure. Use one `View` per mounted location. Try breaking any demo template to see the error.

## In Rust

```rust
let view = builder
    .error_window(false) // show errors in your own UI
    .load(source)?;
if let Some(error) = view.last_error() {
    // file:line:column: reason; the last valid tree stays visible
}
let focused = view.response("name").is_some_and(|r| r.has_focus());
```
