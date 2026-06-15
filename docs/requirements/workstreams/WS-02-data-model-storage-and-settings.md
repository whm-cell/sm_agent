# WS-02 Data Model, Storage, and Settings

更新时间：2026-06-15
工作流编号：WS-02
工作流名称：Data Model, Storage, and Settings
文档定位：projection document

## 使用边界

- 本文档只保留 workflow 目标、覆盖需求、阶段建议与验收模型。
- 不重复当前完成态、最新验证结果或 smoke 证据。
- 当前执行状态默认以 `working-context`、`handoff`、`status` 与 `traceability-matrix.md` 为准。

## 业务目标

建立本地优先的数据底座，让 catalog、favorites、health/version、explanation、activity 和 settings 共享统一模型。

## 覆盖需求

- REQ-002：Data Model, Storage, and Settings

## 主要模块

- SQLite schema and migrations
- Settings JSON
- Source / CatalogItem / Favorite / HealthCheck / VersionCheck / Explanation / ActivityJob
- Redaction utilities
- Sources and settings commands

## 阶段拆分建议

- STAGE-01：Data Model, Storage, and Settings

## 验收模型

- 首次启动可创建数据库和默认 settings。
- migration 可重复运行。
- 重启后 settings 和 sources 保留。
- 敏感字段不会写入 activity 明文日志。

## 风险与依赖

- 依赖 WS-01 的项目骨架和 typed command 约束。
- 跨平台路径和数据目录需要实现阶段验证。

## 关联文档

- 需求追踪矩阵：[traceability-matrix.md](../traceability-matrix.md)
- 当前阶段 `status`：待后续阶段建立
- 相关 `handoff`：待后续阶段建立
