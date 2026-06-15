# Step 02 - Data Model, Storage, and Settings

来源：`01原始需求文档/01-prd.md`

## 阶段目标

建立本地优先的数据底座，让后续的数据源同步、搜索、收藏、测活、版本检测、AI 解释都能写入统一模型。本阶段优先解决 schema、migration、settings 和本地缓存，不先追求完整 UI。

## 本阶段范围

1. 设计并实现 SQLite 数据库。
2. 建立 schema version 和 migration 机制。
3. 落地核心数据模型：
   - Source
   - CatalogItem
   - Favorite
   - HealthCheck
   - VersionCheck
   - Explanation
   - ActivityJob
   - Settings
4. 建立本地 JSON 配置文件，用于保存用户路径、AI Provider、隐私选项、缓存策略等。
5. 建立数据脱敏和敏感字段规则。

## 核心模型

### Source

用于描述数据来源，包括官方 Registry、本地目录、GitHub repo、自定义 JSON、网站 adapter 等。

必须字段：

- `id`
- `name`
- `kind`
- `enabled`
- `url`
- `localPath`
- `lastSyncedAt`
- `syncStatus`
- `itemCount`
- `error`

### CatalogItem

统一承载 MCP Server、Skill、Prompt、Resource、Tool Collection 等搜索对象。

必须字段：

- `id`
- `ecosystem`
- `name`
- `title`
- `description`
- `sourceId`
- `sourceUrl`
- `homepage`
- `repository`
- `author`
- `license`
- `version`
- `latestVersion`
- `lastUpdated`
- `tags`
- `capabilities`
- `installHints`
- `risk`
- `raw`

### Favorite

保存用户本地收藏、标签、备注和关注选项。

必须字段：

- `id`
- `itemId`
- `addedAt`
- `userTags`
- `notes`
- `watchVersion`
- `watchHealth`

### Settings

至少覆盖：

- 数据源启用状态
- 本地 skills 文件夹路径
- 自定义 JSON catalog 路径
- GitHub repo 手动添加清单
- AI Provider 开关和配置
- 缓存策略
- 隐私策略
- 安全扫描策略
- 客户端配置路径，仅记录路径，不自动写入

## 建议任务拆分

1. 创建 SQLite 初始化流程。
2. 创建 migration 表和版本记录。
3. 创建 sources、catalog_items、favorites、health_checks、version_checks、explanations、activity_jobs、settings 表。
4. 给 catalog_items 建立去重字段：
   - official registry id
   - GitHub `owner/repo`
   - normalized homepage
   - skill content hash
5. 建立 FTS5 表或虚拟表，为后续搜索准备。
6. 实现 settings 读写 command：
   - `settings_get()`
   - `settings_set(settings)`
7. 实现 sources 基础 command：
   - `sources_list()`
   - `sources_add(source)`
   - `sources_update(source)`
   - `sources_remove(source_id)`
8. 增加数据脱敏工具函数：
   - token
   - api key
   - secret
   - env value
   - local home path

## 验收标准

1. 首次启动可以创建数据库和默认 settings。
2. 重启应用后 settings 和 sources 仍然存在。
3. migration 可重复执行且不会破坏已有数据。
4. favorites、health、version、explanation 都能引用 catalog item。
5. 敏感字段不会进入 activity 明文日志。

## 不在本阶段做

1. 不实现真实 source sync。
2. 不实现搜索排序公式。
3. 不实现健康检查逻辑。
4. 不接入真实 AI Provider。
5. 不做客户端配置自动修改。

