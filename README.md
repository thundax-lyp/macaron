# Session Sync

**把 Codex 会话带到另一台电脑，接着上次的工作。**

Session Sync 的主要入口是 Codex 插件及其内置 Skill，工程名和命令名为 `macaron`。目标是把项目归属、对话、工具操作和附件保存到自己选择的存储，在不同设备上查阅归档，或在新的 Codex 会话中接着工作。历史由 Session Sync 展示，目标 Codex 只显示本机产生的轮次。项目源码、账号凭证和本机运行环境不随会话迁移。

> **开发阶段** · macOS 原生 CLI 已支持同机单项目明文备份和授权离线阅读。默认遮盖可能遗漏敏感信息。仅用隔离的合成会话试用，尚未发布，恢复和同步未接通。

## 试用 macOS 原生候选包

在空目录放入可信来源的同架构压缩包和对应的 .sha256 文件。逐步执行，校验失败或版本不符就停止。摘要用于检查文件是否一致，无法证明来源。

```sh
shasum -a 256 -c *.tar.gz.sha256
tar -xzf *.tar.gz
./macaron --version --json | diff - version.json
./macaron --help
```

运行无需 Node.js、App 或插件。首次备份需在 PATH 中提供支持项目接口的原生 Codex，并在隔离环境中准备已有单根项目与非空会话。跟随帮助配置私有空目录，按根目录核对并绑定项目。把输出的同步 ID 用在 `./macaron backup --project <同步ID>`。

- 仅备份时，核对后给原命令追加发布问题的 `--confirm <发布ID>=mask`。需要离线阅读时，在同一次调用再追加 `--confirm <阅读ID>=grant`。已有快照可按 `./macaron backup --help` 单独授权或撤销。
- 看到待确认时还没有发布。退出 1 请逐项检查，部分成功时保留已发布的快照 ID。内容无变化会沿用原快照。
- 保留本机 HOME 和仓库。断开来源后重新运行 `./macaron snapshot list`，按时间选定快照，跟随输出的会话列表和阅读命令，在命令前加 `./macaron`。查看旧版时始终使用同一个旧快照 ID。

## 计划发布与首次使用

- **在 Codex 中使用**　从 Codex Plugin Marketplace 或 GitHub 安装 Session Sync 插件，请 Skill 帮你配置备份。首次调用时，Skill 会复用已有的兼容 `macaron`。如需安装或升级，征得你同意后优先使用 npm，沿用你配置的包源。没有 npm 时，直接从 GitHub Releases 安装适合本机的原生程序，无需另装 Node.js 或 Rust。
- **使用终端**　从 GitHub Releases 下载对应平台的原生 CLI，或通过 npm 安装启动器。两种方式都使用 `macaron` 命令。
- **使用桌面 App**　从 GitHub Releases 下载 Electron 安装包，已包含所需的本机服务。
- **使用浏览器**　从 GitHub Releases 获取原生程序，运行 `macaron server` 打开随附的本机 Web 控制台，无需安装桌面 App。

首次配置时，Codex 会询问存储类型、目录或不含凭证的地址。只有需要凭证时才打开临时本机页面。请在页面中输入密码或密钥，不要发到对话中。回到 Codex 后核对配置，首次上传需另行确认。

## 计划支持的使用方式

- **备份**　将全部或选定项目保存到本地目录、Git 仓库或 S3 兼容服务。默认遮盖识别出的敏感文本。**实际被遮盖的会话副本只能保存和查询，不能恢复或同步写入 Codex。** 如需跨设备续聊，请在保存时确认风险并授权保存完整原文。
- **恢复**　在新设备选择来源并绑定本机项目目录。通过官方 App Server 为新线程准备获准的上下文，保留原有线程。无法确认结果时暂停，避免重复注入。指定旧备份也会保留本机已有历史，跳过已知有效删除的会话。
- **同步**　每台设备主动引入变化，独立续写时保留本机主会话，其他分叉自动归入可查阅的侧边会话。只有本机没有该会话且存在多个分叉时才需选择引入哪个版本。
- **查询**　在 Codex 中检索已授权的归档历史，无需先把整个项目恢复到本机。

## 本地开发

根目录使用 Node.js 22 和 pnpm 12.15.0 编排任务。请先安装 rustup，进入 `crates/` 执行 Cargo 时会按 [Rust 工具链配置](crates/rust-toolchain.toml) 选择 Rust 1.99.1。

```sh
pnpm install --frozen-lockfile
pnpm check
pnpm build
pnpm test
```

在命令后加 `:rust` 或 `:ts` 可单独构建、检查或测试，例如 `pnpm check:rust` 包含 Clippy，`pnpm build:ts` 编译三个 TypeScript 包。TypeScript 测试覆盖启动器、App 生命周期和 Web 客户端等模块。根目录执行 `pnpm clean` 清理默认的 `crates/target/` 和各包的 `dist/`。

在 macOS 上执行 `pnpm build:native "$TMPDIR"`，按[原生配置](deploy/native/artifact.json)构建本机候选包，输出路径所在目录包含校验文件。此步骤不发布。

单独开发 Rust 时可直接使用 Cargo，无需 Node.js。

```sh
cd crates
cargo build --workspace --locked
cargo test --workspace --locked
cargo run --locked -p macaron-cli -- --help
```

本地运行 `pnpm run ci` 可依次完成仓库检查、编译与测试。只检查工程结构、文档链接、格式和 CI 脚本时，运行 `pnpm check:repo`。

## 许可证

Session Sync 采用 [Apache License 2.0](LICENSE)（SPDX 标识符 `Apache-2.0`）。
