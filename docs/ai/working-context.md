# 当前工作上下文

更新时间：2026-06-16
当前阶段：STAGE-03 complete -> STAGE-04 planning
当前模式：Codex-first harness + Health/Version JobRunner planning

## 作用

本文件只保留下一次会话立即需要继承的当前真相；长期细节在 `status`、`handoff`、ADR、requirements 或 changelog。

## 同步元数据

- Current Stage: STAGE-03 complete
- Next Stage: STAGE-04
- Active Status Source: docs/ai/status/stage-03-discover-favorites-dashboard-ui.md
- Active Handoff Sources: docs/ai/handoffs/active/stage-03-discover-favorites-dashboard-ui.md
- Requirement IDs: REQ-004
- Workstream IDs: WS-04
- Next Requirement IDs: REQ-005
- Next Workstream IDs: WS-05
- Last Synced From: status,handoff,manual
- Last Synced At: 2026-06-16

## 当前主目标

- Harness、PRD traceability、`REQDOC-001/002`、product standards 和 ADR-001/002/003 已落地；`REQ-001..004 / WS-01..04 / STAGE-00..03` 已完成。
- 已完成能力：Tauri/Svelte/Rust shell、backend-owned SQLite、settings/sources/catalog/favorites/activity、local/custom/Official/GitHub source sync、Discover bridge、Favorites note/tags、JSON import/export、Dashboard cache summary 和 Detail metadata insights。
- 下一步进入 `REQ-005 / WS-05 / STAGE-04` planning：先设计 JobRunner、health/version streaming、cancellation 和 Activity 写入边界。

## 当前活跃队列

1. 切换到 `REQ-005 / WS-05 / STAGE-04` 前，先补 stage planning/status/handoff，明确 JobRunner event contract、side-effect class、cancellation 和 Activity retention。
2. Health/version 首切片使用 fake/local metadata adapter 与 backend-owned SQLite fixture；不要真实执行 MCP initialize、skill scripts、package installs 或 arbitrary shell。

## 当前风险与阻塞

- 还没有 health/version job、AI explain 或安装/配置能力；STAGE-04 前不得真实 MCP initialize、执行 skill scripts、写客户端配置或 package install。
- Network source sync 已受 Settings/source 双 gate、HTTPS/SSRF/redirect/timeout/cap/TTL/stale/force refresh 约束；当前不使用 token，不二次拉取 README/release/tag。
- SQLite 已通过 ADR-002 采纳为 Rust backend-owned storage；secret storage 已通过 ADR-003 采纳为 reference-only boundary，新增 Tauri plugin/capability 前需更新 standards/ADR。

## 下一次会话先读

1. [AI 文档入口索引](./index.md)
2. [Stage-03 Discover, Favorites, and Dashboard UI Status](./status/stage-03-discover-favorites-dashboard-ui.md)
3. [Stage-03 Discover, Favorites, and Dashboard UI Handoff](./handoffs/active/stage-03-discover-favorites-dashboard-ui.md)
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

## 更新规则

- 只保留当前阶段仍有效的信息。
- 阶段切换、主目标变化或 active handoff/status 更新时优先同步本文件。
- 过期细节进入 `status`、`adr`、`changelog` 或 archive，不继续堆在默认恢复面里。
