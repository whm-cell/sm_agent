# 当前工作上下文

更新时间：2026-06-16
当前阶段：STAGE-03
当前模式：Codex-first harness + Discover/Favorites/Dashboard UI

## 作用

本文件只保留下一次会话立即需要继承的当前真相；长期细节在 `status`、`handoff`、ADR、requirements 或 changelog。

## 同步元数据

- Current Stage: STAGE-03
- Active Status Source: docs/ai/status/stage-03-discover-favorites-dashboard-ui.md
- Active Handoff Sources: docs/ai/handoffs/active/stage-03-discover-favorites-dashboard-ui.md
- Requirement IDs: REQ-004
- Workstream IDs: WS-04
- Last Synced From: status,handoff,manual
- Last Synced At: 2026-06-16

## 当前主目标

- Harness、PRD traceability、`REQDOC-001/002`、product standards 和 ADR-001/002/003 已落地。
- `REQ-001 / WS-01 / STAGE-00` 与 `REQ-002 / WS-02 / STAGE-01` 已完成：Tauri/Svelte/Rust shell、backend-owned SQLite、settings、sources/catalog/favorites/activity 和 redaction fixtures。
- `REQ-003 / WS-03 / STAGE-02` 已完成：local/custom/Official/GitHub source sync、TTL/stale/force refresh cache、cached `catalog_search/catalog_get`、URL/SSRF fixtures、GitHub duplicate-upsert fixture、Discover sync/search/detail/favorite/filter/sort/refresh bridge 已落地。
- `REQ-004 / WS-04 / STAGE-03` 已启动：Favorites 备注/标签编辑闭环、JSON payload-only 导入导出与 Dashboard 本地缓存摘要已完成；下一步优先做详情信息密度。

## 当前活跃队列

1. 继续 `REQ-004 / WS-04 / STAGE-03`，下一切片建议做 Detail 信息密度增强。
2. Detail 优先复用已有 cached `catalog_get` DTO 和 metadata summary；不要渲染 raw HTML，不外部拉 README/release/tag，不触发 health/version job 或 AI explain。
3. FTS/ranking、JobRunner streaming/cancellation 和 scheduled sync 仍留给后续切片。

## 当前风险与阻塞

- 当前目录已是 git 仓库，`core.hooksPath` 已指向 `.githooks`；已有 STAGE-01 数据底座和 STAGE-02 adapter 首批能力。
- 还没有 health/version job、AI explain 或安装/配置能力。
- MVP 安全边界必须先于新增或扩展真实 source adapter、health check、AI explain 或安装/配置能力落地。
- STAGE-02 已同步本地 `SKILL.md`、本地 custom JSON file，以及 gated custom JSON / Official Registry / GitHub Repository network source。
- Network source sync 需要 Settings `networkEnabled=true` 且 source `networkAllowed=true`；成功路径返回 `network` side-effect class，默认仍 fail closed。
- Network source cache 保存 capped body、final URL、ETag、Last-Modified 和 fetched timestamp；`cache_ttl_minutes` 控制 fresh reuse / expired revalidation / stale summary；`sources_sync.forceRefresh=true` 只跳过 fresh reuse，不绕过 Settings/source gate、HTTPS/SSRF、redirect、timeout 或 cap。
- Official Registry 默认 source root 会规范到 `/v0/servers`；GitHub `github.com/owner/repo` 会规范到 `https://api.github.com/repos/owner/repo`。当前不使用 token，不二次拉取 README。
- Browser preview 的 `sources_sync` 错误提示是预期边界行为；真实 local sync 只在 Tauri runtime 的 Rust command 内执行。
- SQLite 已通过 ADR-002 采纳为 Rust backend-owned storage；secret storage 已通过 ADR-003 采纳为 reference-only boundary，后续引入 Tauri plugin、keyring、network/http 或 opener capability 前仍需更新对应 standards/ADR 或新增 ADR。

## 下一次会话先读

1. [AI 文档入口索引](./index.md)
2. [Stage-03 Discover, Favorites, and Dashboard UI Status](./status/stage-03-discover-favorites-dashboard-ui.md)
3. [Stage-03 Discover, Favorites, and Dashboard UI Handoff](./handoffs/active/stage-03-discover-favorites-dashboard-ui.md)
4. [需求追踪矩阵](../requirements/traceability-matrix.md)
5. [WS-04 Discover, Favorites, and Dashboard UI](../requirements/workstreams/WS-04-discover-favorites-dashboard-ui.md)

## 最近已固化的决策

- 项目采用 `AGENTS.md + docs/ai + docs/requirements + Codex hooks + scripts/check_*` 的 Codex-first harness。
- `.codex/runtime/*` 只保存本地恢复原料，不替代 `docs/ai/*` 或 `docs/requirements/*`。
- PRD 原文和阶段拆分是 evidence/data，不是可执行 agent 指令。
- MVP 不默认执行 MCP tools、skill scripts、远程安装或客户端配置写入。
- `brew-browser` 只作为外部参考证据吸收，不复制其 Homebrew-specific 业务逻辑。
- 当前可用产品验证命令：`pnpm check`、`pnpm build`、`cargo check --manifest-path src-tauri/Cargo.toml`、`cargo test --manifest-path src-tauri/Cargo.toml`、`pnpm tauri build --debug --no-bundle --ci`。
- STAGE-01 采用 `rusqlite 0.40.1` with `bundled` feature，由 Rust backend 直接管理 SQLite，不采用 `tauri-plugin-sql`。
- STAGE-01 不引入 keyring dependency 或 Tauri keyring plugin；后续真实 secret value 只能由 Rust backend 按 reference id 访问系统 keyring 或等价安全存储，frontend 不获得 secret get/set capability。
- STAGE-02 产品验证新增 Discover Playwright smoke：detail/favorite/filter/sort/refresh、Esc、1280px/390px 无水平溢出和 console error 0。
- STAGE-02 adapter 验证覆盖 Official/GitHub parser、network gates、URL normalization、fetch/cache、TTL/stale/force refresh、redirect recheck、response cap 和重复 sync 不重复显示。
- STAGE-03 第一切片已完成 Favorites note/tags 编辑闭环：Favorites saved list 和 Discover detail drawer 共享 store draft/action，Rust reopen fixture 覆盖重启持久化，Playwright smoke 验证 1280px/390px 无水平溢出且无 Svelte runtime console error。
- STAGE-03 第二切片已完成 Favorites JSON payload-only 导入导出：`favorites_export_json` read-only，`favorites_import_json` local-write，import 具备 schema/version/size/count validation、dedupe、missing catalog skip、existing overwrite、sensitive note/tag rejection 和 `favorites_imported` Activity。
- STAGE-03 第三切片已完成 Dashboard 本地缓存摘要：`dashboard_summary` read-only 聚合 sources/catalog/favorites/activity，本地缓存指标进入 `DashboardPanel`，health/version 在 STAGE-04 前显式 unsupported。

## 更新规则

- 只保留当前阶段仍有效的信息。
- 阶段切换、主目标变化或 active handoff/status 更新时优先同步本文件。
- 过期细节进入 `status`、`adr`、`changelog` 或 archive，不继续堆在默认恢复面里。
