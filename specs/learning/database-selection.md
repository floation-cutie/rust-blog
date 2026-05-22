# Rust Blog 数据库选型学习笔记

## 状态

- Owner: floation-cutie
- Stage: Stage 1a / Stage 1b 前置学习
- Last updated: 2026-05-18

## 目标

这篇文档回答一个问题:当前 `rust-blog` 项目应该使用什么数据库,以及为什么不应该过早引入 ClickHouse 或 DuckDB 作为在线主库。

结论先放前面:

- **生产主库继续使用 PostgreSQL**。`SPEC.zh-CN.md` 当前锁定 `Postgres 17`,并且 Stage 1b 已决定从同机 `docker compose` 起步,后续再迁托管 RDS。
- **SQLite 只保留为 dev/CI 冒烟适配器**。它帮助本地和 CI 快速验证 `PostRepository` 这类端口,不承担生产语义。
- **DuckDB 可以作为离线分析工具,不作为 Web 服务在线数据库**。适合以后导出 Postgres 数据、访问日志或 Parquet 文件后做一次性分析。
- **ClickHouse 暂不引入**。只有当站点产生大量追加型事件、日志、访问明细,并且 PostgreSQL 物化视图/汇总表已经不够用时,再把它作为 OLAP 侧车引入。

本文把用户口头提到的 "progress SQL" 按上下文理解为 **PostgreSQL / Postgres**。

## 背景

本项目不是 DB-first 的 CMS。当前内容链路是:

- `content/drafts/*.md` 和 `content/posts/*.md` 是文章源文件。
- `crates/content-build` 在构建期解析 Markdown,生成 `content.index.bin` 和 HTML 片段。
- `web-server` 运行期加载构建好的索引。
- `crates/adapters/postgres`、`crates/adapters/sqlite` 目前是存储适配器骨架,未来由 `crates/ports` 中的 trait 驱动。

所以数据库在早期更像是**运行态业务状态的系统记录**:

- 管理员认证、会话、发布审计。
- 文章元数据缓存或发布状态,如果以后从纯 Markdown 工作流扩展到后台发布。
- 轻量访问计数、限流状态、导入任务状态。
- 以后可能被 `DuckDB` 或 `ClickHouse` 消费的事实数据源。

文章正文在 Stage 1a 不需要先塞进数据库。这样能保留 Git + Markdown 的可审查性,也减少迁移和备份复杂度。

## 当前项目如何使用

短期落地建议:

1. `crates/adapters/postgres` 使用 `sqlx` 连接 PostgreSQL,负责生产语义和真实集成测试。
2. `crates/adapters/sqlite` 只用于 feature-gated 的 dev/CI smoke path,不要让 SQLite 的弱约束或语法差异反向决定生产 schema。
3. 访问统计先用 PostgreSQL 简单表或日粒度汇总表解决;Redis 只在限流、短 TTL 计数真正需要时加入。
4. 搜索按 `SPEC.zh-CN.md` 保持 `tantivy` v1,不要把 PostgreSQL full text search 或 ClickHouse text index 当成当前主搜索方案。

建议的早期数据边界:

| 数据 | 当前主存储 | 是否进 PostgreSQL | 说明 |
| --- | --- | --- | --- |
| Markdown 正文 | Git 仓库里的 `content/posts` | 否 | 构建期生成索引,运行期只读 |
| 文章列表/标签/摘要 | 构建产物 `content.index.bin` | 可选缓存 | 先别双写,避免一致性成本 |
| 管理员账号/会话 | PostgreSQL | 是 | 典型 OLTP,需要约束和事务 |
| 发布记录/审计 | PostgreSQL | 是 | 小数据量,强一致更重要 |
| 页面浏览量 | PostgreSQL 汇总表起步 | 是 | 到高写入量再考虑 Redis/ClickHouse |
| 原始访问日志 | 文件/可观测性后端 | 暂不进主库 | 后续可导出给 DuckDB 或 ClickHouse |
| 图片资源 | 本地或对象存储 | 否 | DB 只保存元数据或引用 URL |

## 核心概念

### 行式存储 vs 列式存储

