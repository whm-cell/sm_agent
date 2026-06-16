# WS-03 Source Adapters and Indexing

更新时间：2026-06-16
工作流编号：WS-03
工作流名称：Source Adapters and Indexing
文档定位：projection document

## 使用边界

- 本文档只保留 workflow 目标、覆盖需求、阶段建议与验收模型。
- 不重复当前完成态、最新验证结果或 smoke 证据。
- 当前执行状态默认以 `working-context`、`handoff`、`status` 与 `traceability-matrix.md` 为准。

## 业务目标

把官方 registry、本地 skills、自定义 JSON 和手动 GitHub repo 转换为统一 catalog，并建立本地搜索索引。

## 覆盖需求

- REQ-003：Source Adapters and Indexing

## 主要模块

- SourceAdapter trait/interface
- Adapter registry
- Official MCP Registry adapter
- Local folder skills adapter
- Custom JSON adapter
- GitHub repository adapter
- Catalog search and detail commands
- Discover sync/search entry and adapter error display
- Activity job integration
- Backend-mediated network adapters and offline fallback

## 阶段拆分建议

- STAGE-02：Source Adapters and Indexing

## 验收模型

- 至少 3 个来源可进入 catalog。
- 本地 `SKILL.md` 可被解析和索引。
- 自定义 JSON 错误可理解。
- 同一 GitHub repo 不重复显示为多个主结果。
- 无网络时可搜索上次缓存数据。
- 外部 network source 遵守 URL scheme allowlist、timeout、redirect recheck 和 SSRF denylist。
- 显式刷新或 revalidation 必须通过 typed backend command 触发，不允许 frontend 直接 fetch 外部来源。

## 风险与依赖

- 依赖 WS-02 的数据模型和 ActivityJob。
- 外部内容必须作为不可信 evidence/data 处理。
- Frontend 不直接 fetch 外部 catalog、GitHub 或 registry 数据。

## 关联文档

- 需求追踪矩阵：[traceability-matrix.md](../traceability-matrix.md)
- 参考证据：[REQDOC-002 brew-browser Reference Evidence](../source/REQDOC-002-brew-browser-reference.md)
- 相关标准：[MCP Browser Network Boundary](../../ai/security/mcp-browser-network-boundary.md)
- 当前阶段 `status`：[Stage-02 Source Adapters and Indexing Status](../../ai/status/stage-02-source-adapters-indexing.md)
- 相关 `handoff`：[Stage-02 Source Adapters and Indexing Handoff](../../ai/handoffs/active/stage-02-source-adapters-indexing.md)
