# Rust Blog — Product Requirements & Technical Spec

**Current status** · Stage 1b private delivery verified on Flexus L. Public access remains disabled pending the launch checks in §7. [Private release guide](ops/deploy/README.md) · [Run locally](README.md)
**Owner:** floation-cutie (sole maintainer)
**Working directory:** `/home/cutie/Agent-Helper/rust-blog`
**Target audience:** programmers worldwide, especially Rust developers

**v0.6 → v0.7**
- Stage 1a is complete. Stage 1b specifies the first mainland release on Huawei Cloud, from the tested commit to deployment and rollback (§§4.9–4.10, §7).

**v0.5 → v0.6 changes:**
- Stage 0 marked **complete**: Bazel/Cargo workspace, Make targets, validation hooks, GitHub Actions, crate skeletons, and content/frontend/e2e/ops shells now exist.
- Current milestone moved from "build the scaffold" to **Stage 1a localhost MVP**.
- §7 roadmap updated: Stage 0 is now a completion record; Stage 1a is split into dependency-ordered workstreams.
- New **§14 — Stage 1a implementation plan**: current baseline, constraints, phase order, risk controls, and exit checklist.
- Added `specs/architecture/stage-1a-hexagonal-monolith.md` and `specs/learning/database-selection.md` as supporting specs for the Stage 1a plan.
- CI wording clarified: Stage 0 CI has `check` + `build-test`; Stage 1a adds `e2e` and `loadtest-smoke`.

**v0.4 → v0.5 changes:**
- Q5 resolved: **Giscus** for comments (cuts the self-built-comments side quest; trades for a 大陆 GitHub-access caveat — see §9).
- Stage 2 updated: drop "self-hosted comments", add "wire up Giscus".
- §5.2 microservice-extraction candidate: `comments` → `search` (since Giscus owns comments now).
- Added the former **Stage 0 scaffold details**: file-source mapping + 7-commit sequence. In v0.6 this has been superseded by the Stage 0 completion record in §7 and the Stage 1a plan in §14.
- The former §7 Stage 0 checklist carried source markers (`⮕ rust-template`, `⮕ foundation`, `⮕ manual`); v0.6 replaced it with the completion record.

**v0.3 → v0.4 (carried):**
- Stage 1 split into **Stage 1a (localhost-only MVP)** and **Stage 1b (国内云 deploy with 备案)**.
- Crate fetcher flipped: **`@rules_rust//crate_universe`** (not `rules_rs`). Maturity comparison settled it — 811 vs 57 stars, 0.70.0 vs pre-1.0.
- `rules_oci` moved out of Stage 0 into Stage 1b. Stage 1a uses only `bazel run`.
- §11 — GitHub free-hosting boundary.
- Deploy target reframed for 国内 audience: 腾讯云/阿里云轻量 + CCR/ACR + 备案过的域名 (YaeBlog is the reference shape).
- Keep local drafts in the Git-ignored `content/drafts/` directory and published Markdown under `content/posts/`.
- `crates/tooling/blog` CLI plan (`new`/`publish` subcommands).
- References: YaeBlog and implfuture "2022" added.

---

## 1. Vision

A personal blog about Rust and programming, written primarily in English for readers around the world. The project is a **deliberate learning vehicle** for axum, rules_rust, Rust web frameworks, and microservice patterns. Built as a Bazel monorepo with production-quality CI/CD, E2E, load tests, and observability. Localhost-first; goes live on 国内云 with a 备案过的域名 once Stage 1a stabilizes.

## 2. Goals & Non-Goals

### Goals
- **G1.** Read technical posts with highlighted code and dark mode, browse by date and tag (Stage 1a), subscribe via RSS/Atom, and search the full text with typo tolerance (Stage 2).
- **G2.** Bazel monorepo with hermetic, cacheable, incremental builds.
- **G3.** Hexagonal layering (domain / application / adapter) — high cohesion, low coupling.
- **G4.** Modern E2E (Playwright) + load test (Goose) as first-class CI targets.
- **G5.** Microservice-ready: monolith first; clean boundaries so extraction is a syntactic refactor.
- **G6.** Observability from day one.
- **G7.** Serve the blog over HTTPS on a custom domain with ICP approval in mainland China. Revisit a CDN at Stage 3 (§4.10).
- **G8.** Local pre-commit + pre-push gates aligned with CI.
- **G9.** Full GitHub Actions CI from Stage 0 (validation), even before any deploy exists.

### Non-Goals
- Multi-tenant SaaS, CMS, e-commerce.
- React/Vue/Svelte JS SPA.
- Yew.
- Mobile apps.
- Proprietary license (MIT).
- Anything that exists primarily to support downstream consumers, multi-team governance, or supply-chain audit.

## 3. Learning Objectives

| Objective | Where it shows up |
|---|---|
| `axum` internals | HTTP layer, extractors, tower middleware, error model |
| `rules_rust` | rules, toolchain pinning, `crate_universe`, `rust_analyzer` aspect, `repin` workflow |
| Bazel monorepo | `MODULE.bazel` (bzlmod), `BUILD.bazel`, `.bazelrc` profiles, `rules_oci` (Stage 1b) |
| Rust web patterns | handlers, state injection, axum 0.8 native async traits |
| Microservices | `tonic` gRPC in Stage 3, hexagonal extraction, distributed tracing |
| Open-source contribution | file PRs against `rules_rust`, `axum`, `sqlx`, `tonic` when we hit real friction |

## 4. Technical Stack

### 4.1 Build system

| Item | Choice | Notes |
|---|---|---|
| Bazel | **8.6.0** | `.bazelversion` |
| `rules_rust` | **0.69.0** | matches cytoderm-foundation; bump to 0.70+ at convenience |
| Crate fetcher | **`@rules_rust//crate_universe`** | see §4.1.1 for why |
| Rust toolchain | edition **2024**, version **1.96.0** | pinned in both `MODULE.bazel` and `Cargo.toml` |
| BUILD file name | **`BUILD.bazel`** | foundation convention |
| `aspect_rules_js` + pnpm | Tailwind CLI + Playwright | from Stage 1a |
| `rules_lint` | clippy + buildifier | from Stage 0 |
| `bazel_lib` (aspect-bazel-lib) | 3.2.2 | as needed |
| `rules_oci` | **2.3.5** | Linux/amd64 image and Docker archive (Stage 1b) |
| `rules_proto`, `rules_rust_prost` | **deferred to Stage 3** | only when tonic enters |

#### 4.1.1 `crate_universe` decision (flipped from v0.3)

v0.3 picked `rules_rs`. v0.4 reverses to `@rules_rust//crate_universe`. Real data:

| | `rules_rs` | `crate_universe` |
|---|---|---|
| Stars | 57 | 811 (14×) |
| Latest | v0.0.79 (pre-1.0) | 0.70.0 |
| Maintainer | `hermeticbuild` small team | `bazelbuild` official |
| Ecosystem docs / SO answers / AI training data | sparse | extensive |
| Composes with `rules_rust_prost` (Stage 3) | needs verification | native |

For a learning project, getting unstuck matters more than minor ceremony. The extra `bazel/rust/cargo-bazel-lock.json` + a `make repin` target is a small price for a battle-tested tool with documentation we can actually find. cytoderm-foundation uses the same setup → comparing configs side-by-side when stuck is essentially free.

Re-evaluation triggers (for switching to `rules_rs` later): it ships 1.0; star count crosses ~500 with real prod deployments visible; or `crate_universe` digest drift becomes a recurring CI blocker.

`MODULE.bazel` shape:
```starlark
bazel_dep(name = "rules_rust", version = "0.69.0")
rust = use_extension("@rules_rust//rust:extensions.bzl", "rust")
rust.toolchain(edition = "2024", versions = ["1.96.0"])
use_repo(rust, "rust_toolchains")
register_toolchains("@rust_toolchains//:all")

crate = use_extension("@rules_rust//crate_universe:extension.bzl", "crate")
crate.from_cargo(
    name = "blog_crates",
    cargo_lockfile = "//:Cargo.lock",
    lockfile = "//bazel/rust:cargo-bazel-lock.json",
    manifests = ["//:Cargo.toml"],
    supported_platform_triples = [
        "aarch64-apple-darwin",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "x86_64-unknown-linux-gnu",
    ],
)
use_repo(crate, "blog_crates")
```

