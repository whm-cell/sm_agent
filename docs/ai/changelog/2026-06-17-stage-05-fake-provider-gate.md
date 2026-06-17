# Stage-05 Fake Provider Gate Changelog

日期：2026-06-17
阶段：STAGE-05
Requirement IDs：REQ-006
Workstream IDs：WS-06

## 新增功能

- `ai_explain(item_id, allowProviderCall?)` 新增显式 provider call gate 参数，默认 false。
- Discover detail 新增 fake provider explanation 入口，用于验证 provider-shaped response mapping。
- Backend fake provider path 在 AI explain enabled、Network enabled 和 provider key configured 均满足时生成 mapped explanation。
- Fake provider 成功路径保存 provider ref `fake-provider-local`、provider mode `fakeProvider` 和 bounded Activity transcript。

## 行为变化

- 默认 “Generate local explanation” 仍走 material-only local explanation，不触发 provider gate。
- `allowProviderCall=true` 在 Network disabled 或 provider key missing 时 fail closed。
- Fake provider path 不发送 Z.ai HTTP 请求，不执行 MCP/tool/script/package/shell，不写客户端配置。
- Explanation snapshot 和 Activity 只保存 mapped safe summary；raw provider payload 不落库。

## 修复问题

- 补齐真实 provider adapter 前的最小 gate 验证面，避免只靠 key configured 就进入 provider-like path。
- 明确保存 provider key 不等于授权 provider call；provider-like path 需要用户显式动作。

## 未改变

- 真实外部 AI provider HTTP adapter 未纳入本 fake-provider gate 切片。
- Provider raw response/error mapping、rate-limit/offline fail-closed 和 live smoke 仍待后续切片。
- `ai_explain_material(item_id)` 仍是 read-only material preview。

## 破坏性变更

- 无。

## 验证范围

- `cargo test --manifest-path src-tauri/Cargo.toml ai_explain::tests`：覆盖 explicit `allowProviderCall`、Network gate、key gate、fake-provider mapped report、Activity transcript、redaction 和 raw provider payload 不落库。
- `pnpm check`：覆盖 `AiExplainRequest.allowProviderCall` DTO、store/API/browser-preview fallback 和 Discover fake provider explanation 入口。

## 关联文档

- [Stage-05 Status](../status/stage-05-ai-explain-security-roadmap.md)
- [MVP Acceptance Checklist](../status/mvp-acceptance-checklist.md)
- [MCP Browser Backend API Contract](../standards/mcp-browser-backend-api-contract.md)
- [REQ-006 AI Explain, Security, and Roadmap Closure](../../requirements/normalized/REQ-006-ai-explain-security-roadmap.md)
