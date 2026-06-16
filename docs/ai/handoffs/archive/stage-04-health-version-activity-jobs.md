# Stage-04 Health, Version, and Activity Jobs Handoff

更新时间：2026-06-16
阶段：STAGE-04
任务：local-health-version-job-slice + activity-job-detail-slice + streaming-cancel-slice + bounded-scheduler-slice + favorites-status-linkage-slice + item-history-slice
状态：已完成
归档：STAGE-04 closure 后归档，当前 active handoff 已切换到 STAGE-05。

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
- 已新增 `activity_get(job_id)` read-only detail command；Activity list summary 暴露 safe `jobId`，Activity drawer 和 Health panel 可打开 job detail。
- 已新增 `mcp-job-event` Tauri event stream；health/version command 开始时写入 running row，每个 event 增量持久化到 bounded transcript，并允许 `jobs_cancel` 在 item 边界取消 running batch。
- 已新增 bounded batch scheduler；批量 health/version 每批最多调度 5 个 item，发出 progress event，纯 cached metadata evaluation 可并行，SQLite/result/event 写入保持主路径串行。
- Frontend `JobRunSummary`、browser preview、Health Last Job 和 Activity job detail 已显示 scheduler 摘要。
- `favorites_list` 已拼接每个 favorite 的 latest local health/version 结果快照；Favorites saved list 已显示 linked counts、status chips，并支持按 health/version 状态过滤。
- 已新增 `jobs_history` read-only command；Health & Versions 面板可按 catalog item 展示最近 health/version result history。
- STAGE-04 closure review 已通过，下一阶段切换到 `REQ-006 / WS-06 / STAGE-05`。

## 修改文件

- `src-tauri/src/jobs.rs`
- `src-tauri/src/activity.rs`
- `src-tauri/src/commands/activity.rs`
- `src-tauri/src/commands/jobs.rs`
- `src-tauri/src/dashboard.rs`
- `src-tauri/src/types.rs`
- `src-tauri/src/lib.rs`
- `src-tauri/src/commands/mod.rs`
- `src/lib/types/ipc.ts`
- `src/lib/api/commands.ts`
- `src/lib/stores/activity.svelte.ts`
- `src/lib/stores/jobs.svelte.ts`
- `src/lib/components/ActivityDrawer.svelte`
- `src/lib/components/HealthPanel.svelte`
- `src/lib/components/FavoritesPanel.svelte`
- `src/lib/components/DashboardPanel.svelte`
- `src/lib/components/AppShell.svelte`

## 关键实现决策

- Tauri command 路径通过 `mcp-job-event` 发出 typed event stream；browser preview 保留 transcript fallback。
- Health/version command side effect 为 `localWrite`，因为会写 `activity_jobs`、`health_checks`、`version_checks` 和 Activity safe log。
- Evaluation 只读取 cached catalog metadata：有 cached capability 或 Agent Skill manifest metadata 时可返回 `ok`；缺少信号时返回 `unknown`；不打开或执行 scripts。
- Version check 只基于 cached metadata 中已有 `version` / `latestReleaseTag` 等字段；不二次请求 release/tag。
- `activity_get(job_id)` 只读取 `activity_jobs.metadata_json` 中的 bounded transcript，并通过 health/version result metadata 的 `jobId` 关联结果；不新增 event table 或迁移。
- `jobs_cancel` 不终止进程或线程；它标记 running job row，batch 在下一个 item 边界读取 cancellation token 并返回 `cancelled`。
- Bounded scheduler 只并行处理已加载的 catalog DTO 和 fake/local evaluation；不把 SQLite connection、MCP initialize、network fetch 或 external process 放进 worker。
- Favorites status linkage 只读取本地 `health_checks` / `version_checks` 最新行；不重新运行 job、不读取外部 release/tag、不改变 Favorites JSON import/export payload。
- `jobs_history` 只读取本地 `health_checks` / `version_checks` 最近 rows；limit 默认 10、最大 25，不触发 job execution、network fetch、MCP initialize 或 release/tag 读取。

