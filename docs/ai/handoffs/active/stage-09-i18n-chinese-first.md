# Stage-09 Chinese-first i18n Handoff

更新时间：2026-06-17
阶段：STAGE-09
任务：i18n-chinese-first
状态：已完成

## 需求与工作流标识

- Requirement IDs：REQ-007
- Workstream IDs：WS-07

## 本任务目标

- 把 i18n 接入规范、顺序和默认中文要求纳入 harness 阶段任务。
- 实现 `zh-CN` 默认 locale、settings 持久化和前端 message catalog。
- 迁移核心 UI 文案，避免继续扩散硬编码英文。

## 已完成内容

- 已确定 STAGE-09 阶段边界：默认中文、locale persistence、frontend message catalog、核心 UI 文案迁移。
- 已绑定 `REQDOC-003 / REQ-007 / WS-07`。
- 已实现 Rust settings locale enum，默认 `zh-CN`，支持 `en-US` fallback 保存。
- 已实现 SQLite v2 migration：新库直接包含 `locale`，旧库通过 migration 补列。
- 已同步 TS IPC DTO、browser preview settings、settings store draft 和 AppShell 启动加载。
- 已新增 `src/lib/i18n` message catalog、locale state 和 label helper。
- 已迁移 AppShell、SidebarNav、StatusBadge、SettingsPanel、DashboardPanel、ActivityDrawer、EmptyState 的首批静态产品文案。
- 已修复首屏持续显示“正在加载仪表盘边界...”且按钮无法点击的问题：AppShell / SettingsPanel 初始化加载改为 `onMount`，避免响应式加载循环；`AppLocale` serde wire value 固定为 `zh-CN` / `en-US`，避免 Tauri 设置返回 `zhCn/enUs` 打断 i18n catalog lookup。
- 已扩展 `messages.ts` / `labels.ts`：新增 sources、favorites、health、filters、job、catalog、AI material、error、status label、dashboard mapping 等 key/helper。
- 已迁移 `SourcesPanel.svelte`：来源管理、目录搜索、结果/空状态、详情面板、AI Material、provider gate、Favorite Metadata、button、aria-label、placeholder 均使用 catalog/helper；外部 item/source/metadata/rank/provenance 值保持原样。
- 已迁移 `FavoritesPanel.svelte`：标题、loading、summary card、favorite editor、Saved Favorites、Health/Version filters、status chips、JSON Transfer、import/export、empty state、aria/placeholder 均使用 catalog/helper；note/tags/JSON payload 保持用户输入原样。
- 已将 Favorites 初始化加载从 `$effect` 改为 `onMount`，避免和 AppShell 类似的重复加载风险。
- 已修正 Favorites 页业务边界：页面只加载 `favorites_list` 并展示已收藏记录，不再渲染全量 catalog 候选项；新增收藏入口保留在 Discover。
- 已迁移 `HealthPanel.svelte`：toolbar、Catalog Jobs、Last Job、Item History、Status/Items/Unknown/Events/Concurrency/Batches、history empty state、button title、job action/event label 均使用 catalog/helper。
- 已补 dashboard/job/activity/error 前端 mapping：dashboard navigation/security/unavailable、本地 fallback error、已知 job status/type/event/message 走中文展示，未知 backend 值原样显示。
- 已补第二层 i18n 覆盖：Settings storage safe message、raw catalog item type enum、Health history message、AI material section/fact/category/policy/role label、动态 batch/status/favorite/job 文案均走 catalog/helper。
- 已运行 Rust/frontend/governance 首批验证，`pnpm release:smoke` 通过。
- 已运行 1280px headless Chrome click smoke：首屏 loading 退出，导航可切到“发现”和“设置”，无 page runtime error。
- 已运行 1280px / 390px static build 中文 UI smoke：Dashboard、Discover、Favorites、Health、Settings 主路径中文关键字可见，主要英文产品文案未残留，无 page runtime error。
- 已运行 Settings `en-US` fallback CDP smoke：`document.documentElement.lang == "en-US"`，Settings/Language/Storage/Save 可见，产品中文 label 无残留，无 horizontal overflow。
- 已运行第二层中文 UI smoke：Settings storage message 已中文；Favorites/Health 无 `mcpServer` / `agentSkill` raw enum；Health 动态 job 文案已中文，未残留 `Scheduled batch` / `Health status:`。

## 修改文件

- `docs/requirements/source/REQDOC-003-i18n-chinese-first.md`
- `docs/requirements/normalized/REQ-007-i18n-chinese-first-localization.md`
- `docs/requirements/workstreams/WS-07-i18n-chinese-first-localization.md`
- `docs/requirements/index.md`
- `docs/requirements/traceability-matrix.md`
- `docs/ai/status/stage-09-i18n-chinese-first.md`
- `docs/ai/handoffs/active/stage-09-i18n-chinese-first.md`
- `docs/ai/index.md`
- `docs/ai/working-context.md`
- `docs/ai/plan.md`
- `docs/ai/standards/mcp-browser-verification-matrix.md`
- `src-tauri/src/settings.rs`
- `src-tauri/src/storage.rs`
- `src-tauri/src/adapters.rs`
- `src-tauri/src/ai_explain.rs`
- `src/lib/types/ipc.ts`
- `src/lib/api/commands.ts`
- `src/lib/stores/settings.svelte.ts`
- `src/lib/i18n/messages.ts`
- `src/lib/i18n/i18n.svelte.ts`
- `src/lib/i18n/labels.ts`
- `src/lib/stores/sources.svelte.ts`
- `src/lib/components/AppShell.svelte`
- `src/lib/components/SidebarNav.svelte`
- `src/lib/components/StatusBadge.svelte`
- `src/lib/components/SettingsPanel.svelte`
- `src/lib/components/DashboardPanel.svelte`
- `src/lib/components/ActivityDrawer.svelte`
- `src/lib/components/EmptyState.svelte`
- `src/lib/components/SourcesPanel.svelte`
- `src/lib/components/FavoritesPanel.svelte`
- `src/lib/components/HealthPanel.svelte`

