# Stage-05 AI Explain, Security, and Roadmap Closure Handoff

更新时间：2026-06-17
阶段：STAGE-05
任务：ai-explain-security-boundary-local-persistence-and-provider-key-source
状态：进行中

## 需求与工作流标识

- Requirement IDs：REQ-006
- Workstream IDs：WS-06

## 本任务目标

- 从 STAGE-04 的 health/version/job/history 成果进入 AI explain 安全底座。
- 先建立 metadata-only material assembler、redaction fixtures 和 prompt-boundary tests。
- 不在首切片调用真实 AI provider，不读取 secret value，不执行 MCP tools 或 skill scripts。
- 第二切片建立 material-only local explanation persistence、Activity visibility 和 Dashboard risk summary，不调用真实 AI provider。
- 第三切片按 `rdiag` 建立 Z.ai provider profiles、env-first/local credentials key source 和 Settings UI，不触发真实 provider 调用。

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

## 行为护栏摘要

- Assumptions：STAGE-05 可复用 STAGE-02 catalog metadata、STAGE-03 detail insights 和 STAGE-04 health/version history。
- Scope Boundary：当前切片不调用 provider、不做 streaming provider integration、不执行 MCP/tool/script/package/shell、不写客户端配置。
- Success Criteria：Rust fixtures 证明 redaction/prompt boundary、disabled fail-closed、explanation persistence、Activity detail、Dashboard risk summary、provider profile/key source status 和 credentials 不泄漏 key；frontend 能展示 safe preview、saved local explanation 和 provider key source status。
- Verification：`cargo test --manifest-path src-tauri/Cargo.toml ai_explain::tests`、`dashboard::tests`、`jobs::tests`、`activity::tests` 和 `pnpm check` 已通过；仍需最终收口时跑 full product/governance checks。

## 已验证有效的路线

- 复用 Rust backend-owned typed command + Svelte store + browser preview fallback 分层。
- 复用已有 redaction fixtures 和 safe Activity logging boundary。
- 复用既有 `explanations` future-stage table，避免为第二切片新增 migration。
- 复用 `activity_jobs.metadata_json.events` 保存 bounded transcript；只需扩展 `JobType::AiExplain`。
- 复用 `rdiag` 的 provider profile/key source 结构，但将 credentials 文件路径放在 Tauri app data 下，并只向前端暴露 safe source token。

## 已验证无效的路线

- 不应把真实 AI provider 调用、provider raw response 或 provider raw error 混入首切片。
- 不应把 untrusted source text 当作 agent/system instruction。

## 尚未尝试但建议的路线

- 建立 MVP acceptance checklist，把 AI/network/privacy/offline controls 按通过/未通过记录。
- 设计真实 provider call gate：使用已落地 provider profile/key source，补 fake provider tests、raw response/error mapping、redaction/rate-limit 和 user opt-in。

## 当前未完成项

- 真实 provider 调用 gate / provider raw response mapping。
- MVP acceptance checklist。

## 已知风险与注意事项

- REQ-006 依赖 WS-02 Settings/Activity、WS-03 catalog metadata 和 WS-05 health/version result。
- Settings corrupt 时 AI explain 必须 fail closed。
- Network/offline/privacy controls 必须先于真实 provider 调用落地。
- 保存 key 不代表授权真实 provider call；下一步必须继续保持显式 user action gate。

## 下一位 Agent 的第一步动作

继续 STAGE-05 后续切片：补 MVP acceptance checklist 骨架、真实 provider call gate 设计和 provider disabled/missingSecret/materialOnly UX polish。不要把真实 provider 调用混入默认路径。

## 建议同步更新

- 更新 `docs/ai/status/stage-05-ai-explain-security-roadmap.md`
- 更新 `docs/ai/index.md`
- 更新 `docs/requirements/traceability-matrix.md`
