# MCP Skills Browser

`MCP Skills Browser` is a local-first desktop tool for discovering, searching, explaining, favoriting, health-checking, and version-checking MCP servers and Agent Skills.

This repository is currently at `STAGE-00`: harness initialization and product skeleton planning. The Codex-first harness is already initialized, and the local PRD has been normalized into `REQDOC-001`, `REQ-001..006`, and `WS-01..06`.

## Harness Entrypoints

- Project rules: [AGENTS.md](./AGENTS.md)
- AI context router: [docs/ai/index.md](./docs/ai/index.md)
- Current working context: [docs/ai/working-context.md](./docs/ai/working-context.md)
- Requirements index: [docs/requirements/index.md](./docs/requirements/index.md)
- Traceability matrix: [docs/requirements/traceability-matrix.md](./docs/requirements/traceability-matrix.md)

## Source Requirements

- Original PRD: [01原始需求文档/01-prd.md](./01原始需求文档/01-prd.md)
- Stage split docs: [02阶段拆分](./02阶段拆分)
- Canonical source summary: [REQDOC-001](./docs/requirements/source/REQDOC-001-mcp-skills-browser-prd.md)

## Current Work

Current implementation entrypoint:

- [REQ-001 Product Scope and Architecture](./docs/requirements/normalized/REQ-001-product-scope-and-architecture.md)
- [WS-01 Product Scope and Architecture](./docs/requirements/workstreams/WS-01-product-scope-and-architecture.md)

Next step: create the Tauri 2 + SvelteKit/Svelte 5 + Rust Tauri commands product skeleton, including main navigation, empty states, typed command grouping, and a read-only `dashboard_summary()` mock command.

## Local Harness Checks

```bash
.codex/hooks/run_with_repo_python.sh scripts/check_requirements_shape.py
.codex/hooks/run_with_repo_python.sh scripts/check_ai_governance.py
.codex/hooks/run_with_repo_python.sh scripts/check_context_budget.py
.codex/hooks/run_with_repo_python.sh scripts/check_code_shape.py --all
.codex/.venv/bin/python -m ruff check .codex/hooks scripts tests
git diff --check
```

Git hooks are configured with:

```bash
git config core.hooksPath .githooks
```

Runtime artifacts under `.codex/runtime/*` are local recovery material only. Shared project truth belongs in `docs/ai/*` and `docs/requirements/*`.
