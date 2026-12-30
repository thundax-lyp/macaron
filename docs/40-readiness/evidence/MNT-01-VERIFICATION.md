# MNT-01 环境检查报告验收证据

[需求](../../10-requirements/REQUIREMENTS.md#mnt-状态检查与维护) · [验收分册](../READINESS-MAINTENANCE.md#mnt-01) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

| 场景编号 | 适用条件 | 本层验证 | 正式验收 | 判定依据 | 剩余缺口与下一步 |
|---|---|---|---|---|---|
| <a id="sample-mnt-01-01"></a>MNT-01-01 | macOS CLI doctor | 通过 | 受阻 | [首次安装与能力对照](#5-2026-12-24-mnt01a-握手复验) | 补真实配置、宿主与绑定权限以及其他维护入口 |
| <a id="sample-mnt-01-02"></a>MNT-01-02 | 静态报告与本机目录样本 | 通过 | 受阻 | [条件发布与数量对照](#5-2026-12-24-mnt01a-握手复验) | 补真实只读后端和官方 Revert 有效轮次 |
| MNT-01-01 | Unix Provider | 通过 | 受阻 | [F04 实测](#逐项实测) | 补非 Unix 自启、真实能力核验和无远端 doctor、inspect、repair --dry-run 报告及零写入对照 |

## 2. 2026-12-24 F04

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | MNT-01-01，TEST-14，RPC 产品流程的补证，按 d098851 矩阵归档 |
| 被测交付物 | [341ae1ed1eda018ea1b8400650f403ca3d933e56](https://github.com/thundax-lyp/macaron/blob/341ae1ed1eda018ea1b8400650f403ca3d933e56/crates/macaron-core/tests/provider.rs)，按已合并记录补录，未在本轮复跑，见 [PR #7](https://github.com/thundax-lyp/macaron/pull/7) |
| 环境与接入 | macOS arm64，Cargo 1.99.1。模拟传输及隔离本机 stdio |
| 隔离与样本 | 合成双读、异常写回执、自有与外部进程。隔离 HOME 和 CODEX_HOME 的真实对照仅握手 |
| 独立对照 | 按请求 ID 核对逆序结果，以发送清单、注入次数和独立进程存活探测对照 |

### 执行与复跑

在 crates/ 执行 `cargo test --locked -p macaron-core --test provider` 7/7。根目录 `pnpm check:repo` 12/12，`pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust` 通过，16 项，另 5 组零测试。另在 crates/ 用 `cargo build -p macaron-core --locked` 配合临时 Rust 冒烟程序。原 PR 未附完整临时程序和清理日志，未独立复跑握手。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 本层判定 | 证据定位 |
|---|---|---|---|---|---|
| MNT-01-01 只读检查 | 正向 | 按 ID 返回 | 两轮逆序双读均对应，仅握手与两次 read，零修复 | 通过 | 模拟传输 |
| MNT-01-01 异常响应 | 反向 | 拒绝或冻结 | 错目标拒绝，低版本零业务调用，错误未泄露合成凭证，断开和异常回执未知，注入仅一次 | 通过 | 模拟传输 |
| MNT-01-01 本机 initialize | 正反向 | 按版本及能力判断 | 0.161.0 低于下限，0.180.0-alpha.5.1 达标，均未返回方法清单。后者 spawn/connect 成功，read=false、inject=false | 通过 | 本机冒烟 |
| MNT-01-01 关闭连接 | 反向 | 释放线程且不误杀 | 首轮 P2 保留连接对象时通道未释放，44672a1 释放通道并 join。次轮 P2 后代持有管道可阻塞，341ae1e 改用可 shutdown 的 Unix socket 对 | 通过 | only_owned_process_is_reaped |

### 写入与恢复读回

后代继承双向 I/O 并发送 4 MiB，close 与 Drop 各在 1 秒内完成。两轮重复关闭后收发均失败，自有进程退出，外部进程存活。本机冒烟独立探测关闭前存活、重复关闭后退出。未做真实业务写入或重启。

### 限制与复验

仅覆盖Unix Provider。补非 Unix 自启、真实能力核验和无远端 doctor、inspect、repair --dry-run 报告及零写入对照。其余子场景未在本轮验证。

## 3. 2026-12-24 MNT01a

### 版本与验证条件

按 1e9d78c 的 TEST-14 验证 MNT-01-01、MNT-01-02 的 doctor 子集。被测工作区与代码提交 [61cdd42](https://github.com/thundax-lyp/macaron/commit/61cdd42ba0c2a757c9e510d798cfc59effaf864a) 一致。使用 macOS arm64、Rust 1.99.1、pnpm 12.15.0、debug CLI。第 2 轮仅保留为 Provider 历史补证。

[四组回归样本](../../../crates/macaron-cli/tests/doctor.rs) 各用独立临时目录。子进程清空继承环境，HOME、空 CODEX_HOME、PATH 和工作目录限定在样本内。配置、保护文件、服务标识仅含合成标记。进程不启动服务。适配测试另用 Core Client 和模拟 0.180.0 握手。

### 执行与复跑

在 crates 依次运行 `cargo test --locked -p macaron-cli --test doctor_a`、`cargo test --locked -p macaron-cli`。初跑 3 例通过，根目录 `pnpm check:rust` 因测试显式释放 Client 触发 `drop_non_drop`，退出 101。移除多余调用并增加本地目录对照后重跑，专项 4/4，CLI 集成 10/10，lib、main 单元及文档测试各 0。根目录依次运行 `pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust`、`pnpm check:repo`，均退出 0。Rust 工作区 37 通过、1 忽略，仓库检查 12 通过。样本退出时删除临时树，重跑从新目录开始。

### 逐项实测与独立读回

| 场景与方向 | 预期 | 实测及断言定位 | 本层 |
|---|---|---|---|
| MNT-01-01 正向 | 无配置可查本机，未确认项保留 | first_install 两次人读和 JSON 均 12 项，host、directory 已确认，握手和存储未知。stdout 单对象 schemaVersion=1、success=false，退出 1，stderr 空。根目录保持 2 项，保护文件逐字节一致，隔离 home 为空 | 通过 |
| MNT-01-01 反向 | 用法错误不分派，不执行候选程序 | first_install 的 doctor --dry-run --json 退出 2，无 results，回调未进入。status --json 仍退出 1。mode 对照 0600 与 0700，执行位失败转已确认，握手始终未知，无调用标记 | 通过 |
| MNT-01-01 反向 | 不可用与能力不足单列 | limited_connection 两轮以普通文件替代目录，目录及模拟不可用项失败。连接样本只记录 initialize、initialized，read 可用，inject 未获授权。配置与保护文件字节不变，报告未出现合成标记 | 通过 |
| MNT-01-02 正反向 | 读取不能证明条件发布，不推断会话丢失 | local_listing 的无配置、缺目录、可打开分别为未知、失败、已确认，缺目录未创建。测试自行将对象从 1 增至 2，含 Revert 标记的保护对象与新增对象两次读回一致，报告完全相同。limited_connection 的只读样本写权限失败，仅可读样本写权限未知，两者条件发布均未知 | 通过 |

### 限制与复验

CLI 只检查宿主、当前目录和 PATH 文件执行位，未加载持久配置。连接与存储状态由适配测试提供，未接真实授权、服务版本探测、非 Unix 自启或远端。目录对照仅证明最终状态，未采集系统调用。静态检查无远端写接口，未读取会话或验证真实 Revert。须在配置与 Provider 接入后补宿主、后端、有效轮次及 inspect、repair --dry-run 联合验证。正式验收仍受阻。

## 4. 2026-12-24 MNT01a 主线复验

### 版本与验证条件

[bad8d1d](https://github.com/thundax-lyp/macaron/commit/bad8d1d8b14690556e7c0e23ceb6c778ffd2c663) 整合 main 4bc6ba0。Provider 新增采集连接和实验开关分流，普通 Client 仍默认关闭实验能力。沿用[第 3 轮](#3-2026-12-24-mnt01a)的平台、四组样本、独立对照和清理方式，重跑 TEST-14 入口补证及 [Provider 回归](../../../crates/macaron-core/tests/integration/provider.rs)和[协议回归](../../../crates/macaron-core/tests/domain/provider/protocol.rs)。

### 执行与复跑

在 crates 依次运行 `cargo test --locked -p macaron-core --test provider`、`cargo test --locked -p macaron-cli --test doctor_a`、`cargo test --locked -p macaron-cli`。分别通过 7、4、10 项，CLI 总数含专项，lib、main 单元与文档测试各 0。根目录 `pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust`、`pnpm check:repo` 均退出 0，工作区 45 通过、1 忽略，仓库检查 12 通过。

### 逐项实测与限制

| 场景 | 正向预期与实测 | 反向预期与独立读回 | 本层 |
|---|---|---|---|
| MNT-01-01 | 首装两轮均输出 12 项，未知退出 1，配置未创建。模拟握手只发 initialize、initialized，Provider 逆序读取对应正确 | 非法参数退出 2 且未分派。0600 文件无执行位，0700 仍未启动。空 home、保护文件和合成配置不变。Provider 低版本阻断业务，异常回执冻结写入 | 通过 |
| MNT-01-02 | 缺目录未创建，读取入口可用仍保留条件发布未知 | 只读样本写权限失败。1 项增至 2 项后两轮报告相同，重新读取两个对象字节未变 | 通过 |

本轮不扩展第 3 轮验证范围。未启用采集连接，未验证实际远端、真实 Revert 或维护 RPC，正式验收受阻。

## 5. 2026-12-24 MNT01a 握手复验

### 版本与验证条件

MASTER 复核发现第 3、4 轮把调用方传入的能力位当作宿主方法可用性。撤销该项原判定，其他断言保留并复跑。[dab841b](https://github.com/thundax-lyp/macaron/commit/dab841b21ab317b9ce383bf758147ac4f8097491) 修改报告与 limited_connection_and_storage_observations，沿用[第 4 轮](#4-2026-12-24-mnt01a-主线复验)环境、样本、清理与全部命令。

### 逐项实测与读回

| 场景 | 正反对照与预期 | 实测 | 本层 |
|---|---|---|---|
| MNT-01-01 | 模拟 0.180.0 握手，read/inject 分别设 true/false 与 false/true，允许和禁用均不能证明宿主方法可用或失败 | 两组各复跑报告两遍，握手 confirmed，两个方法均 unknown、success=false，说明分别随客户端允许、未启用切换。每连接仅 initialize、initialized，零业务调用。保护文件和配置字节一致 | 通过 |
| MNT-01-02 | 对调开关后仍不试写，不从对象数量判断丢失 | 可读与只读样本条件发布均未知，1 项变 2 项报告不变，两个对象读回一致 | 通过 |

编辑中 cargo fmt 首次因多余右括号失败，修正后格式与 Clippy 通过。Provider 7、doctor 4、CLI 集成 10、Rust 工作区 45 通过 1 忽略，CLI 单元与文档各 0，仓库检查 12 通过。无真实宿主方法探测，第 4 轮正式验收缺口不变。

<a id="mnt-host-20261230"></a>

## 6. 2026-12-30 无存储受信宿主开发验证

[TEST-14](../READINESS-MAINTENANCE.md#test-14) 仅核对环境检查。基线 `014298cb2252a6cac14327893cbb39e89f68fc37` 加本轮 Rust 差异，Debug macaron SHA-256 `7c3a22e10085d1b35ce7edfbf2023f5e700766a5fc5b978f8660ac225542ed06`。macOS 26.5.1 arm64，pnpm 12.15.0。生产 124、测试 142 非空新增或修改行。无存储配置，无真实数据。

| 需求 | 条件 | 开发状态 | 验证状态 | 验收 | 依据与缺口 |
|---|---|---|---|---|---|
| [MNT-01-01](../READINESS-MAINTENANCE.md#mnt-01-01) | CLI、stdio RPC | 部分实现 | 已有实测 | — | A、B，缺 Linux 和项目绑定权限核对 |
| [MNT-01-02](../READINESS-MAINTENANCE.md#mnt-01-02) | 未配置存储 | 部分实现 | 已有实测 | — | B、C，缺真实只读后端与 Revert 对照 |

**A　独立版本对照。** 从临时工作目录依次运行 `macaron doctor --json --trusted-codex <受信原生程序绝对路径>` 三次和默认 `macaron doctor --json` 一次。先各自用 `--version` 取得版本。PATH 仅含系统目录，四次 codex.mode 均 failed，12 项报告均退出 1。实测与预期一致。

| 样本 | version | handshake | 限制 |
|---|---|---|---|
| ChatGPT 内置 0.180.0-alpha.5.1 | confirmed，匹配 | confirmed | 独立 initialize 返回 userAgent、codexHome、platformFamily、platformOs，无方法清单 |
| 官方 CLI 0.149.1 | confirmed，匹配 | failed | 低于 0.179.0 |
| /usr/bin/false 断连 | unknown | failed | 未取得回执 |
| 默认静态 | unknown | unknown | 不启动候选 |

**B　请求清单。** [doctor 回归](../../../crates/macaron-cli/tests/doctor.rs) 6/6，含新增 2 项。diagnostic_rpc_only_negotiates 逐帧比对正常、断连、空能力、错 ID、错误帧五组。仅正常和空能力在 initialize 后发送 initialized，五组均关闭，业务请求 0。explicit_host_isolated_from_path_and_project 对照相对路径拒绝、PATH 干扰、断连、低版本、达标版本与脱敏。A 和合成握手均未据客户端开关推定方法，thread/read、thread/inject_items、实验开关、绑定及三项存储权限均 unknown。

**C　独立读回。** A 使用隔离 HOME、CODEX_HOME、临时目录和含一个 baseline 对象的合成仓库。首轮前和每次后重新启动官方 0.180.0-alpha.5.1，经 initialize、initialized 和 thread/list 分别查询归档及未归档清单。5 次均为 0/0，无下一页，仓库均仅 object 且内容为 baseline，诊断临时目录剩余 0。B 五组另逐次比对合成仓库名称及字节一致。只证明空原生清单与合成仓库范围，未读取宿主内部文件。诊断程序在独立临时目录启动，宿主自身初始化文件不属于目标试写。

**开发检查。** 隔离 CODEX_HOME 下 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 通过。默认 282 通过、0 失败、127 忽略，含 Provider 进程回收。CLI main、Web Server lib 和四个包文档共 6 个目标零测试。提交前专项 101 会话边界 1/1。真实宿主专项见 A、C。未跑其余扩展清单、其他平台或正式验收。需求数量与分类不变。

<a id="mnt-rpc-20261230"></a>

## 7. 2026-12-30 配置 RPC 与隔离方法检查

[TEST-14](../READINESS-MAINTENANCE.md#test-14) 仅覆盖 [§1.10](../../10-requirements/REQ-MAINTENANCE.md#110-运行环境与本机会话检查p0) 的无存储 doctor。第 6 轮只验证握手，本轮通过[本机配置 RPC](../../20-interfaces/INTERFACE.md#本机配置与绑定开发子集)和 CLI 核对具体只读调用。版本为基线 `6de069065cb64a033b482bba30bb06a84f8dd8b8` 加本轮 Rust 变更，Debug macaron SHA-256 `9718b9c6f468e25d6eb485e0f7d850fc50c3011117865127fe8d6ed3d206633d`。macOS 26.5.1 arm64，pnpm 12.15.0，官方 Codex 0.180.0-alpha.5.1，独立临时 HOME、CODEX_HOME、环回随机端口和不存在的目标。生产 121、测试 165 非空新增或修改行。

| 需求 | 入口 | 开发状态 | 验证状态 | 正式验收 | 依据及待补证 |
|---|---|---|---|---|---|
| [MNT-01-01](../READINESS-MAINTENANCE.md#mnt-01-01) | CLI、Doctor RPC | 已实现 | 已有实测 | — | A、B，Linux 及非空原生样本未测 |
| [MNT-01-02](../READINESS-MAINTENANCE.md#mnt-01-02) | 隔离诊断 | 已实现 | 已有实测 | — | B、C，真实只读后端及 Revert 对照未测 |

**A　核实方法。** 在另一隔离目录直接以官方 stdio 初始化，experimentalApi=false，三个列表请求各 limit=1。thread/list 返回空页，project/list 返回 -32600 要求实验能力，experimentalFeature/list 返回一项。运行 `macaron doctor --trusted-codex <官方程序绝对路径> --json`，16 项，退出 1。版本和握手均 confirmed，三项依次 confirmed、unknown、confirmed，与独立结果相符。PATH 不含 codex，执行位检查 failed 不干扰指定程序。仅确认隔离连接可调用，实验功能列表不证明实验 API 已开启。

**B　正式入口。** [local.rs](../../../crates/macaron-app-server/tests/local.rs) 使用 Server::bind、Initialize v1 和 Doctor。错误令牌及传入 program 均断开，初始化前报错，空参数握手 unknown。probe=true 时相对程序路径和断连均 failed。合成程序握手成功，方法不存在、拒绝、正常空页依次为 failed、unknown、confirmed。doctor_official 用受信绝对路径验证版本、握手及 thread/list 均 confirmed。各次真实会话访问权、绑定、实验开关、读写及条件发布、thread/read、thread/inject_items 均 unknown，未把客户端开关当作宿主证据。

**C　无试写。** 官方专项在独立原生连接前后各调用 thread/list 两次，活动及归档均 0，无下一页。目标前后不存在，配置 HOME 保持为空。[逐帧回归](../../../crates/macaron-cli/tests/doctor.rs) 对照正常、断连、空能力、错 ID 和错误帧。仅握手成功才追加三个固定列表请求，畸形页不确认。五次均核对合成仓库唯一对象名称和字节未变。无原生内容读取、注入、绑定或存储写请求。隔离宿主可以在自己的临时目录初始化。无法安全核实的权限按需求保留未知。

**执行记录。** `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 均通过，默认 284 通过、0 失败、130 忽略，CLI main、Web Server lib 及四包文档共 6 个目标零测试。提交前专项 1/1。LA03_CODEX 指定受信原生程序，在 crates 执行 `cargo test -p macaron-app-server --locked --test local -- doctor_official --ignored --exact` 和根目录 `pnpm test:extended doctor_official` 均 1/1，同一用例 Debug 与 Release 分别核对。未跑其余扩展、Linux 或正式验收。需求数和分类不变。

### 2026-12-30 第 7 轮汇总状态复核

在 `64cf8568bfa9217ab42b6f3dd33e1030c555f635` 上仅修订文档。[MNT-01 汇总](../CURRENT-READINESS.md#mnt-状态检查与维护)的验收列原误填验证状态「已有实测」，现为「受阻」。按表头逐列核对，父项开发状态仍为「已实现」，两项三级需求均为「已实现 / 已有实测 / —」，与本轮证据和索引一致。核对 TEST-14、证据锚点及相对链接，`pnpm check:repo` 通过。产品代码与测试未变，沿用第 7 轮结果，未重跑 Rust 或正式验收。
