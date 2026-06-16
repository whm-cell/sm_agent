# Stage-02 Source Adapters and Indexing Handoff

更新时间：2026-06-16
阶段：STAGE-02
任务：source-adapters-indexing-first-slice
状态：已完成

## 需求与工作流标识

- Requirement IDs：REQ-003
- Workstream IDs：WS-03

## 本任务目标

- 启动 STAGE-02 source adapter / indexing 工作。
- 先落地可测试的 adapter boundary：local skill scan、local custom JSON parse、Official/GitHub bounded parser fixtures、backend-mediated custom JSON / Official Registry / GitHub Repository network fetch、TTL/stale cache、cached catalog search/get。
- 保持 STAGE-01 安全边界：不执行 scripts、不运行 MCP tools、不发起未登记或未受控网络请求、不写客户端配置。

## 已完成内容

- 新增 `src-tauri/src/adapters.rs`，包含 `SourceAdapter` trait、local skill directory adapter、custom JSON file adapter 和 `sources_sync` orchestration。
- 新增 `src-tauri/src/network.rs`，提供 `validate_https_network_url()` 和 SSRF deny fixtures。
- 新增 `sources_sync` command，当前执行 local skill directory、local custom JSON file，以及 gated custom JSON / Official Registry / GitHub Repository network sync。
- 新增 `catalog_search` 与 `catalog_get` commands，读取 cached catalog，不发网络请求。
- Local `SKILL.md` scanner 会解析 frontmatter `name` / `description`，计算 content hash，记录 scripts/references/assets 摘要，但不读取或执行 scripts。
- Custom JSON parser 支持 `{ "items": [...] }` 结构，并把 invalid schema 映射成可理解 validation error。
- Discover UI 已接入 `sources_sync` 和 `catalog_search`：每个来源有显式 `Sync` 按钮，Catalog Search 支持 query/type/source 过滤，sync/search error 通过用户可见 error panel 展示。
- Discover 搜索结果已接入 `catalog_get` detail panel 和现有 `favorites_upsert/favorites_delete` bridge；用户可从结果列表或详情面板保存/移除 favorite。
- Discover 搜索结果已接入 favorite/source-kind/metadata-key 前端视图筛选，以及 name/source/type/updated 稳定排序；browser preview 的 sample catalog seed 会同步 seed default sources，以匹配后端行为。
- `sources_sync` 已新增 typed `forceRefresh` request flag；network source 在 TTL 内也可由 Discover `Refresh` 入口触发 backend revalidation，但 frontend 仍不直接 external fetch。
- Browser preview fallback 保持无 Tauri 后端时的 honest boundary：点击 sync 会显示 backend-required validation error，不模拟真实扫描或网络。
- AppShell/Sidebar/Discover 表单已补齐 390px 窄屏布局，去除全局 960px 最小宽度。
- Network source adapter 已接入 backend-mediated network：Settings `networkEnabled` 和 source `networkAllowed` 双 gate、10s timeout、manual redirect recheck、host revalidation、512KiB response cap、ETag/Last-Modified conditional request、SQLite stale cache fallback。
- Network source cache 已接入 `cache_ttl_minutes`：TTL 内直接复用 fresh cache，TTL 过期后执行 conditional request；`forceRefresh=true` 只跳过 fresh-cache reuse 并触发 backend revalidation，不跳过 Settings/source gate、URL/SSRF、redirect、timeout 或 response cap；stale fallback 和 fresh cache reuse 的 summary 会显示 cache age。
- 新增 `src-tauri/src/source_parsers.rs`，提供 Official Registry server JSON parser 和 GitHub repository JSON parser；真实请求由 `adapters.rs` 的 backend-mediated network pipeline 统一触发。
- GitHub parser 只保存 bounded README excerpt 和 release/repo metadata，不保存 README 全文、token 或 raw external payload。
- Official Registry source root 会规范到 `/v0/servers`；GitHub `github.com/owner/repo` 会规范到 `https://api.github.com/repos/owner/repo`。
- `sources_sync` 对 custom JSON / Official Registry / GitHub Repository network 成功路径返回 `network` side-effect class；local file / local skill sync 仍返回 `localWrite`。
- GitHub repository adapter 已补 duplicate-upsert fixture：同一 source 返回重复 `full_name` 时只保留一个 catalog 主结果。