#### 4.1.2 Cargo workspace
- `resolver = "2"`.
- `[workspace.package]`: `edition = "2024"`, `rust-version = "1.96.0"`, `license = "MIT"`.
- `[workspace.dependencies]` centralizes versions; members use `dep.workspace = true`.
- `[profile.dev] debug = "line-tables-only"` (keeps file:line in backtraces, ~50–70% smaller `target/`).
- `[profile.release]` defaults + `lto = "thin"`, `codegen-units = 1`, `strip = "symbols"`.

#### 4.1.3 `.bazelrc` skeleton
- `common --enable_platform_specific_config`
- `common --incompatible_strict_action_env=true`
- `build --reuse_sandbox_directories`, `test --reuse_sandbox_directories`
- `--config=dev`: local spawn/test/run strategies
- `--config=release`: opt + strip + function-sections + gc-sections (Stage 1b)
- `--config=image` uses the release profile and Zig to link the Linux/amd64 binary. Tailwind runs on the build host.
- `--config=ci`: remote cache + disk cache + BES json
- `try-import %workspace%/.bazelrc.user` (gitignored)

#### 4.1.4 `rust-analyzer`
Use `rules_rust`'s `rust_analyzer` aspect (stdout-piped). VS Code extension: `MattStark.bazel-rust-analyzer`. Cargo stays available as the IDE escape hatch.

### 4.2 Backend
axum 0.8 + tokio + tower / tower-http + sqlx (Postgres 17) + tracing + tracing-opentelemetry + opentelemetry-otlp + prometheus crate (`/metrics`) + figment (config) + secrecy. `utoipa` after admin API lands. `tonic` + `prost` arrive at Stage 3.

### 4.3 Frontend (no Yew)
| Choice | Pick |
|---|---|
| Templating | **askama** (compile-time-checked Jinja-like) |
| Interactivity | **HTMX 2.x** |
| Styling | **Tailwind CSS v4** (CLI under `aspect_rules_js`) |
| Code highlight | **syntect** (server-side, deterministic) |
| Markdown | **comrak** (CommonMark + GFM) |
| Frontmatter | **gray_matter** |

### 4.4 Content pipeline

The current pipeline below also supplies the renderer for the planned content releases in §4.14.

- Private drafts live in `content/drafts/`. Keep the Git ignore rule and commit and push guards. Preview and publication also accept existing files in `~/.local/share/rust-blog/drafts/`. Reject duplicate names across the two locations. Only `content/posts/*.md` enters the release build.
- Frontmatter: `title`, `slug`, `date`, `tags`, `summary` (no `draft` field needed since location implies state).
- Build-time Rust binary `crates/content-build` parses, renders (comrak + syntect), and emits a content index (`content.index.bin` via bincode) + per-post HTML fragments. Bazel `run_binary` wraps it for caching.
- `web-server` loads the published index once at startup. A separate loopback binary in `crates/tooling/blog` uses `notify` and the shared renderer for live preview. Only an explicit `make preview SLUG=...` reads a single draft. The draft is available at a random local URL and excluded from the catalog and feeds.
- The local Rust CLI creates private templates with `make new SLUG=...`. Only `make publish SLUG=...` promotes a validated, dated copy to `content/posts/`. It preserves the draft, refuses overwrites and leaves Git and deployment to the author.

### 4.5 Database & storage
- **Postgres 17** stays in development and CI for migration tests. The Stage 1b reader serves the compiled catalog from memory. Revisit production storage when a feature needs durable writes (Q2).
- **SQLite** allowed for local dev / CI smoke (feature-gated).
- **Redis** later (counters / token buckets).
- **Object storage** later (image assets, 腾讯云 COS or 阿里云 OSS).

### 4.6 Testing

| Layer | Tool | Bazel target |
|---|---|---|
| Unit | `cargo test` via `rust_test` | `//crates/<crate>:tests` |
| HTTP integration | `axum-test` | `//crates/web-api:integration_tests` |
| DB integration | `testcontainers-rs` | `//crates/adapters/postgres:integration_tests` (tag `integration`) |
| E2E | **Playwright** via `aspect_rules_js` | `//e2e:playwright` |
| Load | **Goose** (Rust) | `//crates/loadtest:goose_bin` |
| Security | `cargo-audit`, `cargo-deny` | `//tools/security:audit` |
| Coverage | `cargo-llvm-cov` via rules_rust | `//:coverage` |
| Spell | **`typos`** | `make check` + pre-push |

`crates/testkit` exports fixtures. Not depended on by production crates.

### 4.7 Pre-commit & Pre-push

Framework: `pre-commit` (Python tool) with **local** hooks in `.ci/hooks/`.

`.pre-commit-config.yaml` (autofix only):
| Hook | Action |
|---|---|
| `rust-fmt` | `cargo fmt` on changed files |
| `rust-check` | `cargo check --workspace` |
| `bazel-buildifier` | `buildifier --lint=fix --mode=fix` |
| `toml-format` | `taplo fmt` |
| `typos-autofix` | `typos --write-changes` |
| standard | `end-of-file-fixer`, `trailing-whitespace`, `mixed-line-ending` |

`.pre-push-config.yaml` (CI-aligned):
| Hook | Action |
|---|---|
| `rust-clippy` | `cargo clippy --workspace --all-targets -- -D warnings` |
| `rust-test-scoped` | `cargo nextest run` over changed crates |
| `typos` | `typos` over the diff |
| `buildifier-lint` | `buildifier --lint=warn --mode=check` |
| `cargo-deny-check` | `cargo deny check bans licenses advisories` |

Install via `make hooks-install`. Bypass with `--no-verify` allowed for WIP commits; CI is the final gate.

### 4.8 Makefile

| Target | Stage | Action |
|---|---|---|
| `make help` | 0 | List targets |
| `make fix` | 0 | `cargo fmt` + `buildifier --lint=fix` + `taplo fmt` + `typos --write-changes` |
| `make check` | 0 | `cargo fmt --check` + `cargo clippy -D warnings` + `cargo deny check` + `typos` + `buildifier --lint=warn` |
| `make build` | 0 | `bazel build //...` + `bazel test //...` (`--config=ci`) |
| `make build-local` | 0 | Same with `--config=dev` |
| `make fbuild` | 0 | `fix` → `check` → `build` |
| `make repin` | 0 | `CARGO_BAZEL_REPIN=1 bazel mod show_repo @blog_crates` |
| `make hooks-install` | 0 | install pre-commit + pre-push |
| `make e2e` | 1a | Run `//e2e:playwright` with a server managed by Playwright |
| `make db-test` | 1a | Test migrations and view counters in a temporary PostgreSQL 17 container |
| `make loadtest` | 1a | `bazel run //crates/loadtest:goose_bin -- "$PWD/loadtest.html"` |
| `make image` | **1b** | Build `//crates/web-server:image`, its digest and a Docker archive with `--config=image`. |
| `make image-test` | **1b** | Build the image, load it into Docker and run the standalone checks (§4.10). |
| `make deploy-test` | **1b** | Test the standalone image, local registry, HTTPS and rollback on loopback. |
| `make deploy` | **1b** | Apply `BLOG_IMAGE` by digest on loopback, verify it and restore the working digest on failure (§4.9). |

No `cytoderm-governance` Python module. No env-threading harness — solo dev edits the Makefile or `.bazelrc.user` directly.

### 4.9 CI/CD (GitHub Actions)

**Validation** runs in `ci.yml` using a disposable loopback registry.

