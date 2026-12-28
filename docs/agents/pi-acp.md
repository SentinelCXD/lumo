# Pi (ACP) 会话级 MCP

Pi (ACP) 使用独立的 `pi-acp` 适配器，和官方 Pi Roam 是两个连接。默认 Pi 连接使用 MCP 时，Lumo 为该进程生成临时扩展与配置，将 stdio、HTTP、SSE 服务器桥接为会话内的 MCP 服务。需要官方 npm 安装的 `@earendil-works/pi-coding-agent` 及 Node.js。

工具调用通过 Pi 原生确认界面转为 Lumo 审批；拒绝的调用不会到达工具后端。临时目录随连接退出清理，不修改 Pi 的全局 MCP 或账号文件。自定义命令、参数和独立账号保留其原有行为。

验证命令：`cargo test --offline --locked --lib pi_mcp`，以及桌面 `desktop-mcp-proxy.test.ts`。
