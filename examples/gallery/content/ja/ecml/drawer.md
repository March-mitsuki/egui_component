---
title: drawer
description: ウィンドウの端からスライドして現れるパネル。
---

<x-ecml of="drawer" />

## 使い方

`drawer` は Rust の `drawer` コンポーネントで横からパネルをスライドさせ、閉じるときもアニメーションします。使い方は `dialog` と同じです。`e-model` で開き、閉じる要求はすべて `false` を書き込みます。

`title`、または #`header` と `aria_label` で名前を付けます。子要素はスクロールする本文で、`<template #footer>` は下端に固定されます。

`$close`、`close_on_escape`、`close_on_backdrop`、`close_aria_label`、`backdrop_color`、`frame`.* は `dialog` と同じです。

`side` は `left` か `right`（既定）、`width` はパネルの幅、`animation_duration` はスライドの秒数です（`0.0` でアニメーションなし）。

<x-attrs of="drawer" />
