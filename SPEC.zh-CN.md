# Rust Blog —— 产品需求与技术规格说明书

**当前进度** · Stage 1b 内网自动发布已在 Flexus L 验证。完成 §7 上线前检查前，保持公网访问关闭。[内网发布指南](ops/deploy/README.md) · [本地运行](README.md)
**负责人:** floation-cutie(唯一维护者)
**工作目录:** `/home/cutie/Agent-Helper/rust-blog`
**目标读者:** 全球程序员，尤其是 Rust 开发者

**v0.6 → v0.7**
- Stage 1a 已完成。Stage 1b 明确了在华为云中国大陆区域首次上线的流程，涵盖提交验证、部署和回滚（§4.9–4.10、§7）。

**v0.5 → v0.6 变化:**
- Stage 0 标记为**已完成**:Bazel/Cargo workspace、Make 入口、校验 hooks、GitHub Actions、crate 骨架以及 content/frontend/e2e/ops 空壳都已经落地。
- 当前里程碑从“搭 scaffold”切到 **Stage 1a localhost MVP**。
- §7 路线图更新:Stage 0 改为完成记录;Stage 1a 拆成按依赖顺序推进的工作流。
- 新增 **§14 —— Stage 1a 实施计划**:当前基线、约束、阶段顺序、风险控制和退出清单。
- 新增 `specs/architecture/stage-1a-hexagonal-monolith.md` 与 `specs/learning/database-selection.md`,作为 Stage 1a 计划的支撑文档。
- CI 表述澄清:Stage 0 CI 只有 `check` + `build-test`;Stage 1a 再补 `e2e` 与 `loadtest-smoke`。

**v0.4 → v0.5 变化:**
- Q5 已解决:评论使用 **Giscus**(砍掉自建评论支线;代价是大陆访问 GitHub 的 caveat —— 见 §9)。
- Stage 2 更新:移除“自建评论”,改为“接入 Giscus”。
- §5.2 微服务抽取候选:`comments` → `search`(因为评论现在交给 Giscus)。
- 当时新增了 **Stage 0 scaffold 细节**:文件来源映射 + 7 个 commit 顺序。v0.6 中它已被 §7 的 Stage 0 完成记录和 §14 的 Stage 1a 计划取代。
- 当时的 §7 Stage 0 checklist 带有来源标记(`⮕ rust-template`、`⮕ foundation`、`⮕ manual`);v0.6 已替换为完成记录。

**v0.3 → v0.4(沿用):**
- Stage 1 拆为 **Stage 1a(localhost-only MVP)** + **Stage 1b(国内云部署 + 备案)**。
- Crate fetcher 翻盘:**`@rules_rust//crate_universe`**(不是 `rules_rs`)。stars 811 vs 57、0.70.0 vs pre-1.0,成熟度差距决定。
- `rules_oci` 从 Stage 0 移到 Stage 1b。Stage 1a 只用 `bazel run`。
- 新增 §11 —— GitHub 免费托管边界。
- 部署目标按大陆读者重写:腾讯云/阿里云轻量 + CCR/ACR + 备案过的域名(YaeBlog 是参照样本)。
- 草稿放在 Git 忽略的 `content/drafts/`，正式文章放在 `content/posts/`。
- 新增 `crates/tooling/blog` CLI 规划(`new` / `publish`)。
- References 更新:加入 YaeBlog 与 implfuture「2022」。

---

## 1. 愿景

一个面向全球读者的个人博客，主要用英语分享 Rust 经验和编程思考。把这个项目作为**有意识的学习载体**，深入掌握 axum、rules_rust、Rust Web 框架与微服务架构。以 Bazel monorepo 方式管理,具备产品级 CI/CD、E2E、压测与可观测性。localhost-first;等 Stage 1a 稳定后,通过备案过的域名在国内云上公开发布。

## 2. 目标与非目标

### 目标
- **G1.** 阅读带代码高亮的技术文章，支持暗色模式、按时间和标签浏览（Stage 1a）、RSS/Atom 订阅，以及可容错的全文搜索（Stage 2）。
- **G2.** Bazel monorepo,hermetic、可缓存、增量构建。
- **G3.** 六边形分层(domain / application / adapter)—— 高内聚低耦合。
- **G4.** 现代 E2E(Playwright)+ 压测(Goose)是 CI 一等公民。
- **G5.** 面向微服务:先单体;边界清晰,后续抽取是机械重构。
- **G6.** 第一天就有可观测性。
- **G7.** 在中国大陆使用已完成 ICP 备案的自定义域名，通过 HTTPS 提供博客服务。Stage 3 再评估 CDN（§4.10）。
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
| Rust toolchain | edition **2024**、version **1.96.0** | `MODULE.bazel` 与 `Cargo.toml` 同时固定 |
| BUILD 文件名 | **`BUILD.bazel`** | foundation 约定 |
| `aspect_rules_js` + pnpm | Tailwind CLI + Playwright | Stage 1a 起 |
| `rules_lint` | clippy + buildifier | Stage 0 起 |
| `bazel_lib`(aspect-bazel-lib) | 3.2.2 | 按需 |
| `rules_oci` | **2.3.5** | 构建 Linux/amd64 镜像和 Docker 归档（Stage 1b） |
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
- `resolver = "2"`。
- `[workspace.package]`:`edition = "2024"`、`rust-version = "1.96.0"`、`license = "MIT"`。
- `[workspace.dependencies]` 集中版本;成员用 `dep.workspace = true`。
- `[profile.dev] debug = "line-tables-only"`(保留 file:line backtrace,`target/` 减 50–70%)。
- `[profile.release]` 默认 + `lto = "thin"`、`codegen-units = 1`、`strip = "symbols"`。

#### 4.1.3 `.bazelrc` 骨架
- `common --enable_platform_specific_config`
- `common --incompatible_strict_action_env=true`
- `build --reuse_sandbox_directories`、`test --reuse_sandbox_directories`
- `--config=dev`:本地 spawn/test/run 策略
- `--config=release`:opt + strip + function-sections + gc-sections(Stage 1b)
- `--config=image` 使用 release 配置，通过 Zig 链接 Linux/amd64 二进制文件。Tailwind 在构建主机上运行。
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

下文描述当前流程。§4.14 计划中的文章独立发布将复用这里的渲染器。

