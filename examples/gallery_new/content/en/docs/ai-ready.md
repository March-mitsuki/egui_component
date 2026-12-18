---
title: AI Ready
description: Every page is also a plain Markdown file, and llms.txt lists them all, ready for AI assistants and coding agents.
---

## Every page as Markdown

Each page of this site, in each language, has a matching `.md` file with the same text. Press **View as Markdown** at the top right of a page to open it, or add `.md` to the page's address: `/en/components/button` becomes `/en/components/button.md`.

The Markdown file keeps the page as written. Each live demo becomes a code block with its source, Rust for components and ECML for tags, so the file shows the same examples as the page without running them.

## llms.txt

[llms.txt](../llms.txt) lists every page of one language with its title, a one-line description and the address of its `.md` file, grouped as the sidebar is. Give it to an AI assistant or a coding agent and it can find the page it needs and read only that one.

Each language has its own list at `/{language}/llms.txt`, such as `/zh/llms.txt` for Chinese and `/ja/llms.txt` for Japanese. The `llms.txt` at the root of the site is the English one.
