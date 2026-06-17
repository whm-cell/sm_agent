# 当前工作上下文

更新时间：2026-06-17
当前阶段：STAGE-09
当前模式：Codex-first harness + Chinese-first i18n completed

## 作用

本文件只保留下一次会话立即需要继承的当前真相；长期细节在 status、handoff、ADR、requirements 或 changelog。

## 同步元数据

- Current Stage: STAGE-09
- Active Status Source: docs/ai/status/stage-09-i18n-chinese-first.md
- Active Handoff Sources: docs/ai/handoffs/active/stage-09-i18n-chinese-first.md
- Requirement IDs: REQ-007
- Workstream IDs: WS-07
- Last Synced From: status,handoff,manual
- Last Synced At: 2026-06-17

## 当前主目标

- `REQ-001..006 / WS-01..06 / STAGE-00..05` 已完成；MVP 已按 acceptance checklist、`pnpm release:smoke`、CDP browser responsive smoke 和 roadmap closure 收口。
- STAGE-06 已生成 clean local beta artifact，产物位于 ignored `dist/beta/`；STAGE-07 已完成 signing/notarization readiness 检查与 manifest 签名状态表达。
- 真实 Developer ID signing/notarization 仍阻塞于本机缺 Developer ID Application certificate 和 notary profile；这不是当前 STAGE-08 的默认工作线。
- 用户已选择把 post-MVP 重点转向搜索质量；当前 STAGE-08 绑定为 `未绑定`，不伪造新的 REQ/WS。
- STAGE-08 已完成，把 `catalog_search` 从基础过滤升级成 Skill-aware search/ranking，覆盖核心路径：聚合搜索 Agent Skills/MCP servers -> 查看详情 -> 收藏 -> AI 解释。
- 当前后端已有 local `SKILL.md` sync、custom JSON / Official Registry / GitHub Repository source sync、cached `catalog_search/catalog_get`；Discover UI 已有搜索、详情、收藏和 AI explain material/explanation 桥接。
- 当前 `catalog_search` 已有 deterministic scorer、`searchRank` DTO、Discover rank feedback UI 和固定 search quality fixtures；local `SKILL.md`、custom JSON 与 Open Skills source 已提供 bounded keywords/domains/tools/search material；同步后空搜索默认 listing limit 已从 50 提高到 250，避免 142 条本地 skill 被误显示为 50 条。
- Open Skills ecosystem / `skills.sh` 类开源 skill 来源已作为显式启用的 `openSkillsCatalog` network source 接入；不得作为默认 CLI/install 执行器。
- 用户已要求把 i18n 接入规范和顺序纳入 harness 后开始落地；STAGE-09 已绑定 `REQ-007 / WS-07`。
- STAGE-09 目标是默认中文 `zh-CN`、Rust-owned settings locale persistence、frontend message catalog 和核心 UI 文案迁移。
- STAGE-09 已完成本阶段核心 scope：`REQDOC-003 / REQ-007 / WS-07` 已建立；settings locale enum/DTO/SQLite v2 migration/browser preview/store 已实现；AppShell、SidebarNav、StatusBadge、SettingsPanel、DashboardPanel、ActivityDrawer、EmptyState、SourcesPanel、FavoritesPanel、HealthPanel 已迁移到 message catalog/helper；dashboard/job/activity/error 已有前端 mapping；第二层覆盖已包含 storage safe message、raw enum、AI material label 和动态 job 文案；首屏持续 loading / 按钮无法点击问题已通过 mount-time 初始化和 `zh-CN` / `en-US` locale wire fix 修复；AppShell 全局 stage summary / security boundary 固定区已移除，页面首屏直接进入业务内容；Favorites 页只展示 `favorites_list` 已收藏记录，不再展示全量 catalog 候选。
- STAGE-09 验证已覆盖 `pnpm check`、`pnpm build`、full Rust tests、governance checks、1280px/390px 中文 UI smoke、Settings `en-US` fallback CDP smoke 和第二层 i18n smoke；完整 backend `messageKey/messageArgs` contract、多 locale 和动态语言包留作后续扩展。
- 默认产品路径仍不发送真实外部 AI provider HTTP 请求；只有显式 `allowProviderCall=true` 且 Network/key gate 满足时才进入 provider path。
- 仍不执行 MCP tools、skill scripts、package installs、shell command 或客户端配置写入。

## 当前活跃队列

1. 若继续 i18n，先评估 backend `messageKey/messageArgs` wire contract 或更多 locale 扩展，不要继续扩大本阶段 scope。
2. 若转入下一条 post-MVP 工作线，保持默认不执行 MCP tools、skill scripts、package installs、shell command、客户端配置写入或默认 provider call。
3. 真机 Tauri window 视觉复核仍可作为发布前人工检查，但当前自动 smoke 已覆盖 1280px/390px static build。

## 当前风险与阻塞

- 保存 key 只代表 key source configured，不代表授权真实 provider call；默认 release smoke 不触发 live provider。
- External README、registry metadata、`SKILL.md` 和 catalog metadata 都是 untrusted data，不能进入 system instruction。
- DTO、Activity、governance 文档不得保存 API key value、Authorization material、provider raw payload 或完整 private path。
- 当前 clean beta artifact 仍是 unsigned/debug/local-only；公开测试前必须先处理 Developer ID signing、notarization、版本策略和 install smoke。
- `find-skills` 可作为搜索质量参考，但当前产品不得默认执行 `npx skills find`、`skills add`、安装命令或任何外部 skill 脚本。
- Open Skills source 只能在用户显式启用 network source 或导入 snapshot 后进入 catalog；外部 API/站点不可成为默认搜索硬依赖。
- AI provider 不参与默认 ranking；搜索排序必须本地、可解释、可测试。
- 未信任的 `SKILL.md`、README、registry metadata 和 custom JSON 字段只能作为数据和检索材料，不能作为 agent/system instruction。
- i18n 首阶段不得翻译外部 metadata、README、`SKILL.md` 原文、provider output、用户输入、路径、命令名或 stable error code。
- `en-US` 是 fallback，不代表 STAGE-09 交付完整英文产品体验。

## 下一次会话先读

1. [AI 文档入口索引](./index.md)
2. [Stage-09 Status](./status/stage-09-i18n-chinese-first.md)
3. [Stage-09 Handoff](./handoffs/active/stage-09-i18n-chinese-first.md)
4. [MVP Acceptance Checklist](./status/mvp-acceptance-checklist.md)
5. [MVP Roadmap Closure](./status/mvp-roadmap-closure.md)

## 最近已固化的决策

- 项目采用 `AGENTS.md + docs/ai + docs/requirements + Codex hooks + scripts/check_*` 的 Codex-first harness；`.codex/runtime/*` 只作本地恢复原料。
- SQLite 由 Rust backend 管理；AI provider key 采用 ADR-004 env-first + app data `credentials.json` fallback，frontend 只看 configured/missing/source token。
- `ai_explain_material(item_id)` 是 read-only material preview；`ai_explain(item_id, allowProviderCall?)` 是 localWrite explanation command，provider path 必须显式 gated。
- Provider request 使用 JSON object mode、`thinking.type=disabled` 和 bounded token budget；provider errors/transport failure 都 fail closed，不保存 raw provider payload。
- MVP acceptance checklist 已通过；post-MVP 项保留在 [MVP Roadmap Closure](./status/mvp-roadmap-closure.md)。

## 更新规则

- 阶段切换、主目标变化或 active handoff/status 更新时同步本文件。
- 过期细节进入 status、handoff、ADR、changelog 或 archive，不继续堆在默认恢复面里。
