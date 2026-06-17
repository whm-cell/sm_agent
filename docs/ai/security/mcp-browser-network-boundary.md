# MCP Browser Network Boundary

更新时间：2026-06-16
状态：project planning security standard
Requirement IDs：REQ-003, REQ-006
Workstream IDs：WS-03, WS-06

## 作用

本标准定义 `MCP Skills Browser` 对外网络、URL 打开、AI Provider、GitHub 和 custom catalog 的安全边界。它参考 `brew-browser` 的 local-first / offline-controlled 网络模型，但不声明本项目已经实现该模型。

## 默认原则

- 本地缓存和收藏必须在无网络时可用。
- 网络请求必须由 Settings 控制，并支持关闭外部同步。
- Frontend 不直接调用 `fetch()` 访问外部数据源；外部请求经 Rust adapter/command 统一处理。
- AI explain 可关闭，默认不得上传本地 secret、env value、完整私密路径或未经摘要的大段本地内容。
- 外部 README、manifest、server metadata、`SKILL.md` 和 custom catalog 内容均视为不可信数据。

## Network Surfaces

MVP 允许的网络面必须显式登记：

- Official MCP Registry
- GitHub repository metadata / README / release / tag
- custom JSON catalog URL
- AI Provider endpoint
- user-opened external homepage/repository URL

未登记网络面默认 review-required。

## Outbound Network Registry

| Surface | Endpoint / authority | Trigger | Default | Data sent | Auth | Offline behavior | Owner |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Official MCP Registry | Registry host from settings or built-in source config | Manual or scheduled source sync | Enabled only when source enabled and network allowed | source id, query/sync metadata | none by default | use stale cache | WS-03 |
| GitHub metadata | `https://api.github.com` and parsed `github.com/owner/repo` | Manual repo source sync or version check | Enabled only when source enabled and network allowed | owner/repo, ETag/cache metadata | optional keyring token | use stale cache and mark unknown | WS-03 |
| Custom JSON catalog | user-provided `https:` URL | Manual source sync | Disabled until user adds source | source URL, conditional request metadata | none unless future source auth is explicitly added | keep previous catalog rows | WS-03 |
| AI Provider | configured provider endpoint | explicit AI explain action | Disabled until configured | redacted metadata package, never raw secret/env | ADR-004 env-first + local credentials fallback, key value backend-only | show AI disabled/offline state | WS-06 |
| External opener | item homepage/repository URL | user click | allowed only for `http:` / `https:` | URL only | none | disabled or copy URL only | WS-04 |

Any new network surface must add a row before implementation. The row is a planning contract, not proof that the integration is implemented.

## Offline Mode

Settings 需要支持：

- 禁用网络。
- 仅允许用户手动触发网络请求。
- 不发送 README 全文给 AI。
- 不发送本地路径给 AI。
- 关闭 AI explain。

Offline mode 下仍应允许：

- 搜索缓存 catalog。
- 查看 Favorites。
- 查看已保存 explanation。
- 查看历史 health/version/activity。

Settings corrupt or missing network config must fail closed:

- network disabled
- AI explain disabled
- external source sync disabled
- cached local read paths still available when safe

## Cache And Stale Fallback

- 每类 network source 必须定义 cache TTL、size cap 和 invalidation rule。
- Source sync 失败时返回 stale cache，并在 Activity 中标记 stale/error。
- Cache 写入必须 atomic；不得因中断留下半写 JSON 或损坏 SQLite state。
- GitHub/registry conditional request metadata 可以缓存，但不得缓存 token value。
- README、manifest、`SKILL.md` 摘要可以缓存；raw external payload 长期保存需要单独 review。
- STAGE-02 已评审允许 custom JSON / Official Registry / GitHub Repository network source 为 TTL reuse 和 stale fallback 保存 capped raw response body：512KiB response cap、source-kind parser validation 后写入 catalog、UI 不直接展示 raw body，cache 仅绑定 source id / final URL / ETag / Last-Modified / fetched timestamp。
- STAGE-02 network source cache 使用 Settings `cache_ttl_minutes`：TTL 内复用 fresh cache，TTL 过期后带 ETag/Last-Modified 发起 conditional request；`sources_sync.forceRefresh=true` 只允许跳过 fresh-cache reuse 并触发 backend revalidation，不得绕过 Settings/source network gate、HTTPS/SSRF、redirect、timeout 或 response cap；fetch/parse 失败时 stale fallback summary 必须包含 cache age。

## URL And SSRF Boundary

URL 打开规则：

- 只允许 `http:` 和 `https:`。
- UI 打开外部 URL 前使用 opener allowlist。
- 不允许 `file:`, `javascript:`, `data:`, `ftp:`。

HTTP adapter 防 SSRF 基线：

- 拒绝 loopback、RFC1918、link-local、metadata IP。
- redirect 后重新校验目标。
- 限制 redirect hops。
- 设置 timeout。
- 不把 Authorization、cookie 或 provider token 发送到非预期 host。
- 当前 network source adapter 使用 10s timeout、最多 3 次 redirect hop，并禁用自动 redirect 后手动重校验目标。

GitHub URL 规则：

- 优先解析为 `owner/repo`。
- `github.com/owner/repo` 规范到 `https://api.github.com/repos/owner/repo`。
- 不接受可疑 suffix 或混淆 host。
- GitHub API error 映射为本项目错误码，不直接透出 raw response。

Official Registry URL 规则：

- 内置 registry source root 规范到 `/v0/servers`。
- 非 root path 保持显式配置路径，并继续接受 HTTPS/SSRF 校验。

## Redaction Boundary

网络日志和 Activity 只能输出：

- host
- source id
- status class
- duration
- safe error code
- bounded request id

不得输出：

- token/env value
- Authorization header
- cookie
- full request body
- provider raw response
- local home path

## Frontend Boundary

- Frontend 不直接调用 external `fetch()`。
- Frontend 不保存 provider key、GitHub token、MCP auth token 或 cookie。
- Frontend 只展示 provider configured / missing / auth required 等状态。
- 任何外部文本进入 UI 前必须作为 plain text 或 sanitized summary 展示，不渲染 raw HTML。

## STAGE 绑定

- STAGE-02：source adapters 必须遵守 network surface registry、timeout、error mapping、offline fallback 和 cache TTL/stale summary。
- STAGE-02 当前已实现 custom JSON / Official Registry / GitHub Repository network adapter 的 fetch、TTL cache、typed force revalidation、stale fallback、SSRF boundary，以及 Official/GitHub bounded parser fixtures；GitHub auth、private repo、README/release/tag 二次请求和 scheduled sync 仍 review-required。
- STAGE-05：AI explain 必须遵守 redaction、prompt-boundary 和 disable switch。

## 验收

- 无网络时 Discover 能搜索上次缓存数据。
- Settings 中存在网络和 AI explain 开关。
- 自定义 URL/catalog 的错误可理解且不泄露 raw response。
- AI explain 输入材料经过脱敏和不可信内容隔离。

## 关联文档

- [Agent Harness Security](./agent-harness-security.md)
- [Runtime Side Effect Boundary](../standards/runtime-side-effect-boundary.md)
- [Logging / Redaction Boundary](../standards/logging-redaction-boundary.md)
- [REQDOC-002 brew-browser Reference Evidence](../../requirements/source/REQDOC-002-brew-browser-reference.md)
