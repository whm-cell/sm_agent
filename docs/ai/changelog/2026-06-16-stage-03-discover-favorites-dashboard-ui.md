# 2026-06-16 Stage-03 Discover, Favorites, and Dashboard UI

更新时间：2026-06-16
阶段或版本：STAGE-03
状态：已确认

- Stage：STAGE-03
- Requirement IDs：REQ-004
- Workstream IDs：WS-04
- Outcome：已完成

## 新增功能

- Favorites 支持 note/tags 编辑，Discover detail drawer 与 Favorites saved list 共享同一保存路径。
- Favorites 支持 JSON payload-only 导入导出；frontend 不获得任意文件读写能力。
- Dashboard 通过 `dashboard_summary` 展示 backend-owned SQLite 本地缓存摘要，包括 sources、catalog、favorites 和 activity。
- Detail drawer 展示 backend-generated metadata insights：summary、capabilities、provenance、metadata keys 和 safety boundary。

## 修复问题

- 补齐 Detail metadata key/name/value 的脱敏和 bounded rendering，避免 raw metadata JSON 或 secret-like 字段名进入详情视图。

## 行为变化

- `catalog_get` 的 metadata summary 从 keys-only 扩展为 redacted typed insight DTO。
- Detail view 不展示 raw metadata JSON、raw HTML、外部 README/release/tag，也不触发 health/version job、AI explain、MCP initialize、skill script 或 package install。
- Dashboard 中 health/version checks 在 STAGE-04 前保持 unsupported 明示状态。

## 破坏性变更

- 无。

## 验证范围

```bash
pnpm check
pnpm build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo test --manifest-path src-tauri/Cargo.toml
pnpm tauri build --debug --no-bundle --ci
```

Browser smoke 覆盖 Favorites note/tag、JSON import/export、Dashboard cached summary、Discover detail insights、1280px/390px 无水平溢出。`favicon.ico` 404 作为静态资源缺失噪声过滤。

## 关联文档

- [Stage-03 Discover, Favorites, and Dashboard UI Status](../status/stage-03-discover-favorites-dashboard-ui.md)
- [Stage-03 Discover, Favorites, and Dashboard UI Handoff](../handoffs/active/stage-03-discover-favorites-dashboard-ui.md)
- [Traceability Matrix](../../requirements/traceability-matrix.md)

## 后续阶段

- STAGE-04：JobRunner streaming/cancellation、health/version jobs 和 Activity 历史。
- STAGE-05：AI explain、风险摘要和 MVP 总体验收。
- OS 文件导入导出、GitHub token/private repo、README/release/tag 二次请求和 scheduled sync 仍需先更新 capability、network/security 或 API contract。
