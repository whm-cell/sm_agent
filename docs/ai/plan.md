# 项目计划

更新时间：2026-06-17
文档定位：阶段规划与范围控制视图

## 使用边界

- 本文件只承载阶段目标、范围、模块划分和阶段验收口径。
- 当前完成度、最新验证结论和执行证据以 `working-context`、`status`、`handoff` 与 `docs/requirements/traceability-matrix.md` 为准。
- 若阶段目标或范围变化，更新本文件；若只是完成度或验证结果变化，优先更新主真相文档。

## 项目目标

- 构建 `MCP Skills Browser`：本地优先的桌面管理工具，用于统一发现、搜索、收藏、解释、测活、版本检测和统计 MCP servers 与 Agent Skills。
- 用 PRD 拆分出的 `REQ-001..006` / `WS-01..06` 驱动 MVP，而不是先写散乱功能。
- 跑通 `requirements -> implementation -> verification -> handoff/status` 的最小闭环。
- 将 `brew-browser` 作为外部参考证据吸收到 backend API、frontend system、network boundary 和 verification matrix，而不是直接复制实现。

## 范围定义

### MVP 范围

- Product scope and architecture
- Data model, storage, and settings
- Source adapters and indexing
- Discover, Favorites, and Dashboard UI
- Health, version, and activity jobs
- AI explain, security boundaries, and roadmap closure

### 暂不纳入 MVP

- 自动修改 Claude / Cursor / Codex / VS Code 等客户端配置
- 一键安装所有 MCP 客户端或远程包
- 团队云同步、账号系统、应用商店式评论或付费市场
- 默认执行 MCP tools 或自动运行 skill scripts
- macOS 26 SwiftUI 原生版本

### Post-MVP 已选择方向

- Packaging and beta distribution：先建立本地 unsigned beta artifact、manifest、checksum、release notes 和 install notes。
- Signing and notarization readiness：先检查本机 Developer ID certificate、notarytool profile 和 manifest signing metadata。
- Skill-aware search and ranking：提升核心搜索质量，让 Skill 聚合搜索更贴近用户任务意图；Open Skills ecosystem 只作为显式启用的 metadata/source adapter 候选。
- Chinese-first i18n：默认中文 `zh-CN`，通过 backend-owned settings 持久化 locale，并建立前端 message catalog；本阶段核心 scope 已完成，后续更多 locale / backend message-key contract 另行评估。
- 仍不包含默认 notarization upload、auto-update、external release upload、自动客户端配置写入或默认 MCP/provider execution。

## 业务线索与模块划分

### 核心业务线索

- 聚合 MCP servers 与 Agent Skills 来源
- 建立本地 catalog、favorites、health/version/explanation/activity 数据闭环
- 用安全边界约束搜索、解释、测活和后续配置管理

### 建议模块

- `src/` 或 SvelteKit app 目录：Dashboard、Discover、Favorites、Health & Versions、Activity、Settings。
- `src-tauri/`：Rust Tauri commands、typed IPC、SQLite、source adapters、health/version jobs。
- `docs/requirements/`：REQDOC、REQ、WS 和 traceability matrix。
- `docs/ai/`：计划、当前上下文、handoff、status、ADR 和 changelog。
- `.codex/runtime/`：本地 session、observation 和 tool-output 原料。
- 产品级 standards：backend API contract、frontend system、network boundary、verification matrix。

## 阶段规划

### STAGE-00：Harness Initialization and Product Skeleton

- 目标：建立 harness、导入 PRD traceability，并完成 `WS-01` 的可启动项目骨架。
- 验收：应用骨架可启动，主导航与空状态存在，前端可调用只读 `dashboard_summary()` mock command，MVP 安全边界写入 README 或内部文档，并遵守 backend API contract。

### STAGE-01：Data Model, Storage, and Settings

- 目标：建立 SQLite、migration、settings、核心模型与脱敏规则。
- 验收：首次启动可创建数据库和默认 settings，重启后数据存在，敏感字段不进入 activity 明文日志，settings 可表达 offline/network/cache policy。

### STAGE-02：Source Adapters and Indexing（已完成）

- 目标：实现内置 adapter 和本地搜索索引。
- 验收：至少 3 个来源可进入 Discover 缓存，本地 `SKILL.md` 可被扫描，自定义 JSON 错误可理解，外部请求遵守 network boundary。

### STAGE-03：Discover, Favorites, and Dashboard UI（已完成）

