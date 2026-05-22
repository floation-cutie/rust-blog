# Architecture Specs

这里记录项目的架构设计:模块边界、数据流、请求流、部署形态和跨 crate 依赖方向。

## 当前入口

- [Stage 1a 架构:六边形模块化单体](stage-1a-hexagonal-monolith.md)

优先记录这些内容:

- `domain` / `ports` / `application` / `adapters` / `web-api` / `web-server` 的职责边界。
- 用户请求从 HTTP 到应用层再到存储层的调用路径。
- 内容从 Markdown 到索引、页面、RSS 的构建路径。
- Stage 1b 开始后的部署拓扑。

当一个设计同时包含"怎么操作",操作步骤放到 `../usage/`;这里只保留架构判断和边界。
