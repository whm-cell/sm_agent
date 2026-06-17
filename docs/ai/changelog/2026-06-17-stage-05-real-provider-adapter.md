# Stage-05 Real Provider Adapter Changelog

日期：2026-06-17
阶段：STAGE-05
Requirement IDs：REQ-006
Workstream IDs：WS-06

## 新增功能

- 新增 Z.ai/OpenAI-compatible chat-completions adapter skeleton。
- `allowProviderCall=true` 在 Tauri command 中满足 AI explain enabled、Network enabled 和 provider key configured 后，解析 key 并注入真实 provider transport。
- 真实 provider path 返回 `network` side-effect，保存 provider ref `z-ai-openai-compatible:<profile>`。
- Provider response 只映射到 fixed `AiExplanationReport` schema；raw provider payload 不保存。

## 行为变化

- 默认 “Generate local explanation” 仍为 material-only local write。
- Browser preview 仍使用 fake provider fallback，不发真实外网。
- Provider HTTP status、invalid JSON 和 missing content 都映射为 safe `NETWORK_ERROR`，不暴露 raw body 或 API key。

## 修复问题

- 补齐 fake provider gate 之后的真实 adapter skeleton，避免下一步直接把 raw provider response 接入 UI/Activity。
- 将真实 provider command response side-effect 从 local write 边界提升为 `network` 边界。

## 未改变

- 不执行 MCP tools、skill scripts、package installs、shell command 或客户端配置写入。
- 真实 provider live/offline smoke、rate-limit UX 和 release smoke 尚未完成。

## 破坏性变更

- 无。

## 验证范围

- `cargo test --manifest-path src-tauri/Cargo.toml ai_provider::tests`：覆盖 OpenAI-compatible request shape、response content extraction、HTTP status error mapping、raw body/key 不泄漏。
- `cargo test --manifest-path src-tauri/Cargo.toml ai_explain::tests`：覆盖真实 adapter fake transport 注入、provider ref 保存、prompt material 传入、raw provider payload 不落库。

## 关联文档

- [Stage-05 Status](../status/stage-05-ai-explain-security-roadmap.md)
- [MVP Acceptance Checklist](../status/mvp-acceptance-checklist.md)
- [MCP Browser Backend API Contract](../standards/mcp-browser-backend-api-contract.md)
- [REQ-006 AI Explain, Security, and Roadmap Closure](../../requirements/normalized/REQ-006-ai-explain-security-roadmap.md)
