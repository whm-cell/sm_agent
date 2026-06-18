from __future__ import annotations

from change_triggered_rule_builder import rule


BOUNDARY_TOOL_CONTRACT_PATTERNS: tuple[str, ...] = (
    "scripts/check_mock_data_boundary.py",
    "scripts/check_data_activation.py",
    "scripts/mock_data_boundary_lib.py",
    "scripts/mock_data_fixture_checks.py",
    "scripts/mock_data_manifest.py",
    "scripts/check_reuse_retirement.py",
    "scripts/reuse_retirement_core.py",
)

MOCK_DATA_AND_REUSE_RULES: tuple[dict[str, object], ...] = (
    rule(
        "mock-data-boundary",
        "review-required",
        "manual / follow-up summary; strict mode is opt-in after burn-in",
        (
            ".codex/harness.toml",
            "docs/ai/standards/mock-data-boundary.md",
            "scripts/check_mock_data_boundary.py",
            "scripts/check_data_activation.py",
            "scripts/mock_data_boundary_lib.py",
            "scripts/mock_data_fixture_checks.py",
            "scripts/mock_data_manifest.py",
            "tests/test_mock_data_boundary.py",
            "tests/test_data_activation.py",
            "src/**",
            "fixtures/**",
            "mocks/**",
            "mock-data/**",
            "dev-seeds/**",
        ),
        (
            ".codex/hooks/run_with_repo_python.sh scripts/check_mock_data_boundary.py",
            ".codex/hooks/run_with_repo_python.sh scripts/check_data_activation.py",
            "python3 tests/test_mock_data_boundary.py",
            "python3 tests/test_data_activation.py",
        ),
        ("docs/ai/standards/mock-data-boundary.md",),
        "Frontend mock data, fixture, or smoke-to-real boundary may have changed.",
    ),
    rule(
        "reuse-retirement-boundary",
        "review-required",
        "manual / follow-up summary; strict mode is opt-in after burn-in",
        (
            ".codex/harness.toml",
            "docs/ai/standards/reuse-retirement-boundary.md",
            "scripts/check_reuse_retirement.py",
            "scripts/reuse_retirement_core.py",
            "tests/test_reuse_retirement.py",
            ".codex/hooks/*.py",
            "scripts/*.py",
            "src/**",
            "src-tauri/src/**",
        ),
        (
            ".codex/hooks/run_with_repo_python.sh scripts/check_reuse_retirement.py",
            "python3 tests/test_reuse_retirement.py",
        ),
        ("docs/ai/standards/reuse-retirement-boundary.md",),
        "Code reuse or stale-path retirement candidates may need review.",
    ),
)
