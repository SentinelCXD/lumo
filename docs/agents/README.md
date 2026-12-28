# 桌面 Agent 接入指南

各接入按独立 Agent 批次交付，具体支持版本与实机验证范围见对应指南和日期验收记录。

| Agent | 运行入口与账号归属 | MCP 与资源说明 | 指南与复验 |
| --- | --- | --- | --- |
| Hermes Agent | 原生 `hermes acp` 或兼容桌面运行时，沿用原生账号 | 沿用客户端声明的 ACP 能力 | [使用指南](hermes.md) |
| Cline | 原生 `cline --acp`，按所选供应商借用原生凭据 | 会话私有配置接入 stdio、HTTP、SSE | [使用指南](cline.md)、[MCP 验收](../qa/cline-mcp-2026-12-27.md) |
| Kimi 聊天桌面版 | 聊天应用内置本地控制服务，账号与模型在 Kimi 管理 | 不支持自定义 MCP；需要 MCP 时选择 Kimi Code | [使用指南](kimi.md)、[当前复验](../qa/kimi-chat-2026-12-28.md) |
| Kimi Code | 独立 `kimi acp`，使用 Code 原生登录 | stdio、HTTP、SSE MCP 与 Skill | [使用指南](kimi-code.md)、[当前复验](../qa/kimi-code-2026-12-28.md) |
| Pi (ACP) | 独立 `pi-acp` 与官方 Pi CLI | 私有会话扩展；原生账号的完整实机 MCP 验收待完成 | [使用指南](pi-acp.md)、[待验条件](../qa/pi-acp-mcp-2026-12-28.md) |
| Pi Roam | 官方桌面包或 CLI 的本地服务，沿用原生账号与模型 | 当前会话的 stdio、HTTP、SSE MCP 与逐次审批 | [使用指南](pi-roam.md)、[当前复验](../qa/pi-roam-2026-12-28.md) |

“找到应用”“协议已连接”“原生已登录”和“实际对话成功”是不同的证据。连接界面保留当前原生认证结果，历史成功仅显示为“对话已验证”，详见[界面验收](../qa/agent-connections-ui-2026-12-28.md)。

独立 CLI 配置、自定义参数和账号实例继续保留。Kimi 聊天与 Kimi Code、Pi Roam 与 Pi (ACP) 使用不同入口，不能因为命令同名或产品相近而互相替代。

维护者可使用[验收工具](../qa/desktop-agent-acceptance-tools.md)复跑本机模型夹具或真实账号测试。架构与生命周期约定见[运行时架构](../architecture/desktop-agent-runtimes.md)。历史记录按日期保留，不将旧限制或本机观察写成其他平台的保证。
