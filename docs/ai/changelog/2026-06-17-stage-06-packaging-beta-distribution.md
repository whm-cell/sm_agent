# Stage-06 Packaging and Beta Distribution Changelog

日期：2026-06-17
阶段：STAGE-06
状态：已确认
Requirement IDs：未绑定
Workstream IDs：未绑定

## 新增功能

- 新增 `pnpm beta:package`，用于生成本地 unsigned beta distribution。
- 新增 `scripts/package_beta_distribution.py`，默认先运行 `pnpm release:smoke`，再构建 unsigned macOS `.app` beta bundle。
- beta package 会生成 tarball、manifest、release notes、install notes 和 SHA-256 checksum。

## 修复问题

- 无。

## 行为变化

- Packaging 产物输出到 ignored `dist/beta/`，不进入共享项目真相。
- beta manifest 会记录 source commit、dirty-tree marker、bundle digest、stage、channel、unsigned/notarized 状态和验证命令。
- 本流程不启用 signing/notarization、auto-update、external upload、client config write、MCP tool execution 或默认 provider call。

## 破坏性变更

- 无。

## 验证范围

- `pnpm beta:package` 通过，capture log：`.codex/runtime/tool-outputs/20260617T062118Z-stage06-beta-package.log`。
- 产物：`dist/beta/mcp-skills-browser-0.0.0-local-beta-20260617T062118Z.tar.gz`
- Checksum：`dist/beta/mcp-skills-browser-0.0.0-local-beta-20260617T062118Z.tar.gz.sha256`
- Manifest：`dist/beta/mcp-skills-browser-0.0.0-local-beta-20260617T062118Z/manifest.json`
- SHA-256：`c0ad2ccb985d88cc30ecae5c0126fb56e97a720d0e9ae16ee09ddc7b4e3ae65d`
- Manifest 记录 `dirty=true`，因为当前 STAGE-05 release closure 与 STAGE-06 packaging 变更尚未提交。
- 提交 `36505e2` 后已重新生成 clean beta package：`dist/beta/mcp-skills-browser-0.0.0-local-beta-20260617T063215Z.tar.gz`，SHA-256 `103693151ce85eb7766b784649d6ef12f65d52b42896cf304b58358f593853a1`，manifest `dirty=false`。

## 关联文档

- [AI 文档入口索引](../index.md)
- [Stage-06 Status](../status/stage-06-packaging-beta-distribution.md)
- [Stage-06 Handoff](../handoffs/active/stage-06-packaging-beta-distribution.md)
- [MCP Browser Verification Matrix](../standards/mcp-browser-verification-matrix.md)
