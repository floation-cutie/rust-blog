# Rust Blog — Product Requirements & Technical Spec

**Status:** Draft **v0.5 (locked direction + scaffold plan)** · 2026-05-14 · awaiting final review
**Owner:** floation-cutie (sole maintainer)
**Working directory:** `/home/cutie/Agent-Helper/rust-blog`
**Target audience:** mainland China developers (CN-first design)

**v0.4 → v0.5 changes:**
- Q5 resolved: **Giscus** for comments (cuts the self-built-comments side quest; trades for a 大陆 GitHub-access caveat — see §9).
- Stage 2 updated: drop "self-hosted comments", add "wire up Giscus".
- §5.2 microservice-extraction candidate: `comments` → `search` (since Giscus owns comments now).
- New **§14 — Stage 0 scaffold plan**: file-source mapping + 7-commit sequence (do NOT use `cargo generate` as primary; manual + cherry-pick from rust-template + reference cytoderm-foundation).
- §7 Stage 0 checklist annotated with source markers (`⮕ rust-template`, `⮕ foundation`, `⮕ manual`).

**v0.3 → v0.4 (carried):**
- Stage 1 split into **Stage 1a (localhost-only MVP)** and **Stage 1b (国内云 deploy with 备案)**.
- Crate fetcher flipped: **`@rules_rust//crate_universe`** (not `rules_rs`). Maturity comparison settled it — 811 vs 57 stars, 0.70.0 vs pre-1.0.
- `rules_oci` moved out of Stage 0 into Stage 1b. Stage 1a uses only `bazel run`.
- §11 — GitHub free-hosting boundary.
- Deploy target reframed for 国内 audience: 腾讯云/阿里云轻量 + CCR/ACR + 备案过的域名 (YaeBlog is the reference shape).
- `content/drafts/` + `content/posts/` split (YaeBlog pattern).
- `crates/tooling/blog` CLI plan (`new`/`publish` subcommands).
- References: YaeBlog and implfuture "2022" added.

---

## 1. Vision

A personal technical blog written for mainland Chinese developer readers, used as a **deliberate learning vehicle** for axum, rules_rust, Rust web frameworks, and microservice patterns. Built as a Bazel monorepo with production-quality CI/CD, E2E, load tests, and observability. Localhost-first; goes live on 国内云 with a 备案过的域名 once Stage 1a stabilizes.

## 2. Goals & Non-Goals

### Goals
- **G1.** Read posts, list posts, RSS/Atom, tags, full-text search, dark mode, code-syntax highlight.
- **G2.** Bazel monorepo with hermetic, cacheable, incremental builds.
- **G3.** Hexagonal layering (domain / application / adapter) — high cohesion, low coupling.
- **G4.** Modern E2E (Playwright) + load test (Goose) as first-class CI targets.
- **G5.** Microservice-ready: monolith first; clean boundaries so extraction is a syntactic refactor.
- **G6.** Observability from day one.
- **G7.** Public deployment on **国内云** with TLS, CDN-light (Cloudflare or Tencent EdgeOne free tier), and a 备案过的自定义域名.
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
| Rust toolchain | edition **2024**, version **1.94.1** | pinned in both `MODULE.bazel` and `Cargo.toml` |
| BUILD file name | **`BUILD.bazel`** | foundation convention |
| `aspect_rules_js` + pnpm | Tailwind CLI + Playwright | from Stage 1a |
| `rules_lint` | clippy + buildifier | from Stage 0 |
| `bazel_lib` (aspect-bazel-lib) | 3.2.2 | as needed |
| `rules_oci` | **deferred to Stage 1b** | not in Stage 0/1a |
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
rust.toolchain(edition = "2024", versions = ["1.94.1"])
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
- `[workspace.package]`: `edition = "2024"`, `rust-version = "1.94.1"`, `license = "MIT"`.
- `[workspace.dependencies]` centralizes versions; members use `dep.workspace = true`.
- `[profile.dev] debug = "line-tables-only"` (keeps file:line in backtraces, ~50–70% smaller `target/`).
- `[profile.release]` defaults + `lto = "thin"`, `codegen-units = 1`, `strip = "symbols"`.

