from __future__ import annotations

from change_triggered_rule_builder import rule


PYTHON_RUNTIME_AND_HOOK_RULES: tuple[dict[str, object], ...] = (
    rule(
        "python-runtime-hooks",
        "blocking-candidate",
        "manual / governance follow-up validates bootstrap and hook Python resolution",
        (
            ".codex/hooks/run_hook.py",
            ".codex/hooks/run_with_repo_python.sh",
            ".codex/hooks/run_with_repo_python.ps1",
            ".githooks/**",
            "scripts/bootstrap_harness.py",
            "scripts/python_runtime_selector.py",
            "scripts/sync_hooks_config.py",
            "scripts/hook_config_lib.py",
            "tests/test_python_resolution.py",
            "tests/test_hooks_config_sync.py",
        ),
        (
            "python3 tests/test_python_resolution.py",
            "python3 scripts/bootstrap_harness.py --help",
            "python3 tests/test_hooks_config_sync.py",
        ),
        (".agents/skills/harness-maintenance/references/python-runtime-and-hooks.md",),
        "Harness Python runtime or hook entrypoint resolution may have changed.",
    ),
)
