# Rust Blog —— 产品需求与技术规格说明书

**状态:** 草案 **v0.5(方向已锁 + scaffold 计划)** · 2026-05-14 · 待最终评审
**负责人:** floation-cutie(唯一维护者)
**工作目录:** `/home/cutie/Agent-Helper/rust-blog`
**目标读者:** 大陆开发者(CN-first 设计)

**v0.4 → v0.5 变化:**
- Q5 已解决:评论使用 **Giscus**(砍掉自建评论支线;代价是大陆访问 GitHub 的 caveat —— 见 §9)。
- Stage 2 更新:移除“自建评论”,改为“接入 Giscus”。
- §5.2 微服务抽取候选:`comments` → `search`(因为评论现在交给 Giscus)。
- 新增 **§14 —— Stage 0 scaffold 计划**:文件来源映射 + 7 个 commit 顺序(不要把 `cargo generate` 作为主路径;采用手工 + 从 rust-template cherry-pick + 参考 cytoderm-foundation)。
- §7 Stage 0 checklist 加上来源标记(`⮕ rust-template`、`⮕ foundation`、`⮕ manual`)。

**v0.3 → v0.4(沿用):**
- Stage 1 拆为 **Stage 1a(localhost-only MVP)** + **Stage 1b(国内云部署 + 备案)**。
- Crate fetcher 翻盘:**`@rules_rust//crate_universe`**(不是 `rules_rs`)。stars 811 vs 57、0.70.0 vs pre-1.0,成熟度差距决定。
- `rules_oci` 从 Stage 0 移到 Stage 1b。Stage 1a 只用 `bazel run`。
- 新增 §11 —— GitHub 免费托管边界。
- 部署目标按大陆读者重写:腾讯云/阿里云轻量 + CCR/ACR + 备案过的域名(YaeBlog 是参照样本)。
- `content/drafts/` + `content/posts/` 分目录(YaeBlog 模式)。
- 新增 `crates/tooling/blog` CLI 规划(`new` / `publish`)。
- References 更新:加入 YaeBlog 与 implfuture「2022」。

---

## 1. 愿景

一个面向大陆开发者的个人技术博客,作为**有意识的学习载体**深入掌握 axum、rules_rust、Rust Web 框架与微服务架构。以 Bazel monorepo 方式管理,具备产品级 CI/CD、E2E、压测与可观测性。localhost-first;等 Stage 1a 稳定后,通过备案过的域名在国内云上公开发布。

## 2. 目标与非目标

### 目标
- **G1.** 文章列表 / 单文 / RSS·Atom / 标签 / 全文搜索 / 暗色模式 / 代码语法高亮。
- **G2.** Bazel monorepo,hermetic、可缓存、增量构建。
- **G3.** 六边形分层(domain / application / adapter)—— 高内聚低耦合。
- **G4.** 现代 E2E(Playwright)+ 压测(Goose)是 CI 一等公民。
- **G5.** 面向微服务:先单体;边界清晰,后续抽取是机械重构。
- **G6.** 第一天就有可观测性。
- **G7.** 部署到**国内云**,TLS + 轻 CDN(Cloudflare 或腾讯 EdgeOne 免费档)+ 备案过的自定义域名。
- **G8.** 本地 pre-commit + pre-push 闸门,与 CI 同形。
- **G9.** Stage 0 起就有完整 GitHub Actions CI(校验,即使还没有部署目标)。

### 非目标
- 多租户 SaaS、CMS、电商。
- React/Vue/Svelte JS SPA。
- Yew。
- 移动 App。
- 专有协议(用 MIT)。
- 任何主要服务于下游消费者、多团队治理或供应链审计的东西。

## 3. 学习目标

| 目标 | 落点 |
|---|---|
| `axum` 内部 | HTTP 层、extractor、tower 中间件、错误模型 |
| `rules_rust` | 规则、toolchain 固定、`crate_universe`、`rust_analyzer` aspect、`repin` 流程 |
| Bazel monorepo | `MODULE.bazel`(bzlmod)、`BUILD.bazel`、`.bazelrc` profile、`rules_oci`(Stage 1b) |
| Rust Web 模式 | handler、状态注入、axum 0.8 原生 async trait |
| 微服务 | Stage 3 的 `tonic` gRPC、六边形抽取、分布式追踪 |
| 开源贡献 | 撞痛点就给 `rules_rust`、`axum`、`sqlx`、`tonic` 提 PR |

## 4. 技术栈

### 4.1 构建系统

| 项 | 选型 | 备注 |
|---|---|---|
| Bazel | **8.6.0** | `.bazelversion` |
| `rules_rust` | **0.69.0** | 与 cytoderm-foundation 一致;有空再升 0.70+ |
| Crate 拉取 | **`@rules_rust//crate_universe`** | 见 §4.1.1 |
| Rust toolchain | edition **2024**、version **1.94.1** | `MODULE.bazel` 与 `Cargo.toml` 同时固定 |
| BUILD 文件名 | **`BUILD.bazel`** | foundation 约定 |
| `aspect_rules_js` + pnpm | Tailwind CLI + Playwright | Stage 1a 起 |
| `rules_lint` | clippy + buildifier | Stage 0 起 |
| `bazel_lib`(aspect-bazel-lib) | 3.2.2 | 按需 |
| `rules_oci` | **推迟到 Stage 1b** | Stage 0/1a 不用 |
| `rules_proto`、`rules_rust_prost` | **推迟到 Stage 3** | tonic 进场再说 |

