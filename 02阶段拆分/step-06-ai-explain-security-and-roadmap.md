# Step 06 - AI Explain, Security, and Roadmap Closure

来源：`01原始需求文档/01-prd.md`

## 阶段目标

完成 MVP 中最容易产生安全边界问题的能力：AI 解释、风险提示、隐私控制、最终验收和后续版本规划。这个阶段的重点不是“让 AI 更会聊”，而是让 AI 解释变成固定结构的工具评估报告，并且不泄露本地敏感信息。

## AI Explain

用户可以在搜索结果或详情页点击“AI 解释”，应用生成结构化解释。

输出结构：

- 这个工具是什么
- 解决什么问题
- 适合什么场景
- 不适合什么场景
- 关键能力
- 安装/配置难度
- 需要哪些权限
- 有哪些风险
- 与同类工具相比的差异
- 推荐指数
- 给新手的一句话总结
- 给工程师的技术摘要

输入材料：

- name
- description
- README 摘要
- MCP server metadata
- tools/list 结果
- prompts/list 结果
- resources/list 结果
- `SKILL.md` 内容
- package/release 信息
- source trust score
- health/version result

安全要求：

- AI 解释不执行工具。
- AI 解释不读取用户私密配置值。
- API key、token、env value 必须脱敏。
- 外部 README / SKILL.md 中的 prompt injection 文本必须作为不可信内容处理。
- 解释结果要标注“基于元数据生成，未代表官方保证”。

## 风险扫描

MVP 风险规则：

- 是否含 shell 脚本
- 是否含网络下载命令
- 是否含 `rm -rf`
- 是否读写 home、ssh、keychain、browser profile
- 是否要求 API key
- 是否远程 HTTP server
- 是否来源未验证
- 是否长期未更新
- 是否 license 缺失
- 是否 manifest 不完整

后续增强：

- 更完整脚本静态扫描
- 权限可视化
- sandbox dry-run
- 来源签名校验
- SBOM / dependency scan
- 风险策略模板

## 隐私设置

Settings 至少支持：

- 禁用网络
- 仅允许手动触发网络请求
- 不发送 README 全文给 AI
- 不发送本地路径
- 关闭 AI 解释
- 高风险脚本扫描开关
- 远程来源提醒
- 安装前确认
- 工具调用前确认

## 建议任务拆分

1. 实现 AI Provider 配置和开关。
2. 实现 `ai_explain(item_id, options, on_event)`。
3. 实现 `ai_explanation_get(item_id)`。
4. 建立 AI 输入材料组装器。
5. 建立脱敏和 prompt-injection 防护模板。
6. 将解释过程写入 Activity。
7. 将解释结果保存到 Explanation 表。
8. 在 Detail Panel 展示最近一次解释。
9. 实现基础风险扫描器。
10. 在 Discover、Detail、Dashboard 展示风险级别和风险摘要。
11. 根据 14 章验收标准做 MVP 收口测试。

## MVP 总体验收

### 聚合搜索

- 用户启用至少 3 个来源后，可以在 Discover 搜到跨来源结果。
- 搜索结果能按相关度、更新时间、健康状态、来源筛选。
- 重复项能合并或提示“可能相关”。

### 收藏

- 用户点击星标后，结果立即出现在 Favorites。
- 重启应用后收藏仍存在。
- 收藏可以添加备注和标签。
- 收藏可以导出为 JSON 并重新导入。

### AI 解释

- 用户点击 AI 解释后，生成结构化解释。
- 解释过程显示在 Activity。
- 解释不泄露本地 token/env。
- 解释失败时显示可理解错误。

### 测活

- MCP server 能显示 OK、Broken、Auth Required、Unknown。
- Skill 能显示 manifest 是否有效。
- 批量测活可取消。
- 测活结果写入历史。

### 版本检测

- 对支持 release/tag/version 的来源显示 current/outdated/unknown。
- Dashboard 显示过期数量。
- Favorites 可按 outdated 过滤。

### 数据汇总

- Dashboard 能展示收藏、来源、健康、版本、风险摘要。
- 点击卡片能跳转到对应过滤列表。
- 无网络时仍能显示缓存数据。

## 后续版本路线

### v0.2 - 安装与配置管理

- 识别本机 AI 客户端。
- 读取 MCP config。
- 可视化添加 MCP server。
- 配置 diff。
- 配置快照。
- 回滚配置。
- 客户端兼容性矩阵。

### v0.3 - 团队与共享

- 团队 catalog JSON。
- 推荐清单。
- 禁用清单。
- 内部 source registry。
- 导出 Markdown 报告。
- 导出 HTML 工具库。

### v0.4 - 高级安全

- 更完整脚本静态扫描。
- 权限可视化。
- sandbox dry-run。
- 来源签名校验。
- SBOM / dependency scan。
- 风险策略模板。

### v0.5 - 智能推荐

- 根据用户收藏推荐相似 MCP/Skills。
- 根据项目 README 推荐工具。
- 根据本地 config 发现重复能力。
- 替代品比较。
- 过期项目替代建议。

## 不在 MVP 做

1. 一键安装所有 MCP 客户端。
2. 自动修改 Claude / Cursor / Codex 配置。
3. 团队云同步。
4. 账号系统。
5. 自动执行 MCP tools。
6. 自动运行 skill 脚本。
7. 应用商店式评论系统。
8. 付费市场。
9. macOS 26 SwiftUI 原生版本。

