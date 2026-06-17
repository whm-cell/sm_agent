# 当前工作上下文

更新时间：2026-06-17
当前阶段：STAGE-05
当前模式：Codex-first harness + AI explain security boundary + provider fail-closed validation passed + release closure pending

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
- `REQ-006 / WS-06 / STAGE-05` 已完成 provider-free material preview、material-only local explanation persistence、Activity/Dashboard risk summary、rdiag-style Z.ai provider key source、MVP acceptance checklist 骨架、fake provider gate、真实 provider adapter skeleton、Discover provider UX/offline gate polish、live smoke harness、真实 Z.ai live explain success smoke 和 rate-limit/offline fail-closed validation。
- 默认产品路径仍不发送真实外部 AI provider HTTP 请求；只有显式 `allowProviderCall=true` 且 Network/key gate 满足时才进入 provider path。本次显式 live smoke 使用默认 Z.ai Coding profile 成功映射 structured explanation，未打印 key、未保存 raw provider payload。
- 仍不执行 MCP tools、skill scripts、package installs、shell command 或客户端配置写入。

## 当前活跃队列

1. 补 release-candidate smoke 入口，并把结果回填 MVP acceptance checklist。
2. 记录 roadmap closure，把 post-MVP 项与 MVP 验收项分离。

## 当前风险与阻塞

- 保存 key 只代表 key source configured，不代表授权真实 provider call。
- 真实 provider adapter 已有 fake-transport 覆盖；Discover detail 已显示 gate readiness、禁用原因和最后 side-effect；最新显式 live run 已通过；rate-limit/offline transport failure 已覆盖脱敏 remediation 和 no-save fixture。下一步进入 release smoke。
- Z.ai endpoint `HEAD` 可达且 rdiag 证据支持默认 Coding profile；sm_agent 已采用 JSON object mode、`thinking.type=disabled` 和 bounded token budget，避免完整 explain prompt 触发长耗时。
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
- Provider request 使用 OpenAI-compatible JSON object mode、`thinking.type=disabled` 和 `max_tokens=512`；safe mapper 支持 fixed fields、常见 alias 和嵌套 `report/result/data/evaluation` wrapper。
- Provider 429/auth/timeout/5xx/error transport 都映射为脱敏 `NETWORK_ERROR`；429 显示 rate-limit remediation，transport/offline failure 不写 `explanations`。
- 新增默认 ignored 的 live smoke test：`MCP_SKILLS_BROWSER_RUN_ZAI_LIVE_SMOKE=1 cargo test --manifest-path src-tauri/Cargo.toml ai_explain::tests::ai_explain_live_zai_provider_smoke_maps_response_without_raw_payload -- --ignored --nocapture`。2026-06-17 显式运行通过，未暴露 key。
- MVP acceptance checklist 当前把 real provider path、provider UX/offline gate 和 MVP privacy/offline controls 标为通过；release smoke 和 roadmap closure 待完成。

## 更新规则

- 阶段切换、主目标变化或 active handoff/status 更新时同步本文件。
- 过期细节进入 status、handoff、ADR、changelog 或 archive，不继续堆在默认恢复面里。
