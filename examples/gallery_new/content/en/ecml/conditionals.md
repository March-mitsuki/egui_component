---
title: Conditionals
description: Show an element, or one of several, depending on a condition.
---

<x-ecml of="conditionals" />

## Usage

`e-if="name"` draws an element only while a registered `bool` is `true`; `e-else-if` and `e-else` directly follow it as siblings and form a chain that draws at most its first `true` branch. A condition is `true`, `false` or a registered `bool` name, root or `alias.name`, optionally negated with `!`, like `:disabled`; `e-if="false"` switches a branch off while you edit.

Conditions join with `&&` and `||`, where `&&` binds tighter and there are no parentheses: `e-if="editing && !saving || forced"`. Anything more, such as comparisons, belongs in a Rust `bind` getter. `e-else` is the only attribute written without a value. A hidden branch draws nothing and takes no space, and switching branches does not disturb the identity of other elements.

Outside loops a condition sees earlier edits in the same pass; inside loops it sees them on the next pass. `e-if` cannot share an element with `e-for`: nest them, and filter rows in Rust. To show several elements under one condition, wrap them in a template.