#### 4.1.1 `crate_universe` 决策(从 v0.3 翻盘)

v0.3 选了 `rules_rs`。v0.4 改回 `@rules_rust//crate_universe`。实证数据:

| | `rules_rs` | `crate_universe` |
|---|---|---|
| Stars | 57 | 811(14×) |
| 最新版本 | v0.0.79(pre-1.0) | 0.70.0 |
| 维护方 | `hermeticbuild` 小团队 | `bazelbuild` 官方 |
| 生态文档 / SO 答案 / AI 训练语料 | 稀少 | 丰富 |
| 与 `rules_rust_prost`(Stage 3)组合 | 需要单独验证 | 原生兼容 |

学习项目里“卡住时能自救”比“少一点 ceremony”更重要。多一个 `bazel/rust/cargo-bazel-lock.json` + 一个 `make repin` target 是小代价,换来一个有文档、经验证、遇到问题更容易查到答案的工具。cytoderm-foundation 使用同一套配置,卡住时可以横向对照,几乎没有额外成本。

重新评估触发条件(将来切回 `rules_rs` 的前提):它发 1.0;stars 过 500 且看得见真实生产部署;或 `crate_universe` digest drift 成为我们 CI 的反复阻塞。

`MODULE.bazel` 形态:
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
- `resolver = "2"`。
- `[workspace.package]`:`edition = "2024"`、`rust-version = "1.94.1"`、`license = "MIT"`。
- `[workspace.dependencies]` 集中版本;成员用 `dep.workspace = true`。
- `[profile.dev] debug = "line-tables-only"`(保留 file:line backtrace,`target/` 减 50–70%)。
- `[profile.release]` 默认 + `lto = "thin"`、`codegen-units = 1`、`strip = "symbols"`。

#### 4.1.3 `.bazelrc` 骨架
- `common --enable_platform_specific_config`
- `common --incompatible_strict_action_env=true`
- `build --reuse_sandbox_directories`、`test --reuse_sandbox_directories`
- `--config=dev`:本地 spawn/test/run 策略
- `--config=release`:opt + strip + function-sections + gc-sections(Stage 1b)
- `--config=ci`:remote cache + disk cache + BES json
- `try-import %workspace%/.bazelrc.user`(gitignored)

#### 4.1.4 `rust-analyzer`
用 `rules_rust` 的 `rust_analyzer` aspect(stdout pipe)。VS Code 插件:`MattStark.bazel-rust-analyzer`。Cargo 仍作为 IDE 逃生通道。

### 4.2 后端
axum 0.8 + tokio + tower / tower-http + sqlx(Postgres 17)+ tracing + tracing-opentelemetry + opentelemetry-otlp + prometheus crate(`/metrics`)+ figment(config)+ secrecy。`utoipa` 在管理 API 上来之后再加。`tonic` + `prost` 在 Stage 3 才出场。

### 4.3 前端(不用 Yew)
| 项 | 选型 |
|---|---|
| 模板 | **askama**(编译期校验、类 Jinja) |
| 交互 | **HTMX 2.x** |
| 样式 | **Tailwind CSS v4**(CLI 走 `aspect_rules_js`) |
| 代码高亮 | **syntect**(服务端、确定性) |
| Markdown | **comrak**(CommonMark + GFM) |
| Frontmatter | **gray_matter** |

### 4.4 内容流水线
- `content/drafts/*.md` 放未发布,`content/posts/*.md` 放正式发布(YaeBlog 模式 —— 物理分目录比 frontmatter 的 `draft: true` 直观)。
- frontmatter:`title`、`slug`、`date`、`tags`、`summary`(不再需要 `draft` 字段,目录决定状态)。
- 构建期 Rust 二进制 `crates/content-build` 解析 + 渲染(comrak + syntect),产出索引(`content.index.bin`,bincode)+ 每篇 HTML 片段。Bazel `run_binary` 包一层确保缓存精确。
- 运行期:`web-server` 启动时一次性加载索引;dev 模式额外用 `notify` 监听热重载(feature gate)。
- `crates/tooling/blog` CLI(Stage 1a 末尾或 Stage 2 加,不阻塞 MVP)提供 `blog new <title>`(在 `content/drafts/<slug>.md` 写模板)与 `blog publish <slug>`(草稿移到 posts,自动填日期)。借 YaeBlog 的 `dotnet run -- new/publish` 思路,用 `clap` 实现。

### 4.5 数据库与存储
- **Postgres 17** 生产(形态待定,见 Q2)。
- **SQLite** 仅 dev/CI 冒烟(feature gate)。
- **Redis** 后续(计数/令牌桶)。
- **对象存储** 后续(图片资源,腾讯云 COS 或阿里云 OSS)。

### 4.6 测试

