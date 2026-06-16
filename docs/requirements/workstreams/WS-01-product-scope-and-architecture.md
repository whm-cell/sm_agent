# WS-01 Product Scope and Architecture

更新时间：2026-06-15
工作流编号：WS-01
工作流名称：Product Scope and Architecture
文档定位：projection document

## 使用边界

- 本文档只保留 workflow 目标、覆盖需求、阶段建议与验收模型。
- 不重复当前完成态、最新验证结果或 smoke 证据。
- 当前执行状态默认以 `working-context`、`handoff`、`status` 与 `traceability-matrix.md` 为准。

## 业务目标

把 PRD 收敛成可启动的 MVP 工程骨架，确认主导航、typed IPC、安全边界和第一条只读 mock command。

## 覆盖需求

- REQ-001：Product Scope and Architecture

## 主要模块

- Tauri/SvelteKit application skeleton
- Dashboard / Discover / Favorites / Health & Versions / Activity / Settings 空状态
- Rust Tauri command grouping
- Shared response/error types
- README 或内部安全边界文档
- Backend API contract and ADR-001 planning constraint

## 阶段拆分建议

- STAGE-00：Harness Initialization and Product Skeleton

## 验收模型

- 应用可本地启动。
- 主导航和 MVP 页面空状态可见。
- 前端可调用只读 `dashboard_summary()` mock command。
- command 返回统一成功/失败结构。
- 文档明确不自动写客户端配置、不默认执行 tools/scripts。
- mock command 遵守 [MCP Browser Backend API Contract](../../ai/standards/mcp-browser-backend-api-contract.md) 的 typed response/error boundary。

## 风险与依赖

- 需要先选择并验证 Tauri/SvelteKit 初始化命令。
- 不应在本工作流中提前实现真实 adapter、AI explain 或健康检查。
- `brew-browser` 技术栈和 UI 已在 STAGE-00 骨架层验证并由 ADR-001 采纳；后续 storage、adapter、network、job 和 AI explain 仍需单独验证。

## 关联文档

- 需求追踪矩阵：[traceability-matrix.md](../traceability-matrix.md)
- 参考证据：[REQDOC-002 brew-browser Reference Evidence](../source/REQDOC-002-brew-browser-reference.md)
- ADR：[ADR-001 brew-browser-style Local-First Desktop Architecture](../../ai/adr/ADR-001-brew-browser-style-local-first-desktop-architecture.md)
- 当前阶段 `status`：[stage-00-harness-initialization.md](../../ai/status/stage-00-harness-initialization.md)
- 相关 `handoff`：[stage-00-harness-initialization.md](../../ai/handoffs/active/stage-00-harness-initialization.md)
