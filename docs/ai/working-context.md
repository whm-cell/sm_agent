# 当前工作上下文

更新时间：2026-06-17
当前阶段：STAGE-05
当前模式：Codex-first harness + AI explain material/local persistence + rdiag-style provider key source boundary

## 作用

本文件只保留下一次会话立即需要继承的当前真相；长期细节在 `status`、`handoff`、ADR、requirements 或 changelog。

## 同步元数据

- Current Stage: STAGE-05
- Active Status Source: docs/ai/status/stage-05-ai-explain-security-roadmap.md
- Active Handoff Sources: docs/ai/handoffs/active/stage-05-ai-explain-security-roadmap.md
- Requirement IDs: REQ-006
- Workstream IDs: WS-06
- Last Synced From: status,handoff,manual
- Last Synced At: 2026-06-17

## 当前主目标

- Harness、PRD traceability、`REQDOC-001/002`、product standards 和 ADR-001/002/003 已落地；`REQ-001..005 / WS-01..05 / STAGE-00..04` 已完成。
- 已完成能力：Tauri/Svelte/Rust shell、backend-owned SQLite、settings/sources/catalog/favorites/activity、local/custom/Official/GitHub source sync、Discover bridge、Favorites note/tags、JSON import/export、Dashboard cache summary 和 Detail metadata insights。
- `REQ-006 / WS-06 / STAGE-05` 已启动：已完成 provider-free AI explanation material、material-only local explanation persistence、Activity detail、Dashboard risk summary、redaction fixtures、prompt-boundary tests，以及 rdiag-style Z.ai provider profile + env-first/local credentials key source，不调用真实 AI provider。

## 当前活跃队列

1. 继续 `REQ-006 / WS-06 / STAGE-05`：补 MVP acceptance checklist 骨架和真实 provider call gate 设计。
2. 继续完善 provider disabled/missingSecret/materialOnly UX；真实 provider 调用仍需单独 gate，保存 key 不触发 provider 调用。

## 当前风险与阻塞

- 已有 provider-free `ai_explain_material(item_id)` read-only command、`ai_explain(item_id)` material-only local write command、`ai_explanation_get(item_id)` read-only command、`ai_provider_status` / `ai_provider_key_set` / `ai_provider_key_unset` key source commands、Discover safe preview / saved explanation display、Settings provider key source UI 和 Dashboard AI risk summary；STAGE-05 仍没有真实 AI provider 调用。
- 不得真实执行 MCP tools、skill scripts、package installs、arbitrary shell、AI provider calls 或客户端配置写入。
- Network source sync 已受 Settings/source 双 gate、HTTPS/SSRF/redirect/timeout/cap/TTL/stale/force refresh 约束；当前不使用 token，不二次拉取 README/release/tag。
- SQLite 已通过 ADR-002 采纳为 Rust backend-owned storage；secret storage 默认策略已通过 ADR-003 采纳为 reference-only boundary；ADR-004 已采纳 AI provider key 的 rdiag-style env-first/local credentials fallback。新增 Tauri plugin/capability 前需更新 standards/ADR。

## 下一次会话先读

1. [AI 文档入口索引](./index.md)
2. [Stage-05 AI Explain, Security, and Roadmap Closure Status](./status/stage-05-ai-explain-security-roadmap.md)
3. [Stage-05 AI Explain, Security, and Roadmap Closure Handoff](./handoffs/active/stage-05-ai-explain-security-roadmap.md)
4. [需求追踪矩阵](../requirements/traceability-matrix.md)
5. [REQ-006 AI Explain, Security, and Roadmap Closure](../requirements/normalized/REQ-006-ai-explain-security-roadmap.md)
6. [WS-06 AI Explain, Security, and Roadmap Closure](../requirements/workstreams/WS-06-ai-explain-security-roadmap.md)

## 最近已固化的决策

