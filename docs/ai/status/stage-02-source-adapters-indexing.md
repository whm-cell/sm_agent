# Stage-02 Source Adapters and Indexing Status

更新时间：2026-06-16
阶段：STAGE-02
状态：已完成

## 需求与工作流标识

- Requirement IDs：REQ-003
- Workstream IDs：WS-03

## 当前阶段目标

- 建立 backend-mediated source adapter boundary。
- 将本地 skill、custom JSON、官方 registry 和 GitHub repo 来源统一转换为 catalog item。
- 建立本地 cached catalog search/get 入口，确保无网络时仍能读缓存。
- 将 source sync 写入 ActivityJob / Activity safe log，不执行 skill scripts、MCP tools 或外部进程。

## 当前完成度

- 已继承 STAGE-01 backend-owned SQLite、sources、catalog、activity_jobs 和 Activity safe log。
- 已完成 STAGE-02：`SourceAdapter` 基础、local/custom/Official/GitHub source sync、typed force refresh revalidation、cached `catalog_search/catalog_get`、URL/SSRF deny fixtures、GitHub duplicate-upsert fixture，以及 Discover sync/search/detail/favorite/filter/sort/refresh bridge。
- Network source sync 已覆盖 Settings/source network gate、10s timeout、redirect recheck、512KiB cap、ETag/Last-Modified、SQLite TTL/stale cache、typed `forceRefresh` revalidation 和 cache age summary。
- Official Registry 默认 root 会规范到 `/v0/servers`；GitHub `github.com/owner/repo` 会规范到 `https://api.github.com/repos/owner/repo`。当前不使用 token，不二次拉取 README。

## 本阶段关键成果

- Backend：`adapters.rs`、`network.rs`、`source_parsers.rs`、`storage.rs`、`catalog.rs`、`sources.rs` 已支持当前 adapter/parser/cache/search 边界。
- IPC：`sources_sync`、`catalog_search`、`catalog_get` 已注册；custom JSON / Official Registry / GitHub Repository network 成功路径返回 `network` side-effect class，本地路径仍是 `localWrite`。
- Frontend：Discover 已有 source sync/search 基础 UI、network source `Refresh` force-revalidation entry、catalog detail panel、favorite/remove bridge、favorite/source-kind/metadata-key view filters、name/source/type/updated sort、错误展示、browser preview honest boundary 和 responsive layout。

## 风险与阻塞

- Custom JSON / Official Registry / GitHub Repository sync 会触发 backend-mediated network request；默认仍由 Settings network 开关和 source `networkAllowed` 双重 fail-closed。
- GitHub sync 当前只读取 repository metadata endpoint，不使用 token、不读取 private repo、不二次请求 README/release/tag 列表。
- Local skill scanner 只读取 `SKILL.md` / `skill.md` metadata，不运行 scripts、不安装 packages、不执行 MCP tools。
- 当前 search 是 cached catalog filter，不是最终 FTS5 ranking。
- Network source cache 已接入 `cache_ttl_minutes`：TTL 内复用 fresh cache，TTL 过期后发起 conditional request；`sources_sync.forceRefresh=true` 会跳过 fresh-cache reuse 并触发 backend revalidation，但不绕过 Settings/source network gate、HTTPS/SSRF、redirect、timeout 或 response cap；fetch/parse 失败时允许 stale fallback 并在 summary 中显示 cache age。
- Browser preview 中点击 sync 会展示 backend-required validation error；真实 local sync 仍只在 Tauri runtime 的 Rust command 内执行。
- Discover UI 已有基础 sync/search 入口、结果详情、收藏联动、前端视图筛选和稳定排序；FTS5 ranking、备注/标签编辑和导入导出留给 STAGE-03 或后续切片。

## 下一阶段重点

- 切换到 `REQ-004 / WS-04 / STAGE-03`，优先补 Favorites 备注/标签编辑、导入导出、Dashboard 缓存数据串联和详情信息密度。
- FTS5/ranking、JobRunner streaming/cancellation 和 scheduled sync 作为后续明确切片评估，不作为 STAGE-02 完成阻塞项。

## 验收判断

- 已通过：local `SKILL.md`、local custom JSON、invalid custom JSON、Official/GitHub parser fixtures、Official Registry/GitHub backend-mediated sync fake transport fixtures、cached `catalog_search/catalog_get`、URL/SSRF denylist、redirect recheck、network source TTL/stale cache fixtures、typed force refresh revalidation fixture 和 GitHub duplicate-upsert fixture。
- 已通过：Discover UI 可 seed sources、显式搜索 cached catalog，打开 catalog detail，通过现有 favorites command 保存/移除 favorite，并使用 favorite/source-kind/metadata-key 筛选、name/source/type/updated sort 和 network source Refresh entry；browser preview 中 source sync 仍展示后端边界错误。
- 后续阶段：FTS/ranking、完整 STAGE-03 Favorites 备注/标签/导入导出、JobRunner streaming/cancellation、scheduled sync 和可选 auth/token 设计。

## 已验证命令

```bash
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml adapters::tests
cargo test --manifest-path src-tauri/Cargo.toml source_parsers::tests
cargo test --manifest-path src-tauri/Cargo.toml network::tests
pnpm check
pnpm build
curl -I http://127.0.0.1:5173/
pnpm tauri build --debug --no-bundle --ci
```

Browser smoke：

- Discover：Playwright smoke 已验证 Favorites seed sample catalog、Discover detail panel、favorite/remove bridge、favorite/source-kind/metadata-key filters、updated sort、network-capable source Refresh entry、Esc 关闭详情、1280px/390px 无水平溢出和 console error 为 0（favicon 404 作为静态资源缺失噪声过滤）。

## Next Best Work Review

- Date：2026-06-16
- Stage：STAGE-02
- Requirement IDs：REQ-003
- Workstream IDs：WS-03
- Completed item：Source adapters and indexing MVP slice.
- Completion evidence：local/custom/Official/GitHub adapters、cached catalog search/get、TTL/stale/force refresh、GitHub duplicate-upsert 和 Discover bridge 均有测试或 smoke 证据。
- Planned next item：切换到 `REQ-004 / WS-04 / STAGE-03`。
- Decision：pivot
- User confirmation required：no；用户已确认可以进入下一步。
- Governance updates：status、handoff、traceability、working-context、index 和 changelog 已更新。

## 关联文档

- [REQ-003 Source Adapters and Indexing](../../requirements/normalized/REQ-003-source-adapters-and-indexing.md)
- [WS-03 Source Adapters and Indexing](../../requirements/workstreams/WS-03-source-adapters-and-indexing.md)
- [MCP Browser Network Boundary](../security/mcp-browser-network-boundary.md)
- [MCP Browser Backend API Contract](../standards/mcp-browser-backend-api-contract.md)
- [Stage-02 Handoff](../handoffs/active/stage-02-source-adapters-indexing.md)
