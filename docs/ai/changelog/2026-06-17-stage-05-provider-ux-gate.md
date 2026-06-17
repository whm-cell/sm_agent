# Stage-05 Provider UX Gate Changelog

日期：2026-06-17
阶段：STAGE-05
Requirement IDs：REQ-006
Workstream IDs：WS-06

## 新增功能

- Discover detail AI Material 区域新增 provider gate status panel。
- Gate panel 显示 AI/Network/key readiness、safe key source token、material provider state 和最后一次 command side-effect。
- Provider button 在 Tauri 下表达为真实 provider explanation，在 browser preview 下表达为 fake provider explanation。

## 行为变化

- Provider button 在 AI explain disabled、Network disabled 或 provider key missing 时禁用并显示原因。
- Browser preview 明确使用 fake provider fallback，不发送外部请求。
- 最后一次 explanation 的 side-effect 会显示为 `localWrite`、`network` 或 `none`，便于 smoke 时判断路径。

## 修复问题

- 修正真实 adapter skeleton 落地后 UI 仍写成 fake provider 的误导。
- 修正 browser preview provider boundary 仍写“只构造 local material”的过期文案。

## 未改变

- 不自动执行 live provider smoke。
- 不执行 MCP tools、skill scripts、package installs、shell command 或客户端配置写入。
- 不返回或显示 API key value。

## 破坏性变更

- 无。

## 验证范围

- `pnpm check`：覆盖 Settings/provider status store、Sources provider gate UI、side-effect field 和 browser preview fallback。
- `cargo test --manifest-path src-tauri/Cargo.toml ai_explain::tests`
- `cargo test --manifest-path src-tauri/Cargo.toml ai_provider::tests`

## 关联文档

- [Stage-05 Status](../status/stage-05-ai-explain-security-roadmap.md)
- [MVP Acceptance Checklist](../status/mvp-acceptance-checklist.md)
- [REQ-006 AI Explain, Security, and Roadmap Closure](../../requirements/normalized/REQ-006-ai-explain-security-roadmap.md)
