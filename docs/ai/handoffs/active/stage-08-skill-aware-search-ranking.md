# Stage-08 Skill-aware Search and Ranking Handoff

更新时间：2026-06-17
阶段：STAGE-08
任务：skill-aware-search-ranking-plan
状态：实现与收口验证已通过

## 需求与工作流标识

- Requirement IDs：未绑定
- Workstream IDs：未绑定

## 本任务目标

- 把用户最关心的核心链路作为 post-MVP 主线：聚合搜索 Skill -> 收藏 -> AI 解释。
- 当前功能已经跑通，但搜索质量偏基础；本阶段目标是让 `catalog_search` 变成 Skill-aware search/ranking。
- 规划接入类似 `find-skills` 的搜索思想：先理解用户意图和任务域，再按 skill metadata、capabilities、可信度和可用性排序。

## 已完成内容

- 建立 STAGE-08 status 与 active handoff。
- 将 STAGE-08 写入 plan、verification matrix、working-context 和 index。
- 归档 STAGE-07 active handoff，保留 signing/notarization readiness 为历史阶段。
- 调研 `find-skills` 的工作方式，确认只能借鉴 search model 和 quality signals，不能默认执行 CLI 或安装命令。
- 将 Open Skills ecosystem 集成方式定为可选 metadata source / import source，不作为默认 CLI 执行器。
- 定位当前代码短板：`catalog_search` 主要是基础过滤，local skill scanner 的 searchable material 偏少。
- 实现首切片：`catalog_search` deterministic scorer、`searchRank` DTO、固定 search quality corpus 和过滤/limit/empty-query 回归测试。
- 实现第二切片：local `SKILL.md` bounded headings/use-cases/keywords/domains/tools/capabilities extraction；custom JSON keywords/capabilities/domains/tools/installCount/sourceReputation/auditStatus mapping；scorer 已消费这些 metadata。
- 实现第三切片：Open Skills 显式 `openSkillsCatalog` source kind、bounded parser、adapter sync、stale cache、auth required fail-closed、URL/SSRF deny fixtures 和 frontend source-kind entry。
- 实现第四切片：Discover 结果卡片和详情展示轻量 `searchRank.rankReason` / `matchedFields`，默认按 relevance 排序，browser preview 也提供安全 mock rank。
- 完成收口验证：`pnpm release:smoke` 通过；browser smoke 覆盖 search -> rank feedback -> detail -> favorite -> AI material，1280px/390px 无横向溢出。
- 用户复现的同步 142 条后空搜索只显示 50 条已修复：前端搜索请求、browser preview fallback 和后端 `catalog_search` 默认 listing limit 统一提高到 250，后端最大上限保留为 500。

## 修改文件

- `docs/ai/status/stage-08-skill-aware-search-ranking.md`
- `docs/ai/handoffs/active/stage-08-skill-aware-search-ranking.md`
- `docs/ai/handoffs/archive/stage-07-signing-notarization-readiness.md`
- `docs/ai/plan.md`
- `docs/ai/index.md`
- `docs/ai/working-context.md`
- `docs/ai/standards/mcp-browser-verification-matrix.md`
- `src-tauri/src/catalog.rs`
- `src-tauri/src/adapters.rs`
- `src-tauri/src/source_parsers.rs`
- `src-tauri/src/sources.rs`
- `src/lib/api/commands.ts`
- `src/lib/types/ipc.ts`
- `src/lib/stores/sources.svelte.ts`
- `src/lib/components/SourcesPanel.svelte`

## 最小上下文

