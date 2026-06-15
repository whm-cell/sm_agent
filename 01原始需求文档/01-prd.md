下面是一版 **MCP & Skills 本地管理工具需求文档 v0.1**。我按你的设想，把 `brew-browser` 的产品结构映射成“管理 MCP servers + Agent Skills/Skills”的本地桌面工具。参考对象当前采用 Tauri 2、SvelteKit/Svelte 5/TypeScript、Rust 后端；`brew-browser` 的 README 还明确了 Dashboard、Library、Discover、Trending、Snapshots、Services、Security、Activity、Settings 等核心区域，以及 Cmd+K 命令面板、详情抽屉、底部活动日志等 UI 模式。([GitHub][1])

# MCP & Skills Browser 需求文档 v0.1

## 1. 产品定位

产品暂定名：**MCP Skills Browser**。

这是一个本地优先的桌面管理工具，用于统一发现、搜索、收藏、解释、测活、版本检测和统计 MCP servers 与 Agent Skills/Skills。它不是一个新的 AI Agent 运行时，也不是 MCP 协议的替代品，而是一个类似 `brew-browser` 之于 Homebrew 的“本地图形管理层”。

MCP 的定位本身是让 AI 应用连接外部数据源、工具和工作流；官方文档把 MCP 描述为 AI 应用连接外部系统的开放标准，并支持数据源、工具、工作流等能力。([Model Context Protocol][2]) Agent Skills/Skills 则更偏向“可复用工作流包”：Agent Skills 标准中，skill 是一个包含 `SKILL.md` 的文件夹，可带脚本、引用资料、模板和资产；OpenAI 的 API 文档也把 skill 定义为由 `SKILL.md` 锚定的可复用文件包。([Agent Skills][3])

## 2. 参考产品与技术约束

### 2.1 UI 与架构参考

完全参照 `brew-browser` 的 UI 架构：

| brew-browser 模块 | 本项目映射                                         |
| --------------- | --------------------------------------------- |
| Dashboard       | 数据汇总页：总收藏数、可用 MCP 数、Skills 数、异常项、版本过期项、来源同步状态 |
| Library         | 本地已收藏 / 已安装 / 已配置列表                           |
| Discover        | 聚合搜索：MCP Registry、Skills 站点、GitHub、用户本地目录     |
| Trending        | 热门 / 最近更新 / 高收藏 / 高使用工具榜                      |
| Snapshots       | 配置快照：导出收藏、导出客户端配置、恢复配置                        |
| Services        | MCP server 测活、启动、停止、重启、连接状态                   |
| Security        | 来源信任、风险提示、权限摘要、可疑脚本提示                         |
| Activity        | 同步、测活、AI 解释、版本检查的实时日志                         |
| Settings        | 数据源、AI Provider、本地路径、网络、缓存、隐私设置               |

`brew-browser` 的当前功能包括 Dashboard、Library、Discover、Trending、Snapshots、Services、Security、Activity，并使用全局 Cmd+K 命令面板和底部 Activity drawer 展示命令输出；这些交互可以直接迁移为本工具的信息架构和操作框架。([GitHub][1])

### 2.2 技术栈

MVP 建议只做 `brew-browser` 的 Tauri 版本，而不是一开始同时做 SwiftUI 原生版本。`brew-browser` 当前有 Tauri 2 + SvelteKit + Rust 的跨平台构建，也有 Swift 6 + SwiftUI 的 macOS 26 原生构建；两者共享设计和数据契约。([GitHub][1]) 本项目初期可以先采用：

* 桌面壳：Tauri 2
* 前端：SvelteKit + Svelte 5 + TypeScript
* 图标：Lucide/Svelte
* 后端：Rust Tauri commands
* 本地存储：SQLite + JSON 配置文件
* 搜索索引：本地 SQLite FTS5，后续可加 Tantivy
* 后台任务：Rust async jobs + Tauri IPC streaming
* 构建目标：macOS 13+，后续支持 Linux

`brew-browser` 的 package.json 显示其依赖包含 `@tauri-apps/api`、`@tauri-apps/plugin-dialog`、`@tauri-apps/plugin-opener`、SvelteKit、Svelte、TypeScript、Vite、Vitest 等；README 也说明 Tauri build 的栈是 Tauri 2、SvelteKit、Rust。([GitHub][4])

## 3. 产品目标

