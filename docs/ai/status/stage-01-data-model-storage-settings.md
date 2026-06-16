# Stage-01 Data Model, Storage, and Settings Status

更新时间：2026-06-16
阶段：STAGE-01
状态：收口验证通过

## 需求与工作流标识

- Requirement IDs：REQ-002
- Workstream IDs：WS-02

## 当前阶段目标

- 建立本地 data model、settings schema 和 SQLite migration 边界。
- 设计 settings、sources、favorites、catalog 的 typed command DTO、error code 和 side-effect class。
- 为 secret reference、atomic write / transaction、corrupt settings fail-closed 和 redaction fixtures 建立最小验证闭环。

## 当前完成度

- 已完成入口条件：STAGE-00 骨架、typed mock command、Tauri build smoke、browser smoke。
- 已完成首个 STAGE-01 切片：backend-owned `rusqlite` storage、schema migration、默认 settings、`settings_get/settings_update/settings_reset`、Settings UI、settings 单元测试和 browser smoke。
- 已完成第二个 STAGE-01 切片：`sources_*` typed local CRUD commands、default source seed、source persistence tests、source URL secret 拒绝、redaction utility fixtures 和 Discover/Sources browser smoke。
- 已完成第三个 STAGE-01 切片：`catalog_*` sample catalog commands、`favorites_*` CRUD commands、`activity_list`、Activity safe message/metadata redaction fixture、Favorites UI 和 browser smoke。
- 已完成 STAGE-01 收口切片：future-stage reference tables、真实 corrupt settings row fail-closed fixture、`settings_get` corrupt storage fail-closed path、ADR-003 reference-only secret storage review。
- 已完成：STAGE-01 收口验证通过；下一步可启动 `REQ-003 / WS-03 / STAGE-02`。

## 本阶段关键成果

- `src-tauri/src/storage.rs` 建立 app data SQLite 文件、schema migration 和 schema version 读取。
- `src-tauri/src/storage.rs` 建立 `health_checks`、`version_checks`、`explanations` 和 `activity_jobs` future-stage reference tables，确保后续 health/version/AI/job 结果可引用 catalog item。
- `src-tauri/src/settings.rs` 建立 fail-closed 默认 settings、typed update request、validation 和单元测试。
- `src-tauri/src/commands/settings.rs` 暴露 settings typed commands。
- `src/lib/components/SettingsPanel.svelte` 将 Settings 从空状态升级为真实本地设置面板。
- `src-tauri/src/sources.rs` 建立 source registry DTO、validation、default seed、CRUD 和 persistence tests。
- `src-tauri/src/redaction.rs` 建立 home-path/token-like display redaction fixtures，并用于 source configuration display。
- `src/lib/components/SourcesPanel.svelte` 将 Discover 从空状态升级为本地 source registry 管理面板。
- `src-tauri/src/catalog.rs` 建立 sample catalog seed/list 边界，用于验证 catalog item 可被 favorites 引用。
- `src-tauri/src/favorites.rs` 建立 favorite save/update/delete/list 边界，并拒绝 token-like favorite note/tag。
- `src-tauri/src/activity.rs` 建立 safe activity read/write 边界，写入前脱敏 message 和 metadata。
- `src/lib/components/FavoritesPanel.svelte` 将 Favorites 从空状态升级为 sample catalog/favorite 管理面板。
- ADR-002 记录 storage 策略：Rust backend 直接管理 `rusqlite`，暂不采用 `tauri-plugin-sql`。
- `src-tauri/src/settings.rs` 增加 `load_state_or_fail_closed()` 与真实 corrupt settings row fixture。
- ADR-003 记录 secret storage 策略：STAGE-01 采用 reference-only boundary，不引入 keyring dependency 或 Tauri keyring plugin。

## 风险与阻塞

- 不自动写 Claude、Cursor、Codex、VS Code 或其它客户端配置。
- 不默认执行 MCP tools、skill scripts、package install 或任意 shell 字符串。
- Frontend 不直接 external fetch；后续 network/http 能力必须经 backend adapter 和 network boundary。
- Secret 只保存 key reference 或缺失状态；backend 不向 frontend 返回 token、env value 或 secret。
- 当前 settings UI 可保存 network/AI 开关，Sources UI 可维护 source metadata，Favorites UI 可保存 sample catalog favorite；真实 source sync 和 AI provider 仍未实现。
- keyring crate 当前只作为后续候选；引入前必须重新评审 dependency、MSRV、平台行为和 frontend capability surface。

## 下一阶段重点

- 启动 `REQ-003 / WS-03 / STAGE-02` source adapters and indexing。
- STAGE-02 首个切片应优先实现 local skill scan fixture、custom JSON parse fixture、URL/SSRF deny fixtures 和 offline cache policy。

## 验收判断

- 已通过：首次创建默认 settings/storage state。
- 已通过：重复打开数据库后 settings 保留。
- 已通过：invalid cache TTL 被 typed validation 拒绝。
- 已通过：sources seed/create/update/delete 通过 typed local commands 和单元测试。
- 已通过：source persistence across reopen 单元测试。
- 已通过：redaction fixture 覆盖 token-like value 和 local home path display。
- 已通过：catalog sample seed/list 和 persistence 单元测试。
- 已通过：favorite save/update/delete、missing catalog item 和 secret-like note 拒绝单元测试。
- 已通过：Activity message/metadata 写入前脱敏 fixture。
- 已通过：future-stage reference tables 可重复 migration，并通过外键约束引用 catalog item。
- 已通过：真实 corrupt settings row 会让 normal load 返回 `STORAGE_ERROR`，command read path 仍回落到 network/AI disabled 的 fail-closed state。
- 已通过：keyring/reference-only secret review 已记录为 ADR-003，本阶段不引入 keyring dependency 或 Tauri keyring plugin。

## 已验证命令

```bash
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
pnpm check
pnpm build
pnpm tauri build --debug --no-bundle --ci
.codex/hooks/run_with_repo_python.sh scripts/check_requirements_shape.py
.codex/hooks/run_with_repo_python.sh scripts/check_ai_governance.py
.codex/hooks/run_with_repo_python.sh scripts/check_context_budget.py
.codex/hooks/run_with_repo_python.sh scripts/check_code_shape.py --all
git diff --check
```

Browser smoke：`http://127.0.0.1:5173/` 下 Settings、Sources、Favorites 和 Activity drawer flows 已通过，console error 为 0。

## 关联文档

- [WS-02 Data Model, Storage, and Settings](../../requirements/workstreams/WS-02-data-model-storage-and-settings.md)
- [MCP Browser Backend API Contract](../standards/mcp-browser-backend-api-contract.md)
- [MCP Browser Network Boundary](../security/mcp-browser-network-boundary.md)
- [Stage-00 Handoff](../handoffs/active/stage-00-harness-initialization.md)
- [ADR-002 Backend-Owned SQLite Storage Boundary](../adr/ADR-002-backend-owned-sqlite-storage-boundary.md)
- [ADR-003 Reference-Only Secret Storage Boundary](../adr/ADR-003-reference-only-secret-storage-boundary.md)