For PRs and pushes to `master`, `changes` checks draft history and the complete Git range. Regular post-only changes run `content-test` (`make content-test`) against a staged archive and native server, including tags and RSS. Full changes and manual runs use the four jobs below. See §4.14 for compatibility and recovery.
1. `check` runs `make check` on Linux x86_64.
2. `build-test` runs `make content-bundle`, `make build`, `make db-test` and `make deploy-test` including the matching mounted archive.
3. `e2e` installs Chromium and runs `make e2e`. Playwright checks local and public RSS origins on loopback ports `18765` and `18766`.
4. `loadtest-smoke` runs `make loadtest` for 30 seconds on a temporary local port and uploads the Goose report.

Also `nightly.yml` from Stage 0:
- `cargo audit`
- `cargo deny check advisories`

`rust-cache` caches Rust dependencies. `actions/cache` stores the pinned Cargo tools. Bazel jobs cache Bazelisk, the disk cache and downloaded repositories.

Concurrency: `concurrency: { group: ci-${{ github.ref }}, cancel-in-progress: true }`.

**Stage 1b** uses `image-and-deploy.yml` after `ci.yml` completes. Publishing requires `SWR_PUBLISH_ENABLED=true`. For the private preview enable the host's `rust-blog-poll.timer` after a verified manual release. Leave `PRIVATE_DEPLOY_ENABLED` unset. That switch enables the alternative SSH receiver. Choose only one deployment method.