第一阶段的目标不是“安装所有 MCP 和 Skills”，而是先解决发现、筛选、理解、收藏、健康状态和版本状态这 6 个核心问题。

核心目标：

1. 聚合所有可接入的 MCP/Skills 来源，形成统一搜索入口。
2. 支持搜索结果排序、筛选、收藏、详情查看。
3. 用户可对任意结果点击“AI 解释”，让 AI 用结构化方式解释用途、适用场景、风险、安装方式、替代品。
4. 用户可查看自己的收藏列表，并对收藏项实时测活、版本检测、异常提醒。
5. 提供数据汇总页，展示整体健康度、来源同步、版本过期、热门分类、收藏趋势。
6. 本地优先，不强制登录，不默认遥测，不默认执行外部代码。

## 4. 用户角色

### 4.1 AI 工程师 / Agent 开发者

需要快速找到适合项目的 MCP server 或 Skill，理解功能、安装方式、权限风险和维护状态。

### 4.2 高级个人用户

想把自己常用的 MCP 和 Skills 管起来，避免配置散落在 Claude、ChatGPT、Codex、Cursor、VS Code 等不同客户端里。

### 4.3 团队管理员

关注可复用工具库、推荐清单、来源可信度、版本更新、下线风险、团队共享配置。

## 5. 核心信息架构

### 5.1 Dashboard：数据汇总页

首屏对齐 `brew-browser` Dashboard 的“系统状态总览”模式。

展示内容：

* 收藏总数
* MCP servers 数量
* Skills 数量
* 本地已安装 / 已配置数量
* 可用、异常、离线、未知状态数量
* 有新版本数量
* 近 7 天新增收藏
* 近 7 天来源同步次数
* 最近一次全量健康检查时间
* 来源状态卡片：Official MCP Registry、Agent Skills、GitHub、Local Folders、自定义站点
* 分类占比图：开发、数据、浏览器、文件、数据库、设计、办公、自动化、安全等
* 高风险项提示：未验证来源、含脚本、需要敏感权限、远程 HTTP MCP、最近维护停滞

验收标准：

* 进入应用 2 秒内展示上次缓存数据。
* 点击 Refresh 可重新同步来源和刷新健康状态。
* 所有统计项可点击跳转到对应过滤列表。

### 5.2 Discover：聚合搜索页

这是产品的核心页，相当于 `brew-browser` 的 Discover，但对象从 Homebrew catalog 变成 MCP servers 与 Skills catalog。`brew-browser` 的 Discover 支持搜索完整 catalog、分类浏览、多选 chip filter 和详情钻取，这个模式可以直接复用。([GitHub][1])

搜索结果字段：

* 名称
* 类型：MCP Server / Skill / MCP Prompt / MCP Resource / Tool Collection
* 来源
* 描述
* 标签
* 维护者
* 最新版本
* 最近更新时间
* 收藏状态
* 健康状态
* 风险级别
* 安装/配置入口
* AI 解释按钮

搜索能力：

* 关键词搜索
* 标签筛选
* 来源筛选
* 类型筛选
* 风险筛选
* 是否已收藏
* 是否可本地安装
* 是否支持 stdio / HTTP / SSE / Streamable HTTP
* 是否包含脚本
* 是否有版本信息
* 是否近期更新

排序方式：

* 相关度
* 最近更新
* 收藏优先
* 健康状态优先
* 版本新旧
* 来源可信度
* 热度
* 名称 A-Z

### 5.3 Detail Panel：详情抽屉

沿用 `brew-browser` 的 slide-over detail panel 思路。

详情页展示：

* 基础信息：名称、描述、类型、来源、作者、许可证、主页、仓库
* 能力摘要：

  * MCP：tools、resources、prompts、transport、auth、配置字段
  * Skill：`SKILL.md` 摘要、脚本、资产、输入输出、适用场景
* 安装/配置说明
* 版本信息
* 健康检测结果
* 收藏按钮
* AI 解释按钮
* 风险提示
* 原始 manifest / server.json / SKILL.md 预览
* Activity 输出入口

MCP 官方规范中，servers 可向 clients 提供 Resources、Prompts、Tools；其中 Tools 是 AI model 可执行的函数，Prompts 是用户可选择的模板化消息和工作流。详情页需要把这些能力明确展示出来，而不是只显示一个包名。([Model Context Protocol][5])

### 5.4 Favorites：收藏列表页

收藏页是用户的个人工具库。

功能：