## 行为护栏摘要

- Assumptions：STAGE-04 可使用既有 SQLite reference tables；首切片允许同步 command 返回 event transcript。
- Scope Boundary：不执行 MCP/tool/script/package/shell，不新增 Tauri capability；streaming 仅限 typed Tauri app event；cancellation 仅在 item 边界生效。
- Success Criteria：Rust tests 覆盖 single/many health/version job、result persistence、Activity event redaction、`activity_get` detail 和 Dashboard rollup。
- Verification：`cargo test --manifest-path src-tauri/Cargo.toml jobs::tests`、`cargo test --manifest-path src-tauri/Cargo.toml activity::tests`、`cargo test --manifest-path src-tauri/Cargo.toml dashboard::tests`、`cargo test --manifest-path src-tauri/Cargo.toml`、`pnpm check`、`pnpm build`。

## 已验证有效的路线

- 复用现有 Rust domain module + thin Tauri command + TS browser-preview fallback 分层。
- 复用 `activity::record_activity` 作为 safe log 写入点。
- 复用既有 future-stage reference tables，避免在首切片新增复杂 event persistence schema。
- 复用 `activity_jobs.metadata_json.events` 作为 detail transcript，避免在 streaming 落地前新增可漂移的临时 event table。
- 复用 Tauri app event 而不是新增 plugin/capability；event payload 只包含 typed `JobEventRecord` 和 REQ/WS metadata。
- 复用 `std::thread` 对 owned catalog DTO 做 batch-window evaluation，保持 Rust backend-owned SQLite 写入单线程化。

## 已验证无效的路线

- 不应把真实 MCP initialize、skill script execution 或 release/tag fetch 混入首切片。

## 尚未尝试但建议的路线

- 后续可在 STAGE-04 收口后决定是否把 history 扩展为趋势图或更细的 result detail；当前 slice 只做 bounded list。

## 当前未完成项

- 无；STAGE-04 已收口。

## 已知风险与注意事项

- `activity_jobs` 现有 schema 没有 event table；首切片把 bounded event transcript 写入 job metadata 和 Activity event 摘要，不创建复杂 event persistence 表。
- 批量 job 默认最大并发 5 已在 summary 和 progress events 中暴露；当前并行范围仅限 cached metadata evaluation，外部执行并发仍不属于 STAGE-04。
- `mcp-job-event` 是 app-level event stream，payload 带 job id；后续如需多 job 并发 UI，可在 frontend 按 `jobId` 分流。

## Next Best Work Review

- Completed：`REQ-005 / WS-05 / STAGE-04` first local health/version job slice、`activity_get(job_id)` detail slice、streaming/cancel slice、bounded scheduler slice、Favorites status linkage slice、item history slice 和 closure review，包含 typed commands、structured event transcript、SQLite result persistence、Activity safe log、Dashboard rollup、Health & Versions UI、Activity job detail UI、Tauri event stream、item-boundary cancellation、max-concurrency 5 scheduler summary、Favorites latest health/version snapshot filters，以及 `jobs_history` read-only item history。
- New evidence：`jobs::tests`、full Rust tests、Svelte check/build、Tauri debug no-bundle build 和 Playwright smoke 已覆盖 bounded scheduler windows、scheduler summary、existing cancellation/detail path、frontend DTO/UI compatibility、Last Job/Activity detail scheduler display 和 1280px/390px responsive overflow。
- Decision：pivot。
- Next：切换到 `REQ-006 / WS-06 / STAGE-05`，先做 AI explain security boundary foundation。
- Truth surfaces updated：`working-context`、`status`、`handoff`、backend API contract、verification matrix、traceability matrix、requirements index、`docs/ai/index.md`。

## 下一位 Agent 的第一步动作

从 `REQ-006 / WS-06 / STAGE-05` 开始：优先设计 metadata-only AI explanation material、redaction fixtures 和 prompt-boundary，不调用真实 provider。
