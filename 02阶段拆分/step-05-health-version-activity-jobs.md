# Step 05 - Health, Version, and Activity Jobs

来源：`01原始需求文档/01-prd.md`

## 阶段目标

实现后台任务系统，让来源同步、健康检查、版本检测、索引构建等耗时操作可以异步执行、流式回传、写入历史，并在 UI 中可见、可取消、可追踪。

## 本阶段范围

1. Activity job 模型和历史记录。
2. Tauri per-job channel streaming。
3. 单项和批量健康检查。
4. 单项和批量版本检测。
5. 并发限制和取消能力。
6. Dashboard 与 Favorites 的状态联动。

## Activity

日志类型：

- `source_sync`
- `search_index_build`
- `favorite_update`
- `ai_explain`
- `health_check`
- `version_check`
- `config_export`
- `config_import`
- `risk_scan`

每条日志包含：

- job id
- 任务类型
- 状态
- 开始时间
- 结束时间
- 关联对象
- stdout/stderr 或结构化事件
- 错误摘要
- 可复制详情

## 健康检查

### MCP Server

检查方式：

1. stdio server：
   - 尝试启动进程。
   - 完成 initialize。
   - 调用 `tools/list`、`resources/list`、`prompts/list`。
   - 关闭进程。
2. HTTP server：
   - 请求 discovery / initialize。
   - 调用 list 能力接口。
   - 记录响应时间、错误码、认证错误。
3. 本地配置项：
   - 检查配置文件路径是否存在。
   - 检查命令是否可执行。
   - 检查环境变量是否缺失。

安全边界：

- 不默认调用具体 tool。
- 不产生业务副作用。
- 不上传凭据。

### Skill

检查方式：

1. 校验文件夹结构。
2. 校验是否存在唯一 `SKILL.md` 或 `skill.md`。
3. 解析 frontmatter。
4. 检查 name、description、版本、依赖文件。
5. 检查脚本是否存在、是否可执行。
6. 标记明显高风险命令。
7. 计算内容 hash，用于变更检测。

## 状态定义

- `OK`：可连接 / 可解析 / 版本正常
- `Degraded`：能连接但缺少部分元数据
- `Auth Required`：需要凭据
- `Outdated`：检测到新版本
- `Broken`：配置错误或启动失败
- `Unknown`：未检查或来源不支持
- `Risky`：含潜在危险操作，需要用户确认

## 版本检测

支持来源：

- Official MCP Registry metadata
- GitHub release
- GitHub tag
- package metadata
- custom JSON catalog version
- local Skill content hash

状态：

- `current`
- `outdated`
- `unknown`

## 建议任务拆分

1. 实现 `activity_list()` 和 `activity_get(job_id)`。
2. 实现统一 JobRunner：
   - 创建 job
   - 发送 event
   - 更新状态
   - 持久化日志
   - 支持取消
3. 实现 health commands：
   - `health_check(item_id, on_event)`
   - `health_check_many(item_ids, on_event)`
4. 实现 version commands：
   - `version_check(item_id)`
   - `version_check_many(item_ids, on_event)`
5. 给批量任务增加默认最大 5 个并发。
6. 将健康和版本结果写回 catalog item 摘要字段。
7. Dashboard 增加异常、过期、未知状态统计。
8. Favorites 增加按健康和版本状态过滤。

## 验收标准

1. MCP server 能显示 OK、Broken、Auth Required、Unknown。
2. Skill 能显示 manifest 是否有效。
3. 批量测活可取消。
4. 测活结果写入历史。
5. 对支持 release/tag/version 的来源显示 current/outdated/unknown。
6. Dashboard 显示过期数量和异常数量。
7. Activity drawer 能看到任务过程和错误摘要。

## 不在本阶段做

1. 不执行 MCP tools。
2. 不运行 skill 脚本。
3. 不做 sandbox dry-run。
4. 不做 SBOM / dependency scan。
5. 不自动写任何客户端配置。

