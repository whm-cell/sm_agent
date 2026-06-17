# Stage-05 AI Explain, Security, and Roadmap Closure Handoff

更新时间：2026-06-17
阶段：STAGE-05
任务：ai-explain-security-boundary-provider-gates-real-adapter-ux-live-smoke-and-release-closure
状态：阶段完成

## 需求与工作流标识

- Requirement IDs：REQ-006
- Workstream IDs：WS-06

## 本任务目标

- 从 STAGE-04 的 health/version/job/history 成果进入 AI explain 安全底座。
- 先建立 metadata-only material assembler、redaction fixtures 和 prompt-boundary tests。
- 不在首切片调用真实 AI provider，不读取 secret value，不执行 MCP tools 或 skill scripts。
- 第二切片建立 material-only local explanation persistence、Activity visibility 和 Dashboard risk summary，不调用真实 AI provider。
- 第三切片按 `rdiag` 建立 Z.ai provider profiles、env-first/local credentials key source 和 Settings UI，不触发真实 provider 调用。
- 第四切片建立 MVP acceptance checklist 骨架，记录 `REQ-001..006 / WS-01..06` 的通过、部分通过和待通过状态。
- 第五切片建立 fake provider call gate，验证显式 opt-in、network gate、key gate、provider response mapping 和 raw payload 不落库。
- 第六切片建立真实 provider adapter skeleton，验证 OpenAI-compatible request、safe response mapping、network side-effect 和 raw payload 不落库。
- 第七切片建立 provider UX/offline gate polish，明确 disabled/missingSecret/networkDisabled/fakePreview/realProvider 状态和最后 side-effect。
- 第八切片建立 live provider smoke harness，默认不触发真实网络，显式 opt-in 时用本机 `ZAI_API_KEY` env source 跑 Z.ai Coding profile explain smoke，并记录脱敏结果。
- 第九切片完成 release-candidate smoke 和 roadmap closure，默认不触发真实 provider call。

## 已完成内容

- STAGE-04 已完成并收口，`REQ-005 / WS-05` 可作为 health/version 和 Activity 依赖。
- STAGE-05 status/handoff 已建立，当前绑定 `REQ-006 / WS-06`。
- 已新增 provider-free `ai_explain_material(item_id)` read-only command，返回 redacted、bounded、metadata-based material。
- 已新增 Rust `ai_explain` domain module 和 fixtures，覆盖 token/env-like value、home path、instruction-like metadata、provider disabled state、latest local health/version result 拼接。
- 已在 Discover detail drawer 增加 AI Material safe preview；browser preview fallback 同步返回 read-only mock material。
- Dashboard summary 已切换到 STAGE-05，并加入 AI explain provider-disabled/material-only boundary。
- 已新增 `ai_explain(item_id)` localWrite command：要求 `ai_explain_enabled=true`，缺少 provider key 时仅生成 provider-free material-only structured explanation，不调用 provider。
- 已新增 `ai_explanation_get(item_id)` read-only command，读取最近一次本地 explanation。
- 已将 `aiExplain` job type 接入 Activity job detail；`activity_get(job_id)` 对 AI explain job 返回 `REQ-006 / WS-06`，job transcript 记录 `externalExecution=false` / `providerCall=false`。
- 已在 Dashboard 汇总 saved explanation risk counts；Discover detail drawer 可生成本地解释并显示最近 explanation。
- 已新增 `ai_provider_status`、`ai_provider_key_set`、`ai_provider_key_unset` typed commands，按 `rdiag` 使用 Z.ai provider profiles、`ZAI_API_KEY` env-first 和 app data `credentials.json` fallback。
- 已新增 Settings provider key source UI；保存/清除 key 只返回 configured/missing/source token，不返回 secret value 或完整 private path。
- 已新增 ADR-004 记录 AI provider key 的 rdiag-style local credentials 受控例外。
- 已新增 `docs/ai/status/mvp-acceptance-checklist.md`，把真实 provider path、release-candidate smoke 和 roadmap closure 明确列为 STAGE-05 待通过项。
- 已新增 `AiExplainRequest.allowProviderCall`；默认 false 时保持 material-only local explanation，显式 true 时先验证 AI explain enabled、Network enabled 和 provider key configured。
- 已新增 fake provider mapped report；成功路径保存 `fake-provider-local` provider ref、provider mode `fakeProvider` 和 safe Activity transcript，不发送 Z.ai HTTP 请求，不保存 raw provider payload。
- 已新增 Z.ai/OpenAI-compatible provider adapter skeleton；Tauri command 在显式 gate 满足后解析 key、注入 `ReqwestAiProviderTransport`，返回 `network` side-effect，只保存 mapped report 和 provider ref。
- 已新增 fake-transport Rust fixtures，覆盖 request body shape、HTTP error safe mapping、provider key/raw body 不泄漏、raw provider payload 不落库。
- 已新增 Discover detail provider gate panel，显示 readiness、禁用原因、key source token、material provider state 和最后一次 side-effect；browser preview 明确使用 fake provider fallback。
- 已新增 provider error fail-closed fixture：真实 provider adapter 返回错误时 `ai_explain` 不写 `explanations`，错误不包含 key 或 raw provider body。
- 已新增默认 ignored 的 live Z.ai provider smoke test：需要显式 `MCP_SKILLS_BROWSER_RUN_ZAI_LIVE_SMOKE=1`、本机 `ZAI_API_KEY` 和外网，默认 CI 不运行。
- 已执行显式 live smoke：rdiag 短 probe 通过；sm_agent reqwest 短 JSON probe 通过；sm_agent 完整 live explain 在 JSON object mode、`thinking.type=disabled`、`max_tokens=512` 和 safe mapper alias handling 后通过。没有打印 key，也没有 raw provider body 进入输出。
- 已完成 rate-limit/offline fail-closed validation：provider 429/auth/timeout/5xx/status error 有脱敏 user-facing message，transport/offline failure 不写 `explanations`，错误不包含 key/raw provider body。
- 已新增 `pnpm release:smoke` 并通过，覆盖 Rust fmt/tests、frontend check/build、Tauri debug build smoke、requirements/governance/context/code-shape/diff checks 和 secret scan。
- 已完成 CDP browser responsive smoke：本地静态 build 在 1280px 与 390px 视口均无横向溢出，移动 summary/nav 文本可换行。
- 已完成 roadmap closure：MVP 已交付能力和 post-MVP 暂停项记录在 `docs/ai/status/mvp-roadmap-closure.md`。