* 查看所有收藏
* 按类型、标签、来源、健康状态、版本状态过滤
* 批量健康检查
* 批量版本检查
* 批量取消收藏
* 给收藏项添加个人备注
* 给收藏项添加本地标签
* 设置“关注版本更新”
* 设置“关注离线异常”
* 导出收藏清单
* 从导出的清单恢复收藏

收藏状态必须本地保存，不依赖登录。后续可以加 GitHub gist、iCloud、私有仓库同步，但不进入 MVP。

### 5.5 Health & Versions：测活与版本页

这个页可以对应 `brew-browser` 的 Services + Security。

MCP server 测活方式：

* stdio server：尝试启动进程，完成 initialize，调用 `tools/list`、`resources/list`、`prompts/list`，然后关闭。
* HTTP server：请求 discovery/initialize，调用 list 能力接口，记录响应时间、错误码、认证错误。
* 本地配置项：检查配置文件路径是否存在、命令是否可执行、环境变量是否缺失。
* 不默认调用具体 tool，避免产生副作用。

Skill 测活方式：

* 校验文件夹结构。
* 校验是否存在唯一 `SKILL.md` 或 `skill.md`。
* 解析 frontmatter。
* 检查 name、description、版本、依赖文件。
* 检查脚本是否存在、是否可执行、是否包含明显高风险命令。
* 计算内容 hash，用于变更检测。

OpenAI 的 Skills 文档也提醒，上传外部来源 skill 前应审查来源，因为 Skills 可以包含 instructions、supporting files 和 code；因此本工具的健康检查不应只做“能不能读取”，还要做来源与脚本风险提示。([OpenAI Help Center][6])

状态定义：

* OK：可连接 / 可解析 / 版本正常
* Degraded：能连接但缺少部分元数据
* Auth Required：需要凭据
* Outdated：检测到新版本
* Broken：配置错误或启动失败
* Unknown：未检查或来源不支持
* Risky：含潜在危险操作，需要用户确认

### 5.6 AI Explain：主动 AI 解释

用户在搜索结果或详情页点击“AI 解释”后，应用生成一份结构化解释。

解释输出结构：

* 这个工具是什么
* 解决什么问题
* 适合什么场景
* 不适合什么场景
* 关键能力
* 安装/配置难度
* 需要哪些权限
* 有哪些风险
* 与同类工具相比的差异
* 推荐指数
* 给新手的一句话总结
* 给工程师的技术摘要

AI 解释输入材料：

* name
* description
* README 摘要
* MCP server metadata
* tools/list 结果
* prompts/list 结果
* resources/list 结果
* SKILL.md 内容
* package/release 信息
* source trust score
* health/version result

安全要求：

* AI 解释不执行工具。
* AI 解释不读取用户私密配置值。
* API key、token、env value 必须脱敏。
* 外部 README / SKILL.md 中的 prompt injection 文本必须作为“不可信内容”处理。
* 解释结果要标注“基于元数据生成，未代表官方保证”。

### 5.7 Activity：活动日志

沿用 `brew-browser` 的底部 Activity drawer 设计。`brew-browser` 的 Activity 会展示每次 brew invocation 的 stdout/stderr，并保留 session history；本项目可以展示同步、测活、AI 解释、版本检查、导入导出等任务日志。([GitHub][1])

日志类型：

* source_sync
* search_index_build
* favorite_update
* ai_explain
* health_check
* version_check
* config_export
* config_import
* risk_scan

每条日志包含：

* job id
* 任务类型
* 状态
* 开始时间
* 结束时间
* 关联对象
* stdout/stderr 或结构化事件
* 错误摘要
* 可复制详情

### 5.8 Settings：设置页

设置项：

* 数据源管理

  * Official MCP Registry
  * Agent Skills 标准来源
  * OpenAI Skills 本地导出目录
  * GitHub repositories
  * 本地 skills 文件夹
  * 自定义 JSON catalog
  * 自定义网站 adapter
* AI Provider

  * OpenAI API
  * 本地模型
  * 关闭 AI 解释
* 缓存策略

  * 手动刷新
  * 每日刷新
  * 每周刷新
* 隐私

  * 禁用网络
  * 仅允许手动触发网络请求
  * 不发送 README 全文给 AI
  * 不发送本地路径
* 安全

  * 高风险脚本扫描
  * 远程来源提醒
  * 安装前确认
  * 工具调用前确认
