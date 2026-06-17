# Stage-07 Signing and Notarization Readiness Handoff

更新时间：2026-06-17
阶段：STAGE-07
任务：signing-notarization-readiness
状态：阶段完成；blocked on local signing credentials

## 需求与工作流标识

- Requirement IDs：未绑定
- Workstream IDs：未绑定

## 本任务目标

- 在 STAGE-06 local beta packaging 之后，先建立 signing/notarization readiness 检查。
- 修正 beta manifest 对 macOS 签名状态的表达：ad-hoc/linker-signed 不是 Developer ID signed，也不是 notarized。
- 不在缺少证书/profile 时尝试真实签名、公证上传或 staple。

## 已完成内容

- 新增 `pnpm beta:signing:doctor`。
- 新增 `scripts/check_beta_signing_readiness.py`，默认只做本地只读检查，不访问 Apple 服务。
- `scripts/package_beta_distribution.py` 的 manifest 新增 `signature` 与 `notarization` 对象。
- 运行 doctor 确认本机有 `codesign`、`security`、`xcrun notarytool`，但没有 Developer ID Application 证书和 notary profile。
- 运行 skip-smoke beta package 验证 manifest 能记录 STAGE-07 stage、`signature.status=ad-hoc`、`distributionSigned=false`、`notarization.status=not-notarized`。

## 修改文件

- `package.json`
- `scripts/package_beta_distribution.py`
- `scripts/check_beta_signing_readiness.py`
- `README.md`
- `docs/ai/status/stage-07-signing-notarization-readiness.md`
- `docs/ai/handoffs/active/stage-07-signing-notarization-readiness.md`
- `docs/ai/changelog/2026-06-17-stage-07-signing-notarization-readiness.md`
- `docs/ai/index.md`
- `docs/ai/working-context.md`
- `docs/ai/standards/mcp-browser-verification-matrix.md`
- `docs/ai/status/stage-06-packaging-beta-distribution.md`

## 关键实现决策

- Doctor default 不联网，不验证 Apple 服务器上的 notarization credentials；只检查本机可观察条件。
- `--require-ready` 才会把缺证书/profile 变成非零退出码，避免普通本地检查阻塞没有 Apple 账号的开发者。
- Manifest 保留 `unsigned` / `notarized` 兼容字段，但权威解释使用 `signature` / `notarization` 对象。
- 当前没有实现 `beta:package:signed`，因为本机缺 Developer ID Application certificate 和 notary profile。

## 行为护栏摘要

- Scope Boundary：不做真实 Developer ID signing、不上传 notarization、不 stapling、不做 DMG/installer、不做 auto-update、不写客户端配置。
- Success Criteria：doctor 能给出 readiness；manifest 能区分 ad-hoc 与 Developer ID signed；harness checks 通过。
- Verification：`pnpm beta:signing:doctor`、`python3 scripts/package_beta_distribution.py --skip-smoke`、py_compile、governance/context/code-shape/diff checks。
- Evidence：`.codex/runtime/tool-outputs/20260617T064642Z-stage07-signing-doctor-final.log` and `.codex/runtime/tool-outputs/20260617T064649Z-stage07-beta-package-signature-metadata-final.log`。

## 尚未尝试但建议的路线

- 配置 Developer ID Application certificate 后运行 `pnpm beta:signing:doctor -- --require-ready` 的等价命令。
- 增加 `beta:package:signed`，显式要求 signingReady/notarizationReady 后才运行。
- 增加 signed package install smoke：`spctl` assessment、`codesign --verify --deep --strict --verbose=2`、`xcrun stapler validate`。

## 已验证有效的路线

- 使用 `codesign -dv` 可以区分 ad-hoc/linker-signed 与 Developer ID signed 的 manifest 表达。
- 用本地只读 doctor 先暴露证书/profile 缺口，避免在默认路径触发 Apple 服务或泄露凭据。

## 已验证无效的路线

- 不应继续把 `codesign -dv` 成功简单解释为 release signed；当前 Tauri `--no-sign` 产物仍可能是 ad-hoc/linker-signed。
- 不应在没有 Developer ID Application identity 和 notary profile 时实现 signed/notarized packaging。

## 当前未完成项

- Developer ID Application certificate 未配置。
- notarytool profile 未配置。
- signed/notarized package command 未实现。

## Next Best Work Review

- Completed：STAGE-07 readiness 已完成，阻塞条件已明确。
- New evidence：本机基础工具可用，但 signingReady=false、notarizationReady=false。
- Decision：blocked-on-credentials.
- Next：用户提供/配置证书和 notary profile 后继续 signing；否则转入安全工具链加固。
- Truth surfaces updated：`working-context`、stage status、stage handoff、verification matrix、README、`docs/ai/index.md`。

## 已知风险与注意事项

- 不要把 notarytool credentials、Apple ID、app-specific password、API key 或 keychain secrets 写入 repo、docs、Activity 或 manifest。
- 本阶段 example package 来自未提交 STAGE-07 变更，manifest `dirty=true` 是预期；commit 后需要重新打 clean package。
- `signature.status=ad-hoc` 不等价于可公开分发。

## 下一位 Agent 的第一步动作

先看 `pnpm beta:signing:doctor` 结果。如果 Developer ID certificate 和 notary profile 仍缺失，不要尝试 signing/notarization；转入安全工具链加固或等待用户配置凭据。
