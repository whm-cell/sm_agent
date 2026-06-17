# ADR-004 rdiag-style AI Provider Profiles And Local Credentials

更新时间：2026-06-17
编号：ADR-004
标题：采用 rdiag-style AI provider profiles and local credentials
状态：已采纳

## 背景

`MCP Skills Browser` 的 STAGE-05 已有 provider-free AI explanation material 和 material-only local explanation persistence。用户要求按本机 `rdiag` 的 Z.ai 接入方式继续实现 provider/key source 边界。

本机参考实现：

- `/Volumes/usd/codes/rdiag/crates/rdiag-ai/src/lib.rs`
- `/Volumes/usd/codes/rdiag/crates/rdiag-ai/src/credentials.rs`
- `/Volumes/usd/codes/rdiag/docs/ai/adr/ADR-001-ai-provider-profiles-and-key-sources.md`

## 决策

- STAGE-05 采纳 `provider profile + key source + OpenAI-compatible chat-completions` 抽象。
- 内置 Z.ai profile：
  - 默认 profile：`z-ai-coding-glm-4.7`，endpoint `https://api.z.ai/api/coding/paas/v4/chat/completions`，model `glm-4.7`，key source `ZAI_API_KEY` 或本地 credentials fallback。
  - 通用 profile：`z-ai-glm-4.7-flashx`，endpoint `https://api.z.ai/api/paas/v4/chat/completions`，model `glm-4.7-flashx`，key source `ZAI_API_KEY` 或本地 credentials fallback。
- Key resolution 采用 env-first：非空 `ZAI_API_KEY` 优先；否则读取本地 credentials JSON。
- 本地 credentials 默认写入 Tauri app data dir 下的 `credentials.json`；可通过 `MCP_SKILLS_BROWSER_AI_CREDENTIALS_PATH` 覆盖。
- Unix 上 credentials 目录尽量设置为 `0700`，文件设置为 `0600`。
- Settings / DTO / Activity 只返回 configured/missing、profile id、source token 和文件名；不得返回 API key value 或完整 private path。
- 保存或移除 key 不触发真实 provider 网络调用；真实 provider 调用必须通过后续显式 `allowProviderCall` gate。

## 备选方案

- 继续坚持 keyring-only：未采用为当前切片唯一方案。原因是用户明确要求按 `rdiag` 的配置文件方案实现，且当前目标是建立 Z.ai key source bridge。
- 把 API key 写入 SQLite/settings：不采用。SQLite 只保存产品状态，不作为 secret vault。
- 在前端长期保存 key：不采用。前端只持有一次性输入 draft，后端保存后不返回 key。
- 保存 key 后直接接真实 provider call：不采用。保存 key 后仍需用户另行触发显式 provider gate。

## 决策理由

- `rdiag` 已在本机项目中验证 Z.ai Coding Plan key 需要匹配 coding endpoint 与 `glm-4.7` model，直接复用该 profile 可减少资源包不匹配风险。
- Provider profile 抽象让真实外部 provider adapter 可以复用同一 registry，而不是在 AI explain 业务代码里硬编码厂商 URL。
- Env-first 保持本地开发和一次性 shell session 兼容；local credentials fallback 解决桌面应用不便长期依赖 shell env 的问题。
- DTO 只返回 source token 和 configured/missing 状态，能满足 Settings UI 可见性，同时避免 key value、Authorization material 或完整 private path 泄漏。
- 保存 key 不触发 provider 调用，维持 STAGE-05 当前“配置与显式调用分离”的安全边界。

## 影响

- ADR-003 的 reference-only/keyring 默认策略仍适用于 GitHub token、MCP auth token 和未来 secret；本 ADR 对 AI provider key 增加 rdiag-style local credentials fallback 的受控例外。
- `settings_get` 会合并 provider key source configured 状态，但不返回 secret value。
- `ai_provider_status`、`ai_provider_key_set`、`ai_provider_key_unset` 是 STAGE-05 新增 typed command。
- `ai_explain_material` 的 provider boundary 现在由 settings + provider key source status 共同决定。
- `ai_explain(... allowProviderCall=true)` 满足 AI enabled、Network enabled 和 key configured 后可进入真实 provider adapter；live/offline smoke 仍由 STAGE-05 后续收口验证。

## 验证

- Rust provider profile fixture 应覆盖 Z.ai endpoint/model/profile id。
- Rust credentials fixture 应覆盖 missing/file roundtrip、status 不泄漏 key value 和 Unix 权限。
- AI material fixture 应覆盖 key configured 时仍为 `materialOnly`，不触发 provider call。
- Provider adapter fixtures 应覆盖 OpenAI-compatible request shape、response mapping、错误脱敏和 raw payload 不落库。
- Frontend typecheck/build 应覆盖 Settings provider key source UI 和 browser preview fallback。

## 关联文档

- [ADR-003 Reference-Only Secret Storage Boundary](./ADR-003-reference-only-secret-storage-boundary.md)
- [MCP Browser Backend API Contract](../standards/mcp-browser-backend-api-contract.md)
- [MCP Browser Network Boundary](../security/mcp-browser-network-boundary.md)
- [REQ-006 AI Explain, Security, and Roadmap Closure](../../requirements/normalized/REQ-006-ai-explain-security-roadmap.md)
