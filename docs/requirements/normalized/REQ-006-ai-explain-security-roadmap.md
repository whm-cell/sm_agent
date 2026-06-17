# REQ-006 AI Explain, Security, and Roadmap Closure

更新时间：2026-06-17
需求编号：REQ-006
来源文档：REQDOC-001
需求标题：AI 解释、安全边界和路线图收口
状态：已完成

## 背景

PRD 要求完成 MVP 中最容易产生安全边界问题的能力：AI 解释、风险提示、隐私控制、最终验收和后续版本规划。

## 目标

- 用户可对搜索结果或详情项生成结构化 AI 解释。
- AI 解释只基于元数据和摘要，不执行工具。
- 建立脱敏、prompt-injection 防护和风险扫描。
- 在 Discover、Detail、Dashboard 中展示风险级别和风险摘要。
- 根据 MVP 总体验收标准收口，并记录后续路线图。

## 范围

### 包含

- AI Provider 配置和开关；当前已完成 rdiag-style Z.ai provider profile + key source bridge。
- `ai_explain(item_id, options, on_event)` 和 `ai_explanation_get(item_id)`。
- AI 输入材料组装器；当前已完成 provider-free `ai_explain_material(item_id)` 首切片。
- 脱敏和 prompt-injection 防护模板。
- 解释过程写入 Activity，结果保存到 Explanation 表。
- Detail Panel 展示最近一次解释。
- 基础风险扫描器。
- MVP 总体验收检查。

### 不包含

- 一键安装所有 MCP 客户端。
- 自动修改 Claude / Cursor / Codex 配置。
- 团队云同步或账号系统。
- 自动执行 MCP tools。
- 自动运行 skill scripts。
- 应用商店式评论系统、付费市场、SwiftUI 原生版本。

## 验收条件

- 用户点击 AI 解释后，生成固定结构的工具评估报告。
- 解释过程显示在 Activity。
- 解释不泄露本地 token/env。
- 解释失败时显示可理解错误。
- Discover、Detail、Dashboard 展示风险级别和风险摘要。
- MVP 总体验收项有明确通过/未通过记录。

## 依赖与前置条件

- 需要 WS-02 的 Explanation、Settings、ActivityJob 模型。
- 需要 WS-03 的 catalog metadata 和 source trust score。
- 需要 WS-05 的 health/version result。

## 风险与待澄清项

- 是否接入真实 AI Provider 需要用户明确配置；默认应可关闭。
- 外部 README / `SKILL.md` 中的注入文本必须作为不可信内容，不得进入系统指令层。
- 保存 AI provider key 只表示 key source configured，不表示授权真实 provider 调用。

## 当前实现进展

- 已完成 provider-free metadata material boundary：`ai_explain_material(item_id)` 只读取本地 catalog/settings/latest health/version rows，返回 redacted material、static prompt boundary、risk hints 和 redaction report。
- 已完成 material-only local explanation persistence：`ai_explain(item_id)` 在 `ai_explain_enabled=true` 时保存 provider-free structured explanation、写入 `explanations` / `activity_jobs` / Activity safe log；`ai_explanation_get(item_id)` 读取最近解释。
- 已完成 rdiag-style AI provider key source bridge：`ai_provider_status`、`ai_provider_key_set`、`ai_provider_key_unset` 支持 Z.ai provider profiles、`ZAI_API_KEY` env-first、本地 `credentials.json` fallback、Settings key source UI 和 provider boundary materialOnly 状态；不返回 secret value，不触发真实 provider 调用。
- 已完成 MVP acceptance checklist 骨架：`docs/ai/status/mvp-acceptance-checklist.md` 覆盖 `REQ-001..006 / WS-01..06` 的通过、部分通过和待通过状态。
- 已完成 fake provider call gate：`ai_explain(item_id, allowProviderCall=true)` 要求 AI explain enabled、Network enabled 和 provider key configured，成功时可通过本地 fake adapter 保存 provider ref `fake-provider-local` 的 mapped explanation；不发送真实外部 HTTP，不保存 raw provider payload。
- 已完成真实 provider adapter skeleton：Tauri command 在显式 gate 满足时解析 key，调用 Z.ai/OpenAI-compatible chat-completions endpoint，返回 `network` side-effect，保存 provider ref `z-ai-openai-compatible:<profile>` 的 mapped safe report；fake transport fixtures 覆盖 request shape、response mapping、错误脱敏和 raw provider payload 不落库。
- 已完成 provider UX/offline gate polish：Discover detail 显示 provider gate readiness、disabled/missing key/network disabled 说明、key source token 和最后一次 side-effect；browser preview 明确使用 fake provider fallback。
- 已完成 live smoke harness：默认 ignored 的 Z.ai live smoke test 需要显式 `MCP_SKILLS_BROWSER_RUN_ZAI_LIVE_SMOKE=1`、本机 `ZAI_API_KEY` 和外网；新增 provider error fail-closed fixture，覆盖 provider 错误时 `explanations` 不落库且 key/raw body 不泄漏。2026-06-17 显式 live explain success smoke 通过，request 使用 JSON object mode、`thinking.type=disabled` 和 bounded token budget，safe mapper 支持 fixed fields、常见 alias 和嵌套 wrapper。
- 已完成 rate-limit/offline fail-closed validation：provider 429/auth/timeout/5xx/status error 使用脱敏 user-facing message，429 明确 rate-limit remediation；transport/offline failure 不写 `explanations`，不泄漏 key 或 raw provider body。
- 已完成最小风险展示：Discover detail 显示 safe preview 和最近 explanation，Dashboard 汇总 saved explanation risk counts。
- 已完成 MVP release-candidate smoke：`pnpm release:smoke` 通过，覆盖默认本地/offline-safe 产品验证、Tauri debug build smoke、治理检查和 secret scan；CDP browser responsive smoke 在 1280px 与 390px 视口通过。
- 已完成路线图收口：MVP 已交付能力和 post-MVP 暂停项记录在 `docs/ai/status/mvp-roadmap-closure.md`。

## 关联工作流

- WS-06：AI Explain, Security, and Roadmap Closure

## 关联阶段

- STAGE-05：AI Explain, Security, and Roadmap Closure
