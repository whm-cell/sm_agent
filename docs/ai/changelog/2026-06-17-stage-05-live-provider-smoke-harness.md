# Stage-05 Live Provider Smoke Harness Changelog

日期：2026-06-17
阶段：STAGE-05
Requirement IDs：REQ-006
Workstream IDs：WS-06

## 新增功能

- 新增 provider error fail-closed fixture：真实 provider adapter 返回错误时，`ai_explain` 不写 `explanations`，错误不包含 key 或 raw provider body。
- 新增 provider status/offline fail-closed fixtures：429/auth/timeout/5xx/transport failure 都返回脱敏 user-facing error，transport/offline failure 不写 explanation。
- 新增默认 ignored 的 Z.ai live smoke test：只有显式设置 `MCP_SKILLS_BROWSER_RUN_ZAI_LIVE_SMOKE=1`、本机 `ZAI_API_KEY` 存在且外网可用时才触发真实 provider POST。
- 新增 sm_agent reqwest 短 JSON live probe，用于区分 provider/profile/transport 基础连通问题与完整 explain prompt/schema 问题。
- Provider request 改为 OpenAI-compatible JSON object mode、`thinking.type=disabled` 和 `max_tokens=512`。
- Safe mapper 支持 fixed fields、常见 alias 和嵌套 `report/result/data/evaluation` wrapper。

## 行为变化

- Live smoke harness 默认不运行，不影响本地 CI 和默认产品路径。
- 保留 rdiag-style 默认 Z.ai Coding profile，不把 key value 写入 repo、docs、Activity、test output 或命令参数。
- Provider HTTP error 现在按状态码映射为安全错误文案：401/403 指向 credentials/access policy，429 指向 rate limit，408/504 指向 timeout，5xx 指向 provider unavailable。
- 2026-06-17 显式 live run 先复现完整 explain timeout，再通过 rdiag 短 probe、sm_agent 短 JSON probe 和最终完整 live explain success smoke 确认修复。

## 修复问题

- 补齐 provider HTTP error 进入 `ai_explain` 后的 no-save 覆盖，避免只验证 adapter error redaction 而漏掉 explanation 落库边界。
- 补齐 provider rate-limit/offline runtime validation，避免外部 provider 不可用时保存半成品 explanation 或泄漏 raw provider body。
- 补齐可复跑 live smoke 入口，避免后续 agent 只能手工点击 UI 验证 provider path。
- 修正完整 explain prompt 在 Z.ai Coding profile 上触发长耗时的问题：使用 JSON object mode、禁用 thinking 并收敛 token budget。
- 修正 provider JSON mode 不等于 schema enforcement 的风险：mapper 现在接受安全同义字段和嵌套 wrapper，但仍不保存 raw provider body。

## 未改变

- 不执行 MCP tools、skill scripts、package installs、shell command 或客户端配置写入。
- 不把 live provider smoke 放进默认测试。
- 不切换默认 Z.ai Coding profile。

## 破坏性变更

- 无。

## 验证范围

- `cargo test --manifest-path src-tauri/Cargo.toml ai_explain::tests::ai_explain_real_provider_error_fails_closed_without_saving_payload` 通过。
- `cargo test --manifest-path src-tauri/Cargo.toml ai_explain::tests::ai_explain_real_provider_transport_failure_fails_closed_without_saving_payload` 通过。
- `cargo test --manifest-path src-tauri/Cargo.toml ai_provider::tests` 通过，覆盖 provider 429/auth/status 脱敏错误和 no raw body/key leakage。
- `cargo test --manifest-path src-tauri/Cargo.toml ai_explain::tests::ai_explain_real_provider_adapter_maps_response_without_saving_raw_payload` 通过。
- `cargo test --manifest-path src-tauri/Cargo.toml provider_report_mapper_accepts_nested_alias_fields` 通过。
- `cargo run -q -p rdiag-cli -- --lang en-US ai probe --profile z-ai-coding-glm-4.7 --allow-network` 通过，返回 `rdiag-ai-probe-ok`，未打印 key。
- `MCP_SKILLS_BROWSER_RUN_ZAI_LIVE_SMOKE=1 cargo test --manifest-path src-tauri/Cargo.toml ai_provider::tests::provider_live_zai_short_probe_with_reqwest_transport -- --ignored --nocapture` 通过。
- `MCP_SKILLS_BROWSER_RUN_ZAI_LIVE_SMOKE=1 cargo test --manifest-path src-tauri/Cargo.toml ai_explain::tests::ai_explain_live_zai_provider_smoke_maps_response_without_raw_payload -- --ignored --nocapture` 通过。
- `curl -I -L --max-time 15` 到 Z.ai Coding/general chat-completions endpoint 均可达并返回 401，说明 endpoint 基本连通。

## 官方依据

- [Z.ai Chat Completion API](https://docs.z.ai/api-reference/llm/chat-completion.md)：JSON object response format 可通过 `response_format` 约束。
- [Z.ai GLM-4.7 guide](https://docs.z.ai/guides/llm/glm-4.7.md)：Deep thinking 可通过 `thinking.type=disabled` 关闭。

## 后续

- Live smoke harness、真实 provider live explain 成功路径和 rate-limit/offline fail-closed validation 已通过。
- 下一步应推进 release-candidate smoke 和 roadmap closure。

## 关联文档

- [Stage-05 Status](../status/stage-05-ai-explain-security-roadmap.md)
- [MVP Acceptance Checklist](../status/mvp-acceptance-checklist.md)
- [MCP Browser Verification Matrix](../standards/mcp-browser-verification-matrix.md)
- [REQ-006 AI Explain, Security, and Roadmap Closure](../../requirements/normalized/REQ-006-ai-explain-security-roadmap.md)
