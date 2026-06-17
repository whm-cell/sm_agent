# REQ-007 i18n and Chinese-first Localization

更新时间：2026-06-17
需求编号：REQ-007
来源文档：REQDOC-003
需求标题：i18n and Chinese-first Localization
状态：已完成

## 背景

- MVP 和后续 post-MVP 阶段已完成核心本地管理链路、beta packaging、signing readiness 和 skill-aware search。
- 用户明确要求第一时间支持中文，并把接入规范、顺序和实施纳入 harness 阶段性任务。
- 本需求已在 STAGE-09 完成本阶段 scope：默认 `zh-CN`、Rust-owned locale persistence、核心 UI message catalog/helper 迁移和 responsive smoke。

## 目标

- 默认产品界面语言为 `zh-CN`。
- 用户可在 Settings 中查看和保存 locale。
- Locale 通过 Rust-owned SQLite settings 持久化，并通过 typed IPC DTO 暴露给前端。
- 前端建立 i18n message catalog 和 helper，核心 UI 文案从硬编码迁移到 message lookup。
- 中文 UI 在桌面和移动窄视口下不出现明显横向溢出。

## 范围

### 包含

- `zh-CN` 默认语言和 `en-US` fallback。
- Settings locale 字段、SQLite migration、Rust enum/validation、TS DTO 和 browser preview fallback。
- App shell、navigation、status labels、Settings、Dashboard、Discover、Favorites、Health、Activity、EmptyState 的核心产品文案。
- Frontend error fallback、loading、aria-label/title 的中文化。
- Verification matrix、status、handoff、working-context 和 index 的 harness 同步。

### 不包含

- 机器翻译、AI 翻译、远端词库、动态语言包下载或 telemetry。
- 翻译外部 catalog item name/summary、README、`SKILL.md` 原文、provider output、用户输入、路径、命令名或 stable error code。
- RTL、复杂 ICU 复数规则、全量日期/数字地域化。
- 默认执行外部 CLI、MCP tools、skill scripts、package installs、provider calls 或客户端配置写入。

## 验收条件

- 首次启动、browser preview 和 settings reset 默认 `locale=zh-CN`。
- 已有 SQLite DB 可迁移到包含 `locale` 的 schema，重复 migration 安全。
- `settings_get/settings_update/settings_reset` 支持 locale 并验证非法 locale fail closed 或返回 typed validation error。
- 核心 UI 的导航、面板标题、按钮、状态标签、loading/error fallback 和 Settings locale control 使用 message catalog。
- `document.documentElement.lang` 与当前 locale 同步。
- `cargo test --manifest-path src-tauri/Cargo.toml settings::tests`、`cargo test --manifest-path src-tauri/Cargo.toml`、`pnpm check`、`pnpm build` 和 governance checks 通过。

## 依赖与前置条件

- 依赖 WS-02 的 Rust-owned settings 和 SQLite storage。
- 依赖 WS-04 的 Svelte store/action 和 dense desktop UI 基础。
- 依赖 STAGE-08 当前 dirty changes 不被回滚。

## 风险与待澄清项

- 若一次性翻译所有 backend safe messages，变更面会过大；首阶段以前端 message catalog 和 stable code mapping 为主。
- 中文文本可能比英文更长，必须用视口 smoke 或截图检查布局。
- `en-US` fallback 是工程兜底，不代表本阶段交付完整英文体验。

## 关联工作流

- WS-07：i18n and Chinese-first Localization

## 关联阶段

- STAGE-09：Chinese-first i18n
