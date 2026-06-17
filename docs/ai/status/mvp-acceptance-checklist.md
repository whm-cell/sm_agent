# MVP Acceptance Checklist

更新时间：2026-06-17
阶段：STAGE-05
状态：进行中

## 需求与工作流标识

- Requirement IDs：REQ-001, REQ-002, REQ-003, REQ-004, REQ-005, REQ-006
- Workstream IDs：WS-01, WS-02, WS-03, WS-04, WS-05, WS-06

## 当前阶段目标

- 为 MVP closure 建立可审计验收清单。
- 明确通过、部分通过、待通过和未纳入 MVP 的项目。
- 将 fake provider gate、真实 provider adapter、live/offline smoke、release smoke 和路线图收口从已完成能力中分离出来。

## 当前完成度

- 已完成：MVP acceptance checklist 骨架、REQ/WS 绑定、验证方法列和当前状态分类。
- 进行中：STAGE-05 release closure。
- 未开始：最终 release-candidate smoke、路线图收口记录。

## 本阶段关键成果

| Area | REQ / WS | 当前状态 | 验证方法 |
| --- | --- | --- | --- |
| Local-first desktop shell and typed IPC | REQ-001 / WS-01 | 通过 | `pnpm check`、`pnpm build`、`cargo test --manifest-path src-tauri/Cargo.toml` |
| Backend-owned SQLite, settings, sources, catalog, favorites, Activity | REQ-002 / WS-02 | 通过 | storage/settings/source/catalog/favorites/activity Rust fixtures |
| Source adapters, indexing, network gate, cache and stale fallback | REQ-003 / WS-03 | 通过 | adapters/network/source parser fixtures |
| Discover, Favorites, Dashboard and Detail metadata UI | REQ-004 / WS-04 | 通过 | frontend check/build and browser smoke evidence from STAGE-03 |
| Health, version and Activity job detail | REQ-005 / WS-05 | 通过 | jobs/favorites/activity/dashboard fixtures |
| AI material boundary, redaction, prompt boundary and saved local explanation | REQ-006 / WS-06 | 部分通过 | `ai_explain::tests` and frontend check |
| Z.ai provider profile and key source bridge | REQ-006 / WS-06 | 部分通过 | `ai_provider::tests` and Settings UI typecheck |
| Fake provider explain gate | REQ-006 / WS-06 | 部分通过 | `ai_explain::tests` cover explicit `allowProviderCall`, network gate, mapped fake report and no raw provider payload |
| Real external AI provider explain path | REQ-006 / WS-06 | 通过 | adapter skeleton and fake transport response mapping covered; command network side-effect routing implemented; provider error no-save fixture passed; 2026-06-17 opt-in Z.ai live explain smoke passed after JSON object mode, disabled thinking and safe mapper alias handling |
| Provider UX and offline gate | REQ-006 / WS-06 | 通过 | Discover detail shows gate readiness, disabled reason, key source token and last side-effect; network-disabled gate, provider error no-save fixture, transport/offline fail-closed fixture and live command smoke passed |
| MVP privacy/offline controls | REQ-003, REQ-006 / WS-03, WS-06 | 通过 | network boundary fixtures, fake provider gate, adapter error redaction, provider error no-save fixture, transport/offline fail-closed fixture, live explain success path and UI disabled-state polish passed |
| MVP release-candidate verification | REQ-001..006 / WS-01..06 | 待通过 | full product/governance checks, Tauri build smoke and browser smoke pending |
| Roadmap closure | REQ-006 / WS-06 | 待通过 | roadmap note and post-MVP scope classification pending |

## 风险与阻塞

- 真实 provider adapter 已实现 skeleton 并由 fake transport 覆盖；live provider smoke harness 已添加并显式执行，真实 Z.ai live explain 成功路径已通过。
- Release-candidate smoke 不能只依赖 unit/type checks；仍需 Tauri runtime 和 browser responsive smoke。

## 下一阶段重点

- 以本清单为准推进 release smoke。
- 补 release-candidate smoke 入口，把最终通过/未通过记录回写本清单。
- 将 post-MVP 项目从 MVP acceptance 中明确分离到 roadmap closure。

## 验收判断

- Checklist skeleton 已建立，满足“有明确通过/未通过记录”的第一步。
- STAGE-05 仍未完整通过 REQ-006；缺 MVP release smoke 和 roadmap closure。

## 关联文档

- [Stage-05 AI Explain, Security, and Roadmap Closure Status](./stage-05-ai-explain-security-roadmap.md)
- [REQ-006 AI Explain, Security, and Roadmap Closure](../../requirements/normalized/REQ-006-ai-explain-security-roadmap.md)
- [需求追踪矩阵](../../requirements/traceability-matrix.md)
- [MCP Browser Verification Matrix](../standards/mcp-browser-verification-matrix.md)