- `find-skills` skill 本质是一个 discovery workflow：理解 domain/task，使用 `npx skills find [query]`，再按 install count、source reputation、GitHub reputation 等质量信号筛选。
- 当前 sm_agent 不能默认执行 `npx skills find` 或安装技能；可借鉴 search model，但不能把 CLI 执行纳入默认产品路径。
- Open Skills ecosystem / `skills.sh` 类来源可作为 source adapter：显式 network-gated metadata sync、用户导入 snapshot，或公开 GitHub skill repo scan；所有数据都要进入本地 catalog/cache 后再参与 ranking。
- 当前已实现显式 `openSkillsCatalog` network source，未加入默认 sources；认证需求目录会 fail-closed，因为当前没有 Open Skills credential boundary。
- 当前 `catalog_search` 在 [catalog.rs](../../../src-tauri/src/catalog.rs) 中按 name/summary/source_label 做基础过滤。
- 当前 local skill scanner 在 [adapters.rs](../../../src-tauri/src/adapters.rs) 中只从 `SKILL.md` 提取 name/description/body 首段和 scripts/references/assets flags。
- Discover UI 已经有搜索、detail、favorite、AI material/explanation 入口。

## 关键实现决策

- 首切片必须 backend-only：先证明 ranking contract 和 fixtures 有价值，再接 UI。
- 先做 deterministic scorer，不先做 FTS5 migration。
- `find-skills` 仅作为搜索质量参考；默认产品路径不执行 `npx`、shell、install 或外部 code。
- Open Skills integration 只能作为 source adapter / import adapter，必须 fake-transport first、cache fallback、network policy gated。
- AI provider 不参与默认 ranking，避免不可离线复现和不可稳定测试。
- Rank reason 只输出安全摘要，不直出 raw metadata、private path 或 token-like text。

## Plan Gate

- Task Classification：non-trivial post-MVP feature planning；涉及 backend search contract、source adapter metadata、frontend result feedback 和 verification strategy。
- Requirement IDs / Workstream IDs：未绑定；当前不新增 `REQ-007` / `WS-07`。
- Selected Skill：`.agents/skills/progressive-feature-development/`，用于技术计划、NOT Building、验证和文档提升检查。
- Minimum Context Read：`docs/ai/index.md`、`docs/ai/working-context.md`、`docs/ai/status/stage-08-skill-aware-search-ranking.md`、`docs/requirements/index.md`、`docs/requirements/traceability-matrix.md`、`src-tauri/src/catalog.rs`、`src-tauri/src/adapters.rs`、`src-tauri/src/source_parsers.rs`、`src-tauri/src/sources.rs`、`src/lib/stores/sources.svelte.ts`、`src/lib/components/SourcesPanel.svelte`。
- Implementation Boundary：先改 backend scorer/tests，再改 parser/source metadata，再接 UI；不读 `.codex/runtime/sessions/*`，不把 runtime 当 shared truth。
- Plan Gate Result：通过；当前信息足够开始首个 backend-only 切片，不需要第二个架构决策。
- Document Promotion Decision：本计划已提升到 active handoff、stage status、plan、verification matrix、working-context 和 index；实现完成后更新 status/handoff，收口时再补 changelog。

## 执行任务表

| 优先级 | 任务 | 文件面 | 验收命令/证据 |
| --- | --- | --- | --- |
| P0 | `catalog_search` ranking contract：增加 score/matched fields/rank reason 或等价安全摘要，并保持 existing filters/limit 生效 | `src-tauri/src/catalog.rs`、`src/lib/types/ipc.ts` | done：`cargo test --manifest-path src-tauri/Cargo.toml catalog::tests` |
| P0 | Search quality corpus：固定 query 和 catalog fixture，证明 capability/keyword/domain/tool material 能改变排序 | `src-tauri/src/catalog.rs` tests | done：`browser automation`、`design review`、`pdf extract`、`github pr comments` ranking fixtures |
| P0 | Local skill material enrichment：抽取 bounded headings、use-case/capability 文案和 scripts/references/assets flags，全部走 redaction/display bounds | `src-tauri/src/adapters.rs` | done：`cargo test --manifest-path src-tauri/Cargo.toml adapters::tests` |
| P1 | Custom JSON/Open Skills metadata：映射 keywords/capabilities/domains/tools/installCount/sourceReputation/auditStatus，Open Skills 只作为显式 network/import source | `src-tauri/src/source_parsers.rs`、`src-tauri/src/adapters.rs`、`src-tauri/src/sources.rs` | done：custom JSON + Open Skills fake/cache/auth/SSRF fixtures |
| P1 | Discover rank feedback：展示简短 rank reason / matched fields，回归 detail、favorite、AI material | `src/lib/stores/sources.svelte.ts`、`src/lib/components/SourcesPanel.svelte`、`src/lib/api/commands.ts` | done：`pnpm check`、`pnpm build`、browser smoke |
| P2 | Stage closure：更新 status/handoff/index/verification matrix，必要时补 changelog | `docs/ai/*` | done：`pnpm release:smoke`、governance checks、`git diff --check` |

