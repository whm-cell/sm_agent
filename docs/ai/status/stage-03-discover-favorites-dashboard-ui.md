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
- 进行中：STAGE-03 第一切片规划，优先 Favorites 备注/标签编辑闭环。
- 未开始：Favorites JSON 导入导出、Dashboard 缓存数据串联和完整详情信息密度。

## 本阶段关键成果

- 当前阶段刚启动，尚未新增 STAGE-03 专属实现成果。
- Browser preview 已有 honest fallback，真实 local sync 仍只在 Tauri runtime 的 Rust command 内执行。

## 第一批候选切片

1. Favorites 备注/标签编辑闭环：从 Discover/detail/Favorites 统一进入现有 typed favorites command，并验证重启持久化。
2. Favorites JSON 导入导出：本地文件或文本 payload 需先定义 typed backend boundary，不允许 frontend 任意 fs 写入。
3. Dashboard 缓存数据串联：复用 backend summaries 展示 sources、catalog、favorites 和 activity 的本地状态。
4. Detail 信息密度：展示 metadata keys、capabilities/skill 摘要、source provenance 和安全边界提示，但不渲染 raw HTML。

## 风险与阻塞

- 不实现 health/version job、AI explain、真实 MCP initialize、外部脚本运行或客户端配置自动写入。
- 不读取 GitHub private repo，不使用 token，不二次拉取 README/release/tag，除非先更新 network/security/API contract。
- 不把 FTS/ranking 作为 STAGE-03 第一切片前置条件；需要时单独设计 backend search contract。

## 下一阶段重点

- 当前仍在 STAGE-03；下一步不是切换阶段，而是完成 Favorites 备注/标签编辑闭环。
- STAGE-04 才进入 JobRunner、health/version streaming 和 cancellation。

## 验收判断

- 待通过：搜索结果可收藏，收藏后立即出现在 Favorites。
- 待通过：收藏备注和本地标签重启后保留。
- 待通过：收藏可导出为 JSON 并重新导入。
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

## 关联文档

- [REQ-004 Discover, Favorites, and Dashboard UI](../../requirements/normalized/REQ-004-discover-favorites-dashboard-ui.md)
- [WS-04 Discover, Favorites, and Dashboard UI](../../requirements/workstreams/WS-04-discover-favorites-dashboard-ui.md)
- [MCP Browser Frontend System](../standards/mcp-browser-frontend-system.md)
- [Stage-03 Handoff](../handoffs/active/stage-03-discover-favorites-dashboard-ui.md)