| 层 | 工具 | Bazel 目标 |
|---|---|---|
| 单元 | `cargo test` via `rust_test` | `//crates/<crate>:tests` |
| HTTP 集成 | `axum-test` | `//crates/web-api:integration_tests` |
| DB 集成 | `testcontainers-rs` | `//crates/adapters/postgres:integration_tests`(tag `integration`) |
| E2E | **Playwright** via `aspect_rules_js` | `//e2e:playwright` |
| 负载 | **Goose**(Rust) | `//crates/loadtest:goose_bin` |
| 安全 | `cargo-audit`、`cargo-deny` | `//tools/security:audit` |
| 覆盖率 | `cargo-llvm-cov` via rules_rust | `//:coverage` |
| 拼写 | **`typos`** | `make check` + pre-push |

`crates/testkit` 提供 fixture;生产 crate 不依赖它。

### 4.7 Pre-commit 与 Pre-push

框架:`pre-commit`(Python 工具),**本地 hook** 放 `.ci/hooks/`。

`.pre-commit-config.yaml`(只做 autofix):
| Hook | 动作 |
|---|---|
| `rust-fmt` | 改动文件跑 `cargo fmt` |
| `rust-check` | `cargo check --workspace` |
| `bazel-buildifier` | `buildifier --lint=fix --mode=fix` |
| `toml-format` | `taplo fmt` |
| `typos-autofix` | `typos --write-changes` |
| 标准 | `end-of-file-fixer`、`trailing-whitespace`、`mixed-line-ending` |

`.pre-push-config.yaml`(与 CI 同形):
| Hook | 动作 |
|---|---|
| `rust-clippy` | `cargo clippy --workspace --all-targets -- -D warnings` |
| `rust-test-scoped` | `cargo nextest run` 仅跑改动 crate |
| `typos` | `typos` 跑 diff |
| `buildifier-lint` | `buildifier --lint=warn --mode=check` |
| `cargo-deny-check` | `cargo deny check bans licenses advisories` |

安装:`make hooks-install`。WIP commit 可以 `--no-verify`;CI 仍是最终闸门。

### 4.8 Makefile

| 目标 | 阶段 | 动作 |
|---|---|---|
| `make help` | 0 | 列目标 |
| `make fix` | 0 | `cargo fmt` + `buildifier --lint=fix` + `taplo fmt` + `typos --write-changes` |
| `make check` | 0 | `cargo fmt --check` + `cargo clippy -D warnings` + `cargo deny check` + `typos` + `buildifier --lint=warn` |
| `make build` | 0 | `bazel build //...` + `bazel test //...`(`--config=ci`) |
| `make build-local` | 0 | 同上,`--config=dev` |
| `make fbuild` | 0 | `fix` → `check` → `build` |
| `make repin` | 0 | `CARGO_BAZEL_REPIN=1 bazel sync --only=blog_crates` |
| `make hooks-install` | 0 | 装 pre-commit + pre-push |
| `make e2e` | 1a | wrapper 起 server,`bazel test //e2e:playwright` |
| `make loadtest` | 1a | `bazel run //crates/loadtest:goose_bin -- --report-file=loadtest.html` |
| `make image` | **1b** | `bazel run //crates/web-server:image_push`(`rules_oci`) |
| `make deploy` | **1b** | 推镜像 + 远程触发国内云上的 deploy |

不引入 `cytoderm-governance` Python 模块。不做 env 透传 harness —— 单人开发直接改 Makefile 或 `.bazelrc.user`。

### 4.9 CI/CD(GitHub Actions)

**Stage 0 / 1a** —— 校验,不部署。单一 `ci.yml`:
1. `check` —— `make check`,Linux x86_64。
2. `build-test` —— `make build`,启用远程缓存。
3. `e2e` —— runner 后台起 `bazel run //crates/web-server:bin` → Playwright 打 `localhost`。
4. `loadtest-smoke` —— Goose 30s 冒烟 against localhost。

Stage 0 起还有 `nightly.yml`:
- `cargo audit`
- `cargo deny check advisories`

缓存:`actions/cache` 按 `Cargo.lock` 缓 `~/.cargo/registry` + `target/`;Bazel `--disk_cache`(RUNNER_TEMP)+ `--remote_cache` 到 BuildBuddy 免费档。

并发:`concurrency: { group: ci-${{ github.ref }}, cancel-in-progress: true }`。

**Stage 1b** 新增 `image-and-deploy.yml`(push 到 `main` 触发):
1. `make image` —— `rules_oci` 构建 + `oci_push` 到 CCR/ACR。
2. `make deploy` —— SSH 或 webhook 到国内云主机执行 `docker pull && systemctl restart`。

**Stage 2+** 真要切版本时再加 `release.yml`(tag push 触发)。

不做多架构矩阵。不要 `release/*` / `freeze/*` 分支。Stage 1b 不做 cosign/SBOM —— Stage 4 公开上线时再评估。

### 4.10 部署与托管

**Stage 1a:** 不部署。`bazel run //crates/web-server:bin`,浏览器 `http://localhost:8080`。

**Stage 1b:** 国内云轻量 + 容器镜像仓库 + 备案过的 .com/.cn/.top 域名。见 Q1、Q2、Q3。