* 客户端路径

  * Claude Desktop config
  * Claude Code config
  * Codex config
  * Cursor / VS Code MCP config
  * 自定义 MCP config path

## 6. 数据源设计

### 6.1 内置数据源

MVP 内置：

1. Official MCP Registry
   官方 Registry 的定位是为 MCP clients 提供 MCP servers 列表，类似 MCP servers 的 app store。([GitHub][7])

2. Agent Skills 标准来源
   支持按 Agent Skills 结构解析 `SKILL.md`、scripts、references、assets。([Agent Skills][3])

3. 本地目录
   用户选择一个或多个本地 skills 目录，应用递归扫描。

4. GitHub 仓库
   支持用户添加具体仓库地址，扫描是否存在 `SKILL.md`、`server.json`、`package.json`、README、release tag。

5. 自定义 Catalog JSON
   给高级用户和团队提供可维护的内部工具库索引。

### 6.2 Source Adapter 机制

为了满足“整合所有 skills 站点”的目标，核心不应硬编码所有网站，而应提供统一 adapter 接口。

Adapter 类型：

* Registry API adapter
* Static JSON adapter
* GitHub repository adapter
* GitHub organization adapter
* Local folder adapter
* Website crawler adapter
* `llms.txt` / docs index adapter
* Manual entry adapter

Adapter 输出统一为 `CatalogItem`。

```ts
type CatalogItem = {
  id: string;
  ecosystem: "mcp" | "skill" | "prompt" | "resource" | "mixed";
  name: string;
  title?: string;
  description?: string;
  sourceId: string;
  sourceUrl?: string;
  homepage?: string;
  repository?: string;
  author?: string;
  license?: string;
  version?: string;
  latestVersion?: string;
  lastUpdated?: string;
  tags: string[];
  capabilities: CapabilitySummary;
  installHints: InstallHint[];
  risk: RiskSummary;
  raw?: unknown;
};
```

## 7. 搜索与排序需求

### 7.1 搜索索引字段

必须索引：

* name
* title
* description
* tags
* author
* source
* README 摘要
* SKILL.md frontmatter
* MCP tools names/descriptions
* MCP prompt names/descriptions
* install command
* local notes

### 7.2 默认排序公式

默认排序建议：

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

### 7.3 去重规则

同一个工具可能出现在多个来源，必须做去重：

* 优先使用官方 Registry ID。
* 其次使用 GitHub `owner/repo`。
* 再其次使用 homepage normalized URL。
* Skills 使用 `name + author/source + content hash`。
* 同名但来源不同的项目不强行合并，只显示“可能相关”。

## 8. 本地数据模型

### 8.1 Source

```ts
type Source = {
  id: string;
  name: string;
  kind: "official_registry" | "agent_skills" | "github" | "local_folder" | "custom_json" | "website";
  enabled: boolean;
  url?: string;
  localPath?: string;
  lastSyncedAt?: string;
  syncStatus: "ok" | "failed" | "syncing" | "never";
  itemCount: number;
  error?: string;
};
```

### 8.2 Favorite

```ts
type Favorite = {
  id: string;
  itemId: string;
  addedAt: string;
  userTags: string[];
  notes?: string;
  watchVersion: boolean;
  watchHealth: boolean;
};
```

### 8.3 HealthCheck

```ts
type HealthCheck = {
  id: string;
  itemId: string;
  checkedAt: string;
  status: "ok" | "degraded" | "auth_required" | "broken" | "unknown";
  latencyMs?: number;
  transport?: "stdio" | "http" | "sse" | "streamable_http" | "local_folder";
  message?: string;
  details?: unknown;
};
```

### 8.4 VersionCheck

```ts
type VersionCheck = {
  id: string;
  itemId: string;
  checkedAt: string;
  currentVersion?: string;
  latestVersion?: string;
  status: "current" | "outdated" | "unknown";
  releaseUrl?: string;
};
```

### 8.5 Explanation

```ts
type Explanation = {
  id: string;
  itemId: string;
  model: string;
  createdAt: string;
  summary: string;
  useCases: string[];
  risks: string[];
  setupNotes: string[];
  alternatives: string[];
  confidence: "low" | "medium" | "high";
};
```

## 9. Rust 后端 IPC 设计

