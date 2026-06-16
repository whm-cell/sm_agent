# 2026-06-16 Stage-02 Source Adapters and Indexing

更新时间：2026-06-16
阶段或版本：STAGE-02
状态：已确认

- Stage：STAGE-02
- Requirement IDs：REQ-003
- Workstream IDs：WS-03
- Outcome：已完成

## 新增功能

- 建立 backend-mediated `SourceAdapter` boundary。
- 支持 local skill directory、local custom JSON、custom JSON URL、Official Registry 和 GitHub repository source sync。
- 支持 cached `catalog_search` / `catalog_get`，并把 sync 结果写入 catalog、activity_jobs 和 Activity safe log。
- 支持 network source Settings/source 双 gate、HTTPS/SSRF/redirect/timeout/512KiB cap、ETag/Last-Modified、TTL reuse、stale fallback 和 typed force refresh revalidation。
- Discover 已接入 sync/search/detail/favorite/filter/sort/refresh bridge，并通过 desktop/mobile Playwright smoke。

## 修复问题

- 补齐 GitHub duplicate-upsert fixture，覆盖同一 GitHub repo 不重复显示为多个主结果的验收口径。

## 行为变化

- `sources_sync.forceRefresh` 可显式触发 network source backend revalidation，但不绕过 Settings/source gate、URL/SSRF、redirect、timeout 或 response cap。

## 破坏性变更

- 无。

## 验证范围

```bash
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml adapters::tests
pnpm check
pnpm build
pnpm tauri build --debug --no-bundle --ci
```

Browser smoke 已验证 Discover detail/favorite/filter/sort/refresh、Esc close、1280px/390px 无水平溢出和 console error 0（favicon 404 作为静态资源缺失噪声过滤）。

## 关联文档

- [Stage-02 Source Adapters and Indexing Status](../status/stage-02-source-adapters-indexing.md)
- [Stage-02 Source Adapters and Indexing Handoff](../handoffs/active/stage-02-source-adapters-indexing.md)
- [Traceability Matrix](../../requirements/traceability-matrix.md)

## 后续阶段

- STAGE-03：Favorites 备注/标签、导入导出、Dashboard 缓存数据串联和完整详情。
- STAGE-04：JobRunner streaming/cancellation、health/version jobs。
- STAGE-05：AI explain、风险摘要和 MVP 总体验收。
- 可选 GitHub token/private repo、README/release/tag 二次请求和 scheduled sync 仍需先更新 network/security/API contract。
