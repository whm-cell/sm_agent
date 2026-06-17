# MCP Browser Backend API Contract

更新时间：2026-06-17
状态：project planning standard
Requirement IDs：REQ-001, REQ-002, REQ-003, REQ-004, REQ-005, REQ-006
Workstream IDs：WS-01, WS-02, WS-03, WS-04, WS-05, WS-06

## 作用

本标准把 `MCP Skills Browser` 的 Tauri/Rust backend API 约束成可审查的产品合同。它吸收 `brew-browser` 的 typed IPC 和 per-job streaming 思路，但不声明本项目已经完成这些实现。

## 核心边界

- Frontend 不得传任意 shell 字符串。
- Frontend 不得直接执行外部进程、MCP tool、skill script 或 package install。
- Rust backend 只暴露枚举化 typed commands。
- Backend 从 typed input 构造可审计操作，并在 command 层映射错误。
- 长任务通过 per-job channel streaming 回传结构化事件。
- 所有可能触发网络、进程、文件写入或 provider 调用的 command 必须声明 side-effect class。
- 默认不得引入 shell plugin；如需 Tauri plugin，必须登记用途、capability、权限和验收方式。

## Wire DTO And Error Contract

- Rust 内部类型使用 snake_case 字段。
- IPC DTO 使用 `serde(rename_all = "camelCase")`，避免前端手写字段转换。
- Error enum 使用稳定 code，前端按 `err.code` 分支处理。
- User-visible message、internal diagnostic 和 provider raw error 必须分层。
- 前端不得依赖 raw Rust error string、panic text 或 provider message。
- 所有 DTO 变更必须绑定 REQ/WS，并在 verification matrix 中列出 smoke 或 unit test。

建议错误形态：

```text
AppError {
  code: string,
  message: string,
  retryable: boolean,
  remediation?: string,
  jobId?: string,
  diagnosticId?: string
}
```

## Command 分组

MVP command 分组：

- `sources_*`
- `catalog_*`
- `favorites_*`
- `health_*`
- `version_*`
- `ai_*`
- `dashboard_*`
- `activity_*`
- `settings_*`

每个 command 必须记录：

- command name
- request DTO
- response DTO
- error enum
- side-effect class
- cancellation support
- streaming event shape
- redaction boundary
- REQ/WS binding

## 统一响应模型

建议所有 command 使用稳定响应边界：

```text
Result<T, AppError>
```

`AppError` 至少包含：

- stable code
- safe user message
- optional retry hint
- optional remediation hint
- diagnostic id or job id

不得直接透出：

- raw exception
- stack trace
- provider raw response
- env value
- full local path with username
- request/response body containing user payload

## Streaming Job Event

长任务事件必须结构化：

```text
JobEvent =
  started
  progress
  item_started
  item_finished
  warning
  error
  cancelled
  finished
```

每个 event 至少包含：

- job id
- event type
- timestamp
- optional item id
- safe message
- bounded metadata

Event 输出上限：

- 单个 job event message 应保持短文本，只输出 safe summary。
- 单个 event metadata 不得包含 raw external payload、secret、env value、完整 home path 或 provider raw response。
- Activity 历史必须有保留上限；超出后按 policy 裁剪或归档摘要。
- stdout/stderr 只保留 bounded excerpt；完整原始输出不得进入共享治理文档。

## 并发与取消

- 批量健康检查默认最大 5 并发。
- source sync、index build、health check、version check、AI explain 都必须有 job id。
- 可取消任务必须在安全边界处检查 cancellation token。
- 取消不应留下部分写入的未标记状态；如存在部分结果，必须记录为 partial。
- catalog/settings/favorites 写入必须串行或经明确 transaction boundary。
- 同一 item 的同类 running job 应去重、排队或返回 existing job id。
- 成功写入 settings、favorites、catalog、health 或 version 后必须声明 cache invalidation 行为。
- 读操作可并发，但不得绕过 redaction、offline 或 permission policy。

## Secrets And Local State

- AI Provider key、GitHub token、MCP auth token 默认只能保存到系统 keyring 或等价安全存储；ADR-004 已为 AI provider key 采纳 rdiag-style env-first + local credentials fallback。
- Settings 只能保存 provider enabled、account/host metadata、key reference 或缺失状态。
- Backend command 不得把 token、secret、env value 作为 response DTO 返回给 frontend。
- AI provider credentials DTO 只能返回 configured/missing、profile id、source token、env var name 和 safe file name，不得返回 API key value 或完整 private path。
- Config/settings 写入必须使用 atomic write 或 transaction，避免 corrupt partial write。
- Settings corrupt 时应 fail closed：网络和 AI explain 默认关闭，直到用户 reset 或修复。

## Tauri Capability Boundary

- `tauri-plugin-shell` 默认禁止。
- `opener` 只能打开 URL allowlist 允许的 `http:` / `https:` 外链。
- `dialog`、`sql`、`fs`、`http`、`updater` 等 plugin 必须在采用前登记用途和权限。
- Tauri capability 变更需要更新本标准、network/security boundary 或 ADR。
- Frontend capability 不能替代 backend command 的 typed validation。

## STAGE 绑定

