# Bazel 在本项目中的作用

## 状态

- Owner: floation-cutie
- Stage: Stage 0 已落地;Stage 1a 继续使用
- Last updated: 2026-05-16

## 目标

解释 Bazel 在 `rust-blog` 中承担什么职责,本仓库里的 Bazel 文件各自做什么,以及日常开发应该如何读写 Bazel target。

## 为什么这个项目使用 Bazel

这个项目不是只为了写一个最小 Rust Web 服务,而是把个人博客当成学习 Rust Web、工程化、微服务边界和部署链路的载体。Bazel 的价值主要在这些地方:

- **统一构建入口**:Rust crate、后续前端资源、E2E、压测、镜像构建都可以挂到同一套 target graph。
- **显式依赖关系**:每个 crate 的依赖要在 `BUILD.bazel` 里声明,这会逼迫模块边界清晰。
- **CI 与本地一致**:`make build` 和 GitHub Actions 都调用 Bazel,减少"本地能跑,CI 不能跑"。
- **缓存友好**:Bazel 能缓存分析和构建结果,后续 target 变多时收益更明显。
- **为 Stage 1b 留接口**:容器镜像和部署 target 以后会通过 `rules_oci` 接入,但 Stage 0/1a 暂不启用。

Cargo 仍然保留。当前策略是:

- `cargo fmt` / `cargo clippy` / `cargo deny` 负责 Rust 生态原生检查。
- Bazel 负责跨语言、跨工具、可组合的 build/test graph。
- `Makefile` 是人类入口,把 Cargo、Bazel 和格式工具串起来。

## 当前文件角色

| 文件 | 作用 |
| --- | --- |
| `.bazelversion` | 锁定 Bazel/Bazelisk 使用的 Bazel 版本。 |
| `.bazelrc` | 定义全局 Bazel 配置和 `dev` / `ci` / `release` profile。 |
| `MODULE.bazel` | Bzlmod 入口,声明 Bazel module、外部规则、Rust toolchain 和 Cargo crate 映射。 |
| `bazel/rust/cargo-bazel-lock.json` | `crate_universe` 生成的 Bazel 依赖锁文件。 |
| `crates/**/BUILD.bazel` | 每个 Rust crate 的 Bazel target 定义。 |
| `Makefile` | 日常命令入口,例如 `make build` 会调用 Bazel build/test。 |
| `.github/workflows/ci.yml` | CI 中运行 `make build`,间接执行 Bazel。 |

## 常用命令

```sh
# 构建所有 Bazel target
make build

# 本地开发 profile 构建和测试
make build-local

# 直接构建所有 target
bazel --batch build --config=ci //...

# 直接测试所有 target
bazel --batch test --config=ci //...

# 运行 Stage 1a 之后的 web server
bazel run //crates/web-server:bin

# 查看某个 target 的依赖
bazel query "deps(//crates/web-server:bin)"

# crate_universe 重新生成 Bazel Cargo lock
make repin
```

本项目默认通过 `Makefile` 设置 Bazel output root:

```make
BAZEL_OUTPUT_USER_ROOT ?= $(CURDIR)/.cache/bazel-out
```

这样 Bazel 缓存会落在仓库内的 `.cache/bazel-out`,便于 CI 和本地排障,同时 `.typos.toml` 与 Taplo hook 已排除 `.cache`。

## Label 语法

Bazel 用 label 定位 package 和 target。常见形式:

```text
//crates/domain:domain
//crates/web-server:bin
//...
@rules_rust//rust:defs.bzl
```

含义:

| 形式 | 含义 |
| --- | --- |
| `//crates/domain` | workspace 内的 Bazel package,对应有 `BUILD.bazel` 的目录。 |
| `:domain` | 当前 package 内名为 `domain` 的 target。 |
| `//crates/domain:domain` | 绝对 label,指向 `crates/domain/BUILD.bazel` 里的 `domain` target。 |
| `//...` | 当前 workspace 下所有 package。 |
| `@rules_rust//rust:defs.bzl` | 外部 repository `rules_rust` 中的 Starlark 文件。 |

约定:

- 文档和 CI 中优先写完整 label,例如 `//crates/web-server:bin`。
- 同一个 `BUILD.bazel` 内部引用可以写短 label,例如 `deps = [":web_server_lib"]`。
- 跨 crate 依赖必须写绝对 label,例如 `//crates/web-api:web_api`。

## BUILD.bazel 基本结构

一个库 crate 的最小结构:

```starlark
load("@rules_rust//rust:defs.bzl", "rust_library", "rust_test")

rust_library(
    name = "domain",
    srcs = ["src/lib.rs"],
    crate_name = "rust_blog_domain",
    edition = "2024",
    visibility = ["//visibility:public"],
)

rust_test(
    name = "tests",
    crate = ":domain",
)
```

一个包含 binary 的 crate:

