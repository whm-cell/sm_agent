# Harness Boundary Gates

更新时间：2026-06-18
阶段或版本：harness maintenance
状态：已确认

## 新增功能

- 从 `ai_ms_pro` 吸收通用 harness 机制：`mock_data_boundary`、`data_activation`、`reuse_retirement` 三类 review-required gate。
- 新增配套脚本、单测和标准文档，用于发现大型 mock/fixture 数据、smoke-to-real 退场准备、重复实现和旧 smoke/mock/legacy 路径退场候选。
- `.codex/harness.toml` 显式配置 branch hygiene、runtime token budget、context budget 高水位、static packet budget，以及 disabled prototype design brief。
- `bootstrap_scaffold_config.py` 已同步生成上述 harness sections，避免新项目 bootstrap 继续产出旧模板。
- `change_triggered_followup_rules.py` 已补 mock/data 和 reuse/retirement 路由，相关文件变更会提示对应 review-required checks。
- 新增 `python_runtime_selector.py`，并接入 `bootstrap_harness.py`，让 bootstrap 在 active env / `CODEX_HARNESS_PYTHON` 之后、PATH fallback 之前识别父级 `.env`、`.python-version` 和 pyenv Python 候选。
- `change_triggered_followup_rules.py` 已补 `python-runtime-hooks` 路由，改 bootstrap、hook runner 或 Python selector 时会提示 Python resolution checks。
- 新增 `harness-freeze-policy.md` 和 `verification-minimums.md`，把“什么时候不要扩展 harness”和“每类改动的最小验证集”固化为治理入口。
- PreToolUse preflight 已补大范围 `sed`、整文件 `nl -ba`、shell glob 读文件提醒，并避免把 runtime/token-budget 治理文件误判为 secret token 文件。

## 修复问题

- 无。

## 行为变化

- 新增 gate 默认只输出审阅候选，不自动迁移数据、不删除旧代码、不证明真实 adapter/API 质量，也不升级为 blocking。
- 本仓库 mock data boundary 扫描范围收窄为前端 `src`；reuse/retirement 扫描 `.codex/hooks`、`scripts`、`src`、`src-tauri/src`。
- 后续产品小修默认按 freeze policy 保持 harness 冻结，只跑 verification minimums；确有边界、合同或治理漂移时再最小化修改 harness。

## 破坏性变更

- 无。

## 验证范围

- 已通过：`python3 tests/test_reuse_retirement.py`
- 已通过：`python3 tests/test_mock_data_boundary.py`
- 已通过：`python3 tests/test_data_activation.py`
- 已通过：`python3 tests/test_bootstrap_scaffold_config.py`
- 已通过：`python3 tests/test_change_triggered_followups.py`
- 已通过：`python3 tests/test_python_resolution.py`
- 已通过：`python3 tests/test_pre_tool_use_preflight.py`
- 已通过：`.codex/hooks/run_with_repo_python.sh scripts/check_pre_tool_use_preflight_samples.py`（burn-in warning only：暂无 accepted real sample）
- 已通过：`.codex/hooks/run_with_repo_python.sh scripts/check_warning_sample_code_alignment.py`
- 已通过：`.codex/hooks/run_with_repo_python.sh scripts/check_mock_data_boundary.py`
- 已通过：`.codex/hooks/run_with_repo_python.sh scripts/check_data_activation.py`
- 已通过：`.codex/hooks/run_with_repo_python.sh scripts/check_reuse_retirement.py`（review findings only，退出 0）
- 已通过：`.codex/hooks/run_with_repo_python.sh scripts/check_requirements_shape.py`
- 已通过：`.codex/hooks/run_with_repo_python.sh scripts/check_ai_governance.py`（active handoff budget warning only）
- 已通过：`.codex/hooks/run_with_repo_python.sh scripts/check_context_budget.py`（default surface / active handoff warning only）
- 已通过：`.codex/hooks/run_with_repo_python.sh scripts/check_code_shape.py --all`（existing warnings only）
- 已通过：`git diff --check`

## 关联文档

- [AI 文档入口索引](../index.md)
- [Check Registry](../check-registry.md)
- [Mock Data Boundary](../standards/mock-data-boundary.md)
- [Reuse And Retirement Boundary](../standards/reuse-retirement-boundary.md)