| 维度 | 行式存储 | 列式存储 |
| --- | --- | --- |
| 物理布局 | 同一行的多个列靠近存放 | 同一列的许多行靠近存放 |
| 擅长查询 | 按主键/索引读取或更新一整行 | 扫描大量行中的少数列并聚合 |
| 写入模式 | 小事务、点写、频繁更新 | 批量追加、后台合并、批量分析 |
| 压缩 | 一行里类型混杂,压缩收益一般 | 同列类型和值分布相似,压缩收益高 |
| 典型数据库 | PostgreSQL、MySQL、SQLite | ClickHouse、DuckDB、Parquet 生态 |
| 对博客的意义 | 管理员、会话、发布状态、审计很合适 | 访问日志和长期统计很合适,但当前量级不足 |

PostgreSQL 的 heap table 以 page 组织,普通表里的 item 是 row;官方文档也明确 table row 有固定头、null bitmap 和用户数据。也就是说,PostgreSQL 的默认表访问模型天然更接近 OLTP 的行记录操作。

ClickHouse 的 `MergeTree` 则面向高吞吐写入和大数据量,数据 part 会按主键排序,宽 part 模式下每列单独存储;它的 primary key 是稀疏索引,不要求唯一。这正是列式 OLAP 的典型取舍:查询和压缩很强,但不能把它当成 PostgreSQL 那种事务主键约束来使用。

### OLTP vs OLAP

| 维度 | OLTP | OLAP |
| --- | --- | --- |
| 全称 | Online Transaction Processing | Online Analytical Processing |
| 核心问题 | 正确处理业务交易 | 快速回答分析问题 |
| 查询形态 | `SELECT/INSERT/UPDATE/DELETE` 少量行 | `GROUP BY`、窗口函数、宽时间范围扫描 |
| 一致性 | 强事务、约束、并发控制 | 通常接受批处理、延迟、最终可见 |
| 写入 | 小批量、实时、可能更新/删除 | 追加为主,批量导入更高效 |
| 博客例子 | 登录、发布、修改元数据、审计 | 最近 90 天访问趋势、热门标签、来源分析 |

个人博客早期的核心是 OLTP,不是 OLAP。页面读多写少,但写入仍然是小事务;分析维度也很少,PostgreSQL 的普通索引、汇总表和物化视图已经足够。

## 候选数据库对比

### PostgreSQL

适合本项目做主库。

优势:

- 成熟的事务和并发模型。PostgreSQL 使用 MVCC,读写之间通常不会互相阻塞,很适合 Web 应用的多请求并发。
- 关系约束、唯一索引、外键、事务迁移都成熟。管理员、会话、文章元数据、审计记录都属于这类数据。
- Rust 生态好。`sqlx`、`testcontainers-rs`、云厂商 RDS 和本地 Docker 都容易接上。
- 能覆盖轻量分析。普通索引、部分索引、BRIN、物化视图、日粒度汇总表足够支撑个人博客的访问统计。
- 运维简单。一个 PostgreSQL 容器 + 定期备份,比引入一套 OLAP 系统更贴近 Stage 1b。

限制:

- 对海量事件明细和复杂长范围聚合不如 ClickHouse。
- 如果把每个访问事件都同步写入主交易表,会让主库承担不必要的写放大。
- 全文搜索虽然内置,但本项目已计划 `tantivy`;除非搜索方案变更,不要重复建设。

适用边界:

- 当前和可预见的生产主库。
- 当访问统计只是日粒度、周粒度、文章粒度时继续用 PostgreSQL。
- 当需要秒级查询数亿级事件明细时再重新评估。

### ClickHouse

适合做后续 OLAP / observability 侧车,不适合当前主库。

优势:

- `MergeTree` 面向高写入率和大数据量,适合日志、事件、指标、追踪等追加型数据。
- 列式存储和稀疏索引适合大范围扫描、聚合、按时间裁剪。
- 可以和 PostgreSQL 集成。ClickHouse 官方支持通过 `PostgreSQL` table engine 读取远端 PostgreSQL 表,也有实验性质的 `MaterializedPostgreSQL` 同步方式。

限制:

