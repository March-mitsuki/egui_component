---
title: Introduction
description: What a package is, what it is for, and how it is designed.
---

A package is a crate that adds components to egui_component. It can hold Rust widgets, ECML components, or both. The names of the official packages all start with `egcpkg_`. We hope third-party packages will follow this convention too, so that everyone can find the package they need more easily.

## Why packages

The main crate should stay small. It holds what almost every app needs: buttons, text fields, dialogs. A kanban board, a grid of panels or a chat is worth sharing too, but not worth compiling into every app.

We also do not want to be the only ones who can add components. A package made by anyone is installed, imported and used in the same way as ours.

## How it is designed

- **A package is an ordinary crate.** There is no registry, installer or configuration file of our own. Cargo finds it, picks its version and builds it.
- **It works from Rust first.** Each official package is a Rust API that needs no ECML. Its ECML components are a thin layer over that API, behind a feature you can turn off.
- **It does not know your app.** A package never names your state type. It takes what it needs as arguments or props, and reports what happened. With drag and drop, for example, it tells you what was dropped where, and moving the data is your code's job.
- **It cannot clash with your names.** The widgets and files of a package belong to it, so two packages can both have a `Card`. A template says which one it means when it imports it.
- **It follows your theme.** Packages take their colors and sizes from the theme you set with `egui_component::set_theme`, in light and dark.
- **It mixes with everything else.** All of it is egui, so a package can sit next to your widgets, other packages and other egui libraries. The [Example](example.md) does all of this in one window.

## Names and versions

Package crates are named `egcpkg_<name>`, so they are easy to find on crates.io. A package has the minor version of the egui_component it is made for: 0.6.x goes with 0.6.x. That also tells you which egui it needs.

> [!NOTE]
> The ECML part is as young as ECML itself, and can still change between minor versions.

<x-actions primary="Use a package" primary_href="use.md" secondary="Create a package" secondary_href="create.md" />
