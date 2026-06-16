# MCP Skills Browser

`MCP Skills Browser` is a local-first desktop tool for discovering, searching, explaining, favoriting, health-checking, and version-checking MCP servers and Agent Skills.

This repository has completed `STAGE-00` and `STAGE-01`: harness initialization, the first product skeleton, backend-owned SQLite, settings commands, local `sources_*` registry commands, sample catalog commands, favorites CRUD, future-stage reference tables, safe Activity writes, a real corrupt settings fail-closed fixture, and the ADR-003 reference-only secret boundary. `STAGE-02` is in progress with backend-owned source adapter/indexing foundations, custom JSON `https` fetch + stale cache, and the first Discover sync/search control surface.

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

## Product Skeleton

The initial app shell is intentionally narrow:

- Tauri 2 desktop container with SvelteKit static frontend.
- Dashboard / Discover / Favorites / Health & Versions / Activity / Settings navigation.
- Read-only `dashboard_summary()` Rust command using the shared response/error boundary.
- No shell plugin, no external frontend fetch, no MCP tool execution, and no automatic client config writes.

Local commands:

```bash
pnpm install
pnpm dev
pnpm check
pnpm build
pnpm tauri build --debug --no-bundle --ci
cargo test --manifest-path src-tauri/Cargo.toml
```

Current toolchain verified during STAGE-00:

- Node.js `v24.16.0`
- pnpm `11.6.0`
- Rust / Cargo `1.96.0`
- Tauri CLI `2.11.2`
- Svelte `5.56.3`
- SvelteKit `2.65.1`

## Current Work

Current implementation entrypoint:

- [REQ-003 Source Adapters and Indexing](./docs/requirements/normalized/REQ-003-source-adapters-and-indexing.md)
- [WS-03 Source Adapters and Indexing](./docs/requirements/workstreams/WS-03-source-adapters-and-indexing.md)

Current STAGE-02 work has backend-owned source adapter/indexing foundations: local `SKILL.md` sync, local custom JSON file parse, custom JSON `https` fetch + stale cache, cached `catalog_search/catalog_get`, `sources_sync`, URL/SSRF deny fixtures, and Discover source sync/search UI with user-facing error display. Official Registry and GitHub adapters remain review-gated.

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
