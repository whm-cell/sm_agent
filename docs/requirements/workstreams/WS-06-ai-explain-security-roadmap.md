# WS-06 AI Explain, Security, and Roadmap Closure

更新时间：2026-06-15
工作流编号：WS-06
工作流名称：AI Explain, Security, and Roadmap Closure
文档定位：projection document

## 使用边界

- 本文档只保留 workflow 目标、覆盖需求、阶段建议与验收模型。
- 不重复当前完成态、最新验证结果或 smoke 证据。
- 当前执行状态默认以 `working-context`、`handoff`、`status` 与 `traceability-matrix.md` 为准。

## 业务目标

完成结构化 AI 解释、风险提示、隐私控制、MVP 总体验收和后续路线图收口。

## 覆盖需求

- REQ-006：AI Explain, Security, and Roadmap Closure

## 主要模块

- AI Provider settings
- AI input material assembler
- Redaction and prompt-boundary template
- Explanation storage and retrieval
- Risk scanner
- Detail/Dashboard risk presentation
- MVP acceptance checklist

## 阶段拆分建议

- STAGE-05：AI Explain, Security, and Roadmap Closure

## 验收模型

- AI 解释生成固定结构报告。
- 解释过程写入 Activity。
- 本地 token/env 不泄露。
- 失败错误可理解。
- 风险级别和风险摘要可见。
- MVP 总体验收有明确记录。

## 风险与依赖

- 依赖 WS-02、WS-03 和 WS-05 的 metadata、health/version result 与 activity。
- 默认应允许关闭 AI explain；外部文本不能进入系统指令层。

## 关联文档

- 需求追踪矩阵：[traceability-matrix.md](../traceability-matrix.md)
- 当前阶段 `status`：待后续阶段建立
- 相关 `handoff`：待后续阶段建立
