# 2026-06-16 Stage-04 Health, Version, and Activity Jobs

更新时间：2026-06-16
阶段或版本：STAGE-04
状态：已确认

- Stage：STAGE-04
- Requirement IDs：REQ-005
- Workstream IDs：WS-05
- Outcome：已完成

## 新增功能

- 新增 backend-owned health/version JobRunner commands：`health_check(_many)`、`version_check(_many)`、`jobs_cancel`、`jobs_history` 和 `activity_get(job_id)` detail。
- Health & Versions UI 支持显式运行本地 health/version jobs、查看 live events、scheduler summary、job detail 和 item history。
- Activity drawer 支持打开 job detail，展示 bounded transcript、summary 和关联 health/version results。
- Dashboard 与 Favorites 可读取 latest local health/version 状态；Favorites 支持 linked counts、status chips 和 filters。
- 批量 health/version job 使用默认 max concurrency 5 的 bounded scheduler。

## 修复问题

- 将 job event transcript、Activity safe log、health/version result persistence 和 item history 边界统一到 Rust backend-owned SQLite。
- 明确 cancellation 只在 item/result boundary 生效，不终止进程或线程。

## 行为变化

- Health/version jobs 只读取 cached catalog metadata，不做真实 MCP initialize、不执行 skill scripts、不执行 package install、不二次请求 release/tag。
- `jobs_history` 为 read-only command，默认 limit 10、最大 25。
- `favorites_list` 拼接 latest local status snapshots，但不改变 Favorites JSON import/export payload。

## 破坏性变更

- 无。

## 验证范围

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

Browser smoke 覆盖 Health & Versions、Run Health/Versions、Last Job scheduler summary、Activity job detail、Favorites status linkage、Item History 和 1280px/390px responsive overflow；console error 仅已知 `favicon.ico` 404。

## 关联文档

- [Stage-04 Health, Version, and Activity Jobs Status](../status/stage-04-health-version-activity-jobs.md)
- [Stage-04 Health, Version, and Activity Jobs Handoff](../handoffs/archive/stage-04-health-version-activity-jobs.md)
- [Traceability Matrix](../../requirements/traceability-matrix.md)

## 后续阶段

- STAGE-05：AI explain security boundary、risk summary 和 MVP 总体验收。
