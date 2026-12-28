# Macaron Session Sync

Macaron Session Sync 用来备份和查阅 Codex 项目会话，工程名和命令名为 `macaron`。你可以在本机保存一个项目的会话快照，之后即使无法连接原来的 Codex，也能按时间找到旧快照，查看当时的对话和工具操作。

第一阶段面向 macOS 和 Linux。Windows 兼容性仍待验证，暂不提供正式支持。

> **开发预览 · 尚未正式发布**
> macOS 原生 CLI 提供候选包试用，Linux ARM64 已完成本机开发验证，尚未正式发布。备份以明文保存在本机，默认遮盖仍可能遗漏敏感信息。请仅在隔离环境中使用合成会话。

## 功能

| 功能 | 当前支持范围 |
| --- | --- |
| 项目备份 | 按根目录绑定单个项目，将会话保存到本地目录。内容未变化时复用已有快照。 |
| 离线阅读 | 授权后可按快照查看会话、轮次和工具操作。附件仅展示引用，历史操作不会重新执行。 |
| 跨设备恢复与同步 | 规划中。当前的遮盖快照仅供查阅，无法写回 Codex。 |
| Git 和 S3 兼容存储 | 第一阶段只支持本地目录（Local）。Git 和 S3 暂不提供正式支持。 |

项目源码、账号凭证和本机运行环境不随会话迁移。

## 安装方式

如果你已获得可信来源的 macOS 候选包，请选择与本机架构匹配的版本，将一个压缩包和对应的 `.sha256` 文件放入同一空目录。在该目录逐行执行以下命令。校验失败或版本不一致时请停止。

```sh
shasum -a 256 -c *.tar.gz.sha256
tar -xzf *.tar.gz
./macaron --version --json | diff - version.json
./macaron --help
```

校验应显示 `OK`，版本比对应无差异，最后一条命令会显示使用帮助。校验和只能检查文件是否一致。运行原生 CLI 无需安装 Node.js、Rust、桌面 App 或插件。

## 快速开始

首次备份需要在 `PATH` 中提供支持实验性项目接口的原生 Codex，并准备一个只有一个根目录、至少有一条合成会话的项目。以下命令中的尖括号及其内容都要替换为实际值。

### 1. 配置本地存储

先用 `ls -ld "$HOME"` 检查主目录。Macaron 要求 `HOME`、已有的 `$HOME/.macaron` 和备份目标都归当前用户所有，权限为 `0700`（`drwx------`），且所在挂载可写。若主目录是 `0750` 或 `0755`，请在隔离测试环境使用单独的私有 `HOME`，后续命令保持同一设置。不要为试用修改日常主目录的权限。切换 `HOME` 也会改变默认的 `CODEX_HOME`，请确认指向专用的合成会话来源。

```sh
mkdir -m 700 "$HOME/session-sync-demo"
./macaron setup --storage local --path "$HOME/session-sync-demo" --encrypted false
```

请选择新的私有空目录。如果示例目录已存在，请换一个名称。核对路径和明文存储提示后，在原 `setup` 命令末尾追加 `--confirm <确认ID>=save` 重新执行。用 `./macaron setup --json` 检查保存结果。

### 2. 绑定项目并备份

```sh
./macaron project list
./macaron project bind <原生ID> "<项目根目录>"
```

按根目录核对项目，在原 `bind` 命令末尾追加 `--confirm <确认ID>=bind` 重新执行。将返回的**同步 ID** 用于备份。

```sh
./macaron backup --project <同步ID>
```

看到待确认提示时，快照尚未发布。核对范围、风险和跳过项后，在原命令末尾追加 `--confirm <发布ID>=mask`。如需下一步的离线阅读，同时追加 `--confirm <阅读ID>=grant`。部分成功时请逐项核对结果并保留已发布的快照 ID。已有快照可按 `./macaron backup --help` 单独授权或撤销阅读许可。

### 3. 离线查看快照

保留本机 HOME 和备份目录。授权后，即使断开来源，也可以列出快照，选择一个时间点，查看该版本中的会话。

```sh
./macaron snapshot list
./macaron thread list --snapshot <快照ID>
./macaron thread read <会话ID> --snapshot <快照ID>
```

查看历史版本时，后两条命令使用同一个快照 ID。

## 发布方式

当前通过 macOS 原生候选包试用。以下是正式发布计划，尚未开放安装。

| 渠道 | 计划提供的内容 |
| --- | --- |
| Codex Plugin Marketplace 或 GitHub | Macaron Session Sync 插件和内置 Skill，引导首次配置，复用已有的兼容 CLI。 |
| npm | `macaron` 命令行启动器。 |
| GitHub Releases | 分平台原生 CLI 压缩包和桌面 App 安装包。计划通过 `macaron server` 打开本机 Web 控制台。 |

## 许可证

Macaron Session Sync 采用 [Apache License 2.0](LICENSE)（SPDX 标识符 `Apache-2.0`）。