#### 4.1.3 `.bazelrc` skeleton
- `common --enable_platform_specific_config`
- `common --incompatible_strict_action_env=true`
- `build --reuse_sandbox_directories`, `test --reuse_sandbox_directories`
- `--config=dev`: local spawn/test/run strategies
- `--config=release`: opt + strip + function-sections + gc-sections (Stage 1b)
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
- `content/drafts/*.md` for unpublished, `content/posts/*.md` for live (YaeBlog pattern — physical separation beats `draft: true` frontmatter).
- Frontmatter: `title`, `slug`, `date`, `tags`, `summary` (no `draft` field needed since location implies state).
- Build-time Rust binary `crates/content-build` parses, renders (comrak + syntect), and emits a content index (`content.index.bin` via bincode) + per-post HTML fragments. Bazel `run_binary` wraps it for caching.
- Runtime: `web-server` loads the index once at startup; dev mode adds `notify`-backed reloader behind a `dev` feature flag.
- A `crates/tooling/blog` CLI (Stage 1a tail, or Stage 2 — not blocking MVP) provides `blog new <title>` (creates `content/drafts/<slug>.md` with template frontmatter) and `blog publish <slug>` (moves draft → posts, sets date). Lifted from YaeBlog's `dotnet run -- new/publish` pattern, ported via `clap`.

### 4.5 Database & storage
- **Postgres 17** in prod (form TBD — see Q2).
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
| `make repin` | 0 | `CARGO_BAZEL_REPIN=1 bazel sync --only=blog_crates` |
| `make hooks-install` | 0 | install pre-commit + pre-push |
| `make e2e` | 1a | start server in wrapper, `bazel test //e2e:playwright` |
| `make loadtest` | 1a | `bazel run //crates/loadtest:goose_bin -- --report-file=loadtest.html` |
| `make image` | **1b** | `bazel run //crates/web-server:image_push` (`rules_oci`) |
| `make deploy` | **1b** | push image + remote-trigger deploy on 国内云 |

No `cytoderm-governance` Python module. No env-threading harness — solo dev edits the Makefile or `.bazelrc.user` directly.

### 4.9 CI/CD (GitHub Actions)

**Stage 0 / 1a** — validation only, no deploy. Single `ci.yml`:
1. `check` — `make check`, Linux x86_64.
2. `build-test` — `make build` with remote cache.
3. `e2e` — runner starts `bazel run //crates/web-server:bin` in background → Playwright against `localhost`.
4. `loadtest-smoke` — Goose 30s smoke against `localhost`.

Also `nightly.yml` from Stage 0:
- `cargo audit`
- `cargo deny check advisories`

Caches: `actions/cache` keyed on `Cargo.lock` for `~/.cargo/registry` + `target/`; Bazel `--disk_cache` (RUNNER_TEMP) + `--remote_cache` to BuildBuddy free tier.

Concurrency: `concurrency: { group: ci-${{ github.ref }}, cancel-in-progress: true }`.

**Stage 1b** adds a second workflow `image-and-deploy.yml` on push to `main`:
1. `make image` — build via `rules_oci` and `oci_push` to CCR/ACR.
2. `make deploy` — SSH or webhook into the 国内云 host to `docker pull && systemctl restart`.

**Stage 2+** adds `release.yml` on tag push if/when we cut versioned releases.

No multi-arch matrix. No `release/*` or `freeze/*` branches. No cosign/SBOM in Stage 1b — revisit at Stage 4 public launch.

### 4.10 Deployment & hosting

**Stage 1a:** no deploy. `bazel run //crates/web-server:bin`, browse to `http://localhost:8080`.

**Stage 1b:** 国内云轻量 + container registry + 备案 over .com/.cn/.top domain. See Q1, Q2, Q3.

| Stage | Form |
|---|---|
| Stage 1b | **腾讯云轻量** + **CCR** image registry + **域名备案** (`.top` / `.com` / `.cn`) |
| Stage 2 (alternative) | same provider, larger instance, Postgres moved to managed RDS |
| Stage 3+ | introduce **Tencent EdgeOne** or **Aliyun DCDN** in front for CDN + WAF |
| Cross-strait fallback | self-deploy a Cloudflare-fronted copy at Stage 4 if international readers appear |

