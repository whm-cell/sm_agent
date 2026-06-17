# 需求追踪矩阵

更新时间：2026-06-17
当前状态：首批 PRD traceability 已建立；brew-browser 参考证据已映射到现有 `REQ-001..006`；`REQ-001..007 / WS-01..07 / STAGE-00..05,09` 已完成。

## 目的

本文件用于把原始需求文档、标准化需求、工作流、开发阶段和验证信息串联起来。

## 使用说明

- 每个原始需求文档应先有 `REQDOC-XX`。
- 标准化后拆成 `REQ-XXX`。
- 开发侧按 `WS-XX` 工作流组织。
- 阶段执行按 `STAGE-XX` 推进。
- `docs/ai/` 下的 `handoff`、`status`、runtime reducer 草稿若引用了 `REQ-XXX` / `WS-XX`，应与本矩阵保持一致。

## 矩阵

| 原始文档 | 标准化需求 | 工作流 | 开发阶段 | 当前状态 | 验收/测试 |
| --- | --- | --- | --- | --- | --- |
| REQDOC-001 | REQ-001 Product Scope and Architecture | WS-01 Product Scope and Architecture | STAGE-00 | 已完成 | `pnpm check`、`pnpm build`、`cargo test --manifest-path src-tauri/Cargo.toml`、`pnpm tauri build --debug --no-bundle --ci`、browser smoke |
| REQDOC-001 | REQ-002 Data Model, Storage, and Settings | WS-02 Data Model, Storage, and Settings | STAGE-01 | 已完成 | SQLite schema/migration、settings commands、sources CRUD commands、catalog/favorites commands、future-stage reference tables、Activity safe write/read、Settings/Sources/Favorites UI、settings/source/catalog/favorite persistence tests、redaction fixtures、真实 corrupt settings fail-closed fixture 和 ADR-003 keyring/reference-only review 已通过 |
| REQDOC-001 | REQ-003 Source Adapters and Indexing | WS-03 Source Adapters and Indexing | STAGE-02 | 已完成 | 已通过：local `SKILL.md` sync、本地 custom JSON file parse、Official/GitHub bounded parser fixtures、custom JSON / Official Registry / GitHub Repository backend-mediated network sync + TTL/stale/force-refresh cache、cached `catalog_search/catalog_get`、`sources_sync` localWrite/network side-effect、Discover 基础 sync/search/detail/favorite/filter/sort/refresh bridge、user-facing error display、URL/SSRF deny fixtures、重复 sync 和 GitHub duplicate-upsert 不重复显示 |
| REQDOC-001 | REQ-004 Discover, Favorites, and Dashboard UI | WS-04 Discover, Favorites, and Dashboard UI | STAGE-03 | 已完成 | 已通过：搜索结果收藏后进入 Favorites、Favorites saved list 与 Discover detail drawer 可编辑 note/tags、SQLite reopen fixture 覆盖备注/标签保留、JSON payload-only 导出与重新导入、Dashboard 无网络显示 backend-owned SQLite 缓存摘要、详情展示 Skill/Capability 摘要、capabilities、provenance、metadata keys 和 safety boundary |
| REQDOC-001 | REQ-005 Health, Version, and Activity Jobs | WS-05 Health, Version, and Activity Jobs | STAGE-04 | 已完成 | 已通过：JobRunner typed event transcript、fake/local health/version adapter、health/version result persistence、Activity 写入、Health & Versions UI、Dashboard rollup、`activity_get(job_id)` detail、Tauri event stream、item-boundary running cancellation、bounded scheduler max concurrency 5、Favorites latest health/version 状态联动、`jobs_history` read-only item history、STAGE-04 收口 review |
| REQDOC-001 | REQ-006 AI Explain, Security, and Roadmap Closure | WS-06 AI Explain, Security, and Roadmap Closure | STAGE-05 | 已完成 | 已通过：provider-free `ai_explain_material(item_id)`、metadata material boundary、redaction fixtures、prompt-boundary fixtures、Discover detail safe preview、material-only `ai_explain(item_id)` persistence、`ai_explanation_get(item_id)`、Activity `aiExplain` detail、Dashboard saved explanation risk summary、rdiag-style Z.ai provider profile/key source commands、Settings provider key source UI、credentials status 不泄漏 key、MVP acceptance checklist、fake provider gate 的显式 allow/network/key 检查与 mapped explanation、真实 provider adapter skeleton 的 request/mapping/error 脱敏 fake-transport fixtures、provider error no-save fixture、Discover provider gate readiness 和 disabled-state UX、默认 ignored live smoke harness、真实 Z.ai live explain success smoke、rate-limit/offline fail-closed validation、`pnpm release:smoke`、Tauri debug build smoke、CDP browser responsive smoke 和路线图收口 |
| REQDOC-003 | REQ-007 i18n and Chinese-first Localization | WS-07 i18n and Chinese-first Localization | STAGE-09 | 已完成 | 已通过：settings locale migration/default `zh-CN`、typed IPC DTO、frontend message catalog/helper、AppShell/SidebarNav/StatusBadge/Settings/Dashboard/Activity/EmptyState/Sources/Favorites/Health 核心 UI 中文化、known backend/browser preview product message frontend mapping、Favorites `onMount` 初始化、1280px/390px 中文 UI smoke、Settings `en-US` fallback CDP smoke、`cargo test --manifest-path src-tauri/Cargo.toml settings::tests`、`cargo test --manifest-path src-tauri/Cargo.toml`、`pnpm check`、`pnpm build`、governance checks |
| REQDOC-002 | REQ-001 Product Scope and Architecture | WS-01 Product Scope and Architecture | STAGE-00 | 参考证据已吸收 | brew-browser-style typed IPC、local-first desktop architecture 和 ADR-001 作为 planning constraints |
| REQDOC-002 | REQ-002 Data Model, Storage, and Settings | WS-02 Data Model, Storage, and Settings | STAGE-01 | 参考证据已吸收 | settings/offline/cache strategy 进入数据底座验收关注点 |
| REQDOC-002 | REQ-003 Source Adapters and Indexing | WS-03 Source Adapters and Indexing | STAGE-02 | 参考证据已吸收 | backend-mediated network adapters、offline fallback 和 URL/SSRF boundary |
| REQDOC-002 | REQ-004 Discover, Favorites, and Dashboard UI | WS-04 Discover, Favorites, and Dashboard UI | STAGE-03 | 参考证据已吸收 | dense desktop UI、Cmd+K、detail drawer、activity drawer 和 Svelte state boundary |
| REQDOC-002 | REQ-005 Health, Version, and Activity Jobs | WS-05 Health, Version, and Activity Jobs | STAGE-04 | 参考证据已吸收 | per-job structured streaming、cancellation 和 JobRunner event contract |
| REQDOC-002 | REQ-006 AI Explain, Security, and Roadmap Closure | WS-06 AI Explain, Security, and Roadmap Closure | STAGE-05 | 参考证据已吸收 | network/offline/privacy controls、AI redaction 和 product verification matrix |
