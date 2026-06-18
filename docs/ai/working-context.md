# 当前工作上下文

更新时间：2026-06-18
当前阶段：STAGE-09
当前模式：Codex-first harness + Chinese-first i18n completed + review-required boundary gates

## 作用

本文件只保留下一次会话立即需要继承的当前真相；长期细节在 status、handoff、ADR、requirements 或 changelog。

## 同步元数据

- Current Stage: STAGE-09
- Active Status Source: docs/ai/status/stage-09-i18n-chinese-first.md
- Active Handoff Sources: docs/ai/handoffs/active/stage-09-i18n-chinese-first.md
- Requirement IDs: REQ-007
- Workstream IDs: WS-07
- Last Synced From: status,handoff,manual
- Last Synced At: 2026-06-18

## 当前主目标

- `REQ-001..006 / WS-01..06 / STAGE-00..05`、STAGE-06/07、STAGE-08 和 STAGE-09 核心 scope 均已收口；详细验收记录见对应 status/changelog。
- STAGE-09 当前绑定 `REQ-007 / WS-07`，交付目标是默认中文 `zh-CN`、Rust-owned locale persistence、核心 UI message catalog/helper 迁移和 `en-US` fallback。
- STAGE-09 已完成主要产品修复：首屏 loading 卡死修复、AppShell 固定治理区移除、Favorites 只展示已收藏记录、Discover 空搜索默认 listing limit 提高到 250。
- 2026-06-18 已吸收可复用 harness 机制：显式 branch/runtime/context budget、disabled prototype brief、mock/data activation gate、reuse/retirement gate、harness freeze policy 和 verification minimums；新增 gate 只报告审阅候选，不自动迁移 mock 数据、不删除旧路径、不升级为 blocking。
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
- 新增 mock/data activation 与 reuse/retirement gate 处于 `review-required`；未经真实样本、误报率和修复路径记录，不得接入 blocking hook 或 CI 强制失败。
- 后续普通产品 bug、UI/i18n 小修和搜索调参默认冻结 harness，只使用最小验证集；除非命中 [Harness Freeze Policy](./harness-freeze-policy.md) 的允许条件。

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
- Harness boundary gates 采用 no-write / review-required 设计：`check_mock_data_boundary.py`、`check_data_activation.py`、`check_reuse_retirement.py` 只输出候选和建议，退场、复用和真实 adapter 迁移必须由主 Agent 或 reviewer 基于项目上下文决定。

## 更新规则

- 阶段切换、主目标变化或 active handoff/status 更新时同步本文件。
- 过期细节进入 status、handoff、ADR、changelog 或 archive，不继续堆在默认恢复面里。