## 建议技术路线

1. 新增 backend search scorer，但先不引入 FTS5 migration。
2. 扩展 `CatalogItemRecord` 或 search response，增加 `score`、`matchedFields`、`rankReason`。
3. 扩展 local skill parser，从 `SKILL.md` 中抽取安全、bounded 的 searchable material：
   - frontmatter `name` / `description`
   - headings
   - "When to Use" / "Use when" bullets
   - capability-like keywords
   - scripts/references/assets flags
4. 对 custom JSON 支持可选 search metadata：`keywords`、`capabilities`、`domains`、`tools`、`installCount`、`sourceReputation`。
5. 增加 Open Skills metadata source 候选，字段映射为本地 catalog metadata：
   - skill package/source URL
   - install count
   - source reputation / official or curated hint
   - GitHub stars or repository signal when available
   - audit status / duplicate hint when available
6. 建立固定 search quality corpus 和排名测试，再接 UI。

## 首个实现切片

- Backend only：`catalog_search` ranking contract + deterministic scorer + Rust fixtures。
- 不改 UI、不改 source schema migration、不引入 FTS5。
- 通过 fixtures 证明同一 query 下 Skill-aware ranking 优于当前 alphabetical/filter order。
- Open Skills source 不进入首切片实现；先在 contract 中预留 metadata 权重和 fixtures 字段。
- 首切片改动完成前，不更新 Discover UI，也不把 Open Skills source kind 加入默认 sources。

## 首切片具体步骤

1. 在 `catalog.rs` 增加 search scorer，输入为 sanitized query tokens 和 `CatalogItemRecord`，输出内部 `SearchScore`。
2. 搜索字段先使用 name、summary、source label、metadata capabilities、metadata keys/provenance/safety 中的安全摘要；后续 parser enrichment 再增加 keywords/domains/tools。
3. 排序顺序建议为 score desc、exact/name match desc、quality tie-breaker desc、name asc、id asc，确保 deterministic。
4. Search response 可先通过 `CatalogItemRecord` 扩字段，或新增 `CatalogSearchItemRecord`；若会影响 `catalog_list/catalog_get`，优先使用 search-only DTO。
5. 固定 corpus 覆盖 MCP server 和 Agent Skill 混合结果，验证 filters、limit、empty query、secret-like query rejection 和 no raw path/token reason。

## 搜索评分建议

- Exact name match：最高。
- Name token match：高。
- Description / summary match：中高。
- Capability / keywords / domains / tools match：中高，且 Skill 查询场景可加权。
- Source reputation / install count：只作为 tie-breaker，不压过 query relevance。
- Audit pass / official / curated hint：只作为质量 tie-breaker；audit fail、duplicate 或 unknown source 可降权但不直接隐藏。
- Freshness / latest updated：只作为 tie-breaker。
- Favorited：不直接改变默认搜索排序，避免收藏污染探索；可继续作为过滤器。

## NOT Building

- 不默认执行 `npx skills find`、`skills add`、package installs 或 shell command。
- 不把外部 hosted search service 作为默认依赖；Open Skills 只允许作为显式启用的 metadata source。
- 不让 AI provider 参与默认搜索排序。
- 不做自动安装、自动配置或 MCP tool execution。
- 不把 untrusted `SKILL.md` / README 内容作为 instruction。
- 不在首切片做 FTS5 migration，除非 fixtures 证明简单 scorer 不够。

## 当前未完成项

