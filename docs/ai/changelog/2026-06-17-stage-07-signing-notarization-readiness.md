# Stage-07 Signing and Notarization Readiness Changelog

日期：2026-06-17
阶段：STAGE-07
状态：已确认
Requirement IDs：未绑定
Workstream IDs：未绑定

## 新增功能

- 新增 `pnpm beta:signing:doctor`，用于检查本机 macOS signing/notarization readiness。
- beta manifest 新增 `signature` 与 `notarization` 对象，区分 ad-hoc、Developer ID signed 和 notarized 状态。

## 修复问题

- 修正之前把 `codesign -dv` 成功简单理解为 signed 的风险；ad-hoc/linker-signed 不再被混同为 Developer ID signed。

## 行为变化

- Doctor 默认只做本地只读检查，不访问 Apple 服务。
- 缺少 Developer ID Application certificate 或 notary profile 时，doctor 默认仍返回 0 并输出 not-ready；只有显式 require-ready 才应阻塞后续 signed packaging。
- Packaging manifest 保留 `unsigned` / `notarized` 兼容字段，但新增结构化签名状态作为权威解释。

## 破坏性变更

- 无。

## 验证范围

- `pnpm beta:signing:doctor` 通过并输出 readiness。
- `python3 scripts/package_beta_distribution.py --skip-smoke` 通过，验证 manifest 新增 `stage=STAGE-07 signing and notarization readiness`、`signature.status=ad-hoc`、`distributionSigned=false`、`notarization.status=not-notarized`。
- `python3 -m py_compile scripts/package_beta_distribution.py scripts/check_beta_signing_readiness.py` 通过。

## 当前阻塞

- Developer ID Application certificate：missing
- notary profile：missing
- signingReady：false
- notarizationReady：false

## 关联文档

- [AI 文档入口索引](../index.md)
- [Stage-07 Status](../status/stage-07-signing-notarization-readiness.md)
- [Stage-07 Handoff](../handoffs/active/stage-07-signing-notarization-readiness.md)
- [MCP Browser Verification Matrix](../standards/mcp-browser-verification-matrix.md)
