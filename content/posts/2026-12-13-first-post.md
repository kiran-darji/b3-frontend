+++
title = "First post!"
date = 2026-12-13
summary = "Welcome to the blog. This is a quick look at how this site is built with Rust and Leptos, and how it's hosted on GitHub Pages."
tags = ["rust", "leptos", "webassembly", "github-pages"]
draft = true
+++

Welcome to the first post! Before writing about breadboards, bare metal and
backpropagation, it seems fitting to start with how the site itself is built.

## The stack

The whole site is written in **Rust**, using [Leptos](https://leptos.dev/),
a framework for building web apps. It's compiled to **WebAssembly** and runs
entirely in your browser: there's no server behind it, just static files.

- **Leptos** (client-side rendered) for the components: the banner, the
  profile and the pages.
- **leptos_router** for moving between pages without reloading.
- **[Trunk](https://trunkrs.dev/)** to compile the Rust to WebAssembly and
  bundle it with the HTML, CSS and images.
- **Plain CSS** for the styling, with the colour palette as CSS variables.

## How posts work

Each post, this one included, is a Markdown file in the repository. When the
site is built, a small build script converts the Markdown to HTML with
[pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark) and
compiles the result into the app. Your browser downloads finished pages, so
there's no Markdown parser to download and no loading spinner between posts.

## Hosting

The site is hosted on **GitHub Pages**. A GitHub Actions workflow builds the
site with Trunk and publishes it, but only when changes reach the `release`
branch. Day-to-day work happens on `main`, so nothing goes live until it's ready.

That's the setup. Next up: actual projects.
