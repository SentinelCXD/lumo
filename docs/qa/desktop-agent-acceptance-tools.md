# 桌面 Agent 验收工具

发布范围核对（2026-12-29）：下述脚本随 [#112](https://github.com/bubugx/lumo/pull/112) 交付，尚未合入主分支；命令在该实现分支运行。真实账号脚本的自动批准范围、拒绝边界测试和最新复验以该 PR 为准，不能将本页的历史通过结果解释为任意工具请求可以自动放行。

工具仅做验收，不安装或修改全局 CLI、原生账号、默认模型及全局 MCP。运行前在仓库根目录安装项目依赖。

`node scripts/verify-desktop-agent-runtimes.mjs --help` 说明独立 CLI 验收参数。该脚本为官方程序生成临时原生配置，使用本机确定性模型端点，验证 ACP、原生配置、模型请求与重启历史。它不请求真实供应商推理，因此结果不能证明原生账号或真实模型可用。

```sh
LUMO_QA_PI_COMMAND=/path/to/pi LUMO_QA_PI_ACP_COMMAND=/path/to/pi-acp node scripts/verify-desktop-agent-runtimes.mjs pi
LUMO_QA_KIMI_CODE_COMMAND=/path/to/kimi node scripts/verify-desktop-agent-runtimes.mjs kimi-code
```

各 CLI 可用 `LUMO_QA_<AGENT>_COMMAND` 指定；Pi ACP 的命令变量为 `LUMO_QA_PI_ACP_COMMAND`，其伴随 Pi CLI 使用 `LUMO_QA_PI_COMMAND`。模型夹具报告由 `LUMO_DESKTOP_AGENT_EVAL_OUTPUT` 指定，默认写入忽略的 `work/qa/desktop-agent-evaluation`。

`node scripts/verify-desktop-agent-resources.mjs --help` 说明真实资源验收参数。该脚本使用原生已登录账号，会实际请求模型；为所选 Agent 创建临时工作目录和只读 MCP/Skill 随机值探针。只有服务端回执及回答同时匹配才认定 MCP 通过。显式 Skill 和目录发现分别使用新会话验证。Kimi 聊天版不支持注入 MCP，因此其 MCP 项会如实失败；使用 Kimi Code 的完整生产链路验收见对应 Agent 原生测试。

```sh
node scripts/verify-desktop-agent-resources.mjs cline
LUMO_QA_PI_ROAM_APP="/Applications/Pi Roam.app" node scripts/verify-desktop-agent-resources.mjs pi-roam
```

桌面应用支持用户与系统 Applications 目录，或 `LUMO_QA_<AGENT>_APP` 覆盖。桥接脚本仅在选中 Kimi/Pi Roam 时加载，其接入模块需先合入。结果由 `LUMO_AGENT_RESOURCES_OUTPUT` 指定，默认写入 `work/qa/agent-resources`。macOS 实际验收不代表已完成其他平台客户端验收；Windows 原生验证使用仓库 CI 与 Cargo 回归。

缺少 CLI、安装包、桥接模块或认证时返回非零退出码并记录失败；不会将未完成的验收记为成功。失败证据中的已知凭据值会被替换。自动回归覆盖帮助、命令选择、凭据遮蔽、缺少入口时及时退出、按所选 Agent 延迟加载和前端资源传递。

2026-12-28 本机复验：官方 Pi 经本地模型夹具通过 8 项检查，Cline 通过 9 项，均验证进程重启和原生历史。Cline 的真实原生账号资源验收也通过 MCP 回执、显式 Skill 和目录 Skill 三项。帮助、缺少 CLI、日志脱敏及全量项目测试、检查、构建均通过。移除凭据脱敏后对应回归测试失败。
