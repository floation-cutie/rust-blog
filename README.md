# Rust Blog

A personal blog about Rust and programming, written primarily in English and built with Rust and Bazel. Stage 1a runs locally.
Axum serves HTML rendered by Askama, with a Tailwind v4 stylesheet and an optional
theme switch. The full reading flow works with JavaScript disabled.

## Read locally

Use Bazelisk to run the Bazel version in `.bazelversion`. The first build fetches
the Rust and JavaScript toolchains and dependencies.

```sh
bazel run //crates/web-server:bin
```

Open [the home page](http://127.0.0.1:8080/), then try
[an article](http://127.0.0.1:8080/posts/axum-state),
[the Rust tag](http://127.0.0.1:8080/tags/rust) and
[RSS](http://127.0.0.1:8080/rss.xml). The server binds only to IPv4 loopback.
Set `BLOG_PORT` to change the port. Press Ctrl+C to stop it.

## Write an article

Keep drafts in `content/drafts/`. Move a finished Markdown file to
`content/posts/` with a YAML header like this one.

```markdown
---
title: "Notes on a Rust build"
slug: rust-build-notes
date: 2026-06-12
tags: [rust, bazel]
summary: "Tracing an unexpected cache hit in a Rust build."
---

## A small experiment

I changed a source file and ran the same build twice.
```

Use `##` for sections and `###` for subsections. With two or more such headings,
the build adds a linked table of contents that works without JavaScript.
On wide screens it sits to the right of the article. With JavaScript enabled,
it highlights the current section and estimates reading progress from the
scroll position. On narrow screens, tap **Contents** to open the section list.

Use unique slugs and at least one tag. Both accept lowercase ASCII letters,
digits and single hyphens between words. Dates use `YYYY-MM-DD`. A duplicate
slug, invalid header or empty body fails the build. Run the server again to
pick up edits.

`bazel build //content:published` renders code blocks and writes a binary
index plus one HTML fragment per article under
`bazel-bin/content/published_posts/`. Posts are ordered by newest date first
and then by slug. The server reads this snapshot once at startup, so reading
posts requires no database. The RSS feed contains the latest 20 posts.

## Verification

| Command | What it runs |
| --- | --- |
| `make check` | Rust formatting, Clippy, cargo-deny, typos, Buildifier and Taplo when installed |
| `make build-local` / `make build` | Bazel build and tests using the development or CI configuration |
| `make browser-install` | One-time installation of the pinned Playwright Chromium shell |
| `make e2e` | Desktop and mobile reading, navigation without JavaScript, theme persistence, missing pages and RSS |
| `make db-test` | PostgreSQL 17 in a temporary Docker container, migrations and counter updates |
| `make loadtest` | A 30-second Goose smoke test on a temporary local port, with a report in `loadtest.html` |

The browser suite starts its own server at `127.0.0.1:18765`. Linux machines
missing browser libraries can use
`bazel run //e2e:cli -- install --with-deps --only-shell chromium`.
See [local database instructions](ops/README.md) for the optional development service.

## Layout

- `crates/domain`, `crates/ports` and `crates/application` model published posts and reading operations.
- `crates/content-build` compiles Markdown into a snapshot. It stays outside the serving binary.
- `crates/web-server` loads the snapshot, assembles the application and handles shutdown.
- `crates/web-api` owns the HTTP routes, templates, `/healthz` and Prometheus `/metrics`.
- `frontend/` contains the stylesheet source. Bazel resolves the JavaScript tools from `pnpm-lock.yaml`.
- `e2e/` and `crates/loadtest` exercise the local server.

Run `make repin` after updating Cargo dependencies. For the roadmap, see
[SPEC.md](SPEC.md), [SPEC.zh-CN.md](SPEC.zh-CN.md) and the [design notes](specs/).
