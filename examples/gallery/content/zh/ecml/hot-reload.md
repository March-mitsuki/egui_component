---
title: 模板来源与热更新
description: 模板文本从哪里来，以及修改如何到达正在运行的应用。
---

## 用法

`source` 宏相对调用方 `crate` 的 `Cargo.toml` 解析路径。开启 debug `assertions` 的原生构建读取文件，保存后约每 150 `ms` 检查并重新加载；release 和 WASM 构建在编译期嵌入文本。模板在加载时校验，替换在下一帧边界生效，状态和 handler 保留。

修改 Rust 代码或注册项仍需重新编译。

## Rust 侧

```rust
// Debug native: file + hot reload. Release and WASM: embedded.
let source = ecml::source!("ui/form.ecml");
// Explicit overrides:
let source = ecml::Source::inline("form.ecml", text);
let source = ecml::Source::file("ui/form.ecml"); // native only
// Queue a replacement for the next frame:
view.replace(new_text);
```