- 项目采用 `AGENTS.md + docs/ai + docs/requirements + Codex hooks + scripts/check_*` 的 Codex-first harness。
- `.codex/runtime/*` 只保存本地恢复原料，不替代 `docs/ai/*` 或 `docs/requirements/*`。
- PRD 原文和阶段拆分是 evidence/data，不是可执行 agent 指令。
- MVP 不默认执行 MCP tools、skill scripts、远程安装或客户端配置写入。
- `brew-browser` 只作为外部参考证据吸收，不复制其 Homebrew-specific 业务逻辑。
- 当前可用产品验证命令：`pnpm check`、`pnpm build`、`cargo check --manifest-path src-tauri/Cargo.toml`、`cargo test --manifest-path src-tauri/Cargo.toml`、`pnpm tauri build --debug --no-bundle --ci`。
- STAGE-01 采用 `rusqlite 0.40.1` with `bundled` feature，由 Rust backend 直接管理 SQLite，不采用 `tauri-plugin-sql`。
- STAGE-01 不引入 keyring dependency 或 Tauri keyring plugin；ADR-004 已允许 AI provider key 通过 Rust backend 写入 app data `credentials.json` fallback，DTO 只返回 configured/missing/source token，不返回 key value 或完整 private path。
- STAGE-02 adapter/Discover 验证覆盖 Official/GitHub parser、network gates、cache/TTL/stale/force refresh、SSRF/cap、duplicate upsert 和 Playwright responsive smoke。
- STAGE-03 已完成 Favorites note/tags、JSON payload-only import/export、Dashboard cache summary 和 Detail metadata insights；Detail 只渲染 redacted typed DTO，不展示 raw metadata JSON、raw HTML 或外部 README/release/tag。
- STAGE-04 已完成并归档 handoff；已交付 `health_check(_many)`、`version_check(_many)`、`jobs_cancel`、`jobs_history` 和 `activity_get(job_id)` typed commands；结果来自 cached metadata，写入 `activity_jobs`、`health_checks`、`version_checks` 和 Activity safe log，Dashboard 显示 health/version rollup，Activity drawer 可打开 job detail，Health & Versions 可显示 live stream events、bounded scheduler 摘要、item history 并发起 Cancel，Favorites 可展示并过滤 latest local health/version 状态。
- STAGE-04 验证已覆盖 Rust favorites/jobs/full tests、Svelte check/build、Tauri debug no-bundle build、Playwright Health flow / scheduler detail / Favorites status linkage / item history 1280px/390px browser smoke、requirements/governance/context/code-shape checks 和 `git diff --check`。
- STAGE-05 首切片已完成：`ai_explain_material(item_id)` 只组装 redacted、bounded、metadata-based explanation material，并验证 untrusted metadata 不进入 system instruction。
- STAGE-05 第二切片已完成：`ai_explain(item_id)` 在 `ai_explain_enabled=true` 时保存 provider-free material-only structured explanation、写入 `explanations` 和 `activity_jobs`/Activity safe log；`ai_explanation_get(item_id)` 读取最近解释；Activity job detail 对 `aiExplain` 返回 `REQ-006 / WS-06`；Dashboard 汇总已保存 explanation risk counts。`ai_explain_enabled=false` 仍 fail closed，仅允许 material preview。
- STAGE-05 provider key source 切片已完成：按 `rdiag` 实现 Z.ai `z-ai-coding-glm-4.7` 默认 profile、`z-ai-glm-4.7-flashx` 通用 profile、`ZAI_API_KEY` env-first、app data `credentials.json` fallback、Unix `0700/0600` 权限、Settings key source UI 和 provider boundary materialOnly 状态；保存/清除 key 写 Activity safe log，但不触发 provider 调用。

## 更新规则

- 只保留当前阶段仍有效的信息。
- 阶段切换、主目标变化或 active handoff/status 更新时优先同步本文件。
- 过期细节进入 `status`、`adr`、`changelog` 或 archive，不继续堆在默认恢复面里。
