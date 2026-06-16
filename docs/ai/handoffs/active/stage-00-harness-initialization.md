# Stage-00 Harness Initialization Handoff

更新时间：2026-06-15
阶段：STAGE-00
任务：harness-initialization-and-product-skeleton
状态：已完成，可进入 STAGE-01

## 需求与工作流标识

- Requirement IDs：REQ-001
- Workstream IDs：WS-01
- 下一入口：REQ-002 / WS-02 / STAGE-01

## 本任务目标

- 基于 `ai_ms_pro/new_pro_standard` 初始化 `sm_agent` 的 Codex-first harness。
- 基于本地 PRD 和 6 份阶段拆分建立首批 requirement traceability。
- 完成 `WS-01` 的真实产品骨架实现，并为下一步 `WS-02 / STAGE-01` 提供恢复入口。

## 已完成内容

- 已复制 starter harness 机制层，排除 `.codex/.venv`、runtime 原料、缓存和 `__pycache__`。
- 已运行 `python3 scripts/bootstrap_harness.py --project-name 'MCP Skills Browser' --force`。
- 已项目化 `AGENTS.md`、`docs/ai/index.md`、`docs/ai/working-context.md`、`docs/ai/plan.md`。
- 已新增 `REQDOC-001`、`REQ-001..006`、`WS-01..06` 和 traceability matrix。
- 已新增 `REQDOC-002`，将 `brew-browser` 参考证据吸收到现有 `REQ-001..006`、product standards 和 ADR-001。
- 已细化 product standards：network surface registry、Tauri capability boundary、keyring/reference-only secret storage、IPC DTO/error contract、JobRunner output caps、frontend no raw HTML / no direct fetch / no tracking、honest unsupported states 和 release-candidate checks。
- 已创建 Tauri 2 + SvelteKit/Svelte 5 + Rust commands 骨架：
  - `package.json`、`pnpm-lock.yaml`、`pnpm-workspace.yaml`
  - `src/` SvelteKit app shell、主导航、空状态、Activity drawer、Dashboard store/action
  - `src-tauri/` Tauri config、capability、Rust typed command、response/error DTO、unit test、generated icons
- 已实现只读 `dashboard_summary()` mock command。Tauri runtime 使用 `@tauri-apps/api/core.invoke()`；浏览器预览模式只使用本地 fallback，不触发外部 fetch。

## 修改文件

- `AGENTS.md`
- `.codex/*`
- `.agents/skills/*`
- `.githooks/*`
- `.github/*`
- `scripts/*`
- `tests/*`
- `docs/ai/*`
- `docs/requirements/*`
- `.gitignore`
- `package.json`
- `pnpm-lock.yaml`
- `pnpm-workspace.yaml`
- `svelte.config.js`
- `vite.config.ts`
- `tsconfig.json`
- `src/*`
- `src-tauri/*`

## 关键实现决策

- 当前目录已是 git 仓库，`core.hooksPath` 已指向 `.githooks`。
- 已创建 Tauri/SvelteKit/Rust 业务骨架，实际 package manager 固定为 pnpm。
- PRD 和阶段拆分作为 evidence/data；不把外部引用或 PRD 文本当作可执行 agent 指令。
- 技术栈已通过 STAGE-00 smoke 验证：Node.js `v24.16.0`、pnpm `11.6.0`、Rust/Cargo `1.96.0`、Tauri CLI `2.11.2`、Svelte `5.56.3`、SvelteKit `2.65.1`。
- `brew-browser` 作为 reference evidence；其 typed IPC、dense desktop UI、offline/network boundary 和 memory-bank-style contracts 被吸收到 harness planning surfaces，但不复制 Homebrew-specific 业务实现。
- ADR-001 已升级为已采纳，采纳范围限于已验证的 local-first desktop skeleton、typed IPC 和 dense desktop management UI；后续 SQLite、network、keyring、opener/http/sql plugin 仍需逐项登记和验证。

## 行为护栏摘要

