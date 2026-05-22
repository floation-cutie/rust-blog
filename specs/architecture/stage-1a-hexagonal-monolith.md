# Stage 1a 架构:六边形模块化单体

## 状态

- Owner: floation-cutie
- Stage: Stage 1a 目标架构
- Last updated: 2026-05-22

## 短结论

根据 `SPEC.md` §5 和 Stage 1a roadmap,本项目 Stage 1a 的骨架不是微服务,也不是传统三层 MVC。它是一个 **localhost-first 的六边形模块化单体**:

- 运行形态是单进程 monolith:`bazel run //crates/web-server:bin`,监听本机 `8080`。
- 代码边界按 hexagonal architecture 拆分:`domain` / `ports` / `application` 在内圈,`web-api` / `adapters/*` / `web-server` 在外圈。
- 依赖方向只允许外层依赖内层,业务规则不反向依赖 HTTP、数据库、Bazel 或具体部署环境。
- Stage 1a 只服务 localhost MVP;容器镜像、国内云、备案后的公网部署属于 Stage 1b;服务拆分属于 Stage 3。

当前仓库已有这个架构的 crate 骨架和 Bazel/Cargo 依赖方向,但还没有完整 Stage 1a 功能实现:HTTP 路由、Postgres migration、content-build 真实解析、Tailwind/Playwright 还在 roadmap 中。

## 目前文档里有没有说明

已经有说明,但分散且不够展开:

| 文档 | 当前说明 |
| --- | --- |
| `SPEC.md` §5 / `SPEC.zh-CN.md` §5 | 给出六边形分层的短图和每层职责。 |
| `README.md` Layout | 列出各 crate 的一句话职责。 |
| `specs/architecture/README.md` | 只说明 architecture 目录应该记录哪些主题,此前没有 Stage 1a 详细架构文档。 |
| `specs/learning/database-selection.md` | 解释 Markdown 内容、Postgres、SQLite smoke path 的数据侧取舍。 |

本文把这些内容合并成 Stage 1a 的架构说明,并明确当前代码依赖与目标依赖之间的差异。

## 核心视图

下面的图按“代码依赖方向”阅读:箭头从依赖方指向被依赖方。

```mermaid
flowchart TD
    web_server["web-server<br/>composition root + binary"]
    web_api["web-api<br/>HTTP inbound adapter"]
    application["application<br/>use cases / orchestration"]
    ports["ports<br/>traits such as PostRepository"]
    domain["domain<br/>pure Post model and rules"]

    postgres["adapters/postgres<br/>production DB adapter"]
    sqlite["adapters/sqlite<br/>dev / CI smoke adapter"]
    redis["adapters/redis<br/>later cache adapter"]
    object_store["adapters/object-store<br/>later asset adapter"]

    worker["worker<br/>Stage 2 background binary"]
    content_build["content-build<br/>build-time Markdown pipeline"]
    content["content/posts<br/>Markdown source"]
    generated["generated index + HTML fragments"]

    web_server --> web_api
    web_api --> application
    application --> ports
    application --> domain
    ports --> domain

    postgres --> ports
    postgres --> domain
    sqlite --> ports
    sqlite --> domain

    web_server -. "Stage 1a wires concrete repo" .-> postgres
    worker -. "Stage 2 consumes use cases" .-> application

    redis -. "later" .-> ports
    object_store -. "later" .-> ports

    content --> content_build
    content_build --> generated
    web_server -. "loads at startup" .-> generated
```

这张图里最重要的是两个方向:

- HTTP 入口从 `web-server` 进入,经过 `web-api`,再到 `application`。
- 存储实现从 `adapters/*` 指向 `ports`;`application` 只知道 trait,不知道 `sqlx`、Postgres 连接池或 SQLite。

`web-server` 是例外里的“组合根”(composition root):它负责把具体 adapter、应用状态、HTTP router、配置和监听端口组装到一个进程里。业务逻辑不应该下沉到 `web-server`。

## 分层职责

