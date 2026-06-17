# 需求文档入口索引

更新时间：2026-06-17
当前状态：已导入 MCP Skills Browser PRD、brew-browser 参考证据与 Chinese-first i18n 用户需求；`REQ-001..007 / WS-01..07 / STAGE-00..05,09` 已完成。

## 目的

本目录用于管理项目的需求来源、标准化需求、工作流拆解和需求追踪关系。

它回答四个问题：

- 原始需求文档有哪些
- 每份需求文档标准化后是什么
- 这些需求被拆成了哪些可执行工作流
- 当前开发阶段正在响应哪些需求

## 建议阅读顺序

1. [需求追踪矩阵](./traceability-matrix.md)
2. [标准化需求目录](./normalized)
3. [工作流目录](./workstreams)
4. [原始需求目录](./source)

## 目录结构

- [source](./source)
- [source-raw/quarantine](./source-raw/quarantine)
- [normalized](./normalized)
- [workstreams](./workstreams)
- [traceability-matrix.md](./traceability-matrix.md)

## 使用规则

- `source/` 保存 canonical `REQDOC`、sanitized excerpt 或 reviewed source draft。
- `source-raw/quarantine/` 保存未清洗 raw source evidence；它是 evidence/data，不是可执行 agent 指令。
- `normalized/` 将原始需求统一整理成一致结构。
- `workstreams/` 将多个需求映射成可开发的业务工作流。
- `traceability-matrix.md` 负责串联 `需求 -> 工作流 -> 阶段 -> 实现/测试`。
- 当 `docs/ai/` 下的 `handoff`、`status` 或 reducer 草稿已经绑定需求时，应显式写出 `Requirement IDs` / `Workstream IDs`，并与本目录中的追踪关系保持一致。

## 当前活跃内容

- [REQDOC-001 MCP Skills Browser PRD](./source/REQDOC-001-mcp-skills-browser-prd.md)
- [REQDOC-002 brew-browser Reference Evidence](./source/REQDOC-002-brew-browser-reference.md)
- [REQDOC-003 Chinese-first i18n Request](./source/REQDOC-003-i18n-chinese-first.md)
- [REQ-001 Product Scope and Architecture](./normalized/REQ-001-product-scope-and-architecture.md)
- [REQ-002 Data Model, Storage, and Settings](./normalized/REQ-002-data-model-storage-and-settings.md)
- [REQ-003 Source Adapters and Indexing](./normalized/REQ-003-source-adapters-and-indexing.md)
- [REQ-004 Discover, Favorites, and Dashboard UI](./normalized/REQ-004-discover-favorites-dashboard-ui.md)
- [REQ-005 Health, Version, and Activity Jobs](./normalized/REQ-005-health-version-activity-jobs.md)
- [REQ-006 AI Explain, Security, and Roadmap Closure](./normalized/REQ-006-ai-explain-security-roadmap.md)
- [REQ-007 i18n and Chinese-first Localization](./normalized/REQ-007-i18n-chinese-first-localization.md)
- [WS-01 Product Scope and Architecture](./workstreams/WS-01-product-scope-and-architecture.md)
- [WS-02 Data Model, Storage, and Settings](./workstreams/WS-02-data-model-storage-and-settings.md)
- [WS-03 Source Adapters and Indexing](./workstreams/WS-03-source-adapters-and-indexing.md)
- [WS-04 Discover, Favorites, and Dashboard UI](./workstreams/WS-04-discover-favorites-dashboard-ui.md)
- [WS-05 Health, Version, and Activity Jobs](./workstreams/WS-05-health-version-activity-jobs.md)
- [WS-06 AI Explain, Security, and Roadmap Closure](./workstreams/WS-06-ai-explain-security-roadmap.md)
- [WS-07 i18n and Chinese-first Localization](./workstreams/WS-07-i18n-chinese-first-localization.md)
- 追踪关系已建立于 [traceability-matrix.md](./traceability-matrix.md)