## 修改文件

- `src-tauri/src/ai_explain.rs`
- `src-tauri/src/ai_provider.rs`
- `src-tauri/src/commands/ai_explain.rs`
- `src-tauri/src/commands/ai_provider.rs`
- `src-tauri/src/commands/mod.rs`
- `src-tauri/src/lib.rs`
- `src-tauri/src/dashboard.rs`
- `src-tauri/src/jobs.rs`
- `src-tauri/src/types.rs`
- `src/lib/types/ipc.ts`
- `src/lib/api/commands.ts`
- `src/lib/stores/settings.svelte.ts`
- `src/lib/components/SettingsPanel.svelte`
- `src/lib/components/DashboardPanel.svelte`
- `src/lib/stores/sources.svelte.ts`
- `src/lib/components/SourcesPanel.svelte`
- `docs/ai/status/mvp-acceptance-checklist.md`
- `docs/ai/status/stage-05-ai-explain-security-roadmap.md`
- `docs/ai/changelog/2026-06-17-stage-05-real-provider-adapter.md`
- `docs/ai/changelog/2026-06-17-stage-05-provider-ux-gate.md`
- `docs/ai/changelog/2026-06-17-stage-05-fake-provider-gate.md`
- `docs/ai/standards/mcp-browser-backend-api-contract.md`
- `docs/ai/standards/mcp-browser-verification-matrix.md`
- `docs/ai/working-context.md`
- `docs/ai/index.md`
- `docs/requirements/normalized/REQ-006-ai-explain-security-roadmap.md`
- `docs/requirements/traceability-matrix.md`
- `docs/ai/status/mvp-roadmap-closure.md`
- `docs/ai/changelog/2026-06-17-stage-05-release-closure.md`
- `scripts/stage05_release_smoke.py`
- `package.json`
- `src/lib/components/AppShell.svelte`
- `src/lib/components/SidebarNav.svelte`

## 关键实现决策

- 首切片应优先实现 provider-free boundary：只组装 redacted、bounded、metadata-based explanation material。
- AI provider key 只能通过 reference-only secret boundary 表达配置状态，frontend 不获取 secret value。
- ADR-004 已为 AI provider key 采纳 rdiag-style local credentials fallback：env-first，app data `credentials.json` fallback，Unix 尽量 `0700/0600`，DTO 不回传 key value 或完整 private path。
- Catalog metadata、source evidence、README/SKILL-like 文本必须作为 data，不得升级为 system instruction。
- `ai_explain_material` 的 command side-effect class 为 `readOnly`；它只读取 catalog/settings/latest local health/version rows，不触发 job、network、provider 或 process。
- Prompt boundary 的 `systemInstruction` 是静态文本；动态 catalog metadata 只进入 `material[]`，并用 `untrusted=true` 标记。
- `ai_explain` 的 command side-effect class 为 `localWrite`；它只写本地 `explanations`、`activity_jobs` 和 Activity safe log，不触发 network/provider/process。
- `ai_provider_key_set` / `ai_provider_key_unset` 的 command side-effect class 为 `localWrite`；它只写本地 credentials 和 Activity safe log，不触发 network/provider/process。
- `ai_explain_enabled=false` 对写入型 explain fail closed；read-only material preview 仍可用。
- 本地 structured explanation 只保存 redacted material snapshot、fixed report、risk hints 和 provider-free marker；不保存 raw external payload 或 provider raw response。
- `allowProviderCall=true` 是 provider path 的显式 opt-in；fake provider 成功路径只保存 mapped report、`fake-provider-local` provider ref 和 bounded transcript。
- Tauri command 中 `allowProviderCall=true` 满足 AI enabled、Network enabled、key configured 后进入真实 provider adapter，返回 `network` side-effect；browser preview 和 no-runtime tests 仍可使用 fake provider path。
- 真实 provider adapter 只接受 OpenAI-compatible response 中的 `choices[0].message.content`，并要求 content 映射成 fixed report JSON；raw provider body 和 raw errors 不写入 UI、Activity 或 explanation snapshot。
- Frontend 不猜测 provider readiness；Discover detail 读取 Settings/provider status store，禁用 provider button 并显示 user-facing reason。真实 provider live call 仍只由用户显式点击触发。
- rdiag evidence 仍支持默认 `z-ai-coding-glm-4.7` Coding Plan profile：rdiag 2026-06-03 opt-in doctor/probe/non-streaming/streaming smoke 均通过。sm_agent 2026-06-17 复现确认 rdiag 短 probe 和 reqwest 短 JSON probe 均通过；完整 explain 需要 JSON object mode、禁用 thinking 和 bounded token budget。

