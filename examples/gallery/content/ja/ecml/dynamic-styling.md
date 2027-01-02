---
title: 動的スタイル
description: 属性には定数か、コロンを付けて描画時に評価される式を書けます。
---

<x-ecml of="styling" />

## 使い方

スタイル属性には定数を書くか、コロンを付けて式を書きます。定数は `variant="ghost"` のような単語か、`color="$theme.colors.gray.l6"` のようなテーマのパスです。

`$theme` は予約語で、そのパスは Rust の `Theme` のフィールドと同じです（`$theme.colors.<スケール>.<foreground|l0..l9>`、`$theme.colors.<bg|fg>.<base|subtle|accent>`、スケール全体が必要な場合は `$theme.colors.<スケール>`。`font.size` には `$theme.text_size.<xxs..xl>`、`shadow` には `$theme.shadow.<popover|dialog>`）。

テンプレートのコンパイル時に検査され、リフレクションは行いません。:属性 では単語を引用符で囲み、`cond ? 値 : 値` で値を選べます。`cond` は `e-if` と同じ条件で、`true`、`false`、登録済みの `bool` を `!` で反転したり `&&` と `||` でつなげたりできます。

`:variant="a ? 'solid' : b ? 'surface' : 'ghost'"` のように条件を連ねることができ、最初に真になったものが使われます。`:strikethrough` のような `bool` 属性には条件を直接書きます。

`width`、`item_spacing.y`、`inner_margin` のような数値属性には、egui のフィールドと同じ型の Rust リテラルを書きます。

`f32` のフィールドには 8 ではなく `8.0` が必要で、余白には 4 や `4_i8` のような `i8` の整数を書き、サフィックスを付ける場合は型が一致している必要があります。コロンを付けると、型が完全に一致する binding も使えます。

たとえば `:inner_margin.left="indent"` で、`indent` は `i8` として登録します。Rust で値を計算し、テンプレートはそれを使います。負の幅のように egui が許す範囲を外れた binding の値は、範囲内に収めて報告されます。

テキスト属性（`hint_text`、`aria_label`、`password_toggle_aria_label`、フォントを持つタグの `font.family`）には引用符で囲んだテキストを書き、`text` 要素と同じように補間されます。

たとえば `:hint_text="enabled ? 'Your name' : 'Typing is off'"` です。引用符の中の ' は `\'` と書きます。算術、比較、関数呼び出しはありません。計算は Rust の `bind` getter で行ってください。

同じ要素で定数の属性と対応する :属性 を併用することはできません。条件には `$contains_pointer.<id>` も書けます。ポインターがその要素の上にあるとき `true` になり、egui の `contains_pointer()` に対応するので、中の子ボタンの上でも `true` です。

要素の前フレームの領域を読むため、前の要素が後ろの要素に従うこともでき、1 フレーム遅れます。`id` はその場所で 1 つの要素を指す必要があります。ループの外にあるか、同じ行の中にある要素です。

`$contains_focus.<id>` は、キーボードフォーカスがその要素の中のコントロールにあるとき `true` になり、CSS の `:focus-within` に相当します。

ホバー時だけ表示するコントロールには `:visible="$contains_pointer.row || $contains_focus.row"` と書くと、Tab でも届きます。行の最初のコントロールにフォーカスすると表示され、次の Tab でそこに移ります。

すべての要素は `visible` または `:visible` を受け付けます。`false` のときは場所を保ったまま描画も反応もしません。`e-if` は要素を取り除きます。ホバーによる変化でホバー中の要素を動かさないでください（`e-if` ではなく `visible` を使い、サイズを変えない）。

動かすとポインターから外れ、毎フレームちらつくことがあります。
