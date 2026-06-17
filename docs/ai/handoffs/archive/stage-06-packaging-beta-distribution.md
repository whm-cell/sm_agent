# Stage-06 Packaging and Beta Distribution Handoff

更新时间：2026-06-17
阶段：STAGE-06
任务：post-mvp-packaging-beta-distribution
状态：阶段完成

## 需求与工作流标识

- Requirement IDs：未绑定
- Workstream IDs：未绑定

## 本任务目标

- 在 STAGE-05 MVP release closure 之后，建立本地 beta 分发切片。
- 复用 `pnpm release:smoke` 作为打包前置验证，不把 live provider smoke 纳入默认路径。
- 生成 macOS `.app` beta tarball、manifest、release notes、install notes 和 checksum。
- 保持 post-MVP scope：不签名、不公证、不上传、不自动更新、不写客户端配置。

## 已完成内容

- 用户已选择从 roadmap closure 进入 packaging/beta distribution。
- 新增 `pnpm beta:package` package script。
- 新增 `scripts/package_beta_distribution.py`，默认先运行 `pnpm release:smoke`，然后通过 Tauri config override 构建 unsigned debug `.app` bundle。
- package script 会输出到 ignored `dist/beta/`，并在 manifest 中记录 source commit、dirty-tree marker、bundle digest、stage、channel、unsigned/notarized 状态和验证命令。
- 已运行 `pnpm beta:package` 并生成 local beta tarball、checksum、manifest、release notes 和 install notes。
- Clean 产物：`dist/beta/mcp-skills-browser-0.0.0-local-beta-20260617T063215Z.tar.gz`
- SHA-256：`103693151ce85eb7766b784649d6ef12f65d52b42896cf304b58358f593853a1`
- Capture log：`.codex/runtime/tool-outputs/20260617T063214Z-stage06-beta-package-clean.log`
- Install smoke log：`.codex/runtime/tool-outputs/20260617T063430Z-stage06-beta-install-smoke-clean.log`

## 修改文件

- `scripts/package_beta_distribution.py`
- `package.json`
- `README.md`
- `docs/ai/status/stage-06-packaging-beta-distribution.md`
- `docs/ai/handoffs/active/stage-06-packaging-beta-distribution.md`
- `docs/ai/changelog/2026-06-17-stage-06-packaging-beta-distribution.md`
- `docs/ai/index.md`
- `docs/ai/working-context.md`
- `docs/ai/plan.md`
- `docs/ai/standards/mcp-browser-verification-matrix.md`
- `docs/ai/status/mvp-roadmap-closure.md`

## 关键实现决策

- 不修改 `src-tauri/tauri.conf.json` 的默认 `bundle.active=false`；beta 脚本用一次性 `--config` 覆盖开启 bundle。
- 使用 unsigned debug `.app` 作为 local beta artifact，先满足本地测试者分发，不冒充 production release。
- `dist/` 已被 `.gitignore` 忽略；本地 beta artifacts 不进入共享项目真相，manifest/checksum 路径在 status/changelog 中记录。
- 当前需求绑定为 `未绑定`；这是 post-MVP 用户选择的分发切片，不伪造 `REQ-007`。
- 提交后重新生成 clean beta artifact，manifest 记录 commit `36505e2` 且 `dirty=false`。

## 行为护栏摘要

- Scope Boundary：不做 signing/notarization、DMG/installer、auto-update、external upload、client config write、MCP tool execution、skill script execution 或默认 provider call。
- Success Criteria：`pnpm beta:package` 成功生成 tarball、checksum 和 manifest；`pnpm release:smoke` 作为前置检查通过；governance/context/code-shape/diff checks 通过。
- Verification：`pnpm beta:package` 通过；该命令内置 `pnpm release:smoke`，覆盖 Rust fmt/tests、frontend check/build、Tauri debug build smoke、requirements/governance/context/code-shape/diff checks 和 secret scan。

## 尚未尝试但建议的路线

- signing/notarization 决策 ADR：证书来源、Apple Team、notarytool、stapling、失败回滚。
- beta install smoke：解压 tarball、校验 checksum、打开 `.app`、验证本地 DB/settings/source discovery 基础路径。
- release channel policy：命名、版本号、changelog 模板、dirty-tree 禁止策略、外部 upload gate。

## 已验证有效的路线

- 复用 `pnpm release:smoke` 作为 beta packaging 前置验证，避免复制 release gate。
- 使用 Tauri `--config` 一次性开启 bundle，保持默认 `tauri.conf.json` 的 no-bundle smoke 语义不变。
- 将 beta artifacts 输出到 ignored `dist/beta/`，共享真相只记录 manifest/checksum 路径和验证结论。
- `--no-sign --bundles app` 可生成本地 unsigned macOS `.app` bundle；外层 tarball/checksum 由 packaging script 生成。

## 已验证无效的路线

- 不应把 signing/notarization、external upload 或 auto-update 混入当前本地 beta packaging 首切片。
- 不应为 post-MVP packaging 临时伪造 `REQ-007`；没有新需求源时保持 `未绑定`。

## 当前未完成项

- signing/notarization 未开始。
- beta install smoke 未开始。
- release channel policy 未开始。

## Next Best Work Review

- Completed：STAGE-06 local unsigned beta packaging 已完成，tarball/checksum/manifest/capture log 已记录。
- New evidence：`pnpm beta:package` 通过，产物位于 ignored `dist/beta/`。
- Decision：stage-complete.
- Next：决定是否进入 signing/notarization + beta install smoke，或转入安全工具链加固。
- Truth surfaces updated：`working-context`、stage status、stage handoff、verification matrix、README、`docs/ai/index.md`。

## 已知风险与注意事项

- unsigned app 只适合本机或可信 beta 测试；公开分发前必须先处理 Apple signing/notarization。
- STAGE-05 release closure 与 STAGE-06 packaging 变更已提交为 `36505e2`；如果继续修改 signing/package 逻辑，应再次 commit 并重新打 clean beta package。
- beta package 不改变 AI provider 的默认显式 gate；真实 Z.ai live smoke 仍是 ignored/opt-in。

## 下一位 Agent 的第一步动作

不要扩大当前 local beta packaging。下一步若继续 packaging，先做 signing/notarization 决策和 beta install smoke；若继续安全加固，先拆 clippy/audit/deny/gitleaks/semgrep 候选 gate。
