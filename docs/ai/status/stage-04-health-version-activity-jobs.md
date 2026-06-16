# Stage-04 Health, Version, and Activity Jobs Status

更新时间：2026-06-16
阶段：STAGE-04
状态：进行中（streaming/cancel slice 已完成）

## 需求与工作流标识

- Requirement IDs：REQ-005
- Workstream IDs：WS-05

## 当前阶段目标

- 建立 backend-owned JobRunner、structured event contract、Activity history、health/version local result persistence。
- 用 cached catalog metadata 支持单项/批量 health/version job、Tauri event stream 和 item-boundary cancellation。
- 保持 MVP 边界：不真实执行 MCP initialize、skill scripts、package install 或客户端配置写入。

## 当前完成度

- 已完成：health/version typed commands、`activity_get(job_id)` detail、Health & Versions UI、Dashboard rollup、Activity job detail UI。
- 已完成：`mcp-job-event` Tauri event stream、running job row、incremental transcript persistence、item-boundary cancellation 和 Cancel UI。
- 未开始：批量并发上限真实调度、Favorites 状态联动。

## 本阶段关键成果

- Health/version 只读取 cached metadata，写入 `activity_jobs`、`health_checks`、`version_checks` 和 Activity safe log。
- `activity_get` 从 `activity_jobs.metadata_json` 读取 bounded transcript，并按 result metadata `jobId` 关联结果。
- 运行开始即写 running row；每个 typed event 通过 `mcp-job-event` 发出并增量持久化；`jobs_cancel` 标记 running row，batch 在下一个 item 边界停止。

## 风险与阻塞

- MCP stdio/http initialize 可能有副作用；本阶段首切片不做真实 initialize。
- Agent Skill scripts、references 和 assets 不得被运行或打开。
- 版本检测不得二次拉取 README/release/tag，不使用 GitHub token/private repo。
- Job event metadata 必须 bounded/redacted，不能写入 env、secret、raw external payload 或完整本地路径。

## 下一阶段重点

- 继续 `REQ-005 / WS-05 / STAGE-04`，优先补批量并发上限真实调度。
- 后续把 Favorites 与 health/version 状态联动，支持状态筛选和历史入口。

## 验收判断

- 已通过：job command 返回 job id、structured events、local-write side effect、partial/cancelled summary。
- 已通过：health/version result persistence、Activity safe log、Dashboard rollup、`activity_get(job_id)` detail。
- 已通过：Tauri command 路径发出 typed `mcp-job-event`；Health & Versions 可显示 live events 并发起 Cancel。

## 已验证命令

```bash
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo test --manifest-path src-tauri/Cargo.toml jobs::tests
cargo test --manifest-path src-tauri/Cargo.toml activity::tests
cargo test --manifest-path src-tauri/Cargo.toml dashboard::tests
cargo test --manifest-path src-tauri/Cargo.toml
pnpm check
pnpm build
pnpm tauri build --debug --no-bundle --ci
.codex/hooks/run_with_repo_python.sh scripts/check_requirements_shape.py
.codex/hooks/run_with_repo_python.sh scripts/check_ai_governance.py
.codex/hooks/run_with_repo_python.sh scripts/check_context_budget.py
.codex/hooks/run_with_repo_python.sh scripts/check_code_shape.py --all
git diff --check
```

Browser smoke：`http://127.0.0.1:5173/` 覆盖 Dashboard、Health & Versions、Seed Samples、Run Health、Last Job Detail 和 Activity job detail；browser fallback 下 Cancel 初始禁用、detail 标记 `transcriptOnly`；1280px / 390px 无 horizontal overflow；console 仅 favicon 404。

## Next Best Work Review

- Next：继续 `REQ-005 / WS-05 / STAGE-04`。
- Completed slice：JobRunner typed event transcript、fake/local health/version adapter、Activity 写入 fixture、Health & Versions UI、Dashboard rollup 和 `activity_get(job_id)` detail。
- Completed slice：Tauri `mcp-job-event` event stream、running job row 和 item-boundary cancellation token。
- Next slice：批量并发上限真实调度、Favorites health/version 状态联动。
- Decision：continue
- Guardrails：不真实执行 MCP initialize、skill scripts、package installs、arbitrary shell、AI provider calls 或客户端配置写入。

## 关联文档

- [REQ-005 Health, Version, and Activity Jobs](../../requirements/normalized/REQ-005-health-version-activity-jobs.md)
- [WS-05 Health, Version, and Activity Jobs](../../requirements/workstreams/WS-05-health-version-activity-jobs.md)
- [MCP Browser Backend API Contract](../standards/mcp-browser-backend-api-contract.md)
- [Stage-04 Handoff](../handoffs/active/stage-04-health-version-activity-jobs.md)
