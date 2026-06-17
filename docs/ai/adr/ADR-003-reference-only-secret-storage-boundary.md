# ADR-003 Reference-Only Secret Storage Boundary

更新时间：2026-06-17
编号：ADR-003
标题：采用 reference-only secret storage boundary
状态：已采纳

## 背景

`MCP Skills Browser` 后续会处理 GitHub token、AI Provider key 和可能的 MCP auth token。当前 MVP 边界要求 frontend 不保存 secret value，settings 只能保存 enabled 状态、host/account metadata、key reference 或缺失状态。

截至 2026-06-16，`cargo search keyring --limit 5` 和 `cargo info keyring@4.0.1` 显示 Rust `keyring` crate 当前版本为 `4.0.1`，license 为 `MIT OR Apache-2.0`，rust-version 为 `1.88.0`，官方文档在 `https://docs.rs/keyring/4.0.1`，repository 为 `https://github.com/open-source-cooperative/keyring-rs`。

## 决策

- STAGE-01 不引入 keyring 依赖，也不添加 Tauri keyring plugin 或 frontend secret capability。
- Secret storage 策略采用 reference-only boundary：SQLite/settings 只保存 provider enabled、host/account display metadata、secret reference id 和 configured/missing 状态。
- 真实 secret value 只能由 Rust backend 在后续阶段写入系统 keyring 或等价安全存储。
- Backend command 不得把 token、secret、env value、Authorization header、cookie 或 key material 返回给 frontend。
- 如果后续采用 `keyring` crate，必须保持访问逻辑在 Rust backend 内，不暴露任意 secret get/set command 给 frontend。
- 如果后续采用 `tauri-plugin-keyring-store` 或其它 Tauri plugin，必须先更新 capability/permission 登记并重新评审，因为它会扩大 frontend capability surface。
- ADR-004 对 AI provider key 增加了 rdiag-style env-first + local credentials JSON fallback 的受控例外；该例外仍要求 backend-only 读写、DTO 不返回 key value、不返回完整 private path，并且保存 key 不触发 provider 调用。

## 备选方案

- `keyring` crate：当前作为后续首选候选，但 STAGE-01 不引入。原因是本阶段只需要缺失/已配置状态和 reference-only 设计，不需要真实 secret 写入。
- `tauri-plugin-keyring-store`：暂不采用。它可能让 frontend 获得 secret storage 相关 capability，不符合当前 typed backend command 边界。
- SQLite 加密保存 secret value：不采用。SQLite 当前只保存产品状态和 reference metadata，不作为 secret vault。
- JSON/env 文件保存 secret：默认不采用。ADR-004 已单独采纳 AI provider key 的 rdiag-style local credentials fallback；其它 secret 仍需按本 ADR 重新评审。

## 决策理由

- 延续 Backend API Contract 中 “Settings 只能保存 key reference 或缺失状态” 的边界。
- 避免在还没有真实 AI/GitHub/source adapter 前过早扩大 capability surface。
- 让后续 secret 实现可以被单独测试：secret write/read、configured/missing state、redaction、error mapping 和 provider command 不返回 secret value。
- 与 ADR-002 的 backend-owned storage boundary 一致：frontend 不获得 DB 或 secret store 的直接访问权。

## 影响

- Settings UI 继续只展示 secret configured/missing，不展示 secret value。
- STAGE-02 如需 GitHub token，只能通过 backend reference id 查询 keyring，不得把 token 复制到 Activity、日志、DTO 或 frontend state。
- STAGE-05 AI Provider key 配置按 ADR-004 复用 rdiag-style key source，Settings/DTO 仍只展示 configured/missing/source token，不展示 secret value。
- 引入 `keyring` crate 前需重新运行 dependency/build checks，并记录 crate 版本、MSRV 影响和平台行为。

## 验证

- 当前已验证：settings DTO 只返回 boolean secret status。
- 当前已验证：Activity safe write 会脱敏 token-like value 和 private path。
- 当前已验证：AI provider command status 不返回 secret value 的 fixture 已纳入 STAGE-05。
- 当前待后续验证：真实 keyring write/read fixture、missing secret state、provider command 不返回 provider raw response。

## 关联文档

- [MCP Browser Backend API Contract](../standards/mcp-browser-backend-api-contract.md)
- [MCP Browser Network Boundary](../security/mcp-browser-network-boundary.md)
- [Stage-01 Data Model, Storage, and Settings Status](../status/stage-01-data-model-storage-settings.md)
- [ADR-002 Backend-Owned SQLite Storage Boundary](./ADR-002-backend-owned-sqlite-storage-boundary.md)
- [ADR-004 rdiag-style AI Provider Profiles And Local Credentials](./ADR-004-rdiag-style-ai-provider-profiles-and-local-credentials.md)
