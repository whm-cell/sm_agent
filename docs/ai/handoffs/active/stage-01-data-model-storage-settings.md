# Stage-01 Data Model, Storage, and Settings Handoff

更新时间：2026-06-16
阶段：STAGE-01
任务：data-model-storage-settings-foundation
状态：收口验证通过

## 需求与工作流标识

- Requirement IDs：REQ-002
- Workstream IDs：WS-02

## 本任务目标

- 设计并实现 settings/storage 的最小本地持久化基础。
- 让 settings、sources、favorites、catalog 的后续 command 能复用统一 DTO、error enum、side-effect class 和 redaction boundary。
- 保持 STAGE-00 安全边界，不提前引入自动配置写入或任意 shell 执行。

## 已完成内容

- 已继承 STAGE-00 产品骨架、主导航、mock command、Tauri build smoke 和 browser smoke。
- 已实现 backend-owned SQLite storage boundary，依赖 `rusqlite 0.40.1` with `bundled` feature。
- 已实现 schema migration：`app_settings`、`sources`、`catalog_items`、`favorites`、`activity_events`。
- 已实现 `settings_get`、`settings_update`、`settings_reset` typed commands。
- 已实现 Settings UI、settings store 和 browser preview fallback。
- 已新增 settings/storage 单元测试，覆盖 defaults、persistence、fail-closed model、validation。
- 已实现 `sources_list`、`sources_seed_defaults`、`sources_create`、`sources_update`、`sources_delete` typed commands。
- 已实现 source registry DTO、default seed、local CRUD validation、source persistence tests 和 secret-bearing source URL 拒绝。
- 已实现 redaction utility fixtures，覆盖 local home path display 和 token-like value redaction。
- 已实现 Discover 下的 Sources 管理面板、sources store、browser preview fallback，并修正 browser preview local-write source marker。
- 已实现 `catalog_list`、`catalog_seed_samples` typed commands，提供 sample catalog seed/list 和 persistence 测试。
- 已实现 `favorites_list`、`favorites_upsert`、`favorites_delete` typed commands，覆盖 favorite save/update/delete、missing catalog item 和 secret-like note 拒绝测试。
- 已实现 `activity_list` typed command 与 Activity safe write helper，写入前脱敏 safe message 和 metadata。
- 已实现 Favorites 面板、favorites/activity stores 和 browser preview fallback，底部 Activity drawer 可显示 local write activity。
- 已实现 `health_checks`、`version_checks`、`explanations` 和 `activity_jobs` future-stage reference tables，并用 migration/foreign-key 测试验证它们可引用 catalog item。
- 已实现真实 corrupt settings row fixture，验证损坏 settings 行会触发 `STORAGE_ERROR`，并由 `load_state_or_fail_closed()` 回落到 network/AI disabled 的 fail-closed state。
- 已完成 keyring/reference-only secret review，并以 ADR-003 采纳“不在 STAGE-01 引入 keyring dependency 或 Tauri keyring plugin”的边界。

## 修改文件

- `src-tauri/Cargo.toml`
- `src-tauri/Cargo.lock`
- `src-tauri/src/storage.rs`
- `src-tauri/src/settings.rs`
- `src-tauri/src/sources.rs`
- `src-tauri/src/redaction.rs`
- `src-tauri/src/activity.rs`
- `src-tauri/src/catalog.rs`
- `src-tauri/src/favorites.rs`
- `src-tauri/src/commands/activity.rs`
- `src-tauri/src/commands/catalog.rs`
- `src-tauri/src/commands/favorites.rs`
- `src-tauri/src/commands/settings.rs`
- `src-tauri/src/commands/sources.rs`
- `src-tauri/src/commands/dashboard.rs`
- `src-tauri/src/lib.rs`
- `src-tauri/src/types.rs`
- `src-tauri/src/error.rs`
- `src/lib/types/ipc.ts`
- `src/lib/api/commands.ts`
- `src/lib/stores/settings.svelte.ts`
- `src/lib/stores/sources.svelte.ts`
- `src/lib/stores/activity.svelte.ts`
- `src/lib/stores/favorites.svelte.ts`
- `src/lib/components/SettingsPanel.svelte`
- `src/lib/components/SourcesPanel.svelte`
- `src/lib/components/FavoritesPanel.svelte`
- `src/lib/components/AppShell.svelte`
- `docs/ai/status/stage-01-data-model-storage-settings.md`
- `docs/ai/handoffs/active/stage-01-data-model-storage-settings.md`
- `docs/ai/adr/ADR-002-backend-owned-sqlite-storage-boundary.md`
- `docs/ai/adr/ADR-003-reference-only-secret-storage-boundary.md`

## 关键实现决策

