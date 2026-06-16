# Stage-03 Discover, Favorites, and Dashboard UI Status

更新时间：2026-06-16
阶段：STAGE-03
状态：已启动

## 需求与工作流标识

- Requirement IDs：REQ-004
- Workstream IDs：WS-04

## 当前阶段目标

- 将 STAGE-02 的 cached catalog/search/detail/favorite bridge 收口成可用桌面体验。
- 完成 Favorites 备注、标签、导入导出和重启后持久化体验。
- 让 Dashboard 在无网络时基于本地缓存展示来源、收藏、catalog 和后续健康/版本占位摘要。
- 保持 dense desktop management UI，不引入营销页、自动安装、自动写客户端配置或 frontend external fetch。

## 当前完成度

- 已完成：继承 STAGE-01 backend-owned SQLite、settings、sources/catalog/favorites/activity。
- 已完成：继承 STAGE-02 source adapters、cached `catalog_search/catalog_get`、Discover detail panel、favorite/remove bridge、前端视图筛选和稳定排序。
- 已完成：STAGE-03 第一切片 Favorites 备注/标签编辑闭环；Favorites saved list 和 Discover detail drawer 共享 `favoriteDraftForItem` / `saveFavorite` store action，后端增加 reopen persistence fixture。
- 已完成：STAGE-03 第二切片 Favorites JSON 导入导出 typed payload boundary；新增 `favorites_export_json` / `favorites_import_json`，不引入 frontend fs/dialog capability。
- 未开始：Dashboard 缓存数据串联和完整详情信息密度。

## 本阶段关键成果

- Favorites saved list 现在可以直接编辑 note/tags 并保存；保存后候选列表和 Activity 立即刷新。
- Discover detail drawer 现在可以编辑当前 item 的 favorite note/tags；未收藏 item 可从详情直接保存为 favorite。
- Rust fixture 已覆盖 favorite note/tags 在关闭连接并重新打开 SQLite 后仍保留。
- Favorites JSON export 返回 schema/version=1 的 bounded payload；import 只接受已有 catalog item，重复 item 跳过，已存在 favorite 覆盖 note/tags，并记录 `favorites_imported` Activity。
- Browser preview 已有 honest fallback，真实 local sync 仍只在 Tauri runtime 的 Rust command 内执行。

## 第一批候选切片

1. Favorites 备注/标签编辑闭环：从 Discover/detail/Favorites 统一进入现有 typed favorites command，并验证重启持久化。
2. Favorites JSON 导入导出：payload-only typed backend boundary 已完成；后续如需 OS file picker，必须先登记 fs/dialog capability。
3. Dashboard 缓存数据串联：复用 backend summaries 展示 sources、catalog、favorites 和 activity 的本地状态。
4. Detail 信息密度：展示 metadata keys、capabilities/skill 摘要、source provenance 和安全边界提示，但不渲染 raw HTML。

## 风险与阻塞

- 不实现 health/version job、AI explain、真实 MCP initialize、外部脚本运行或客户端配置自动写入。
- 不读取 GitHub private repo，不使用 token，不二次拉取 README/release/tag，除非先更新 network/security/API contract。
- 不把 FTS/ranking 作为 STAGE-03 第一切片前置条件；需要时单独设计 backend search contract。

## 下一阶段重点

- 当前仍在 STAGE-03；下一步不是切换阶段，而是串联 Dashboard 本地缓存摘要。
- STAGE-04 才进入 JobRunner、health/version streaming 和 cancellation。

## 验收判断

- 已通过：搜索结果可收藏，收藏后立即出现在 Favorites，并可从 Favorites saved list 与 Discover detail drawer 编辑 note/tags。
- 已通过：收藏备注和本地标签在 SQLite reopen fixture 中保留。
- 已通过：收藏可导出为 JSON 并重新导入；import/export 不使用 frontend 文件系统能力。
- 待通过：详情抽屉展示 capabilities 或 Skill 摘要。
- 待通过：Dashboard 无网络时显示缓存数据。

## 已验证命令

继承 STAGE-02 baseline：

```bash
pnpm check
pnpm build
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
pnpm tauri build --debug --no-bundle --ci
```

STAGE-03 第一切片新增验证：

```bash
pnpm check
pnpm build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo test --manifest-path src-tauri/Cargo.toml favorites::tests
```

Browser smoke：Favorites seed sample catalog -> save favorite with note/tags -> edit saved favorite metadata -> edit same favorite from Discover detail drawer；1280px 与 390px viewport 均无水平溢出。Console error 仅剩已知 `favicon.ico` 404 静态资源噪声。

STAGE-03 第二切片新增验证：

```bash
pnpm check
pnpm build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo test --manifest-path src-tauri/Cargo.toml favorites::tests
```

Browser smoke：Favorites seed sample catalog -> save favorite with note/tags -> Export JSON -> remove favorite -> paste payload -> Import JSON；导入后 summary 显示 created/updated/missing/duplicate，Activity 出现 `favorites_imported`，1280px 与 390px viewport 均无水平溢出。Console error 仅剩已知 `favicon.ico` 404 静态资源噪声。

## 关联文档

- [REQ-004 Discover, Favorites, and Dashboard UI](../../requirements/normalized/REQ-004-discover-favorites-dashboard-ui.md)
- [WS-04 Discover, Favorites, and Dashboard UI](../../requirements/workstreams/WS-04-discover-favorites-dashboard-ui.md)
- [MCP Browser Frontend System](../standards/mcp-browser-frontend-system.md)
- [Stage-03 Handoff](../handoffs/active/stage-03-discover-favorites-dashboard-ui.md)
