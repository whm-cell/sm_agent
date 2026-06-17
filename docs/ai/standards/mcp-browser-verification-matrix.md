# MCP Browser Verification Matrix

更新时间：2026-06-17
状态：project planning standard
Requirement IDs：REQ-001, REQ-002, REQ-003, REQ-004, REQ-005, REQ-006, REQ-007
Workstream IDs：WS-01, WS-02, WS-03, WS-04, WS-05, WS-06, WS-07

## 作用

本矩阵定义 `MCP Skills Browser` 每个阶段的验证入口。STAGE-00 已创建 Tauri/SvelteKit/Rust 业务骨架，后续阶段在此基础上逐步补齐 storage、adapter、job、AI explain、安全检查、post-MVP packaging、search quality 和 Chinese-first i18n。

## Always-On Governance Checks

共享文档或 harness 变更后运行：

```bash
.codex/hooks/run_with_repo_python.sh scripts/check_requirements_shape.py
.codex/hooks/run_with_repo_python.sh scripts/check_ai_governance.py
.codex/hooks/run_with_repo_python.sh scripts/check_context_budget.py
.codex/hooks/run_with_repo_python.sh scripts/check_code_shape.py --all
git diff --check
```

## Product Checks By Stage

| Stage | Required Verification | Status |
| --- | --- | --- |
| STAGE-00 | app skeleton starts; `dashboard_summary()` mock command returns typed response; app shell screenshot/smoke; no shell plugin unless ADR-backed | passed |
| STAGE-01 | SQLite migration repeatability; settings/source/catalog/favorite persistence; future-stage reference tables; settings corrupt fail-closed; redaction unit tests; keyring/reference-only secret storage review | passed |
| STAGE-02 | adapter parse tests; local skill scan fixture; duplicate sync and GitHub duplicate-upsert fixtures; custom JSON invalid fixture; Official/GitHub bounded parser fixtures; custom JSON / Official Registry / GitHub Repository fetch/cache/TTL/stale/force-refresh fake transport fixtures; offline cache search; Discover sync/search/detail/favorite/filter/sort/refresh bridge smoke; responsive layout smoke; SSRF/URL fixtures; stale fallback age summary test | passed |
| STAGE-03 | frontend search/filter/favorite smoke; keyboard/drawer behavior; Favorites note/tag persistence; JSON import/export; Dashboard cached data; detail metadata insights; screenshot review; no raw HTML/external fetch/tracking audit | passed |
| STAGE-04 | JobRunner event tests; cancellation tests; bounded scheduler tests; duplicate job behavior; event output cap; health/version fake adapter tests; `activity_get(job_id)` detail tests; Favorites latest health/version snapshot tests; `jobs_history` item history tests | passed |
| STAGE-05 | AI explain redaction tests; prompt-boundary tests; risk scanner fixtures; provider key not returned to frontend; rdiag-style provider profile/key source fixtures; material-only local explanation persistence; fake/real provider adapter fixtures; provider error fail-closed fixture; provider UX/offline gate; Activity visibility; Dashboard risk summary; MVP acceptance checklist; explicit live provider smoke; release-candidate smoke | passed; provider-free material boundary, local persistence, Activity detail, Dashboard risk summary, provider key source status, MVP checklist, fake provider gate, real adapter fake-transport tests, provider error no-save fixture, transport/offline fail-closed fixture, provider UX gate, live smoke harness, Z.ai live explain success smoke, release smoke and roadmap closure passed |
| STAGE-06 | `pnpm beta:package`; generated macOS `.app` tarball; manifest with source commit/dirty marker/bundle digest; SHA-256 checksum; install notes; release notes; no signing/notarization/upload/client config write | passed; post-MVP `未绑定` local unsigned beta package generated under ignored `dist/beta/` |
| STAGE-07 | `pnpm beta:signing:doctor`; manifest `signature` / `notarization` metadata; ad-hoc vs Developer ID signed distinction; no upload/no notarization default path | passed readiness implementation; blocked on local Developer ID Application certificate and notary profile |
| STAGE-08 | `catalog_search` ranking contract tests; skill metadata enrichment fixtures; Open Skills metadata source fake fixtures; fixed search-quality corpus; rank reason DTO/UI smoke; Discover favorite/AI material bridge regression; no `npx skills find` / install / shell / provider default ranking | passed; implementation and `pnpm release:smoke` closure verified |
| STAGE-09 | settings locale migration/default `zh-CN`; typed IPC DTO; frontend message catalog; core UI Chinese copy; frontend mapping for known local product messages; responsive smoke; Settings `en-US` fallback smoke; no external translation/provider/default metadata translation | passed |

