# Stage-03 Discover, Favorites, and Dashboard UI Handoff

更新时间：2026-06-16
阶段：STAGE-03
任务：detail-info-density
状态：已完成

## 需求与工作流标识

- Requirement IDs：REQ-004
- Workstream IDs：WS-04

## 本任务目标

- 从 STAGE-02 的 Discover/search/detail/favorite bridge 进入完整桌面 UI 阶段。
- 已补齐 Favorites 备注/标签持久化、导入导出、Dashboard 缓存数据串联和详情信息密度。
- 继续遵守 MVP 安全边界：不自动写客户端配置、不执行 MCP tools 或 skill scripts、不让 frontend external fetch。

## 已完成内容

- STAGE-02 已完成 source adapters、cached search/get、detail panel、favorite/remove bridge、favorite/source-kind/metadata-key filters、updated sort 和 network source Refresh entry。
- Favorites backend 已有 `favorites_list/favorites_upsert/favorites_delete` typed commands，支持 note/tags 字段。
- Browser preview 已能 seed sample catalog 并演示 favorite 保存/移除；真实持久化仍以 Tauri runtime backend command 为准。
- STAGE-03 第一切片已完成：Favorites saved list 可编辑 note/tags，Discover detail drawer 可编辑同一 favorite metadata，二者通过 store draft/action 共享保存路径。
- Rust 已新增 reopen persistence fixture，覆盖保存 favorite note/tags 后关闭并重新打开 SQLite 仍可读取。
- STAGE-03 第二切片已完成：Favorites JSON payload-only import/export typed backend boundary；export read-only，import local-write，不新增 fs/dialog capability。
- Import 策略：只接受 schema/version=1，payload capped，最多 128 favorites，重复 item 跳过，缺失 catalog item 跳过，已有 favorite 覆盖 note/tags，敏感 note/tags 走既有 validation 拒绝。
- STAGE-03 第三切片已完成后端实现：新增 `src-tauri/src/dashboard.rs`，`dashboard_summary` 从 read-only mock 改为 backend-owned SQLite read-only 聚合，汇总 sources/catalog/favorites/activity，并把 health/version 标为 STAGE-04 前 unsupported。
- STAGE-03 第三切片已完成前端实现：新增 `DashboardPanel.svelte`，Dashboard tab 展示本地缓存指标；browser preview fallback 与真实 IPC 使用同一 DTO 形状。
- STAGE-03 第四切片已完成后端实现：`catalog_get` metadata summary 扩展为 redacted insights，包含 keys、capabilities、provenance 和 safety boundary。
- STAGE-03 第四切片已完成前端实现：Detail drawer 展示 Skill/Capability summary、capability chips、source provenance、metadata keys 和 Safety Boundary，不展示 raw metadata JSON 或 raw HTML。

## 修改文件

- 本 handoff 初始化文件：`docs/ai/handoffs/active/stage-03-discover-favorites-dashboard-ui.md`
- 当前阶段 status：`docs/ai/status/stage-03-discover-favorites-dashboard-ui.md`
- Store：`src/lib/stores/favorites.svelte.ts`、`src/lib/stores/dashboard.svelte.ts`
- UI：`src/lib/components/FavoritesPanel.svelte`、`src/lib/components/SourcesPanel.svelte`、`src/lib/components/DashboardPanel.svelte`、`src/lib/components/AppShell.svelte`
- Backend：`src-tauri/src/favorites.rs`、`src-tauri/src/dashboard.rs`、`src-tauri/src/catalog.rs`、`src-tauri/src/commands/favorites.rs`、`src-tauri/src/commands/dashboard.rs`、`src-tauri/src/commands/mod.rs`、`src-tauri/src/lib.rs`
- Frontend API/DTO：`src/lib/api/commands.ts`、`src/lib/types/ipc.ts`

## 关键实现决策

- STAGE-03 从 Favorites 备注/标签编辑闭环开始，不先铺开 FTS/ranking、JobRunner 或 AI explain。
- Favorites note/tags 编辑复用现有 `favorites_upsert` typed command，不新增前端 direct backend invocation，也不引入新的 Tauri capability。
- Favorites JSON 导入导出采用 payload-only typed backend boundary；不让 frontend 任意读写文件，不引入 OS file picker。后续若需要文件选择器，必须先登记 fs/dialog capability。
- Dashboard 采用单一 typed read-only command 聚合本地 SQLite/cache 状态，不在前端拼多个 store，也不引入外部网络请求、health/version job 或 AI explain。
- Detail 信息密度由 Rust backend 生成 bounded/redacted/whitelisted metadata insights，frontend 只渲染 typed DTO；不把 raw metadata JSON、raw HTML、外部 README/release/tag 二次请求或 health/version job 混入 STAGE-03。