- STAGE-00：定义 command 分组、mock `dashboard_summary()`、统一响应和错误模型。
- STAGE-01：settings/sources/storage/catalog/favorites/activity command 落地；当前已实现 `settings_get/settings_update/settings_reset`、`sources_list/sources_seed_defaults/sources_create/sources_update/sources_delete`、`catalog_list/catalog_seed_samples`、`favorites_list/favorites_upsert/favorites_delete` 和 `activity_list`。
- STAGE-02：source sync 和 catalog/index command 落地；当前已实现 `sources_sync`、`catalog_search` 和 `catalog_get` 的 backend-only 首切片，custom JSON / Official Registry / GitHub Repository network adapter 的 fetch/TTL/stale fallback、typed `SourceSyncRequest.forceRefresh` revalidation，以及 Official/GitHub bounded parser fixtures。`sources_sync` 对本地 adapter 返回 `localWrite`，对 network adapter 成功路径返回 `network`；GitHub 当前仅覆盖 repository metadata endpoint，不使用 token 或 README 二次请求。
- STAGE-03：Favorites UI、Dashboard command 和 Detail metadata insights 已完成。当前已实现 `favorites_export_json` read-only payload command、`favorites_import_json` local-write payload command，以及 `dashboard_summary` backend-owned SQLite read-only 聚合。导入导出不使用 frontend fs/dialog capability，不读写任意本地文件；import 只接受 schema/version=1、bounded payload、已有 catalog item，重复 item 跳过，已存在 favorite 覆盖 note/tags，并复用 note/tag redaction validation。Dashboard 只汇总 sources/catalog/favorites/activity 本地缓存状态，并把 health/version 标为 STAGE-04 前 unsupported。`catalog_get` 返回 backend-generated, redacted, bounded metadata summary，包括 keys、capabilities、provenance 和 safety；frontend 不展示 raw metadata JSON、raw HTML，也不二次请求 README/release/tag。
- STAGE-04：JobRunner、health/version streaming 和取消；当前已实现 `health_check`、`health_check_many`、`version_check`、`version_check_many`、`jobs_cancel`、`jobs_history` 和 `activity_get` typed commands。health/version side-effect class 为 `localWrite`，`activity_get` 和 `jobs_history` 为 `readOnly`；运行开始写入 `activity_jobs` running row，通过 Tauri `mcp-job-event` 发出 typed event stream，并把 bounded transcript 增量持久化到 job metadata；`jobs_cancel` 标记 running row，batch 在 item/result 边界返回 cancelled。批量任务默认 max concurrency 5，scheduler 对已加载 cached metadata 做 bounded parallel evaluation，SQLite 写入和 event transcript 保持主路径串行。`favorites_list` 拼接 latest local health/version result snapshots，仍为 read-only，不重新运行 job、不二次请求 release/tag、不改变 Favorites JSON import/export payload。`jobs_history` 只读取 bounded latest local result rows，默认 limit 10、最大 25。health/version 不真实 MCP initialize、不执行 skill scripts、不执行 package install、不二次请求 release/tag。
- STAGE-05：AI explain streaming、redaction 和风险事件；当前已实现 provider-free `ai_explain_material(item_id)` read-only command、`ai_explain(item_id, allowProviderCall?)` localWrite/network command、`ai_explanation_get(item_id)` read-only command，以及 `ai_provider_status` read-only、`ai_provider_key_set` localWrite、`ai_provider_key_unset` localWrite。`ai_explain_material` 只读取 catalog/settings/latest local health/version rows 和 provider key source status，返回 static prompt boundary、untrusted material sections、risk hints、redaction report 和 disabled/missingSecret/materialOnly boundary；不调用 provider、不返回 secret value、不写 explanation result、不写 Activity、不执行 MCP/tool/script/package/shell。`ai_explain` 要求 `ai_explain_enabled=true`，默认生成 material-only structured explanation，写入 `explanations`、`activity_jobs` 和 Activity safe log，保存 redacted material snapshot、fixed report、risk hints 和 provider-free marker；当 `allowProviderCall=true` 且 Network enabled/provider key configured 时，Tauri command 解析 key 并调用 Z.ai/OpenAI-compatible chat-completions adapter，请求使用 JSON object mode、`thinking.type=disabled` 和 bounded token budget，返回 `network` side-effect，保存 mapped safe report 和 `z-ai-openai-compatible:<profile>` provider ref；browser preview 和 no-runtime tests 仍可走 fake provider adapter。Provider 401/403/408/429/5xx/status error 和 transport/offline failure 必须映射为脱敏 user-facing error，429 明确 rate-limit remediation，失败路径不写 `explanations`。所有 provider path 都不保存 raw provider payload、不返回 key value、不执行 process。`ai_provider_key_set` / `ai_provider_key_unset` 只写本地 credentials fallback 和 safe Activity，不触发 provider 调用。`ai_explanation_get` 只读取最近本地 explanation。

## 验收

- STAGE-00 至少有一个 mock command 使用统一响应模型。
- 后续每个新 command 都能在本标准中找到分组、side-effect class 和错误映射。
- 任何 command 如需执行进程或网络请求，必须先绑定 network/side-effect boundary。

## 关联文档

- [Runtime Side Effect Boundary](./runtime-side-effect-boundary.md)
- [Error Contract Boundary](./error-contract-boundary.md)
- [Logging / Redaction Boundary](./logging-redaction-boundary.md)
- [MCP Browser Network Boundary](../security/mcp-browser-network-boundary.md)
- [REQDOC-002 brew-browser Reference Evidence](../../requirements/source/REQDOC-002-brew-browser-reference.md)
