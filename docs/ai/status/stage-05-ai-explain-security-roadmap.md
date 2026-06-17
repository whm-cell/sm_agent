# Stage-05 AI Explain, Security, and Roadmap Closure Status

更新时间：2026-06-17
阶段：STAGE-05
状态：阶段完成（material/local persistence、provider key source、provider gates、UX polish、live smoke harness、真实 live explain、fail-closed validation、release smoke 与 roadmap closure 已完成）

## 需求与工作流标识

- Requirement IDs：REQ-006
- Workstream IDs：WS-06

## 当前阶段目标

- 建立 metadata-only AI explanation material boundary、redaction 和 prompt-injection 防护。
- 在不执行工具、不默认联网的前提下，交付 structured explanation、Activity visibility、Dashboard risk summary 和 provider gate。
- 用 MVP acceptance checklist 收口 `REQ-001..006 / WS-01..06`，并标清 release smoke 与 post-MVP 路线图。

## 当前完成度

- 已完成：AI material boundary、redaction/prompt-boundary fixtures、local explanation persistence、Activity detail、Dashboard risk summary 和 Discover safe preview。
- 已完成：rdiag-style Z.ai provider profiles/key source、Settings UI、fake provider gate、真实 provider adapter skeleton、provider UX/offline polish 和 ADR-004。
- 已完成：live provider smoke harness、真实 Z.ai live explain success smoke、rate-limit/offline fail-closed validation 和 raw provider payload no-save boundary。
- 已完成：MVP acceptance checklist、`pnpm release:smoke`、Tauri debug build smoke、CDP browser responsive smoke 和 roadmap closure。

## 本阶段关键成果

- AI explain 已形成 read-only material preview、localWrite explanation persistence、provider key source、fake/real provider gate、UX readiness、显式 live smoke harness、真实 live explain success smoke 和 fail-closed provider error handling 的最小闭环。
- Activity、Dashboard、Discover detail 和 Settings 已接入当前 STAGE-05 状态。
- MVP acceptance checklist 已把 `REQ-001..006 / WS-01..06`、release-candidate verification 和 roadmap closure 标为通过。

## 风险与阻塞

- 默认产品路径不发送真实外部 AI provider HTTP 请求；只有显式 `allowProviderCall=true` 且 Network/key gate 满足时才进入 provider path。不执行 MCP tools、skill scripts、package installs、shell command 或客户端配置写入。
- Provider DTO 只返回 configured/missing/source token，不返回 key value、Authorization material 或完整 private path。
- External README、registry metadata、`SKILL.md` 和 catalog metadata 都是 untrusted data；dynamic content 不进入 system instruction。
- Fake/real provider path 都不保存 raw provider payload；Activity 和 explanation snapshot 只保存 bounded safe summary。
- 2026-06-17 显式 live smoke 使用本机 `ZAI_API_KEY` env source 和默认 Z.ai Coding profile；JSON object mode、禁用 thinking、bounded token budget 和 safe mapper 后通过，未打印 key、未暴露 raw provider body。

## 下一阶段重点

1. 由用户确认是否进入 post-MVP packaging/beta distribution。
2. 若进入安全工具链加固，先逐个引入 clippy/audit/deny/gitleaks/semgrep 候选 gate，不一次性扩大默认阻塞面。

## 验收判断

- STAGE-05 已达到 REQ-006 验收条件。
- 已通过：AI material boundary、local explanation persistence、Activity/Dashboard risk visibility、provider key source、MVP checklist、fake provider explain gate、real provider adapter skeleton、provider UX/offline gate polish、live provider smoke harness、provider error fail-closed fixture、rate-limit/offline fail-closed validation、真实 provider live explain success smoke、MVP release-candidate smoke 和路线图收口。

## 关联文档

- [REQ-006 AI Explain, Security, and Roadmap Closure](../../requirements/normalized/REQ-006-ai-explain-security-roadmap.md)
- [WS-06 AI Explain, Security, and Roadmap Closure](../../requirements/workstreams/WS-06-ai-explain-security-roadmap.md)
- [MCP Browser Backend API Contract](../standards/mcp-browser-backend-api-contract.md)
- [ADR-004 rdiag-style AI Provider Profiles And Local Credentials](../adr/ADR-004-rdiag-style-ai-provider-profiles-and-local-credentials.md)
- [MVP Acceptance Checklist](./mvp-acceptance-checklist.md)
- [STAGE-05 Handoff](../handoffs/active/stage-05-ai-explain-security-roadmap.md)