1. **Select the commit.** Require a successful [`workflow_run`](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#workflow_run) for a push to this repository’s current `master`. Require `changes` and every job for the selected path to pass in the triggering attempt. Check out its `head_sha`. PRs and manual runs cannot publish. The following steps describe the default full release.
2. **Package and test.** Run `make image-test` for Linux/amd64. The image includes the binary, runtime libraries, `content/published_posts/` (index and HTML) and `frontend/blog.css`. The checks in §4.10 run as a non-root user with a read-only filesystem, no mounts and no database.
3. **Publish once.** Push the tested image with `//crates/web-server:image_push` to [private SWR](https://support.huaweicloud.com/usermanual-swr/swr_01_0011.html). Record the commit SHA and immutable image digest. Give CI push access and the host pull-only access.
4. **Deploy and recover.** Serialize deployments separately from CI. The host checks the public Actions run and SWR push step for the current `master` commit, resolves the commit tag in the verified private repository and pulls by digest. Recheck the tip before switching images. Keep the host scripts and loopback Compose configuration fixed. Verify the running image and repeat the HTTPS smoke tests. On failure restore the previous digest and filing number and verify them again. If the first release fails, keep the site offline. Public access requires the checks in §7.

**Stage 2+** adds `release.yml` on tag push if/when we cut versioned releases.

No multi-arch matrix. No `release/*` or `freeze/*` branches. No cosign/SBOM in Stage 1b — revisit at Stage 4 public launch.

### 4.10 Deployment & hosting

**Stage 1a:** no deploy. `bazel run //crates/web-server:bin`, browse to `http://localhost:8080`.

**Stage 1b** uses Huawei Cloud Flexus L in Beijing 4 and private SWR. The instance has 2 vCPUs, 2 GB RAM, a 40 GB disk, 2 Mbps bandwidth and 100 GB of monthly traffic.

| Stage | Form |
|---|---|
| Stage 1b | Docker Compose runs Caddy and the prebuilt Rust application on one host. Only Caddy publishes web ports (80 and 443). |
| Stage 2 | When features such as sessions or audit logs need storage, compare same-host Postgres and managed RDS against memory and backup needs. |
| Stage 3+ | introduce **Tencent EdgeOne** or **Aliyun DCDN** in front for CDN + WAF |
| Cross-strait fallback | self-deploy a Cloudflare-fronted copy at Stage 4 if international readers appear |

Build on CI to leave memory for serving requests. Measure latency and bandwidth on the instance, monitor monthly traffic and cap log and image storage. Keep the current and previous working images for rollback.

**Runtime configuration and smoke tests**

- `BLOG_BIND_ADDR` and `BLOG_PORT` default to `127.0.0.1` and `8080`. In Compose, bind to `0.0.0.0:8080` on the private network and set the public origin. Caddy handles HTTPS and must block public access to `/metrics`.
- Set `BLOG_PUBLIC_ORIGIN` to `https://<domain>` in production. Verify the RSS channel, self link, item URLs and GUIDs use that origin. Preserve the bound address and ephemeral port fallback for local tests.
- Leave `BLOG_ICP_NUMBER` blank until approval. When configured, verify the centered homepage footer link to MIIT. The timer and SSH receiver read `~/.config/rust-blog/icp-number`. The timer applies changes even on the same image. Recovery restores the number recorded with the previous digest.
- Check `/healthz`, `/`, a published article, `/static/blog.css`, `/rss.xml` and internal metrics on the standalone image. Once Caddy is running, repeat the reader checks over HTTPS and confirm the proxy blocks `/metrics`.

### 4.11 Observability
- Logs: `tracing-subscriber` JSON → stdout → cloud log shipper.
- Metrics: `/metrics` scraped → cloud Prometheus or Grafana Cloud Mimir free tier (works via Cloudflare from 大陆 with some latency; acceptable).
- Traces: OTLP gRPC → Grafana Cloud Tempo (same caveat) — or self-host a Tempo instance on the 国内云 box in Stage 2.
- One RED dashboard. Two alerts: 5xx > 1% for 5min; p95 > 500ms for 10min.

### 4.12 Security
- HTTPS only, HSTS, CSP, X-Frame-Options via `tower-http`.
- `tower-governor` for rate-limit on unauth endpoints.
- Admin auth: `axum-login` + `argon2` (TOTP later).
- Secrets in 国内云 secret manager (or env vars set via cloud console). Never committed.
- `cargo-deny` blocks GPL/AGPL transitive deps before going public.
- Keep filing documents and personal screenshots outside Git. For mainland launch, follow [MIIT rules, articles 5 and 13](https://www.miit.gov.cn/gyhxxhb/jgsj/cyzcyfgs/bmgz/xxtxl/art/2024/art_84a0cfa0ebd049bbbe751dca9a008e56.html) and the §7 checklist.

### 4.13 Reading, tag navigation and search

#### Stage 1a — Browse by topic

- Follow Ralf Jung’s approach to technical articles. Keep prose in one readable column, use clear headings and let wide code blocks scroll independently on mobile. Show the date and linked tags near the title.
- On `/`, list the newest posts first with a title, date, summary and linked tags. Link to **Tags** from the main navigation.
- On `/tags`, show each published article once, newest first, with its date, linked title and all its tags. **All** counts distinct articles. Each tag counts every article that carries it.
- On `/tags/:tag`, keep the same compact list and filter links, mark the selected tag and show only exact matches. Counts always cover the full catalog. **All** clears the filter. Unknown tags return 404.
- Readers can follow a tag from an article to another post on the same topic using ordinary links, even with JavaScript disabled. A year/month archive and direct links to related posts are optional extensions.
- Derive counts and lists from the same published content index. If filtering becomes costly, precompute an ordered list of post IDs per tag when loading the index and use its length as the count.

#### Stage 2 — Search across posts or within a tag

- Provide a visible search form that submits a GET request such as `/search?q=axum&tag=rust`. Omit `tag` for site-wide search. On a tag page, preserve the selected tag and let readers clear it. Keep the filter exact even when correcting a query typo. Show a clear empty state when nothing matches.
- Support form submission without JavaScript. Enhance it with HTMX live results after 250–300 ms of idle time, wait for IME composition to finish, and let `Ctrl+K` / `⌘K` focus the field.
- Build a separate Tantivy index from published Markdown in the Bazel content pipeline. Ship it with the matching content index, keyed by slug. Open it once per content snapshot and switch both indexes together (§4.14). Keep ordinary page requests independent of search queries.
- Index titles, tags, summaries and plain-text bodies. Start with relative weights of 10, 8, 4 and 1 respectively. Use the same Chinese and English tokenization at build and query time. Evaluate `tantivy-jieba` with mixed-language examples.
- Try exact terms first and prefix matches while typing. If those yield no hits, use `FuzzyTermQuery` on title and tag terms for Latin words of at least four letters. Allow one edit, including a swap of adjacent letters. Limit concurrent searches and return the top 10 results. Tune these defaults against relevance and latency tests.

### 4.14 Independent post releases and hot reload (planned)

**Example.** Fix a typo in `content/posts/axum-state.md`, review the PR and merge it. Readers should see the edit on their next request after activation. The application image, container and server process stay the same. Saving a file or running `make publish` still affects only the author's workspace.

#### What ships

| Release | Inputs | Output |
|---|---|---|
| Application | Rust, Askama templates, CSS and runtime dependencies | A Linux/amd64 image in private SWR, identified by digest. Keep articles out of the image. |
| Content | All tracked `content/posts/*.md` at one commit | A complete, immutable snapshot from `bazel build //content:published`. A removed post disappears from the next snapshot. |

Git remains the source of truth. Package `content.index.bin`, one HTML fragment per slug and `manifest.json`. Record the source commit, format version and each payload file's path, size and SHA-256 in the manifest. Exclude drafts, Markdown sources and credentials. The server must declare which format versions it can read.

#### Bundle format v1

- [`make content-bundle`](README.md#build-a-content-bundle) checks the tracked post set and builds a deterministic, uncompressed tar of at most 128 MiB. The first member is compact UTF-8 `manifest.json` (up to 1 MiB), followed by `content.index.bin` (up to 16 MiB) and the HTML files in index order. Use regular files with fixed GNU headers, mode 0644 and zero UID, GID and mtime.
- The manifest contains `format_version` (1), `source_commit` (40 lowercase hex digits) and `files` in payload order. Each record contains `path`, `size` in bytes and `sha256` in lowercase hex. The release ID is the SHA-256 of the complete tar, including the manifest. Preserve the exact bytes.
- The standalone tool checks the expected release ID and commit before staging. Only the host may change `current`. The server accepts v1 for mounted releases and rechecks the canonical manifest, file set, catalog and reconstructed tar digest at startup and on each candidate change. Requests read the in-memory catalog. Fixed catalogs still use their original format.

#### Choosing a release

The [publication workflow](ops/deploy/README.md#post-releases) defaults to bundled images for full changes and preview artifacts for post-only pushes. Previews leave the host unchanged. With `POST_RELEASES_ENABLED=true`, publish a tested application and matching tar together, then reuse the image for compatible post-only changes. A missing compatible record at push time requires full CI. Keep this switch off until the receiver is ready.

- Classify the whole change, including both sides of renames. Only changes confined to regular files matching `content/posts/*.md` qualify for the content path. Keep the draft history guard. Validate frontmatter, unique slugs, rendering, index consistency and reader routes including tags and RSS. Skip image builds in both CI and publication, including the one inside `make deploy-test`.
- For program changes, mixed changes, an unknown base or an incompatible format, run all four §4.9 jobs. Test the new image with its matching snapshot mounted read-only and publish the pair together. Keep the current image-only workflow until the host supports both paths.
- PRs validate only. Publish from a successful push to this repository's current `master` after checking the exact SHA and every required job for its path. Bind the content digest to the tested image digest. Reuse an image only when its build inputs still match. If an earlier program update failed or was skipped, fall back to the full path. A skipped job never counts as a successful publication.

Use a [GitHub Actions artifact](https://docs.github.com/en/rest/actions/artifacts) for initial delivery. Identify it by the successful publication run, artifact ID and digest. Retain verified copies on the host for restarts and rollback after expiry. Huawei Cloud OBS is an optional later transport.

#### Activation and recovery on Flexus L

1. **Stage on the host.** Keep the five-minute timer initially. Serialize updates with the deployment lock. Require a successful artifact upload for the current `master` SHA. When shipping a new image, also require its SWR push to succeed. For a private repository, provision read-only access to contents and Actions for this repository on the host. Keep credentials outside the image, snapshot and logs.
2. **Verify before loading.** Check the archive against the digest from the trusted run. Extract into a fresh, size-limited directory. Reject escaping paths, links, missing or extra files, invalid metadata, checksum failures and incompatible formats. Check the image digest and branch tip again before activation. Leave the active version untouched on failure.
3. **Load in the background.** Mount the parent content directory read-only. It contains immutable `releases/<digest>/` directories and a `current` pointer. The host replaces the pointer atomically. A single worker in `web-server` checks it independently of HTTP requests, resolves the directory once and loads the whole catalog off the request threads. Discard a superseded candidate before swapping.
4. **Switch in memory.** Each request holds one shared, immutable snapshot for its lifetime. Swap only the catalog reference under a short lock. Never hold the lock across I/O, rendering or an await. Existing requests finish on the previous version. New requests use the new one for home, articles, tag counts, tag lists and RSS. Keep the router and request counters alive. Update the post gauge and expose the loaded digest only to the host. No draft routes or forced browser refresh in production.
5. **Confirm or restore.** Require the loaded digest to match within a bounded timeout, then probe the changed routes over private HTTPS. Record the verified image digest, content digest and filing number together. On rejection, timeout or failed probes, restore and verify the previous pointer and in-memory snapshot. Restore the matching image and filing number if they changed. Suppress repeated activation of the same rejected release.

Keep the last two verified releases locally. On restart, recover the last confirmed pair before retrying pending work. An expired artifact or an outage delays updates without erasing the running version. If the first release fails, stay offline. Bootstrap the first external snapshot from the same commit as its image and verify privately before enabling automatic updates.

#### Evidence required before enabling hot reload

`make posts-test` rehearses the [paired receiver](ops/deploy/README.md#test-the-paired-receiver-locally)
with temporary local archives, a read-only mount and private Caddy HTTPS.
The optional port 8444 project has a separate lock and recovery journal.
Keep its timer disabled pending the private host measurements below.

Run these checks before rollout and after changes to the reload path. Keep ordinary post CI lightweight. The existing 30-second `make loadtest` smoke test is capped at 10 RPS and cannot establish performance parity.

- **Correctness.** Publish, edit and withdraw a post under concurrent traffic. Check home, article, tag counts, tag pages and RSS after each change. Expect 404 for the withdrawn slug and any tag used only by that post. Verify an unchanged container ID and server PID. Exercise truncated and incompatible bundles, a newer commit arriving mid-download, failed probes and a restart during activation.
- **Comparison.** On the same private 2 vCPU, 2 GB host, alternate at least five paired runs of the current bundled image and the candidate. Match release settings, warm-up, catalog sizes and request mix. Drive the same reading routes through Caddy at 100 RPS for 10 minutes per run. Compare steady traffic and repeated reloads of equal-sized snapshots separately. Compare the 10 seconds around each switch with the same interval in the control.
- **Measurements.** Report p95 and p99 by route, successful requests per second, errors, CPU, peak resident memory, minimum available host memory and time to activation. Include the period when old and new catalogs coexist.

Apply the following gates separately to steady traffic and switch windows. Report the variation across runs. Hold rollout for any consistent regression across all pairs, even within the control range. Repeat inconclusive tests before claiming parity.

| Measure | Required result |
|---|---|
| Latency | Each route stays below 200 ms at p95. For both p95 and p99, the candidate median across runs must stay at or below the highest matching baseline value. |
| Throughput and correctness | Median successful requests per second reaches at least the lowest baseline result. No unexpected errors or responses mixing two versions. |
| Memory | No out-of-memory kills or sustained growth across repeated swaps. Verify that the largest tested catalog leaves room for the next reload and the rest of the host. |

## 5. Architecture

### 5.1 Hexagonal layering
```
HTTP ──► web-api (axum)  ──► application ──► domain (pure)
                              │                  ▲
                              └──► ports::* ◄────┘
                                       │
                              implemented by adapters/* (postgres, redis, …)
```
- `domain`: pure types, zero I/O, zero async, deps only `std` / `serde` / `time`.
- `ports`: trait interfaces.
- `application`: orchestration, transactions, retries.
- `adapters/*`: one Bazel `rust_library` + one Cargo crate per adapter. Swappable; microservice-extractable.
- `web-api`, `worker`: I/O adapters consuming `application`.

Boundary enforcement via clippy `disallowed_modules` + a small `make check` grep over `Cargo.toml`s.

### 5.2 Microservice extraction (Stage 3, only if it serves learning)
- v1 monolith: `web-server` wires `web-api` and `application` to the in-memory post catalog. Add `adapters/postgres` when a write path needs it.
- v2: background work → `worker` binary.
- v3: extract one service (likely **`search`** — `comments` is owned by Giscus now) as a `tonic` gRPC binary; monolith reaches it via a new `adapters/grpc-search` crate. Protos live with the service crate (e.g. `crates/search-service/proto/`), **not** in a top-level `idl/`.

## 6. Repository layout

```
rust-blog/
├── .bazelversion              # 8.6.0
├── .bazelrc                   # imports bazel/preset.bazelrc + dev/release/ci configs
├── .bazelrc.user              # gitignored
├── .bazelignore
├── .gitignore
├── .pre-commit-config.yaml
├── .pre-push-config.yaml
├── .typos.toml
├── MODULE.bazel               # rules_rust 0.69.0 + crate_universe + aspect_rules_js + rules_lint + bazel_lib
├── MODULE.bazel.lock
├── BUILD.bazel                # root format/lint aggregates
├── Cargo.toml                 # workspace
├── Cargo.lock
├── Makefile
├── README.md                  # vision, quickstart, architecture summary, deploy notes
├── LICENSE                    # MIT
├── SPEC.md
├── SPEC.zh-CN.md
│
├── crates/
│   ├── domain/
│   ├── ports/
│   ├── application/
│   ├── adapters/
│   │   ├── postgres/
│   │   ├── sqlite/            # dev/test only
│   │   ├── redis/             # later
│   │   └── object-store/      # later
│   ├── web-api/
│   ├── web-server/            # monolith entry point and Stage 1b image + image_push targets
│   ├── worker/                # Stage 2
│   ├── content-build/         # markdown → HTML index at build time
│   ├── tooling/
│   │   └── blog/              # CLI: new / publish (Stage 1a tail or Stage 2)
│   ├── testkit/
│   └── loadtest/              # goose
│
├── content/
│   ├── drafts/                # private Markdown ignored by Git
│   ├── posts/                 # live markdown
│   └── assets/                # small inline images/SVGs
│
├── frontend/
│   ├── tailwind.config.ts
│   ├── input.css
│   ├── package.json           # pnpm: tailwindcss, htmx
│   └── pnpm-lock.yaml
│
├── e2e/
│   ├── package.json           # playwright
│   ├── playwright.config.ts
│   └── tests/
│
├── ops/
│   ├── README.md              # deploy notes (Stage 1b)
│   ├── deploy/                # Compose, Caddy and rollback scripts (Stage 1b)
│   └── grafana/               # dashboards + alerts (Stage 2)
│
├── bazel/
│   ├── preset.bazelrc
│   ├── ci.bazelrc
│   └── rust/
│       ├── BUILD.bazel
│       └── cargo-bazel-lock.json   # crate_universe lockfile
│
├── .ci/
│   └── hooks/                 # pre-commit/pre-push scripts (Rust-only)
│
└── .github/workflows/         # Stage 0/1a: ci.yml, nightly.yml. Stage 1b adds image-and-deploy.yml
```

**Dropped vs foundation** (existed only for cross-repo / multi-team reasons): `idl/`, `LICENSES/`, `CODEOWNERS`, `SECURITY.md`, separate `CHANGELOG.md`, separate `AGENTS.md` / `CLAUDE.md` / `ARCHITECTURE.md` / `CONTRIBUTING.md` (fold into `README.md`), `tools/build-helper/` Rust ports, `tools/multitool/` upfront, `githooks/check-config.sh`.

## 7. Roadmap

### Stage 0 — Foundation (completed 2026-05-22)

The scaffold phase is complete. Stage 0 produced the working monorepo shell that Stage 1a now builds on:

- [x] Bazel/Cargo workspace with edition 2024, Rust 1.96.0, `rules_rust 0.69.0`, `crate_universe`, `aspect_rules_js`, `aspect_rules_lint`, `buildifier_prebuilt`, and `bazel_lib`.
- [x] Root `BUILD.bazel`, per-crate `BUILD.bazel`, and the `bazel/rust/cargo-bazel-lock.json` lockfile.
- [x] Crate skeletons for `domain`, `ports`, `application`, `web-api`, `web-server`, `worker`, `content-build`, `loadtest`, `testkit`, `tooling/blog`, and `adapters/{postgres,sqlite,redis,object-store}`.
- [x] Hexagonal dependency direction already represented in Cargo and Bazel: inner crates do not depend on HTTP, SQL, or runtime adapters.
- [x] `Makefile` targets for `fix`, `check`, `build`, `build-local`, `fbuild`, `repin`, `hooks-install`, `e2e` and `loadtest`, plus placeholders for `image` and `deploy`.
- [x] Local validation hooks in `.pre-commit-config.yaml`, `.pre-push-config.yaml`, and `.ci/hooks/`.
- [x] GitHub Actions `ci.yml` with `check` + `build-test`, plus `nightly.yml` for security checks.
- [x] Repo shells for `content/{drafts,posts,assets}`, `frontend/`, `e2e/`, `ops/`, and `specs/`.
- [x] Supporting knowledge-base docs under `specs/`, including Stage 1a architecture and database selection notes.

**Maintenance rule:** after Stage 0, every Stage 1a slice must preserve `make check`, `bazel build //...`, and `bazel test //...` unless a slice explicitly introduces a red/green TDD step before fixing it.

### Stage 1a — Localhost MVP (complete)

Stage 1a turns the scaffold into a usable local blog. The supporting architecture document is `specs/architecture/stage-1a-hexagonal-monolith.md`; the database boundary is explained in `specs/learning/database-selection.md`.

Implementation order:

1. **Baseline and boundary guardrails**
   - [x] Re-run the Stage 0 validation baseline before feature work: `make check`, `make build-local`, and `bazel test //...`.
   - [x] Keep dependency direction explicit: `domain` and `ports` stay free of HTTP, SQL, config, async runtime, and Bazel-specific concerns.
   - Add a small dependency-boundary check only if clippy/build metadata alone fails to catch an actual regression.

2. **Content and domain vertical slice**
   - [x] Expand `Post` from the Stage 0 slug/title stub to the Stage 1a read model: `slug`, `title`, `date`, `tags`, `summary`, rendered HTML path/body reference, and canonical URL data needed by RSS.
   - [x] Define the application-facing post catalog/repository port for `list_posts`, `get_post_by_slug`, and `list_posts_by_tag`.
   - [x] Implement `content-build`: parse `content/posts/*.md` frontmatter, reject invalid or duplicate slugs, render Markdown with `comrak`, highlight code with `syntect`, and emit a deterministic index plus per-post HTML fragments.
   - [x] Add three real seed posts under `content/posts/`; keep drafts out of the release.

3. **Application layer and runtime content adapter**
   - [x] Add use cases in `application` for home page listing, post detail, tag filtering, RSS feed data, health, and metrics surface data.
   - [x] Wire a runtime content-index repository through `web-server` as the composition root. The Stage 1a article read path is Git Markdown → build artifact → in-memory/runtime repository; it is not a database-backed CMS.
   - [x] Keep `content-build` as build-time tooling. Runtime crates consume its generated artifacts, not the builder internals.

4. **HTTP, templates, and local server**
   - [x] Replace the Stage 0 HTTP shell with an axum router in `web-api`.
   - [x] Implement `GET /`, `GET /posts/:slug`, `GET /tags`, `GET /tags/:tag`, `GET /rss.xml`, `GET /metrics`, and `GET /healthz`.
   - [x] Add askama templates for layout, index, post detail, tag pages, RSS, and error responses.
   - [x] Build Tailwind v4 through `aspect_rules_js`. Ordinary links cover all navigation, so HTMX remains optional under §14.3.
   - [x] Make `bazel run //crates/web-server:bin` listen on `127.0.0.1:8080`, load config, initialize tracing, mount static assets, and shut down cleanly.

5. **Database adapters without making content DB-first**
   - [x] Add `ops/dev-compose.yaml` for local Postgres 17.
   - [x] Add the first `sqlx` migration in `adapters/postgres` for future runtime state (admin/session/audit or lightweight metrics), plus an integration test path.
   - [x] Keep SQLite as a feature-gated dev/CI smoke adapter; it must not drive production schema decisions.
   - [x] Do not move article bodies into Postgres in Stage 1a. Markdown remains the source of truth for public posts.

6. **Verification and CI**
   - [x] Cover the home → post → tag → related post path, the tag directory and RSS in Playwright. Repeat the reading path on mobile with JavaScript disabled (§4.13).
   - [x] Add Goose 30s smoke against localhost.
   - [x] Extend `ci.yml` with `e2e` and `loadtest-smoke` jobs after the local commands are reliable.
   - [x] Create, preview and promote individual drafts locally without automatic Git operations.

**Exit:** open `http://localhost:8080` in a browser, see the three seed posts, navigate by tag, read a post, fetch valid RSS, and get Prometheus-format `/metrics`. `make check`, `make build`, Playwright, Goose smoke, and GitHub Actions are green.

### Stage 1b — First mainland release

Allow about two weeks of engineering time. Start domain and filing work in parallel. The launch date depends on approval.

**Implementation order** · One PR per step

- [x] **1. Specification.** Select Flexus L and SWR (Q1), defer production Postgres (Q2) and define the release checks in both specs.
- [x] **2. Runtime.** Configure the bind address and public origin. Test local defaults and production RSS links (§4.10).
- [x] **3. Container.** Add the Bazel OCI targets and prove the Linux image passes the standalone smoke tests without PostgreSQL.
- [x] **4. Infrastructure.** Verified the [CI publication](https://github.com/floation-cutie/rust-blog/actions/runs/52280170522) of `e8f89ab`, private SWR pull by digest and loopback HTTPS on Flexus L. `make deploy-test` checks first-release failure and recovery to the previous digest over HTTPS.
- [x] **5. Private delivery.** The Flexus L timer checks for a successful publication every five minutes (§4.9). It deployed a [test article](https://github.com/floation-cutie/rust-blog/actions/runs/52329985419) at `2f1e76e` and its [removal](https://github.com/floation-cutie/rust-blog/actions/runs/52334010892) at `dcda184`. Over loopback HTTPS we verified the home page, article, tags and RSS before and after removal. The article and its test tag returned 404 after removal. Both updates were successful releases. Step 4 covers failure recovery.

**Before public access**

- [x] Register `wesleywang.top` (Q3).
- [ ] Match its [verified registrant](https://support.huaweicloud.com/prepare-icp/icp_02_0002.html) to the individual filing applicant (Q7). Confirm the [Flexus L filing requirements](https://support.huaweicloud.com/prepare-icp/icp_02_0003.html). The instance must be in mainland China with at least three months of purchased service, counting renewals.
- [ ] Confirm ICP approval. Configure the approved number in the center of the homepage footer and link it to [MIIT](https://beian.miit.gov.cn/). Verify the rendered link privately. Leave the field empty in local development.
- [x] Rehearse the production route and RSS origin on loopback using a local CA and synthetic filing (`make deploy-test`). This does not verify public issuance or reachability.
- [ ] Configure DNS for the approved domain and point it to the instance. Enable Caddy certificate issuance and HTTP-to-HTTPS redirects.

**Release acceptance**

- [ ] From a mainland connection without a VPN, verify HTTPS, the ICP link and the home → article → tag reading path. Repeat §4.10 checks and record the deployed SHA, digest and rollback result.

**After launch** · Complete the [public security filing](https://support.huaweicloud.com/icp_faq/zh-cn_topic_0115816373.html) within 30 days of opening the site.

### Independent post releases (§4.14, in progress)

Keep the Stage 1b launch checklist intact. Use separate PRs in this order.

- [x] Load and swap immutable catalogs in `web-server` under concurrent reads.
- [x] Separate the application image from its read-only content mount and test the pair with `make app-image-test`. Keep publishing the bundled image until the host supports both paths.
- [x] Build versioned content bundles and verify the manifest and rejected inputs.
- [x] Split CI and publication. Prove that post-only edits build no image and mixed changes run all four jobs.
- [x] Rehearse the local receiver with a failed first release, withdrawal, failed confirmation and recovery after an interrupted update. Keep readers active during content changes.
- [ ] Rehearse initial delivery, hot reload and rollback on private Flexus L. Attach the §4.14 measurements before enabling automatic updates.

### Stage 2 — Hardening (~3 weeks)
- [ ] Admin auth (axum-login + argon2).
- [ ] **Giscus integration**: drop the `<script>` tag in the post template, theme-match (dark/light), add `loading="lazy"` on the container, footer fallback text for 大陆 readers when GitHub is unreachable.
- [ ] Implement in-process Tantivy search and the site-wide and tag-scoped forms in §4.13.
- [ ] Test exact, prefix, Chinese and fuzzy queries. With the seed posts, `axmu` should find `axum-state` under `tag=rust` but never under `tag=bazel`. Verify that clearing the filter restores site-wide results.
- [ ] Full Playwright suite (nav, post render, RSS, dark-mode toggle; **skip Giscus iframe in tests** since it depends on GitHub network).
- [ ] Run Goose at 100 RPS for 10 minutes with a p95 target below 200 ms. Compare browsing alone with a mix of browsing, exact searches and typo queries. Report p95 by route and peak memory for both runs.
- [ ] Sentry + observability stack (Grafana Cloud OR self-hosted on the cloud box).
- [ ] CSP, HSTS, rate-limit middleware. **CSP allow-list must include `giscus.app` and `github.com`.**
- [ ] First upstream issue/PR filed against any tool that gave us real friction.

### Stage 3 — Microservice extraction (only if it serves learning, no deadline)
- [ ] Extract `search` → `tonic` gRPC service (Giscus owns comments, so `search` is the candidate). Add `rules_rust_prost`.
- [ ] Distributed tracing across services verified end-to-end.

### Stage 4 — Public launch polish (~rolling)
- [ ] Lighthouse ≥ 90.
- [ ] Postgres backup/restore drill.
- [ ] Launch post on the blog itself.
- [ ] (Optional) flip GitHub repo to public.

## 8. Open Questions

| ID | Question | Default |
|---|---|---|
| ~~Q1~~ | ~~Stage 1b hosting~~ | **Huawei Cloud Flexus L + private SWR** (§4.10). Provisioned in Beijing 4. |
| ~~Q2~~ | ~~Stage 1b production database~~ | **Deferred.** The published catalog is read-only. Keep PostgreSQL migration coverage in CI. |
| ~~Q3~~ | **Public domain** | Registered `wesleywang.top` with Alibaba Cloud. ICP approval and DNS activation remain separate checks (§7). |
| ~~Q4~~ | ~~License & visibility~~ | **Resolved: MIT public from Stage 0** (helps with upstream PR posture) |
| ~~Q5~~ | ~~Comments backend~~ | **Resolved: Giscus** (GitHub Discussions-backed; trade-off documented in §9) |
| ~~Q6~~ | ~~Search backend~~ | **Resolved: tantivy** v1 |
| ~~Q7~~ | ~~备案 主体~~ | **Resolved: 个人** |

Resolved earlier (no longer questions):
- Bazel version → 8.6.0.
- foundation reference → buffet, not template.
- Crate fetcher → `crate_universe` (flipped from `rules_rs`).
- Container build → `rules_oci`, Stage 1b only.
- Repo host → GitHub.
- Audience → programmers worldwide. Most posts are in English.
- Multi-arch CI matrix, bilingual PR descriptions, `idl/` directory → no.

## 9. Risks

| Risk | Mitigation |
|---|---|
| Bazel + Rust learning curve | Stage 0 invests in tooling before features. |
| `crate_universe` digest drift on non-root modules | foundation has hit this; if we trip on it, apply foundation's PR #3866 patch. |
| WSL2 disk I/O slows Bazel | Repo on Linux fs (`~/`), not `/mnt/c/`. BuildBuddy + disk cache. |
| Playwright via `aspect_rules_js` flaky at first | Mirror Aspect's reference example. |
| **Filing delays** | Continue private testing while approval is pending. Open public access only after the pre-launch checks in §7 pass. |
| **Giscus 在 大陆 加载不稳定** | Giscus loads an iframe to `giscus.app` + `github.com` at the bottom of each post. From 大陆 these can be slow or blocked. Mitigation: `loading="lazy"`, a footer fallback message ("如果评论区加载不出来,大概率需要科学上网"), and Stage 2 CSP `connect-src` / `frame-src` allow-listing both domains. Acceptable degradation for the learning savings of not building comments ourselves. |
| Cloud free-tier limits | Budget alerts; Stage 2 can resize. |
| Premature microservice split | Stage 3 only when it serves learning. |
| Scope creep | Before adding any file/check/process, ask "what concrete failure does this prevent on a solo monorepo?" |

## 10. Conventions

- **Commits:** Conventional Commits (`feat(web-api):`, `chore(ci):`, `build(bazel):`, `docs(spec):`).
- **PRs** target `master` with an English description. Rebase and squash on merge. Solo work can also go directly to `master`.
- **Rust style:** rustfmt default + clippy `pedantic` minus pragmatic exclusions; CI denies warnings.
- **BUILD files:** `BUILD.bazel`.
- **Cargo deps:** centralized in `[workspace.dependencies]`.
- **Docs:** `SPEC.md` / `SPEC.zh-CN.md` are source of truth. `README.md` for quickstart + arch summary.

## 11. GitHub free-hosting boundary

What GitHub gives us for free (we use):
- **GitHub Actions** — CI minutes (unlimited on public repos; 2000 min/month on private).
- **GHCR** is an optional future mirror. Stage 1b uses private SWR as its only image registry.
- **GitHub Codespaces** — 60 hrs/month of 2-core dev environment (useful if WSL2 disk I/O hurts).

What GitHub does **not** offer (and we accept paying small money for):
- An always-on container runtime — GitHub does not host running Rust HTTP servers.
- GitHub Pages does serve static files for free, but it's **static-only** — it would force us to abandon axum / sqlx / `/metrics` / dynamic features. **Not chosen.** If cost was the dominant constraint we would reconsider, but that means abandoning the learning goal.

For the Stage 1b budget, check the Flexus L offer and renewal rate, domain registration and renewal, SWR fees and traffic overages before purchase.

## 12. What we borrow from `cytoderm-foundation` (and what we don't)

**Borrowed:**
- Bazel 8.6.0, rules_rust 0.69.0, Rust 1.96.0 edition 2024, `BUILD.bazel` naming.
- `@rules_rust//crate_universe` with committed `cargo-bazel-lock.json`.
- Makefile entry points (`fix` / `check` / `build` / `fbuild`).
- pre-commit + pre-push two-stage policy with local hooks in `.ci/hooks/`.
- `[profile.dev] debug = "line-tables-only"`, `[workspace.dependencies]` centralization.
- `.bazelrc` patterns: `--config=dev` / `--config=release`, `try-import .bazelrc.user`, `--reuse_sandbox_directories`, `--incompatible_strict_action_env=true`.
- `typos` spell check.
- `rules_oci` for container images (when Stage 1b begins).

**Not borrowed** (with reason):
- `archive_override` + intranet mirror — we don't have an intranet CI; default BCR is fine.
- `bazel/rust/patches/` preloaded — only patch when we hit pain.
- Public alias surface (`@cytoderm_foundation//bazel/rust:*`) — no downstream consumers.
- `idl/` top-level directory — no cross-repo IDL consumers; protos colocate with their service crate.
- `cytoderm-governance` Python module — over-engineered; `make` + shell suffice.
- `tools/build-helper/check_*.py` ports — clippy + grep cover it.
- `tools/multitool/` upfront — `pre-commit` framework handles tools.
- `LICENSES/`, `CODEOWNERS`, `SECURITY.md`, separate `AGENTS.md` / `CLAUDE.md` / `ARCHITECTURE.md` / `CONTRIBUTING.md` / `CHANGELOG.md` — fold into `README.md` + `LICENSE`.
- Multi-arch CI matrix / `cosign` / `syft` SBOM — solo blog; revisit at public-launch hardening.
- Linear-key PR titles, bilingual PR descriptions, `release/*` / `freeze/*` branches — solo maintainer.
- `--workspace_status_command` + `githooks/check-config.sh` — no stamping need yet.
- License-header enforcement on every source file — one MIT `LICENSE` suffices.

## 13. References

- [Ralf Jung’s blog](https://www.ralfj.de/blog/) and [example Rust article](https://www.ralfj.de/blog/2024/08/14/places.html) inform the reading layout, excerpts and code examples.
- Simon Willison’s [tag directory](https://simonwillison.net/tags/) and [Rust tag page](https://simonwillison.net/tags/rust/) inform tag counts, chronological browsing and search within a tag.
- [Tantivy fuzzy queries](https://docs.rs/tantivy/latest/tantivy/query/struct.FuzzyTermQuery.html) and [HTMX active search](https://htmx.org/examples/active-search/) guide the Stage 2 search implementation.
- `specs/architecture/stage-1a-hexagonal-monolith.md` — detailed Stage 1a modular-monolith boundary map.
- `specs/learning/database-selection.md` — why Stage 1a keeps Markdown as article source and prepares Postgres without making content DB-first.
- `~/Agent-Helper/cytoderm-intern/cytoderm-foundation` — north-star Bazel/Rust/Make/pre-commit conventions; we borrow selectively.
- `~/Agent-Helper/cytoderm-intern/cytoderm-foundation/local_docs/rules-rs-vs-crate-universe-foundation.md` — the doc that anchors our build-system pick.
- `github.com/jackfiled/YaeBlog` (rrricardo.top) — **same architectural pattern in C#/Blazor Server**: dynamic SSR + Markdig + Tailwind + 腾讯云 CCR + 备案过的 .top domain. Closest live reference for our Stage 1b deploy shape.
- `github.com/floation-cutie/bazel-template` — reference only (uses `rules_rs` + Bazel 9; we diverge intentionally).
- `github.com/kcking/implfuture.dev` + `implfuture.dev/blog/rewriting-the-modern-web-in-rust` — full-stack Rust + Bazel + Yew + SSR + AWS. We drop Yew; the build approach informs us.
- `implfuture.dev/blog/building-a-blog-like-its-2022` — the same author's earlier hybrid (Rust → WASM lib imported into .tsx/.mdx). Contrast point only; we go all-Rust SSR.
- `mmapped.blog/posts/17-scaling-rust-builds-with-bazel` — gradual adoption + IDE Cargo retention.
- `bazelbuild.github.io/rules_rust/` — rules_rust docs.
- `book.goose.rs` — Goose load testing.
- `howtocodeit.com/guides/master-hexagonal-architecture-in-rust` — hexagonal Rust patterns.

## 14. Stage 1a implementation plan

Stage 1a is the first product slice: one localhost process, real content, real HTTP pages, and enough tests to keep the architecture honest. It is intentionally **not** deployment, not microservices, not an admin CMS, and not a comment/search hardening pass.

### 14.1 Baseline at the start of implementation

Stage 0 left a deliberately thin skeleton:

| Area | Current state | Stage 1a delta |
|---|---|---|
| `domain` | `Post { slug, title }` plus basic unit test | Expand into the public post read model. |
| `ports` | `PostRepository::list_posts()` sync trait | Add slug lookup, tag filtering, and error/result semantics. |
| `application` | `BlogApplication<R>` delegates to `PostRepository` | Add use cases for index, detail, tags, RSS, health, and metrics data. |
| `adapters/postgres` | Empty repository implementation | Add local Postgres config, first migration, and integration test path, but do not make article bodies DB-first. |
| `adapters/sqlite` | Empty smoke implementation | Keep as feature-gated dev/CI smoke only. |
| `content-build` | Output filename contract only | Parse Markdown/frontmatter and emit deterministic build artifacts. |
| `web-api` | Health/service-name shell | Replace with axum router, handlers, templates, and response mapping. |
| `web-server` | Prints bootstrap message | Become the composition root and bind localhost `8080`. |
| `frontend` / `e2e` | Empty shells | Add Tailwind/HTMX assets and Playwright tests. |
| `loadtest` | 30s smoke constant | Add Goose smoke hitting the local server. |

This is a good baseline: the dependency graph is already shaped correctly, but almost every product behavior is still a Stage 1a implementation task.

### 14.2 Non-negotiable constraints

- **Localhost first:** `bazel run //crates/web-server:bin` on `127.0.0.1:8080` is the only runtime target.
- **Markdown remains source of truth:** Stage 1a serves public article content from Git-tracked Markdown through `content-build` artifacts.
- **Postgres is prepared, not centered:** the Postgres adapter gets its first migration and tests, but the MVP must not become an online CMS.
- **Hexagonal direction holds:** `domain` and `ports` stay pure; `application` does not know axum/sqlx; `web-server` is the place that wires concrete implementations.
- **No Stage 1b leakage:** no `rules_oci`, no registry, no SSH deploy, no HTTPS/Caddy work.
- **No Stage 2 leakage:** no Giscus, admin login, Tantivy search UI, Sentry, CSP hardening, or 100 RPS load goal.
- **Visible vertical slices beat broad stubs:** prefer one fully browsable post path before filling every planned endpoint.

### 14.3 Work slices

**Slice 1 — Baseline verification**
- Run `make check`, `make build-local`, and `bazel test //...`.
- Record any failure as a Stage 1a blocker before adding feature code.
- Acceptance: the scaffold is known-good at the start of the branch.

**Slice 2 — Post model and ports**
- Modify `crates/domain/src/lib.rs` to model published posts with slug, title, date, tags, summary, and rendered-content reference.
- Modify `crates/ports/src/lib.rs` so callers can list posts, fetch by slug, and filter by tag.
- Modify `crates/application/src/lib.rs` to expose the first read use cases.
- Acceptance: unit tests cover invalid slug/date/tag behavior and not-found semantics.

**Slice 3 — Content build pipeline**
- Add Markdown/frontmatter dependencies to `Cargo.toml` and Bazel crate deps.
- Implement `crates/content-build` so it reads `content/posts/*.md`, validates metadata, sorts deterministically, renders Markdown to HTML fragments, and writes the index.
- Add three real seed posts.
- Acceptance: a Bazel target can generate the content artifacts deterministically from the seed posts.

**Slice 4 — Runtime content repository**
- Add a runtime loader that reads the generated index/fragments at startup.
- Wire that loader into `web-server` as the concrete implementation of the post port.
- Keep the loader independent from the build-time parser so runtime serving does not re-render Markdown on every request.
- Acceptance: application use cases can return the three seed posts through the same port shape used by future adapters.

**Slice 5 — HTTP pages and templates**
- Add axum routes in `web-api` for `/`, `/posts/:slug`, `/tags`, `/tags/:tag`, `/rss.xml`, `/metrics`, and `/healthz`.
- Add askama templates and error mapping for 404 and 500 cases.
- Make `web-server` bind `127.0.0.1:8080`, initialize tracing, and serve static assets.
- A reader can open a post from the home page, follow a tag to another post and return home without JavaScript.

**Slice 6 — Frontend assets**
- Add Tailwind v4 under `frontend/` with `aspect_rules_js`/pnpm wiring.
- Keep HTMX minimal; only add it where it reduces real interaction code.
- Add dark-mode styling if it can be done without delaying the first working read path.
- Acceptance: generated CSS is served by the local binary and pages remain usable with JavaScript disabled.

**Slice 7 — Database readiness**
- Add `ops/dev-compose.yaml` for local Postgres 17.
- Add `sqlx` setup and the first migration for runtime state that is not article body content.
- Add a Postgres integration test path, tagged or documented so normal fast checks stay ergonomic.
- Acceptance: Postgres can be started locally and the adapter test proves migrations plus one repository operation.

**Slice 8 — E2E, load smoke, and CI**
- Add Playwright config/tests under `e2e/`.
- Add Goose smoke in `crates/loadtest`.
- Extend GitHub Actions with `e2e` and `loadtest-smoke` after local commands stabilize.
- Acceptance: CI proves formatting/linting, Bazel build/test, browser happy path, RSS shape, and a 30s localhost smoke.

### 14.4 Acceptance matrix

| Capability | Required proof |
|---|---|
| Local browse | `http://localhost:8080` shows the index and three posts. |
| Routing | `/posts/:slug`, `/tags`, `/tags/:tag`, `/rss.xml`, `/metrics`, `/healthz` respond correctly. |
| Tag navigation | Counts on `/tags` match the filtered lists. With the seed posts, `/tags/rust` lists `axum-state` and `markdown-pipeline` in that order and excludes `bazel-inputs`. |
| Content correctness | Invalid frontmatter fails the build; duplicate slugs fail deterministically. |
| Architecture | `application` depends on ports/domain only; concrete adapters are wired at the edge. |
| Observability | `/metrics` returns Prometheus text format; request logs go through tracing. |
| Tests | Unit + Bazel tests pass; Playwright happy path passes; Goose 30s smoke passes. |
| CI | `check`, `build-test`, `e2e`, and `loadtest-smoke` jobs are green. |

### 14.5 Deferred decisions

| Deferred item | Revisit in |
|---|---|
| Exact domain and ICP number | Stage 1b, before public access (§7). |
| `rules_oci` image targets and registry push | Stage 1b. |
| Admin auth, sessions, and editing UI | Stage 2. |
| Giscus comments | Stage 2. |
| Tantivy index, fuzzy matching and search UI | Stage 2 (§4.13). |
| Extracted `search` service with tonic/prost | Stage 3. |
| Local authoring CLI | Implemented separately from production delivery (§4.4). |

### 14.6 Recommended commit sequence

The Stage 0 commit sequence was useful because the scaffold had many independent infrastructure files. For Stage 1a, the commit sequence should follow product slices instead. Split a commit if it grows too large, but keep the order and keep each committed state green.

```
commit 0   docs(spec): mark stage 0 complete and plan stage 1a
commit 1   feat(domain): model published posts and post repository ports
commit 2   feat(content): build markdown post index and seed posts
commit 3   feat(application): add post listing, detail, tag, rss, health, metrics use cases
commit 4   feat(web-api): add axum routes, templates, and HTTP error mapping
commit 5   feat(web-server): wire content repository and bind localhost server
commit 6   feat(frontend): add Tailwind asset pipeline and base styling
commit 7   feat(db): add Postgres dev compose, first migration, and adapter test path
commit 8   test(e2e): add Playwright localhost happy path
commit 9   test(load): add Goose localhost smoke
commit 10  ci: add e2e and loadtest-smoke jobs
commit 11  feat(tooling): add blog new and publish commands
           Optional; only if manual content workflow becomes friction in Stage 1a.
```

From commit 1 onward, each commit should include its own focused tests or verification notes. `commit 11` is explicitly optional and can move to Stage 2.

---

**Next** · Verify the filing link and public origin privately. Keep public access off pending the checks in §7.
