# Stage-09 Chinese-first i18n

更新时间：2026-06-17
阶段或版本：STAGE-09
状态：已确认

## 新增功能

- 默认 locale 改为 `zh-CN`，并通过 Rust-owned settings、SQLite migration、typed IPC DTO 和 browser preview fallback 保持一致。
- 新增前端 i18n foundation：typed message catalog、locale state、`document.documentElement.lang` 同步和 label helper。
- AppShell、SidebarNav、StatusBadge、Settings、Dashboard、Activity、EmptyState、Sources、Favorites、Health 主路径产品文案已迁移到 message catalog/helper。
- 新增 source/catalog/favorites/health/filter/job/error/AI material/status/dashboard 等 label mapping；已知 backend/browser preview 固定产品说明在前端映射为中文。
- 新增 `formatMessage()` 和第二层 label mapping：storage safe message、catalog item type enum、AI material section/fact/category/policy/role、Health history message 和动态 job/activity 文案可中文展示。

## 修复问题

- 修复首屏持续显示“正在加载仪表盘边界...”且按钮无法点击的问题：启动加载改为 `onMount`，`AppLocale` wire value 固定为 `zh-CN` / `en-US`。
- Favorites 初始化加载从响应式 `$effect` 改为 `onMount`，降低重复加载风险。
- 移除每个页面顶部重复出现的 AppShell stage summary / security boundary 固定区，页面首屏直接进入业务内容。
- 修正 Favorites 页展示全量 skill catalog 的业务混乱：Favorites 只显示已收藏记录，新增收藏从 Discover 完成。

## 行为变化

- 首次启动、browser preview 和 settings reset 默认展示中文。
- Settings 可即时切换并保存 `zh-CN` / `en-US`。
- Favorites 页不再拉取全量 `catalog_list` 作为候选列表，只通过 `favorites_list` 展示和管理已保存收藏。
- 外部 catalog metadata、README、`SKILL.md`、provider output、用户输入、路径、命令名和 stable error code 不翻译。
- 未知 backend message/event/status 值原样显示；完整 `messageKey/messageArgs` wire contract 留作后续阶段。

## 破坏性变更

- 无。settings schema 通过 migration 补 `locale`，旧库可继续迁移。

## 验证范围

- `cargo test --manifest-path src-tauri/Cargo.toml settings::tests`
- `cargo test --manifest-path src-tauri/Cargo.toml storage::tests::migration_adds_locale_to_existing_settings_table`
- `cargo test --manifest-path src-tauri/Cargo.toml`
- `pnpm check`
- `pnpm build`
- 1280px headless Chrome click smoke：首屏 loading 退出，Discover 和 Settings 导航可点击，无 page runtime error。
- 1280px / 390px static build 中文 UI smoke：Dashboard、Discover、Favorites、Health、Settings 主路径中文关键字可见，主要英文产品文案未残留，无 page runtime error。
- Settings `en-US` fallback CDP smoke：`document.documentElement.lang == "en-US"`，Settings/Language/Storage/Save 可见，产品中文 label 无残留，无 horizontal overflow。
- 第二层中文 UI smoke：Settings storage message 已中文；Favorites/Health 不再直出 `mcpServer` / `agentSkill`；Health 动态 job 文案已中文，未残留 `Scheduled batch` / `Health status:`。
- `.codex/hooks/run_with_repo_python.sh scripts/check_requirements_shape.py`
- `.codex/hooks/run_with_repo_python.sh scripts/check_ai_governance.py`
- `.codex/hooks/run_with_repo_python.sh scripts/check_context_budget.py`
- `.codex/hooks/run_with_repo_python.sh scripts/check_code_shape.py --all`
- `git diff --check`

## 关联文档

- [AI 文档入口索引](../index.md)
- [Stage-09 Status](../status/stage-09-i18n-chinese-first.md)
- [Stage-09 Handoff](../handoffs/active/stage-09-i18n-chinese-first.md)
- [REQ-007 i18n and Chinese-first Localization](../../requirements/normalized/REQ-007-i18n-chinese-first-localization.md)
- [WS-07 i18n and Chinese-first Localization](../../requirements/workstreams/WS-07-i18n-chinese-first-localization.md)
