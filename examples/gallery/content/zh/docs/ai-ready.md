---
title: AI Ready
description: 每一页都有对应的 Markdown 原文，llms.txt 列出全部页面，方便 AI 助手和编程智能体读取。
---

## 每一页都有 Markdown 原文

这个网站的每一页，在每种语言下，都有一个内容相同的 `.md` 文件。点页面右上角的**查看 Markdown 原文**就能打开它，也可以在页面地址后面加上 `.md`：`/zh/components/button` 对应 `/zh/components/button.md`。

Markdown 文件保留页面的原文。每个实时示例都会变成一个带源码的代码块，组件是 Rust，标签是 ECML，所以不用运行也能看到和页面上一样的示例。

## llms.txt

[llms.txt](../llms.txt) 按侧边栏的分组，列出一种语言的全部页面，每一页都有标题、一句话说明和它的 `.md` 文件地址。把它交给 AI 助手或编程智能体，它就能找到需要的那一页，只读那一页。

每种语言都有自己的列表，地址是 `/{语言}/llms.txt`，例如英文是 `/en/llms.txt`，日文是 `/ja/llms.txt`。网站根目录下的 `llms.txt` 是英文版。
