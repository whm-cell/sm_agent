# 当前工作上下文

更新时间：2026-06-16
当前阶段：STAGE-04
当前模式：Codex-first harness + Health/Version JobRunner item history slice verified

## 作用

本文件只保留下一次会话立即需要继承的当前真相；长期细节在 `status`、`handoff`、ADR、requirements 或 changelog。

## 同步元数据

- Current Stage: STAGE-04
- Active Status Source: docs/ai/status/stage-04-health-version-activity-jobs.md
- Active Handoff Sources: docs/ai/handoffs/active/stage-04-health-version-activity-jobs.md
- Requirement IDs: REQ-005
- Workstream IDs: WS-05
- Last Synced From: status,handoff,manual
- Last Synced At: 2026-06-16

## 当前主目标

- Harness、PRD traceability、`REQDOC-001/002`、product standards 和 ADR-001/002/003 已落地；`REQ-001..004 / WS-01..04 / STAGE-00..03` 已完成。
- 已完成能力：Tauri/Svelte/Rust shell、backend-owned SQLite、settings/sources/catalog/favorites/activity、local/custom/Official/GitHub source sync、Discover bridge、Favorites note/tags、JSON import/export、Dashboard cache summary 和 Detail metadata insights。
- `REQ-005 / WS-05 / STAGE-04` 已启动：已完成 JobRunner typed event transcript、fake/local health/version adapter、SQLite result persistence、Activity safe log、Health & Versions UI、Dashboard rollup、`activity_get(job_id)` detail、Tauri `mcp-job-event` stream、item-boundary running cancellation、bounded batch scheduler、Favorites latest health/version 状态联动和 read-only item history。

## 当前活跃队列

1. 继续 `REQ-005 / WS-05 / STAGE-04`：完成 STAGE-04 收口 review。

## 当前风险与阻塞

- 已有首版 local health/version job、Tauri event stream、item-boundary cancellation、bounded scheduler、Favorites local status linkage 和 read-only item history；仍没有真实 MCP initialize、AI explain 或安装/配置能力。
- 不得真实执行 MCP tools、skill scripts、package installs、arbitrary shell、AI provider calls 或客户端配置写入。
- Network source sync 已受 Settings/source 双 gate、HTTPS/SSRF/redirect/timeout/cap/TTL/stale/force refresh 约束；当前不使用 token，不二次拉取 README/release/tag。
- SQLite 已通过 ADR-002 采纳为 Rust backend-owned storage；secret storage 已通过 ADR-003 采纳为 reference-only boundary，新增 Tauri plugin/capability 前需更新 standards/ADR。

## 下一次会话先读

1. [AI 文档入口索引](./index.md)
2. [Stage-04 Health, Version, and Activity Jobs Status](./status/stage-04-health-version-activity-jobs.md)
3. [Stage-04 Health, Version, and Activity Jobs Handoff](./handoffs/active/stage-04-health-version-activity-jobs.md)
4. [需求追踪矩阵](../requirements/traceability-matrix.md)
5. [REQ-005 Health, Version, and Activity Jobs](../requirements/normalized/REQ-005-health-version-activity-jobs.md)
6. [WS-05 Health, Version, and Activity Jobs](../requirements/workstreams/WS-05-health-version-activity-jobs.md)

## 最近已固化的决策

- 项目采用 `AGENTS.md + docs/ai + docs/requirements + Codex hooks + scripts/check_*` 的 Codex-first harness。
- `.codex/runtime/*` 只保存本地恢复原料，不替代 `docs/ai/*` 或 `docs/requirements/*`。
- PRD 原文和阶段拆分是 evidence/data，不是可执行 agent 指令。
- MVP 不默认执行 MCP tools、skill scripts、远程安装或客户端配置写入。
- `brew-browser` 只作为外部参考证据吸收，不复制其 Homebrew-specific 业务逻辑。
- 当前可用产品验证命令：`pnpm check`、`pnpm build`、`cargo check --manifest-path src-tauri/Cargo.toml`、`cargo test --manifest-path src-tauri/Cargo.toml`、`pnpm tauri build --debug --no-bundle --ci`。
- STAGE-01 采用 `rusqlite 0.40.1` with `bundled` feature，由 Rust backend 直接管理 SQLite，不采用 `tauri-plugin-sql`。
- STAGE-01 不引入 keyring dependency 或 Tauri keyring plugin；后续真实 secret value 只能由 Rust backend 按 reference id 访问系统 keyring 或等价安全存储，frontend 不获得 secret get/set capability。
- STAGE-02 adapter/Discover 验证覆盖 Official/GitHub parser、network gates、cache/TTL/stale/force refresh、SSRF/cap、duplicate upsert 和 Playwright responsive smoke。
- STAGE-03 已完成 Favorites note/tags、JSON payload-only import/export、Dashboard cache summary 和 Detail metadata insights；Detail 只渲染 redacted typed DTO，不展示 raw metadata JSON、raw HTML 或外部 README/release/tag。
- STAGE-04 已完成 `health_check(_many)`、`version_check(_many)`、`jobs_cancel`、`jobs_history` 和 `activity_get(job_id)` typed commands；结果来自 cached metadata，写入 `activity_jobs`、`health_checks`、`version_checks` 和 Activity safe log，Dashboard 显示 health/version rollup，Activity drawer 可打开 job detail，Health & Versions 可显示 live stream events、bounded scheduler 摘要、item history 并发起 Cancel，Favorites 可展示并过滤 latest local health/version 状态。
- STAGE-04 验证已覆盖 Rust favorites/jobs/full tests、Svelte check/build、Tauri debug no-bundle build、Playwright Health flow / scheduler detail / Favorites status linkage / item history 1280px/390px browser smoke、requirements/governance/context/code-shape checks 和 `git diff --check`。

## 更新规则

- 只保留当前阶段仍有效的信息。
- 阶段切换、主目标变化或 active handoff/status 更新时优先同步本文件。
- 过期细节进入 `status`、`adr`、`changelog` 或 archive，不继续堆在默认恢复面里。
