# 需求追踪矩阵

更新时间：2026-06-15
当前状态：首批 PRD traceability 已建立；当前执行入口为 `REQ-001 / WS-01 / STAGE-00`。

## 目的

本文件用于把原始需求文档、标准化需求、工作流、开发阶段和验证信息串联起来。

## 使用说明

- 每个原始需求文档应先有 `REQDOC-XX`。
- 标准化后拆成 `REQ-XXX`。
- 开发侧按 `WS-XX` 工作流组织。
- 阶段执行按 `STAGE-XX` 推进。
- `docs/ai/` 下的 `handoff`、`status`、runtime reducer 草稿若引用了 `REQ-XXX` / `WS-XX`，应与本矩阵保持一致。

## 矩阵

| 原始文档 | 标准化需求 | 工作流 | 开发阶段 | 当前状态 | 验收/测试 |
| --- | --- | --- | --- | --- | --- |
| REQDOC-001 | REQ-001 Product Scope and Architecture | WS-01 Product Scope and Architecture | STAGE-00 | 进行中 | 应用骨架启动、主导航空状态、只读 `dashboard_summary()` mock command、安全边界文档 |
| REQDOC-001 | REQ-002 Data Model, Storage, and Settings | WS-02 Data Model, Storage, and Settings | STAGE-01 | 待开始 | SQLite schema、migration、settings、脱敏规则和持久化 smoke |
| REQDOC-001 | REQ-003 Source Adapters and Indexing | WS-03 Source Adapters and Indexing | STAGE-02 | 待开始 | 至少 3 类来源同步到 catalog，本地 `SKILL.md` 可索引，无网络可搜缓存 |
| REQDOC-001 | REQ-004 Discover, Favorites, and Dashboard UI | WS-04 Discover, Favorites, and Dashboard UI | STAGE-03 | 待开始 | 搜索、详情、收藏、导入导出和 Dashboard 缓存数据可用 |
| REQDOC-001 | REQ-005 Health, Version, and Activity Jobs | WS-05 Health, Version, and Activity Jobs | STAGE-04 | 待开始 | 测活/版本 job 可流式记录、可取消、写入 Activity 历史 |
| REQDOC-001 | REQ-006 AI Explain, Security, and Roadmap Closure | WS-06 AI Explain, Security, and Roadmap Closure | STAGE-05 | 待开始 | AI 解释结构化、脱敏、风险摘要、MVP 总体验收和路线图收口 |