## Planned Command Families

STAGE-00 已落地命令：

- Frontend typecheck：`pnpm check`
- Frontend static build：`pnpm build`
- Rust check：`cargo check --manifest-path src-tauri/Cargo.toml`
- Rust unit tests：`cargo test --manifest-path src-tauri/Cargo.toml`
- Tauri build smoke：`pnpm tauri build --debug --no-bundle --ci`
- Browser smoke：open `http://127.0.0.1:5173/` and verify nav, empty states, security boundary, Activity drawer, and zero console errors.

STAGE-01 已落地命令：

- Settings/storage tests：`cargo test --manifest-path src-tauri/Cargo.toml`
- Settings browser smoke：open `http://127.0.0.1:5173/`, navigate to Settings, verify storage summary/default fail-closed settings/save fallback, and zero console errors.
- Sources/redaction tests：`cargo test --manifest-path src-tauri/Cargo.toml`
- Sources browser smoke：open `http://127.0.0.1:5173/`, navigate to Discover, verify Sources panel, seed defaults, create custom JSON source in browser preview fallback, and zero console errors.
- Catalog/favorites/activity tests：`cargo test --manifest-path src-tauri/Cargo.toml`
- Favorites browser smoke：open `http://127.0.0.1:5173/`, navigate to Favorites, seed sample catalog, save favorite, verify Activity drawer includes `catalog_seeded` and `favorite_saved`, and zero console errors.
- Future-stage reference table tests：`cargo test --manifest-path src-tauri/Cargo.toml storage::tests::future_stage_tables_reference_catalog_items`
- Corrupt settings fixture：`cargo test --manifest-path src-tauri/Cargo.toml settings::tests::corrupt_settings_row_fails_closed_from_real_database_fixture`
- Secret storage review：[ADR-003 Reference-Only Secret Storage Boundary](../adr/ADR-003-reference-only-secret-storage-boundary.md)

后续计划命令：

