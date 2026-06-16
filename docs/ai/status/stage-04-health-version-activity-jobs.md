# Stage-04 Health, Version, and Activity Jobs Status

更新时间：2026-06-16
阶段：STAGE-04
状态：进行中（首切片已完成）

## 需求与工作流标识

- Requirement IDs：REQ-005
- Workstream IDs：WS-05

## 当前阶段目标

- 建立 backend-owned JobRunner 记录层、structured job event contract 和 Activity history 写入。
- 实现本地 deterministic health/version 首切片，用 cached catalog metadata 生成安全结果。
- 支持单项和批量 job request，后续切片再扩展为真实 streaming/cancellation。
- 保持 MVP 边界：不真实执行 MCP initialize、不运行 skill scripts、不执行 package install、不写客户端配置。

## 当前完成度

- 已完成：STAGE-03 Discover/Favorites/Dashboard/Detail UI 收口。
- 已完成：STAGE-04 stage planning 与 first local health/version job slice。
- 已完成：`health_check(_many)`、`version_check(_many)`、`jobs_cancel` typed commands，Health & Versions UI，Dashboard health/version rollup。
- 未开始：真实 streaming channel、running cancellation token、`activity_get(job_id)`、Favorites 状态联动。

## 本阶段关键成果

- JobRunner 首切片返回 structured event transcript，写入 `activity_jobs` metadata 和 Activity safe log。
- Health/version 首切片只读取 cached catalog metadata，结果写入 `health_checks` / `version_checks`。
- Dashboard 已显示 health/version rollup；Health & Versions 面板可显式运行 local health/version jobs。

## 风险与阻塞

- MCP stdio/http initialize 可能有副作用；本阶段首切片不做真实 initialize。
- Agent Skill scripts、references 和 assets 不得被运行或打开。
- 版本检测不得二次拉取 README/release/tag，不使用 GitHub token/private repo。
- Job event metadata 必须 bounded/redacted，不能写入 env、secret、raw external payload 或完整本地路径。

## 下一阶段重点

- STAGE-05 才进入 AI explain、风险摘要和 MVP 总体验收。

## 验收判断

- 已通过：health/version job command 返回 job id、structured events 和 local-write side effect。
- 已通过：health/version 结果写入 `health_checks` / `version_checks` / `activity_jobs` / Activity safe log。
- 已通过：Dashboard 显示 health/version 本地 rollup。
- 已通过：批量 job 可表达 partial 语义，data-layer `jobs_cancel` 可取消 running job row；真实 running cancellation token 后续切片补齐。

## 已验证命令

```bash
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo test --manifest-path src-tauri/Cargo.toml jobs::tests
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

Browser smoke：

- URL：`http://127.0.0.1:5173/`
- 可见：Dashboard `STAGE-04`、Health & Versions 面板、Seed Samples、Run Health、Run Versions、Activity `health_check_finished` / `version_check_finished`、Dashboard health/version rollup。
- Responsive：1280px 与 390px viewport 均无 horizontal overflow。
- Console error：仅 favicon 404。

## Next Best Work Review

- Next：继续 `REQ-005 / WS-05 / STAGE-04`。
- Completed slice：JobRunner typed event transcript、fake/local health/version adapter、Activity 写入 fixture、Health & Versions UI 和 Dashboard rollup。
- Next slice：真实 streaming subscription、running cancellation token、`activity_get(job_id)`。
- Decision：continue
- Guardrails：不真实执行 MCP initialize、skill scripts、package installs、arbitrary shell、AI provider calls 或客户端配置写入。

## 关联文档

- [REQ-005 Health, Version, and Activity Jobs](../../requirements/normalized/REQ-005-health-version-activity-jobs.md)
- [WS-05 Health, Version, and Activity Jobs](../../requirements/workstreams/WS-05-health-version-activity-jobs.md)
- [MCP Browser Backend API Contract](../standards/mcp-browser-backend-api-contract.md)
- [Stage-04 Handoff](../handoffs/active/stage-04-health-version-activity-jobs.md)
