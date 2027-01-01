---
title: Path Animation
description: 線を描き進め、図形を変形させ、物をコースに沿って動かし、SVG の各部分を動かします。
---

`egui_component::vector` は動く SVG パスを描きます。互いに依存しない 3 つの部分からできています。`Path` は値、どこまで進んだかは 1 つの数、そして `VectorCanvas` がそれを描きます。この数はクロックやスプリングからでも、スライダー、ダウンロードの進み具合、スクロール位置からでも渡せます。

<x-demo of="Component::PathAnimation" />

## パスを描く

SVG の `d` からパスを読み込むか、`Path::line`、`polyline`、`polygon`、`rect`、`circle`、`ellipse` で作ります。`Path::build` で一手ずつ描くこともできます。それを、独自の座標を持つ `VectorCanvas` に描きます。

```rust
use egui_component::vector::{LineCap, Path, VectorCanvas, VectorStroke};
use std::sync::LazyLock;

static CHECK: LazyLock<Path> = LazyLock::new(|| Path::parse("M20 6 9 17l-5-5").unwrap());

let view_box = Rect::from_min_size(Pos2::ZERO, vec2(24.0, 24.0));
VectorCanvas::new(view_box).size(vec2(48.0, 48.0)).show(ui, |p| {
    p.stroke(&CHECK.trim(0.0..progress), VectorStroke::new(2.0, color).cap(LineCap::Round));
});
```

`trim` はパス上の 2 つの位置の間を切り取ります。位置は 0 から 1 です。`0.0..t` は線を描き進め、`t..1.0` は消していきます。長さゼロの部分は何も描かず、丸い線端の点も残りません。

ペインターには `fill`、`rect_filled`、`with_clip`、`with_transform`、`with_opacity` もあります。色には `Gradient` も使えます。

## アニメーションを再生する

キャンバスの中では、`p.clock(run)` がそのアニメーションを再生した秒数を返します。`Run::Until(1.2)` は 1 回再生し、`Run::Forever` は繰り返し、`Run::ToMultipleOf(0.96)` は今の 1 周を終えてから止まり、`Run::Paused` は一時停止します。`animation::set_clock(ctx, canvas.response.id, 0.0)` で最初から再生し、ほかの時刻を渡せばそこへ移ります。

キャンバスの外のものには、自分で決めた id を渡す `animation::clock` を使います。

一緒に動くものは 1 つのクロックを共有します。`Spring::at(time)` と `animation::segment(time, 0.2..=0.6, Easing::CubicOut)` は時刻を 0 から 1 の数に変えます。遅れて始まるものには、遅らせた時刻を渡します。

<x-demo of="Component::PathAnimation" example="drawing" />

スプリングを再生するときは、クロックを `Run::Until(spring.settle_time())` まで進めます。その後は、何かが変わるまで再描画しません。

## 値に合わせて動かす

値がすでにあるなら、クロックは要りません。ここではカードをドラッグした距離を使っています。`animation::keyframes` は、いくつでも置ける区切りの間で、数、色、点、矩形を混ぜ合わせます。

<x-demo of="Component::PathAnimation" example="drag" />

## 周回する

閉じたパスでは範囲が終点を越えられ、始点から切れ目なく続きます。

<x-demo of="Component::PathAnimation" example="looping" />

## 図形を別の図形に変える

2 つのパスから `Morph` を一度作って保存しておけば、`at(t)` が途中の形を返します。パスに共通点は必要ありません。角は鋭いままで、余った輪郭や穴は 1 点から広がります。

<x-demo of="Component::PathAnimation" example="morph" />

途中で行き先を変えるには、そのフレームの形から新しく作ります：`Morph::new(&morph.at(t), &next)`。次の例は 1 周ごとに新しい星を選びます。コールバックは要りません。

<x-demo of="Component::PathAnimation" example="stars" />

## パスに沿って動かす

`point_at` はパス上の位置と、そこでの進行方向を返します。`show` が返す `to_screen` を使うと、どんな egui ウィジェットも図の中の物の位置に置けます。

<x-demo of="Component::PathAnimation" example="track" />

egui はウィジェットを回転できないので、向きを変える物はキャンバスに描いてください。

## SVG ファイルを使う

`VectorImage::parse` はファイル全体を部分ごとに読み込みます。それぞれがパス、塗り、線を持ちます。`part("check")` は `id` で探します。プログラムに埋め込んだアイコンも使えます：`VectorImage::try_from(lucide::SAILBOAT)`。

<x-demo of="Component::PathAnimation" example="lettering" />

`currentColor` は白になるので、`.tint(color)` で色を付けられます。画像、マスク、フィルターなど、パスではないものを含むファイルは、間違って描かずにエラーを返します。文字は読み飛ばすので、先にパスへ変換してください。

## 組み合わせる

3 つの読み込みアイコンです。クリックすると、今の 1 周を終えてから元の状態に戻ります。どのアイコンも先に `Run::Paused` でクロックを読み、1 周の途中かどうかを見てから進め方を決めています。

<x-demo of="Component::PathAnimation" example="loading" />

## 描画の負荷

egui のペインターが塗れるのは凸の図形だけで、切り抜きも矩形だけです。そのためキャンバスは CPU でテクスチャに描き、描き直すのは内容が変わったときだけです。表示範囲の外では何も描かず、`Run::Forever` の `p.clock` も次のフレームを求めないので、アプリが休めます。その間も時刻は進みます。`animation::clock` はどこで使われているかを知らないので、`ui.is_rect_visible(rect)` が false のときは `Run::Paused` を渡してください。アイコンやイラストなら負荷はわずかです。ウィンドウ全体で動き続けるものには egui のペインターを使ってください。
