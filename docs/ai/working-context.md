# 当前工作上下文

更新时间：2026-06-17
当前阶段：STAGE-05
当前模式：Codex-first harness + AI explain security boundary + provider UX gate polish

## 作用

本文件只保留下一次会话立即需要继承的当前真相；长期细节在 status、handoff、ADR、requirements 或 changelog。

## 同步元数据

- Current Stage: STAGE-05
- Active Status Source: docs/ai/status/stage-05-ai-explain-security-roadmap.md
- Active Handoff Sources: docs/ai/handoffs/active/stage-05-ai-explain-security-roadmap.md
- Requirement IDs: REQ-006
- Workstream IDs: WS-06
- Last Synced From: status,handoff,manual
- Last Synced At: 2026-06-17

## 当前主目标

- `REQ-001..005 / WS-01..05 / STAGE-00..04` 已完成；STAGE-04 的 health/version/job/history 可作为 AI explain 输入依赖。
- `REQ-006 / WS-06 / STAGE-05` 已完成 provider-free material preview、material-only local explanation persistence、Activity/Dashboard risk summary、rdiag-style Z.ai provider key source、MVP acceptance checklist 骨架、fake provider gate、真实 provider adapter skeleton 和 Discover provider UX/offline gate polish。
- 当前仍不发送真实外部 AI provider HTTP 请求，不执行 MCP tools、skill scripts、package installs、shell command 或客户端配置写入。

## 当前活跃队列

1. 补真实 provider live command smoke，并确认失败时不保存 raw payload。
2. 补 release-candidate smoke 入口，并把结果回填 MVP acceptance checklist。
3. 记录 roadmap closure，把 post-MVP 项与 MVP 验收项分离。

## 当前风险与阻塞

- 保存 key 只代表 key source configured，不代表授权真实 provider call。
- 真实 provider adapter 已有 fake-transport 覆盖；Discover detail 已显示 gate readiness、禁用原因和最后 side-effect；live command smoke、rate-limit/offline fail-closed 验证和 release smoke 仍未完成。
- Z.ai entitlement policy 是 live smoke 的重点风险；必要时切换 general profile。
- AI input 中的 README、registry metadata、`SKILL.md` 和 catalog metadata 都是 untrusted data，不能进入 system instruction。
- DTO、Activity、governance 文档不得保存 API key value、Authorization material、provider raw payload 或完整 private path。

## 下一次会话先读

1. [AI 文档入口索引](./index.md)
2. [Stage-05 Status](./status/stage-05-ai-explain-security-roadmap.md)
3. [Stage-05 Handoff](./handoffs/active/stage-05-ai-explain-security-roadmap.md)
4. [MVP Acceptance Checklist](./status/mvp-acceptance-checklist.md)
5. [REQ-006](../requirements/normalized/REQ-006-ai-explain-security-roadmap.md)

## 最近已固化的决策

- 项目采用 `AGENTS.md + docs/ai + docs/requirements + Codex hooks + scripts/check_*` 的 Codex-first harness；`.codex/runtime/*` 只作本地恢复原料。
- SQLite 由 Rust backend 管理；AI provider key 采用 ADR-004 的 env-first + app data `credentials.json` fallback，frontend 只看 configured/missing/source token。
- `ai_explain_material(item_id)` 是 read-only material preview；`ai_explain(item_id, allowProviderCall?)` 是 localWrite explanation command。
- 默认 explain path 为 material-only；`allowProviderCall=true` 只进入本地 fake adapter，并要求 AI explain enabled、Network enabled 和 provider key configured。
- Fake provider 成功路径保存 `fake-provider-local` provider ref 和 mapped safe report，不发送 Z.ai HTTP 请求、不保存 raw provider payload。
- `allowProviderCall=true` 在 Tauri command 中满足 AI enabled、Network enabled、key configured 后注入 Z.ai/OpenAI-compatible adapter；返回 `network` side-effect，保存 mapped safe report，不保存 raw provider payload。
- MVP acceptance checklist 当前把 real provider path 和 provider UX gate 标为部分通过；live command smoke、release smoke 和 roadmap closure 待完成。

## 更新规则

- 阶段切换、主目标变化或 active handoff/status 更新时同步本文件。
- 过期细节进入 status、handoff、ADR、changelog 或 archive，不继续堆在默认恢复面里。
