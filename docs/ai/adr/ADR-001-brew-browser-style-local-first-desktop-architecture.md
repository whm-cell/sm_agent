# ADR-001 brew-browser-style Local-First Desktop Architecture

更新时间：2026-06-15
编号：ADR-001
标题：采用 brew-browser-style local-first desktop architecture 作为 MVP 规划约束
状态：已采纳

## 背景

`MCP Skills Browser` 的 PRD 已选择 `brew-browser` 作为主要参考对象。当前项目已经完成 harness 初始化、`REQ-001..006` 拆分和 STAGE-00 Tauri/SvelteKit/Rust 业务骨架 smoke。

需要把参考项目中的可复用工程约束吸收到本项目 harness，而不是只保留在一次性分析结论中。

## 决策

本项目在 MVP 规划中采用以下约束：

- local-first desktop management app，不强制账号、登录或遥测。
- Tauri 2 + SvelteKit/Svelte 5 + TypeScript + Rust Tauri commands 作为 MVP 技术 baseline。
- Rust backend command 是 IPC 安全边界，frontend 不传任意 shell 字符串。
- 长任务采用 per-job structured streaming 思路。
- UI 采用密集、可扫描的桌面管理工具结构：Dashboard、Discover、Favorites、Health & Versions、Activity、Settings。
- 网络请求由 Settings/offline boundary 控制，并经 backend adapter 统一处理。

该 ADR 当前已采纳，但采纳范围仅限 STAGE-00 已验证内容：local-first desktop skeleton、typed Rust IPC command、dense desktop management UI、Tauri capability 最小边界和 package/build command baseline。后续 storage、network、keyring、job、AI explain 或新 Tauri plugin 仍需逐阶段验证，必要时新增 ADR。

## 备选方案

- 直接复制 `brew-browser` 结构：暂不采用。两者业务对象不同，复制会引入 Homebrew-specific 约束。
- 先不写工程规格，直接实现功能：暂不采用。MCP/Skills 场景涉及外部来源、AI explain、脚本风险和本地配置，缺少规格会放大安全风险。
- 使用 SwiftUI 原生版本优先：暂不采用。PRD 已将 SwiftUI 放在后续版本，MVP 优先跨平台 Tauri 路线。

## 决策理由

- 参考项目的产品形态与本项目同属本地桌面管理层。
- typed IPC、activity stream、settings/offline boundary 和 dense tool UI 与本项目 MVP 风险结构匹配。
- 通过 harness 标准文档承接，可避免外部参考内容变成未验证的实现事实。

## 影响

- STAGE-00 需要验证 Tauri/SvelteKit/Rust 骨架和 mock typed command。
- STAGE-02/05 必须先建立 network/redaction boundary 再接真实外部来源和 AI Provider。
- STAGE-03 UI 需要遵守 desktop management app 设计系统，而不是营销式页面。
- 后续如实际骨架验证失败，需要更新本 ADR 或新增替代方案 ADR。

## 验证

STAGE-00 已验证：

- `pnpm check`
- `pnpm build`
- `cargo check --manifest-path src-tauri/Cargo.toml`
- `cargo test --manifest-path src-tauri/Cargo.toml`
- `pnpm tauri build --debug --no-bundle --ci`
- Browser smoke at `http://127.0.0.1:5173/`

## 关联文档

- [项目计划](../plan.md)
- [AI 文档入口索引](../index.md)
- [REQDOC-002 brew-browser Reference Evidence](../../requirements/source/REQDOC-002-brew-browser-reference.md)
- [MCP Browser Backend API Contract](../standards/mcp-browser-backend-api-contract.md)
- [MCP Browser Frontend System](../standards/mcp-browser-frontend-system.md)
- [MCP Browser Network Boundary](../security/mcp-browser-network-boundary.md)
