---
title: 身份与错误诊断
description: 错误会指出文件、行和列，屏幕上保留上一个有效的界面。
---

## 用法

初始模板无效时 `load` 返回错误。无效的替换会保留最后一个有效界面，并通过 `last_error` 报告文件、行、列和原因；除非关闭，还会显示浮动错误窗口。有效替换会清除错误。显式 `id` 在一个 `View` 内必须唯一；带 `id` 的控件移动位置后仍保留焦点和编辑状态，自动 `id` 可能随结构变化。

每个挂载位置使用一个 `View`。可以试着改坏任意一个 demo 模板，查看错误信息。

## Rust 侧

```rust
let view = builder
    .error_window(false) // show errors in your own UI
    .load(source)?;
if let Some(error) = view.last_error() {
    // file:line:column: reason; the last valid tree stays visible
}
let focused = view.response("name").is_some_and(|r| r.has_focus());
```
