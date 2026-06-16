# Stage-04 Health, Version, and Activity Jobs Status

更新时间：2026-06-16
阶段：STAGE-04
状态：已完成

## 需求与工作流标识

- Requirement IDs：REQ-005
- Workstream IDs：WS-05

## 当前阶段目标

- 建立 backend-owned JobRunner、structured event contract、Activity history、health/version local result persistence。
- 用 cached catalog metadata 支持单项/批量 health/version job、Tauri event stream、bounded batch scheduler 和 item-boundary cancellation。
- 保持 MVP 边界：不真实执行 MCP initialize、skill scripts、package install 或客户端配置写入。

## 当前完成度

- 已完成：health/version typed commands、`activity_get(job_id)` detail、Health & Versions UI、Dashboard rollup、Activity job detail UI。
- 已完成：`mcp-job-event` Tauri event stream、running job row、incremental transcript persistence、item-boundary cancellation 和 Cancel UI。
- 已完成：批量任务默认最大 5 个 item 的 bounded scheduler、progress events、纯 cached metadata 并行 evaluation 和 UI scheduler 摘要。
- 已完成：Favorites 读取本地 latest health/version 结果快照，并在 saved list 提供 linked counts、status chips 和 health/version filters。
- 已完成：`jobs_history` read-only command 和 Health & Versions item history UI，按 item 展示最近 health/version 结果。

## 本阶段关键成果

- Health/version 只读取 cached metadata，写入 `activity_jobs`、`health_checks`、`version_checks` 和 Activity safe log。
- `activity_get` 从 `activity_jobs.metadata_json` 读取 bounded transcript，并按 result metadata `jobId` 关联结果。
- 运行开始即写 running row；每个 typed event 通过 `mcp-job-event` 发出并增量持久化；`jobs_cancel` 标记 running row，batch 在下一个 item 边界停止。
- Batch scheduler 每批最多调度 5 个 item；evaluation 在线程中只处理已加载的 safe cached metadata，SQLite 写入和 event transcript 仍由主 job path 串行完成。
- `favorites_list` 只从本地 `health_checks` / `version_checks` 最新行拼接状态摘要，不重新运行 job、不发起网络请求、不改变 import/export payload。
- `jobs_history` 只读取本地 `health_checks` / `version_checks` bounded rows，limit 上限 25，不重新运行 job、不发起网络请求。

## 风险与阻塞

- MCP stdio/http initialize 可能有副作用；本阶段首切片不做真实 initialize。
- Agent Skill scripts、references 和 assets 不得被运行或打开。
- 版本检测不得二次拉取 README/release/tag，不使用 GitHub token/private repo。
- Job event metadata 必须 bounded/redacted，不能写入 env、secret、raw external payload 或完整本地路径。

## 下一阶段重点

- 切换到 `REQ-006 / WS-06 / STAGE-05`，优先建立 AI explain metadata material、redaction 和 prompt-boundary 安全底座。

## 验收判断

- 已通过：job command 返回 job id、structured events、local-write side effect、partial/cancelled summary。
- 已通过：health/version result persistence、Activity safe log、Dashboard rollup、`activity_get(job_id)` detail。
- 已通过：Tauri command 路径发出 typed `mcp-job-event`；Health & Versions 可显示 live events 并发起 Cancel。
- 已通过：批量任务按最大并发 5 形成 bounded scheduler windows，并在 summary/detail/UI 中暴露 scheduler 摘要。
- 已通过：Favorites 可展示并过滤 latest local health/version 状态快照，且状态联动不触发 job rerun、network fetch 或外部执行。
- 已通过：Health & Versions 可按 catalog item 展示最近 health/version history，history 查询为 read-only 且 bounded。
- 已通过：阶段边界审查确认 STAGE-04 不执行 MCP initialize、skill scripts、package installs、arbitrary shell、AI provider calls 或客户端配置写入。

## 已验证命令

```bash
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo test --manifest-path src-tauri/Cargo.toml favorites::tests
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

Browser smoke：`http://127.0.0.1:5173/` 覆盖 Dashboard、Health & Versions、Seed Samples、Run Health、Last Job Detail scheduler 摘要、Activity job detail scheduler 摘要、Favorites latest health/version status chips、linked counts 和 filters，以及 Item History health/version records；browser fallback 下 Cancel 初始禁用、detail 标记 `transcriptOnly`；1280px / 390px 无 horizontal overflow；console 仅 favicon 404。

## Next Best Work Review

- Next：切换到 `REQ-006 / WS-06 / STAGE-05`。
- Completed slice：JobRunner typed event transcript、fake/local health/version adapter、Activity 写入 fixture、Health & Versions UI、Dashboard rollup 和 `activity_get(job_id)` detail。
- Completed slice：Tauri `mcp-job-event` event stream、running job row 和 item-boundary cancellation token。
- Completed slice：bounded batch scheduler，默认 max concurrency 5，progress events 和 scheduler summary。
- Completed slice：Favorites latest health/version 状态联动，包含 backend snapshot hydration、UI linked counts、status chips 和 filters。
- Completed slice：read-only item history，包含 `jobs_history`、bounded latest rows 和 Health & Versions history panel。
- Completed slice：STAGE-04 closure review。
- Next slice：STAGE-05 AI explain security boundary foundation。
- Decision：pivot
- Guardrails：不真实执行 MCP initialize、skill scripts、package installs、arbitrary shell、AI provider calls 或客户端配置写入。

## 关联文档

- [REQ-005 Health, Version, and Activity Jobs](../../requirements/normalized/REQ-005-health-version-activity-jobs.md)
- [WS-05 Health, Version, and Activity Jobs](../../requirements/workstreams/WS-05-health-version-activity-jobs.md)
- [MCP Browser Backend API Contract](../standards/mcp-browser-backend-api-contract.md)
- [Stage-04 Handoff](../handoffs/archive/stage-04-health-version-activity-jobs.md)