```starlark
load("@rules_rust//rust:defs.bzl", "rust_binary", "rust_library", "rust_test")

rust_library(
    name = "web_server_lib",
    srcs = ["src/lib.rs"],
    crate_name = "rust_blog_web_server",
    edition = "2024",
    visibility = ["//visibility:public"],
    deps = ["//crates/web-api:web_api"],
)

rust_binary(
    name = "bin",
    srcs = ["src/main.rs"],
    crate_name = "rust_blog_web_server_bin",
    edition = "2024",
    deps = [":web_server_lib"],
)

rust_test(
    name = "tests",
    crate = ":web_server_lib",
)
```

字段含义:

| 字段 | 含义 |
| --- | --- |
| `name` | Bazel target 名称,组成 `//path:name`。 |
| `srcs` | 这个 target 的源码文件。 |
| `crate_name` | Rust 编译时的 crate 名,通常用下划线。 |
| `edition` | Rust edition,当前固定为 `2024`。 |
| `visibility` | 其他 package 是否能依赖该 target。 |
| `deps` | Bazel target 依赖列表。 |
| `crate` | `rust_test` 要测试的 `rust_library`。 |

## MODULE.bazel 核心语法

当前 `MODULE.bazel` 的核心分为四段。

第一段声明当前 Bazel module:

```starlark
module(
    name = "rust_blog",
    version = "0.1.0",
)
```

第二段声明外部 Bazel 规则:

```starlark
bazel_dep(name = "rules_rust", version = "0.69.0")
bazel_dep(name = "aspect_rules_js", version = "3.1.1")
bazel_dep(name = "aspect_rules_lint", version = "2.5.2")
```

第三段配置 Rust toolchain:

```starlark
rust = use_extension("@rules_rust//rust:extensions.bzl", "rust")
rust.toolchain(
    edition = "2024",
    versions = ["1.94.1"],
)
use_repo(rust, "rust_toolchains")

register_toolchains("@rust_toolchains//:all")
```

第四段让 Bazel 理解 Cargo workspace:

```starlark
crate = use_extension("@rules_rust//crate_universe:extension.bzl", "crate")
crate.from_cargo(
    name = "blog_crates",
    cargo_lockfile = "//:Cargo.lock",
    lockfile = "//bazel/rust:cargo-bazel-lock.json",
    manifests = ["//:Cargo.toml"],
)
use_repo(crate, "blog_crates")
```

以后新增第三方 Rust crate 时,一般流程是:

1. 先改 `Cargo.toml` 或具体 crate 的 `Cargo.toml`。
2. 运行 `cargo update` 或普通 Cargo 命令生成 `Cargo.lock`。
3. 运行 `make repin` 更新 `bazel/rust/cargo-bazel-lock.json`。
4. 在对应 `BUILD.bazel` 的 `deps` 中引用生成的 Bazel crate target。

## .bazelrc profile

当前 `.bazelrc` 提供三个主要 profile:

| Profile | 用途 |
| --- | --- |
| `--config=dev` | 本地开发,更偏向本地执行和快速反馈。 |
| `--config=ci` | CI 使用,配合 repository cache 和简洁 test output。 |
| `--config=release` | Stage 1b 之后用于发布构建,开启优化和 strip。 |

`make build` 使用 `--config=ci`:

```make
build:
	$(BAZEL_CMD) build --config=ci //...
	$(BAZEL_CMD) test --config=ci //...
```

`make build-local` 使用 `--config=dev`,适合本机开发时排查问题。

## 新增 crate 时的 Bazel Checklist

新增或改造 crate 时,需要同步三处:

1. `Cargo.toml` workspace members。
2. crate 自己的 `Cargo.toml`。
3. crate 目录下的 `BUILD.bazel`。

最小检查:

```sh
cargo check --workspace
bazel test --config=ci //...
make check
```

如果新增了第三方依赖,还需要:

```sh
make repin
make build
```

## 常见问题

### 为什么 Cargo 能通过,Bazel 失败?

通常是 `BUILD.bazel` 的 `deps` 没同步。Cargo 依赖来自 `Cargo.toml`,Bazel 依赖来自 `BUILD.bazel`;本项目要求两边都显式维护。

### 为什么 Bazel target 要拆 `web_server_lib` 和 `bin`?

Rust binary 不方便直接被单元测试复用。把主要逻辑放进 `rust_library`,再让 `rust_binary` 只做入口,可以让测试 target 依赖 library。

### 为什么 Stage 0/1a 不启用 `rules_oci`?

当前目标是 localhost MVP。容器镜像和部署属于 Stage 1b,过早加入会增加学习和维护成本,但 `bazel/oci/` 已保留入口。

### 什么情况下需要 `make repin`?

当 Cargo 依赖图发生变化时需要,例如:

- 新增第三方 crate。
- 修改依赖版本。
- `Cargo.lock` 变化。

只改业务源码、测试、文档时不需要。

## 后续扩展

Stage 1a 期间可以补充:

- `rules_rust` 第三方 crate target 的具体引用方式。
- Tailwind / Playwright 接入 `aspect_rules_js` 后的 target 结构。
- `content-build` 的 Bazel data file 规则。

Stage 1b 期间再补充:

- `rules_oci` 镜像构建。
- 腾讯云部署 target。
- release profile 和镜像 tag 策略。
