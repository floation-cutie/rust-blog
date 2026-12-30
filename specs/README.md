# Specs

`specs/` 是项目的长期知识库,用于沉淀学习记录、架构设计、工具链说明和使用文档。

顶层 `SPEC.md` / `SPEC.zh-CN.md` 仍然是产品和阶段计划的权威来源;这里的文档负责解释"为什么这样做"、"怎么使用"以及"后续维护时要记住什么"。

## 目录分层

| 目录 | 用途 | 示例 |
| --- | --- | --- |
| `architecture/` | 架构设计、模块边界、关键流程 | 六边形架构、请求链路、内容构建链路 |
| `tooling/` | 工具链专题 | Bazel、Cargo、GitHub Actions、pre-commit hooks |
| `usage/` | 面向使用者和维护者的操作手册 | 本地开发、发布流程、排障步骤 |
| `learning/` | 学习笔记和概念解释 | axum 学习、rules_rust 学习、Postgres 事务 |
| `decisions/` | 重要设计决策记录 | 为什么选择 Bazel、为什么先 localhost-first |

## 写作规则

- 每篇文档只回答一个主题,避免把学习笔记、架构决策和操作手册混在一起。
- 如果内容会影响当前实现,需要链接到相关文件或 Bazel target。
- 如果内容只是学习材料,明确标注"当前项目如何使用"和"以后可能如何扩展"。
- 设计取舍写进 `decisions/`;日常命令写进 `usage/`;工具语法和项目约定写进 `tooling/`。
- 文档以中文为主,保留工具、命令、target、crate 名称的英文原文。

## 当前入口

- [写作与发布指南](usage/writing-and-publishing.md) — 创建私人草稿、实时预览、转稿、构建与提交文章。
- [Stage 1a 架构:六边形模块化单体](architecture/stage-1a-hexagonal-monolith.md)
- [Bazel 在本项目中的作用](tooling/bazel.md)
- [Rust Blog 数据库选型学习笔记](learning/database-selection.md)
