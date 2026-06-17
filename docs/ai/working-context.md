# 当前工作上下文

更新时间：2026-06-17
当前阶段：STAGE-06
当前模式：Codex-first harness + local unsigned beta packaging complete

## 作用

本文件只保留下一次会话立即需要继承的当前真相；长期细节在 status、handoff、ADR、requirements 或 changelog。

## 同步元数据

- Current Stage: STAGE-06
- Active Status Source: docs/ai/status/stage-06-packaging-beta-distribution.md
- Active Handoff Sources: docs/ai/handoffs/active/stage-06-packaging-beta-distribution.md
- Requirement IDs: 未绑定
- Workstream IDs: 未绑定
- Last Synced From: status,handoff,manual
- Last Synced At: 2026-06-17

## 当前主目标

- `REQ-001..006 / WS-01..06 / STAGE-00..05` 已完成；MVP 已按 acceptance checklist、`pnpm release:smoke`、CDP browser responsive smoke 和 roadmap closure 收口。
- 用户已选择进入 post-MVP packaging/beta distribution；当前 STAGE-06 绑定为 `未绑定`，不伪造新的 REQ/WS。
- `pnpm beta:package` 已生成本地 unsigned macOS beta artifact、manifest、release notes、install notes 和 checksum；产物证据已回填 STAGE-06 status/handoff/changelog，产物位于 ignored `dist/beta/`。
- 当前 beta tarball：`dist/beta/mcp-skills-browser-0.0.0-local-beta-20260617T062118Z.tar.gz`，SHA-256 `c0ad2ccb985d88cc30ecae5c0126fb56e97a720d0e9ae16ee09ddc7b4e3ae65d`。
- 默认产品路径仍不发送真实外部 AI provider HTTP 请求；只有显式 `allowProviderCall=true` 且 Network/key gate 满足时才进入 provider path。
- 仍不执行 MCP tools、skill scripts、package installs、shell command 或客户端配置写入。

## 当前活跃队列

1. 若继续 packaging，先做 signing/notarization 决策和 beta install smoke。
2. 若继续安全加固，先把 clippy/audit/deny/gitleaks/semgrep 候选 gate 拆成单独可复跑脚本。
3. 提交前重新运行 `pnpm beta:package` 或至少 `pnpm release:smoke`，确保 dirty-tree 状态已被新产物刷新。

## 当前风险与阻塞

- 保存 key 只代表 key source configured，不代表授权真实 provider call；默认 release smoke 不触发 live provider。
- External README、registry metadata、`SKILL.md` 和 catalog metadata 都是 untrusted data，不能进入 system instruction。
- DTO、Activity、governance 文档不得保存 API key value、Authorization material、provider raw payload 或完整 private path。
- 当前 beta artifact 是 unsigned/debug/local-only，manifest 记录 `dirty=true`；公开测试前必须先 commit、重新打包并处理 signing/notarization、版本策略和 install smoke。

## 下一次会话先读

1. [AI 文档入口索引](./index.md)
2. [Stage-06 Status](./status/stage-06-packaging-beta-distribution.md)
3. [Stage-06 Handoff](./handoffs/active/stage-06-packaging-beta-distribution.md)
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
