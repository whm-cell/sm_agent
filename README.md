# MCP Skills Browser

`MCP Skills Browser` is a local-first desktop tool for discovering, searching, explaining, favoriting, health-checking, and version-checking MCP servers and Agent Skills.

The MVP scope `REQ-001..006 / WS-01..06 / STAGE-00..05` is complete. The current post-MVP slice is `STAGE-07` signing and notarization readiness: local beta packages exist, and the next boundary is checking whether Developer ID signing and notarytool credentials are available before any signed distribution work.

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

## Product Baseline

The current local-first desktop baseline includes:

- Tauri 2 desktop container with SvelteKit static frontend and Rust-owned SQLite.
- Dashboard / Discover / Favorites / Health & Versions / Activity / Settings workflows.
- Backend-owned sources, catalog cache, favorites, job history, explanations, Activity, and settings.
- Metadata-based AI explain with redaction, provider gates, rdiag-style Z.ai key source handling, and opt-in live smoke harness.
- No shell plugin, no automatic client config writes, no default MCP tool execution, and no default provider call.

Local commands:

```bash
pnpm install
pnpm dev
pnpm check
pnpm build
pnpm release:smoke
pnpm beta:package
pnpm beta:signing:doctor
pnpm tauri build --debug --no-bundle --ci
cargo test --manifest-path src-tauri/Cargo.toml
```

`pnpm beta:package` creates a local unsigned beta artifact under ignored `dist/beta/`. It is intended for trusted beta testing only; signing, notarization, auto-update, external upload, and public installer channels are not included.

`pnpm beta:signing:doctor` checks local signing readiness without contacting Apple services. It reports whether `codesign`, `security`, `notarytool`, a Developer ID Application certificate, and a local notary profile are available.

Current toolchain verified during STAGE-00:

- Node.js `v24.16.0`
- pnpm `11.6.0`
- Rust / Cargo `1.96.0`
- Tauri CLI `2.11.2`
- Svelte `5.56.3`
- SvelteKit `2.65.1`

## Current Work

Current implementation entrypoint:

- [Stage-07 Signing and Notarization Readiness](./docs/ai/status/stage-07-signing-notarization-readiness.md)
- [Stage-07 Handoff](./docs/ai/handoffs/active/stage-07-signing-notarization-readiness.md)

STAGE-07 is post-MVP and currently uses `Requirement IDs: 未绑定` / `Workstream IDs: 未绑定`; it should not be treated as a new normalized requirement unless a future PRD/source document is added.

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
