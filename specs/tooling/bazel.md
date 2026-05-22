# Bazel 在本项目中的作用

## 状态

- Owner: floation-cutie
- Stage: Stage 0 已落地;Stage 1a 继续使用
- Last updated: 2026-05-22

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

## Bzlmod 和 WORKSPACE 的区别

先区分两个容易混在一起的词:

- `workspace` 作为普通概念,可以指 Bazel 命令运行的主仓库、外部仓库集合和共享构建环境。
- `WORKSPACE` / `WORKSPACE.bazel` 是旧的外部依赖管理文件。下面说的 "WORKSPACE 模式" 都是指这个旧系统。

本项目使用的是 **Bzlmod**:根目录有 `MODULE.bazel` 和 `MODULE.bazel.lock`,没有 `WORKSPACE` 文件。仓库当前锁定 Bazel `8.6.0`,这个版本已经处在 Bzlmod 默认、WORKSPACE 旧系统退出的阶段。官方迁移文档也明确给出方向:WORKSPACE 在 Bazel 8 已默认禁用,在 Bazel 9 被移除。因此新项目不要从 `WORKSPACE` 起步。

### 核心差异

| 维度 | Bzlmod (`MODULE.bazel`) | 旧 WORKSPACE |
| --- | --- | --- |
| 根文件 | `MODULE.bazel` 标记主 module,声明 module 元数据和直接依赖。 | `WORKSPACE` / `WORKSPACE.bazel` 标记 workspace root,并顺序执行外部仓库定义。 |
| 依赖声明 | 用 `bazel_dep` 声明 Bazel module,优先从 Bazel Central Registry 或自定义 registry 获取。 | 常见写法是 `http_archive` / `git_repository` 下载源码包,再手动 `load` 依赖方提供的 `*_deps` 宏。 |
| 传递依赖 | Bazel 会读取依赖 module 的 `MODULE.bazel`,构造完整依赖图后做版本选择。 | Bazel 不会自动评估依赖仓库的 `WORKSPACE`,主仓库经常要手动调用多层 `deps` 宏。 |
| 版本冲突 | 使用确定性的 MVS(maximal version selection)选择版本,更适合处理菱形依赖。 | 依赖解析更依赖 `WORKSPACE` 中宏调用顺序;不同宏引入同名仓库时更容易出现顺序敏感问题。 |
| 非 Bazel 生态 | 用 module extension / `use_repo_rule` 接入 Cargo、Maven、PyPI、npm 等外部包管理器。 | 通过 repository rule 和宏接入,但通常由主仓库显式执行和排序。 |
| 可见性 | 默认强调 direct dependency visibility:一个 repo 通常只能看见自己直接声明或导入的 repo。 | 旧系统里 repo 名更接近全局可见,短期方便,长期更容易被传递依赖偶然影响。 |
| 锁文件 | `MODULE.bazel.lock` 记录 module resolution / extension 结果,提高复现性并加速解析。 | 可用 resolved file 辅助排查,但不是同等级的一等 module lockfile 工作流。 |
| 未来兼容性 | Bazel 8+ 的主路线,也是 Bazel 9 之后唯一可持续路线。 | 旧路线。适合读老项目、迁移老教程,不适合作为新项目默认方案。 |

### 两种写法长什么样

旧 WORKSPACE 里,一个规则集通常长这样:

```starlark
load("@bazel_tools//tools/build_defs/repo:http.bzl", "http_archive")

http_archive(
    name = "rules_rust",
    sha256 = "...",
    urls = ["https://github.com/bazelbuild/rules_rust/releases/download/..."],
)

load("@rules_rust//rust:repositories.bzl", "rules_rust_dependencies")
rules_rust_dependencies()
```

这个模式的问题不在于 `http_archive` 本身不能用,而在于依赖方的传递依赖、工具链注册、第三方包管理器桥接经常要通过宏一层层展开。主仓库要知道并调用这些宏,调用顺序还可能影响最终结果。

Bzlmod 里,规则集首先变成直接 module 依赖:

```starlark
bazel_dep(name = "rules_rust", version = "0.69.0")
```

需要接入 Cargo 这种非 Bazel 原生依赖图时,再通过 module extension 暴露额外 repo。本项目就是这个形态:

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

这里的分工是:

- `bazel_dep(name = "rules_rust", ...)` 让 Bazel 找到 `rules_rust` 这个 Bazel module。
- `use_extension(...)` 使用 `rules_rust` 提供的 Cargo 集成扩展。
- `crate.from_cargo(...)` 读取 Cargo workspace 和 `Cargo.lock`,生成 Bazel 可理解的 Rust 第三方依赖 repo。
- `use_repo(crate, "blog_crates")` 把扩展生成的 repo 显式带入当前 module 的可见范围。

### Bzlmod 不替代什么

Bzlmod 只替代旧的 `WORKSPACE` 外部依赖系统,不替代这些东西:

- 不替代 `BUILD.bazel`:每个 Bazel package 仍然需要 target 定义。
- 不替代 Cargo workspace:Rust crate 依赖仍以 `Cargo.toml` / `Cargo.lock` 为 Rust 生态来源。
- 不替代 `bazel/rust/cargo-bazel-lock.json`:这是 `crate_universe` 给 Cargo 依赖生成的 Bazel 侧锁文件。
- 不自动补齐 per-crate `deps`:如果 Rust 代码新增跨 crate 依赖,对应 `BUILD.bazel` 里仍要显式声明。

### 本项目为什么选 Bzlmod

本项目从 Stage 0 就直接走 Bzlmod,原因很朴素:

1. **新项目不背旧包袱**:没有历史 `WORKSPACE` 宏要迁移,直接用 `MODULE.bazel` 成本最低。
2. **Bazel 8.6.0 与未来版本一致**:当前 `.bazelversion` 是 `8.6.0`;继续写 WORKSPACE 等于逆着 Bazel 9 之后的方向走。
3. **Rust/Cargo 集成路径清晰**:`rules_rust` 的 `crate_universe` 可以通过 module extension 接入 Cargo workspace。
4. **边界更清楚**:`bazel_dep`、`use_extension`、`use_repo` 把"依赖规则集"、"调用扩展"、"导入生成 repo"拆成三步,比旧宏链更容易排查。
5. **更适合后续扩展**:Stage 1b 加 `rules_oci`,Stage 2/3 加更多规则集时,都应该优先查 BCR / Bzlmod 文档,而不是照抄旧教程里的 `WORKSPACE` 片段。

实践约定:

- 新增 Bazel 规则集时,先查是否有 Bzlmod 用法,优先写 `bazel_dep`。
- 遇到只给 `WORKSPACE` 示例的老教程,先找该规则集的新版 Bzlmod 文档;不要直接新建 `WORKSPACE`。
- 只有迁移历史项目时才考虑 `WORKSPACE.bzlmod` 或混用模式。本仓库不是迁移场景,所以保持纯 `MODULE.bazel`。

参考:

- Bazel 官方 External dependencies overview: <https://bazel.build/external/overview>
- Bazel 官方 Bazel modules: <https://bazel.build/external/module>
- Bazel 官方 Bzlmod Migration Guide: <https://bazel.build/external/migration>
- Bazel 官方 Module lockfile: <https://bazel.build/external/lockfile>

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

## `bazel-*` 生成目录与缓存

先区分两类名字很像、但性质完全不同的路径:

| 路径 | 性质 | 是否应该提交 |
| --- | --- | --- |
| `bazel/` | 项目维护的 Bazel 配置目录,例如 profile、Rust lockfile、后续 OCI 入口。 | 是 |
| `bazel-bin` | Bazel 自动生成的便利软链接,指向当前配置下可执行文件和构建产物目录。 | 否 |
| `bazel-out` | Bazel 自动生成的便利软链接,指向当前 workspace 的输出树。 | 否 |
| `bazel-testlogs` | Bazel 自动生成的便利软链接,指向测试日志目录。 | 否 |
| `bazel-rust-blog` | Bazel 自动生成的便利软链接,指向当前 workspace 的 execroot。 | 否 |
| `.cache/bazel-out/` | 本项目通过 `Makefile` 指定的 Bazel output user root,是真正承载缓存和产物的大目录。 | 否 |

当前本机可以看到这些软链接:

```text
bazel-bin -> .cache/bazel-out/<output-base>/execroot/_main/bazel-out/k8-fastbuild/bin
bazel-out -> .cache/bazel-out/<output-base>/execroot/_main/bazel-out
bazel-rust-blog -> .cache/bazel-out/<output-base>/execroot/_main
bazel-testlogs -> .cache/bazel-out/<output-base>/execroot/_main/bazel-out/k8-fastbuild/testlogs
```

其中 `<output-base>` 是 Bazel 根据 workspace 路径等信息计算出的哈希目录。本项目当前例子里是 `2eb301eb3215df98b739a5242449e5d8`,换机器、换 checkout 路径或清理缓存后不应该假设它固定不变。

### 它们如何产生

只要运行 Bazel 构建、测试、运行或同步命令,这些目录和软链接就可能被创建或刷新。常见入口包括:

```sh
make build
make build-local
make repin
make e2e
make loadtest
bazel --batch build --config=ci //...
bazel --batch test --config=ci //...
```

`Makefile` 统一给 Bazel 加了输出根参数:

```make
BAZEL_OUTPUT_USER_ROOT ?= $(CURDIR)/.cache/bazel-out
BAZEL_CMD = $(BAZEL) --batch --output_user_root="$(BAZEL_OUTPUT_USER_ROOT)"
```

所以通过 `make` 进入 Bazel 时,实际缓存会落在仓库内的 `.cache/bazel-out/`,而不是用户主目录下的默认 Bazel cache。`.cache/bazel-out/` 下面会包含 action cache、external repositories、sandbox、execroot、日志和各类构建产物;根目录下的 `bazel-*` 只是指向这些位置的轻量入口。

如果绕过 `Makefile` 直接运行裸 `bazel build //...`,Bazel 仍会生成根目录 `bazel-*` 软链接,但 output user root 可能改回 Bazel 默认位置。为了本地和 CI 行为一致,项目内优先使用 `make build` / `make build-local`,或手动带上 `--output_user_root="$(pwd)/.cache/bazel-out"`。

### 对项目的影响

这些目录的正面作用:

- **加速增量构建**:action cache 和 external repositories 复用后,重复 `build` / `test` 不需要从零开始。
- **方便排障**:`bazel-bin` 能快速找到二进制和生成文件,`bazel-testlogs` 能直接查看失败测试日志。
- **降低环境漂移**:把 output user root 固定到项目 `.cache/bazel-out/`,可以让 CI、本地脚本和排障路径更接近。

需要注意的影响:

- **体积很大**:`.cache/bazel-out/` 可能轻松达到 GB 级,当前本机示例约为 `1.8G`。它不是源码,也不是长期文档资料。
- **路径不可移植**:`bazel-*` 是绝对软链接,里面包含本机 checkout 路径和 Bazel 计算出的哈希目录。不要在文档、脚本或测试里依赖具体哈希值。
- **会干扰普通工具扫描**:缓存里有大量第三方源码、生成文件和日志,所以 `.gitignore` 忽略 `bazel-*` / `.cache/`,`.bazelignore` 忽略 `.cache`,`.typos.toml` 也排除了 `bazel-*` 和 `.cache`。
- **清理后会自动再生**:删除 `bazel-bin`、`bazel-out`、`bazel-testlogs`、`bazel-rust-blog` 或 `.cache/bazel-out/` 不会破坏源码,但下一次 Bazel 命令会重新下载外部依赖并重建缓存,第一次会更慢。

实践约定:

- 不提交 `bazel-*` 和 `.cache/` 下的任何内容。
- 需要查看构建产物时,优先通过 `bazel-bin` / `bazel-testlogs` 临时定位,不要把这些路径写进业务代码。
- 需要释放磁盘时,可以清理 `.cache/bazel-out/`;如果只想清理 Bazel 当前 workspace,优先用 `bazel --batch clean --expunge` 并保持 `--output_user_root` 与 `Makefile` 一致。
- 文档里如果必须举例,用 `.cache/bazel-out/<output-base>/...` 这样的占位写法,不要记录本机哈希目录。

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

本项目默认通过 `Makefile` 设置 Bazel output user root:

```make
BAZEL_OUTPUT_USER_ROOT ?= $(CURDIR)/.cache/bazel-out
```

这样 Bazel 缓存会落在仓库内的 `.cache/bazel-out`,便于 CI 和本地排障。目录来源、软链接关系和清理注意事项见上面的 "`bazel-*` 生成目录与缓存"。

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