- 主键不是唯一约束,不能替代 PostgreSQL 的业务主键。
- 写入最好批量化。官方建议至少 1,000 行一批,理想是 10,000 到 100,000 行;这和博客后台的小事务写入不是同一种工作负载。
- 运维成本高于收益。Stage 1b 的部署目标是国内云轻量 + 同机 compose,再加 ClickHouse 会显著增加备份、监控、资源和 schema 设计成本。

适用边界:

- 后续有大量 `page_view_events`、`rss_fetch_events`、`search_events`、OpenTelemetry traces/logs 时考虑。
- PostgreSQL 可作为事实源,通过 CDC、批量导出或 ClickHouse PostgreSQL 集成进入分析侧。
- 不做管理员、文章发布、会话等主交易数据的系统记录。

### DuckDB

适合做嵌入式离线分析工具,不适合作为线上 Web 主库。

优势:

- 不需要单独服务进程,嵌入宿主进程,部署轻。
- 面向 OLAP,列式向量化执行,适合一次性分析 CSV/Parquet/PostgreSQL 导出数据。
- 官方支持 Rust API,也支持读取 Parquet、PostgreSQL、SQLite 等数据源。
- 很适合写学习脚本:从 Postgres 导出访问统计,本地用 DuckDB 跑 SQL 生成报告。

限制:

- 典型运行方式是进程内数据库。官方并发模型里,读写模式由一个进程读写;多进程写入虽然有 Quack remote protocol / DuckLake 这类路线,但这已经不是“把一个嵌入式数据库文件放进 Web 服务”那么简单,不适合当前主链路。
- Web 服务多实例、滚动发布、连接池、备份恢复这些生产数据库能力不是它的主战场。
- 不应该作为 `web-server` 的在线系统记录,否则部署模型会被嵌入式数据库反向约束。

适用边界:

- `ops/` 或 `crates/tooling/blog` 以后可以加离线报表命令。
- 分析 Postgres 导出 CSV/Parquet、Nginx/Caddy 日志、OpenTelemetry 导出文件。
- 不承载线上登录、发布、审计、会话。

### SQLite

适合保留为本地和 CI 的轻量适配器。

优势:

- 零服务依赖,本地 smoke test 快。
- 适合验证端口 trait 和最小查询逻辑。

限制:

- 不应该替代生产 PostgreSQL schema 设计。
- 一旦涉及并发、锁、类型、时间、JSON、迁移语义,SQLite 与 PostgreSQL 的差异会产生隐藏成本。

## 结合场景判断

### 场景 1: Stage 1a Localhost MVP

推荐:

- 主路径仍是 Markdown + build-time index。
- PostgreSQL adapter 可以先做第一条 migration 和 integration test,但不要急着把文章正文从 Git 迁进数据库。
- SQLite adapter 只做 dev/CI smoke。

理由:

- 文章内容量小,构建期索引更简单。
- 真正需要事务的是后台状态,而不是静态文章。
- 早期最重要的是稳定完成 `GET /`、`GET /posts/:slug`、RSS、metrics 和 Playwright happy path。

### 场景 2: Stage 1b 国内云部署

推荐:

- 使用同机 `docker compose` PostgreSQL,和 `SPEC.zh-CN.md` 保持一致。
- 做最小备份恢复演练:定时 `pg_dump`,保留最近 N 份,上线前手动恢复一次。
- 数据库只暴露给同机应用网络,不要对公网开放。

理由:

- 运维面最小,迁移到 RDS 也直接。
- 国内云轻量实例资源有限,PostgreSQL 单库比 PostgreSQL + ClickHouse 更稳。

### 场景 3: Stage 2 硬化与访问统计

推荐:

- 先在 PostgreSQL 建汇总表,例如 `post_daily_metrics(post_slug, day, views, rss_hits)`。
- 如果写入很频繁,可以引入 Redis 做短 TTL 计数或限流,定期 flush 到 PostgreSQL。
- DuckDB 作为离线分析工具读取导出数据,帮助学习 OLAP,但不进请求链路。

理由:

- 个人博客的统计查询通常是日/周/月粒度,不需要实时明细 OLAP。
- 先聚合再入库可以避免把主库打成事件日志系统。

### 场景 4: 真正需要 ClickHouse 的触发条件

满足多个条件时再评估:

- 每天至少百万级原始事件,并且需要保留明细。
- 查询经常跨数月或数年扫描大量事件。
- PostgreSQL 汇总表无法回答临时维度分析,例如 referrer、UA、地区、标签、搜索词组合分析。
- 已经有稳定的事件 schema、批量写入或 CDC 管道。
- 有能力维护额外备份、监控、磁盘容量和 schema 演进。

如果只是想看“哪篇文章访问最多”,ClickHouse 太早了。

## 推荐架构

当前推荐的数据架构:

```text
Markdown files
  -> content-build
  -> content.index.bin / rendered HTML
  -> web-server read-only serving path

web-server / admin API
  -> ports traits
  -> adapters/postgres
  -> PostgreSQL as system of record

optional dev/CI
  -> adapters/sqlite
  -> smoke tests only

future analytics
  -> PostgreSQL summaries / exported logs
  -> DuckDB local analysis
  -> ClickHouse only when event volume justifies it
```

一句话判断:

> 对 `rust-blog` 来说,PostgreSQL 是主库,DuckDB 是学习和离线分析工具,ClickHouse 是未来高吞吐分析侧车,不是现在要放进生产链路的依赖。

## 设计取舍

选择 PostgreSQL 的原因:

- 它匹配项目当前的 OLTP 需求。
- 它已经写进 `SPEC.zh-CN.md`,并且仓库已有 `crates/adapters/postgres`。
- 它能先覆盖轻量分析,避免把系统拆成过多数据库。
- 它的迁移路径清楚:同机 compose -> 托管 RDS -> 按需增加 OLAP 侧车。

不选择 ClickHouse 做主库的原因:

- 当前没有高吞吐事件流。
- ClickHouse 的优势在 OLAP,不是业务事务和唯一约束。
- 单人项目早期的复杂度预算很宝贵。

不选择 DuckDB 做线上主库的原因:

- 它更像嵌入式分析引擎。
- 线上 Web 服务需要清晰的多进程/多实例部署模型、连接池、备份恢复和长期运维。
- 它非常适合后续学习,但不该进入请求关键路径。

## 后续扩展

可以按这个顺序演进:

1. Stage 1a: 给 `adapters/postgres` 增加第一条 `sqlx` migration 和 testcontainers 集成测试。
2. Stage 1b: 补 `ops/dev-compose.yaml`,明确 PostgreSQL 备份恢复命令。
3. Stage 2: 增加 `post_daily_metrics` 这类汇总表,验证 PostgreSQL 是否足够。
4. Stage 2/3 学习任务: 在 `ops/analytics/` 或 tooling crate 中加 DuckDB 脚本,读取 PostgreSQL 导出数据生成报表。
5. 只有在事件量和查询复杂度明显上来后,再写一条 `specs/decisions/YYYY-MM-DD-clickhouse-analytics.md` 决策记录。

## 参考资料

- PostgreSQL: [MVCC 并发控制](https://www.postgresql.org/docs/current/mvcc-intro.html)
- PostgreSQL: [Database Page Layout / Table Row Layout](https://www.postgresql.org/docs/current/storage-page-layout.html)
- PostgreSQL: [Indexes](https://www.postgresql.org/docs/current/indexes.html)
- PostgreSQL: [Full Text Search](https://www.postgresql.org/docs/current/textsearch.html)
- PostgreSQL: [Materialized Views](https://www.postgresql.org/docs/current/rules-materializedviews.html)
- ClickHouse: [MergeTree table engine](https://clickhouse.com/docs/engines/table-engines/mergetree-family/mergetree)
- ClickHouse: [Bulk inserts](https://clickhouse.com/docs/optimize/bulk-inserts)
- ClickHouse: [PostgreSQL integration](https://clickhouse.com/docs/integrations/postgresql)
- ClickHouse: [Observability use case](https://clickhouse.com/docs/use-cases/observability)
- DuckDB: [Why DuckDB](https://duckdb.org/why_duckdb)
- DuckDB: [Concurrency](https://duckdb.org/docs/current/connect/concurrency.html)
- DuckDB: [Client overview](https://duckdb.org/docs/current/clients/overview)
- DuckDB: [PostgreSQL extension](https://duckdb.org/docs/current/core_extensions/postgres.html)
