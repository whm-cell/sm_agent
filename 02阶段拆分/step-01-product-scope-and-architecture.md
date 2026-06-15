# Step 01 - Product Scope and Architecture

来源：`01原始需求文档/01-prd.md`

## 阶段目标

把 `MCP Skills Browser` 从一份完整 PRD 收敛成可开工的 MVP 产品边界和技术骨架。本阶段不追求完整功能，而是确认“做什么、不做什么、系统怎么分层、前后端如何通信、风险边界在哪里”。

## 核心结论

产品定位为本地优先的桌面管理工具，用于统一发现、搜索、收藏、解释、测活、版本检测和统计 MCP servers 与 Agent Skills/Skills。

MVP 应先做“发现 + 收藏 + 解释 + 测活 + 版本状态 + 本地管理”，不做自动写入 Claude、Cursor、Codex 等客户端配置。自动写配置、配置 diff、快照和回滚放入后续版本。

## 本阶段范围

1. 明确 MVP 产品范围。
2. 确认技术栈：
   - 桌面壳：Tauri 2
   - 前端：SvelteKit + Svelte 5 + TypeScript
   - 后端：Rust Tauri commands
   - 本地存储：SQLite + JSON 配置
   - 搜索索引：SQLite FTS5，后续再评估 Tantivy
3. 定义主导航信息架构：
   - Dashboard
   - Discover
   - Favorites / Library
   - Health & Versions
   - Activity
   - Settings
4. 建立安全边界：
   - 前端不能传任意 shell 字符串。
   - Rust 后端只暴露枚举化 typed commands。
   - 默认不执行 MCP tools。
   - 默认不运行 skill 脚本。
   - 默认不安装远程包。
5. 定义基础 IPC command 分组：
   - sources
   - catalog
   - favorites
   - health
   - version
   - ai_explain
   - dashboard
   - activity
   - settings

## 关键产出

1. 项目骨架可以启动。
2. 前端路由和主布局可以展示空状态。
3. Rust 后端 command 分组和类型边界已经创建。
4. 前后端共享的核心类型草案已经落地。
5. 明确 MVP 不自动写客户端配置。

## 建议任务拆分

1. 初始化 Tauri + SvelteKit 项目。
2. 建立前端主布局：
   - 左侧导航
   - 顶部搜索入口或 Cmd+K 占位
   - 主内容区
   - 底部 Activity drawer 占位
3. 建立 Rust 模块结构：
   - `sources`
   - `catalog`
   - `favorites`
   - `health`
   - `versions`
   - `ai`
   - `activity`
   - `settings`
   - `storage`
4. 定义 IPC command 命名规范。
5. 定义统一错误结构和前端错误展示方式。
6. 定义安全约束文档，尤其是“不传任意 shell，不默认执行”的边界。

## 验收标准

1. 应用可本地启动并展示主导航。
2. 所有 MVP 页面至少有空状态。
3. 前端可以调用一个只读 `dashboard_summary()` mock command。
4. 所有 command 返回统一的成功 / 失败结构。
5. README 或内部文档明确说明 MVP 不做自动修改客户端配置。

## 不在本阶段做

1. 不接入真实 MCP Registry。
2. 不扫描本地 Skills。
3. 不做 AI 解释。
4. 不做真实健康检查。
5. 不做安装、执行、写配置。

