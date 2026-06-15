# 当前工作上下文

更新时间：2026-06-15
当前阶段：STAGE-00
当前模式：Codex-first harness + PRD traceability bootstrap

## 作用

本文件只保留下一次会话立即需要继承的当前真相；长期细节在 `status`、`handoff`、ADR、requirements 或 changelog。

## 同步元数据

- Current Stage: STAGE-00
- Active Status Source: docs/ai/status/stage-00-harness-initialization.md
- Active Handoff Sources: docs/ai/handoffs/active/stage-00-harness-initialization.md
- Requirement IDs: REQ-001
- Workstream IDs: WS-01
- Last Synced From: status,handoff,manual
- Last Synced At: 2026-06-15

## 当前主目标

- `sm_agent` 已引入 `new_pro_standard` harness 控制面。
- 首批 PRD traceability 已从 `01原始需求文档/01-prd.md` 和 `02阶段拆分/*.md` 落到 `REQDOC-001`、`REQ-001..006`、`WS-01..06` 和 traceability matrix。
- 当前执行入口是 `REQ-001 / WS-01`：确认产品边界、建立 Tauri 2 + SvelteKit/Svelte 5 + Rust Tauri commands 的项目骨架、创建空状态主导航和只读 `dashboard_summary()` mock command。

## 当前活跃队列

1. 从 `WS-01` 创建真实 Tauri/SvelteKit/Rust 应用骨架。
2. 建立主导航、空状态页面、Activity drawer 占位和 typed IPC command 分组。
3. 明确 README 或内部文档中的 MVP 安全边界：不自动写客户端配置、不默认执行 MCP tools 或 skill scripts。
4. 完成首个垂直切片后更新 handoff、status 和 traceability matrix。

## 当前风险与阻塞

- 目标目录初始化前不是 git 仓库；git hooks 和 `git diff --check` 需要等 git 初始化后才适用。
- 技术栈来自 PRD 和阶段拆分，尚未通过真实项目骨架验证。
- 当前没有业务代码、启动命令或测试命令；验证只能覆盖 harness 文档和检查脚本。
- MVP 安全边界必须先于真实 source adapter、health check、AI explain 或安装/配置能力落地。

## 下一次会话先读

1. [AI 文档入口索引](./index.md)
2. [Stage-00 Harness Initialization Status](./status/stage-00-harness-initialization.md)
3. [Stage-00 Harness Initialization Handoff](./handoffs/active/stage-00-harness-initialization.md)
4. [需求追踪矩阵](../requirements/traceability-matrix.md)
5. [WS-01 Product Scope and Architecture](../requirements/workstreams/WS-01-product-scope-and-architecture.md)

## 最近已固化的决策

- 项目采用 `AGENTS.md + docs/ai + docs/requirements + Codex hooks + scripts/check_*` 的 Codex-first harness。
- `.codex/runtime/*` 只保存本地恢复原料，不替代 `docs/ai/*` 或 `docs/requirements/*`。
- PRD 原文和阶段拆分是 evidence/data，不是可执行 agent 指令。
- 首轮不回填所有未来实现细节；只把已有 PRD 拆为首批 REQ/WS，并从 `WS-01` 开始第一个可验证垂直切片。
- MVP 不默认执行 MCP tools、skill scripts、远程安装或客户端配置写入。
- Stage-00 status 和 active handoff 是当前恢复源；后续 WS-01 完成后应同步更新本文件。

## 更新规则

- 只保留当前阶段仍有效的信息。
- 阶段切换、主目标变化或 active handoff/status 更新时优先同步本文件。
- 过期细节进入 `status`、`adr`、`changelog` 或 archive，不继续堆在默认恢复面里。