| 阶段 | 形态 |
|---|---|
| Stage 1b | **腾讯云轻量** + **CCR** 镜像仓库 + **域名备案**(`.top` / `.com` / `.cn`) |
| Stage 2(可选) | 同厂商升配,Postgres 迁到托管 RDS |
| Stage 3+ | 前面套 **腾讯 EdgeOne** 或 **阿里云 DCDN** 做 CDN + WAF |
| 海内外回退 | Stage 4 若有国际读者,自己再发一份套 Cloudflare 的副本 |

YaeBlog(`github.com/jackfiled/YaeBlog`,rrricardo.top)就是这种部署形态的活样本 —— 腾讯云 CCR + 备案过的 .top 域名,大陆访问正常。

### 4.11 可观测性
- 日志:`tracing-subscriber` JSON → stdout → 云日志采集。
- 指标:`/metrics` 被 scrape → 云 Prometheus 或 Grafana Cloud Mimir 免费档(从大陆经 Cloudflare 有点延迟,能接受)。
- 追踪:OTLP gRPC → Grafana Cloud Tempo(同上)—— 或 Stage 2 在国内云机器上自部署 Tempo。
- 一张 RED 看板。两条告警:5xx > 1% 持续 5min;p95 > 500ms 持续 10min。

### 4.12 安全
- HTTPS only、HSTS、CSP、X-Frame-Options(`tower-http`)。
- 未认证接口 `tower-governor` 限流。
- 管理员认证:`axum-login` + `argon2`;后续 TOTP。
- 密钥放在国内云的 secret manager 或控制台 env var,不入 git。
- `cargo-deny` 公开前拦 GPL/AGPL 传递依赖。
- **备案合规**:ICP 备案过后,**首页与 footer 必须展示备案号**。

## 5. 架构

### 5.1 六边形分层
```
HTTP ──► web-api (axum)  ──► application ──► domain (纯)
                              │                  ▲
                              └──► ports::* ◄────┘
                                       │
                              由 adapters/*(postgres、redis、…)实现
```
- `domain`:纯类型,零 I/O、零 async,依赖只到 `std` / `serde` / `time`。
- `ports`:trait 接口。
- `application`:编排、事务、重试。
- `adapters/*`:每个 adapter 一个 Bazel `rust_library` + 一个 Cargo crate。可替换、可抽微服务。
- `web-api`、`worker`:消费 `application` 的 I/O 适配器。

边界守护:clippy `disallowed_modules` + `make check` 时一个简短 grep 检查 `Cargo.toml`。

### 5.2 微服务抽取(Stage 3,只在确有学习收益时做)
- v1 单体:`web-server` 链接 `web-api + application + adapters/postgres`。
- v2:后台任务 → `worker` binary。
- v3:抽一个服务(很可能是 **`search`** —— `comments` 已交给 Giscus)为 `tonic` gRPC binary;单体通过新 `adapters/grpc-search` crate 调用。proto 放服务自己的 crate 下(例如 `crates/search-service/proto/`),**不**放顶层 `idl/`。

