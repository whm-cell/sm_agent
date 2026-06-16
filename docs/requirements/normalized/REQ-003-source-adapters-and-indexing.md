# REQ-003 Source Adapters and Indexing

更新时间：2026-06-16
需求编号：REQ-003
来源文档：REQDOC-001
需求标题：来源适配器和本地搜索索引
状态：已完成

## 背景

PRD 要求实现“聚合所有可接入 MCP/Skills 来源”的第一版能力，并统一转换为 `CatalogItem`。

## 目标

- 内置 Official MCP Registry、Local folder skills、Custom JSON catalog、GitHub repository adapter。
- 将不同来源统一转换为 `CatalogItem`。
- 建立可搜索、可过滤、可去重的本地索引。
- 将同步和索引构建写入 ActivityJob。

## 范围

### 包含

- `SourceAdapter` trait/interface。
- adapter registry 与 source kind 分发。
- Official MCP Registry 拉取和解析。
- 本地 `SKILL.md` / `skill.md` 扫描、frontmatter 解析、scripts/references/assets 摘要和 content hash。
- Custom JSON catalog 读取和 schema 校验。
- GitHub repo adapter，用于手动添加的具体 repo。
- `sources_sync(source_id, on_event)`、`catalog_refresh_index(on_event)`、`catalog_search(...)`、`catalog_get(item_id)`。
- Discover 基础 sync/search entry 和 user-facing adapter/indexing error display。

### 不包含

- 运行 MCP server。
- 运行 skill scripts。
- AI 解释生成。
- 自动安装或配置工具。
- 全网爬虫、GitHub organization 全量扫描、通用 website crawler。

## 验收条件

- 用户启用至少 3 个来源后，Discover 能搜到跨来源结果。
- 本地 skills 目录中有效的 `SKILL.md` 能进入 catalog。
- 自定义 JSON catalog 的错误能被用户理解。
- 同一个 GitHub repo 不会重复显示为多个主结果。
- 无网络时仍能搜索上次缓存的数据。

## 依赖与前置条件

- 需要 WS-02 的 Source、CatalogItem、ActivityJob、settings 和搜索表结构。

## 风险与待澄清项

- 外部 README、manifest 和 `SKILL.md` 必须按不可信内容处理。
- 官方 registry、GitHub API 和第三方来源的网络错误需要可解释。
- 当前已实现 local skill scan、local custom JSON file parse、Official/GitHub bounded parser fixtures、custom JSON / Official Registry / GitHub Repository backend-mediated network sync、cached search/get、Discover 基础 sync/search/detail/favorite/filter/sort/refresh bridge、重复 sync/GitHub duplicate-upsert 不重复显示和 URL/SSRF fixtures。
- Network source cache 已接入 `cache_ttl_minutes`：TTL 内复用 fresh cache，TTL 过期后 conditional revalidation，`sources_sync.forceRefresh=true` 可触发 backend revalidation，fetch/parse 失败时 stale fallback summary 包含 cache age。
- 当前 GitHub adapter 仅覆盖 repository metadata endpoint；不使用 token、不读取 private repo、不二次拉取 README/release/tag 列表。

## 关联工作流

- WS-03：Source Adapters and Indexing

## 关联阶段

- STAGE-02：Source Adapters and Indexing
