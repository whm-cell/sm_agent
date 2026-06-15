# REQ-001 Product Scope and Architecture

更新时间：2026-06-15
需求编号：REQ-001
来源文档：REQDOC-001
需求标题：MVP 产品边界与技术骨架
状态：进行中

## 背景

PRD 要求先把 `MCP Skills Browser` 收敛成可开工的 MVP 产品边界和技术骨架，避免在首轮就铺开全部功能。

## 目标

- 确认 MVP 做发现、收藏、解释、测活、版本状态和本地管理。
- 建立主导航信息架构：Dashboard、Discover、Favorites/Library、Health & Versions、Activity、Settings。
- 建立 Tauri/SvelteKit/Rust 的项目骨架和 typed IPC command 分组。
- 写清 MVP 不自动写客户端配置、不默认执行 tools/scripts、不安装远程包的安全边界。

## 范围

### 包含

- 初始化桌面应用骨架。
- 建立前端主布局、空状态和 Activity drawer 占位。
- 建立 Rust command 分组和统一成功/失败返回结构。
- 定义共享核心类型草案。
- 实现只读 `dashboard_summary()` mock command。

### 不包含

- 真实 MCP Registry 接入。
- 本地 Skills 扫描。
- AI 解释生成。
- 真实健康检查。
- 安装、执行或写配置。

## 验收条件

- 应用可本地启动并展示主导航。
- 所有 MVP 页面至少有空状态。
- 前端可以调用一个只读 `dashboard_summary()` mock command。
- 所有 command 返回统一的成功/失败结构。
- README 或内部文档明确说明 MVP 不做自动修改客户端配置。

## 依赖与前置条件

- 当前 harness 已初始化。
- 项目骨架尚未创建，需要在 WS-01 中验证 PRD 技术 baseline。

## 风险与待澄清项

- Tauri/SvelteKit 版本选择需要结合当前生态和本机工具链验证。
- 如果先写真实 adapter，可能绕过安全边界和 typed command 设计。

## 关联工作流

- WS-01：Product Scope and Architecture

## 关联阶段

- STAGE-00：Harness Initialization and Product Skeleton
