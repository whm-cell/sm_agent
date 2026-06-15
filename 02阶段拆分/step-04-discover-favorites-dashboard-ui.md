# Step 04 - Discover, Favorites, Dashboard UI

来源：`01原始需求文档/01-prd.md`

## 阶段目标

把 Step 02 和 Step 03 的本地数据变成可用的桌面体验。优先完成用户每天会使用的主路径：看 Dashboard、搜索 Discover、打开详情抽屉、收藏、管理 Favorites。

## 本阶段范围

1. Dashboard 数据汇总页。
2. Discover 聚合搜索页。
3. Detail Panel 详情抽屉。
4. Favorites 收藏列表页。
5. Settings 基础 UI。
6. 导出 / 导入收藏 JSON。
7. Cmd+K 命令面板占位或第一版。

## Dashboard

展示内容：

- 收藏总数
- MCP servers 数量
- Skills 数量
- 本地已安装 / 已配置数量
- 可用、异常、离线、未知状态数量
- 有新版本数量
- 近 7 天新增收藏
- 近 7 天来源同步次数
- 最近一次全量健康检查时间
- 来源状态卡片
- 分类占比
- 高风险项提示

验收重点：

- 进入应用 2 秒内展示上次缓存数据。
- 点击 Refresh 可触发同步或刷新。
- 统计项可点击跳转到对应过滤列表。

## Discover

搜索结果字段：

- 名称
- 类型
- 来源
- 描述
- 标签
- 维护者
- 最新版本
- 最近更新时间
- 收藏状态
- 健康状态
- 风险级别
- 安装/配置入口，占位即可，不执行
- AI 解释按钮，占位或联动 Step 06

筛选能力：

- 关键词
- 标签
- 来源
- 类型
- 风险
- 是否已收藏
- 是否可本地安装
- transport 类型
- 是否包含脚本
- 是否有版本信息
- 是否近期更新

排序方式：

- 相关度
- 最近更新
- 收藏优先
- 健康状态优先
- 版本新旧
- 来源可信度
- 热度
- 名称 A-Z

## Detail Panel

详情抽屉展示：

- 基础信息
- 能力摘要
- 安装/配置说明
- 版本信息
- 健康检测结果
- 收藏按钮
- AI 解释按钮
- 风险提示
- 原始 manifest / server.json / SKILL.md 预览
- Activity 输出入口

## Favorites

功能：

- 查看所有收藏
- 按类型、标签、来源、健康状态、版本状态过滤
- 批量健康检查入口
- 批量版本检查入口
- 批量取消收藏
- 添加个人备注
- 添加本地标签
- 设置关注版本更新
- 设置关注离线异常
- 导出收藏清单
- 从导出的清单恢复收藏

## 建议任务拆分

1. 实现 Dashboard 页面和 `dashboard_summary()` 对接。
2. 实现 Discover 搜索栏、筛选器、排序控件和结果列表。
3. 实现 Detail Panel 的打开、关闭、键盘 ESC 关闭。
4. 实现收藏 / 取消收藏：
   - `favorites_list()`
   - `favorites_toggle(item_id)`
   - `favorites_update(item_id, patch)`
5. 实现 Favorites 列表和备注、标签编辑。
6. 实现收藏 JSON 导入 / 导出。
7. 实现 Settings 基础页面：
   - 数据源开关
   - 本地路径
   - AI Provider 开关
   - 隐私设置
   - 安全设置
8. 实现 Activity drawer 的前端壳，数据对接可在 Step 05 完整完成。

## 验收标准

1. 搜索结果可以收藏，收藏后立即出现在 Favorites。
2. 重启应用后收藏仍存在。
3. 收藏可以添加备注和本地标签。
4. 收藏可以导出为 JSON 并重新导入。
5. 详情抽屉能展示 MCP capabilities 或 Skill 文件摘要。
6. Dashboard 无网络时仍能显示缓存数据。

## 不在本阶段做

1. 不做真实 AI 解释生成。
2. 不做真实 MCP initialize。
3. 不运行任何外部脚本。
4. 不自动写客户端配置。

