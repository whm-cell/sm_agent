# Stage-08 Skill-aware Search and Ranking Changelog

日期：2026-06-17
阶段：STAGE-08
状态：已确认
Requirement IDs：未绑定
Workstream IDs：未绑定

## 新增功能

- `catalog_search` 新增 deterministic skill-aware scorer，并返回 `searchRank.score`、`matchedFields` 和安全 `rankReason`。
- local `SKILL.md`、custom JSON 和 Open Skills source 可提供 bounded keywords/domains/tools/capabilities 等 searchable material。
- 新增显式 `openSkillsCatalog` source kind，支持 fake transport、stale cache、auth required fail-closed 和 URL/SSRF 边界。
- Discover 结果卡片和详情显示轻量 rank feedback，默认按 relevance 排序。
- Browser preview search 增加安全 mock rank，便于无 Tauri 环境 smoke。

## 修复问题

- 修正 Discover view 默认按 name 重排搜索结果的问题，避免覆盖 backend relevance order。
- 修正详情打开后丢失当前 search rank 信息的问题。
- 修正同步 142 条后空搜索只显示 50 条的问题：搜索默认 listing limit 提高到 250，后端仍以 500 作为最大保护上限。

## 行为变化

- 搜索排序从基础字符串过滤升级为可解释 relevance 排序；source reputation / install count 等质量信号只作为本地 metadata，不执行外部命令。
- Open Skills 只作为用户显式添加的 metadata source，不加入默认 sources。
- 默认路径仍不执行 `npx skills find`、install、MCP tools、skill scripts、shell command 或 AI provider ranking。

## 破坏性变更

- 无。

## 验证范围

- `cargo test --manifest-path src-tauri/Cargo.toml source_parsers::tests` 通过。
- `cargo test --manifest-path src-tauri/Cargo.toml sources::tests` 通过。
- `cargo test --manifest-path src-tauri/Cargo.toml adapters::tests` 通过。
- `cargo test --manifest-path src-tauri/Cargo.toml network::tests` 通过。
- `cargo test --manifest-path src-tauri/Cargo.toml` 通过。
- `pnpm check` 通过。
- `pnpm build` 通过。
- Browser smoke 通过：Discover search -> rank feedback -> detail -> favorite -> AI material；1280px/390px 无 horizontal overflow。
- `pnpm release:smoke` 通过。

## 当前后续

- STAGE-08 当前实现切片已完成；下一步应先选择新的 post-MVP 阶段目标。
- 若继续搜索质量，应先补真实 Open Skills source 样本或新增需求绑定，再评估 FTS5/BM25。

## 关联文档

- [AI 文档入口索引](../index.md)
- [Stage-08 Status](../status/stage-08-skill-aware-search-ranking.md)
- [Stage-08 Handoff](../handoffs/active/stage-08-skill-aware-search-ranking.md)
- [MCP Browser Verification Matrix](../standards/mcp-browser-verification-matrix.md)