- STAGE-02 首切片 tests：`cargo test --manifest-path src-tauri/Cargo.toml adapters::tests`
- STAGE-02 source parser tests：`cargo test --manifest-path src-tauri/Cargo.toml source_parsers::tests`
- STAGE-02 URL/SSRF tests：`cargo test --manifest-path src-tauri/Cargo.toml network::tests`
- STAGE-02 network source tests：`cargo test --manifest-path src-tauri/Cargo.toml adapters::tests` and `cargo test --manifest-path src-tauri/Cargo.toml network::tests`; coverage includes custom JSON / Official Registry / GitHub Repository Settings/source network gates, URL normalization, bounded fetch/cache, TTL fresh reuse, typed force-refresh revalidation, expired conditional revalidation, stale fallback age summary, redirect recheck and response cap.
- STAGE-02 Discover browser smoke：open `http://127.0.0.1:5173/`, navigate to Discover, verify Sources panel, Catalog Search, detail panel, favorite/remove bridge, favorite/source-kind/metadata-key filters, sort control, network-capable source Refresh entry, Seed defaults, Search, backend-required sync error in browser preview, and no horizontal overflow at default 1280px and 390px viewport.
- STAGE-03 Favorites note/tag tests：`cargo test --manifest-path src-tauri/Cargo.toml favorites::tests` covers favorite CRUD, validation, secret rejection and SQLite reopen persistence for note/tags.
- STAGE-03 Favorites note/tag browser smoke：open `http://127.0.0.1:5173/`, navigate to Favorites, seed sample catalog, save favorite with note/tags, edit saved favorite metadata, edit same favorite from Discover detail drawer, verify state sync, and check no horizontal overflow at 1280px and 390px viewport.
- STAGE-03 Favorites JSON tests：`cargo test --manifest-path src-tauri/Cargo.toml favorites::tests` covers export/import payload schema, import create/update, duplicate skip, missing catalog skip and secret-like note rejection.
- STAGE-03 Favorites JSON browser smoke：open `http://127.0.0.1:5173/`, navigate to Favorites, seed sample catalog, save favorite, export JSON, remove favorite, import the exported payload, verify import summary and Activity, and check no horizontal overflow at 1280px and 390px viewport.
- STAGE-03 Dashboard cached summary tests：`cargo test --manifest-path src-tauri/Cargo.toml dashboard::tests` covers empty local cache and seeded sources/catalog/favorites/activity summary without network/job execution.
- STAGE-03 Dashboard browser smoke：open `http://127.0.0.1:5173/`, verify Dashboard local cache metrics, seed sample catalog/favorite through Favorites, reload Dashboard summary, and check no horizontal overflow at 1280px and 390px viewport.
- STAGE-03 Detail insight tests：`cargo test --manifest-path src-tauri/Cargo.toml catalog::tests` covers capability/provenance/safety metadata summary and redaction of secret-like metadata.
- STAGE-03 Detail browser smoke：open `http://127.0.0.1:5173/`, seed sample catalog, navigate to Discover, open a detail drawer, verify Skill/Capability summary, capabilities, provenance, metadata keys and Safety Boundary, and check no horizontal overflow at 1280px and 390px viewport.
- STAGE-04 local job tests：`cargo test --manifest-path src-tauri/Cargo.toml jobs::tests` covers health/version typed event transcript, Tauri stream payload shape, result persistence, Activity write, partial batch, bounded scheduler windows, item-boundary running cancellation, cancel data path, path-like id rejection, `activity_get` job detail, `jobs_history` item history and Dashboard rollups.
- STAGE-04 Favorites status linkage tests：`cargo test --manifest-path src-tauri/Cargo.toml favorites::tests` covers latest health/version snapshot hydration for Favorites without job rerun or network fetch.
- STAGE-04 activity tests：`cargo test --manifest-path src-tauri/Cargo.toml activity::tests` covers Activity redaction and safe `jobId` summary exposure.
- STAGE-04 frontend checks：`pnpm check` and `pnpm build` cover Health & Versions panel, Activity job detail UI, Dashboard health/version rollup DTOs, Favorites health/version status filters, item history UI and browser-preview fallback.
- STAGE-05 material boundary tests：`cargo test --manifest-path src-tauri/Cargo.toml ai_explain::tests` covers provider-free `ai_explain_material`, token/env-like redaction, home path redaction, prompt-boundary handling for instruction-like metadata, provider disabled state and latest local health/version result material.
- STAGE-05 local explanation persistence tests：`cargo test --manifest-path src-tauri/Cargo.toml ai_explain::tests` covers disabled fail-closed behavior for write commands, provider-free material-only explanation persistence, Activity job detail for `aiExplain`, saved explanation retrieval, redaction, and Dashboard AI risk rollup.
- STAGE-05 provider key source tests：`cargo test --manifest-path src-tauri/Cargo.toml ai_provider::tests` covers rdiag-style Z.ai provider profiles, credentials missing/file roundtrip, status not leaking key value and Unix `0700/0600` permissions.
- STAGE-05 fake provider gate tests：`cargo test --manifest-path src-tauri/Cargo.toml ai_explain::tests` covers explicit `allowProviderCall=true`, network enabled gate, provider key configured gate, mapped fake-provider report, `fake-provider-local` provider ref, Activity transcript metadata, redaction and no raw provider payload persistence.
- STAGE-05 real provider adapter tests：`cargo test --manifest-path src-tauri/Cargo.toml ai_provider::tests` and `cargo test --manifest-path src-tauri/Cargo.toml ai_explain::tests` cover OpenAI-compatible request shape, safe HTTP status/body mapping, no key/raw body error leakage, real provider ref persistence, provider error no-save behavior, and raw provider payload non-persistence through fake transport. Tauri command `network` side-effect routing is implemented.
- STAGE-05 provider fail-closed tests：`cargo test --manifest-path src-tauri/Cargo.toml ai_provider::tests` covers provider 429/auth status user-facing messages without raw body/key leakage; `cargo test --manifest-path src-tauri/Cargo.toml ai_explain::tests::ai_explain_real_provider_transport_failure_fails_closed_without_saving_payload` covers offline/transport failure no-save behavior.
- STAGE-05 explicit live provider smoke：`MCP_SKILLS_BROWSER_RUN_ZAI_LIVE_SMOKE=1 cargo test --manifest-path src-tauri/Cargo.toml ai_provider::tests::provider_live_zai_short_probe_with_reqwest_transport -- --ignored --nocapture` and `MCP_SKILLS_BROWSER_RUN_ZAI_LIVE_SMOKE=1 cargo test --manifest-path src-tauri/Cargo.toml ai_explain::tests::ai_explain_live_zai_provider_smoke_maps_response_without_raw_payload -- --ignored --nocapture` require local `ZAI_API_KEY` and external network, are ignored by default, and must not print key values. 2026-06-17 runs passed after adding JSON object mode, `thinking.type=disabled`, bounded token budget and safe mapper alias handling.
- STAGE-05 frontend checks：`pnpm check` covers AI material/explanation/provider DTO/API/store, Discover detail safe preview/saved explanation display, Settings provider key source UI, provider gate readiness/disabled-state UI, fake provider browser-preview fallback and Dashboard AI risk summary.
- STAGE-05 MVP acceptance checklist：`docs/ai/status/mvp-acceptance-checklist.md` tracks `REQ-001..006 / WS-01..06` pass/partial/pending state and release-candidate smoke gaps.
- STAGE-05 release-candidate smoke：`pnpm release:smoke` runs default local/offline-safe product checks, Tauri debug build smoke, governance checks, whitespace and secret scan. Browser responsive evidence is captured with local static build + Chrome DevTools Protocol at 1280px and 390px; both viewports passed with `scrollWidth == clientWidth`.
- STAGE-06 local beta package：`pnpm beta:package` runs `pnpm release:smoke`, builds an unsigned debug macOS `.app` bundle with a Tauri config override, and writes tarball/checksum/manifest/release notes/install notes under ignored `dist/beta/`. 2026-06-17 passed; artifact `dist/beta/mcp-skills-browser-0.0.0-local-beta-20260617T062118Z.tar.gz`.
- STAGE-07 signing readiness：`pnpm beta:signing:doctor` checks local `codesign`, `security`, `xcrun notarytool`, Developer ID Application identity and notary profile without contacting Apple services. `python3 scripts/package_beta_distribution.py --skip-smoke` verifies manifest signature metadata; 2026-06-17 evidence shows `signature.status=ad-hoc`, `distributionSigned=false`, `notarization.status=not-notarized`, `signingReady=false` and `notarizationReady=false`.
- STAGE-08 skill-aware search and ranking：first implementation runs `cargo test --manifest-path src-tauri/Cargo.toml catalog::tests` for ranking contract/search-quality fixtures and `cargo test --manifest-path src-tauri/Cargo.toml adapters::tests` for enriched skill material parsing. Open Skills metadata source implementation adds fake response fixtures, cache fallback, auth missing fail-closed, quality-signal mapping, and URL/SSRF boundary coverage through `source_parsers::tests`, `sources::tests`, `adapters::tests`, and `network::tests`. Closure adds `pnpm check`, `pnpm build`, `pnpm release:smoke`, and browser smoke for Discover queries such as browser automation, design review, pdf extract, and github pr comments, including detail/favorite/AI material regression.
- STAGE-09 Chinese-first i18n：implementation runs `cargo test --manifest-path src-tauri/Cargo.toml settings::tests` for locale defaults/update/reset/migration, then `cargo test --manifest-path src-tauri/Cargo.toml`, `pnpm check`, `pnpm build`, requirements/governance/context/code-shape checks, 1280px/390px Chinese UI smoke for Dashboard/Discover/Favorites/Health/Settings, and Settings `en-US` fallback smoke.
- Rust clippy with warnings denied when stable
- storage/settings migration smoke
- adapter/indexing fixtures
- job streaming/cancellation tests
- AI redaction fixtures
- security/static boundary checks