## 已验证有效的路线

- 复用 STAGE-02 的 typed command/store/component 分层。
- 继续用 Rust persistence tests 覆盖数据语义，用 Playwright smoke 覆盖桌面/窄屏 UI。
- `favoriteDraftForItem` 作为前端统一 draft 读取点，可同时服务 Favorites 页和 Discover detail drawer。
- Playwright smoke 已验证 Favorites seed/save/edit、Discover detail edit 反向同步、1280px/390px 无水平溢出；console error 仅 `favicon.ico` 404 噪声。
- `favorites_export_json` / `favorites_import_json` 的 payload boundary 可以满足 MVP 导入导出验收，同时避免提前扩大 Tauri capability surface。
- Playwright smoke 已验证 export payload schema、remove 后 import restore、import summary 和 `favorites_imported` Activity。
- `dashboard::load_dashboard_summary` 已通过 Rust fixture 验证空缓存和 seed catalog/favorite 后的 sources/catalog/favorites/activity 摘要，不触发 network/job 边界。
- `catalog::metadata_summary` 已通过 Rust fixture 验证 capability/provenance/safety summary、secret-like metadata redaction 和 Detail DTO bounded rendering。
- Playwright smoke 已验证 Discover detail drawer 中的 Skill Summary、Capabilities、Provenance、Metadata Keys 和 Safety Boundary；1280px/390px 无水平溢出，console error 仅 `favicon.ico` 404 噪声。

## 已验证无效的路线

- 不应在组件中直接散落 backend invocation 或 external fetch。
- 不应为了导入导出绕过 backend-owned storage/file boundary。

## 尚未尝试但建议的路线

1. 后续如需 Favorites OS 文件导入/导出，再单独设计 Tauri fs/dialog capability，不应混入当前 payload boundary。
2. 后续 Dashboard 如需 health/version 数据，必须等 STAGE-04 JobRunner/side-effect contract 落地。
3. STAGE-04 首切片建议从 fake/local metadata health/version adapter 开始，先验证 job event、cancellation 和 Activity 写入，不触发真实 MCP initialize 或 skill script execution。

## 当前未完成项

- STAGE-03 内无剩余必做项。
- 下一阶段：`REQ-005 / WS-05 / STAGE-04` JobRunner、health/version streaming、cancellation 和 Activity jobs。

## 已知风险与注意事项

- Health/version JobRunner、AI explain、安装/配置自动化、GitHub token/private repo、README/release/tag 二次请求。
- FTS/ranking 可以单独切片，但不应阻塞 Favorites/Dashboard 基础体验。

## 验证建议

```bash
pnpm check
pnpm build
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
pnpm tauri build --debug --no-bundle --ci
```

UI 改动后继续跑 Playwright smoke，至少覆盖 1280px 和 390px viewport，无水平溢出，无 Svelte runtime console error。

已验证本切片：

```bash
pnpm check
pnpm build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo test --manifest-path src-tauri/Cargo.toml favorites::tests
```

已验证 import/export 切片：

```bash
pnpm check
pnpm build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo test --manifest-path src-tauri/Cargo.toml favorites::tests
```

已验证 Dashboard 本地缓存摘要切片：

```bash
pnpm check
cargo fmt --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml dashboard::tests
```

已验证 Detail 信息密度切片：

```bash
pnpm check
pnpm build
cargo fmt --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml catalog::tests
```

Playwright smoke 已验证 Discover detail drawer 的 summary/capabilities/provenance/metadata keys/safety boundary，以及 1280px/390px 无水平溢出。

## Next Best Work Review

- Next：切换到 `REQ-005 / WS-05 / STAGE-04`。
- First slice：JobRunner typed event contract、fake/local health/version adapter、cancellation 和 Activity 写入 fixture。
- Guardrails：不真实执行 MCP initialize、skill scripts、package installs、arbitrary shell、AI provider calls 或客户端配置写入。

## 下一位 Agent 的第一步动作

切换到 `REQ-005 / WS-05 / STAGE-04`：先写 stage planning/status/handoff，再设计 JobRunner typed event contract、health/version fake adapter、cancellation 和 Activity 写入验收；继续遵守不自动写客户端配置、不执行 scripts/tools、frontend 不 external fetch 的边界。
