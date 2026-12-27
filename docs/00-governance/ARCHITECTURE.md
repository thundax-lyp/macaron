# Macaron Session Sync 整体架构约束

以下边界适用于所有入口、服务、辅助程序和原型，覆盖安装、运行、维护、升级和故障恢复。

## 工程布局

根目录通过 [pnpm 脚本](../../package.json) 统一编排构建、检查、测试与清理。pnpm 管理 `packages/*`，Rust 依赖、锁文件与工具链由 [crates 工作区](../../crates/Cargo.toml) 独立管理。Rust 命令先进入 `crates/`，使 rustup 使用该目录的工具链配置。以下路径均相对工程根目录。表中职责为模块边界，实际实现见[当前状态](../40-readiness/CURRENT-READINESS.md)。

| 工程路径 | 包名或用途 | 开发语言与运行环境 | 职责 |
|---|---|---|---|
| `crates/macaron-core/` | `macaron-core` | Rust | 实现 Backup、Restore、Sync，管理快照、增量、冲突、加密与校验，封装 Codex Provider 和存储适配器 |
| `crates/macaron-cli/` | `macaron-cli` | Rust | 生成可执行文件 `macaron`，解析参数，调用 Core，输出文本或版本化 JSON，管理退出状态并按需启动服务 |
| `crates/macaron-app-server/` | `macaron-app-server` | Rust | 提供 Sync App Server 的 JSON-RPC、连接授权、任务通知和临时配置服务，托管 Web，调用 Core |
| `packages/macaron/` | `macaron` | TypeScript、Node.js | 定位并启动原生程序，不实现命令解析或同步逻辑 |
| `packages/macaron-app/` | `macaron-app` | TypeScript、Electron | 桌面窗口、系统集成及自有服务进程管理，复用 Web 组件和 JSON-RPC 客户端 |
| `packages/macaron-web/` | `macaron-web` | TypeScript、浏览器 | 本机配置向导、项目绑定、历史浏览和冲突处理，提供可复用界面与客户端逻辑 |
| `plugins/macaron-session-sync/` | `macaron-session-sync` | Markdown、JSON | 维护 Skill 指令和插件清单，以 `session-sync` 标识接入 Codex，调用 CLI 并解释脱敏结果 |
| [deploy/plugin/](../../deploy/plugin/bundle.json) | 插件打包清单 | JSON | 指定插件源目录、所需文件和配套原生产物配置 |
| [deploy/native/](../../deploy/native/artifact.json) | 原生产物配置 | JSON | 指定 Cargo 工作区、包、命令及构建参数 |
| `scripts/` | 工程自动化 | Shell、Node.js ESM | 按 build、checks、tests、deploy 分别组织构建、检查、测试与交付脚本 |
| `docs/` | 工程文档 | Markdown | 维护需求、设计、架构、数据模型及测试与验收方案 |

## 依赖与职责

本机执行、存储后端和操作系统是三个独立维度。本机启动的 Codex App Server 通过 Provider 和 Transport 访问，Local 是 ObjectStore 的文件系统后端。切换存储不改变进程平台。核心按编译目标选择 Windows、macOS 或 Linux 适配实现，后两者共享 Unix 行为，文件系统与 ACL 差异留在对应平台模块。业务层统一处理授权、恢复计划、写入权和未知结果。见[本机平台接口](../30-designs/DESIGN.md#本机平台接口)。

- Plugin 通过 CLI 接入。CLI 和 Sync App Server 直接依赖 Sync Core。App 与 Web 复用同一套客户端，通过 Sync App Server 访问核心。
- Core 通过 Codex Provider 访问原生数据，通过 Storage Adapter 访问快照存储。两类适配器互不依赖。包边界不要求独立进程。

- 入口负责交互和协议适配。业务判断由共享核心统一执行，不得依赖特定界面、宿主或分发渠道。
- 核心通过适配边界访问外部系统。外部格式、协议和平台差异由对应适配层隔离，不得改变业务语义或绕过核心校验。
- 进程边界不改变授权与数据所有权。调用方只能管理自己启动的进程，不得接管其他实例。

## Codex 集成基本原则（强制）

1. **唯一接入面为官方 Codex App Server JSON-RPC。** 所有 Codex 会话、项目、工具结果、媒体和关联信息仅经协商支持的接口获取或变更。适用于正常运行、诊断、修复和实验。禁止读写内部文件、数据库、索引和锁，禁止以内部路径、缓存、日志或文件系统事件补齐历史。接口能力不足时明确降级或暂停。
2. **边界隔离。** Macaron 自有归档、暂存、映射、凭证、存储适配器和任务日志独立管理。允许启动隔离的官方服务、核验版本与绑定工作目录。不得读取任意工作区内容充当会话数据。
3. **业务身份独立。** 逻辑会话由数据集内稳定 ID 标识。原生 ID 仅标识特定宿主的线程。上下文注入、可见轮次、归档版本、关联标记和实际续聊分别验证。
4. **不提前 Fork Codex。** 不得把修改上游源码或维护私有源码分支作为实现或交付前提。

## 信任与数据边界

- 本机运行环境、凭证与内部状态由本机管理。外部数据不能授予权限、替换本机身份、覆盖运行配置或触发指令执行。
- 所有入口遵守相同的授权和写入检查。只读路径不得触发隐式修复。秘密不得进入模型上下文、日志或普通配置。
- 不假定外部写入者受本系统控制。无法证明写入安全时保留原件并停止相关操作。结果不明时先核实，禁止盲目重放。
- 能力不足时明确报告限制，不以绕过上述边界换取兼容性。
