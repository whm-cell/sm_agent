# WS-05 Health, Version, and Activity Jobs

更新时间：2026-06-15
工作流编号：WS-05
工作流名称：Health, Version, and Activity Jobs
文档定位：projection document

## 使用边界

- 本文档只保留 workflow 目标、覆盖需求、阶段建议与验收模型。
- 不重复当前完成态、最新验证结果或 smoke 证据。
- 当前执行状态默认以 `working-context`、`handoff`、`status` 与 `traceability-matrix.md` 为准。

## 业务目标

让来源同步、测活、版本检测和索引构建等耗时操作可异步执行、流式可见、可取消并可追踪。

## 覆盖需求

- REQ-005：Health, Version, and Activity Jobs

## 主要模块

- JobRunner
- Tauri per-job streaming
- Activity history
- Health check commands
- Version check commands
- Dashboard/Favorites status rollups

## 阶段拆分建议

- STAGE-04：Health, Version, and Activity Jobs

## 验收模型

- MCP server 显示 OK、Broken、Auth Required、Unknown。
- Skill 显示 manifest 是否有效。
- 批量测活可取消。
- 测活和版本结果写入历史。
- Dashboard 和 Favorites 可按健康/版本状态联动。

## 风险与依赖

- 依赖 WS-02 的模型、WS-03 的 catalog、WS-04 的 UI 展示。
- 不默认调用具体 MCP tool，不运行 skill script，不上传凭据。

## 关联文档

- 需求追踪矩阵：[traceability-matrix.md](../traceability-matrix.md)
- 当前阶段 `status`：待后续阶段建立
- 相关 `handoff`：待后续阶段建立
