# Stage-05 AI Explain, Security, and Roadmap Closure Handoff

更新时间：2026-06-16
阶段：STAGE-05
任务：ai-explain-security-boundary-foundation
状态：进行中

## 需求与工作流标识

- Requirement IDs：REQ-006
- Workstream IDs：WS-06

## 本任务目标

- 从 STAGE-04 的 health/version/job/history 成果进入 AI explain 安全底座。
- 先建立 metadata-only material assembler、redaction fixtures 和 prompt-boundary tests。
- 不在首切片调用真实 AI provider，不读取 secret value，不执行 MCP tools 或 skill scripts。

## 已完成内容

- STAGE-04 已完成并收口，`REQ-005 / WS-05` 可作为 health/version 和 Activity 依赖。
- STAGE-05 status/handoff 已建立，当前绑定 `REQ-006 / WS-06`。

## 修改文件

- 尚未开始实现切片。

## 关键实现决策

- 首切片应优先实现 provider-free boundary：只组装 redacted、bounded、metadata-based explanation material。
- AI provider key 只能通过 reference-only secret boundary 表达配置状态，frontend 不获取 secret value。
- Catalog metadata、source evidence、README/SKILL-like 文本必须作为 data，不得升级为 system instruction。

## 行为护栏摘要

- Assumptions：STAGE-05 可复用 STAGE-02 catalog metadata、STAGE-03 detail insights 和 STAGE-04 health/version history。
- Scope Boundary：首切片不调用 provider、不做 streaming provider integration、不执行 MCP/tool/script/package/shell、不写客户端配置。
- Success Criteria：Rust fixtures 证明 redaction/prompt boundary；frontend 能展示 disabled/unavailable 或 safe preview 状态。
- Verification：至少运行 targeted Rust tests、`pnpm check`、`pnpm build`、governance checks 和 `git diff --check`。

## 已验证有效的路线

- 复用 Rust backend-owned typed command + Svelte store + browser preview fallback 分层。
- 复用已有 redaction fixtures 和 safe Activity logging boundary。

## 已验证无效的路线

- 不应把真实 AI provider 调用、provider raw response 或 provider raw error 混入首切片。
- 不应把 untrusted source text 当作 agent/system instruction。

## 尚未尝试但建议的路线

- 新增 `ai_explain_material(item_id)` 或等价 read-only command，先返回 redacted input material 与 risk hints。
- 后续再决定是否加入 `ai_explain` streaming provider path。

## 当前未完成项

- AI explain material assembler。
- Redaction / prompt-boundary fixtures。
- Detail/Dashboard risk placeholder。
- MVP acceptance checklist。

## 已知风险与注意事项

- REQ-006 依赖 WS-02 Settings/Activity、WS-03 catalog metadata 和 WS-05 health/version result。
- Settings corrupt 时 AI explain 必须 fail closed。
- Network/offline/privacy controls 必须先于真实 provider 调用落地。

## 下一位 Agent 的第一步动作

实现 STAGE-05 首切片：metadata-only AI explanation material assembler，保持 provider-free、redacted、bounded。

## 建议同步更新

- 更新 `docs/ai/status/stage-05-ai-explain-security-roadmap.md`
- 更新 `docs/ai/index.md`
- 更新 `docs/requirements/traceability-matrix.md`