- 目标：把本地数据变成可用桌面体验。
- 验收：搜索结果可收藏，Favorites 可编辑备注和标签，Dashboard 无网络时显示缓存数据，UI 遵守 desktop management frontend system。

### STAGE-04：Health, Version, and Activity Jobs（已完成）

- 目标：实现异步 job、测活、版本检测、取消和历史。
- 验收：MCP server 和 Skill 能显示健康状态，批量任务可取消，structured job events 写入 Activity。

### STAGE-05：AI Explain, Security, and Roadmap Closure（已完成）

- 目标：实现结构化 AI 解释、风险扫描、隐私设置和 MVP 收口。
- 验收：解释不泄露本地 token/env，失败可理解，风险摘要可见，network/offline/privacy controls 纳入 MVP 总体验收。

### STAGE-06：Packaging and Beta Distribution（post-MVP）

- 目标：建立本地 beta 分发包流程，复用 release-candidate smoke 并生成可审计 artifact。
- 验收：`pnpm beta:package` 生成 unsigned macOS `.app` tarball、manifest、release notes、install notes 和 checksum；签名、公证、自动更新和外部上传保持后续决策。

### STAGE-07：Signing and Notarization Readiness（post-MVP）

- 目标：建立本地 signing/notarization readiness 检查，并让 beta manifest 区分 ad-hoc、Developer ID signed 和 notarized 状态。
- 验收：`pnpm beta:signing:doctor` 输出本机 readiness；manifest 包含结构化 `signature` / `notarization` metadata；真实签名/公证等待本机凭据就绪。

### STAGE-08：Skill-aware Search and Ranking（post-MVP）

- 目标：将 `catalog_search` 从基础过滤升级为 Skill-aware search/ranking，优先服务“聚合搜索 Skill -> 收藏 -> AI 解释”核心链路。
- 验收：backend ranking contract、固定 search quality fixtures、search material enrichment、Open Skills metadata source fake fixtures 和 Discover rank reason smoke 通过；默认不执行外部 skill CLI、安装命令、MCP tools 或 AI provider 搜索排序。

### STAGE-09：Chinese-first i18n（post-MVP）

- 目标：建立 i18n foundation，默认支持中文 `zh-CN`，并将 locale 纳入 Rust-owned settings 和 typed IPC。
- 验收：首次启动、browser preview 和 settings reset 默认 `zh-CN`；Settings 可保存 locale；核心 UI 文案使用 message catalog；中文 UI responsive smoke、Settings `en-US` fallback smoke、Rust settings tests、frontend check/build 和 governance checks 通过。

## 技术与架构决策

- Runtime / Governance / Verification 三层 harness 已采纳。
- Requirements traceability 采用 `REQDOC -> REQ -> WS -> STAGE` 结构。
- PRD 建议的 Tauri 2 / SvelteKit / Rust 技术线已在 `WS-01 / STAGE-00` 骨架中验证并作为 MVP baseline 采纳；SQLite/settings 已在 `WS-02 / STAGE-01` 采用 Rust backend-owned storage 路线并进入收口验证。
- ADR-001 已采纳 brew-browser-style local-first desktop architecture，采纳范围限于 STAGE-00 已验证的 skeleton、typed IPC 和 dense desktop management UI。
- ADR-002 已采纳 backend-owned SQLite storage boundary；ADR-003 已采纳 reference-only secret storage boundary。

## 风险与约束

- PRD 引用了外部产品和标准；这些内容只作为 requirement evidence，不自动变成已验证架构事实。
- `REQDOC-002` 中的 `brew-browser` 参考同样只作为 evidence/data，不自动变成 accepted implementation fact。
- AI explain、health check、source adapter 和安全扫描都可能处理不可信外部内容，必须先建立脱敏与不执行边界。
- MVP 主线 `REQ-001..006 / WS-01..06 / STAGE-00..05` 已收口；当前 post-MVP 已完成 Skill-aware Search and Ranking 与 Chinese-first i18n 核心 scope。安装/配置自动化仍不纳入当前阶段，Open Skills 生态只以 metadata source / import snapshot 方式进入搜索。

## 文档治理约定

- 子任务完成后生成或更新 `handoff`。
- 阶段结束后生成或更新 `status`。
- 准备联调、合并或发版前生成 `changelog`。
- 长期有效决策写入 `adr`。
- 阶段文档更新后检查 [AI 文档入口索引](./index.md)。
