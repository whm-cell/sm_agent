# Stage-04 Health, Version, and Activity Jobs Handoff

更新时间：2026-06-16
阶段：STAGE-04
任务：local-health-version-job-slice
状态：已完成

## 需求与工作流标识

- Requirement IDs：REQ-005
- Workstream IDs：WS-05

## 本任务目标

- 从 STAGE-03 的 cached catalog、Dashboard 和 Activity 进入 STAGE-04 job 层。
- 建立首个 backend-owned health/version job slice：typed request/response、structured events、SQLite job/results、Activity safe log。
- 先用 cached catalog metadata 做 deterministic fake/local evaluation，不触发真实网络、MCP initialize、skill script 或外部进程。

## 已完成内容

- STAGE-04 status/handoff 已建立，当前绑定 `REQ-005 / WS-05`。
- 技术计划已确认首切片范围：JobRunner typed event contract、fake/local health/version adapter、Activity 写入 fixture。
- 已新增 Rust `jobs` domain module，支持 `health_check(_many)`、`version_check(_many)` 和 `jobs_cancel` typed command。
- Health/version command 返回 `JobRunState`，包含 job record、structured event transcript、result rows 和 summary；command side effect 为 `localWrite`。
- Health/version 结果写入既有 `health_checks` / `version_checks` / `activity_jobs` 表，并通过 `activity::record_activity` 写 Activity safe log。
- Dashboard 读取 health/version rollup；前端新增 Health & Versions 面板，可对 cached catalog 显式运行本地 health/version jobs。

## 修改文件

- `src-tauri/src/jobs.rs`
- `src-tauri/src/commands/jobs.rs`
- `src-tauri/src/dashboard.rs`
- `src-tauri/src/types.rs`
- `src-tauri/src/lib.rs`
- `src-tauri/src/commands/mod.rs`
- `src/lib/types/ipc.ts`
- `src/lib/api/commands.ts`
- `src/lib/stores/jobs.svelte.ts`
- `src/lib/components/HealthPanel.svelte`
- `src/lib/components/DashboardPanel.svelte`
- `src/lib/components/AppShell.svelte`

## 关键实现决策

- 首切片返回 structured event transcript，不做真实 Tauri streaming subscription。
- Health/version command side effect 为 `localWrite`，因为会写 `activity_jobs`、`health_checks`、`version_checks` 和 Activity safe log。
- Evaluation 只读取 cached catalog metadata：有 cached capability 或 Agent Skill manifest metadata 时可返回 `ok`；缺少信号时返回 `unknown`；不打开或执行 scripts。
- Version check 只基于 cached metadata 中已有 `version` / `latestReleaseTag` 等字段；不二次请求 release/tag。

## 行为护栏摘要

- Assumptions：STAGE-04 可使用既有 SQLite reference tables；首切片允许同步 command 返回 event transcript。
- Scope Boundary：不真实 streaming、不做 real cancellation runtime、不执行 MCP/tool/script/package/shell，不新增 Tauri capability。
- Success Criteria：Rust tests 覆盖 single/many health/version job、result persistence、Activity event redaction 和 Dashboard rollup。
- Verification：`cargo test --manifest-path src-tauri/Cargo.toml jobs::tests`、`cargo test --manifest-path src-tauri/Cargo.toml dashboard::tests`、`cargo test --manifest-path src-tauri/Cargo.toml`、`pnpm check`、`pnpm build`。

## 已验证有效的路线

- 复用现有 Rust domain module + thin Tauri command + TS browser-preview fallback 分层。
- 复用 `activity::record_activity` 作为 safe log 写入点。
- 复用既有 future-stage reference tables，避免在首切片新增复杂 event persistence schema。

## 已验证无效的路线

- 不应把真实 MCP initialize、skill script execution 或 release/tag fetch 混入首切片。

## 尚未尝试但建议的路线

- 后续切片可把当前 event transcript 升级为 per-job channel streaming，并补真正的 running cancellation token。
- 后续 UI 可让 Favorites 支持 health/version filter。

## 当前未完成项

- 真实 streaming subscription 和 running cancellation token。
- `activity_get(job_id)` detail command。
- Favorites health/version 状态联动。

## 已知风险与注意事项

- `activity_jobs` 现有 schema 没有 event table；首切片把 bounded event transcript 写入 job metadata 和 Activity event 摘要，不创建复杂 event persistence 表。
- 批量 job 默认最大并发 5 是 contract 要求；首切片同步执行时仍应在 response summary 中保留 requested/batched/partial 语义。

## Next Best Work Review

- Completed：`REQ-005 / WS-05 / STAGE-04` first local health/version job slice，包含 typed commands、structured event transcript、SQLite result persistence、Activity safe log、Dashboard rollup 和 Health & Versions UI。
- New evidence：`jobs::tests`、`dashboard::tests`、full Rust tests、Svelte check/build、Tauri debug no-bundle build、Playwright 1280px/390px browser smoke 均已通过；首切片可在 cached catalog metadata 边界内完成 health/version rollup。
- Decision：continue。
- Next：补真实 streaming subscription、running cancellation token、`activity_get(job_id)` detail command，并把 Favorites 与 health/version 状态联动。
- Truth surfaces updated：`working-context`、`status`、`handoff`、backend API contract、verification matrix、traceability matrix、requirements index、`docs/ai/index.md`。

## 下一位 Agent 的第一步动作

继续 `REQ-005 / WS-05 / STAGE-04`：优先补真实 streaming subscription、running cancellation token 和 `activity_get(job_id)`，保持 cached metadata/no execution 边界。
