# MCP Browser Frontend System

更新时间：2026-06-16
状态：project planning standard
Requirement IDs：REQ-001, REQ-003, REQ-004
Workstream IDs：WS-01, WS-03, WS-04

## 作用

本标准定义 `MCP Skills Browser` 的前端 UI 和状态管理目标。它参考 `brew-browser` 的本地桌面工具体验：密集但可读、原生感、左侧导航、全局命令面板、详情抽屉和底部活动日志。

## UI 原则

- 第一屏是实际管理界面，不做营销式 landing page。
- 面向工程师和高级用户，布局应密集、稳定、可扫描。
- 页面不使用大 hero、装饰性渐变、浮动营销卡片或过度插画。
- 卡片只用于单个 summary item、列表 item、modal 或真实 framed tool，不做卡套卡。
- 所有操作必须清楚区分：查看、收藏、解释、测活、版本检测、安装/配置提示。
- MVP 中安装/配置入口只能提示或占位，不触发自动写配置。
- 不支持或未检查的能力必须明确显示 `Unsupported`、`Not checked`、`Manual only` 或 `Unknown`，不能伪装为 OK。

## 信息架构

固定主导航：

- Dashboard
- Discover
- Favorites
- Health & Versions
- Activity
- Settings

主要复用模式：

- Cmd+K command palette
- slide-over detail panel
- bottom activity drawer
- searchable/filterable data list
- source/status/risk chips
- stable empty/loading/error states

## Design Tokens

STAGE-00 可以只定义基础 tokens：

- color: background, surface, border, text, muted, accent, danger, warning, success
- spacing: 4/8/12/16/24/32
- radius: 4/6/8
- typography: system sans, monospace for command/path/code
- elevation: minimal shadow or border-first separation

STAGE-03 前必须有 light/dark theme 策略。

## Component Boundaries

核心组件：

- `AppShell`
- `SidebarNav`
- `CommandPalette`
- `ActivityDrawer`
- `DetailDrawer`
- `DataToolbar`
- `SearchInput`
- `FilterChips`
- `SortSelect`
- `StatusBadge`
- `RiskBadge`
- `SourceBadge`
- `CatalogResultRow`
- `FavoriteToggle`
- `EmptyState`
- `ErrorPanel`

组件不得直接调用不相关 backend command；业务调用通过 store/action 层封装。

## Frontend Security Habits

- 禁止使用 `{@html}`、`innerHTML` 或 `eval` 渲染外部 README、manifest、catalog、`SKILL.md` 或 provider output。
- 禁止第三方 analytics、tracking pixel、remote font 和不必要的 external script。
- Frontend 不直接 `fetch()` 外部 registry、GitHub、custom catalog 或 AI Provider。
- External link click 走 backend/opener allowlist，不直接打开 `file:`、`javascript:`、`data:` 或其它 scheme。
- UI 不展示 raw provider response、raw HTTP body、Authorization header、cookie、env value 或 token。
- Settings 页面只显示 secret 是否已配置，不显示 secret value。

## Svelte State

建议 store/action 边界：

- `catalog.svelte.ts`
- `sources.svelte.ts`
- `favorites.svelte.ts`
- `activity.svelte.ts`
- `settings.svelte.ts`
- `dashboard.svelte.ts`
- `ui.svelte.ts`
- `toast.svelte.ts`

Store 层负责：

- command invocation
- optimistic UI only when safe
- loading/error state
- cancellation token or job id tracking
- view filter state
- unsupported/manual-only state mapping
- stale/offline state mapping

## Accessibility And Keyboard

- 列表支持键盘上下选择。
- `Esc` 关闭 detail drawer、command palette 和 modal。
- 图标按钮需要可访问名称。
- chips、segmented controls、tabs 和 menu 有清晰 focus state。
- 文本不能溢出按钮、表格行或详情抽屉。

## Honest State Labels

UI 状态标签必须区分：

- `OK`：已检查且当前可用。
- `Degraded`：已检查但能力不完整。
- `Auth required`：缺凭据或权限。
- `Broken`：已检查且失败。
- `Unknown`：未检查或数据不足。
- `Unsupported`：当前版本不支持。
- `Manual only`：MVP 只提供说明，不自动执行。
- `Stale`：展示缓存数据，最近同步失败或离线。

Dashboard、Discover、Detail 和 Favorites 必须复用同一套状态语义。

## STAGE 绑定

- STAGE-00：AppShell、主导航、空状态、Activity drawer 占位、mock command UI。
- STAGE-02：Discover 可以承载 source sync/search 的基础控制面、adapter/indexing error display，以及复用 `catalog_get` / `favorites_*` 的轻量 detail/favorite bridge；完整备注/标签编辑、导入导出、Dashboard 串联和最终 ranking 留给 STAGE-03。
- STAGE-03：Dashboard、Discover、Detail、Favorites、Settings 和完整列表交互。

## 验收

- STAGE-00 可启动界面不出现营销页。
- STAGE-02 Discover 基础入口不直接 fetch 外部来源，sync/search 仍通过 store/action 和 typed backend command boundary。
- STAGE-03 搜索、筛选、详情、收藏和 Activity drawer 形成一个连续桌面管理流程。
- UI 中不出现会误导用户以为 MVP 可自动安装或写配置的按钮文案。

## 关联文档

- [REQDOC-002 brew-browser Reference Evidence](../../requirements/source/REQDOC-002-brew-browser-reference.md)
- [WS-04 Discover, Favorites, and Dashboard UI](../../requirements/workstreams/WS-04-discover-favorites-dashboard-ui.md)