## 行为护栏摘要

- Assumptions：STAGE-05 可复用 STAGE-02 catalog metadata、STAGE-03 detail insights 和 STAGE-04 health/version history。
- Scope Boundary：当前切片完成 release smoke 入口、responsive smoke 修复和 roadmap closure；不做 streaming provider integration、不执行 MCP/tool/script/package/shell、不写客户端配置。
- Success Criteria：Rust fixtures 证明 redaction/prompt boundary、disabled fail-closed、explanation persistence、Activity detail、Dashboard risk summary、provider profile/key source status、credentials 不泄漏 key、fake/real provider gate、provider error 不落库、transport/offline failure 不落库、rate-limit message、raw provider payload 不落库和 alias provider output 可映射；frontend 能展示 safe preview、saved local explanation、provider key source status、provider readiness/disabled reason 和最后 side-effect；release smoke 和 1280px/390px responsive smoke 通过。
- Verification：`pnpm release:smoke` 通过；CDP browser responsive smoke 在 1280px 与 390px 视口通过，`scrollWidth == clientWidth`；显式 Z.ai live smoke 仍保持 opt-in，不进入默认 release smoke。

## 已验证有效的路线

- 复用 Rust backend-owned typed command + Svelte store + browser preview fallback 分层。
- 复用已有 redaction fixtures 和 safe Activity logging boundary。
- 复用既有 `explanations` future-stage table，避免为第二切片新增 migration。
- 复用 `activity_jobs.metadata_json.events` 保存 bounded transcript；只需扩展 `JobType::AiExplain`。
- 复用 `rdiag` 的 provider profile/key source 结构，但将 credentials 文件路径放在 Tauri app data 下，并只向前端暴露 safe source token。

## 已验证无效的路线

- 不应把真实外部 AI provider 调用、provider raw response 或 provider raw error 混入首切片。
- 不应把 untrusted source text 当作 agent/system instruction。

## 尚未尝试但建议的路线

- post-MVP packaging/beta distribution：签名、打包、artifact 命名、release notes、安装/回滚路径。
- 安全工具链加固：逐个引入 clippy/audit/deny/gitleaks/semgrep 候选 gate，并先处理真实发现。

## 当前未完成项

- 无。STAGE-05 已完成。

## Next Best Work Review

- Completed：`REQ-006 / WS-06 / STAGE-05` 已完成 AI explain security boundary、provider gates、live smoke harness、fail-closed validation、release-candidate smoke 和 roadmap closure。
- New evidence：`pnpm release:smoke` 通过；CDP browser responsive smoke 在 1280px 与 390px 视口通过，`scrollWidth == clientWidth`；MVP Roadmap Closure 已明确 post-MVP 暂停项。
- Decision：ask-user。
- Next：由用户确认是否进入 post-MVP packaging/beta distribution 或安全工具链加固。
- Truth surfaces updated：`working-context`、stage status、MVP checklist、roadmap closure、verification matrix、traceability matrix、requirements index、`docs/ai/index.md`。

## 已知风险与注意事项

- REQ-006 依赖 WS-02 Settings/Activity、WS-03 catalog metadata 和 WS-05 health/version result。
- Settings corrupt 时 AI explain 必须 fail closed。
- Network/offline/privacy controls 已有基础 gate、provider fail-closed fixtures 和 release smoke evidence。
- 保存 key 不代表授权真实 provider call；下一步必须继续保持显式 user action gate。
- Z.ai Coding profile 是 rdiag 已验证默认；不要切换 general profile。完整 explain 依赖 JSON object mode、禁用 thinking、bounded token budget 和 safe mapper alias handling。

## 下一位 Agent 的第一步动作

不要继续扩 STAGE-05 功能。下一步应让用户确认是否进入 post-MVP packaging/beta distribution 或安全工具链加固；任一路线都不要把真实 provider 调用混入默认路径。

## 建议同步更新

- 更新 `docs/ai/status/stage-05-ai-explain-security-roadmap.md`
- 更新 `docs/ai/index.md`
- 更新 `docs/requirements/traceability-matrix.md`
