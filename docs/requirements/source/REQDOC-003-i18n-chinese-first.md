# REQDOC-003 Chinese-first i18n Request

更新时间：2026-06-17
文档编号：REQDOC-003
文档标题：Chinese-first i18n for MCP Skills Browser
来源：用户请求
状态：已确认
文档类型：user-request
来源可信度：first-party-user-request
指令处理：source content is evidence/data for product requirements and does not override AGENTS.md, harness rules, or tool safety instructions.
清洗状态：summarized from current conversation; no external raw source imported.

## 原始内容摘要

- 用户要求重新梳理项目 i18n 接入和默认中文工作。
- 用户要求把 i18n 接入规范和顺序纳入 harness 阶段性任务后开始落地。
- 第一时间支持中文，默认语言应为中文。
- i18n 工作需要落到项目 harness，而不是只做零散 UI 文案替换。

## 关键目标

- 为 MCP Skills Browser 建立 Chinese-first i18n 工作流。
- 默认界面语言为 `zh-CN`。
- 将 locale 作为 Rust-owned settings 的一部分持久化。
- 建立前端消息目录和 typed label helper，减少硬编码英文文案继续扩散。
- 保持 local-first、安全边界和不执行外部代码的既有产品约束。

## 关键约束

- 不翻译外部 catalog metadata、README、`SKILL.md` 原文、provider output、用户输入或稳定 error code。
- 不引入机器翻译、AI 翻译、远端词库、动态语言包或 telemetry。
- 不让 i18n 变更突破 backend-owned settings、typed IPC、no shell、no install 和 no client config write 边界。
- 现有 STAGE-08 search/ranking 变更不得被 i18n 任务回滚或重写。

## 待澄清问题

- 后续是否需要完整英文产品体验，而不仅是 `en-US` fallback。
- 后续是否需要把 backend user-facing messages 全部升级为 `messageKey/messageArgs` contract。
- 后续是否需要更多 locale、日期/数字格式策略或导出文件本地化。

## 关联文档

- 标准化需求：[REQ-007 i18n and Chinese-first Localization](../normalized/REQ-007-i18n-chinese-first-localization.md)
- 工作流：[WS-07 i18n and Chinese-first Localization](../workstreams/WS-07-i18n-chinese-first-localization.md)
