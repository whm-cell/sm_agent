# REQ-002 Data Model, Storage, and Settings

更新时间：2026-06-16
需求编号：REQ-002
来源文档：REQDOC-001
需求标题：本地数据模型、存储和设置
状态：已完成

## 背景

PRD 要求先建立本地优先的数据底座，让后续来源同步、搜索、收藏、测活、版本检测和 AI 解释写入统一模型。

## 目标

- 建立 SQLite schema、migration 和版本记录。
- 定义 Source、CatalogItem、Favorite、HealthCheck、VersionCheck、Explanation、ActivityJob、Settings。
- 建立本地 settings，用于路径、AI Provider、隐私、缓存和安全扫描策略；STAGE-01 当前采用 Rust backend-owned SQLite storage。
- 建立 source registry CRUD、source policy metadata、catalog/favorites 引用边界、activity 安全写入和数据脱敏/敏感字段规则。

## 范围

### 包含

- SQLite 初始化流程。
- migration 表和重复执行保护。
- settings 读写 command。
- sources 基础 CRUD command。
- catalog item 去重字段设计；当前已通过 sample catalog 验证 catalog item 可被 favorite 引用。
- FTS5 搜索准备。
- token、api key、secret、env value、本地 home path 脱敏工具；当前 token-like value、home-path display 与 Activity safe write fixture 已落地。

### 不包含

- 真实 source sync。
- 搜索排序公式完整实现。
- 健康检查逻辑。
- 真实 AI Provider 接入。
- 客户端配置自动修改。

## 验收条件

- 首次启动可以创建数据库和默认 settings。
- 重启应用后 settings 和 sources 仍然存在。
- migration 可重复执行且不会破坏已有数据。
- favorites、health、version、explanation 都能引用 catalog item。
- ActivityJob 可选择引用 catalog item，并保留安全 message / metadata 边界。
- 敏感字段不会进入 activity 明文日志。
- 损坏 settings 行会触发 fail-closed state，不保持 network/AI enabled。
- Secret storage 只能保存 configured/missing 状态和 reference metadata，不保存 secret value。

## 依赖与前置条件

- 需要 WS-01 的项目骨架、typed IPC 和统一错误结构。

## 风险与待澄清项

- SQLite 文件位置和跨平台路径策略已在 ADR-002 中确认；secret storage 已在 ADR-003 中确认采用 reference-only boundary。
- 当前 `sources_*` 只维护本地 metadata，不执行真实 sync、文件扫描或外部请求；真实 adapter 留给 REQ-003。
- 当前 `catalog_*` sample seed 只用于本地引用和 favorite 验证，不代表真实 source indexing 已实现。
- `health_checks`、`version_checks`、`explanations` 和 `activity_jobs` 当前只提供 schema/reference contract，不代表 REQ-005/REQ-006 功能已实现。
- AI Provider key、GitHub token 和 MCP auth token 的真实 keyring write/read 仍待后续阶段；当前阶段不引入 keyring dependency 或 Tauri keyring plugin。

## 关联工作流

- WS-02：Data Model, Storage, and Settings

## 关联阶段

- STAGE-01：Data Model, Storage, and Settings