## Security Checks

产品安全检查候选：

- frontend external `fetch()` boundary
- frontend raw HTML / `innerHTML` / `eval` boundary
- third-party analytics/font/script boundary
- Tauri plugin/capability allowlist
- Tauri command side-effect registry
- IPC DTO camelCase / typed error shape
- URL scheme allowlist
- SSRF denylist fixtures
- env/secret redaction fixtures
- settings corrupt fail-closed fixture
- keyring/reference-only secret storage review
- rdiag-style AI provider local credentials fixture
- Activity event output cap fixture
- AI explain input material redaction
- Activity log safe-output fixtures

这些检查先作为 review-required；有真实样本、误报率和修复路径后再评估 blocking。

## Release-Candidate Checks

Release 前候选命令：

- `cargo test`
- `cargo clippy -- -D warnings`
- `cargo audit`
- `cargo deny check`
- `npm audit` or package-manager equivalent
- `gitleaks detect`
- `semgrep` with project rules
- Tauri build smoke
- browser/screenshot smoke

这些命令需要等 STAGE-00 骨架和 package manager 确定后再写成真实脚本。

## 关联文档

- [MCP Browser Backend API Contract](./mcp-browser-backend-api-contract.md)
- [MCP Browser Frontend System](./mcp-browser-frontend-system.md)
- [MCP Browser Network Boundary](../security/mcp-browser-network-boundary.md)
- [需求追踪矩阵](../../requirements/traceability-matrix.md)
