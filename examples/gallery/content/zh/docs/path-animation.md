---
title: Path Animation
description: 把线条画出来，让图形互相变形，让物体沿轨道走，让 SVG 的各个部分动起来。
---

`egui_component::vector` 用来画会动的 SVG 路径。它由三块互不依赖的部分组成：`Path` 是一个值，一个数表示进行到哪里，`VectorCanvas` 把它画出来。这个数可以来自时钟或弹簧，也可以来自滑块、下载进度或滚动位置。

<x-demo of="Component::PathAnimation" />

## 画一条路径

从 SVG 的 `d` 读取路径，或者用 `Path::line`、`polyline`、`polygon`、`rect`、`circle`、`ellipse` 创建，也可以用 `Path::build` 一步步画。然后画到 `VectorCanvas` 上，画布有自己的坐标：

```rust
use egui_component::vector::{LineCap, Path, VectorCanvas, VectorStroke};
use std::sync::LazyLock;

static CHECK: LazyLock<Path> = LazyLock::new(|| Path::parse("M20 6 9 17l-5-5").unwrap());

let view_box = Rect::from_min_size(Pos2::ZERO, vec2(24.0, 24.0));
VectorCanvas::new(view_box).size(vec2(48.0, 48.0)).show(ui, |p| {
    p.stroke(&CHECK.trim(0.0..progress), VectorStroke::new(2.0, color).cap(LineCap::Round));
});
```

`trim` 截取路径上两个位置之间的部分，位置从 0 到 1。`0.0..t` 把线画出来，`t..1.0` 把它收走。长度为零的部分什么都不画，连圆头线帽的圆点也没有。

画笔还有 `fill`、`rect_filled`、`with_clip`、`with_transform` 和 `with_opacity`。颜色也可以是渐变 `Gradient`。

## 播放动画

在画布里，`p.clock(run)` 给出这个画布的动画播放了多少秒。`Run::Until(1.2)` 播放一次，`Run::Forever` 循环，`Run::ToMultipleOf(0.96)` 走完当前这一圈再停，`Run::Paused` 暂停。`animation::set_clock(ctx, canvas.response.id, 0.0)` 用来重播，换成别的时间就是跳过去。

不在画布上的动画用 `animation::clock`，id 由你自己给。

一起动的东西共用一个时钟。`Spring::at(time)` 和 `animation::segment(time, 0.2..=0.6, Easing::CubicOut)` 把时间变成 0 到 1 的数，晚开始的东西用晚一些的时间就行：

<x-demo of="Component::PathAnimation" example="drawing" />

播放弹簧时，让时钟走到 `Run::Until(spring.settle_time())`。之后只要没有变化，就不再重绘。

## 跟随一个值

已经有值的时候不需要时钟。这里的值是卡片被拖动的距离。`animation::keyframes` 在任意多个节点之间混合数字、颜色、点和矩形：

<x-demo of="Component::PathAnimation" example="drag" />

## 绕圈

在闭合路径上，范围可以越过终点，从起点无缝接着走：

<x-demo of="Component::PathAnimation" example="looping" />

## 把一个图形变成另一个

用两条路径创建一次 `Morph` 并保存下来，`at(t)` 就是中间的形状。两条路径不需要有任何共同点。尖角保持锐利，多出来的轮廓和孔从一个点长出来：

<x-demo of="Component::PathAnimation" example="morph" />

想中途换目标，就从这一帧的形状开始创建新的：`Morph::new(&morph.at(t), &next)`。下面的例子每走完一圈就换一个新的星形，不需要回调：

<x-demo of="Component::PathAnimation" example="stars" />

## 沿路径移动

`point_at` 给出路径上某处的位置和前进方向。`show` 返回 `to_screen`，可以把任何 egui 控件放到图中某个东西所在的地方：

<x-demo of="Component::PathAnimation" example="track" />

egui 不能旋转控件，所以需要转向的东西要画在画布上。

## 使用 SVG 文件

`VectorImage::parse` 把整个文件读成各个部分，每个部分带有自己的路径、填充和描边。`part("check")` 按 `id` 查找。嵌入程序的图标也可以用：`VectorImage::try_from(lucide::SAILBOAT)`。

<x-demo of="Component::PathAnimation" example="lettering" />

`currentColor` 会变成白色，这样 `.tint(color)` 就能给它上色。如果文件里有路径以外的东西，比如图片、蒙版或滤镜，会返回错误，而不是画错。文字会被略过，请先把它转成路径。

## 组合起来

三个加载图标。点击可以停止：它会走完当前这一圈，再回到静止状态。每个图标先用 `Run::Paused` 读时钟，看这一圈有没有走完，再决定怎么走。

<x-demo of="Component::PathAnimation" example="loading" />

## 开销

egui 自带的画笔只能填充凸图形，也只能裁剪成矩形，所以画布在 CPU 上画成纹理，并且只在内容变化时重画。在视口外它什么都不画，`Run::Forever` 的 `p.clock` 也不会请求新的一帧，应用可以休息，而时间照常往前走。`animation::clock` 不知道自己用在哪里：当 `ui.is_rect_visible(rect)` 为 false 时，请给它传 `Run::Paused`。图标和插图的开销很小。如果内容占满窗口并且一直在动，请用 egui 自带的画笔。
