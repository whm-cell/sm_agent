# AI 文档入口索引

更新时间：2026-06-16
当前阶段：STAGE-04 Health, Version, and Activity Jobs
当前判断：`REQ-004 / WS-04 / STAGE-03` 已完成；`REQ-005 / WS-05 / STAGE-04` 已启动，已完成 JobRunner typed event transcript、fake/local health/version adapter、Activity 写入、Health & Versions UI、Dashboard rollup、`activity_get(job_id)` detail、Tauri `mcp-job-event` stream、item-boundary running cancellation、bounded batch scheduler 和 Favorites latest health/version 状态联动。下一步补 richer Health & Versions history 或做 STAGE-04 收口 review。

## 入口说明

本文件只做稳定路由。默认阅读链路保持短：`AGENTS.md -> working-context -> current status`。

`.codex/runtime/` 下的 session、observation 和 tool output 属于本地 runtime harness，不纳入默认共享阅读面，也不作为项目共享真相。

## 默认短链路

1. [项目规则 AGENTS.md](../../AGENTS.md)
2. [当前工作上下文](./working-context.md)
3. [Stage-04 Health, Version, and Activity Jobs Status](./status/stage-04-health-version-activity-jobs.md)

## 按需入口

- Requirements / scope：[需求入口](../requirements/index.md)、[Traceability Matrix](../requirements/traceability-matrix.md)、[项目计划](./plan.md)。
- Source truth：[REQDOC-001 MCP Skills Browser PRD](../requirements/source/REQDOC-001-mcp-skills-browser-prd.md)、原始 PRD `01原始需求文档/01-prd.md`、阶段拆分 `02阶段拆分/*.md`。
- Reference evidence：[REQDOC-002 brew-browser Reference Evidence](../requirements/source/REQDOC-002-brew-browser-reference.md)。
- Product standards：[Backend API Contract](./standards/mcp-browser-backend-api-contract.md)、[Frontend System](./standards/mcp-browser-frontend-system.md)、[Network Boundary](./security/mcp-browser-network-boundary.md)、[Verification Matrix](./standards/mcp-browser-verification-matrix.md)。
- Resume：[Active Handoffs](./handoffs/active)、[Status](./status)、[ADR](./adr)。
- Harness guides：[Harness 可迁移清单](./harness-portability-guide.md)、[新项目 AGENTS 改写指南](./new-project-agents-rewrite-guide.md)、[传统项目接入 Harness 的标准起手式](./traditional-project-harness-kickoff.md)。

## 当前锚点

- 当前 status：[Stage-04 Health, Version, and Activity Jobs Status](./status/stage-04-health-version-activity-jobs.md)
- 当前 handoff：[Stage-04 Health, Version, and Activity Jobs Handoff](./handoffs/active/stage-04-health-version-activity-jobs.md)
- 最近完成：[Stage-03 Discover, Favorites, and Dashboard UI Status](./status/stage-03-discover-favorites-dashboard-ui.md)、[Stage-03 Discover, Favorites, and Dashboard UI Handoff](./handoffs/active/stage-03-discover-favorites-dashboard-ui.md)
- 最近 changelog：[2026-06-16 Stage-03 Discover, Favorites, and Dashboard UI](./changelog/2026-06-16-stage-03-discover-favorites-dashboard-ui.md)、[2026-06-16 Stage-02 Source Adapters and Indexing](./changelog/2026-06-16-stage-02-source-adapters-indexing.md)
- 当前需求绑定：`REQ-005` / `WS-05`
- 完整 MVP 需求集合：`REQ-001..006` / `WS-01..06`
- 当前 ADR：[ADR-001 brew-browser-style Local-First Desktop Architecture](./adr/ADR-001-brew-browser-style-local-first-desktop-architecture.md)（已采纳，限 STAGE-00 验证范围）、[ADR-002 Backend-Owned SQLite Storage Boundary](./adr/ADR-002-backend-owned-sqlite-storage-boundary.md)、[ADR-003 Reference-Only Secret Storage Boundary](./adr/ADR-003-reference-only-secret-storage-boundary.md)

## 按需 Skills

- `.agents/skills/requirements-traceability-maintenance/`：PRD 导入、REQDOC / REQ / WS、traceability matrix 或技术假设。
- `.agents/skills/harness-maintenance/`：bootstrap、hooks、runtime reducer、session compression、verification、GitHub guardrails 或 code-shape。
- `.agents/skills/progressive-feature-development/`：非平凡 feature、API、storage、architecture 或 testing strategy work。
- `.agents/skills/repo-governed-coding/`：非平凡实现、review、refactor 或显式 governed coding guardrails。

## 常用检查

- Requirements shape：`.codex/hooks/run_with_repo_python.sh scripts/check_requirements_shape.py`
- Governance：`.codex/hooks/run_with_repo_python.sh scripts/check_ai_governance.py`
- Context budget：`.codex/hooks/run_with_repo_python.sh scripts/check_context_budget.py`
- Code shape：`.codex/hooks/run_with_repo_python.sh scripts/check_code_shape.py --all`
- Whitespace：`git diff --check`（仅在 git 仓库中适用）

## 维护规则

- 本文件不展开完整阶段目录，也不维护第二套“下一次会话先读”。
- 新增或归档 `handoff`、`status`、`changelog`、`adr` 后，只更新稳定入口和当前锚点。
- 本地 runtime harness 文件不加入本索引。
