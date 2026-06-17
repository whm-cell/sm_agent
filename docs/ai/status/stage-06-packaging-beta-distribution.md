# Stage-06 Packaging and Beta Distribution Status

更新时间：2026-06-17
阶段：STAGE-06
状态：阶段完成（local unsigned beta packaging）

## 需求与工作流标识

- Requirement IDs：未绑定
- Workstream IDs：未绑定

## 当前阶段目标

- 将 MVP release-candidate smoke 之后的本地 beta 分发流程固化为可复跑脚本。
- 生成 unsigned、not-notarized 的 macOS `.app` beta tarball、manifest 和 SHA-256 checksum。
- 明确 packaging/beta distribution 仍不包含签名、公证、自动更新、外部上传或安装器渠道。

## 当前完成度

- 已完成：`pnpm beta:package` 脚本入口已接入。
- 已完成：beta package manifest、install notes 和 release notes 生成模型已定义。
- 已完成：实际 beta package 产物生成和验证。
- 未开始：签名、公证、DMG/installer、auto-update channel、外部 release upload。

## 本阶段关键成果

- 新增 `scripts/package_beta_distribution.py`，默认先运行 `pnpm release:smoke`，再用 Tauri 一次性 config override 构建 unsigned debug macOS `.app` bundle。
- beta package 输出到 ignored `dist/beta/`，保留本地分发产物但不进入版本库共享真相。
- manifest 记录 source commit、dirty-tree marker、bundle digest、stage、channel、unsigned/notarized 状态和验证命令。

## 产物证据

- Clean tarball：`dist/beta/mcp-skills-browser-0.0.0-local-beta-20260617T063215Z.tar.gz`（约 11 MB）
- Checksum：`dist/beta/mcp-skills-browser-0.0.0-local-beta-20260617T063215Z.tar.gz.sha256`
- Manifest：`dist/beta/mcp-skills-browser-0.0.0-local-beta-20260617T063215Z/manifest.json`
- Capture log：`.codex/runtime/tool-outputs/20260617T063214Z-stage06-beta-package-clean.log`
- Install smoke log：`.codex/runtime/tool-outputs/20260617T063430Z-stage06-beta-install-smoke-clean.log`
- SHA-256：`103693151ce85eb7766b784649d6ef12f65d52b42896cf304b58358f593853a1`
- Manifest source：commit `36505e2`, `dirty=false`。

## 风险与阻塞

- 当前 beta artifact 是本地 unsigned debug build；macOS Gatekeeper 可能阻止直接打开，不能当作公开发布包。
- Clean beta artifact 已在 commit `36505e2` 后重新生成，manifest 记录 `dirty=false`。
- 本阶段不启用真实 provider call，不上传 release，不写客户端配置，不执行 MCP tools、skill scripts、package installs 或 arbitrary shell。

## 下一阶段重点

1. 若用户要给外部测试者使用，下一步先做 signing/notarization 方案和 beta install smoke。
2. 若要提升 release gate，先把 clippy/audit/deny/gitleaks/semgrep 候选 gate 拆成单独可复跑脚本。
3. 若要公开发布，再单独设计 DMG/installer、auto-update channel 和 external upload gate。

## 验收判断

- 已通过：`pnpm beta:package` 生成本地 beta artifact、checksum 和 manifest。
- 已通过：`pnpm release:smoke` 作为 packaging 前置检查。
- 已通过：governance/context/code-shape/diff checks 在 `pnpm release:smoke` 内通过。

## Next Best Work Review

- Completed：STAGE-06 local unsigned beta packaging 已完成，产物、checksum、manifest 和 capture log 已记录。
- New evidence：`pnpm beta:package` 通过；Tauri unsigned macOS `.app` bundle 已打包为 ignored `dist/beta` tarball。
- Decision：stage-complete.
- Next：进入 signing/notarization + beta install smoke，或进入安全工具链加固。
- Truth surfaces updated：`working-context`、stage status、stage handoff、verification matrix、README、`docs/ai/index.md`。

## 关联文档

- [MVP Roadmap Closure](./mvp-roadmap-closure.md)
- [Stage-06 Handoff](../handoffs/active/stage-06-packaging-beta-distribution.md)
- [MCP Browser Verification Matrix](../standards/mcp-browser-verification-matrix.md)
