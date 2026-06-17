# AI 文档入口索引

更新时间：2026-06-17
当前阶段：STAGE-07 Signing and Notarization Readiness
当前判断：`REQ-001..006 / WS-01..06 / STAGE-00..05` 已完成；STAGE-06 已生成 clean local beta artifact；STAGE-07 已完成 signing/notarization readiness 检查与 manifest 签名状态表达。当前阻塞是本机缺 Developer ID Application certificate 和 notary profile。

## 入口说明

本文件只做稳定路由。默认阅读链路保持短：`AGENTS.md -> working-context -> current status`。

`.codex/runtime/` 下的 session、observation 和 tool output 属于本地 runtime harness，不作为项目共享真相。

## 默认短链路

1. [项目规则 AGENTS.md](../../AGENTS.md)
2. [当前工作上下文](./working-context.md)
3. [Stage-07 Status](./status/stage-07-signing-notarization-readiness.md)

## 按需入口

- Requirements / scope：[需求入口](../requirements/index.md)、[Traceability Matrix](../requirements/traceability-matrix.md)、[项目计划](./plan.md)。
- Source truth：[REQDOC-001 MCP Skills Browser PRD](../requirements/source/REQDOC-001-mcp-skills-browser-prd.md)、原始 PRD `01原始需求文档/01-prd.md`、阶段拆分 `02阶段拆分/*.md`。
- Reference evidence：[REQDOC-002 brew-browser Reference Evidence](../requirements/source/REQDOC-002-brew-browser-reference.md)。
- Product standards：[Backend API Contract](./standards/mcp-browser-backend-api-contract.md)、[Frontend System](./standards/mcp-browser-frontend-system.md)、[Network Boundary](./security/mcp-browser-network-boundary.md)、[Verification Matrix](./standards/mcp-browser-verification-matrix.md)、[MVP Acceptance Checklist](./status/mvp-acceptance-checklist.md)、[MVP Roadmap Closure](./status/mvp-roadmap-closure.md)、[Stage-06 Packaging Status](./status/stage-06-packaging-beta-distribution.md)、[Stage-07 Signing Readiness](./status/stage-07-signing-notarization-readiness.md)。
- Resume：[Active Handoffs](./handoffs/active)、[Status](./status)、[ADR](./adr)、[Changelog](./changelog)。
- Harness guides：[Harness 可迁移清单](./harness-portability-guide.md)、[新项目 AGENTS 改写指南](./new-project-agents-rewrite-guide.md)、[传统项目接入 Harness 的标准起手式](./traditional-project-harness-kickoff.md)。

## 当前锚点

- 当前 status：[Stage-07 Status](./status/stage-07-signing-notarization-readiness.md)
- 当前 checklist：[MVP Acceptance Checklist](./status/mvp-acceptance-checklist.md)
- 当前 handoff：[Stage-07 Handoff](./handoffs/active/stage-07-signing-notarization-readiness.md)
- 最近 changelog：[2026-06-17 Stage-07 Signing and Notarization Readiness](./changelog/2026-06-17-stage-07-signing-notarization-readiness.md)、[2026-06-17 Stage-06 Packaging and Beta Distribution](./changelog/2026-06-17-stage-06-packaging-beta-distribution.md)、[2026-06-17 Stage-05 Release Closure](./changelog/2026-06-17-stage-05-release-closure.md)
- 当前需求绑定：`未绑定`（post-MVP packaging/beta distribution）
- 当前 ADR：[ADR-001](./adr/ADR-001-brew-browser-style-local-first-desktop-architecture.md)、[ADR-002](./adr/ADR-002-backend-owned-sqlite-storage-boundary.md)、[ADR-003](./adr/ADR-003-reference-only-secret-storage-boundary.md)、[ADR-004](./adr/ADR-004-rdiag-style-ai-provider-profiles-and-local-credentials.md)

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
- Whitespace：`git diff --check`

## 维护规则

- 新增或归档 handoff、status、changelog、ADR 后，只更新稳定入口和当前锚点。
- 本地 runtime harness 文件不加入本索引。