- 私人草稿保存在 `content/drafts/`，保留 Git 忽略规则和提交、推送检查。预览和转稿仍支持 `~/.local/share/rust-blog/drafts/` 中的旧稿。两个目录中存在同名草稿时停止操作。发布构建只读取 `content/posts/*.md`。
- frontmatter:`title`、`slug`、`date`、`tags`、`summary`(不再需要 `draft` 字段,目录决定状态)。
- 构建期 Rust 二进制 `crates/content-build` 解析 + 渲染(comrak + syntect),产出索引(`content.index.bin`,bincode)+ 每篇 HTML 片段。Bazel `run_binary` 包一层确保缓存精确。
- `web-server` 启动时一次性加载正式文章索引。独立的 `crates/tooling/blog` 本机预览程序用 `notify` 监听变更并复用渲染器。只有显式执行 `make preview SLUG=...` 才读取指定的一篇草稿。草稿使用随机的本地地址，不进入文章目录或订阅源。
- 本地 Rust 工具通过 `make new SLUG=...` 创建私人草稿。手动执行 `make publish SLUG=...` 后，工具校验内容、写入本地日期，再将独立副本放入 `content/posts/`。原稿保留，不覆盖已有文章，也不触发 Git 或部署。

### 4.5 数据库与存储
- **Postgres 17** 保留在开发和 CI 环境中做迁移测试。Stage 1b 从内存读取编译好的文章，待功能需要持久化写入时再评估生产数据库（Q2）。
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
| `make repin` | 0 | `CARGO_BAZEL_REPIN=1 bazel mod show_repo @blog_crates` |
| `make hooks-install` | 0 | 装 pre-commit + pre-push |
| `make e2e` | 1a | 运行 `//e2e:playwright`，由 Playwright 管理本地服务 |
| `make db-test` | 1a | 在临时 PostgreSQL 17 容器中测试迁移和文章阅读计数 |
| `make loadtest` | 1a | `bazel run //crates/loadtest:goose_bin -- "$PWD/loadtest.html"` |
| `make image` | **1b** | 使用 `--config=image` 构建 `//crates/web-server:image`，生成镜像摘要和 Docker 归档。 |
| `make image-test` | **1b** | 构建镜像并加载到 Docker，独立运行并验证服务（§4.10）。 |
| `make deploy-test` | **1b** | 通过回环地址验证独立镜像、本地仓库、HTTPS 和回滚。 |
| `make deploy` | **1b** | 按 `BLOG_IMAGE` 指定的摘要在回环地址部署并验证，失败则恢复上一版可用镜像（§4.9）。 |

不引入 `cytoderm-governance` Python 模块。不做 env 透传 harness —— 单人开发直接改 Makefile 或 `.bazelrc.user`。

### 4.9 CI/CD(GitHub Actions)

**验证**由 `ci.yml` 执行，使用仅监听回环地址的临时镜像仓库。

面向 `master` 的 PR 和推送均先由 `changes` 检查草稿历史和完整的 Git 变更范围。仅修改普通文章文件时，`content-test` 通过 `make content-test` 暂存内容包并启动本机服务，检查阅读路径、标签和 RSS。完整流程和手动运行执行以下四项检查。兼容性与恢复策略见 §4.14。
1. `check` 在 Linux x86_64 上运行 `make check`。
2. `build-test` 依次运行 `make content-bundle`、`make build`、`make db-test` 和 `make deploy-test`，包括挂载配套内容包的测试。
3. `e2e` 安装 Chromium 并运行 `make e2e`。Playwright 在本机回环地址的 `18765` 和 `18766` 端口分别验证本地和公网 RSS 源地址。
4. `loadtest-smoke` 在临时本地端口运行 30 秒的 `make loadtest`，并上传 Goose 报告。

Stage 0 起还有 `nightly.yml`:
- `cargo audit`
- `cargo deny check advisories`

`rust-cache` 缓存 Rust 依赖，`actions/cache` 保存固定版本的 Cargo 工具。Bazel 任务缓存 Bazelisk、磁盘构建结果和下载的外部仓库。

并发:`concurrency: { group: ci-${{ github.ref }}, cancel-in-progress: true }`。

**Stage 1b** 在 `ci.yml` 结束后触发 `image-and-deploy.yml`。推送镜像需要设置 `SWR_PUBLISH_ENABLED=true`。内网预览先手动部署并验证，再启用主机上的 `rust-blog-poll.timer`。保持 `PRIVATE_DEPLOY_ENABLED` 未设置，该开关仅供备用的 SSH 部署方式使用。两种方式只启用一种。

