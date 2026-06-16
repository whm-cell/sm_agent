# ADR-002 Backend-Owned SQLite Storage Boundary

更新时间：2026-06-16
编号：ADR-002
标题：采用 Rust backend-owned SQLite storage boundary
状态：已采纳

## 背景

STAGE-01 需要为 `MCP Skills Browser` 建立本地 data model、settings schema 和持久化 smoke。当前产品边界要求 frontend 不直接执行外部能力，不绕过 typed Rust commands，也不扩大 Tauri capability surface。

## 决策

- STAGE-01 采用 Rust backend 直接管理 SQLite。
- SQLite 访问通过 `rusqlite` 完成，并启用 `bundled` feature。
- 数据库路径由 Tauri `AppHandle.path().app_data_dir()` 解析，路径不返回给 frontend。
- Frontend 只能通过 typed Tauri commands 访问 storage 状态和 settings DTO。
- 暂不采用 `tauri-plugin-sql`；如后续改用 plugin，必须重新登记 capability、权限和验证方式。

## 备选方案

- `tauri-plugin-sql`：暂不采用。它会扩大 frontend capability surface，并让 SQL 权限边界绕过 typed Rust command 设计。
- JSON-only settings：暂不采用。后续 catalog、favorites、health/version/activity 需要统一关系模型和 migration。
- 先不持久化 settings：暂不采用。WS-02 验收要求首次启动、重复启动和 settings persistence smoke。

## 决策理由

- 保持 DB 权限在 Rust command boundary 内，符合 backend API contract。
- 避免给 frontend 开放直接 SQL 能力。
- 与 STAGE-00 已采纳的 typed IPC 和 no shell/no direct external capability 约束一致。
- `bundled` SQLite 降低跨机器系统 SQLite 差异。

## 影响

- 每个 storage command 必须声明 side-effect class。
- Settings、sources、favorites、catalog 写入必须通过 Rust backend 串行或明确 transaction boundary。
- Secret 只能保存 key reference 或缺失状态；backend 不返回 secret value。
- 后续如果引入 keyring、http、opener、fs、dialog 或 sql plugin，需要更新相关 standards 或新增 ADR。

## 验证

- `cargo test --manifest-path src-tauri/Cargo.toml`
- `cargo check --manifest-path src-tauri/Cargo.toml`
- `pnpm tauri build --debug --no-bundle --ci`
- Browser smoke for Settings panel

## 关联文档

- [Stage-01 Data Model, Storage, and Settings Status](../status/stage-01-data-model-storage-settings.md)
- [MCP Browser Backend API Contract](../standards/mcp-browser-backend-api-contract.md)
- [MCP Browser Network Boundary](../security/mcp-browser-network-boundary.md)
