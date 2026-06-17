# Stage-05 AI Explain, Security, and Roadmap Closure Status

更新时间：2026-06-17
阶段：STAGE-05
状态：进行中（material/local persistence、provider key source、provider gates、UX polish、live smoke harness、真实 live explain 与 fail-closed validation 已完成；release closure 待完成）

## 需求与工作流标识

- Requirement IDs：REQ-006
- Workstream IDs：WS-06

## 当前阶段目标

- 建立 metadata-only AI explanation material boundary、redaction 和 prompt-injection 防护。
- 在不执行工具、不默认联网的前提下，交付 structured explanation、Activity visibility、Dashboard risk summary 和 provider gate。
- 用 MVP acceptance checklist 收口 `REQ-001..006 / WS-01..06`，并标清 release smoke 与 post-MVP 路线图。

## 当前完成度

- 已完成：`ai_explain_material(item_id)` read-only material preview、redaction fixtures、prompt-boundary fixtures、Discover safe preview 和 Dashboard STAGE-05 summary。
- 已完成：`ai_explain(item_id)` material-only local write、`ai_explanation_get(item_id)`、`explanations` persistence、Activity `aiExplain` detail 和 Dashboard saved explanation risk counts。
- 已完成：rdiag-style Z.ai provider profiles、`ZAI_API_KEY` env-first、本地 `credentials.json` fallback、provider key source commands、Settings UI 和 ADR-004。
- 已完成：MVP acceptance checklist 骨架，覆盖 `REQ-001..006 / WS-01..06` 的通过、部分通过和待通过状态。
- 已完成：fake provider gate；`ai_explain(item_id, allowProviderCall=true)` 要求 AI explain enabled、Network enabled 和 provider key configured，成功时保存 `fake-provider-local` mapped explanation。
- 已完成：真实 provider adapter skeleton；Tauri command 在显式 gate 满足时解析 key、发起 Z.ai/OpenAI-compatible chat-completions 请求、返回 `network` side-effect，并只保存 mapped safe report。
- 已完成：Discover detail provider UX polish；显示 gate readiness、disabled/missingSecret/networkDisabled/fake-preview/real-provider 说明、key source token 和最后一次 side-effect。
- 已完成：live provider smoke harness；新增默认 ignored 的显式 Z.ai live smoke test，并新增 provider error fail-closed fixture，覆盖 provider error 时 explanation 不落库、key/raw body 不泄漏。
- 已完成：真实 Z.ai live explain success smoke；request 使用 JSON object mode、`thinking.type=disabled` 和 bounded token budget，safe mapper 支持 fixed fields、常见 alias 和嵌套 wrapper。
- 已完成：rate-limit/offline fail-closed validation；provider 429/auth/timeout/5xx/error transport 都映射为脱敏 `NETWORK_ERROR`，429 有 rate-limit 提示，transport/offline failure 不写 `explanations`。
- 未完成：release-candidate smoke 和 roadmap closure。

## 本阶段关键成果

- AI explain 已形成 read-only material preview、localWrite explanation persistence、provider key source、fake/real provider gate、UX readiness、显式 live smoke harness、真实 live explain success smoke 和 fail-closed provider error handling 的最小闭环。
- Activity、Dashboard、Discover detail 和 Settings 已接入当前 STAGE-05 状态。
- MVP acceptance checklist 已把完成项、部分通过项和待通过项分开记录。

## 风险与阻塞

- 默认产品路径不发送真实外部 AI provider HTTP 请求；只有显式 `allowProviderCall=true` 且 Network/key gate 满足时才进入 provider path。不执行 MCP tools、skill scripts、package installs、shell command 或客户端配置写入。
- Provider DTO 只返回 configured/missing/source token，不返回 key value、Authorization material 或完整 private path。
- External README、registry metadata、`SKILL.md` 和 catalog metadata 都是 untrusted data；dynamic content 不进入 system instruction。
- Fake/real provider path 都不保存 raw provider payload；Activity 和 explanation snapshot 只保存 bounded safe summary。
- 2026-06-17 显式 live smoke 使用本机 `ZAI_API_KEY` env source 和默认 Z.ai Coding profile 触发真实 POST。首次完整 explain POST 在 30s 内失败；对齐 Z.ai JSON object mode、禁用 thinking、收敛 token budget 并增强 safe mapper 后，真实 live explain smoke 通过。未打印 key、未暴露 raw provider body。`HEAD` 到 Coding/general chat-completions endpoint 可达并返回 401，rdiag 证据仍支持默认 Coding profile。

## 下一阶段重点

1. 建立 release-candidate smoke 入口，并将结果回填 MVP checklist。
2. 记录 roadmap closure，把 post-MVP 项与 MVP 验收项分离。

## 验收判断

- STAGE-05 尚未达到完整 REQ-006 验收条件。
- 已部分通过：AI material boundary、local explanation persistence、Activity/Dashboard risk visibility、provider key source、MVP checklist skeleton、fake provider explain gate、real provider adapter skeleton、provider UX/offline gate polish、live provider smoke harness、provider error fail-closed fixture、rate-limit/offline fail-closed validation 和真实 provider live explain success smoke。
- 待通过：MVP release-candidate smoke 和路线图收口。

## 关联文档

- [REQ-006 AI Explain, Security, and Roadmap Closure](../../requirements/normalized/REQ-006-ai-explain-security-roadmap.md)
- [WS-06 AI Explain, Security, and Roadmap Closure](../../requirements/workstreams/WS-06-ai-explain-security-roadmap.md)
- [MCP Browser Backend API Contract](../standards/mcp-browser-backend-api-contract.md)
- [ADR-004 rdiag-style AI Provider Profiles And Local Credentials](../adr/ADR-004-rdiag-style-ai-provider-profiles-and-local-credentials.md)
- [MVP Acceptance Checklist](./mvp-acceptance-checklist.md)
- [STAGE-05 Handoff](../handoffs/active/stage-05-ai-explain-security-roadmap.md)
