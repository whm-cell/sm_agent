# Verification Minimums

更新时间：2026-06-18
状态：active guide

## 作用

本文件用于选择“足够小但能说明问题”的验证集。完整命令目录仍以 [Verification Commands](../../.agents/skills/harness-maintenance/references/verification-commands.md) 和 [Check Registry](./check-registry.md) 为准。

## 基本规则

- 先跑 changed-file routing：`.codex/hooks/run_with_repo_python.sh scripts/check_change_triggered_followups.py`。
- 验证跟随改动面，不因为产品小修自动升级到全量 harness 或 live provider。
- 共享治理真相变化跑 `check_ai_governance.py`；默认上下文、索引、handoff/status 增长跑 `check_context_budget.py`。
- harness 脚本或 hook 行为变化跑对应单测，再跑 `check_code_shape.py --all`。
- frontend 产品 UI 变化优先跑 `pnpm check`，布局/交互改动再补目标 viewport smoke。
- Rust/Tauri command 或 storage 改动优先跑 `cargo test --manifest-path src-tauri/Cargo.toml` 或更小的相关测试。
- `git diff --check` 是收尾检查；不要用它替代行为验证。

## 最小验证表

| 改动面 | 最小验证 |
| --- | --- |
| `docs/ai/*` 共享治理真相 | `check_ai_governance.py`；默认面变化再跑 `check_context_budget.py` |
| `docs/requirements/*`、REQ/WS、traceability | `check_requirements_shape.py` + `check_ai_governance.py` |
| `.codex/hooks/*` preflight / Stop hook | 对应 hook 单测 + sample/alignment checker |
| `scripts/check_*` 或 harness helper | 对应 `tests/test_*.py` + `check_code_shape.py --all` |
| `.codex/harness.toml`、bootstrap config | config/hook sync/changed-file follow-up 单测 |
| mock/data/reuse gate | 对应 gate 脚本 + `test_mock_data_boundary.py` / `test_data_activation.py` / `test_reuse_retirement.py` |
| i18n message catalog/helper | `pnpm check`；可见布局变化再做 1280px/390px smoke |
| Svelte panel / AppShell / route UI | `pnpm check` + 目标 viewport smoke |
| Rust command / SQLite / source adapter | `cargo test --manifest-path src-tauri/Cargo.toml` 或相关 Rust 测试 |
| provider/network/secret boundary | 相关 unit test + redaction/boundary docs；默认不跑 live provider |
| 仅产品文案或空状态小修 | `pnpm check` 或静态检查；遵守 harness freeze policy |

## 扩展验证条件

只有在改动跨越多个边界、触发发布风险、用户要求验收、或基础验证发现异常时，才扩大到 build、full smoke、package smoke、live adapter/provider 或更宽的 harness 检查。