- 当前 package manager 是 pnpm `11.6.0`，Node.js `v24.16.0`，Rust/Cargo `1.96.0`。
- Frontend app shell 已存在于 `src/`，Rust Tauri command skeleton 已存在于 `src-tauri/`。
- 现有 Tauri capability 只启用 `core:default`；没有 shell、fs、http、dialog、sql、opener 或 updater plugin。
- Storage 由 Rust backend 直接通过 `rusqlite` 管理；不采用 `tauri-plugin-sql`，frontend 不获得 DB 权限。
- 新增 settings commands 复用 `CommandResponse<T>` / `AppError`，并声明 `readOnly` / `localWrite` side-effect。
- 新增 sources commands 仍只做 local metadata CRUD，不执行 source sync、不扫描本地文件、不发起网络请求。
- Source network allowance 是 source policy metadata，不代表当前已启用真实外部请求；真实 adapter 留给 `REQ-003 / WS-03`。
- Secret 只暴露 configured/missing 状态；不返回 token、env value 或 key material。
- Source location 不允许嵌入 token/secret marker；返回给 frontend 的 location display 会经过 redaction。
- Sample catalog 只用于验证 catalog/favorites 引用边界，不代表 source adapter 或 indexing 已实现。
- Health/version/explanation/activity job 表当前只提供 future-stage storage contract，不代表测活、版本检测、AI explain 或 JobRunner 已实现。
- Activity events 只保存 bounded safe message 和 redacted metadata；不保存 raw note、raw external payload、secret 或完整 private path。
- `settings_get` 在 DB 可打开但 settings 行损坏时必须 fail-closed 返回默认 state，不把 network/AI 开关保留为 enabled。
- STAGE-01 secret storage 采用 reference-only boundary：本阶段不加入 keyring dependency，不添加 Tauri keyring plugin，不暴露 frontend secret get/set capability。

## 当前未完成项

- STAGE-02 source adapters and indexing 尚未启动。
- 真实 keyring write/read、GitHub token、AI provider key 和 MCP auth token 仍是后续阶段能力；本阶段只完成 reference-only boundary review。

## 已知风险与注意事项

- 不实现真实 source adapter 或远程 registry 同步。
- 不实现 health/version JobRunner。
- 不实现 AI explain provider。
- 不写任何 MCP 客户端配置。
- 不引入 shell plugin 或任意 shell command passthrough。
- Settings UI 中的 network/AI 开关只是 policy state，不代表真实网络或 AI provider 已可用。
- Sources UI 中的 network allowed 只是 per-source policy state，不代表真实 adapter 已实现。
- Favorites UI 当前基于 sample catalog 验证本地引用和 CRUD，不代表 Discover 搜索或真实 catalog sync 已实现。
- Future-stage reference tables 不能被解释成对应功能已完成；它们只满足 REQ-002 数据模型引用边界。
- ADR-003 没有授权 frontend 直接访问 keyring 或保存 secret value；后续实现必须保持 Rust backend-only secret access。

## 已验证有效的路线

- 继续保留 STAGE-00 产品命令作为基线：`pnpm check`、`pnpm build`、`cargo test --manifest-path src-tauri/Cargo.toml`、`pnpm tauri build --debug --no-bundle --ci`。
- 先由 Rust backend 直接管理 SQLite，再通过 typed commands 给 frontend 暴露安全 DTO。
- Settings UI 在 browser preview 下使用本地 fallback，可用于前端 smoke；Tauri runtime 使用 backend command。
- Source registry CRUD 适合继续沿用同一 `CommandResponse<T>` / typed request DTO / localWrite side-effect 模式。
- Browser preview fallback 只能验证 UI 交互，不验证 SQLite 持久化；source persistence 目前由 Rust 单元测试覆盖。
- Catalog/favorites/activity 仍适合沿用 backend-owned SQLite + typed command + `localWrite` side-effect，不需要引入 frontend DB capability。
- Health/version/explanation/activity job 的真实 command 与 UI 应在对应后续阶段实现，当前只保留 schema reference contract。
- 真实 corrupt settings fixture 已证明 fail-closed path 不只停留在模型层，适合作为 STAGE-01 收口验收项。

## 已验证无效的路线

- 不建议用 `tauri-plugin-sql` 作为 STAGE-01 默认路线；它会扩大 frontend capability surface。
- 不应把 settings UI 的 network/AI 开关解释为真实 source sync 或 AI provider 已实现。

## 尚未尝试但建议的路线

- 启动 STAGE-02 前创建对应 status/handoff，并绑定 `REQ-003 / WS-03`。
- STAGE-02 首个切片优先实现 URL/SSRF fixtures、offline cache policy、local skill scan fixture 和 backend-mediated adapter DTO。

## 下一位 Agent 的第一步动作

STAGE-01 已收口。下一位 Agent 可启动 `REQ-003 / WS-03 / STAGE-02` source adapters and indexing；保持 [MCP Browser Backend API Contract](../../standards/mcp-browser-backend-api-contract.md)、[MCP Browser Network Boundary](../../security/mcp-browser-network-boundary.md) 和 [ADR-003 Reference-Only Secret Storage Boundary](../../adr/ADR-003-reference-only-secret-storage-boundary.md) 的边界。
