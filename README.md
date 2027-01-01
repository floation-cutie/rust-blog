# Rust Blog

A personal blog about Rust and programming, written primarily in English and built with Rust and Bazel.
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
[RSS](http://127.0.0.1:8080/rss.xml). Press Ctrl+C to stop the server.

## Configure the server

| Environment variable | Default | Purpose |
| --- | --- | --- |
| `BLOG_BIND_ADDR` | `127.0.0.1` | Listen on this IPv4 or IPv6 address. Set the port separately. |
| `BLOG_PORT` | `8080` | Set to `0` to let the OS choose a free port. |
| `BLOG_PUBLIC_ORIGIN` | Unset | Use this HTTPS origin for the RSS channel, self link, article links and GUIDs. |
| `BLOG_ICP_NUMBER` | Empty | Show the approved filing number as a centered [MIIT](https://beian.miit.gov.cn/) link on the homepage only. Leave empty for local development. |
| `BLOG_CONTENT_DIR` | `content/published_posts` | Read a fixed directory of compiled posts at startup. |
| `BLOG_CONTENT_ROOT` | Unset | Opt into [snapshot reload](#reload-compiled-posts) instead. Leave `BLOG_CONTENT_DIR` unset. |

With no public origin, RSS uses HTTP and the actual listening address and port.
To preview public feed links on a local server, run

```sh
BLOG_PUBLIC_ORIGIN=https://notes.example.org bazel run //crates/web-server:bin
```

Use an HTTPS host with an optional port and trailing slash. Credentials, paths,
queries and fragments cause startup to fail. The server ignores request headers
when generating feed URLs.

For a container behind a TLS proxy, set `BLOG_BIND_ADDR=0.0.0.0` on the private
network **and** set `BLOG_PUBLIC_ORIGIN` to the public site origin. Otherwise
feed readers would receive the wildcard address. Keep the application port
private and block external access to `/metrics` at the proxy.

## Run the Linux image

`make image` builds a Linux/amd64 release with Bazel, including the compiled
posts and stylesheet. It needs no Docker daemon. Find the OCI layout in
`bazel-bin/crates/web-server/image/` and its manifest digest in the adjacent
`image.json.sha256` file.

To try it locally, start Docker and run the following commands. On an ARM
machine, Docker must support amd64 emulation.

```sh
make image
docker load --input bazel-bin/crates/web-server/image_archive/tarball.tar
docker run --rm --platform linux/amd64 --read-only -p 127.0.0.1:8080:8080 \
  -e BLOG_PUBLIC_ORIGIN=https://notes.example.org rust-blog:local
```

Open [the blog](http://127.0.0.1:8080/). The image listens on all container
interfaces, and the command publishes the port only on loopback. The example
origin sets the URLs in RSS. The server runs as a non-root user and needs
no mounts or database.

Run `make deploy-test` to exercise a private registry, Caddy HTTPS and
automatic rollback on loopback. See the [private release guide](ops/deploy/README.md)
for the separate switches for SWR publishing and private host deployment.
For local tooling changes, include `[skip swr]` in the final merge commit
message. CI still validates the selected path. Publication skips this revision and the host
keeps its current image until the next successful unmarked release.

## Write an article

Open the project in your editor and write in `content/drafts/`. Git ignores
the notes in this directory. Only the empty `.gitkeep` placeholder is tracked.
Run `make drafts-install` once per clone to install commit and push guards
(also included in `make hooks-install`). They reject force-added drafts,
including drafts deleted in a later commit. CI only runs after upload.
Keep a separate private backup before removing a checkout or cleaning
ignored files. Never bypass the guards.

Run `make dev` from the checkout root for published posts on
`http://127.0.0.1:8081/`. To view one private file named `my-post.md`, run
`make preview SLUG=my-post` and open the random URL printed in the terminal.
Keep that URL private. It works only on loopback, on port 8082, for this
session. Use Ctrl+C to stop it. The slug must match the filename.

Saving Markdown or CSS refreshes the browser after the in-memory snapshot
is ready. Rust and template edits trigger a Bazel rebuild and restart the
preview. Failed edits leave the last working snapshot in place. Previews
use the same renderer and templates as published posts. The selected draft
never appears on the homepage, tag pages, normal article URLs or RSS.
Neither command needs Docker, registry credentials or a cloud connection.

Start an article with a lowercase, hyphenated slug. For example, run
`make new SLUG=rust-build-notes` to create `content/drafts/rust-build-notes.md`.
Replace its title, summary and body. Review it with `make preview SLUG=rust-build-notes`.

Existing drafts in `~/.local/share/rust-blog/drafts/` still work with preview
and publication. No files move automatically. New drafts cannot reuse an
existing name. If the same file name exists in both locations, compare the
drafts and resolve the conflict before previewing or publishing.

When ready, run `make publish SLUG=rust-build-notes`. This **local** step
writes a validated copy to `content/posts/rust-build-notes.md` with today's
local date. It preserves the draft, rejects duplicate slugs and never
overwrites an existing post. The draft and checkout must be on the same
filesystem for atomic publication. Further edits to the draft stay private.

Review the new file before you stage, commit or push it. A push makes the
article visible on public GitHub. Only the usual reviewed merge and release
deliver it to the blog. Never put private notes in the published copy.

Here is an example of a finished post.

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
slug, invalid header or empty body fails the build. Use `make dev` for local
Markdown previews. Restart the default server to pick up a new build.

`bazel build //content:published` renders code blocks and writes a binary
index plus one HTML fragment per article under
`bazel-bin/content/published_posts/`. Posts are ordered by newest date first
and then by slug. The server reads posts from memory. The RSS feed contains
the latest 20 posts.

### Build a content bundle

Run `make content-bundle` from a clean checkout. It builds the compiler
output and the native release tool with Bazel, writes and verifies
`.cache/content/<commit>.tar` and prints `source_commit`, `archive` and
`sha256`. No Docker build or upload runs. The command rejects edits to
tracked files and extra Markdown under `content/posts/`, including ignored
posts. Private notes in `content/drafts/` stay outside the bundle.

Use `make content-test` to stage and read the archive with the native server.
CI uses this check for post-only changes. It skips Docker, including the
image builds inside `make deploy-test`. With the current host, a post-only
release produces a preview artifact and leaves the running site unchanged.
See [release modes](ops/deploy/README.md#post-releases) for the switch
to paired releases and the full-build fallback.

For delivery, obtain both the expected commit and the **tar file's digest**
from a trusted publication run. A checksum supplied only by the download
cannot establish its origin. Use a verifier built for the host platform.

For a local rehearsal, run `make content-bundle`, then set the shell variable
`EXPECTED_SHA256` to the printed digest before running these commands.

```sh
commit=$(git rev-parse HEAD)
archive=".cache/content/$commit.tar"
tool=bazel-bin/crates/content-bundle/bin
"$tool" verify "$archive" "${EXPECTED_SHA256:?Set EXPECTED_SHA256}" "$commit"
CONTENT_ROOT=$(mktemp -d) &&
  chmod 755 "$CONTENT_ROOT" &&
  "$tool" stage "$archive" "$EXPECTED_SHA256" "$commit" "$CONTENT_ROOT"
```

`stage` verifies again before writing under `releases/<sha256>/` and
leaves `current` untouched. A retry checks the existing directory and
refuses to overwrite damaged files. Serialize writers to this trusted
root. Make sure the container user (UID 65532) can read the staged files.
For the **first** snapshot in that new local directory, create the pointer
after staging succeeds.

```sh
ln -s "releases/$EXPECTED_SHA256" "$CONTENT_ROOT/current"
```

### Reload compiled posts

`make app-image` builds the server and stylesheet without compiling or
packaging posts. The default full release still publishes `make image`,
which adds a single layer of compiled posts to that same application image.
Use `make app-image-test` to try an edit and rollback with a temporary
read-only mount. The test stages two snapshots and removes the container
when it finishes.

To use your own verified snapshots, set `BLOG_CONTENT_ROOT` to a trusted
parent directory mounted read-only in the container. Mount the parent so
the server sees replacements of the link inside it.
Its `current` symlink must point to `releases/<digest>` using a relative path.
Each release needs a v1 `manifest.json`, `content.index.bin` and one
`<slug>.html` per post. The worker checks the files and reconstructs the
tar digest before serving the snapshot. Repack older mounted snapshots
that lack a manifest. Fixed `BLOG_CONTENT_DIR` catalogs and bundled
images still work without one. Automated delivery is pending in
[SPEC §4.14](SPEC.md#414-independent-post-releases-and-hot-reload-planned).

With `CONTENT_ROOT` set to the absolute path of that directory on the host,
run the following commands. The application image requires external content.

```sh
make app-image
docker load --input bazel-bin/crates/web-server/app_image_archive/tarball.tar
docker run --rm --platform linux/amd64 --read-only -p 127.0.0.1:8080:8080 \
  --mount "type=bind,src=${CONTENT_ROOT:?Set CONTENT_ROOT},dst=/content,readonly" \
  -e BLOG_CONTENT_ROOT=/content rust-blog:app-local
```

Stage the full release first, then atomically rename a new symlink over
`current`. A background worker checks the link once a second. Requests in
progress can finish on the old snapshot. New requests see the replacement
after activation. Check `blog_content_info{digest="…"}` on the private
`/metrics` endpoint to confirm the loaded release.

An invalid initial release stops startup. A failed reload leaves the last
good snapshot in memory. Switch back to the previous release to roll back
or publish a corrected release under a new digest. Editing files in place
does not trigger a reload.

## Verification

| Command | What it runs |
| --- | --- |
| `make check` | Private delivery tests (Python 3.9+ and Git), Rust formatting, Clippy, cargo-deny, typos, Buildifier and Taplo when installed |
| `make build-local` / `make build` | Bazel build and tests using the development or CI configuration |
| `make browser-install` | One-time installation of the pinned Playwright Chromium shell |
| `make e2e` | Desktop and mobile reading, navigation without JavaScript, theme persistence, missing pages and RSS |
| `make db-test` | PostgreSQL 17 in a temporary Docker container, migrations and counter updates |
| `make loadtest` | A 30-second Goose smoke test on a temporary local port, with a report in `loadtest.html` |
| `make content-test` | Build, verify, stage and smoke-test the current commit's posts on loopback without Docker |
| `make image-test` | Build and load `rust-blog:local`, check the standalone server on a temporary loopback port and remove the container (Docker and Python 3.9+) |
| `make app-image-test` | Check the application image has no Bazel content dependencies and exercise a mounted edit and rollback in one process |
| `make posts-test` | Rehearse private HTTPS updates, withdrawal, rejection and interrupted activation under concurrent reads using temporary local content |
| `make deploy-test` | Test both images, then rehearse a failed first deployment and a failed replacement of the bundled image in a temporary Compose project |

The browser suite uses two loopback servers on ports `18765` and `18766`
to verify local and public RSS URLs without contacting the public domain. Linux machines
missing browser libraries can use
`bazel run //e2e:cli -- install --with-deps --only-shell chromium`.
See [local database instructions](ops/README.md) for the optional development service.

## Layout

- `crates/domain`, `crates/ports` and `crates/application` model published posts and reading operations.
- `crates/content-build` compiles Markdown into a snapshot. It stays outside the serving binary.
- `crates/content-bundle` packages compiled posts and shares the release verifier with the server.
- `crates/web-server` loads the snapshot, assembles the application and handles shutdown.
- `crates/web-api` owns the HTTP routes, templates, `/healthz` and Prometheus `/metrics`.
- `frontend/` contains the stylesheet source. Bazel resolves the JavaScript tools from `pnpm-lock.yaml`.
- `e2e/` and `crates/loadtest` exercise the local server.

Run `make repin` after updating Cargo dependencies. For the roadmap, see
[SPEC.md](SPEC.md), [SPEC.zh-CN.md](SPEC.zh-CN.md) and the [design notes](specs/).