1. **选定提交。** 检查 [`workflow_run`](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#workflow_run) 事件，仅接受本仓库当前 `master` 上由 push 触发且成功的 CI 运行。`changes` 和所选流程的全部必需检查须在本次运行中通过，检出该次运行的 `head_sha`。PR 和手动触发的 CI 均不得发布。以下步骤描述默认的完整发布流程。
2. **打包及验证。** 运行 `make image-test` 测试 Linux/amd64 镜像。镜像包含二进制文件、运行库、`content/published_posts/`（索引和 HTML）与 `frontend/blog.css`。以非 root 用户和只读文件系统运行服务，不挂载任何目录，也不依赖数据库，执行 §4.10 的检查。
3. **推送镜像。** 用 `//crates/web-server:image_push` 将通过验证的镜像推送至 [SWR 私有仓库](https://support.huaweicloud.com/usermanual-swr/swr_01_0011.html)，记录提交 SHA 和不可变的镜像摘要。CI 拥有推送权限，主机仅有拉取权限。
4. **部署与恢复。** 部署独立于 CI 串行执行。主机核对 `master` 最新提交对应的公开 Actions 运行和 SWR 推送步骤，从已验证的私有仓库解析提交标签并按摘要拉取镜像。切换镜像前再次核对最新提交。主机脚本和仅监听回环地址的 Compose 配置保持固定。核对运行中的镜像并重新执行 HTTPS 冒烟测试。失败时恢复上一版镜像摘要和备案号并再次验证。首次发布失败则保持站点下线。开放公网访问前须通过 §7 的上线前检查。

**Stage 2+** 真要切版本时再加 `release.yml`(tag push 触发)。

不做多架构矩阵。不要 `release/*` / `freeze/*` 分支。Stage 1b 不做 cosign/SBOM —— Stage 4 公开上线时再评估。

### 4.10 部署与托管

**Stage 1a:** 不部署。`bazel run //crates/web-server:bin`,浏览器 `http://localhost:8080`。

**Stage 1b** 使用华为云北京四的 Flexus L 实例和容器镜像服务（SWR）私有仓库。实例配置为 2 核、2 GB 内存、40 GB 磁盘、2 Mbps 带宽、每月 100 GB 流量。

| 阶段 | 形态 |
|---|---|
| Stage 1b | 用 Docker Compose 在同一台主机上运行 Caddy 和预构建的 Rust 应用。只有 Caddy 对外开放 Web 端口（80 和 443）。 |
| Stage 2 | 会话或审计日志等功能需要持久化时，根据内存和备份需求比较同机 Postgres 与托管 RDS。 |
| Stage 3+ | 前面套 **腾讯 EdgeOne** 或 **阿里云 DCDN** 做 CDN + WAF |
| 海内外回退 | Stage 4 若有国际读者,自己再发一份套 Cloudflare 的副本 |

在 CI 中构建，为线上请求留出内存。在实例上实测延迟和带宽，监控月流量，限制日志和镜像占用的磁盘空间。保留当前镜像和上一版可用镜像，便于回滚。

**运行配置与冒烟测试**

- `BLOG_BIND_ADDR` 和 `BLOG_PORT` 默认分别为 `127.0.0.1` 和 `8080`。在 Compose 私有网络中监听 `0.0.0.0:8080`，同时配置公网源地址。Caddy 负责 HTTPS，阻止公网访问 `/metrics`。
- 生产环境将 `BLOG_PUBLIC_ORIGIN` 设为 `https://<domain>`。验证 RSS 频道链接、订阅源自身链接、文章链接和 GUID 均使用该源地址。本地测试继续回退到实际监听地址和临时端口。
- 备案获批前将 `BLOG_ICP_NUMBER` 留空。配置后验证首页页脚居中的备案号链接指向工信部。定时任务和 SSH 部署都从 `~/.config/rust-blog/icp-number` 读取备案号。镜像未变时，定时任务也会应用备案号变更。回滚时恢复上一版镜像对应的备案号。
- 独立运行镜像，检查 `/healthz`、`/`、一篇已发布文章、`/static/blog.css`、`/rss.xml` 和内部指标。启动 Caddy 后通过 HTTPS 复测阅读流程，确认代理阻止访问 `/metrics`。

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
- 备案材料和个人信息截图保存在仓库外。中国大陆上线须遵循[工信部《非经营性互联网信息服务备案管理办法》第五条和第十三条](https://www.miit.gov.cn/gyhxxhb/jgsj/cyzcyfgs/bmgz/xxtxl/art/2024/art_84a0cfa0ebd049bbbe751dca9a008e56.html)，按 §7 清单核验。

### 4.13 文章阅读、标签导航与搜索

#### Stage 1a —— 按主题浏览

- 参考 Ralf Jung 的技术文章排版。正文采用宽度适中的单栏布局，标题层级清晰，日期和可点击的标签放在标题附近。手机上较宽的代码块可独立横向滚动。
- 首页 `/` 按发布时间从新到旧列出文章，展示标题、日期、摘要和可点击的标签。主导航提供 **Tags** 入口。
- `/tags` 按发布时间从新到旧列出已发布文章，每篇只显示一次，包含日期、标题链接和全部标签。**All** 显示文章总数，每个标签分别统计带有该标签的文章数。
- `/tags/:tag` 沿用同一紧凑列表和筛选链接，标明当前标签，仅展示精确匹配的文章。筛选后各项计数仍以全部已发布文章为准。点击 **All** 清除筛选。未知标签返回 404。
- 读者可以通过普通链接从文章进入标签页，再打开同一主题的其他文章。禁用 JavaScript 后这条路径仍可用。后续可按需增加年月归档和文末相关文章直链。
- 标签计数和文章列表使用同一份已发布内容索引。如果筛选开销增大，可在加载索引时为每个标签预先生成有序的文章 ID 列表，以列表长度作为计数。

#### Stage 2 —— 全站搜索与标签内搜索

- 提供可见的 GET 搜索表单，示例地址为 `/search?q=axum&tag=rust`。省略 `tag` 时搜索全站。从标签页搜索时保留当前标签，允许读者清除筛选。即使查询词触发纠错，标签筛选仍须精确匹配。没有结果时给出明确提示。
- 禁用 JavaScript 时仍可提交表单。启用 HTMX 后，等输入法完成组词、输入停顿 250–300 ms 再更新结果。按 `Ctrl+K` / `⌘K` 可聚焦搜索框。
- Bazel 构建内容时，从已发布的 Markdown 生成独立的 Tantivy 索引，以 slug 关联文章，和对应版本的内容索引一起发布。每份内容快照只打开一次搜索索引，两种索引同时切换（§4.14），普通页面请求不执行搜索。
- 索引覆盖标题、标签、摘要和正文纯文本，初始相对权重依次为 10、8、4、1。构建和查询时采用一致的中英文分词规则，用中英混排的样例评估 `tantivy-jieba`。
- 优先精确匹配词项，输入时支持前缀匹配。两者都未命中时，仅对至少四个拉丁字母的查询词使用 `FuzzyTermQuery` 匹配标题和标签，允许一次编辑，相邻字母互换计一次。限制搜索并发，返回前 10 条结果。根据相关性和延迟测试调整这些初始参数。

### 4.14 文章独立发布与热更新（计划中）

**示例。** 修正 `content/posts/axum-state.md` 中的一个错字，评审并合并 PR。新内容生效后，读者下次请求就能看到修改，应用镜像、容器和服务进程保持不变。保存文件或执行 `make publish` 仍然只影响作者的本地工作区。

#### 发布产物

| 发布对象 | 输入 | 产物 |
|---|---|---|
| 程序 | Rust、Askama 模板、CSS 和运行时依赖 | 私有 SWR 中按摘要标识的 Linux/amd64 镜像。文章从镜像中移出。 |
| 文章 | 同一提交中 Git 跟踪的全部 `content/posts/*.md` | 由 `bazel build //content:published` 生成完整、不可变的快照。撤回的文章在下一版快照中消失。 |

Git 中的 Markdown 是文章原稿。内容包包含 `content.index.bin`、每个 slug 对应的 HTML 片段和 `manifest.json`。清单记录来源提交、格式版本，以及每个数据文件的路径、大小和 SHA-256。草稿、Markdown 源文件和凭证均不入包。服务端须声明可读取的格式版本。

#### 内容包格式 v1

- [`make content-bundle`](README.md#build-a-content-bundle) 核对 Git 跟踪的文章集合，生成可重复构建的未压缩 tar 包，最大 128 MiB。依次写入紧凑的 UTF-8 `manifest.json`（最大 1 MiB）、`content.index.bin`（最大 16 MiB）和按索引顺序排列的 HTML 文件。只收录普通文件，使用固定的 GNU 文件头，权限为 0644，UID、GID 和修改时间均为零。
- 清单包含 `format_version`（1）、`source_commit`（40 位小写十六进制）和按包内数据文件顺序排列的 `files`。每条记录包含 `path`、以字节为单位的 `size` 和小写十六进制的 `sha256`。发布标识为整个 tar 包的 SHA-256，覆盖清单本身，传输时须保持字节不变。
- 独立工具在暂存前核对预期的发布标识和提交号。只有主机负责切换 `current`。服务端的挂载模式支持 v1，在启动和候选版本变更时复核清单的规范编码、文件集合、文章索引及重建的 tar 摘要。读者请求直接读取内存中的文章。固定目录沿用原有格式。

#### 如何选择发布流程

[发布工作流](ops/deploy/README.md#post-releases) 默认在完整流程中推送整镜像，仅改文章则上传预览包，线上内容保持不变。启用 `POST_RELEASES_ENABLED=true` 后，先配对发布经过验证的应用镜像和内容包，后续仅改文章时复用兼容镜像。若推送时缺少可复用的发布记录，则运行完整 CI。主机接收端就绪前保持此开关关闭。

- 检查完整变更范围，重命名时同时检查新旧路径。仅当全部变更都限于匹配 `content/posts/*.md` 的普通文件，才走文章流程。保留草稿提交历史检查，验证元数据、slug 唯一性、渲染、索引一致性和阅读路由，覆盖标签与 RSS。CI 和发布阶段均跳过镜像构建，包括 `make deploy-test` 内部的镜像构建。
- 程序改动、混合改动、无法确定比较基线或格式不兼容时，运行 §4.9 的全部四项检查。以只读方式挂载配套快照测试新镜像，二者配对发布。在主机支持两条流程前，沿用当前的整镜像发布方式。
- PR 只做验证。发布仅接受本仓库当前 `master` 上由 push 触发且成功的运行，核对提交 SHA 和对应流程的每一项必需检查。将内容包摘要与已测试的镜像摘要配对。只有镜像构建输入仍然一致时才可复用旧镜像。若之前的程序更新失败或跳过，回到完整发布流程。被跳过的任务不能作为发布成功的依据。

首版通过 [GitHub Actions 制品](https://docs.github.com/en/rest/actions/artifacts) 分发，按发布成功的运行记录、制品 ID 和摘要定位内容包。主机保留已验证的副本，确保制品过期后仍能重启和回滚。后续可选用华为云 OBS 分发。

#### Flexus L 上的生效与恢复流程

1. **主机接收。** 首版沿用五分钟定时检查，通过部署锁串行处理更新。核对当前 `master` SHA 对应的制品上传成功记录。若同时发布新镜像，还须确认 SWR 推送成功。仓库私有化时，在主机上配置仅限本仓库的内容和 Actions 只读权限。凭证不得进入镜像、快照或日志。
2. **加载前校验。** 使用可信运行记录中的摘要校验压缩包，解压到有大小上限的新目录。拒绝越界路径、链接、缺失或多余的文件、无效元数据、校验失败或格式不兼容的内容。激活前再次核对镜像摘要和分支最新提交。校验失败时保持当前版本不变。
3. **后台加载。** 将内容父目录只读挂载到容器，目录中包含不可变的 `releases/<digest>/` 和指针 `current`。主机原子替换指针。`web-server` 中的单个后台任务独立于 HTTP 请求检查指针，每次只解析一次目标目录，在请求处理线程之外加载完整文章目录。切换前若目标已变化，丢弃过时的候选版本。
4. **内存切换。** 每个请求从头到尾持有同一份共享的只读快照。加锁期间只替换文章目录的引用，执行 I/O、渲染或异步等待前须释放锁。已开始的请求继续使用旧版本。后续请求中的首页、文章、标签计数和列表、RSS 都读取新版本。保留路由和请求计数器，更新文章数量指标，仅向主机报告已加载的摘要。生产环境不提供草稿路由，也不强制读者刷新浏览器。
5. **确认或恢复。** 在限定时间内确认服务加载的摘要与预期一致，再通过内网 HTTPS 验证受影响的路由。将验证通过的镜像摘要、内容摘要和备案号一起记录。加载被拒绝、超时或路由检查失败时，恢复并验证旧指针和内存快照。若镜像或备案号也有变化，一并恢复。避免反复激活同一个已被拒绝的版本。

主机保留最近两个验证通过的版本。重启时先恢复上一次确认的版本组合，再处理待发布的内容。制品过期或网络中断只会推迟更新，当前版本继续运行。首次发布失败时保持离线。首次拆分部署时从同一提交生成镜像和外部快照，在内网验证后再启用自动更新。

#### 启用热更新前的验收

通过 `make posts-test` 在本地用临时内容包、只读挂载和 Caddy 内网 HTTPS
演练[配对发布接收程序](ops/deploy/README.md#test-the-paired-receiver-locally)。
可选的 8444 端口项目使用独立的部署锁和恢复记录。完成下述主机实测前，保持定时器关闭。

上线前及热更新路径变动后执行以下验收。日常文章 CI 保持轻量。现有 `make loadtest` 冒烟测试只运行 30 秒，限速 10 RPS，无法证明性能持平。

- **正确性。** 在并发访问下发布、修改并撤回文章。每次核对首页、文章、标签计数、标签页和 RSS。撤回后，原文章地址和仅该文章使用的标签地址应返回 404。确认容器 ID 和服务进程 PID 保持不变。演练内容包截断、格式不兼容、下载期间出现新提交、探测失败及激活期间重启。
- **对照实验。** 在同一台 2 核 2 GB 的内网主机上，交替运行现有整镜像版和候选版，至少完成五组配对测试。保持发布配置、预热方式、文章规模和请求比例一致。每轮经 Caddy 访问相同的阅读路由，以 100 RPS 持续 10 分钟。分别测试稳定流量和反复切换等量内容快照的情况。将每次切换前后合计 10 秒的窗口与对照组相同时段单独比较。
- **测量指标。** 按路由报告 p95 和 p99，并记录每秒成功请求数、错误、CPU、常驻内存峰值、主机最低可用内存和生效耗时。内存采样要覆盖新旧快照共存的阶段。

稳定流量和切换窗口分别按下表验收，并报告各轮结果的波动范围。即使结果落在对照范围内，只要每组配对都复现相同的退化，就暂停启用。结果不明确时须先复测，才能判断性能是否持平。

| 指标 | 通过条件 |
|---|---|
| 延迟 | 各路由 p95 低于 200 ms。分别比较 p95 和 p99，候选版各轮的中位数均不得高于对照组对应指标的最大值。 |
| 吞吐量与正确性 | 每秒成功请求数的中位数不低于对照组的最低值。不得出现非预期错误或同一响应混用两个版本的数据。 |
| 内存 | 多次切换后不得出现内存耗尽导致的进程终止或内存持续增长。验证最大测试文章集仍为下一次热更新和主机上的其他服务留有足够内存。 |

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
- v1 单体由 `web-server` 将 `web-api` 和 `application` 接到内存中的文章目录。需要持久化写入时再接入 `adapters/postgres`。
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
│   ├── web-server/            # 单体入口及 Stage 1b 的 image 和 image_push 目标
│   ├── worker/                # Stage 2
│   ├── content-build/         # 构建期 markdown → HTML 索引
│   ├── tooling/
│   │   └── blog/              # CLI:new / publish(Stage 1a 末或 Stage 2)
│   ├── testkit/
│   └── loadtest/              # goose
│
├── content/
│   ├── drafts/                # Git 忽略的私人 Markdown 草稿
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
│   ├── deploy/                # Compose、Caddy 配置及回滚脚本（Stage 1b）
│   └── grafana/               # 看板 + 告警(Stage 2)
│
├── bazel/
│   ├── preset.bazelrc
│   ├── ci.bazelrc
│   └── rust/
│       ├── BUILD.bazel
│       └── cargo-bazel-lock.json   # crate_universe 锁文件
│
├── .ci/
│   └── hooks/                 # pre-commit/pre-push 脚本(只关心 Rust)
│
└── .github/workflows/         # Stage 0/1a:ci.yml、nightly.yml。Stage 1b 加 image-and-deploy.yml
```

**与 foundation 相比砍掉**(仅为跨仓 / 多团队而存在):`idl/`、`LICENSES/`、`CODEOWNERS`、`SECURITY.md`、独立 `CHANGELOG.md`、独立 `AGENTS.md` / `CLAUDE.md` / `ARCHITECTURE.md` / `CONTRIBUTING.md`(都进 `README.md`)、`tools/build-helper/` Rust 移植、`tools/multitool/` 预置、`githooks/check-config.sh`。

## 7. 路线图

### Stage 0 —— 地基(已于 2026-05-22 完成)

scaffold 阶段已经完成。Stage 0 交付了 Stage 1a 可以继续往上搭的 monorepo 外壳:

- [x] Bazel/Cargo workspace:edition 2024、Rust 1.96.0、`rules_rust 0.69.0`、`crate_universe`、`aspect_rules_js`、`aspect_rules_lint`、`buildifier_prebuilt`、`bazel_lib`。
- [x] 根 `BUILD.bazel`、各 crate 的 `BUILD.bazel`、`bazel/rust/cargo-bazel-lock.json`。
- [x] crate 骨架:`domain`、`ports`、`application`、`web-api`、`web-server`、`worker`、`content-build`、`loadtest`、`testkit`、`tooling/blog`、`adapters/{postgres,sqlite,redis,object-store}`。
- [x] Cargo 与 Bazel 中已经体现六边形依赖方向:内圈 crate 不依赖 HTTP、SQL 或运行态 adapter。
- [x] `Makefile` 提供 `fix`、`check`、`build`、`build-local`、`fbuild`、`repin`、`hooks-install`、`e2e` 和 `loadtest`，并为 `image` 和 `deploy` 预留占位目标。
- [x] 本地校验 hooks:`.pre-commit-config.yaml`、`.pre-push-config.yaml`、`.ci/hooks/`。
- [x] GitHub Actions:`ci.yml` 包含 `check` + `build-test`,`nightly.yml` 做安全检查。
- [x] `content/{drafts,posts,assets}`、`frontend/`、`e2e/`、`ops/`、`specs/` 目录空壳。
- [x] `specs/` 知识库已开始沉淀,包含 Stage 1a 架构说明和数据库选型学习笔记。

**维护规则:** Stage 0 之后,每个 Stage 1a slice 都要保持 `make check`、`bazel build //...`、`bazel test //...` 可通过;如果某个 slice 明确采用红绿 TDD 步骤,红灯必须在同一 slice 内修回绿灯。

### Stage 1a —— 本地 MVP（已完成）

Stage 1a 的目标是把 scaffold 变成能在本地真正阅读的博客。支撑架构文档见 `specs/architecture/stage-1a-hexagonal-monolith.md`;数据库边界见 `specs/learning/database-selection.md`。

实施顺序:

1. **基线与边界守护**
   - [x] 功能开发前重跑 Stage 0 基线:`make check`、`make build-local`、`bazel test //...`。
   - [x] 保持依赖方向清楚:`domain` 和 `ports` 不依赖 HTTP、SQL、配置、async runtime 或 Bazel 细节。
   - 只有当 clippy/build metadata 抓不住真实边界回归时,再补一个小型依赖边界检查。

2. **内容与领域纵切**
   - [x] 把 Stage 0 的 `Post` slug/title stub 扩成 Stage 1a 读模型:`slug`、`title`、`date`、`tags`、`summary`、渲染 HTML 的路径/正文引用、RSS 需要的 canonical URL 数据。
   - [x] 定义应用层使用的 post catalog/repository port:`list_posts`、`get_post_by_slug`、`list_posts_by_tag`。
   - [x] 实现 `content-build`:解析 `content/posts/*.md` frontmatter,拒绝非法或重复 slug,用 `comrak` 渲染 Markdown,用 `syntect` 做代码高亮,输出确定性的 index 与单篇 HTML fragment。
   - [x] 在 `content/posts/` 增加三篇真实种子文章，发布时排除草稿。

3. **应用层与运行期内容 adapter**
   - [x] 在 `application` 中增加首页列表、文章详情、标签筛选、RSS feed 数据、health、metrics surface data 的 use cases。
   - [x] 由 `web-server` 作为组合根装配运行期 content-index repository。Stage 1a 的文章读取路径是 Git Markdown → 构建产物 → 内存/运行期 repository;不是数据库 CMS。
   - [x] `content-build` 只做构建期工具。运行期 crate 消费它生成的 artifacts,不反向依赖 builder 内部实现。

4. **HTTP、模板与本地 server**
   - [x] 用 axum router 替换 Stage 0 的 HTTP shell。
   - [x] 实现 `GET /`、`GET /posts/:slug`、`GET /tags`、`GET /tags/:tag`、`GET /rss.xml`、`GET /metrics`、`GET /healthz`。
   - [x] 增加 askama 模板:layout、首页、文章详情、标签页、RSS、错误响应。
   - [x] 通过 `aspect_rules_js` 构建 Tailwind v4。普通链接已覆盖阅读导航，按 §14.3 暂不引入 HTMX。
   - [x] `bazel run //crates/web-server:bin` 监听 `127.0.0.1:8080`,加载配置,初始化 tracing,挂载静态资源,并支持干净退出。

5. **数据库 adapter,但不把内容 DB-first**
   - [x] 增加 `ops/dev-compose.yaml` 启动本地 Postgres 17。
   - [x] 在 `adapters/postgres` 中加入第一条 `sqlx` migration,用于未来运行态状态(admin/session/audit 或轻量 metrics),并补集成测试路径。
   - [x] SQLite 只作为 feature-gated dev/CI smoke adapter;不要让它反向决定生产 schema。
   - [x] Stage 1a 不把文章正文迁进 Postgres。公开文章的 source of truth 仍是 Markdown。

6. **验证与 CI**
   - [x] 用 Playwright 覆盖首页 → 文章 → 标签 → 同主题文章、标签目录和 RSS。在移动端禁用 JavaScript 后复测阅读路径（§4.13）。
   - [x] 增加 Goose 30s localhost 冒烟。
   - [x] 本地命令稳定后,在 `ci.yml` 增加 `e2e` 与 `loadtest-smoke` jobs。
   - [x] 本机创建、预览并手动发布单篇草稿，保留独立的 Git 审核步骤。

**完成标准:** 浏览器打开 `http://localhost:8080`,看到三篇种子文章,能按 tag 导航,能阅读文章,能获取合法 RSS,`/metrics` 返回 Prometheus 格式。`make check`、`make build`、Playwright、Goose smoke 和 GitHub Actions 全绿。

### Stage 1b —— 中国大陆首次上线

预计投入约两周工程时间。域名和备案工作并行推进，实际上线日期取决于审批进度。

**实施顺序** · 每一步单独提交一个 PR

- [x] **1. 规格。** 选定 Flexus L 和 SWR（Q1），暂缓部署生产 Postgres（Q2），在中英文规格中明确发布验收条件。
- [x] **2. 运行配置。** 支持配置监听地址和公网源地址，测试本地默认行为与生产环境 RSS 链接（§4.10）。
- [x] **3. 容器镜像。** 增加 Bazel OCI 目标，在没有 PostgreSQL 的环境中独立运行 Linux 镜像并通过冒烟测试。
- [x] **4. 基础设施。** 已验证 `e8f89ab` 的 [CI 推送](https://github.com/floation-cutie/rust-blog/actions/runs/52280170522)、Flexus L 从 SWR 私有仓库按摘要拉取镜像和回环 HTTPS 访问。`make deploy-test` 通过 HTTPS 验证首次发布失败后服务下线，以及替换失败后恢复上一版摘要。
- [x] **5. 内网自动发布。** Flexus L 的定时任务每五分钟检查一次镜像发布结果（§4.9）。主机已自动部署[测试文章](https://github.com/floation-cutie/rust-blog/actions/runs/52329985419) `2f1e76e` 和[撤回文章的版本](https://github.com/floation-cutie/rust-blog/actions/runs/52334010892) `dcda184`。撤回前后均通过回环 HTTPS 核对了首页、文章、标签和 RSS。撤回后，测试文章和专用标签均返回 404。两次均为成功发布，故障恢复由第 4 步验证。

**开放公网访问前**

- [x] 注册域名 `wesleywang.top`（Q3）。
- [ ] 确认[域名实名认证信息](https://support.huaweicloud.com/prepare-icp/icp_02_0002.html)与个人备案负责人（Q7）一致。核对 [Flexus L 备案条件](https://support.huaweicloud.com/prepare-icp/icp_02_0003.html)，包括中国大陆区域和累计购买时长至少三个月（含续费）。
- [ ] 确认 ICP 备案已获批。在首页底部中央展示获批的备案号并链接至[工信部备案管理系统](https://beian.miit.gov.cn/)。先在内网验证页面上的链接。本地开发默认留空。
- [x] 使用本地 CA 和测试备案号在回环地址演练正式域名路由及 RSS 源地址（`make deploy-test`）。公网证书签发和外网可达性另行验收。
- [ ] 将已备案域名的 DNS 解析到实例，启用 Caddy 证书签发与 HTTP 到 HTTPS 的重定向。

**上线验收**

- [ ] 在中国大陆网络下无需 VPN 即可通过 HTTPS 访问，验证备案链接及首页 → 文章 → 标签的阅读流程。复测 §4.10 各项，记录部署的提交 SHA、镜像摘要和回滚演练结果。

**上线后** · 自网站开通之日起 30 日内完成[公安联网备案](https://support.huaweicloud.com/icp_faq/zh-cn_topic_0115816373.html)。

### 文章独立发布（§4.14，进行中）

保留 Stage 1b 的上线检查项。按以下顺序拆分为独立 PR。

- [x] 在 `web-server` 中实现并发读取下不可变文章快照的加载与切换。
- [x] 拆分应用镜像与只读挂载的文章目录，用 `make app-image-test` 验证二者配套运行。主机支持两条流程前，继续发布包含文章的整镜像。
- [x] 构建带版本的内容包，校验清单并测试异常输入的拒绝路径。
- [x] 拆分 CI 和发布流程。验证仅改文章时不构建镜像，混合改动时运行全部四项检查。
- [x] 在本地并发读取时演练接收程序，覆盖首次发布失败、撤回文章、确认失败和中断后的恢复。
- [ ] 在 Flexus L 内网演练首次部署、热更新和回滚。启用自动更新前附上 §4.14 的实测数据。

### Stage 2 —— 硬化(约 3 周)
- [ ] 管理员认证(axum-login + argon2)。
- [ ] **Giscus 接入**:在文章模板里放 `<script>` tag,匹配 dark/light 主题,评论容器加 `loading="lazy"`,为大陆读者加 footer fallback 文案(当 GitHub 不可达时提示)。
- [ ] 按 §4.13 实现进程内 Tantivy 搜索，提供全站和标签内搜索表单。
- [ ] 测试精确匹配、前缀匹配、中文查询和模糊匹配。使用种子文章时，`axmu` 在 `tag=rust` 下应找到 `axum-state`，在 `tag=bazel` 下不得返回该文章。验证清除筛选后恢复全站搜索。
- [ ] 完整 Playwright(导航、文章渲染、RSS、暗色切换;**测试里跳过 Giscus iframe**,因为依赖 GitHub 网络)。
- [ ] 用 Goose 以 100 RPS 持续压测 10 分钟，目标为 p95 低于 200 ms。对比纯浏览与混合负载（浏览、精确搜索、拼写错误查询），分别记录各路由的 p95 和进程峰值内存。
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
| ~~Q1~~ | ~~Stage 1b 托管方案~~ | **华为云 Flexus L + SWR 私有仓库**（§4.10）。已在北京四开通。 |
| ~~Q2~~ | ~~Stage 1b 生产数据库~~ | **暂缓部署。** 已发布的文章只需读取，CI 继续验证 PostgreSQL 迁移。 |
| ~~Q3~~ | **公网域名** | 已在阿里云注册 `wesleywang.top`。ICP 审批和启用 DNS 解析单独验收（§7）。 |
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
- 目标读者 → 全球程序员，文章以英文为主。
- 多架构 CI 矩阵、双语 PR 描述、`idl/` 目录 → 否。

## 9. 风险

| 风险 | 缓解 |
|---|---|
| Bazel + Rust 同时学的曲线 | Stage 0 投入工具链,不写业务。 |
| `crate_universe` 在非 root module 的 digest drift | foundation 已经踩过;真撞了上 foundation 的 PR #3866 patch。 |
| WSL2 磁盘 I/O 拖慢 Bazel | 仓库放 Linux fs(`~/`),不在 `/mnt/c/`。BuildBuddy + disk cache。 |
| `aspect_rules_js` 接 Playwright 初次易掉链子 | 镜像 Aspect 官方 example。 |
| **备案审批延期** | 审批期间继续内网测试，通过 §7 上线前检查后再开放公网访问。 |
| **Giscus 在大陆加载不稳定** | Giscus 会在每篇文章底部加载指向 `giscus.app` + `github.com` 的 iframe。从大陆访问可能慢或被阻断。缓解:`loading="lazy"`、footer fallback 文案(“如果评论区加载不出来,大概率需要科学上网”)、Stage 2 CSP `connect-src` / `frame-src` allow-list 包含两个域名。为了省掉自建评论的学习成本,接受这种降级。 |
| 云免费额度限额 | 预算告警;Stage 2 升配。 |
| 微服务过早拆 | Stage 3 只在确实有学习收益时做。 |
| Scope 蔓延 | 想加文件/检查/流程时,先问“这能在单人 monorepo 上阻止什么具体故障?” |

## 10. 约定

- **Commit:** Conventional Commits(`feat(web-api):`、`chore(ci):`、`build(bazel):`、`docs(spec):`)。
- **PR** 以 `master` 为目标分支，使用英文描述。合并时采用 rebase 和 squash。单人开发也可直接推送到 `master`。
- **Rust 风格:** rustfmt 默认 + clippy `pedantic`(去掉个别现实考量);CI 把 warning 当 error。
- **BUILD 文件:** `BUILD.bazel`。
- **Cargo 依赖:** 集中在 `[workspace.dependencies]`。
- **文档:** `SPEC.md` / `SPEC.zh-CN.md` 是 single source of truth。`README.md` 放 quickstart + 架构概要。

## 11. GitHub 免费托管边界

GitHub 给的免费东西(我们用):
- **GitHub Actions** —— CI 分钟(public repo 无限,private 2000 分钟/月)。
- **GHCR** 可作为后续镜像备份选项。Stage 1b 只使用 SWR 私有仓库。
- **GitHub Codespaces** —— 60 小时/月 2-core 云端 dev 环境(WSL2 磁盘 I/O 慢时备用)。

GitHub **不**提供(我们接受花点小钱):
- 长驻容器运行时 —— GitHub 不托管运行中的 Rust HTTP 服务。
- GitHub Pages 能免费托管静态文件,但 **仅限静态** —— 我们走这条等于砍掉 axum / sqlx / `/metrics` / 动态特性。**不选。** 真把成本当主导约束时可以重新考虑,但那意味着放弃学习目标。

估算 Stage 1b 成本时，购买前核对 Flexus L 活动价与续费价、域名注册与续费、SWR 费用和超额流量费用。

## 12. 从 `cytoderm-foundation` 借了什么(没借什么)

**借了:**
- Bazel 8.6.0、rules_rust 0.69.0、Rust 1.96.0 edition 2024、`BUILD.bazel` 命名。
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

- 参考 Ralf Jung 的 [Ralf’s Ramblings](https://www.ralfj.de/blog/) 和 [Rust 技术文章](https://www.ralfj.de/blog/2024/08/14/places.html)，设计正文排版、文章摘要和代码示例。
- 参考 Simon Willison 的[标签目录](https://simonwillison.net/tags/)和 [Rust 标签页](https://simonwillison.net/tags/rust/)，设计标签计数、按时间浏览和标签内搜索。
- Stage 2 搜索实现参考 [Tantivy 模糊查询](https://docs.rs/tantivy/latest/tantivy/query/struct.FuzzyTermQuery.html)和 [HTMX 即时搜索](https://htmx.org/examples/active-search/)。
- `specs/architecture/stage-1a-hexagonal-monolith.md` —— Stage 1a 模块化单体边界图与依赖方向说明。
- `specs/learning/database-selection.md` —— 解释为什么 Stage 1a 让 Markdown 继续做文章源,同时准备 Postgres 但不把内容 DB-first。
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

## 14. Stage 1a 实施计划

Stage 1a 是第一个产品纵切:一个 localhost 进程、真实内容、真实 HTTP 页面,以及足够守住架构边界的测试。它**不是**部署阶段,不是微服务阶段,不是后台 CMS,也不是评论/搜索硬化阶段。

### 14.1 开发开始时的基线

Stage 0 留下的是有意很薄的 skeleton:

| 区域 | 当前状态 | Stage 1a 增量 |
|---|---|---|
| `domain` | `Post { slug, title }` + 基础单测 | 扩成公开文章读模型。 |
| `ports` | 同步 trait:`PostRepository::list_posts()` | 增加 slug 查询、tag 过滤、错误/result 语义。 |
| `application` | `BlogApplication<R>` 代理到 `PostRepository` | 增加首页、详情、标签、RSS、health、metrics 数据 use cases。 |
| `adapters/postgres` | 空 repository 实现 | 增加本地 Postgres 配置、第一条 migration、集成测试路径,但不把文章正文 DB-first。 |
| `adapters/sqlite` | 空 smoke 实现 | 只保留为 feature-gated dev/CI smoke。 |
| `content-build` | 只有输出文件名契约 | 解析 Markdown/frontmatter,输出确定性构建产物。 |
| `web-api` | health/service-name shell | 替换为 axum router、handlers、templates、response mapping。 |
| `web-server` | 打印 bootstrap message | 变成组合根,绑定 localhost `8080`。 |
| `frontend` / `e2e` | 空目录壳 | 增加 Tailwind/HTMX assets 与 Playwright 测试。 |
| `loadtest` | 30s smoke 常量 | 增加 Goose 冒烟,打本地 server。 |

这是一个好基线:依赖图方向已经对了,但几乎所有产品行为都还是 Stage 1a 的实现任务。

### 14.2 不可妥协的约束

- **localhost first:** 唯一运行目标是 `bazel run //crates/web-server:bin` 监听 `127.0.0.1:8080`。
- **Markdown 仍是 source of truth:** Stage 1a 的公开文章内容来自 Git-tracked Markdown,通过 `content-build` artifacts 服务。
- **Postgres 是准备项,不是中心:** Postgres adapter 要有第一条 migration 和测试,但 MVP 不能变成在线 CMS。
- **六边形方向必须保持:** `domain` 与 `ports` 保持纯净;`application` 不知道 axum/sqlx;`web-server` 负责装配具体实现。
- **不泄漏 Stage 1b:** 不做 `rules_oci`、registry、SSH deploy、HTTPS/Caddy。
- **不泄漏 Stage 2:** 不做 Giscus、管理员登录、Tantivy 搜索 UI、Sentry、CSP 硬化、100 RPS 压测目标。
- **可见纵切优先于铺满 stub:** 先让一条文章阅读路径完整可浏览,再补齐所有计划 endpoint。

### 14.3 工作切片

**Slice 1 —— 基线验证**
- 运行 `make check`、`make build-local`、`bazel test //...`。
- 任何失败都先记录为 Stage 1a blocker,再写功能代码。
- 验收:开始分支时 scaffold 状态明确为 known-good。

**Slice 2 —— Post 模型与 ports**
- 修改 `crates/domain/src/lib.rs`,建模 published post:slug、title、date、tags、summary、rendered-content reference。
- 修改 `crates/ports/src/lib.rs`,让调用方可以 list posts、按 slug 获取、按 tag 过滤。
- 修改 `crates/application/src/lib.rs`,暴露第一组 read use cases。
- 验收:单测覆盖非法 slug/date/tag 行为和 not-found 语义。

**Slice 3 —— 内容构建流水线**
- 在 `Cargo.toml` 和 Bazel crate deps 中加入 Markdown/frontmatter 相关依赖。
- 实现 `crates/content-build`:读取 `content/posts/*.md`,校验 metadata,确定性排序,渲染 Markdown 到 HTML fragments,写出 index。
- 增加三篇真实种子文章。
- 验收:一个 Bazel target 可以从种子文章确定性生成内容 artifacts。

**Slice 4 —— 运行期 content repository**
- 增加运行期 loader,启动时读取生成好的 index/fragments。
- 在 `web-server` 中把 loader 作为 post port 的具体实现装配进去。
- loader 与构建期 parser 保持分离,避免每次请求重新渲染 Markdown。
- 验收:application use cases 能通过同一套 port shape 返回三篇种子文章,未来 adapter 仍能替换。

**Slice 5 —— HTTP 页面与模板**
- 在 `web-api` 中为 `/`、`/posts/:slug`、`/tags`、`/tags/:tag`、`/rss.xml`、`/metrics`、`/healthz` 增加 axum 路由。
- 增加 askama templates 和 404/500 错误映射。
- 让 `web-server` 绑定 `127.0.0.1:8080`,初始化 tracing,服务静态资源。
- 禁用 JavaScript 后，读者仍能从首页打开文章，经标签页进入同主题的另一篇文章，再返回首页。

**Slice 6 —— 前端 assets**
- 在 `frontend/` 下加入 Tailwind v4,通过 `aspect_rules_js`/pnpm 接入 Bazel。
- HTMX 保持最小,只有在真实减少交互代码时才用。
- 如果不拖慢第一条阅读路径,顺手加入 dark-mode 样式。
- 验收:生成的 CSS 被本地 binary 正常服务;禁用 JavaScript 时页面仍可用。

**Slice 7 —— 数据库准备**
- 增加 `ops/dev-compose.yaml`,本地启动 Postgres 17。
- 增加 `sqlx` 设置和第一条 migration,用于非文章正文的运行态状态。
- 增加 Postgres 集成测试路径,用 tag 或文档说明,避免普通 fast check 变笨重。
- 验收:本地能启动 Postgres,adapter 测试证明 migration 与至少一个 repository 操作可用。

**Slice 8 —— E2E、压测冒烟与 CI**
- 在 `e2e/` 下增加 Playwright 配置与测试。
- 在 `crates/loadtest` 中增加 Goose smoke。
- 本地命令稳定后扩展 GitHub Actions:`e2e` 与 `loadtest-smoke`。
- 验收:CI 证明格式/ lint、Bazel build/test、浏览器 happy path、RSS 形态和 30s localhost smoke。

### 14.4 验收矩阵

| 能力 | 必需证据 |
|---|---|
| 本地浏览 | `http://localhost:8080` 展示首页和三篇文章。 |
| 路由 | `/posts/:slug`、`/tags`、`/tags/:tag`、`/rss.xml`、`/metrics`、`/healthz` 正确响应。 |
| 标签导航 | `/tags` 的计数与筛选后的列表一致。使用种子文章时，`/tags/rust` 依次列出 `axum-state` 和 `markdown-pipeline`，不包含 `bazel-inputs`。 |
| 内容正确性 | 非法 frontmatter 让构建失败;重复 slug 以确定方式失败。 |
| 架构 | `application` 只依赖 ports/domain;具体 adapter 在边缘装配。 |
| 可观测性 | `/metrics` 返回 Prometheus text format;请求日志走 tracing。 |
| 测试 | Unit + Bazel tests 通过;Playwright happy path 通过;Goose 30s smoke 通过。 |
| CI | `check`、`build-test`、`e2e`、`loadtest-smoke` jobs 全绿。 |

### 14.5 延后决策

| 延后项 | 何时再看 |
|---|---|
| 具体域名与 ICP 备案号 | Stage 1b 开放公网访问前（§7）。 |
| `rules_oci` 镜像 target 与 registry push | Stage 1b。 |
| 管理员认证、session、编辑 UI | Stage 2。 |
| Giscus 评论 | Stage 2。 |
| Tantivy 索引、模糊匹配与搜索界面 | Stage 2（§4.13）。 |
| tonic/prost 抽 `search` 服务 | Stage 3。 |
| 本地写作工具 | 已实现，与生产部署分离（§4.4）。 |

### 14.6 推荐 commit 顺序

Stage 0 的 commit 顺序有价值,因为 scaffold 同时涉及很多独立基础设施文件。Stage 1a 的 commit 顺序应该改成跟随产品纵切。某个 commit 如果变大可以继续拆,但顺序最好保持,并且每个提交点都要保持构建为绿。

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
           可选;只有手工内容流程在 Stage 1a 中形成摩擦时才做,否则移到 Stage 2。
```

从 commit 1 开始,每个 commit 都应该带上自己的聚焦测试或验证说明。`commit 11` 明确是可选项。

---

**下一步** · 在内网验证备案链接和正式域名配置。通过 §7 的上线前检查前，保持公网访问关闭。