YaeBlog (`github.com/jackfiled/YaeBlog`, rrricardo.top) is the live reference for this shape — Tencent CCR + 备案过的 .top domain, runs in 大陆 fine.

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
- 备案 obligations: ICP filing keeps the site lawful; **the homepage and footer must show the 备案号 once approved**.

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
- v1 monolith: `web-server` links `web-api + application + adapters/postgres`.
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
│   ├── web-server/            # main() for monolith
│   ├── worker/                # Stage 2
│   ├── content-build/         # markdown → HTML index at build time
│   ├── tooling/
│   │   └── blog/              # CLI: new / publish (Stage 1a tail or Stage 2)
│   ├── testkit/
│   └── loadtest/              # goose
│
├── content/
│   ├── drafts/                # unpublished markdown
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
│   ├── 备案/                  # ICP filing artifacts (screenshots, dates) for personal record
│   └── grafana/               # dashboards + alerts (Stage 2)
│
├── bazel/
│   ├── preset.bazelrc
│   ├── ci.bazelrc
│   ├── rust/
│   │   ├── BUILD.bazel
│   │   └── cargo-bazel-lock.json   # crate_universe lockfile
│   └── oci/                   # rules_oci image targets (Stage 1b)
│
├── .ci/
│   └── hooks/                 # pre-commit/pre-push scripts (Rust-only)
│
└── .github/workflows/         # Stage 0/1a: ci.yml, nightly.yml. Stage 1b adds image-and-deploy.yml
```

**Dropped vs foundation** (existed only for cross-repo / multi-team reasons): `idl/`, `LICENSES/`, `CODEOWNERS`, `SECURITY.md`, separate `CHANGELOG.md`, separate `AGENTS.md` / `CLAUDE.md` / `ARCHITECTURE.md` / `CONTRIBUTING.md` (fold into `README.md`), `tools/build-helper/` Rust ports, `tools/multitool/` upfront, `githooks/check-config.sh`.

## 7. Roadmap

### Stage 0 — Foundation (~1 week)

Implementation strategy: **manually scaffold, cherry-picking configs from `~/Rust/geek_bootcamp/rust-template`, referencing (not copying) `~/Agent-Helper/cytoderm-intern/cytoderm-foundation` for the Bazel/Makefile shape**. Full file-source mapping + commit sequence in §14. Do **not** use `cargo generate` as primary (single-crate template, no Bazel awareness).

- [ ] Scaffold layout (empty `crates/*`, minimal `BUILD.bazel` per package). ⮕ manual
- [ ] `MODULE.bazel`: `rules_rust 0.69.0` + `crate_universe` + `aspect_rules_js` + `rules_lint` + `buildifier_prebuilt` + `bazel_lib`. **No `rules_oci`, no protos.** ⮕ reference foundation
- [ ] `Cargo.toml` workspace (edition 2024, rust-version 1.94.1, `[workspace.dependencies]`, `[profile.dev] line-tables-only`). ⮕ reference foundation
- [ ] `rustfmt.toml`, `deny.toml`, `.typos.toml`, `cliff.toml`. ⮕ cp from rust-template
- [ ] `.bazelrc` with `dev` / `release` / `ci` configs; `.bazelrc.user.example`. ⮕ reference foundation
- [ ] `Makefile` (§4.8) — Stage 0 + 1a targets only. ⮕ reference foundation (drop governance Python invocations)
- [ ] `.pre-commit-config.yaml`, `.pre-push-config.yaml`, `.ci/hooks/*.sh`. ⮕ starting point from rust-template; augment with buildifier/taplo and two-stage policy from foundation
- [ ] `README.md` quickstart (`make hooks-install`, `make fbuild`), `LICENSE` (MIT). ⮕ manual
- [ ] BuildBuddy free-tier remote cache wired into `--config=ci`. ⮕ manual
- [ ] GitHub Actions `ci.yml` (check + build-test — e2e arrives with Stage 1a) and `nightly.yml`. ⮕ shape from rust-template `build.yml`; rewritten to call `make`
- [ ] In parallel (off-repo): open 国内云 account + start 备案 paperwork for Stage 1b. ⮕ external

**Exit:** `bazel build //...` + `bazel test //...` green; `pre-commit run -a` both stages pass; `make fbuild` end-to-end; rust-analyzer works.

### Stage 1a — Localhost MVP (~2 weeks)
- [ ] `domain`/`ports`/`application` skeleton (Post entity, PostRepository trait).
- [ ] `adapters/postgres` + first sqlx migration (Postgres in local docker compose under `ops/dev-compose.yaml`).
- [ ] `content-build` parses `content/posts/*.md` → index.
- [ ] `content/posts/` contains three real seed posts; `content/drafts/` exists.
- [ ] `web-api`: `GET /`, `GET /posts/:slug`, `GET /tags/:tag`, `GET /rss.xml`, `GET /metrics`, `GET /healthz`.
- [ ] askama templates + Tailwind v4 build pipeline under `aspect_rules_js`.
- [ ] `web-server` binary — `bazel run //crates/web-server:bin` on port 8080.
- [ ] Optional: `crates/tooling/blog` with `blog new <title>` / `blog publish <slug>`.
- [ ] Playwright happy-path (`/` → click post → see content → RSS valid).
- [ ] Goose smoke (30s) hitting localhost.
- [ ] CI `e2e` + `loadtest-smoke` jobs both green.

**Exit:** open `http://localhost:8080` in a browser, see the three seed posts, RSS validates, `/metrics` returns Prom format. Full CI green.

### Stage 1b — 国内云 deploy with 备案 (~2 weeks active, gated by 备案 1–4 weeks elapsed)
- [ ] Resolve Q1 (cloud provider) and Q2 (Postgres form).
- [ ] Domain choice + 备案 complete (started in Stage 0 — should be approved by now).
- [ ] Add `rules_oci` to `MODULE.bazel`; create `//crates/web-server:image` + `image_push` targets.
- [ ] Container registry config (Tencent CCR or Aliyun ACR).
- [ ] `ops/` deploy scripts (likely a systemd unit + `docker pull && systemctl restart`).
- [ ] HTTPS via cloud-provided cert or Caddy.
- [ ] Add `image-and-deploy.yml` to `.github/workflows/` (triggered on push to `main`).
- [ ] Add 备案号 to footer template; verify display.
- [ ] First public release.

**Exit:** the blog is reachable at `https://<your-domain>` from a 大陆 connection without VPN; 备案号 visible in footer.

### Stage 2 — Hardening (~3 weeks)
- [ ] Admin auth (axum-login + argon2).
- [ ] **Giscus integration**: drop the `<script>` tag in the post template, theme-match (dark/light), add `loading="lazy"` on the container, footer fallback text for 大陆 readers when GitHub is unreachable.
- [ ] Search (`tantivy`, in-process).
- [ ] Full Playwright suite (nav, post render, RSS, dark-mode toggle; **skip Giscus iframe in tests** since it depends on GitHub network).
- [ ] Goose 100 RPS × 10min → p95 < 200ms.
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
| ~~Q1~~ | ~~Stage 1b cloud provider~~ | **Resolved: 腾讯云轻量** (mirrors YaeBlog; one fewer unknown when stuck) |
| ~~Q2~~ | ~~Stage 1b Postgres form~~ | **Resolved: same-host docker compose** for v1 (simple + reversible); migrate to managed RDS in Stage 2 if traffic warrants |
| Q3 | **Domain name** (.com / .cn / .top — must be 备案-eligible, **not** .io/.dev) | TLD default: **.top**; exact domain label still TBD before 备案 |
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
- Audience → mainland China.
- Multi-arch CI matrix, bilingual PR descriptions, `idl/` directory → no.

## 9. Risks

| Risk | Mitigation |
|---|---|
| Bazel + Rust learning curve | Stage 0 invests in tooling before features. |
| `crate_universe` digest drift on non-root modules | foundation has hit this; if we trip on it, apply foundation's PR #3866 patch. |
| WSL2 disk I/O slows Bazel | Repo on Linux fs (`~/`), not `/mnt/c/`. BuildBuddy + disk cache. |
| Playwright via `aspect_rules_js` flaky at first | Mirror Aspect's reference example. |
| **备案 周期不可预期** | Start in Stage 0, parallel to coding. If approval slips, Stage 1a can sit ready; Stage 1b waits. Personal 备案 typical: 7–20 工作日. |
| **Giscus 在 大陆 加载不稳定** | Giscus loads an iframe to `giscus.app` + `github.com` at the bottom of each post. From 大陆 these can be slow or blocked. Mitigation: `loading="lazy"`, a footer fallback message ("如果评论区加载不出来,大概率需要科学上网"), and Stage 2 CSP `connect-src` / `frame-src` allow-listing both domains. Acceptable degradation for the learning savings of not building comments ourselves. |
| Cloud free-tier limits | Budget alerts; Stage 2 can resize. |
| Premature microservice split | Stage 3 only when it serves learning. |
| Scope creep | Before adding any file/check/process, ask "what concrete failure does this prevent on a solo monorepo?" |

## 10. Conventions

- **Commits:** Conventional Commits (`feat(web-api):`, `chore(ci):`, `build(bazel):`, `docs(spec):`).
- **PRs (or direct push to main when solo):** rebase + squash, English-only description.
- **Rust style:** rustfmt default + clippy `pedantic` minus pragmatic exclusions; CI denies warnings.
- **BUILD files:** `BUILD.bazel`.
- **Cargo deps:** centralized in `[workspace.dependencies]`.
- **Docs:** `SPEC.md` / `SPEC.zh-CN.md` are source of truth. `README.md` for quickstart + arch summary.

## 11. GitHub free-hosting boundary

What GitHub gives us for free (we use):
- **GitHub Actions** — CI minutes (unlimited on public repos; 2000 min/month on private).
- **GHCR** (GitHub Container Registry) — free image storage on public repos. We may use it as a **secondary** registry alongside CCR/ACR for backup.
- **GitHub Codespaces** — 60 hrs/month of 2-core dev environment (useful if WSL2 disk I/O hurts).

What GitHub does **not** offer (and we accept paying small money for):
- An always-on container runtime — GitHub does not host running Rust HTTP servers.
- GitHub Pages does serve static files for free, but it's **static-only** — it would force us to abandon axum / sqlx / `/metrics` / dynamic features. **Not chosen.** If cost was the dominant constraint we would reconsider, but that means abandoning the learning goal.

Net spend estimate for Stage 1b: ¥30–60/month (国内云轻量小规格 + 域名年费摊销).

## 12. What we borrow from `cytoderm-foundation` (and what we don't)

**Borrowed:**
- Bazel 8.6.0, rules_rust 0.69.0, Rust 1.94.1 edition 2024, `BUILD.bazel` naming.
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

## 14. Stage 0 scaffold plan

The scaffold strategy is **manual + cherry-pick + reference**. We deliberately reject `cargo generate floation-cutie/rust-template` as the primary tool because it covers ~10% of our scaffold need (Cargo-side configs only) and knows nothing about Bazel; the remaining ~90% (everything Bazel-related, all per-crate structure, frontend/e2e/ops/content layout) is outside its scope.

### 14.1 File-source mapping

| File / area | Source |
|---|---|
| `rustfmt.toml`, `deny.toml`, `.typos.toml` (rename from `_typos.toml`), `cliff.toml` (for Stage 4) | **`cp`** from `~/Rust/geek_bootcamp/rust-template/` |
| `LICENSE` | MIT plaintext |
| `.gitignore` | manual (target/, bazel-*, .bazelrc.user, node_modules/, .pnpm-store/, .cache/) |
| `MODULE.bazel` | **Reference** `cytoderm-foundation/MODULE.bazel`; strip prost/zenoh/RK3588/intranet-mirror sections; keep `rules_rust 0.69.0` + `crate_universe` block |
| `bazel/rust/cargo-bazel-lock.json` | Empty initially; populated by `bazel sync --only=blog_crates` after first `Cargo.toml` |
| `.bazelrc` (dev/release/ci) | **Reference** `cytoderm-foundation/.bazelrc`; strip C++/RK3588/linux-arm64 ld.bfd; keep `--reuse_sandbox_directories`, `--incompatible_strict_action_env`, `try-import .bazelrc.user` |
| `.bazelversion` (`8.6.0`) | manual one-liner |
| `Cargo.toml` (workspace + `[workspace.dependencies]` + `[profile.dev] line-tables-only`) | manual; structure from `cytoderm-foundation/Cargo.toml` |
| Root `BUILD.bazel` + per-crate `BUILD.bazel` | manual; minimal `rust_library`/`rust_binary`/`rust_test` declarations |
| `Makefile` | **Reference** `cytoderm-foundation/Makefile`; **drop** `CYTODERM_GOVERNANCE` invocations, `check-toolchain`, `check-rust-generated-files`, `check-audio-aec-boundary`, `static-analysis`, `proto-go-connectors`, `tidy*`, `gen-compdb` |
| `.pre-commit-config.yaml`, `.pre-push-config.yaml` | starting point from rust-template's `.pre-commit-config.yaml`; augment with `bazel-buildifier`, `toml-format` (taplo), `typos`; split into the two-stage pre-commit / pre-push policy from cytoderm-foundation |
| `.ci/hooks/*.sh` (`rust-pre-commit.sh`, `rust-pre-push.sh`, `buildifier-pre-commit.sh`, `typos-pre-push.sh`, `hook_runtime.sh`) | **Reference** `cytoderm-foundation/.cytoderm-style/.ci/hooks/`; Rust-only versions, drop C++/Go/Python hooks |
| `.github/workflows/ci.yml` (`check` + `build-test`) | manual; shape parallels rust-template `build.yml` but each job calls `make check` / `make build` |
| `.github/workflows/nightly.yml` (`cargo audit` + `cargo deny check advisories`) | manual |
| `crates/*/Cargo.toml` + `src/lib.rs` (or `main.rs`) | `cargo new --lib crates/<name>`, then rewrite `Cargo.toml` to use `dep.workspace = true` references |
| `crates/*/BUILD.bazel` | manual; one `rust_library` (or `rust_binary`) + one `rust_test` per crate |
| `content/drafts/`, `content/posts/`, `content/assets/` | manual; three seed posts in `content/posts/` are Stage 1a content (not Stage 0) |
| `frontend/{package.json,pnpm-lock.yaml,tailwind.config.ts,input.css}` | Stage 1a; Stage 0 just creates the empty directory |
| `e2e/{package.json,playwright.config.ts}` | Stage 1a; Stage 0 just creates the empty directory |
| `ops/README.md` | manual placeholder; real content in Stage 1b |

### 14.2 Commit sequence

Seven commits. Each one (from #4 onward) must keep `make fbuild` green.

```
commit 1   chore(repo): MIT LICENSE, .gitignore, README skeleton, copy in SPEC.md + SPEC.zh-CN.md
commit 2   build(cargo): workspace Cargo.toml + rustfmt.toml + deny.toml + .typos.toml + cliff.toml
           ⮕ Cargo configs come from rust-template via cp
commit 3   build(bazel): .bazelversion + .bazelrc + bazel/preset.bazelrc + bazel/ci.bazelrc
           + MODULE.bazel + root BUILD.bazel + bazel/rust/BUILD.bazel + bazel/rust/cargo-bazel-lock.json
           ⮕ shapes referenced from cytoderm-foundation
commit 4   build(make): Makefile with fix / check / build / fbuild / repin / hooks-install
           ⮕ trimmed from cytoderm-foundation/Makefile; from here on `make fbuild` must stay green
commit 5   chore(hooks): .pre-commit-config.yaml + .pre-push-config.yaml + .ci/hooks/*.sh
           ⮕ starting point from rust-template's pre-commit + foundation's two-stage policy
commit 6   build(ci): .github/workflows/ci.yml + .github/workflows/nightly.yml
           ⮕ workflows call `make` so they stay in sync with local commands
commit 7   chore(crates): empty crates/{domain, ports, application, web-api, web-server,
           content-build, testkit, loadtest} with minimal BUILD.bazel + lib.rs/main.rs;
           content/{drafts,posts,assets}; empty frontend/ and e2e/ shells
           ⮕ `bazel build //...` + `bazel test //...` must pass on the empty crates
```

After commit 7, Stage 0 exit criteria are satisfied: `make fbuild` green, `pre-commit run -a` both stages pass, `bazel test //...` passes, rust-analyzer works. Stage 1a begins.

### 14.3 Rejected scaffold alternatives

| Approach | Reason rejected |
|---|---|
| `cargo generate floation-cutie/rust-template` as primary | single-crate template, no Bazel awareness; ~90% of our needs out of scope |
| custom cargo-generate Bazel-aware template | template ROI requires N > 1 reuses; this is THE project |
| `cp -r ~/Agent-Helper/bazel-template/* .` then strip | bazel-template uses `rules_rs` + Bazel 9 + Rust 1.75 — we've decided against all three; more edits than fresh writes |
| `crates/tooling/scaffold/` Rust binary | chicken-and-egg: needs Bazel + Rust working to build the scaffolder that bootstraps Bazel + Rust |
| one long `bootstrap.sh` with heredocs | maintenance hell, no per-step git log narrative; loses the pedagogical commit sequence |

---

**Next:** Stage 0 scaffold is underway. Pick the exact domain label before starting 备案; defaults are otherwise locked.
