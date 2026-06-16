# REQ-005 Health, Version, and Activity Jobs

更新时间：2026-06-15
需求编号：REQ-005
来源文档：REQDOC-001
需求标题：测活、版本检测和后台任务
状态：已启动

## 背景

PRD 要求来源同步、健康检查、版本检测和索引构建等耗时操作能异步执行、流式回传、写入历史，并在 UI 中可见、可取消、可追踪。

## 目标

- 建立 Activity job 模型和历史记录。
- 支持 Tauri per-job channel streaming。
- 实现单项和批量健康检查。
- 实现单项和批量版本检测。
- 支持并发限制、取消能力、Dashboard/Favorites 状态联动。

## 范围

### 包含

- `activity_list()` 和 `activity_get(job_id)`。
- JobRunner：创建 job、发送 event、更新状态、持久化日志、支持取消。
- `health_check(item_id, on_event)` 和 `health_check_many(item_ids, on_event)`。
- `version_check(item_id)` 和 `version_check_many(item_ids, on_event)`。
- 批量任务默认最大 5 个并发。
- 健康和版本结果写回 catalog item 摘要字段。

### 不包含

- 执行 MCP tools。
- 运行 skill scripts。
- sandbox dry-run。
- SBOM / dependency scan。
- 自动写任何客户端配置。

## 验收条件

- MCP server 能显示 OK、Broken、Auth Required、Unknown。
- Skill 能显示 manifest 是否有效。
- 批量测活可取消。
- 测活结果写入历史。
- 对支持 release/tag/version 的来源显示 current/outdated/unknown。
- Dashboard 显示过期数量和异常数量。
- Activity drawer 能看到任务过程和错误摘要。

## 依赖与前置条件

- 需要 WS-02 的 ActivityJob、HealthCheck、VersionCheck 模型。
- 需要 WS-03 的 catalog items 和 source metadata。
- 需要 WS-04 的 Activity drawer 和 Dashboard/Favorites 状态展示。

## 风险与待澄清项

- MCP stdio/http 初始化可能有副作用风险；STAGE-04 首切片已不做真实 initialize，仅用 cached metadata fake/local adapter 建立 job/result/history boundary。
- 环境变量缺失只能提示，不应读取或输出用户 secret 值。
- 已完成 typed event transcript、local health/version result persistence、Activity safe log、Health & Versions UI、Dashboard rollup、`activity_get(job_id)` detail、Tauri `mcp-job-event` stream、item-boundary running cancellation、默认 max concurrency 5 的 bounded scheduler、Favorites latest local health/version 状态联动，以及 `jobs_history` read-only item history；STAGE-04 收口 review 仍待后续切片。

## 关联工作流

- WS-05：Health, Version, and Activity Jobs

## 关联阶段

- STAGE-04：Health, Version, and Activity Jobs
