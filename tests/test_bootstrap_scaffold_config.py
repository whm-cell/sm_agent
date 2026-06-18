from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))

import bootstrap_scaffold_config  # noqa: E402
import branch_hygiene_budget  # noqa: E402
import check_data_activation  # noqa: E402
import check_mock_data_boundary  # noqa: E402
import check_reuse_retirement  # noqa: E402
import harness_config  # noqa: E402
import runtime_token_budget_core  # noqa: E402


def write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


class BootstrapScaffoldConfigTest(unittest.TestCase):
    def test_rendered_harness_config_covers_current_boundary_sections(self) -> None:
        text = bootstrap_scaffold_config.render_harness_config()

        for section in (
            "[branch_hygiene]",
            "[prototype_design_brief]",
            "[mock_data_boundary]",
            "[data_activation]",
            "[reuse_retirement]",
            "[context_budget]",
            "[runtime_token_budget]",
        ):
            self.assertIn(section, text)

    def test_rendered_harness_config_is_consumed_by_boundary_checks(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write(root / ".codex" / "harness.toml", bootstrap_scaffold_config.render_harness_config())

            loaded = harness_config.load_harness_config(root)
            branch_budget = branch_hygiene_budget.load_branch_hygiene_budget(root)
            runtime_budget = runtime_token_budget_core.read_config(root)
            mock_report = check_mock_data_boundary.build_report(root)
            data_report = check_data_activation.build_report(root)
            reuse_report = check_reuse_retirement.build_report(root, files=("scripts/new_tool.py",))

        self.assertFalse(loaded.prototype_design_brief.enabled)
        self.assertEqual(branch_budget.max_open_total_prs, 10)
        self.assertEqual(runtime_budget.tool_output_token_budget, 5000)
        self.assertTrue(mock_report.enabled)
        self.assertEqual(mock_report.errors, [])
        self.assertTrue(data_report.enabled)
        self.assertEqual(data_report.errors, [])
        self.assertTrue(reuse_report.enabled)
        self.assertEqual(reuse_report.errors, [])


if __name__ == "__main__":
    unittest.main()
