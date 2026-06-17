# Stage-09 Chinese-first i18n Status

更新时间：2026-06-17
阶段：STAGE-09
状态：已完成

## 需求与工作流标识

- Requirement IDs：REQ-007
- Workstream IDs：WS-07

## 当前阶段目标

- 将 i18n 接入规范和执行顺序纳入 harness。
- 默认支持中文 `zh-CN`，保留 `en-US` fallback。
- 将 locale 纳入 Rust-owned settings 和 typed IPC。
- 建立前端 message catalog，并迁移核心 UI 文案。

## 当前完成度

- 已完成：阶段目标、REQ/WS 绑定和验收模型已定义。
- 已完成：settings locale persistence、SQLite v2 migration、typed IPC DTO、browser preview locale default。
- 已完成：frontend i18n foundation、`zh-CN` 默认 catalog、`en-US` fallback、`document.documentElement.lang` 同步。
- 已完成：AppShell、SidebarNav、StatusBadge、SettingsPanel、DashboardPanel、ActivityDrawer、EmptyState 的首批静态产品文案迁移。
- 已完成：修复 i18n 第一切片首屏持续 loading / 按钮无法点击问题；启动加载改为 mount-time 初始化，`AppLocale` IPC wire value 固定为 `zh-CN` / `en-US`。
- 已完成：扩展 `src/lib/i18n/messages.ts` 和 `labels.ts`，覆盖 source/catalog/favorites/health/filter/job/error/AI material/status label。
- 已完成：SourcesPanel、FavoritesPanel、HealthPanel 的产品自有 UI 文案、button、aria/title、placeholder、empty/loading/error 状态迁移到 message catalog 或 label helper。
- 已完成：Favorites 初始化加载从响应式 `$effect` 改为 `onMount`，降低重复加载和首屏循环风险。
- 已完成：dashboard security/unavailable/navigation、store fallback error、job/activity event/status 的前端 mapping。
- 已完成：第二层 i18n 覆盖，包含 Settings storage safe message、raw catalog item type enum、Health history message、AI material section/fact/category/policy/role label 和动态 job/activity 文案。
- 已完成：移除 AppShell 全局 stage summary / security boundary 固定区，避免每个页面首屏都重复展示治理信息。
- 已完成：修正 Favorites 页业务边界，只展示和管理已收藏 skill/server；全量 catalog 候选收藏入口保留在 Discover。
- 延后：完整 backend `messageKey/messageArgs` contract、多 locale 扩展、动态语言包。

## 本阶段关键成果

- 新增 `REQDOC-003 / REQ-007 / WS-07`，把 Chinese-first i18n 作为正式 post-MVP 阶段纳入 traceability。
- Settings 默认 locale 为 `zh-CN`；`settings_update` 可保存 `en-US`，`settings_reset` 回到 `zh-CN`。
- 旧 SQLite settings 表可迁移补 `locale` 列，schema version 提升到 2。
- 前端新增 typed message catalog 和 locale state，Settings 语言选择可即时预览并保存。
- Discover/Sources、Favorites、Health & Versions 主路径已使用中文产品文案；外部 catalog metadata、用户输入、路径、命令名、provider output 和 stable error code 保持原值。
- Browser preview / backend 已知固定产品说明继续通过前端 mapping 显示中文；动态 batch/status/favorite/job 文案通过 catalog template 格式化。
- AppShell 不再在所有页面顶部固定渲染 REQ/WS/command/security boundary 卡片；页面内容直接进入当前业务面板。
- Favorites 页不再拉取并渲染全量 `catalog_list` 候选项，只使用 `favorites_list` 返回的已收藏记录；新增收藏从 Discover 完成。

## 风险与阻塞

- 当前工作树已有 STAGE-08 search/ranking 未提交变更；i18n 任务不得回滚或重写这些改动。
- 中文文案长度可能影响 dense desktop layout；1280px 与 390px 中文 UI smoke 已通过，仍需后续真实 Tauri window 视觉复核。
- 外部 metadata、README、`SKILL.md`、provider output 和用户输入不得被翻译或作为 trusted product copy。
- backend 仍返回部分英文 safe message；本阶段已用前端 exact-message/status mapping 覆盖已知产品说明，完整 `messageKey/messageArgs` wire contract 留作后续阶段。

## 下一阶段重点

- 评估是否需要完整英文产品体验、更多 locale、动态语言包或 backend `messageKey/messageArgs` contract。

## 验收判断

- 达到本阶段 scope：默认 `zh-CN`、`en-US` fallback、Rust-owned locale persistence、核心 UI message catalog 迁移、前端 mapping、responsive smoke 和静态/后端/harness 检查均已覆盖。
- 不包含：完整多语言平台、动态语言包、后端 `messageKey/messageArgs` wire contract、外部内容翻译。

## 已运行验证

- `cargo test --manifest-path src-tauri/Cargo.toml settings::tests`
- `cargo test --manifest-path src-tauri/Cargo.toml storage::tests::migration_adds_locale_to_existing_settings_table`
- `cargo test --manifest-path src-tauri/Cargo.toml`
- `pnpm check`
- `pnpm build`
- 1280px headless Chrome smoke against `http://127.0.0.1:4173/`：loading cleared; Discover and Settings nav clickable; no page runtime errors.
- 1280px / 390px static build smoke against `http://127.0.0.1:4174/`：Dashboard、Discover、Favorites、Health、Settings 中文主路径均出现预期中文关键字；主要英文产品文案未残留；无 page runtime error。
- Settings `en-US` fallback CDP smoke：`document.documentElement.lang == "en-US"`；Settings/Language/Storage/Save fallback 文案可见；产品中文 label 无残留；无 horizontal overflow。
- 第二层中文 UI smoke：Settings storage message 已中文；Favorites/Health 不再直出 `mcpServer` / `agentSkill`；Health 动态 job 文案显示“已调度批次/健康状态”，未残留 `Scheduled batch` / `Health status:`；无 horizontal overflow。
- `pnpm release:smoke`
- `.codex/hooks/run_with_repo_python.sh scripts/check_requirements_shape.py`
- `.codex/hooks/run_with_repo_python.sh scripts/check_ai_governance.py`
- `.codex/hooks/run_with_repo_python.sh scripts/check_context_budget.py`
- `.codex/hooks/run_with_repo_python.sh scripts/check_code_shape.py --all`
- `git diff --check`

## Next Best Work Review

- Best next work：若继续 i18n，先设计 backend `messageKey/messageArgs` contract 或更多 locale coverage strategy。
- Not recommended：继续把外部 metadata、README、`SKILL.md`、provider output、用户输入、路径、命令名或 stable error code 纳入翻译。
- Stop condition：本阶段核心 UI 默认中文、fallback、persistence、mapping 和 smoke 已完成；没有新 scope 时应停止 STAGE-09 扩张。

## 关联文档

- [REQ-007 i18n and Chinese-first Localization](../../requirements/normalized/REQ-007-i18n-chinese-first-localization.md)
- [WS-07 i18n and Chinese-first Localization](../../requirements/workstreams/WS-07-i18n-chinese-first-localization.md)
- [Stage-09 Handoff](../handoffs/active/stage-09-i18n-chinese-first.md)
- [MCP Browser Verification Matrix](../standards/mcp-browser-verification-matrix.md)
