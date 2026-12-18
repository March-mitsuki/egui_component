---
title: separator
description: 内容のグループを区切る細い線。
---

<x-ecml of="separator" />

## 使い方

`separator` は Rust の `separator` コンポーネントで親の主軸に沿って線を引きます。`top_down` のレイアウトでは横線、横方向の行では縦線になります。`ratio` は `0.0` から `1.0`（既定 `1.0`）の `f32` で、利用できる長さに対する割合で線の長さを決めます。

`separator` は子要素を持てません。

<x-attrs of="separator" />
