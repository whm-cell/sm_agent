# Stage-03 Discover, Favorites, and Dashboard UI Handoff

更新时间：2026-06-16
阶段：STAGE-03
任务：discover-favorites-dashboard-ui-start
状态：已启动

## 需求与工作流标识

- Requirement IDs：REQ-004
- Workstream IDs：WS-04

## 本任务目标

- 从 STAGE-02 的 Discover/search/detail/favorite bridge 进入完整桌面 UI 阶段。
- 优先补齐 Favorites 备注/标签持久化、导入导出、Dashboard 缓存数据串联和详情信息密度。
- 继续遵守 MVP 安全边界：不自动写客户端配置、不执行 MCP tools 或 skill scripts、不让 frontend external fetch。

## 已完成内容

- STAGE-02 已完成 source adapters、cached search/get、detail panel、favorite/remove bridge、favorite/source-kind/metadata-key filters、updated sort 和 network source Refresh entry。
- Favorites backend 已有 `favorites_list/favorites_upsert/favorites_delete` typed commands，支持 note/tags 字段。
- Browser preview 已能 seed sample catalog 并演示 favorite 保存/移除；真实持久化仍以 Tauri runtime backend command 为准。

## 修改文件

- 本 handoff 初始化文件：`docs/ai/handoffs/active/stage-03-discover-favorites-dashboard-ui.md`
- 当前阶段 status：`docs/ai/status/stage-03-discover-favorites-dashboard-ui.md`

## 关键实现决策

- STAGE-03 从 Favorites 备注/标签编辑闭环开始，不先铺开 FTS/ranking、JobRunner 或 AI explain。
- Favorites JSON 导入导出必须走 typed backend boundary，不让 frontend 任意读写文件。
- Dashboard 先串本地缓存摘要，不引入外部网络请求。

## 已验证有效的路线

- 复用 STAGE-02 的 typed command/store/component 分层。
- 继续用 Rust persistence tests 覆盖数据语义，用 Playwright smoke 覆盖桌面/窄屏 UI。

## 已验证无效的路线

- 不应在组件中直接散落 backend invocation 或 external fetch。
- 不应为了导入导出绕过 backend-owned storage/file boundary。

## 尚未尝试但建议的路线

1. 读 `src-tauri/src/favorites.rs`、`src/lib/stores/favorites.svelte.ts`、`src/lib/components/FavoritesPanel.svelte` 和 `SourcesPanel.svelte`，确认 note/tags 当前能力边界。
2. 先做一个小闭环：Favorites 备注/标签编辑从列表和详情都能保存，并用 Rust persistence test + Playwright smoke 验证。
3. 再设计 Favorites JSON 导入导出 typed backend boundary；不要让 frontend 直接任意读写文件。
4. 最后串 Dashboard 本地缓存摘要，展示 sources/catalog/favorites/activity 的当前状态。

## 当前未完成项

- Favorites 备注/标签编辑闭环。
- Favorites JSON 导入导出。
- Dashboard 本地缓存摘要串联。
- Detail 信息密度增强。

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

## 下一位 Agent 的第一步动作

开始 `REQ-004 / WS-04 / STAGE-03` 第一切片：优先实现 Favorites 备注/标签编辑闭环，并保持现有 typed IPC、backend-owned SQLite 和 frontend no-external-fetch 边界。