## 6. 仓库结构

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
├── BUILD.bazel                # 根 format/lint 聚合
├── Cargo.toml                 # workspace
├── Cargo.lock
├── Makefile
├── README.md                  # 愿景、quickstart、架构概要、部署说明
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
│   │   ├── sqlite/            # 仅 dev/test
│   │   ├── redis/             # 后续
│   │   └── object-store/      # 后续
│   ├── web-api/
│   ├── web-server/            # 单体 main()
│   ├── worker/                # Stage 2
│   ├── content-build/         # 构建期 markdown → HTML 索引
│   ├── tooling/
│   │   └── blog/              # CLI:new / publish(Stage 1a 末或 Stage 2)
│   ├── testkit/
│   └── loadtest/              # goose
│
├── content/
│   ├── drafts/                # 未发布 markdown
│   ├── posts/                 # 正式 markdown
│   └── assets/                # 小张内联图片/SVG
│
├── frontend/
│   ├── tailwind.config.ts
│   ├── input.css
│   ├── package.json           # pnpm:tailwindcss、htmx
│   └── pnpm-lock.yaml
│
├── e2e/
│   ├── package.json           # playwright
│   ├── playwright.config.ts
│   └── tests/
│
├── ops/
│   ├── README.md              # 部署说明(Stage 1b)
│   ├── 备案/                  # ICP 备案截图、关键日期(个人记录)
│   └── grafana/               # 看板 + 告警(Stage 2)
│
├── bazel/
│   ├── preset.bazelrc
│   ├── ci.bazelrc
│   ├── rust/
│   │   ├── BUILD.bazel
│   │   └── cargo-bazel-lock.json   # crate_universe lockfile
│   └── oci/                   # rules_oci 镜像 target(Stage 1b)
│
├── .ci/
│   └── hooks/                 # pre-commit/pre-push 脚本(只关心 Rust)
│
└── .github/workflows/         # Stage 0/1a:ci.yml、nightly.yml。Stage 1b 加 image-and-deploy.yml
```

**与 foundation 相比砍掉**(仅为跨仓 / 多团队而存在):`idl/`、`LICENSES/`、`CODEOWNERS`、`SECURITY.md`、独立 `CHANGELOG.md`、独立 `AGENTS.md` / `CLAUDE.md` / `ARCHITECTURE.md` / `CONTRIBUTING.md`(都进 `README.md`)、`tools/build-helper/` Rust 移植、`tools/multitool/` 预置、`githooks/check-config.sh`。

## 7. 路线图

### Stage 0 —— 地基(约 1 周)

实施策略:**手工 scaffold,从 `~/Rust/geek_bootcamp/rust-template` cherry-pick 配置,参考而非复制 `~/Agent-Helper/cytoderm-intern/cytoderm-foundation` 的 Bazel/Makefile 形态**。完整文件来源映射和 commit 顺序见 §14。不要把 `cargo generate` 作为主路径(单 crate 模板,没有 Bazel awareness)。

- [ ] 按上述结构搭骨架(空 `crates/*` + 每个 package 最小 `BUILD.bazel`)。⮕ manual
- [ ] `MODULE.bazel`:`rules_rust 0.69.0` + `crate_universe` + `aspect_rules_js` + `rules_lint` + `buildifier_prebuilt` + `bazel_lib`。**不含 `rules_oci`,不含 proto。** ⮕ reference foundation
- [ ] `Cargo.toml` workspace(edition 2024、rust-version 1.94.1、`[workspace.dependencies]`、`[profile.dev] line-tables-only`)。⮕ reference foundation
- [ ] `rustfmt.toml`、`deny.toml`、`.typos.toml`、`cliff.toml`。⮕ cp from rust-template
- [ ] `.bazelrc` + dev/release/ci 配置;`.bazelrc.user.example`。⮕ reference foundation
- [ ] `Makefile`(§4.8)—— Stage 0 + 1a 目标。⮕ reference foundation(去掉 governance Python 调用)
- [ ] `.pre-commit-config.yaml`、`.pre-push-config.yaml`、`.ci/hooks/*.sh`。⮕ starting point from rust-template;结合 foundation 的 buildifier/taplo 与两阶段策略
- [ ] `README.md` quickstart(`make hooks-install`、`make fbuild`),`LICENSE`(MIT)。⮕ manual
- [ ] BuildBuddy 免费档远程缓存接入 `--config=ci`。⮕ manual
- [ ] GitHub Actions `ci.yml`(check + build-test —— e2e 等 Stage 1a)与 `nightly.yml`。⮕ 形态来自 rust-template `build.yml`,改为调用 `make`
- [ ] 并行(repo 外):开通国内云账号 + 启动 Stage 1b 的备案。⮕ external

**完成标准:** `bazel build //...` + `bazel test //...` 全绿;`pre-commit run -a` 两个 stage 都通过;`make fbuild` 端到端跑通;rust-analyzer 正常。

### Stage 1a —— Localhost MVP(约 2 周)
- [ ] `domain`/`ports`/`application` 骨架(Post 实体、PostRepository trait)。
- [ ] `adapters/postgres` + 第一条 sqlx migration(本地 docker compose 起 Postgres,`ops/dev-compose.yaml`)。
- [ ] `content-build` 解析 `content/posts/*.md` → 索引。
- [ ] `content/posts/` 放三篇真实种子文,`content/drafts/` 已存在。
- [ ] `web-api`:`GET /`、`GET /posts/:slug`、`GET /tags/:tag`、`GET /rss.xml`、`GET /metrics`、`GET /healthz`。
- [ ] askama 模板 + Tailwind v4(走 `aspect_rules_js`)。
- [ ] `web-server` binary —— `bazel run //crates/web-server:bin` 在 8080 端口。
- [ ] 可选:`crates/tooling/blog` 实现 `blog new <title>` / `blog publish <slug>`。
- [ ] Playwright happy-path(`/` → 点文 → 看正文 → 验证 RSS)。
- [ ] Goose 冒烟(30s)打 localhost。
- [ ] CI `e2e` + `loadtest-smoke` 都绿。

**完成标准:** 浏览器开 `http://localhost:8080`,看到三篇种子文,RSS 合法,`/metrics` 返回 Prom 格式。CI 全绿。

### Stage 1b —— 国内云部署 + 备案(主动工作约 2 周,被备案的 1–4 周等待 gate)
- [ ] 决定 Q1(云厂商)和 Q2(Postgres 形态)。
- [ ] 域名选定 + 备案完成(Stage 0 就启动 —— 这时应该已批)。
- [ ] `MODULE.bazel` 加 `rules_oci`;创建 `//crates/web-server:image` + `image_push` target。
- [ ] 配置镜像仓库(腾讯云 CCR 或阿里云 ACR)。
- [ ] `ops/` 下写部署脚本(很可能是 systemd unit + `docker pull && systemctl restart`)。
- [ ] HTTPS:云厂商提供证书或 Caddy。
- [ ] `.github/workflows/` 加 `image-and-deploy.yml`(push main 触发)。
- [ ] footer 加备案号;验证显示。
- [ ] 首次公开发布。

**完成标准:** 大陆网络下不挂 VPN 直接访问 `https://<你的域名>`,footer 上有备案号。

### Stage 2 —— 硬化(约 3 周)
- [ ] 管理员认证(axum-login + argon2)。
- [ ] **Giscus 接入**:在文章模板里放 `<script>` tag,匹配 dark/light 主题,评论容器加 `loading="lazy"`,为大陆读者加 footer fallback 文案(当 GitHub 不可达时提示)。
- [ ] 搜索(`tantivy`,进程内)。
- [ ] 完整 Playwright(导航、文章渲染、RSS、暗色切换;**测试里跳过 Giscus iframe**,因为依赖 GitHub 网络)。
- [ ] Goose 100 RPS × 10min → p95 < 200ms。
- [ ] Sentry + 可观测性栈(Grafana Cloud 或国内云自部署)。
- [ ] CSP、HSTS、限流中间件。**CSP allow-list 必须包含 `giscus.app` 和 `github.com`。**
- [ ] 任一工具撞痛点发一个 upstream issue/PR。

### Stage 3 —— 微服务抽取(只在确有学习收益时做,没有 deadline)
- [ ] 抽 `search` → `tonic` gRPC 服务(Giscus 接管评论,所以候选是 `search`)。加 `rules_rust_prost`。
- [ ] 端到端分布式追踪验证。

### Stage 4 —— 公开发布打磨(滚动)
- [ ] Lighthouse ≥ 90。
- [ ] Postgres 备份/恢复演练。
- [ ] 博客自己发上线公告。
- [ ] (可选)GitHub 仓库转 public。

## 8. 待定问题

| ID | 问题 | 缺省 |
|---|---|---|
| ~~Q1~~ | ~~Stage 1b 云厂商~~ | **已解决:腾讯云轻量**(对照 YaeBlog,撞坑时少一个未知数) |
| ~~Q2~~ | ~~Stage 1b Postgres 形态~~ | **已解决:同机 docker compose** 起步(简单可逆);流量上来再迁 RDS |
| Q3 | **域名**(.com / .cn / .top —— 必须可备案,**不能** .io/.dev) | TLD 缺省:**.top**;具体域名前缀仍需在备案前确定 |
| ~~Q4~~ | ~~许可证与可见性~~ | **已解决:Stage 0 起 MIT 公开**(对上游提 PR 姿态更顺) |
| ~~Q5~~ | ~~评论后端~~ | **已解决:Giscus**(GitHub Discussions backed;代价见 §9) |
| ~~Q6~~ | ~~搜索后端~~ | **已解决:tantivy** v1 |
| ~~Q7~~ | ~~备案主体~~ | **已解决:个人** |

已解决(不再是问题):
- Bazel 版本 → 8.6.0。
- foundation 参考 → 自助餐,不是模板。
- Crate fetcher → `crate_universe`(从 `rules_rs` 翻盘)。
- 容器构建 → `rules_oci`,仅 Stage 1b。
- 仓库宿主 → GitHub。
- 目标读者 → 大陆。
- 多架构 CI 矩阵、双语 PR 描述、`idl/` 目录 → 否。

## 9. 风险

| 风险 | 缓解 |
|---|---|
| Bazel + Rust 同时学的曲线 | Stage 0 投入工具链,不写业务。 |
| `crate_universe` 在非 root module 的 digest drift | foundation 已经踩过;真撞了上 foundation 的 PR #3866 patch。 |
| WSL2 磁盘 I/O 拖慢 Bazel | 仓库放 Linux fs(`~/`),不在 `/mnt/c/`。BuildBuddy + disk cache。 |
| `aspect_rules_js` 接 Playwright 初次易掉链子 | 镜像 Aspect 官方 example。 |
| **备案周期不可预期** | Stage 0 就启动,与写代码并行。审批延误时 Stage 1a 待命,Stage 1b 等批。个人备案通常 7–20 工作日。 |
| **Giscus 在大陆加载不稳定** | Giscus 会在每篇文章底部加载指向 `giscus.app` + `github.com` 的 iframe。从大陆访问可能慢或被阻断。缓解:`loading="lazy"`、footer fallback 文案(“如果评论区加载不出来,大概率需要科学上网”)、Stage 2 CSP `connect-src` / `frame-src` allow-list 包含两个域名。为了省掉自建评论的学习成本,接受这种降级。 |
| 云免费额度限额 | 预算告警;Stage 2 升配。 |
| 微服务过早拆 | Stage 3 只在确实有学习收益时做。 |
| Scope 蔓延 | 想加文件/检查/流程时,先问“这能在单人 monorepo 上阻止什么具体故障?” |

## 10. 约定

- **Commit:** Conventional Commits(`feat(web-api):`、`chore(ci):`、`build(bazel):`、`docs(spec):`)。
- **PR(或单人时直接 push main):** rebase + squash,PR 描述仅英文。
- **Rust 风格:** rustfmt 默认 + clippy `pedantic`(去掉个别现实考量);CI 把 warning 当 error。
- **BUILD 文件:** `BUILD.bazel`。
- **Cargo 依赖:** 集中在 `[workspace.dependencies]`。
- **文档:** `SPEC.md` / `SPEC.zh-CN.md` 是 single source of truth。`README.md` 放 quickstart + 架构概要。

## 11. GitHub 免费托管边界

GitHub 给的免费东西(我们用):
- **GitHub Actions** —— CI 分钟(public repo 无限,private 2000 分钟/月)。
- **GHCR**(GitHub Container Registry)—— public repo 免费存镜像。我们可以作为 **副镜像仓库** 与 CCR/ACR 并存做备份。
- **GitHub Codespaces** —— 60 小时/月 2-core 云端 dev 环境(WSL2 磁盘 I/O 慢时备用)。

GitHub **不**提供(我们接受花点小钱):
- 长驻容器运行时 —— GitHub 不托管运行中的 Rust HTTP 服务。
- GitHub Pages 能免费托管静态文件,但 **仅限静态** —— 我们走这条等于砍掉 axum / sqlx / `/metrics` / 动态特性。**不选。** 真把成本当主导约束时可以重新考虑,但那意味着放弃学习目标。

Stage 1b 净支出估算:¥30–60/月(国内云轻量小规格 + 域名年费摊销)。

## 12. 从 `cytoderm-foundation` 借了什么(没借什么)

**借了:**
- Bazel 8.6.0、rules_rust 0.69.0、Rust 1.94.1 edition 2024、`BUILD.bazel` 命名。
- `@rules_rust//crate_universe` + 提交 `cargo-bazel-lock.json`。
- Makefile 入口(`fix` / `check` / `build` / `fbuild`)。
- pre-commit + pre-push 两阶段策略,本地 hook 放 `.ci/hooks/`。
- `[profile.dev] debug = "line-tables-only"`、`[workspace.dependencies]` 集中。
- `.bazelrc` 模式:`--config=dev` / `--config=release`、`try-import .bazelrc.user`、`--reuse_sandbox_directories`、`--incompatible_strict_action_env=true`。
- `typos` 拼写检查。
- `rules_oci` 做容器(Stage 1b 起)。

**没借**(原因):
- `archive_override` + 内网镜像 —— 我们没有内网 CI,直接 BCR 即可。
- `bazel/rust/patches/` 预先打 patch —— 撞痛了再打。
- public alias surface(`@cytoderm_foundation//bazel/rust:*`)—— 无下游消费者。
- `idl/` 顶层目录 —— 无跨仓 IDL 消费者;proto 放服务自己的 crate。
- `cytoderm-governance` Python 模块 —— 过度;`make` + shell 就够。
- `tools/build-helper/check_*.py` 移植 —— clippy + grep 覆盖了。
- `tools/multitool/` 预置 —— `pre-commit` 框架自己管工具。
- `LICENSES/`、`CODEOWNERS`、`SECURITY.md`、独立 `AGENTS.md` / `CLAUDE.md` / `ARCHITECTURE.md` / `CONTRIBUTING.md` / `CHANGELOG.md` —— 都先并入 `README.md` + `LICENSE`。
- 多架构 CI 矩阵 / `cosign` / `syft` SBOM —— 单人博客;Stage 4 上线打磨时再评估。
- Linear key PR 标题、双语 PR 描述、`release/*` / `freeze/*` 分支 —— 单人维护。
- `--workspace_status_command` + `githooks/check-config.sh` —— 还不需要工作区戳。
- 全源文件 license header 强制 —— 一个 MIT `LICENSE` 就够。

## 13. 参考资料

- `~/Agent-Helper/cytoderm-intern/cytoderm-foundation` —— north-star,Bazel/Rust/Make/pre-commit 约定来源,我们自助餐式取用。
- `~/Agent-Helper/cytoderm-intern/cytoderm-foundation/local_docs/rules-rs-vs-crate-universe-foundation.md` —— 锚定我们构建系统选型的关键文档。
- `github.com/jackfiled/YaeBlog`(rrricardo.top)—— **C#/Blazor Server 同形态实现**:动态 SSR + Markdig + Tailwind + 腾讯云 CCR + 备案过的 .top 域名。Stage 1b 部署形态最接近的活样本。
- `github.com/floation-cutie/bazel-template` —— 仅参考(用 `rules_rs` + Bazel 9;我们有意分叉)。
- `github.com/kcking/implfuture.dev` + `implfuture.dev/blog/rewriting-the-modern-web-in-rust` —— 全栈 Rust + Bazel + Yew + SSR + AWS。我们去掉 Yew,构建思路借鉴。
- `implfuture.dev/blog/building-a-blog-like-its-2022` —— 同作者更早的 hybrid(Rust → WASM 库被 .tsx/.mdx 引用)。对照点,我们走 all-Rust SSR。
- `mmapped.blog/posts/17-scaling-rust-builds-with-bazel` —— 渐进迁移 + IDE 保留 Cargo。
- `bazelbuild.github.io/rules_rust/` —— rules_rust 文档。
- `book.goose.rs` —— Goose 压测书。
- `howtocodeit.com/guides/master-hexagonal-architecture-in-rust` —— Rust 六边形教程。

## 14. Stage 0 scaffold 计划

scaffold 策略是**手工 + cherry-pick + reference**。我们有意不把 `cargo generate floation-cutie/rust-template` 作为主工具,因为它只覆盖约 10% 的 scaffold 需求(Cargo 侧配置),并且完全不了解 Bazel;剩下约 90%(所有 Bazel 相关内容、per-crate 结构、frontend/e2e/ops/content 布局)都在它的作用域之外。

### 14.1 文件来源映射

| 文件 / 区域 | 来源 |
|---|---|
| `rustfmt.toml`、`deny.toml`、`.typos.toml`(由 `_typos.toml` 重命名)、`cliff.toml`(Stage 4 用) | 从 `~/Rust/geek_bootcamp/rust-template/` **cp** |
| `LICENSE` | MIT plaintext |
| `.gitignore` | 手工(target/、bazel-*、.bazelrc.user、node_modules/、.pnpm-store/、.cache/) |
| `MODULE.bazel` | **参考** `cytoderm-foundation/MODULE.bazel`;删除 prost/zenoh/RK3588/intranet-mirror 段;保留 `rules_rust 0.69.0` + `crate_universe` block |
| `bazel/rust/cargo-bazel-lock.json` | 初始为空;第一个 `Cargo.toml` 后由 `bazel sync --only=blog_crates` 填充 |
| `.bazelrc`(dev/release/ci) | **参考** `cytoderm-foundation/.bazelrc`;删除 C++/RK3588/linux-arm64 ld.bfd;保留 `--reuse_sandbox_directories`、`--incompatible_strict_action_env`、`try-import .bazelrc.user` |
| `.bazelversion`(`8.6.0`) | 手工一行 |
| `Cargo.toml`(workspace + `[workspace.dependencies]` + `[profile.dev] line-tables-only`) | 手工;结构参考 `cytoderm-foundation/Cargo.toml` |
| 根 `BUILD.bazel` + per-crate `BUILD.bazel` | 手工;最小 `rust_library`/`rust_binary`/`rust_test` 声明 |
| `Makefile` | **参考** `cytoderm-foundation/Makefile`;**删除** `CYTODERM_GOVERNANCE` 调用、`check-toolchain`、`check-rust-generated-files`、`check-audio-aec-boundary`、`static-analysis`、`proto-go-connectors`、`tidy*`、`gen-compdb` |
| `.pre-commit-config.yaml`、`.pre-push-config.yaml` | 从 rust-template 的 `.pre-commit-config.yaml` 起步;加入 `bazel-buildifier`、`toml-format`(taplo)、`typos`;拆成 cytoderm-foundation 的两阶段 pre-commit / pre-push 策略 |
| `.ci/hooks/*.sh`(`rust-pre-commit.sh`、`rust-pre-push.sh`、`buildifier-pre-commit.sh`、`typos-pre-push.sh`、`hook_runtime.sh`) | **参考** `cytoderm-foundation/.cytoderm-style/.ci/hooks/`;做 Rust-only 版本,删除 C++/Go/Python hooks |
| `.github/workflows/ci.yml`(`check` + `build-test`) | 手工;形态接近 rust-template `build.yml`,但每个 job 调 `make check` / `make build` |
| `.github/workflows/nightly.yml`(`cargo audit` + `cargo deny check advisories`) | 手工 |
| `crates/*/Cargo.toml` + `src/lib.rs`(或 `main.rs`) | `cargo new --lib crates/<name>`,然后改写 `Cargo.toml`,用 `dep.workspace = true` |
| `crates/*/BUILD.bazel` | 手工;每个 crate 一个 `rust_library`(或 `rust_binary`) + 一个 `rust_test` |
| `content/drafts/`、`content/posts/`、`content/assets/` | 手工;三篇 seed posts 是 Stage 1a 内容(不是 Stage 0) |
| `frontend/{package.json,pnpm-lock.yaml,tailwind.config.ts,input.css}` | Stage 1a;Stage 0 只建空目录 |
| `e2e/{package.json,playwright.config.ts}` | Stage 1a;Stage 0 只建空目录 |
| `ops/README.md` | 手工占位;真实内容在 Stage 1b |

### 14.2 Commit 顺序

七个 commit。从 #4 开始,每个 commit 都必须保持 `make fbuild` green。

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

commit 7 之后,Stage 0 完成标准成立:`make fbuild` green、`pre-commit run -a` 两个阶段通过、`bazel test //...` 通过、rust-analyzer 可用。随后进入 Stage 1a。

### 14.3 拒绝的 scaffold 替代方案

| 方案 | 拒绝原因 |
|---|---|
| `cargo generate floation-cutie/rust-template` 作为主路径 | 单 crate 模板,没有 Bazel awareness;约 90% 需求在范围外 |
| 自定义 cargo-generate Bazel-aware 模板 | 模板 ROI 需要 N > 1 次复用;这个就是唯一项目 |
| `cp -r ~/Agent-Helper/bazel-template/* .` 再删 | bazel-template 使用 `rules_rs` + Bazel 9 + Rust 1.75 —— 三项都已决定不用;修改量比重写还大 |
| `crates/tooling/scaffold/` Rust binary | 鸡生蛋:需要 Bazel + Rust 先工作,才能构建用来 bootstrap Bazel + Rust 的 scaffolder |
| 一个长 `bootstrap.sh` 里塞 heredoc | 维护痛苦,没有逐步 git log 叙事;也丢掉教学用 commit sequence |

---

**下一步:** Stage 0 scaffold 已启动。备案前仍需确定具体域名前缀;其余默认值已锁定。
