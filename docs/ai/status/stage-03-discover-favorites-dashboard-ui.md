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

- 已完成：继承 STAGE-01 backend-owned SQLite 与 STAGE-02 cached catalog/search/detail/favorite bridge。
- 已完成：Favorites 备注/标签编辑闭环，覆盖 saved list、Discover detail drawer 和 SQLite reopen fixture。
- 已完成：Favorites JSON payload-only import/export；`favorites_export_json` read-only，`favorites_import_json` local-write，无 frontend fs/dialog capability。
- 已完成：Dashboard 本地缓存摘要；`dashboard_summary` 从 mock 升级为 backend-owned SQLite read-only 聚合。
- 未开始：完整详情信息密度。

## 本阶段关键成果

- Favorites 可编辑 note/tags，Discover detail drawer 与 Favorites saved list 共享同一保存路径。
- JSON export/import 具备 schema/version/size/count validation、dedupe、missing catalog skip、existing overwrite 和 sensitive note/tag rejection。
- Dashboard 通过 `dashboard_summary` 展示 sources/catalog/favorites/activity 本地摘要，并显式标出 health/version checks 在 STAGE-04 前不可运行。
- Browser preview 已有 honest fallback，真实 local sync 仍只在 Tauri runtime 的 Rust command 内执行。

## 第一批候选切片

1. Favorites 备注/标签编辑闭环：从 Discover/detail/Favorites 统一进入现有 typed favorites command，并验证重启持久化。
2. Favorites JSON 导入导出：payload-only typed backend boundary 已完成；后续如需 OS file picker，必须先登记 fs/dialog capability。
3. Dashboard 缓存数据串联：已完成；复用 backend summaries 展示 sources、catalog、favorites 和 activity 的本地状态。
4. Detail 信息密度：展示 metadata keys、capabilities/skill 摘要、source provenance 和安全边界提示，但不渲染 raw HTML。

## 风险与阻塞

- 不实现 health/version job、AI explain、真实 MCP initialize、外部脚本运行或客户端配置自动写入。
- 不读取 GitHub private repo，不使用 token，不二次拉取 README/release/tag，除非先更新 network/security/API contract。
- 不把 FTS/ranking 作为 STAGE-03 第一切片前置条件；需要时单独设计 backend search contract。

## 下一阶段重点

- 当前仍在 STAGE-03；下一步不是切换阶段，而是增强 Detail 信息密度。
- STAGE-04 才进入 JobRunner、health/version streaming 和 cancellation。

## 验收判断

- 已通过：搜索结果可收藏，收藏后立即出现在 Favorites，并可从 Favorites saved list 与 Discover detail drawer 编辑 note/tags。
- 已通过：收藏备注和本地标签在 SQLite reopen fixture 中保留。
- 已通过：收藏可导出为 JSON 并重新导入；import/export 不使用 frontend 文件系统能力。
- 已通过：Dashboard 无网络时显示 backend-owned SQLite 本地缓存数据。
- 待通过：详情抽屉展示 capabilities 或 Skill 摘要。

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

Browser smoke：Favorites seed/save/edit 与 Discover detail edit 通过；1280px/390px 无水平溢出，console error 仅已知 `favicon.ico` 404。

STAGE-03 第二切片新增验证：

```bash
pnpm check
pnpm build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo test --manifest-path src-tauri/Cargo.toml favorites::tests
```

Browser smoke：Favorites export/remove/import restore 通过，summary 与 `favorites_imported` Activity 正常；1280px/390px 无水平溢出，console error 仅已知 `favicon.ico` 404。

STAGE-03 第三切片新增验证：

```bash
pnpm check
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo test --manifest-path src-tauri/Cargo.toml dashboard::tests
```

待补 Browser smoke：Dashboard seed sample catalog/favorite 后显示 sources/catalog/favorites/activity 本地缓存摘要；1280px 与 390px viewport 无水平溢出。

## 关联文档

- [REQ-004 Discover, Favorites, and Dashboard UI](../../requirements/normalized/REQ-004-discover-favorites-dashboard-ui.md)
- [WS-04 Discover, Favorites, and Dashboard UI](../../requirements/workstreams/WS-04-discover-favorites-dashboard-ui.md)
- [MCP Browser Frontend System](../standards/mcp-browser-frontend-system.md)
- [Stage-03 Handoff](../handoffs/active/stage-03-discover-favorites-dashboard-ui.md)
