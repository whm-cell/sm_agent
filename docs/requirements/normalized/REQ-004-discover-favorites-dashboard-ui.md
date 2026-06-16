# REQ-004 Discover, Favorites, and Dashboard UI

更新时间：2026-06-16
需求编号：REQ-004
来源文档：REQDOC-001
需求标题：Dashboard、Discover、详情抽屉和收藏 UI
状态：已完成

## 背景

PRD 要求把本地数据变成用户每天会使用的桌面体验：看 Dashboard、搜索 Discover、打开详情抽屉、收藏、管理 Favorites。

## 目标

- Dashboard 展示收藏、来源、健康、版本、同步和风险摘要。
- Discover 提供搜索、筛选、排序和详情钻取。
- Detail Panel 展示基础信息、能力摘要、安装/配置提示、版本、健康、风险和原始 metadata 预览。
- Favorites 支持备注、标签、关注版本/健康、批量入口、导入导出。

## 范围

### 包含

- Dashboard 页面和 `dashboard_summary()` 对接。
- Discover 搜索栏、筛选器、排序控件和结果列表。
- Detail Panel 打开、关闭和 ESC 关闭。
- 收藏/取消收藏、备注、标签编辑。
- Favorites 列表和 JSON 导入/导出。
- Settings 基础页面。
- Activity drawer 前端壳。

### 不包含

- 真实 AI 解释生成。
- 真实 MCP initialize。
- 外部脚本运行。
- 客户端配置自动写入。

## 验收条件

- 搜索结果可以收藏，收藏后立即出现在 Favorites。
- 重启应用后收藏仍存在。
- 收藏可以添加备注和本地标签。
- 收藏可以导出为 JSON 并重新导入。
- 详情抽屉能展示 MCP capabilities 或 Skill 文件摘要。
- Dashboard 无网络时仍能显示缓存数据。

## 依赖与前置条件

- 需要 WS-02 的持久化模型和 WS-03 的 catalog/search 能力。

## 风险与待澄清项

- UI 需要保持工具型、密度适中，不应变成营销页。
- 安装/配置入口在 MVP 中只能占位或手动提示，不应触发自动写配置。
- STAGE-02 已提供 Discover 结果详情、保存/移除 favorite、前端视图筛选、排序和 Refresh 入口的前置桥接；STAGE-03 已完成备注/标签编辑闭环、JSON payload-only 导入导出、Dashboard 本地缓存摘要和 Detail 信息密度。Health/version job、AI explain、真实 MCP initialize 和脚本执行仍属于后续阶段边界。

## 关联工作流

- WS-04：Discover, Favorites, and Dashboard UI

## 关联阶段

- STAGE-03：Discover, Favorites, and Dashboard UI
