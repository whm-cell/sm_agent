# Stage-05 AI Explain, Security, and Roadmap Closure Status

更新时间：2026-06-16
阶段：STAGE-05
状态：进行中（initial planning）

## 需求与工作流标识

- Requirement IDs：REQ-006
- Workstream IDs：WS-06

## 当前阶段目标

- 建立 metadata-only AI explanation material boundary、redaction 和 prompt-injection 防护。
- 后续实现 structured explanation、risk summary、Activity visibility 和 MVP acceptance closure。
- 保持默认关闭和本地优先：不在首切片调用真实 AI provider，不执行 MCP tools、skill scripts、package installs 或客户端配置写入。

## 当前完成度

- 已完成：STAGE-05 status/handoff 已建立，当前绑定 `REQ-006 / WS-06`。
- 进行中：AI explain security boundary foundation planning。
- 未开始：真实 provider 调用、解释持久化、风险摘要 UI、MVP 总体验收 checklist。

## 本阶段关键成果

- 待首个实现切片产生后补充。

## 风险与阻塞

- AI provider key 仍必须遵守 ADR-003 reference-only secret boundary；frontend 不得获取 secret value。
- 外部 README、registry metadata、`SKILL.md` 内容和 catalog metadata 都是 untrusted data，不能进入 system instruction。
- Provider raw response/error 不得直接进入 UI、Activity 或治理文档。

## 下一阶段重点

- 首切片：metadata-only explanation material assembler + redaction fixtures + prompt-boundary tests。

## 验收判断

- STAGE-05 尚未达到 REQ-006 验收条件。
- 首切片通过标准：不调用 provider 的情况下，能生成 redacted、bounded、structured explanation input material，并证明 token/env/home path 与 injection-like text 被安全处理。

## 关联文档

- [REQ-006 AI Explain, Security, and Roadmap Closure](../../requirements/normalized/REQ-006-ai-explain-security-roadmap.md)
- [WS-06 AI Explain, Security, and Roadmap Closure](../../requirements/workstreams/WS-06-ai-explain-security-roadmap.md)
- [MCP Browser Backend API Contract](../standards/mcp-browser-backend-api-contract.md)
- [MCP Browser Network Boundary](../security/mcp-browser-network-boundary.md)
- [STAGE-05 Handoff](../handoffs/active/stage-05-ai-explain-security-roadmap.md)
