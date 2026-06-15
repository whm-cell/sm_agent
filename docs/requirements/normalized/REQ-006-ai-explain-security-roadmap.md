# REQ-006 AI Explain, Security, and Roadmap Closure

更新时间：2026-06-15
需求编号：REQ-006
来源文档：REQDOC-001
需求标题：AI 解释、安全边界和路线图收口
状态：待开始

## 背景

PRD 要求完成 MVP 中最容易产生安全边界问题的能力：AI 解释、风险提示、隐私控制、最终验收和后续版本规划。

## 目标

- 用户可对搜索结果或详情项生成结构化 AI 解释。
- AI 解释只基于元数据和摘要，不执行工具。
- 建立脱敏、prompt-injection 防护和风险扫描。
- 在 Discover、Detail、Dashboard 中展示风险级别和风险摘要。
- 根据 MVP 总体验收标准收口，并记录后续路线图。

## 范围

### 包含

- AI Provider 配置和开关。
- `ai_explain(item_id, options, on_event)` 和 `ai_explanation_get(item_id)`。
- AI 输入材料组装器。
- 脱敏和 prompt-injection 防护模板。
- 解释过程写入 Activity，结果保存到 Explanation 表。
- Detail Panel 展示最近一次解释。
- 基础风险扫描器。
- MVP 总体验收检查。

### 不包含

- 一键安装所有 MCP 客户端。
- 自动修改 Claude / Cursor / Codex 配置。
- 团队云同步或账号系统。
- 自动执行 MCP tools。
- 自动运行 skill scripts。
- 应用商店式评论系统、付费市场、SwiftUI 原生版本。

## 验收条件

- 用户点击 AI 解释后，生成固定结构的工具评估报告。
- 解释过程显示在 Activity。
- 解释不泄露本地 token/env。
- 解释失败时显示可理解错误。
- Discover、Detail、Dashboard 展示风险级别和风险摘要。
- MVP 总体验收项有明确通过/未通过记录。

## 依赖与前置条件

- 需要 WS-02 的 Explanation、Settings、ActivityJob 模型。
- 需要 WS-03 的 catalog metadata 和 source trust score。
- 需要 WS-05 的 health/version result。

## 风险与待澄清项

- 是否接入真实 AI Provider 需要用户明确配置；默认应可关闭。
- 外部 README / `SKILL.md` 中的注入文本必须作为不可信内容，不得进入系统指令层。

## 关联工作流

- WS-06：AI Explain, Security, and Roadmap Closure

## 关联阶段

- STAGE-05：AI Explain, Security, and Roadmap Closure
