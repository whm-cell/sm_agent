# WS-04 Discover, Favorites, and Dashboard UI

更新时间：2026-06-16
工作流编号：WS-04
工作流名称：Discover, Favorites, and Dashboard UI
文档定位：projection document

## 使用边界

- 本文档只保留 workflow 目标、覆盖需求、阶段建议与验收模型。
- 不重复当前完成态、最新验证结果或 smoke 证据。
- 当前执行状态默认以 `working-context`、`handoff`、`status` 与 `traceability-matrix.md` 为准。

## 业务目标

把本地 catalog 和收藏数据转化为可用桌面体验：Dashboard、Discover、详情抽屉、Favorites 和 Settings。

## 覆盖需求

- REQ-004：Discover, Favorites, and Dashboard UI

## 主要模块

- Dashboard summary UI
- Discover search, filters, sort, result list
- Detail Panel
- Favorites list, notes, tags, import/export
- Settings basics
- Activity drawer shell
- Cmd+K command palette, detail drawer, and frontend state boundary

## 阶段拆分建议

- STAGE-03：Discover, Favorites, and Dashboard UI

## 验收模型

- 搜索结果可收藏并立即出现在 Favorites。
- 收藏、备注和标签重启后保留。
- 收藏可导出并重新导入。
- 详情抽屉展示 capabilities 或 Skill 摘要。
- Dashboard 无网络时显示缓存数据。
- UI 遵守 dense desktop management app 规范，不出现营销页或误导性的自动安装/写配置入口。

## 风险与依赖

- 依赖 WS-02 的持久化与 WS-03 的 catalog/search。
- UI 中的安装/配置入口在 MVP 只能占位或手动提示。
- 前端组件通过 store/action 层调用 typed IPC，不在组件中散落 backend invocation 或外部 fetch。

## 关联文档

- 需求追踪矩阵：[traceability-matrix.md](../traceability-matrix.md)
- 参考证据：[REQDOC-002 brew-browser Reference Evidence](../source/REQDOC-002-brew-browser-reference.md)
- 相关标准：[MCP Browser Frontend System](../../ai/standards/mcp-browser-frontend-system.md)
- 当前阶段 `status`：[Stage-03 Discover, Favorites, and Dashboard UI Status](../../ai/status/stage-03-discover-favorites-dashboard-ui.md)
- 相关 `handoff`：[Stage-03 Discover, Favorites, and Dashboard UI Handoff](../../ai/handoffs/active/stage-03-discover-favorites-dashboard-ui.md)
