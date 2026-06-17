# Stage-08 Skill-aware Search and Ranking Status

更新时间：2026-06-17
阶段：STAGE-08
状态：实现与收口验证已通过

## 需求与工作流标识

- Requirement IDs：未绑定
- Workstream IDs：未绑定

## 当前阶段目标

- 将当前 `catalog_search` 从基础 cached catalog filter/search 升级为 Skill-aware search/ranking。
- 优先服务核心用户链路：聚合搜索 Agent Skills / MCP servers -> 查看详情 -> 收藏 -> AI 解释。
- 借鉴 `find-skills` 的使用方式：围绕用户意图、领域、任务关键词、安装/使用价值和可信度做检索排序，而不是只做字符串包含匹配。
- 将 Open Skills ecosystem / `skills.sh` 类开源 skill metadata 作为可选 source adapter 候选，而不是默认 CLI 执行器。

## 当前完成度

- 已完成：STAGE-08 阶段计划、active handoff、verification matrix 和 working-context 已建立。
- 已完成：`catalog_search` backend ranking contract、deterministic scorer 和固定 search quality corpus。
- 已完成：local `SKILL.md` / custom JSON bounded search material enrichment。
- 已完成：Open Skills integration 边界已明确为 network-gated metadata source / import source。
- 已完成：Open Skills 显式 source kind、bounded metadata parser、fake transport/stale cache/auth fail-closed/URL-SSRF fixtures。
- 已完成：Discover rank reason / matched fields UI、browser smoke 和 release smoke 收口验证。
- 已完成：修复 Discover 同步后空搜索被默认 50 条截断的问题；`catalog_search` 默认 listing limit 已覆盖 142 条本地 skill 规模，仍保留最大上限。

## 本阶段关键成果

- 明确将 post-MVP 下一阶段从 signing credentials blocker 切换到搜索质量主线。
- 将用户核心目标收敛为：聚合搜索 Skill / MCP servers -> 收藏 -> AI 解释。
- 将 `find-skills` 定位为质量信号参考，不作为默认产品执行路径。
- 建立了 STAGE-08 五个切片和对应验证命令。

## 当前事实

- 已有：local `SKILL.md` scanner、custom JSON、Official Registry、GitHub Repository source sync。
- 已有：Discover search/detail/favorite bridge、Favorites note/tags、AI material/explanation。
- 已有：`catalog_search` deterministic scorer、`searchRank` DTO、固定 search quality fixtures。
- 已有：local skill scanner 可抽取 bounded headings/use-cases/keywords/domains/tools/capabilities，custom JSON 可携带 keywords/capabilities/domains/tools/installCount/sourceReputation/auditStatus。
- 已有：Open Skills source 作为显式 `openSkillsCatalog` network source 进入 catalog，支持 bounded metadata mapping、stale cache、auth required fail-closed 和 URL/SSRF 边界测试。
- 已有：`catalog_search` 默认 limit 为 250、最大 limit 为 500；空搜索不会把 142 条同步结果误显示为 50 条。
- 当前限制：没有 FTS5/BM25；若后续真实 Open Skills API/字段形状变化，应继续通过 source adapter fixtures 验证。
- Open Skills ecosystem 可扩展搜索覆盖面，但必须通过 source adapter/cache/test fixture 进入 catalog，不通过默认 CLI/install 路径进入产品。

## 下阶段执行任务表

| 优先级 | 任务 | 主要文件/模块 | 交付物 | 验收 |
| --- | --- | --- | --- | --- |
| P0 | 建立 search ranking contract | `src-tauri/src/catalog.rs`、`src/lib/types/ipc.ts` | 已完成：`catalog_search` 返回 deterministic rank order，并携带 `score`、`matchedFields`、`rankReason` 安全摘要 | 已通过：`cargo test --manifest-path src-tauri/Cargo.toml catalog::tests` |
| P0 | 建立固定 search quality corpus | `src-tauri/src/catalog.rs` tests | 已完成：`browser automation`、`design review`、`pdf extract`、`github pr comments` 排序 fixtures | 已通过：query relevance、limit、type filter、empty query listing fixtures |
| P0 | 丰富 local skill searchable material | `src-tauri/src/adapters.rs` | 已完成：frontmatter、headings、use-case/capability 文案、scripts/references/assets flags 生成 bounded metadata | 已通过：`cargo test --manifest-path src-tauri/Cargo.toml adapters::tests` |
| P1 | 支持 custom/Open Skills metadata quality signals | `src-tauri/src/source_parsers.rs`、`src-tauri/src/adapters.rs`、`src-tauri/src/sources.rs` | 已完成 custom JSON metadata；Open Skills 显式 network source 已实现，不加入默认 sources | 已通过 Open Skills fake transport、stale cache、auth missing fail-closed、URL/SSRF deny fixtures |
| P1 | 接入 Discover rank feedback | `src/lib/stores/sources.svelte.ts`、`src/lib/components/SourcesPanel.svelte`、`src/lib/api/commands.ts` | 已完成：结果卡片和详情显示轻量 rank reason / matched field，不显示 raw metadata 或私有路径 | 已通过 `pnpm check`、`pnpm build`；browser smoke 覆盖 search -> detail -> favorite -> AI material |
| P2 | 阶段收口与治理同步 | `docs/ai/status/*`、`docs/ai/handoffs/*`、`docs/ai/index.md`、verification matrix | 已完成：STAGE-08 status/handoff/changelog 更新为实现结果 | 已通过 `pnpm release:smoke`、governance checks、`git diff --check` |

