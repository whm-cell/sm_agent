# Stage-05 AI Provider Key Source Changelog

日期：2026-06-17
阶段：STAGE-05
Requirement IDs：REQ-006
Workstream IDs：WS-06

## 新增功能

- 按本机 `rdiag` 方案新增 Z.ai provider profile registry。
- 默认 profile：`z-ai-coding-glm-4.7`，coding chat-completions endpoint，model `glm-4.7`。
- 通用 profile：`z-ai-glm-4.7-flashx`，general chat-completions endpoint，model `glm-4.7-flashx`。
- 新增 `ai_provider_status`、`ai_provider_key_set`、`ai_provider_key_unset` typed commands。
- Key source 采用 `ZAI_API_KEY` env-first，本地 `credentials.json` fallback；Unix 上尽量设置目录 `0700`、文件 `0600`。
- Settings UI 新增 AI Provider key source 状态、一次性 key 输入、保存和清除入口。

## 行为变化

- `settings_get` 会合并 AI provider key source configured 状态。
- `ai_explain_material` 的 provider boundary 会根据 Settings 和 key source 返回 disabled / missingSecret / materialOnly。
- 保存或清除 key 只写本地 credentials 和 safe Activity；不触发真实 provider 调用。
- DTO 和 Activity 不返回 API key value、Authorization material 或完整 private path。

## 修复问题

- 修正 STAGE-05 provider boundary 只能显示硬编码 missing/disabled 的限制；现在可反映本地 key source configured 状态。
- 修正 Settings secret status 无法反映 AI provider key source 的问题。

## 未改变

- `ai_explain` 仍生成 material-only local structured explanation。
- 真实 AI provider 调用、provider raw response mapping、rate-limit 和 streaming gate 仍未实现。
- 不执行 MCP tools、skill scripts、package installs、shell command 或客户端配置写入。

## 破坏性变更

- 无。

## 验证范围

- `ai_provider::tests`：Z.ai profile、credentials roundtrip、key 不泄漏、Unix permissions。
- `ai_explain::tests`：key configured 时 provider boundary 为 materialOnly。
- `pnpm check` / `pnpm build`：Settings provider key source UI 和 frontend DTO。

## 关联文档

- [ADR-004 rdiag-style AI Provider Profiles And Local Credentials](../adr/ADR-004-rdiag-style-ai-provider-profiles-and-local-credentials.md)
- [Stage-05 Status](../status/stage-05-ai-explain-security-roadmap.md)
- [REQ-006 AI Explain, Security, and Roadmap Closure](../../requirements/normalized/REQ-006-ai-explain-security-roadmap.md)