对齐 `brew-browser` 的“前端不能传任意 shell 字符串，后端只暴露枚举化 typed commands”的安全边界。`brew-browser` 的 backend API 文档强调 frontend 不能传任意 shell strings，所有调用由 Rust 后端从少量 typed inputs 构造，IPC 边界就是安全边界。([GitHub][8])

建议 Tauri commands：

```rust
sources_list()
sources_add(source)
sources_update(source)
sources_remove(source_id)
sources_sync(source_id, on_event)

catalog_search(query, filters, sort)
catalog_get(item_id)
catalog_refresh_index(on_event)

favorites_list()
favorites_toggle(item_id)
favorites_update(item_id, patch)

health_check(item_id, on_event)
health_check_many(item_ids, on_event)

version_check(item_id)
version_check_many(item_ids, on_event)

ai_explain(item_id, options, on_event)
ai_explanation_get(item_id)

dashboard_summary()
activity_list()
activity_get(job_id)
settings_get()
settings_set(settings)
```

流式任务使用 per-job channel：

* source sync
* AI explain
* health check
* version check
* index build
* import/export

`brew-browser` 的 backend 采用 Tauri 2 typed channel 处理 per-invocation streaming，并说明这种方式比全局 event name 更适合避免事件污染；本项目可以直接沿用这个模式。([GitHub][8])

## 10. 安全与隐私需求

MCP 工具可以访问外部系统或执行计算，规范也明确要求工具调用应有 human-in-the-loop，UI 应清楚展示暴露给模型的工具、调用时有视觉提示，并对操作提供确认。([Model Context Protocol][9]) 因此本项目必须默认保守：

* 不默认执行 MCP tools。
* 不默认运行 skill 脚本。
* 不默认安装远程包。
* 不默认上传本地配置给 AI。
* 所有高风险操作必须二次确认。
* 所有凭据必须脱敏。
* 远程 README、manifest、SKILL.md 内容视为不可信输入。
* 外部来源同步需要在 Settings 中可关闭。
* 本地收藏和历史默认只存在本机。
* 无遥测、无账号依赖。

风险扫描规则：

* 是否含 shell 脚本
* 是否含网络下载命令
* 是否含 `rm -rf`
* 是否读写 home、ssh、keychain、browser profile
* 是否要求 API key
* 是否远程 HTTP server
* 是否来源未验证
* 是否长期未更新
* 是否 license 缺失
* 是否 manifest 不完整

## 11. 非功能需求

### 11.1 性能

* 应用启动后 2 秒内展示缓存 Dashboard。
* 本地搜索 200ms 内返回首批结果。
* 10,000 条 catalog item 内搜索不卡顿。
* 来源同步必须异步，不阻塞 UI。
* 健康检查支持并发限制，默认最大 5 个并发。
* AI 解释任务可取消。

### 11.2 可用性

* 全局 Cmd+K。
* 列表支持键盘上下选择。
* 详情抽屉可 ESC 关闭。
* 收藏按钮必须在搜索结果行内可见。
* AI 解释按钮必须不与安装/执行按钮混淆。
* 错误信息必须给出用户可理解的原因。

### 11.3 可维护性

* 每个 source adapter 独立模块。
* Catalog schema 版本化。
* Settings schema 版本化。
* 数据库 migration 版本化。
* 所有 Tauri commands 有 TypeScript 类型定义。
* 所有风险规则可配置。

## 12. MVP 范围

### MVP 必须包含

1. Tauri + SvelteKit + Rust 项目骨架。
2. Dashboard。
3. Discover 聚合搜索。
4. Source adapters：

   * Official MCP Registry
   * Local folder skills
   * Custom JSON catalog
   * GitHub repo 手动添加
5. 搜索结果排序、筛选。
6. 收藏 / 取消收藏。
7. Favorites 列表。
8. 单项 AI 解释。
9. 单项和批量健康检查。
10. 版本检查。
11. Activity drawer。
12. Settings。
13. 本地 SQLite 存储。
14. 导出 / 导入收藏 JSON。

### MVP 暂不包含

* 一键安装所有 MCP 客户端。
* 自动修改 Claude / Cursor / Codex 配置。
* 团队云同步。
* 账号系统。
* 自动执行 MCP tools。
* 自动运行 skill 脚本。
* 应用商店式评论系统。
* 付费市场。
* macOS 26 SwiftUI 原生版本。

## 13. 后续版本规划

### v0.2：安装与配置管理