## 关键实现决策

- 默认 locale 为 `zh-CN`，`en-US` 只作为 fallback。
- Locale 属于 Rust-owned settings，不放在 localStorage 作为唯一真相。
- 首阶段不翻译外部 metadata、README、`SKILL.md`、provider output、用户输入、路径、命令名或 stable error code。
- 首阶段不引入机器翻译、AI 翻译、远端词库或动态语言包。
- 后端 safe message 首阶段保留英文 fallback，前端优先按 code/status/event type 或 exact known message 做中文展示。
- Discover/Favorites/Health 主路径已完成 catalog/helper 迁移；未知 backend/event 值和外部 catalog metadata 仍按原值展示。

## 行为护栏摘要

- Assumptions：当前 STAGE-08 search/ranking dirty changes 是既有项目进展，i18n 不回滚它们。
- Scope Boundary：不做 backend message-key contract、不做完整多语言平台、不做外部内容翻译。
- Success Criteria：默认 `zh-CN`、Settings 可保存 locale、核心 UI 中文化、checks 和 1280px/390px smoke 通过。
- Verification：Rust settings tests、full cargo tests、`pnpm check`、`pnpm build`、1280px Chrome click smoke、1280px/390px 中文 UI smoke、Settings `en-US` fallback CDP smoke、governance checks 和 `pnpm release:smoke` 已通过。

## 已验证有效的路线

- Rust enum + DB text value `zh-CN` / `en-US` 可以保持 typed IPC 和 storage validation 简单。
- Rust `AppLocale` 的 serde wire value 必须显式 rename 为 `zh-CN` / `en-US`；`rename_all = "camelCase"` 会输出 `zhCn/enUs` 并破坏前端 locale contract。
- `src/lib/i18n/messages.ts` + `i18n.svelte.ts` 能在不新增依赖的情况下支持默认中文和 fallback。
- `formatMessage(key, values)` 可支持少量动态产品文案模板，不需要引入 ICU/复数规则依赖。
- AppShell 启动加载 settings 可以让已保存 locale 在首屏后自动生效；启动加载必须放在 `onMount`，避免 `$effect` 对状态变化重新触发加载。
- Mechanical `locale: None` 补齐旧 settings test helpers 可保持既有测试语义。

## 已验证无效的路线

- 不应把 i18n 作为纯 UI 字符串替换而不绑定 REQ/WS。
- 不应使用外部翻译服务或 AI provider 参与默认产品文案。

## 尚未尝试但建议的路线

- 若继续推进 i18n，建议先设计 backend `messageKey/messageArgs` wire contract，再迁移剩余 backend safe message。
- 若扩展更多 locale，建议拆分 message catalog 文件并增加 key coverage 检查，不直接在组件里新增 fallback 文案。

## 已验证有效的路线补充

- 大面板迁移时先补 catalog/helper，再替换组件硬编码文案，可以保持 `MessageKey` 类型约束和中英 fallback 同步。
- 对 backend 已知固定说明先做前端 mapping，比在本阶段改 wire contract 风险更低；未知值原样显示。

## 当前未完成项

- 完整 backend `messageKey/messageArgs` wire contract。
- 完整英文产品体验润色、更多 locale 和动态语言包。
- 真机 Tauri window 下的人工视觉复核；当前自动 smoke 基于 static build + headless Chrome/CDP。

## 已知风险与注意事项

- 中文文案可能导致按钮、侧栏、抽屉和卡片宽度问题。
- 现有 Activity 历史可能保留英文 safe message；首阶段只做展示层 label mapping。

## 下一位 Agent 的第一步动作

- 先决定是否进入 backend `messageKey/messageArgs` contract 或更多 locale 扩展；不要继续把外部 catalog metadata、README、`SKILL.md`、provider output、用户输入、路径、命令名或 stable error code 纳入翻译。

## Next Best Work Review

- Best next work：若继续 i18n，做 backend `messageKey/messageArgs` contract 设计；否则转入下一条 post-MVP 产品线。
- Not recommended：继续扩大前端 mapping 覆盖未知外部 metadata，或把外部 README / `SKILL.md` 内容翻译成产品文案。
- Stop condition：STAGE-09 本阶段 scope 已完成，除非用户要求更多 locale 或 backend contract，不应继续拉长此阶段。

## 建议同步更新

- 已同步 `status`、`handoff`、`changelog`、`working-context`、`index`、requirements traceability 和 verification matrix；后续只在新增 backend contract / locale scope 时继续更新。
