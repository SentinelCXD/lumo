# 桌面 Agent 接入指南

能力表按 2026-12-29 已合入的主分支 `2ff50d8e` 核对。具体客户端版本、实际入口和账号验收范围见对应指南；未合入的接入不作为现有能力发布。

| Agent | 运行入口与账号归属 | MCP 与资源说明 | 指南与复验 |
| --- | --- | --- | --- |
| Hermes Agent | 原生 `hermes acp` 或兼容桌面运行时，沿用原生账号 | 沿用客户端声明的 ACP 能力 | [使用指南](hermes.md) |
| Cline | 原生 `cline --acp`，按所选供应商借用原生凭据 | 会话私有配置接入 stdio、HTTP、SSE | [使用指南](cline.md)、[MCP 验收](../qa/cline-mcp-2026-12-27.md) |
| Kimi 聊天桌面版（待合入） | 聊天版独立桥接尚未进入主分支，不能用同名 `kimi` CLI 的结果代替 | 分支明确拒绝自定义 MCP；不在主分支宣称聊天版 MCP 或完整连接能力 | [分支说明](kimi.md)、[分支验收](../qa/kimi-chat-2026-12-28.md)、[待合入 #108](https://github.com/bubugx/lumo/pull/108) |
| Kimi Code | 独立 `kimi acp`，使用 Code 原生登录 | stdio、HTTP、SSE MCP 与 Skill | [使用指南](kimi-code.md)、[当前复验](../qa/kimi-code-2026-12-28.md) |
| Pi (ACP) | 无自定义参数、无独立账号实例的 `pi-acp` 入口，配合官方 npm Pi CLI | 私有扩展注册会话级 stdio、HTTP、SSE MCP；macOS 指定版本的真实账号三轮回执、拒绝与清理已验证 | [使用指南](pi-acp.md)、[账号复验及版本边界](../qa/pi-acp-mcp-2026-12-28.md) |
| Pi Roam | 官方桌面包或 CLI 的默认本地实例，沿用原生账号与模型 | 私有会话注册 stdio、HTTP、SSE MCP，逐次经 Lumo 审批；macOS 已测桌面、复用及 CLI 重启路径 | [使用指南](pi-roam.md)、[当前复验](../qa/pi-roam-2026-12-28.md) |

“找到应用”“协议已连接”“原生已登录”和“实际对话成功”是不同的证据。检测与模型列表不能替代真实账号对话及 MCP 回执；macOS 的已测结果不代表其他平台或任意客户端版本已通过。“对话已验证”与缺组件展示的界面改动仍随 [#111](https://github.com/bubugx/lumo/pull/111) 审查，[界面验收](../qa/agent-connections-ui-2026-12-28.md)记录的是该分支结果。

独立 CLI 配置、自定义参数和账号实例继续保留。Kimi 聊天与 Kimi Code、Pi Roam 与 Pi (ACP) 使用不同入口，不能因为命令同名或产品相近而互相替代。

维护者的独立[验收工具](../qa/desktop-agent-acceptance-tools.md)随 [#112](https://github.com/bubugx/lumo/pull/112) 交付；合入前在对应分支使用，不能将本机模型夹具写成真实账号通过。架构与生命周期约定见[运行时架构](../architecture/desktop-agent-runtimes.md)。历史记录按日期保留，不将旧限制或本机观察写成其他平台的保证。

## 发布前同步

本批指南保留待发布状态。Kimi 聊天接入 #108、连接状态 #111 和验收工具 #112 合入后，再同步主分支并复核相应行及用户指南。Cline、Hermes、Kimi Code、Pi ACP 和 Pi Roam 的专属指南及已合入 QA 文件沿用功能 PR 的最新内容，不重复维护较旧副本。每次同步后重新检查相对链接、锚点和格式；功能合入、协议回归及夹具通过都不能扩大真实账号和平台验收范围。
