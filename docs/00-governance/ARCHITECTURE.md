# Macaron Session Sync 整体架构约束

以下边界适用于所有入口、服务、辅助程序和原型，覆盖安装、运行、维护、升级和故障恢复。

## 工程布局

根目录通过 [pnpm 脚本](../../package.json) 统一编排构建、检查、测试与清理。pnpm 管理 `packages/*`，Rust 依赖、锁文件与工具链由 [crates 工作区](../../crates/Cargo.toml) 独立管理。Rust 命令先进入 `crates/`，使 rustup 使用该目录的工具链配置。以下路径均相对工程根目录。表中路径、包名和职责为目标架构，实际实现见[当前状态](../40-readiness/CURRENT-READINESS.md)。

| 工程路径                                            | 包名或用途             | 开发语言与运行环境   | 职责                                                                                                              |
| --------------------------------------------------- | ---------------------- | -------------------- | ----------------------------------------------------------------------------------------------------------------- |
| `crates/macaron/` | `macaron` | Rust | 生成唯一产品二进制，装配适配器，按需启动服务及凭证交接 |
| `crates/macaron-core/` | `macaron-core` | Rust | 定义领域事实、判断规则和外部能力契约 |
| `crates/macaron-runtime/` | `macaron-runtime` | Rust | 编排备份、恢复、同步与查询，执行授权复核及失败处理 |
| `crates/macaron-adapters/` | `macaron-adapters` | Rust | 实现 Core 定义的外部能力，负责原生协议和宿主接入 |
| `crates/macaron-cli/`                               | `macaron-cli`          | Rust                 | 解析参数，调用进程内 Sync App Server，输出文本或版本化 JSON，管理退出状态 |
| `crates/macaron-app-server/`                        | `macaron-app-server`   | Rust                 | 提供进程内应用接口与 JSON-RPC，统一管理授权、配置、任务和进度通知，调用 Runtime                                      |
| `crates/macaron-web-server/`                        | `macaron-web-server`   | Rust                 | 向浏览器提供 Web API，托管页面与临时配置向导，校验访问权限并调用应用服务                                          |
| `packages/macaron/`                                 | `macaron`              | TypeScript、Node.js  | 定位并启动原生程序，不实现命令解析或同步逻辑                                                                      |
| `packages/macaron-desktop/`                         | `macaron-desktop`      | TypeScript、Electron | 在同一应用内维护桌面页面、IPC 桥接和主进程服务，负责系统集成及自有服务进程管理                                    |
| `packages/macaron-web/`                             | `macaron-web`          | TypeScript、浏览器   | 调用 Web Server 提供的 API，展示配置向导、项目绑定、历史浏览和冲突处理页面                                        |
| `plugins/macaron-session-sync/`                     | `macaron-session-sync` | Markdown、JSON       | 维护 Skill 指令和插件清单，以 `session-sync` 标识接入 Codex，调用 CLI 并解释脱敏结果                              |
| [deploy/plugin/](../../deploy/plugin/bundle.json)   | 插件打包清单           | JSON                 | 指定插件源目录、所需文件和配套原生产物配置                                                                        |
| [deploy/native/](../../deploy/native/artifact.json) | 原生产物配置           | JSON                 | 指定 Cargo 工作区、包、命令及构建参数                                                                             |
| `scripts/`                                          | 工程自动化             | Shell、Node.js ESM   | 按 build、checks、tests、deploy 分别组织构建、检查、测试与交付脚本                                                |
| `docs/`                                             | 工程文档               | Markdown             | 维护需求、设计、架构、数据模型及测试与验收方案                                                                    |

### Rust 模块布局

[Core](../../crates/macaron-core/src/lib.rs) 定义规则与接口。[Runtime](../../crates/macaron-runtime/src/lib.rs) 和 [Adapters](../../crates/macaron-adapters/src/lib.rs) 各自只依赖 Core，生产代码只有 [macaron](../../crates/macaron/src/main.rs) 引用具体 Adapters。App Server 依赖 Core 和 Runtime。CLI 与 Web Server 分别只依赖 App Server。以上限制指工作区内的生产依赖。

- **用例。** [backup](../../crates/macaron-runtime/src/backup/mod.rs) 准备、确认和提交备份，[restore](../../crates/macaron-runtime/src/restore/mod.rs) 规划恢复并验证原生写入，[sync](../../crates/macaron-runtime/src/sync/mod.rs) 协调来源与版本决策，[query](../../crates/macaron-runtime/src/query/mod.rs) 负责授权历史的离线阅读、搜索和分页。用例复用领域规则和读写能力，不能以调用另一个入口命令代替授权复核。
- **领域。** `project/` 管理项目元数据与绑定，`session/` 校验会话轮次与继承信息，`snapshot/` 定义快照成员、版本、分段与表示一致性。同步判断与偏好合并放在 `sync/`，附件和内容保护规则分别放在 `media/` 和 `protection/`。
- **归档与存储。** [repository](../../crates/macaron-runtime/src/repository/mod.rs) 按设备引用定位项目版本，读取清单、校验发布凭据并执行条件发布。[Core](../../crates/macaron-core/src/storage.rs) 定义对象、引用与仓库探测规则。[Adapters](../../crates/macaron-adapters/src/storage/mod.rs) 实现 Local、Git、S3、文件锁和目录扫描。Runtime 在取得授权后打开仓库，远端发布前重新核对引用。存储成功本身不授予读取或恢复权限。
- **本机与原生接入。** Adapters 负责官方 Codex App Server 协议、系统凭证和日志落盘。Runtime 管理配置、设备身份、凭证维护和日志状态转换。

