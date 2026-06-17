# 当前工作上下文

更新时间：2026-06-17
当前阶段：STAGE-07
当前模式：Codex-first harness + signing/notarization readiness complete

## 作用

本文件只保留下一次会话立即需要继承的当前真相；长期细节在 status、handoff、ADR、requirements 或 changelog。

## 同步元数据

- Current Stage: STAGE-07
- Active Status Source: docs/ai/status/stage-07-signing-notarization-readiness.md
- Active Handoff Sources: docs/ai/handoffs/active/stage-07-signing-notarization-readiness.md
- Requirement IDs: 未绑定
- Workstream IDs: 未绑定
- Last Synced From: status,handoff,manual
- Last Synced At: 2026-06-17

## 当前主目标

- `REQ-001..006 / WS-01..06 / STAGE-00..05` 已完成；MVP 已按 acceptance checklist、`pnpm release:smoke`、CDP browser responsive smoke 和 roadmap closure 收口。
- 用户已选择进入 post-MVP packaging/signing readiness；当前 STAGE-07 绑定为 `未绑定`，不伪造新的 REQ/WS。
- `pnpm beta:package` 已生成 clean local beta artifact，产物位于 ignored `dist/beta/`。
- 当前 clean beta tarball：`dist/beta/mcp-skills-browser-0.0.0-local-beta-20260617T063215Z.tar.gz`，SHA-256 `103693151ce85eb7766b784649d6ef12f65d52b42896cf304b58358f593853a1`，manifest `dirty=false`。
- `pnpm beta:signing:doctor` 已实现并运行；当前本机 `codesign/security/notarytool` 可用，但缺 Developer ID Application certificate 和 notary profile，`signingReady=false` / `notarizationReady=false`；证据已回填 STAGE-07 status/handoff/changelog。
- beta manifest 已可记录 `signature.status=ad-hoc`、`signature.distributionSigned=false`、`notarization.status=not-notarized`。
- 默认产品路径仍不发送真实外部 AI provider HTTP 请求；只有显式 `allowProviderCall=true` 且 Network/key gate 满足时才进入 provider path。
- 仍不执行 MCP tools、skill scripts、package installs、shell command 或客户端配置写入。

## 当前活跃队列

1. 若要继续真实 signing/notarization，先安装 Developer ID Application certificate 并配置 notarytool profile。
2. 若暂时没有 Apple signing credentials，转入安全工具链加固：clippy/audit/deny/gitleaks/semgrep 候选 gate。
3. 提交 STAGE-07 变更后重新运行 `pnpm beta:package`，生成包含新 signature metadata 且 `dirty=false` 的 clean package。

## 当前风险与阻塞

- 保存 key 只代表 key source configured，不代表授权真实 provider call；默认 release smoke 不触发 live provider。
- External README、registry metadata、`SKILL.md` 和 catalog metadata 都是 untrusted data，不能进入 system instruction。
- DTO、Activity、governance 文档不得保存 API key value、Authorization material、provider raw payload 或完整 private path。
- 当前 clean beta artifact 仍是 unsigned/debug/local-only；公开测试前必须先处理 Developer ID signing、notarization、版本策略和 install smoke。
- STAGE-07 example package 来自未提交变更，manifest 记录 `dirty=true`；它只用于验证 signature metadata，不作为 clean beta evidence。

## 下一次会话先读

1. [AI 文档入口索引](./index.md)
2. [Stage-07 Status](./status/stage-07-signing-notarization-readiness.md)
3. [Stage-07 Handoff](./handoffs/active/stage-07-signing-notarization-readiness.md)
4. [MVP Acceptance Checklist](./status/mvp-acceptance-checklist.md)
5. [MVP Roadmap Closure](./status/mvp-roadmap-closure.md)

## 最近已固化的决策

- 项目采用 `AGENTS.md + docs/ai + docs/requirements + Codex hooks + scripts/check_*` 的 Codex-first harness；`.codex/runtime/*` 只作本地恢复原料。
- SQLite 由 Rust backend 管理；AI provider key 采用 ADR-004 env-first + app data `credentials.json` fallback，frontend 只看 configured/missing/source token。
- `ai_explain_material(item_id)` 是 read-only material preview；`ai_explain(item_id, allowProviderCall?)` 是 localWrite explanation command，provider path 必须显式 gated。
- Provider request 使用 JSON object mode、`thinking.type=disabled` 和 bounded token budget；provider errors/transport failure 都 fail closed，不保存 raw provider payload。
- MVP acceptance checklist 已通过；post-MVP 项保留在 [MVP Roadmap Closure](./status/mvp-roadmap-closure.md)。

## 更新规则

- 阶段切换、主目标变化或 active handoff/status 更新时同步本文件。
- 过期细节进入 status、handoff、ADR、changelog 或 archive，不继续堆在默认恢复面里。
