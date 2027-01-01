---
title: Toast
description: 浮在应用上方、自动消失的简短通知，任何拿到 context 的代码都能发出。
---

Toast 用来告诉用户发生了什么，而不打断他们：保存成功了、文件上传失败了。Toast 存在 `egui::Context` 里，所以任何拿到 context 的代码都能发出一条，包括持有 context 克隆的后台任务。

<x-demo of="Component::Toast" />

## 绘制 toast

每帧在面板之后调用一次 `toast::draw`，让 toast 浮在它们上面：

```rust
use egui_component::toast;

fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    // ...面板和组件
    toast::draw(ui.ctx());
}
```

## 发出一条 toast

`Toast::new` 接收类型（`Info`、`Success`、`Warning` 或 `Error`，决定图标）和消息。`show` 把它排进队列并返回它的 id：

```rust
use egui_component::toast::{Toast, ToastKind};

Toast::new(ToastKind::Success, "Changes saved").show(ui.ctx());
```

## 停留多久

Toast 默认停留 3 秒；指针停在上面或它持有焦点时计时暂停。`.duration(None)` 让它一直留着，直到你用 `toast::dismiss` 移除：

```rust
use std::time::Duration;

let id = Toast::new(ToastKind::Info, "Uploading…").duration(None).show(ui.ctx());
// 之后上传结束时：
toast::dismiss(ui.ctx(), id);
```

## 自定义内容

`.content` 用任意 UI 代替消息，比如一个进度条。读屏器读出的仍然是消息，所以请给一条能说明这条 toast 的消息：

```rust
Toast::new(ToastKind::Info, "Upload progress")
    .content(move |ui| {
        ui.add(Progress::new(Some(0.4)));
    })
    .show(ui.ctx());
```

Toast 只在移动时和到期时重绘。自定义内容里的东西变了，比如下载进度，请像其他 egui 界面一样调用 `ctx.request_repaint()`。

## 位置

Toast 默认在右下角堆叠。`toast::set_position` 为整个 context 改变位置：

```rust
toast::set_position(ui.ctx(), ToastPosition::TopCenter);
```

<x-api of="toast" />
