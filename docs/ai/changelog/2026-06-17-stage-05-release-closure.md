# Stage-05 Release Closure Changelog

日期：2026-06-17
阶段：STAGE-05
状态：已确认
Requirement IDs：REQ-006
Workstream IDs：WS-06

## 新增功能

- 新增 `pnpm release:smoke`，编排 STAGE-05 默认 release-candidate smoke。
- 新增 [MVP Roadmap Closure](../status/mvp-roadmap-closure.md)，明确 MVP 已收口项和 post-MVP 暂停项。

## 修复问题

- 修复移动视口下 AppShell stage summary 长 ID 与 sidebar navigation 的换行/收缩问题。

## 行为变化

- Release smoke 默认只走本地/offline-safe 产品路径，不启用 Z.ai live smoke。
- Browser responsive evidence 通过本地静态 build + Chrome DevTools Protocol 生成，覆盖 1280px 与 390px 视口。

## 破坏性变更

- 无。

## 验证范围

- `pnpm release:smoke` 通过，覆盖 Rust fmt、Rust tests、frontend typecheck、frontend static build、Tauri debug build smoke、requirements shape、AI governance、context budget、code shape、whitespace 和 secret scan。
- CDP browser responsive smoke 通过：1280px 和 390px 视口 `scrollWidth == clientWidth`，截图证据保存在本地 runtime tool-output artifacts。
- 真实 Z.ai live smoke 仍保持显式 opt-in，不进入默认 release smoke。

## 关联文档

- [AI 文档入口索引](../index.md)
- [Stage-05 Status](../status/stage-05-ai-explain-security-roadmap.md)
- [MVP Acceptance Checklist](../status/mvp-acceptance-checklist.md)
- [MVP Roadmap Closure](../status/mvp-roadmap-closure.md)