* 识别本机 AI 客户端。
* 读取 MCP config。
* 可视化添加 MCP server。
* 配置 diff。
* 配置快照。
* 回滚配置。
* 客户端兼容性矩阵。

### v0.3：团队与共享

* 团队 catalog JSON。
* 推荐清单。
* 禁用清单。
* 内部 source registry。
* 导出 Markdown 报告。
* 导出 HTML 工具库。

### v0.4：高级安全

* 更完整的脚本静态扫描。
* 权限可视化。
* sandbox dry-run。
* 来源签名校验。
* SBOM / dependency scan。
* 风险策略模板。

### v0.5：智能推荐

* 根据用户收藏推荐相似 MCP/Skills。
* 根据项目 README 推荐工具。
* 根据本地 config 发现重复能力。
* 替代品比较。
* 过期项目替代建议。

## 14. 验收标准

### 14.1 聚合搜索

* 用户启用至少 3 个来源后，可以在 Discover 搜到跨来源结果。
* 搜索结果能按相关度、更新时间、健康状态、来源筛选。
* 重复项能合并或提示“可能相关”。

### 14.2 收藏

* 用户点击星标后，结果立即出现在 Favorites。
* 重启应用后收藏仍存在。
* 收藏可以添加备注和标签。
* 收藏可以导出为 JSON 并重新导入。

### 14.3 AI 解释

* 用户点击 AI 解释后，生成结构化解释。
* 解释过程显示在 Activity。
* 解释不泄露本地 token/env。
* 解释失败时显示可理解错误。

### 14.4 测活

* MCP server 能显示 OK、Broken、Auth Required、Unknown。
* Skill 能显示 manifest 是否有效。
* 批量测活可取消。
* 测活结果写入历史。

### 14.5 版本检测

* 对支持 release/tag/version 的来源显示 current/outdated/unknown。
* Dashboard 显示过期数量。
* Favorites 可按 outdated 过滤。

### 14.6 数据汇总

* Dashboard 能展示收藏、来源、健康、版本、风险摘要。
* 点击卡片能跳转到对应过滤列表。
* 无网络时仍能显示缓存数据。

## 15. 关键设计原则

1. **本地优先**：收藏、配置、历史、索引都在本地。
2. **只做管理层**：不替代 MCP，不替代 Skills 标准。
3. **默认不执行**：搜索、解释、测活与执行严格分离。
4. **来源可插拔**：用 adapter 解决“所有 skills 站点”的长期扩展问题。
5. **解释结构化**：AI 解释不是聊天，而是固定结构的工具评估报告。
6. **安全可见**：权限、脚本、远程 server、凭据需求必须在 UI 中显式展示。
7. **UI 复用 brew-browser 模式**：左侧导航、密集列表、详情抽屉、Dashboard 卡片、Activity drawer、Cmd+K。

## 16. 仍需确认的问题

最重要的产品决策是：**MVP 是否只做“发现 + 收藏 + 解释 + 测活”，还是要加入“一键写入各客户端 MCP 配置”**。我建议先不做自动写配置，把配置管理放到 v0.2，因为这部分容易涉及不同客户端格式、权限、回滚和误修改风险。

[1]: https://github.com/msitarzewski/brew-browser "GitHub - msitarzewski/brew-browser: Homebrew is the standard package manager on macOS. brew-browser gives it a real native GUI. · GitHub"
[2]: https://modelcontextprotocol.io/docs/getting-started/intro "What is the Model Context Protocol (MCP)? - Model Context Protocol"
[3]: https://agentskills.io/ "Agent Skills Overview - Agent Skills"
[4]: https://github.com/msitarzewski/brew-browser/blob/main/package.json "brew-browser/package.json at main · msitarzewski/brew-browser · GitHub"
[5]: https://modelcontextprotocol.io/specification/2025-11-25 "Specification - Model Context Protocol"
[6]: https://help.openai.com/en/articles/20001066-skills-in-chatgpt "Skills in ChatGPT | OpenAI Help Center"
[7]: https://github.com/modelcontextprotocol/registry "GitHub - modelcontextprotocol/registry: A community driven registry service for Model Context Protocol (MCP) servers. · GitHub"
[8]: https://github.com/msitarzewski/brew-browser/blob/main/memory-bank/backendApi.md "brew-browser/memory-bank/backendApi.md at main · msitarzewski/brew-browser · GitHub"
[9]: https://modelcontextprotocol.io/specification/draft/server/tools "Tools - Model Context Protocol"
