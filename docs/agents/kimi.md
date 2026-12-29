# Kimi 聊天桌面版

本页是 [#108](https://github.com/bubugx/lumo/pull/108) 的分支接入说明。2026-12-29 核对时该实现尚未合入主分支，下述步骤与已测版本仅适用于对应实现分支，暂不作为当前用户指南发布。需要已合入的独立 CLI 入口时参阅 [Kimi Code](kimi-code.md)。

**Kimi 聊天桌面版**。macOS 上可直接识别 `~/Applications/Kimi.app` 和 `/Applications/Kimi.app`，复用安装包自带的本地 Agent 与现有登录，无需额外安装 Kimi Code CLI 或 Node.js。请先在 Kimi 中登录并打开一次本地 Agent，然后在 Lumo 点击「重新检测」并刷新模型。模型菜单读取 Kimi 自己的配置，支持文本对话、思考深度、原生续聊、取消和工具操作的逐次权限确认。Lumo 的会话状态独立保存，不会接管 Kimi 应用中正在进行的对话；账号切换请在 Kimi 中完成，随后重新检测。当前已验证 Kimi 3.2.35；此聊天连接不支持自定义 MCP 服务器。若当前会话包含自定义 MCP，Lumo 会提示切换到 Kimi Code。普通文本、Skill 和 Kimi 原生工具仍可使用。

默认 Kimi 连接专用于聊天桌面包，即使本机已有同名 `kimi` CLI 也不会转而启动 Kimi Code。Kimi Code 使用独立入口。已明确配置完整 CLI 路径或自定义参数的旧连接继续保留；旧的默认 CLI 连接需要选择 Kimi Code，或明确配置原 CLI 路径后继续使用。
