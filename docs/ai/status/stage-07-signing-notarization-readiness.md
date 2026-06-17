# Stage-07 Signing and Notarization Readiness Status

更新时间：2026-06-17
阶段：STAGE-07
状态：阶段完成（readiness implemented; signing credentials missing）

## 需求与工作流标识

- Requirement IDs：未绑定
- Workstream IDs：未绑定

## 当前阶段目标

- 让 beta package manifest 明确区分 ad-hoc/linker-signed、Developer ID signed 和 notarized 状态。
- 增加本机 signing/notarization doctor，先判断工具链、Developer ID Application 证书和 notarytool profile 是否就绪。
- 保持 no-upload/no-notarize 默认边界；没有证书和 profile 时不尝试真实签名或公证。

## 当前完成度

- 已完成：manifest 新增 `signature` 与 `notarization` 对象。
- 已完成：新增 `pnpm beta:signing:doctor`。
- 已完成：本机 readiness 检查。
- 未开始：Developer ID signing、notarization upload、stapling、DMG/installer、auto-update channel。

## 本阶段关键成果

- `scripts/package_beta_distribution.py` 现在会调用 `codesign -dv` 读取 `.app` 的签名摘要。
- manifest 保留兼容字段 `unsigned` / `notarized`，同时新增 `signature.status`、`signature.distributionSigned`、`signature.teamIdentifier`、`notarization.status` 和 `notarization.stapledTicket`。
- `scripts/check_beta_signing_readiness.py` 默认只做本地只读检查，不访问 Apple 服务。

## 证据

- Signing doctor log：`.codex/runtime/tool-outputs/20260617T064642Z-stage07-signing-doctor-final.log`
- Manifest metadata package log：`.codex/runtime/tool-outputs/20260617T064649Z-stage07-beta-package-signature-metadata-final.log`
- Example package：`dist/beta/mcp-skills-browser-0.0.0-local-beta-20260617T064649Z.tar.gz`
- Example SHA-256：`43b07c463d6eafd3c263b91be3a6e0aa1ae76c32d8771fb04272c77e1426b05c`

## 本机 readiness 结果

- `codesign`：available
- `security`：available
- `xcrun notarytool`：available, version `1.1.2 (41)`
- Developer ID Application certificate：missing
- notary profile：missing
- signingReady：false
- notarizationReady：false

## 风险与阻塞

- 没有 Developer ID Application certificate，不能生成 Developer ID signed beta。
- 没有 notarytool profile，不能进入 notarization upload/staple。
- 当前 example package 来自未提交 STAGE-07 变更，manifest 会如实记录 `dirty=true`；正式 beta 仍需 commit 后重新打 clean package。

## 下一阶段重点

1. 安装 Developer ID Application certificate，并确认 `security find-identity -v -p codesigning` 可发现证书。
2. 在本机 keychain 外部配置 notarytool profile，并用 `MCP_SKILLS_BROWSER_NOTARY_PROFILE` 指向 profile name。
3. 重新运行 `pnpm beta:signing:doctor`，ready 后再实现 signed/notarized package 命令。

## 验收判断

- 已通过：`pnpm beta:signing:doctor` 能输出 signing/notarization readiness。
- 已通过：beta manifest 能记录 ad-hoc signature、distributionSigned=false 和 not-notarized。
- 阻塞项：真实 Developer ID signing/notarization 依赖本机证书和 notarytool profile。

## Next Best Work Review

- Completed：STAGE-07 readiness 已实现，证书/profile 缺口已被 doctor 明确。
- New evidence：当前机器具备 Apple signing 基础工具，但缺 Developer ID Application identity 和 notary profile。
- Decision：blocked-on-credentials.
- Next：用户准备签名证书与 notarytool profile 后，进入 signed/notarized package 实现；否则转入安全工具链加固。
- Truth surfaces updated：`working-context`、stage status、stage handoff、verification matrix、README、`docs/ai/index.md`。

## 关联文档

- [Stage-07 Handoff](../handoffs/archive/stage-07-signing-notarization-readiness.md)
- [Stage-06 Packaging Status](./stage-06-packaging-beta-distribution.md)
- [MCP Browser Verification Matrix](../standards/mcp-browser-verification-matrix.md)
