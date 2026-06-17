# Stage-05 AI Explain, Security, and Roadmap Closure Status

更新时间：2026-06-17
阶段：STAGE-05
状态：进行中（首切片、第二切片与 provider key source 切片已完成）

## 需求与工作流标识

- Requirement IDs：REQ-006
- Workstream IDs：WS-06

## 当前阶段目标

- 建立 metadata-only AI explanation material boundary、redaction 和 prompt-injection 防护。
- 后续实现 MVP acceptance closure 和真实 provider call gate；structured material-only explanation、risk summary、Activity visibility 和 provider key source 已有最小闭环。
- 保持默认关闭和本地优先：当前不调用真实 AI provider，不执行 MCP tools、skill scripts、package installs 或客户端配置写入。

## 当前完成度

- 已完成：STAGE-05 status/handoff 已建立，当前绑定 `REQ-006 / WS-06`。
- 已完成：`ai_explain_material(item_id)` read-only command、metadata-only material assembler、redaction / prompt-boundary fixtures、Discover detail safe preview 和 Dashboard STAGE-05 boundary summary。
- 已完成：`ai_explain(item_id)` material-only local write command、`ai_explanation_get(item_id)` read-only command、`explanations` persistence、`aiExplain` Activity job detail、Discover saved explanation display 和 Dashboard saved explanation risk summary。
- 已完成：rdiag-style Z.ai provider profile registry、`ZAI_API_KEY` env-first、本地 `credentials.json` fallback、`ai_provider_status` / `ai_provider_key_set` / `ai_provider_key_unset` typed commands、Settings provider key source UI 和 provider boundary materialOnly 状态。
- 进行中：AI explain security boundary foundation 后续切片。
- 未开始：真实 provider 调用、MVP 总体验收 checklist。

## 本阶段关键成果

- `ai_explain_material` 返回 `REQ-006 / WS-06` typed state，side-effect class 为 `readOnly`。
- AI input material 分为 catalog item、cached metadata、latest local health result、latest local version result；metadata section 标记为 untrusted data。
- Provider boundary 只返回 disabled / missingSecret / materialOnly 状态，不读取或返回 secret value。
- Z.ai provider profile 默认采用 `z-ai-coding-glm-4.7` / `glm-4.7` / coding chat-completions endpoint，并保留 `z-ai-glm-4.7-flashx` 通用 profile。
- AI provider key source 采用 env-first + local credentials fallback；保存/清除 key 只写本地 credentials 和 safe Activity，不触发 provider 调用。
- Prompt boundary 使用静态 system instruction；untrusted metadata 不进入 system instruction。
- Rust fixtures 覆盖 token/env-like value、home path 和 injection-like metadata 的 redaction/prompt-boundary 行为。
- `ai_explain_enabled=false` 对写入型 `ai_explain` fail closed；`ai_explain_material` 仍可 read-only 预览。
- `ai_explain` 在 `ai_explain_enabled=true` 且无 provider key 时生成 provider-free material-only structured explanation，不调用 provider，并写入 `explanations`、`activity_jobs` 和 Activity safe log。
- Activity detail 识别 `aiExplain` job 并返回 `REQ-006 / WS-06`；Dashboard 汇总已保存 explanation 的 low/medium/high/unknown risk counts。

## 风险与阻塞

- AI provider key 受 ADR-004 约束：frontend 不得获取 secret value；DTO 只返回 configured/missing/source token 和文件名，不返回完整 private path。
- 外部 README、registry metadata、`SKILL.md` 内容和 catalog metadata 都是 untrusted data，不能进入 system instruction。
- Provider raw response/error 不得直接进入 UI、Activity 或治理文档。

## 下一阶段重点

- 下一切片：MVP acceptance checklist 骨架、真实 provider call gate 设计、provider disabled/missingSecret/materialOnly UX polish；真实 provider 调用仍需单独 gate。

## 验收判断

- STAGE-05 尚未达到完整 REQ-006 验收条件。
- 首切片已通过：不调用 provider 的情况下，能生成 redacted、bounded、structured explanation input material，并证明 token/env/home path 与 injection-like text 被安全处理。
- 已部分通过：material-only local structured explanation persistence、Activity 过程展示、Discover/Detail/Dashboard 风险级别与风险摘要、rdiag-style provider profile/key source status 与 Settings UI。
- 待通过：真实 provider 解释路径、MVP 总体验收 checklist 和路线图收口。

## 关联文档

- [REQ-006 AI Explain, Security, and Roadmap Closure](../../requirements/normalized/REQ-006-ai-explain-security-roadmap.md)
- [WS-06 AI Explain, Security, and Roadmap Closure](../../requirements/workstreams/WS-06-ai-explain-security-roadmap.md)
- [MCP Browser Backend API Contract](../standards/mcp-browser-backend-api-contract.md)
- [MCP Browser Network Boundary](../security/mcp-browser-network-boundary.md)
- [ADR-004 rdiag-style AI Provider Profiles And Local Credentials](../adr/ADR-004-rdiag-style-ai-provider-profiles-and-local-credentials.md)
- [STAGE-05 Handoff](../handoffs/active/stage-05-ai-explain-security-roadmap.md)
