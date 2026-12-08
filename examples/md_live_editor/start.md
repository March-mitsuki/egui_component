---
title: Live editor
---

# Edit me

Type on the left; the preview on the right follows. The document is parsed
again only when the text changes, and drawn every frame.

- **Strong**, *emphasis* and `code`
- [ ] a task to tick off later
- [A link](https://github.com/March-mitsuki/egui_component)

> [!NOTE]
> The label above the preview is the front matter's `title`.

## Break it

Mistakes do not clear the preview: it keeps the last document that parsed, and
the error shows its line. Try one of these:

- remove the colon from `title: Live editor` in the front matter;
- add a code block that includes a file, `` ```rust file=main.rs ``, which this
  editor has no `ParseOptions::include` for.
