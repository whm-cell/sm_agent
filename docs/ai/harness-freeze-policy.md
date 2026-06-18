# Harness Freeze Policy

更新时间：2026-06-18
状态：active policy

## 作用

本策略用于防止后期产品修复、UI 文案、i18n、provider 配置、catalog/source/search 等迭代默认膨胀为新的 harness 工作。

默认判断：除非命中下方允许条件，产品任务期间冻结 harness，只使用现有任务分型、真相面、changed-file routing 和最小验证集。

## 允许改 Harness 的条件

只有以下情况可以在产品任务中同时修改 harness：

- hook runner、bootstrap、checker、changed-file routing 或验证入口本身坏了，且阻塞当前任务的合理验证。
- 共享治理真相出现真实漂移：`docs/ai/*`、`docs/requirements/*`、traceability、ADR、status 或 handoff 无法表达当前状态。
- 新增或改变了真实边界：Requirement / Workstream、production boundary、external effect、provider/network contract、secret handling、wire contract。
- 发现明确的 harness 风险：runtime artifact 泄漏、secret/path/raw transcript 进入共享文档、overclaim、preflight 明确漏报。
- 用户明确要求优化、升级或迁移 harness。

## 默认禁止

- 普通产品 bug、UI 调整、文案翻译、空状态、filter、搜索排序调参，不自动新增 checker、hook、ADR 或治理页面。
- 不把命令输出、完整验证日志、长列表、runtime transcript 摘录追加到 `AGENTS.md`、`plan`、workstreams 或 traceability。
- 不因小改动自动扩大到 full smoke、live provider、remote API、全量 sample-gap 采集或新的 burn-in ledger。
- 不为无关产品任务重建 `.codex/.venv`、改 bootstrap、改 Python runtime selector 或刷新 hook 配置。

## 处理方式

命中允许条件时，只做与风险直接相关的最小 harness 修改，并在 changelog/status/handoff 中记录理由。未命中时，把想法作为候选事项留在相关 handoff 或后续计划，不阻塞产品交付。