## 修改文件

- `src-tauri/Cargo.toml`
- `src-tauri/src/adapters.rs`
- `src-tauri/src/network.rs`
- `src-tauri/src/source_parsers.rs`
- `src-tauri/src/storage.rs`
- `src-tauri/src/error.rs`
- `src-tauri/src/types.rs`
- `src-tauri/src/catalog.rs`
- `src-tauri/src/sources.rs`
- `src-tauri/src/commands/catalog.rs`
- `src-tauri/src/commands/sources.rs`
- `src-tauri/src/commands/mod.rs`
- `src-tauri/src/lib.rs`
- `src/lib/api/commands.ts`
- `src/lib/components/AppShell.svelte`
- `src/lib/components/SidebarNav.svelte`
- `src/lib/components/SourcesPanel.svelte`
- `src/lib/stores/favorites.svelte.ts`
- `src/lib/stores/sources.svelte.ts`
- `src/lib/types/ipc.ts`
- `docs/ai/status/stage-02-source-adapters-indexing.md`
- `docs/ai/handoffs/active/stage-02-source-adapters-indexing.md`

## 关键实现决策

- `sources_sync` 按实际路径声明 side-effect：local adapters 是 `localWrite`，network adapters 是 `network`。
- Network source 不再只是 validation gate；真实 fetch 只允许在 Settings network enabled 且 source network allowed 时触发。
- Local custom JSON file path 仍是离线 fixture 路线；custom JSON URL fetch 使用同一 parser/indexer。
- Official Registry / GitHub Repository 使用同一 network cache/stale pipeline，但按 source kind 选择不同 parser。
- `catalog_search` 当前使用 cached catalog filter；FTS/ranking 可在后续切片替换。
- Discover detail/favorite bridge 复用现有 catalog/favorites typed commands，不新增后端 API，也不启动完整 STAGE-03 Favorites 工作。
- Discover view filters/sort 当前在 frontend store 层派生，不新增 IPC；后续只有 FTS/ranking 需要下沉 backend。
- Source sync force refresh 作为 `SourceSyncRequest.forceRefresh` typed flag 暴露，默认 `false` 保持现有 sync 行为；local source 不增加单独语义，network source 走同一 Rust adapter/cache pipeline。
- Catalog command 的 requirement/workstream binding 现在覆盖 `REQ-002/REQ-003` 和 `WS-02/WS-03`。

## 当前未完成项

以下内容不阻塞 STAGE-02 完成，已分配到 STAGE-03 或后续阶段：

- 未实现 GitHub token/keyring auth、private repo 访问、README/release/tag 二次请求或 scheduled sync。
- Discover 已有基础 source sync/search、结果详情、收藏联动、前端视图筛选和稳定排序；FTS/ranking、备注/标签编辑和导入导出仍未实现。
- 未实现 JobRunner streaming/cancellation；当前只写入 `activity_jobs` completed row 和 Activity safe log。

## 已知风险与注意事项

- Local skill scanner 只能读取 metadata，不得执行 `scripts/` 下任何文件。
- Custom JSON file path 是离线 fixture 路线；frontend 仍不得直接读取文件或发起 external fetch。
- Network source sync 现在会存储 capped raw response body 到 `source_sync_cache` 以支持 TTL reuse、force revalidation 和 stale fallback；该 body 不直接展示给 UI，进入 catalog 前必须通过 source-kind parser、validation 和 redaction。
- `cache_ttl_minutes` 当前会影响普通显式 sync：TTL 内复用缓存，不发起 transport request；需要网络 revalidation 时使用 typed `forceRefresh` flag，不允许 frontend 绕过 Rust adapter。
- Catalog search 当前是 cached filter，不是最终 FTS/ranking。
- `activity_jobs` 当前只记录 completed row，不代表 JobRunner streaming/cancellation 已实现。
- Browser preview sync error 是预期边界提示；不要把它当成 Tauri runtime 下 local skill sync 失败。