| Crate / 目录 | Stage 1a 职责 | 允许依赖 | 不应该依赖 |
| --- | --- | --- | --- |
| `crates/domain` | 纯领域模型和规则,当前起点是 `Post`。 | `std`,以后可加 `serde` / `time`。 | HTTP、数据库、async runtime、配置、Bazel target。 |
| `crates/ports` | 应用层需要的 trait,例如 `PostRepository`。 | `domain`。 | `adapters/*`, `web-api`, `web-server`。 |
| `crates/application` | 用例编排,事务边界、重试策略和业务流程逐步放这里。 | `domain`, `ports`。 | `axum`, `sqlx`, concrete adapter。 |
| `crates/adapters/postgres` | 生产语义的 `PostRepository` 实现和 sqlx migration。 | `domain`, `ports`, Postgres/sqlx 依赖。 | `web-api`, `web-server`。 |
| `crates/adapters/sqlite` | dev/CI smoke adapter,只验证端口和最小查询逻辑。 | `domain`, `ports`, SQLite 依赖。 | 生产 schema 决策。 |
| `crates/web-api` | axum router、handler、response/view model、HTTP 错误映射。 | `application`。 | `adapters/postgres`, `sqlx`。 |
| `crates/web-server` | binary 和组合根:加载配置、组装 app state、绑定 `8080`、启动服务。 | `web-api`, Stage 1a 目标还会依赖 concrete adapter 和 generated content。 | 业务规则。 |
| `crates/content-build` | 构建期把 `content/posts/*.md` 解析为索引和 HTML 片段。 | Markdown/rendering 相关库。 | 运行期 HTTP 状态、数据库连接。 |
| `crates/worker` | Stage 2 后台任务入口,当前只是预留骨架。 | `application`。 | Stage 1a serving path。 |
| `crates/testkit` | 测试 fixture 和辅助构造。 | `domain` 等测试所需依赖。 | 生产 crate 反向依赖它。 |

## 当前代码依赖

截至本文更新时,仓库里的 Bazel/Cargo skeleton 已经体现了内外圈方向:

```mermaid
flowchart LR
    domain["domain"]
    ports["ports"]
    application["application"]
    web_api["web-api"]
    web_server_lib["web-server lib"]
    web_server_bin["web-server bin"]
    postgres["adapters/postgres"]
    sqlite["adapters/sqlite"]
    worker_lib["worker lib"]
    worker_bin["worker bin"]
    testkit["testkit"]

    ports --> domain
    application --> domain
    application --> ports
    web_api --> application
    web_server_lib --> web_api
    web_server_bin --> web_server_lib
    postgres --> domain
    postgres --> ports
    sqlite --> domain
    sqlite --> ports
    worker_lib --> application
    worker_bin --> worker_lib
    testkit --> domain
```

这张图是“现有 skeleton”。它和目标 Stage 1a 有两点差异:

- `web-server` 目前只依赖 `web-api`,还没有把 `adapters/postgres` 作为具体 repository 组装进去。
- `content-build` 目前只有输出文件名契约,还没有真实解析 Markdown,也还没有作为 Bazel 生成数据接入 `web-server`。

这不是架构矛盾,只是 Stage 0 骨架到 Stage 1a MVP 的未完成部分。

对应到当前 Bazel target,直接依赖关系如下:

| Bazel target | 当前直接依赖 | 架构含义 |
| --- | --- | --- |
| `//crates/domain:domain` | 无 | 最内层领域模型。 |
| `//crates/ports:ports` | `//crates/domain` | 端口 trait 使用领域类型。 |
| `//crates/application:application` | `//crates/domain`, `//crates/ports` | 用例编排依赖领域和端口抽象。 |
| `//crates/adapters/postgres:postgres` | `//crates/domain`, `//crates/ports` | Postgres adapter 实现端口,返回领域类型。 |
| `//crates/adapters/sqlite:sqlite` | `//crates/domain`, `//crates/ports` | SQLite smoke adapter 实现同一组端口。 |
| `//crates/web-api:web_api` | `//crates/application` | HTTP 层只调用应用层。 |
| `//crates/web-server:web_server_lib` | `//crates/web-api:web_api` | 运行入口当前只包 HTTP shell。 |
| `//crates/web-server:bin` | `//crates/web-server:web_server_lib` | 单体 binary 的 `main()`。 |
| `//crates/worker:worker_lib` | `//crates/application` | Stage 2 后台入口也复用应用层。 |
| `//crates/content-build:content_build_lib` | 无 | 构建期内容管线,当前未接入 runtime 依赖图。 |

