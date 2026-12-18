---
title: progress
description: 显示任务完成了多少的进度条。
---

<x-ecml of="progress" />

## 用法

`progress` 使用 Rust `progress` 组件绘制进度条。`value` 是 `0.0` 到 `1.0` 之间的 `f32`，可以是字面量或 binding；比例由 Rust 计算。不写 `value` 时是不确定进度，会播放动画。

它与 egui 的 `ProgressBar` 一样铺满可用宽度；`width` 限制宽度，`height` 设置粗细。`aria_label` 为读屏器命名，读屏器会把名称和百分比一起读出。

<x-attrs of="progress" />