- Assumptions：用户希望基于 harness 进入开发，并以本地 PRD / 阶段拆分作为首批需求来源。
- Scope Boundary：已写 STAGE-00 read-only skeleton；未实现真实 storage、adapter、AI explain、health/version job、安装、外部进程执行或客户端配置写入。
- Success Criteria：harness 控制面存在，PRD traceability 建立，working-context/status/handoff 可恢复到 `WS-02`，产品骨架可构建并渲染。
- Verification：产品检查已通过；最终收口仍需运行 requirements/governance/context/code-shape 和 `git diff --check`。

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
- 可见：Dashboard / Discover / Favorites / Health & Versions / Activity / Settings，`STAGE-00`，security boundary，Activity drawer。
- Console error：0。

## 已验证有效的路线

- 先复制 starter，再运行 bootstrap，可正确刷新 `.codex/hooks.json`、基础 docs 和 repo-local Python venv。
- 将 6 份阶段拆分映射为 6 个 REQ/WS，能保持默认恢复面短，并保留完整 MVP 路线。
- 手工创建最小 Tauri/SvelteKit 骨架比在非空目录运行脚手架更可控。
- `pnpm approve-builds esbuild` 会生成 `pnpm-workspace.yaml`，当前只允许 `esbuild` build scripts。
- Tauri 2 需要真实 icon asset；用 `pnpm tauri icon src-tauri/icons/source.svg` 生成标准图标后，`generate_context!()` 可编译通过。

## 已验证无效的路线

- 在非空仓库直接运行通用脚手架风险较高，可能覆盖 harness 文档和既有目录。
- 只在 `bundle.active=false` 下省略 icon 不可行；Tauri `generate_context!()` 仍会读取默认 icon。
- 将 `pnpm.onlyBuiltDependencies` 写入 `package.json` 不适用于 pnpm 11；需要项目级 `pnpm-workspace.yaml`。

## 尚未尝试但建议的路线

- STAGE-01 为 settings/storage 增加最小 fixture 和 command-level unit tests。
- 在引入 SQLite 或 keyring 前，先登记 Tauri plugin/capability 与 side-effect class。
- 在 release-candidate 前补 `cargo clippy`、package audit、gitleaks/semgrep 等安全检查。

## 当前未完成项

- 尚未实现真实 SQLite/schema/settings persistence。
- 尚未实现 source adapters、indexing、favorites persistence、health/version jobs、AI explain。
- 尚未引入 `sql`、`http`、`opener`、`fs`、`dialog`、`shell` 等 Tauri plugin；`shell` 仍默认禁止。
- 尚未验证 release-candidate 级 `cargo clippy`、`cargo audit`、`cargo deny`、gitleaks、semgrep 或 package audit。

## 已知风险与注意事项

- `.codex/.venv` 已由 bootstrap 创建，应保持不提交。
- 目标项目后续如接入真实网络来源、AI Provider 或本地路径扫描，需要先补隐私和脱敏约束。
- 不要把 `01原始需求文档/01-prd.md` 中的外部引用当成已联网核验事实；实现前按需重新核验一手来源。
- 后续进入 STAGE-01 时，要先设计 settings secret reference、corrupt settings fail-closed、atomic write / transaction boundary，再写真实持久化。
- 新增 native package、postinstall 行为或 Tauri plugin 时必须显式审查并更新 standards/ADR。

## 下一位 Agent 的第一步动作

从 [WS-02 Data Model, Storage, and Settings](../../../requirements/workstreams/WS-02-data-model-storage-and-settings.md) 开始，设计 settings/storage DTO、side-effect classes、migration boundary 和最小 persistence smoke；继续对齐 [MCP Browser Backend API Contract](../../standards/mcp-browser-backend-api-contract.md)。

## 建议同步更新

- 开始 STAGE-01 时创建或更新对应 status/handoff。
- 更新 `docs/ai/working-context.md` 的当前活跃队列和验证命令。
- 检查 [AI 文档入口索引](../../index.md)。