## 依赖与职责

本机执行、存储后端和操作系统是三个独立维度。本机启动的 Codex App Server 通过 Provider 和 Transport 访问，Local 是 ObjectStore 的文件系统后端。切换存储不改变进程平台。Adapters 按编译目标选择 Windows、macOS 或 Linux 适配实现，后两者共享 Unix 行为，文件系统与 ACL 差异留在对应平台模块。业务层统一处理授权、恢复计划、写入权和未知结果。见[本机平台接口](../30-designs/DESIGN.md#本机平台接口)。

- Plugin 通过 CLI 接入。Sync App Server 调用 Runtime。CLI 和 Macaron Desktop 直接使用 Sync App Server，Web 页面只调用 Web Server 提供的 API。Desktop 独立维护页面与桌面服务，不依赖 Web 页面或 Web Server。
- [CLI](../../crates/macaron-cli/Cargo.toml) 的生产代码通过 [in_process](../../crates/macaron-app-server/src/in_process/mod.rs) 调用应用服务。CLI 负责参数校验、交互、输出和退出状态。需要真实装配的集成测试归入 macaron。
- [Web Server](../../crates/macaron-web-server/Cargo.toml) 依赖 Sync App Server。Sync App Server 不依赖 Web Server 或界面资源。macaron 按需装配并启动 Web Server，普通命令无需监听端口。HTTP 路由、静态页面和临时凭证页面只属于 Web Server。会话授权与实例收尾由 App Server 提供，浏览器请求不得进入受信 CLI 调用路径。
- Runtime 通过 Codex Provider 访问原生数据，通过 Storage Adapter 访问快照存储。两类适配器互不依赖。包边界不要求独立进程。

- 入口负责交互和协议适配。业务判断由共享核心统一执行，不得依赖特定界面、宿主或分发渠道。
- Runtime 通过 Core 定义的接口访问外部系统。外部格式、协议和平台差异由对应适配层隔离，不得改变业务语义或绕过核心校验。
- 进程边界不改变授权与数据所有权。调用方只能管理自己启动的进程，不得接管其他实例。

测试辅助程序及合成输入仅供测试目标使用，不进入生产依赖或发布产物。[archive 合成宿主](../30-designs/DESIGN.md#archive-host)遵循同一进程所有权和数据隔离边界。

## Rust 架构检查

在根目录运行 `pnpm test:architecture`。默认 Rust 回归包含[架构测试](../../crates/macaron/tests/architecture.rs)。Cargo Metadata 核对工作区生产依赖、平台条件、可选依赖和重命名。ArchUnit 检查文件依赖，[自定义规则](../../crates/macaron/tests/architecture/boundaries.rs)用 Rust 语法树区分同一包的不同入口。下表列出现有实现中用于判断越界的直接引用。

| 范围 | 自动检查 |
| --- | --- |
| 入口 | CLI 通过 `in_process` 调用 App Server。Web Server 只引用 `session` 和 `parent`。会话授权文件不直接依赖受信入口。 |
| 查询 | Runtime 的 `query/` 不直接依赖备份、恢复、同步初始化和执行模块，不显式引用 Provider。允许读取同步来源信息。 |
| 领域和宿主 | Core 不直接访问标准库环境、平台、进程和文件系统接口，允许存储契约引用 `File`、`Metadata` 类型。Core 与 Runtime 不直接使用标准终端输入输出。检查常用 TCP、UDP 类型和子进程启动接口的归属。 |
| 适配器 | Provider 与 Storage 禁止双向直接依赖。在临时副本中分别保留 Unix 与 Windows 实现，展开 `crate::local`、`crate::remote`。系统凭证、图像解码及 HTTP 客户端分别检查现用依赖的归属。 |
| Web 和测试资源 | 限制 `httparse` 和直接嵌入的网页资源进入其他层。检查生产模块对测试文件、测试资源和 ArchUnit 的引用。 |

检查按当前模块布局和使用的库实现。新增入口或替换技术库时同步核对规则。显式 `#[cfg(test)]` 测试模块和 `#[test]` 函数排除在生产源码检查之外。源码检查不展开任意宏，不完整解析重导出、动态路径或复杂条件编译。授权复核、只读行为、原生数据来源、进程所有权和敏感信息流向仍需评审与行为验证。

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
