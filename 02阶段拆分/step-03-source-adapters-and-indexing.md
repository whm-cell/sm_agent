# Step 03 - Source Adapters and Indexing

来源：`01原始需求文档/01-prd.md`

## 阶段目标

实现“聚合所有可接入 MCP/Skills 来源”的第一版能力，把外部来源和本地目录统一转换成 `CatalogItem`，并构建可搜索、可过滤、可去重的本地索引。

## 本阶段范围

MVP 内置四类 adapter：

1. Official MCP Registry adapter
2. Local folder skills adapter
3. Custom JSON catalog adapter
4. GitHub repository adapter，先支持用户手动添加具体 repo

暂不做通用 website crawler、GitHub organization 全量扫描、llms.txt adapter，可以预留接口。

## Adapter 输出要求

所有 adapter 必须输出统一的 `CatalogItem`，并尽量补齐：

- 名称
- 类型：MCP Server / Skill / MCP Prompt / MCP Resource / Tool Collection
- 来源
- 描述
- 标签
- 维护者
- 最新版本
- 最近更新时间
- 仓库或主页
- 安装提示
- 能力摘要
- 风险摘要
- 原始 metadata

## 搜索索引字段

必须索引：

- `name`
- `title`
- `description`
- `tags`
- `author`
- `source`
- README 摘要
- `SKILL.md` frontmatter
- MCP tools names/descriptions
- MCP prompt names/descriptions
- install command
- local notes

## 默认排序公式

第一版可以实现简化公式，但字段需要预留：

```text
score =
  text_relevance * 0.45
+ source_trust * 0.15
+ recent_update * 0.10
+ health_score * 0.10
+ popularity * 0.10
+ favorite_boost * 0.05
+ version_freshness * 0.05
- risk_penalty
```

MVP 可以先让 `text_relevance`、`source_trust`、`recent_update`、`favorite_boost` 生效，健康、版本和热度在后续阶段补齐。

## 去重规则

按优先级处理：

1. 官方 Registry ID。
2. GitHub `owner/repo`。
3. normalized homepage URL。
4. Skill 使用 `name + author/source + content hash`。
5. 同名但来源不同的项目不强行合并，只提示“可能相关”。

## 建议任务拆分

1. 定义 `SourceAdapter` trait / interface。
2. 实现 adapter registry，按 source kind 分发。
3. 实现 Official MCP Registry 拉取和解析。
4. 实现 Local folder skills 扫描：
   - 递归查找 `SKILL.md` 或 `skill.md`
   - 解析 frontmatter
   - 统计 scripts、references、assets
   - 计算 content hash
5. 实现 Custom JSON catalog 读取和 schema 校验。
6. 实现 GitHub repo adapter：
   - 获取 README
   - 获取 release/tag
   - 检查 `SKILL.md`、`server.json`、`package.json`
7. 实现 `sources_sync(source_id, on_event)`。
8. 实现 `catalog_refresh_index(on_event)`。
9. 实现基础搜索：
   - `catalog_search(query, filters, sort)`
   - `catalog_get(item_id)`
10. 把 source sync 和 index build 写入 ActivityJob。

## 验收标准

1. 用户启用至少 3 个来源后，Discover 能搜到跨来源结果。
2. 本地 skills 目录中有效的 `SKILL.md` 能进入 catalog。
3. 自定义 JSON catalog 的错误能被用户理解。
4. 同一个 GitHub repo 不会重复显示为多个主结果。
5. 无网络时仍能搜索上次缓存的数据。

## 不在本阶段做

1. 不运行 MCP server。
2. 不运行 skill 脚本。
3. 不做 AI 解释生成。
4. 不自动安装或配置工具。
5. 不做全网爬虫。