## 已验证有效的路线

- 先把 adapter output 转为 `CatalogItemDraft`，再复用 `catalog::upsert_catalog_item()` 写入 SQLite。
- 同一 local skill source 重复 sync 应复用稳定 catalog id 并 upsert；adapter tests 已覆盖重复 sync 不重复显示。
- 用 Rust 单元测试覆盖 local skill fixture、custom JSON fixture、Official/GitHub parser fixture、URL/SSRF denylist 和 cached search/get，比先做 UI 更稳。
- Network adapter 先用 fake transport 覆盖 fetch/redirect/cache/stale 行为，再接入 reqwest blocking production transport，避免把真实外网可达性作为单元测试条件。

## 已验证无效的路线

- 不应让 frontend 直接 `fetch()` custom JSON、registry 或 GitHub。
- 不应把 `SKILL.md` 中的 scripts 当作可执行内容。
- 不应把 URL validation 误认为真实网络 adapter 已完成。

## 尚未尝试但建议的路线

- 后续若加入 GitHub auth、README/release/tag 二次请求或 scheduled sync，应先更新 network boundary、backend API contract 和 fake transport tests。
- STAGE-03 应优先补 Favorites 备注/标签编辑、导入导出、Dashboard 缓存数据串联和更完整详情信息；FTS/ranking、JobRunner streaming/cancellation 或 scheduled sync 需要单独切片。

## 已验证命令

```bash
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml adapters::tests
cargo test --manifest-path src-tauri/Cargo.toml source_parsers::tests
cargo test --manifest-path src-tauri/Cargo.toml network::tests
cargo test --manifest-path src-tauri/Cargo.toml
pnpm check
pnpm build
curl -I http://127.0.0.1:5173/
pnpm tauri build --debug --no-bundle --ci
```

Browser smoke：

- `http://127.0.0.1:5173/` Discover：Sources panel、Catalog Search、Seed defaults、Search 和 network-capable source `Refresh` entry 可见。
- Browser preview 点击 local skill source `Sync` 显示 `VALIDATION_ERROR Source sync requires the Tauri backend in this stage slice.`
- Detail/filter/favorite/refresh bridge：Svelte typecheck/build 通过；Playwright smoke 已验证 Favorites seed sample catalog、Discover detail panel、favorite/remove bridge、favorite/source-kind/metadata-key filters、updated sort、network-capable source Refresh entry、Esc 关闭详情、1280px/390px 无水平溢出和 console error 为 0（favicon 404 作为静态资源缺失噪声过滤）。

## Next Best Work Review

- Date：2026-06-16
- Stage：STAGE-02
- Requirement IDs：REQ-003
- Workstream IDs：WS-03
- Completed item：Source adapters and indexing MVP slice.
- Completion evidence：local/custom/Official/GitHub adapters、cached search/get、TTL/stale/force refresh、GitHub duplicate-upsert 和 Discover bridge 均有测试或 smoke 证据。
- New evidence：`github_repository_sync_upserts_duplicate_repo_results` 覆盖了同一 GitHub repo 不重复显示的验收口径。
- Planned next item：切换到 `REQ-004 / WS-04 / STAGE-03`。
- Decision：pivot
- User confirmation required：no；用户已确认可以进入下一步。
- Governance updates：handoff、status、traceability、working-context、index 和 changelog 已更新。

## 下一位 Agent 的第一步动作

切换到 `REQ-004 / WS-04 / STAGE-03`：先从 Favorites 备注/标签持久化、导入导出和 Dashboard 缓存数据串联中选一个小闭环；继续遵守不自动写客户端配置、不执行 scripts/tools、frontend 不 external fetch 的边界。
