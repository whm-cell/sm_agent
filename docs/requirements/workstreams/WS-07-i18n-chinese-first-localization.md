# WS-07 i18n and Chinese-first Localization

更新时间：2026-06-17
工作流编号：WS-07
工作流名称：i18n and Chinese-first Localization
文档定位：projection document

## 使用边界

- 本文档只保留 workflow 目标、覆盖需求、阶段建议与验收模型。
- 不重复当前完成态、最新验证结果或 smoke 证据。
- 当前执行状态默认以 `working-context`、`handoff`、`status` 与 `traceability-matrix.md` 为准。

## 业务目标

- 让 MCP Skills Browser 的默认使用体验首先面向中文用户。
- 把 UI 文案从硬编码英文迁移到可维护的 message catalog。
- 将语言选择纳入 backend-owned settings，保持 local-first 和 typed IPC 边界。

## 覆盖需求

- REQ-007：i18n and Chinese-first Localization

## 主要模块

- `src/lib/i18n/*`：locale、message catalog、label helpers。
- `src/lib/components/*`：核心 UI 文案迁移。
- `src/lib/stores/settings.svelte.ts`：locale draft、load/save/reset 同步。
- `src/lib/types/ipc.ts`：locale DTO。
- `src/lib/api/commands.ts`：browser preview settings locale。
- `src-tauri/src/settings.rs`：Rust enum、validation、read/update/reset。
- `src-tauri/src/storage.rs`：SQLite migration。
- `docs/ai/*` 和 `docs/requirements/*`：harness traceability 和阶段状态。

## 阶段拆分建议

- STAGE-09：Chinese-first i18n

## 验收模型

- 默认 locale 为 `zh-CN`。
- Settings 可展示并保存 language/locale。
- Reset settings 回到 `zh-CN`。
- 核心 UI 文案、状态标签、loading/error fallback 和 aria/title 不再直接散落硬编码英文。
- 中文 UI 在 1280px 和 390px 视口下无明显 horizontal overflow。
- Rust settings tests、frontend check/build、requirements/governance/context/code-shape/diff checks 通过。

## 风险与依赖

- Locale schema migration 必须兼容已有 SQLite DB。
- 外部 metadata 和用户内容不得被翻译成产品文案，也不得进入 trusted instruction 层。
- 若后续需要完整多语言平台，应另开 `messageKey/messageArgs` backend contract 或 ADR。

## 关联文档

- 需求追踪矩阵：[traceability-matrix.md](../traceability-matrix.md)
- 当前阶段 `status`：[Stage-09 Chinese-first i18n Status](../../ai/status/stage-09-i18n-chinese-first.md)
- 相关 `handoff`：[Stage-09 Chinese-first i18n Handoff](../../ai/handoffs/active/stage-09-i18n-chinese-first.md)