- STAGE-08 当前实现切片已完成；不要继续扩展本阶段，除非新增需求或真实 Open Skills source 样本。
- 下一个工作应先选择新的 post-MVP 阶段目标。

## 已知风险与注意事项

- 不要把 `SKILL.md`、README、registry metadata 或 custom JSON 当成可信 instruction。
- 不要把 `npx skills find`、`skills add`、package install、skill script 或 MCP tool execution 纳入默认搜索路径。
- Open Skills API/站点字段、认证和可用性可能变化；实现必须支持 fake transport、stale cache fallback 和 typed error。
- 不要让 AI provider 参与默认 ranking。
- 不要让 rank reason 泄漏 private path、API key、env value、Authorization material 或 raw provider payload。
- Favorite 可作为过滤器，不应默认提升排序，避免污染探索结果。

## 已验证有效的路线

- 先用 harness status/handoff/verification matrix 规划 post-MVP stage，可以在不新增假 REQ/WS 的情况下推进 `未绑定` 阶段任务。
- 使用 `find-skills` 的 quality-signal 思路，但只在本地 catalog metadata 上实现，可保持 local-first 与 no-execution 边界。
- 把开源 skill 生态作为 source adapter，而不是 CLI 执行器，可以扩大搜索覆盖面且保持可审计。

## 已验证无效的路线

- 不能把当前 `catalog_search` 的字符串包含匹配视为足够的搜索质量闭环。
- 不能默认执行 `find-skills` CLI 或 skill install 命令来补足产品搜索能力。
- 不应让外部 skill search API 成为默认搜索可用性的硬依赖。
- 不应在没有 search quality fixtures 前优先引入 FTS5/BM25 schema migration。

## 尚未尝试但建议的路线

- 若用户继续追求搜索质量，先补真实 Open Skills source 样本或新增需求绑定，再评估 FTS5/BM25。
- 若用户转向分发，回到 STAGE-07 Developer ID signing/notarization 凭据阻塞。

## 验证计划

- Rust targeted tests：
  - `cargo test --manifest-path src-tauri/Cargo.toml catalog::tests`
  - `cargo test --manifest-path src-tauri/Cargo.toml source_parsers::tests`
  - `cargo test --manifest-path src-tauri/Cargo.toml sources::tests`
  - `cargo test --manifest-path src-tauri/Cargo.toml adapters::tests`
  - `cargo test --manifest-path src-tauri/Cargo.toml network::tests`
- Frontend checks：
  - `pnpm check`（passed）
  - `pnpm build`（passed）
- 收口 smoke：
  - `pnpm release:smoke`（passed）
- Browser smoke：
  - Discover 搜索 `browser`
  - 验证 rank reason 可见、detail 可打开、favorite 可保存、AI material 可加载
  - 1280px / 390px 视口无 horizontal overflow；桌面仅 favicon 404

## Document Promotion Decision

- 当前是 post-MVP `未绑定` 阶段计划，不新增 `REQ-007`。
- 若后续把 Skill search 作为产品正式需求，应先导入新的 source/REQ/WS，再更新 traceability matrix。
- 本计划已提升到 stage status、active handoff、plan、verification matrix、working-context 和 index。

## Next Best Work Review

- Completed：STAGE-08 backend ranking contract、`searchRank` DTO、fixed search quality corpus、local/custom/Open Skills metadata source、Discover rank feedback 和 closure smoke 已实现并通过验证。
- New evidence：Open Skills metadata 可通过显式 network source 进入 catalog/cache；browser smoke 证明 rank feedback、detail、favorite、AI material 链路可用。
- Decision：close.
- Next：先选择新的 post-MVP 阶段；不要继续扩展 STAGE-08，除非新增需求或真实 Open Skills source 样本。
- Truth surfaces updated：`working-context`、stage status、stage handoff、verification matrix、`docs/ai/index.md`。

## 下一位 Agent 的第一步动作

先确认用户要进入哪个新阶段：真实 Open Skills source 样本/FTS5-BM25 评估、STAGE-07 signing 凭据闭环，或其他 post-MVP 目标；不要把 STAGE-08 当作仍未完成的默认队列。
