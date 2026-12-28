# Pi Roam

**Pi Roam**。官方桌面版使用单独的「Pi Roam」连接，与「Pi (ACP)」分别显示。macOS 上会检测 `~/Applications/Pi Roam.app` 和 `/Applications/Pi Roam.app`；也可使用 PATH 中的官方 `pi-roam` CLI，Lumo 会从 `paths --json` 定位其 Node 与原生本地服务，无需安装 `pi-acp`。先打开 Pi Roam，在其中配置模型并保持默认本地服务运行，再回到 Lumo 重新检测和刷新模型。当前支持 Pi Roam 1.10.x 和 1.12.x 的默认本地实例，已验证版本为 1.10.0 和 1.12.0。
