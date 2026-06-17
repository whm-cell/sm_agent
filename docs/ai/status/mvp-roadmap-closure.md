# MVP Roadmap Closure

更新时间：2026-06-17
阶段：STAGE-05
状态：阶段完成

## 需求与工作流标识

- Requirement IDs：REQ-006
- Workstream IDs：WS-06

## 当前阶段目标

- 将 MVP 已交付能力、release-candidate 验证和 post-MVP 项明确分离。
- 防止下一阶段把非 MVP 的自动安装、自动配置或默认执行能力误认为已承诺范围。

## 当前完成度

- 已完成：MVP 已交付能力清单。
- 已完成：post-MVP 暂停项分类。
- 已完成：release-candidate smoke 与 browser responsive smoke 证据回填。
- 进行中：无。
- 未开始：无。

## 本阶段关键成果

- MVP 已按 `REQ-001..006 / WS-01..06` 完成端到端收口。
- Release smoke 入口已固化为 `pnpm release:smoke`。
- 下一阶段方向被明确拆成 packaging/beta distribution 或安全工具链加固，不再混入 STAGE-05 验收。

## 风险与阻塞

- 用户已选择先进入 post-MVP packaging/beta distribution；该阶段仍不应扩大到 signing/notarization、auto-update、external upload 或自动配置写入。
- 自动安装、自动配置、真实 MCP tool execution 和默认 provider call 仍在 MVP 外。

## MVP 已收口

- Local-first desktop shell、typed IPC、Tauri/SvelteKit/Rust baseline。
- Backend-owned SQLite、settings、sources、catalog、favorites 和 Activity。
- Source adapters、indexing、network gate、cache、stale fallback 和 SSRF/URL deny fixtures。
- Discover、Favorites、Dashboard、Detail metadata UI 和 browser preview fallback。
- Health/version job runner、bounded scheduler、cancel、history、Activity detail 和 Dashboard rollup。
- AI explain material boundary、redaction、prompt boundary、local explanation persistence、Activity/Dashboard risk visibility。
- rdiag-style Z.ai provider profiles、env-first/local credentials key source、explicit provider gate、real adapter skeleton、live smoke harness、provider fail-closed validation。
- STAGE-05 release-candidate smoke：`pnpm release:smoke` 通过；CDP browser responsive smoke 在 1280px 和 390px 视口通过，`scrollWidth == clientWidth`。

## Post-MVP 暂停项

- 自动修改 Claude、Cursor、Codex、VS Code 或其他客户端配置。
- 默认执行 MCP tools、skill scripts、package installs 或任意 shell command。
- 一键安装所有 MCP 客户端或远程包。
- 团队云同步、账号系统、应用商店评论、付费市场或托管 telemetry。
- 真实 MCP initialize/tool execution、streaming provider integration、批量安装/升级工作流。
- macOS 26 SwiftUI 原生版本。
- `cargo clippy -D warnings`、`cargo audit`、`cargo deny`、`gitleaks`、`semgrep` 等候选 release gates；这些仍是 review-required 候选，未纳入当前默认 release smoke。

## 下一阶段重点

1. STAGE-06 先完成本地 unsigned beta package、manifest、checksum、release notes 和 install notes。
2. 若继续 packaging，下一步优先做签名/公证、安装路径、release notes、artifact naming 和回滚策略。
3. 若继续安全加固，先把 clippy/audit/deny/gitleaks/semgrep 逐个纳入可复跑脚本，再处理发现的问题。

## 验收判断

- MVP scope 已按 `REQ-001..006 / WS-01..06` 收口。
- STAGE-05 的 release smoke 与 roadmap closure 已完成。
- Post-MVP 项已明确保持在 MVP 外，不作为当前产品验收缺口。

## Next Best Work Review

- Completed：MVP 已交付能力、release-candidate smoke 和 post-MVP 暂停项分类。
- New evidence：`pnpm release:smoke` 通过；CDP browser responsive smoke 在 1280px 与 390px 视口通过，`scrollWidth == clientWidth`。
- Decision：enter-packaging.
- Next：STAGE-06 生成 local unsigned beta artifact，并在完成后决定 signing/notarization 或安全工具链加固。
- Truth surfaces updated：`working-context`、stage status、MVP checklist、roadmap closure、verification matrix、traceability matrix、requirements index、`docs/ai/index.md`。

## 关联文档

- [MVP Acceptance Checklist](./mvp-acceptance-checklist.md)
- [Stage-05 Status](./stage-05-ai-explain-security-roadmap.md)
- [MCP Browser Verification Matrix](../standards/mcp-browser-verification-matrix.md)
- [需求追踪矩阵](../../requirements/traceability-matrix.md)