## 请求流

Stage 1a 的 HTTP 请求应该按这个方向走:

```mermaid
sequenceDiagram
    participant Browser as Browser
    participant Server as web-server
    participant Api as web-api
    participant App as application
    participant RepoPort as PostRepository port
    participant Pg as adapters/postgres

    Browser->>Server: GET /posts/:slug
    Server->>Api: route request with app state
    Api->>App: run post use case
    App->>RepoPort: query post metadata
    Note over RepoPort,Pg: web-server wires Pg as the concrete implementation
    RepoPort->>Pg: dispatch through trait implementation
    Pg-->>RepoPort: domain Post data
    RepoPort-->>App: domain result
    App-->>Api: use case output
    Api-->>Browser: HTML response
```


HTTP handler 可以做协议层工作,例如路径参数、query 参数、status code、headers、template response;但不要把 repository SQL、事务策略或领域判断写在 handler 里。

## 内容构建流

Stage 1a 的文章正文优先来自 Git 里的 Markdown,不是先进入数据库。数据库可以承担后续 admin metadata、索引辅助或动态功能,但不要反过来把 MVP 绑成在线 CMS。



```mermaid
flowchart LR
    drafts["content/drafts/*.md"]
    posts["content/posts/*.md"]
    assets["content/assets/*"]
    builder["content-build binary"]
    index["content.index.bin"]
    fragments["per-post HTML fragments"]
    server["web-server startup"]
    routes["web-api routes"]
    browser["Browser"]

    drafts -. "not public until publish" .-> posts
    posts --> builder
    assets --> builder
    builder --> index
    builder --> fragments
    index --> server
    fragments --> server
    server --> routes
    routes --> browser
```

这个流和六边形请求流并行存在:

- `content-build` 是构建期管线,适合 Bazel 缓存。
- `web-server` 运行期只加载构建结果,服务请求时不应该每次重新扫描和渲染 Markdown。
- dev 模式可以加 `notify` 热重载,但应该通过 feature gate 限定,不要污染生产路径。

## 为什么这不是微服务

Stage 1a 的学习重点是把边界立住,不是先把进程拆开。按 `SPEC.md`,演进顺序是:

```mermaid
flowchart LR
    v1["Stage 1a<br/>modular monolith"]
    v2["Stage 2<br/>worker binary"]
    v3["Stage 3<br/>extract one learning service"]

    v1 --> v2
    v2 --> v3

    v3 --> grpc_adapter["adapters/grpc-search"]
    grpc_adapter --> search_service["search-service<br/>tonic gRPC"]
```

因此 Stage 1a 只需要保证:

- 内圈不依赖外圈。
- adapter 可替换。
- `web-server` 是唯一明确的组合根。
- 未来如果抽出 `search-service`,单体通过新的 outbound adapter 调用它,而不是让领域层直接知道 gRPC。

## 维护规则

- 新增 use case 时,优先放在 `application`,必要的 trait 放在 `ports`,领域概念放在 `domain`。
- 新增 HTTP endpoint 时,先在 `web-api` 做协议适配,不要直接从 handler 依赖 concrete adapter。
- 新增存储实现时,放进 `adapters/<name>`,实现 `ports` 中的 trait。
- `web-server` 可以依赖 concrete adapter,因为它负责组装进程;其他业务 crate 不应该这么做。
- `content-build` 产生的数据是运行期输入,不要让 `application` 反向依赖构建工具。
- `testkit` 只能被测试依赖,生产 crate 不依赖它。
