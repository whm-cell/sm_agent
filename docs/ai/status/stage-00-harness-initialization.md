# Stage-00 Harness Initialization Status

更新时间：2026-06-15
阶段：STAGE-00
状态：已完成

## 需求与工作流标识

- Requirement IDs：REQ-001
- Workstream IDs：WS-01
- 若已绑定，应与 `docs/requirements/traceability-matrix.md` 和相关 workstream 文档一致

## 当前阶段目标

- 初始化 Codex-first harness 控制面。
- 将本地 PRD 和阶段拆分导入 `REQDOC -> REQ -> WS -> STAGE` traceability。
- 完成 `WS-01` 的真实项目骨架实现，并为 `WS-02 / STAGE-01` 建立下一步入口。

## 当前完成度

- 已完成：starter harness 文件复制、bootstrap、repo-local `.codex/.venv`、基础 hooks config、AGENTS 项目化、REQDOC/REQ/WS/matrix 初始导入、brew-browser 参考证据和产品级 standards/ADR 初始吸收。
- 已完成：Tauri 2 + SvelteKit/Svelte 5 + Rust Tauri commands 产品骨架、主导航空状态、Activity drawer 占位、只读 `dashboard_summary()` mock command、统一 IPC response/error boundary。
- 未开始：WS-02 至 WS-06 的数据模型、adapter、UI、job、AI explain 与安全收口实现。

## 本阶段关键成果

- `docs/ai/index.md`、`working-context.md`、`plan.md` 已绑定 `MCP Skills Browser` 项目事实。
- `REQDOC-001` 保留 PRD 摘要、source boundary metadata 和技术假设状态。
- `REQ-001..006` 与 `WS-01..06` 已从 6 份阶段拆分文档建立。
- Traceability matrix 已将 6 条需求映射到 `STAGE-00..05`。
- `REQDOC-002` 已将 `brew-browser` reference evidence 映射到现有 `REQ-001..006`，并新增 backend API、frontend system、network boundary、verification matrix 与 ADR-001。
- Product standards 已进一步细化 outbound network registry、Tauri capability/plugin allowlist、secret storage、IPC DTO/error contract、读写并发、Activity 输出上限、frontend no-raw-HTML/no-tracking/no-direct-fetch、honest unsupported states 和阶段验证 gate。
- `REQ-001 / WS-01 / STAGE-00` 骨架 smoke 已通过，当前恢复入口转向 `REQ-002 / WS-02 / STAGE-01`。
- 已验证工具链：Node.js `v24.16.0`、pnpm `11.6.0`、Rust/Cargo `1.96.0`、Tauri CLI `2.11.2`、Svelte `5.56.3`、SvelteKit `2.65.1`。

## 风险与阻塞

- 当前目录已是 git 仓库，`core.hooksPath` 已指向 `.githooks`；`git diff --check` 和 git 状态验证可用于后续变更。
- PRD 技术栈已在空骨架层验证；后续 SQLite/keyring/network/plugin 能力仍需逐阶段单独验证。
- ADR-001 已升级为已采纳，但采纳范围仅限 STAGE-00 已验证的 skeleton、typed IPC 和 dense desktop management UI 结构。
- 当前产品代码仍是 mock/read-only skeleton，没有真实 storage、source adapter、health/version job、AI explain 或自动配置能力。

## 下一阶段重点

- 启动 `REQ-002 / WS-02 / STAGE-01`。
- 设计 SQLite/settings/favorites/catalog 的初始 DTO、error code、side-effect class 和 migration boundary。
- 保持 STAGE-00 安全边界：不自动写客户端配置、不执行 tools/scripts、不让 frontend 直接 external fetch。

## 验收判断

- Harness 初始化已完成到可接力状态。
- Stage-00 产品骨架验收已通过：应用 shell 可启动/构建，主导航空状态可见，mock command typed response 可测，安全边界已写入 README 与 standards。

## 已验证命令

```bash
pnpm install
pnpm check
pnpm build
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
pnpm tauri build --debug --no-bundle --ci
```

Browser smoke：

- URL：`http://127.0.0.1:5173/`
- 可见：六个主导航、`STAGE-00`、安全边界、Dashboard 空状态、Activity drawer。
- Console error：0。

## Next Best Work Review

- Completed：`REQ-001 / WS-01 / STAGE-00` harness 初始化和产品骨架，证据为产品检查、browser smoke、status/handoff/traceability 更新。
- New evidence：Tauri/SvelteKit/Rust 方案可用；pnpm 11 build-script allowlist 需要 `pnpm-workspace.yaml`；Tauri 2 需要真实 icon asset。
- Decision：continue。
- Next：进入 `REQ-002 / WS-02 / STAGE-01`，先做 data model、settings 和 storage boundary。
- Truth surfaces updated：`working-context`、`status`、`handoff`、`ADR`、`traceability-matrix`、`index`。

## 关联文档

- [项目计划](../plan.md)
- [AI 文档入口索引](../index.md)
- [当前工作上下文](../working-context.md)
- [需求追踪矩阵](../../requirements/traceability-matrix.md)
- 相关 `handoff`：[stage-00-harness-initialization.md](../handoffs/archive/stage-00-harness-initialization.md)