## 执行顺序建议

1. P0 backend ranking contract、corpus 和 local/custom search material 已完成。
2. Open Skills metadata source 已完成，依赖已定义的 metadata 和 ranking contract，不执行 CLI/install。
3. Discover UI feedback 和端到端 smoke 已完成；下一步应先选择新的 post-MVP 目标。

## NOT Building

- 不把外部 hosted search service 作为默认依赖；Open Skills 只能作为显式启用的 metadata source。
- 不让 AI provider、`npx skills find`、`skills add`、skill scripts、MCP tools 或 package installs 参与默认搜索路径。
- 不自动写客户端配置，不把 README/SKILL.md 原文当作 system instruction。

## 风险与阻塞

- 如果先做 FTS5/BM25 migration，可能在没有质量 fixtures 的情况下扩大 schema 风险。
- 如果把 `find-skills` CLI 或安装命令纳入默认路径，会突破本项目 no shell / no install / no external-code-execution 边界。
- 如果 rank reason 直接暴露 raw metadata，可能泄漏 private path、token-like text 或 untrusted source text。
- AI provider 不应参与默认 ranking，否则搜索质量不可离线复现，也难以用 fixtures 验证。
- Open Skills API/站点可用性、认证方式和字段形状可能变化；实现必须 fake-transport first、cache fallback、fail closed。

## 下一阶段重点

- STAGE-08 backend ranking、parser material、Open Skills source、Discover rank feedback 和 smoke 已完成；下一步应先确定新阶段目标。

## 停止或升级条件

- 若简单 scorer 无法让固定 corpus 排名稳定改善，再升级评估 SQLite FTS5/BM25；评估前不要做 schema migration。
- 若 Open Skills 被正式定义成产品需求，而不只是 post-MVP 候选 source，应先导入新的 `REQDOC/REQ/WS` 并更新 traceability matrix。
- 若 rank reason 需要展示来自 raw README/SKILL.md 的长文本，必须先补脱敏、截断和 untrusted-data 文案规则。
- 若实现要求执行外部 CLI、安装包、skill script、MCP tool 或 AI provider ranking，停止并回到 ADR/requirements 决策。

## 验收判断

- 已完成：Skill-aware search scorer。
- 已完成：search material enrichment。
- 已完成：Open Skills source adapter fixtures。
- 已完成：search quality fixtures。
- 已完成：Discover rank reason UI。

## 验证计划

- 已通过：`cargo test --manifest-path src-tauri/Cargo.toml catalog::tests`
- 已通过：`cargo test --manifest-path src-tauri/Cargo.toml source_parsers::tests`
- 已通过：`cargo test --manifest-path src-tauri/Cargo.toml sources::tests`
- 已通过：`cargo test --manifest-path src-tauri/Cargo.toml adapters::tests`
- 已通过：`cargo test --manifest-path src-tauri/Cargo.toml network::tests`（统一 URL/SSRF/redirect boundary 回归）
- 已通过：`cargo test --manifest-path src-tauri/Cargo.toml`
- 已通过：`pnpm check`
- 已通过：`pnpm build`
- 已通过：`pnpm release:smoke`
- 已通过：Browser smoke，Discover search -> rank reason -> detail -> favorite -> AI material，1280px/390px 无 horizontal overflow。

## Next Best Work Review

- Completed：STAGE-08 backend ranking contract、search rank DTO、固定 search quality fixtures、local/custom/Open Skills metadata source、Discover rank feedback 和 closure smoke 已完成。
- New evidence：Open Skills metadata 可通过显式 network source 进入 local catalog/cache；browser smoke 证明 rank feedback、detail、favorite、AI material 链路可用。
- Decision：close.
- Next：先选择新的 post-MVP 阶段；不要继续扩展 STAGE-08，除非新增需求或真实 Open Skills source 样本。
- Truth surfaces updated：`working-context`、stage status、stage handoff、verification matrix、`docs/ai/index.md`。

## 关联文档

- [Stage-08 Handoff](../handoffs/active/stage-08-skill-aware-search-ranking.md)
- [MCP Browser Verification Matrix](../standards/mcp-browser-verification-matrix.md)
