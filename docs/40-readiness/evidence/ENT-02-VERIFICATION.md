# ENT-02 任务结果与退出状态验收证据

[需求](../../10-requirements/REQUIREMENTS.md#7-业务需求与验收) · [验收分册](../READINESS-ENTRY.md#ent-02) · [当前状态](../CURRENT-READINESS.md#逐项需求状态) · [证据索引](INDEX.md)

## 1. 当前结论

[LV01 本轮实测](#lv01-macos-2026-12-25)，双平台验收受阻。

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| <a id="sample-ent-02-03"></a><a id="sample-ent-02-04"></a>ENT-02-03、ENT-02-04 | macOS 明文单项目 CLI 子集 | 通过 | [许可提示复验](#39-2026-12-25-许可提示复验)、[标准流、确认与退出](#38-2026-12-25-原生候选包) | 凭证页面、Skill 及其他业务入口 |
| ENT-02-03 | macOS 正式 Local CLI 同机子集 | 通过 | [跨项目单答复复验](#37-2026-12-25-跨项目单答复复验) B 取消或暂缓不改变 A 的待答复。[双答复复验](#36-2026-12-25-双答复复验) 取消和暂缓返回明确结果与退出码 1。[联合确认与断源复验](#35-2026-12-25-联合确认与断源复验) 终端确认、JSON 结果和非法参数退出复验通过。[正式配置断源读回](#34-2026-12-25-正式配置断源读回) | 补其他业务结果、App 与 Skill 入口 |
| ENT-02-03 | Linux Local CLI | 通过 | [LA11](#33-2026-12-25-la11-引号转义复验) 十五组非法参数退出 2，三个读取命令遇残留载荷或版本不符退出 1，合法操作读回退出 0 | 限预置配置与合成样本 |
| <a id="sample-ent-02-01"></a>ENT-02-01 | Darwin arm64，受控生命周期 | 通过 | [K10 复验](#8-2026-12-24-k10-集成复验) 两种服务各 8/8 | 仅限合成服务和窗口事件 |
| ENT-02-01 | TEST-31 正式入口 | 受阻 | 无正式服务启动入口 | 接入实际窗口、写入调度、Web 和自动化，验证退出及计划保留 |
| ENT-02-03 | Darwin arm64，开发版 CLI，TEST-01 入口层 | 通过 | [F06 集成复验](#4-2026-12-24-f06-集成复验)覆盖 23 个叶命令的语法、分派、退出和机器输出 | 范围仅限解析器及进程边界 |
| ENT-02-03 | Linux 预置 Local 列表 | 通过 | [终端状态与年份边界](#20-2026-12-25-la10-终端状态与年份边界)年份越界且带时间条件时报告缺口并退出 1。[时间过滤与分页](#19-2026-12-25-la10-时间过滤与分页)时间缺口跨页时各页均退出 1。[整合与排序](#18-2026-12-25-la10-整合与排序)空仓库或无命中退出 0，非空仓库缺引用、失效游标或范围内匿名缺口退出 1，范围外不可读成员不影响空页。 | 仅 CLI 子集 |
| ENT-02-03 | TEST-01 正式入口与业务联调 | 受阻 | [CLI 能力与未发布结果](#9-2026-12-24-cli-能力与未发布结果)已覆盖限定 Local 路径和参数解析边界 | 补真实宿主和其余业务处理器的标准流及副作用 |

ENT-02-02 未执行，ENT-02-04 仅本机 CLI 子集通过。ENT-02 整体验收受阻。
| ENT-02-03 | macOS CLI，TEST-01 | 通过 | [LA01 ACL 复验](#12-2026-12-25-la01-acl-复验) 首次配置摘要和明文预览退出 0，六类非法调用退出 2 | 缺正式业务联调和其他入口 |

## 2. 2026-12-24 F06 初测

[PR #2](https://github.com/thundax-lyp/macaron/pull/2) 合入提交 `6f6215f` 引入 Core 共用版本输出。下述复跑沿用 [CLI 基础用例](../../../crates/macaron-cli/tests/cli.rs)和[版本用例](../../../crates/macaron-cli/tests/version.rs)，未单独重测 #2 的旧二进制。

在下轮相同平台，`ebc245fc7b33f716982627ca1985f9a4f80cae01` 按下轮命令运行，CLI 6 项通过。追加[审阅反例](https://github.com/thundax-lyp/macaron/pull/10#discussion_r5041496530)时，创建空目录 home，将其绝对路径设为 CODEX_HOME，在父目录执行 `macaron restore --source home/sessions --json`。预期退出 2，实测返回占位错误并退出 1，来源边界失败。删除空目录。原测试未覆盖自定义目录的相对别名。

## 3. 2026-12-24 F06 复验

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | ENT-02-03，TEST-01，CLI 入口主测，[命令契约](../../20-interfaces/INTERFACE.md#cli-命令树)与[历史查询](../../20-interfaces/INTERFACE.md#历史查询) |
| 被测交付物 | `230081a6acaa1b29662261e07a62fcafc74c15ab` 对应代码树，macaron-cli 0.1.0-dev，修复来源路径规范化 |
| 环境 | Darwin arm64，Rust 1.99.1，pnpm 12.15.0，chrono 0.4.46，serde_json 1.0.157，子进程 TZ=America/New_York |
| 隔离与样本 | 临时 CODEX_HOME，独立测试工作目录含自定义保护目录及一个符号链接，目录内仅有合成保护文件。未连接存储后端、真实会话、凭证或原生服务 |
| 独立对照 | [args.rs](../../../crates/macaron-cli/tests/args.rs) 手列 23 个合法调用和反向样本，以回调次数、进程退出、两条标准流和文件初值 unchanged 对照 |

### 执行与复跑

1. 在仓库根设置临时 `CODEX_HOME`，进入 `crates/` 执行 `cargo test --locked -p macaron-cli --test args` 和 `cargo test --locked -p macaron-cli`。分别通过 3 项和 6 项，后者包含前者，lib、bin 单测和文档测试均为 0。
2. 回根目录依次执行 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust`。全部退出 0，仓库检查 12 项、Rust 工作区 23 项通过，工作区单元和文档目标均为 0。
3. 复跑同一组命令可重建隔离样本。isolated_binary 连续两轮启动独立子进程，每轮结束读回保护文件及外层目录项数，结束后清理样本和临时环境。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| ENT-02-03 命令树 | 正向 | 每个合法叶命令分派一次 | 23 个均为 1 次，sync 项目为 p、q，来源为 d，restore 去重后 2 对映射 | 通过 | leaves |
| ENT-02-03 非法选择 | 反向 | 退出 2、零分派 | 未知、缺值、重复单值、项目与线程冲突、sync 指定临时来源或快照、bind 混用路径和映射、confirm 与预览或非交互冲突均为 2 和 0 次 | 通过 | rejected_before_dispatch、leaves |
| ENT-02-03 版本与帮助 | 正向 | 版本一致，帮助定位当前层 | -V 和 --version 输出 macaron 0.1.0-dev，--version --json 返回 schemaVersion 1、success true、data.version 0.1.0-dev，组和叶帮助退出 0 | 通过 | version、cli、isolated_binary |
| ENT-02-03 来源保护 | 反向 | 内部来源拒绝，相邻路径保留 | 相对文件、目录、含 .. 的路径和符号链接退出 2，未进入固定退出 1 的处理器。同前缀相邻路径退出 1 | 通过 | isolated_binary |
| ENT-02-03 机器输出 | 反向 | 单文档且不回显输入 | 签名 URL 和非法来源均退出 2，stdout 可整体解析为一个对象，success false，有 error，无合成秘密，stderr 为空 | 通过 | isolated_binary |
| ENT-02-03 时间 | 双向 | 当地零点按偏移换算，拒绝空区间 | 纽约 3 月 10 日与 11 日零点分别等于 05:00Z 和 04:00Z，同一时刻作两端退出 2，跨日 23 小时区间进入处理器退出 1 | 通过 | isolated_binary，2024 年春季切换 |

### 写入与恢复读回

两轮 backup 指定保护文件均退出 1。各轮读回内容均为 unchanged，外层目录均为 2 项。返修测试初次将内层文件计入外层，断言实测 2、预期 3，测试退出 101。复核布局后更正预期为 2，清理两次失败运行的合成样本并完整复跑通过。未枚举内部会话。

### 限制与复验

[初测](#2-2026-12-24-f06-初测)的失败由路径规范化和已存在祖先的符号链接解析修复。语法检查未验证实际打开时的路径变化、授权、归档内容、跨平台行为或业务退出映射。正式验收须使用可执行业务的构建重新核对来源、保护对象及真实业务结果。

## 4. 2026-12-24 F06 集成复验

整合 #11 后被测代码为 `e25500412e693b1eb20b45082b93e9055279a78d`。与[上一轮](#3-2026-12-24-f06-复验)相比增加 Core 存储代码与测试，CLI 及锁文件未变。沿用该轮平台、隔离样本、对照和全部命令，重新执行 ENT-02-03 全部入口断言。

| 方向 | 预期与实测 | 证据定位 |
|---|---|---|
| 正向 | 23 个叶命令逐条分派一次，版本输出 0.1.0-dev，合法同前缀来源进入占位处理器 | leaves、version、isolated_binary |
| 反向 | 非法选项退出 2、回调 0 次。内部来源和链接退出 2，JSON 单文档且不含输入标记，两轮保护文件仍为 unchanged、外层目录 2 项，已清理 | rejected_before_dispatch、isolated_binary |

args 3 项、CLI 6 项、仓库检查 12 项、Rust 工作区 26 项通过，检查和构建退出 0，Rust 单元及文档目标为 0。入口层通过。业务依赖与正式验收缺口沿用上一轮，未以存储测试代替业务执行。

## 5. 2026-12-24 K10 首轮

[PR #9](https://github.com/thundax-lyp/macaron/pull/9) 首版 `727951315afc8cefaabee60c55b94512eba88c5c` 正常关闭和服务异常退出 6/6。宿主异常终止失败，见 [Linux 审阅复现](https://github.com/thundax-lyp/macaron/pull/9#discussion_r5041488973)，宿主收到 SIGTERM 后子进程仍存活。该平台尚未在本机复验。

## 6. 2026-12-24 K10 宿主存活通道复验

### 版本与验证条件

ENT-02-01（TEST-31）受控集成补证，代码和验收矩阵 `702736ef5553881e2fd924780ef764ce83401c03`。Darwin arm64、Node 22.23.2、pnpm 12.15.0、rustc 1.99.1。注入窗口与握手，每例独立临时 CODEX_HOME。两窗共用一个真实合成服务，另启一个环回 HTTP 进程，合成计划 enabled 初值 true。无原生会话、凭证或真实自动化。

### 复跑

1. 根目录运行 `pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust`，均退出 0。15 项通过，3 个单测目标和 2 个文档测试目标零测试。[owned_service](../../../crates/macaron-app-server/tests/parent.rs) 为辅助入口，默认忽略 1 项。
2. 按现目录复跑用 `pnpm --dir packages/macaron-desktop run test -- tests/lifecycle.test.ts`。默认 Node 合成服务及另设 K10_SERVER 为上一步生成的 parent 测试可执行文件绝对路径各运行一次，均 7/7、退出 0。仅宿主异常用例切换 Rust 服务。参见[生命周期测试](../../../packages/macaron-desktop/tests/lifecycle.test.ts)。
3. `pnpm check:ts`、`pnpm build:ts`、`pnpm run test:ts`、`pnpm check:repo` 均退出 0，TS 16/16，治理 12/12。测试结束回收探针、清理目录，重复执行重新生成样本。

### 逐项实测

| ENT-02-01 断言 | 方向 | 预期 | 实测及定位 | 本层判定 |
|---|---|---|---|---|
| 空闲与写入 | 正向 | 末窗关闭停止接单，写完再退出 | 两个 last window 用例中首窗关闭后请求返回 1，末窗后拒绝请求与新窗口，重复关闭只 disconnect、quit 各一次。写入闸门释放前服务仍存活，written 先于断连 | 通过 |
| 启动故障 | 反向 | 报错并回收 | missing binary 返回 ENOENT，failed handshake 返回 Handshake failed，已启动 PID 退出 | 通过 |
| 服务退出 | 反向 | 悬挂请求能结束，不重试 | 两个 unexpected exit 用例在末窗关闭前后杀服务，均报 result unknown, do not retry，调用 1 次，拒绝再接单 | 通过 |
| 宿主退出 | 反向 | 失去宿主后安全收尾 | host termination 中对宿主句柄发 SIGKILL，Rust 服务 stdin EOF 后拒绝新许可，写完再退出。Rust 独立测试还确认持有许可时等待未结束，非法管道数据也关闭入口 | 通过 |

### 写入与恢复读回

空闲、写入与宿主异常用例通过信号 0 观察服务 PID 返回 ESRCH。异常宿主用例先核对完整 PID 与服务 ready 文件，退出后读取 completed 为 done。三例退出后独立 HTTP 返回 live，计划文件仍为原文。未知写入不自动重试，未做持久化重启恢复。

### 限制与复验

当前服务仅库，正式 main 须在启动时调用 Parent::from_env，派发持有 admit 许可至安全结束，主线程 wait(stdin, stop_listener) 返回后退出。未测真实 Electron、托盘、正式 Web、系统计划及 Linux 原故障环境。服务仍存活且写入无法结束时继续等待。

## 7. 2026-12-24 K10 退出判定复验

[Linux 审阅记录](https://github.com/thundax-lyp/macaron/pull/9#discussion_r5041521198) 在上一版得到 6 通过、1 失败。容器 PID 1 未回收的孤儿已是 Z，信号 0 仍成功，测试误判。被测版本 `afdde9fd2a67da18f8a53e8380c84830afac5294` 仅调整测试，沿用上一轮服务代码、样本和环境。

按上一轮两种定向命令各 8/8，TS 检查、构建、17/17 测试及仓库 12/12 均成功。ENT-02-01 正向读回 completed 为 done、PID 已不存在，独立探针和计划不变。反向 Linux orphan state 用例接受合成 Z，拒绝 S 及带伪 Z 名称的 R。Docker 守护进程不可用，未在原 Linux 容器复测，不能据此确认系统已回收僵尸进程。

## 8. 2026-12-24 K10 集成复验

被测代码 `ea61566dbcec0556498668d7d790eef40e7266ad` 合入主线 `c6a8803` 的 CLI、Core 和 Cargo.lock 变化。按[存活通道复验](#6-2026-12-24-k10-宿主存活通道复验)的环境、样本和命令重新构建并运行，沿用[退出判定](#7-2026-12-24-k10-退出判定复验)。Rust 28 项通过（含 CLI 6 项），7 个零测试目标，辅助入口 1 项默认忽略。指定本轮新构建的 Rust 测试程序及使用默认 Node 服务各 8/8。两种末窗路径均拒绝新请求，宿主终止后读到 done、服务 PID 消失、HTTP 仍为 live，计划未变。挂起请求报结果未知且只调用一次。TS 17/17，仓库 12/12，Rust 和 TS 检查及构建均成功。本层通过，正式验收缺口不变。

## 9. 2026-12-24 CLI 能力与未发布结果

### 版本与验证条件

ENT-02-03，TEST-01，CLI 进程边界。基线 `fa0f3b2d28c02ab3c614e7621a83c571901f5a61`，被测代码为该基线加 macaron-cli 的 src/args.rs、src/archive.rs 和 tests/cli.rs、tests/archive.rs，`git diff -- crates` 的 SHA-256 为 `a6dbdcda3b3d7fa29a28aebce5b4d5adb1ecc070cc3d952858bd21efa77adc16`。Darwin arm64，Cargo 1.99.1、Node.js 22.23.2、pnpm 12.15.0。临时 CODEX_HOME，独立 HOME、合成 stdio 服务和临时 Local 目录。未调用真实 Codex 会话。

### 执行与读回

在 crates 运行 `cargo test --locked -p macaron-cli --test archive --test cli --test args`，归档 6、进程 3、参数 3 项全部通过。根目录 `pnpm run ci` 退出 0，Rust 137 通过、1 忽略、6 个零测试目标，TypeScript 31 通过、1 跳过。

| 场景 | 对照 | 实测与结论 |
|---|---|---|
| ENT-02-03 正向 | 帮助应区分实际入口与语法 | help_distinguishes_available_handlers_from_syntax 验证 doctor、backup、thread read 和 restore，退出 0，标准错误为空，恢复仅显示解析能力 |
| ENT-02-03 反向 | 仅有的线程失去图片授权，不能报告成功或复用旧版 ID | denied_only_keeps_previous_snapshot 先发布含图片的合成线程，再撤销内嵌图片许可。两次新进程均退出 1。JSON 单文档，success=false、published=false、skipped=1、无 snapshotId，逐项失败。终端明确未发布，含 Denied，无 null 和样本秘密 |
| BKP-01-01 补证 | 两次拒绝均不改变目标 | 比较两次操作前后 Local 文件名和内容，一致。恢复原授权后新进程按保存的旧 ID 读回成功 |

本层通过。未验证真实宿主、非 Unix 平台、跨机断网、独立导出、恢复同步和正式 Skill 入口。正式验收仍受阻。

## 10. 2026-12-25 LA01

### 版本与验证条件

ENT-02-03，TEST-01，基线 e647eaf，开发构建 429e64a，macOS 26.5.1 arm64，Rust 1.99.1，pnpm 12.15.0。四组独立临时样本，每组使用空 HOME、独立 CODEX_HOME 和本机目标，初始权限 0700。清空子进程环境后指定隔离路径，不启动宿主或 RPC。

### 执行与复跑

根目录执行 pnpm check:rust、pnpm build:rust、pnpm run test:rust 均成功。工作区 141 通过、0 失败，owned_service 由生命周期套件另行驱动，本次忽略。App Server 库、CLI 库与主程序及三个文档测试目标均为零测试。[进程测试](../../../crates/macaron-cli/tests/setup.rs) 4/4 通过。初编译的 Request 引用错误已修复。

### 逐项实测

预期摘要与预览成功，非法调用拒绝。setup --json 返回 configured=false，文本与 JSON 明文预览退出 0。缺 path、孤立 path、非法布尔、预览与确认并用、凭证页与预览并用、未知密码选项均退出 2。机器输出可解析为单个 schemaVersion 1 文档，stderr 为空，未回显样本路径和秘密标记。

### 写入与恢复读回

预期无持久变化。各次进程调用前后独立遍历隔离树，对比路径、权限、链接目标及可读文件内容，均一致。0300 目录只比较目录自身。成功预览前后再次执行 setup --json，完整响应相同。

### 限制与复验

缺正式业务联调和其他入口。仅验证本机候选，能力依据 Local 声明、挂载类型、访问检查和实际目录锁，未试写或模拟不支持条件发布的挂载。非空统一拒绝，未识别真实加密格式。正式验收受阻。

## 11. 2026-12-25 LA01 复验

### 版本与验证条件

ENT-02-03，TEST-01。沿用[首轮](#10-2026-12-25-la01)环境与四组隔离样本，增加第五组独立空目录。ca46053 加目录标志检查及回归用例，开发版 macaron SHA-256 为 `1ba3925274bc032b277acd381d1f71773ba3bedf08d8121f40caf9fd765e6cef`。

### 执行与复跑

首轮自审发现 0700 目标设置 uappnd 后错误返回 0，同目录替换失败 EPERM。现读取目录描述符的仅追加与不可变标志。根目录 pnpm check:rust、pnpm build:rust、pnpm run test:rust 通过。142 通过、0 失败，首轮相同的 1 项忽略和 6 个零测试目标。

### 逐项实测与独立读回

[setup 进程测试](../../../crates/macaron-cli/tests/setup.rs) 5/5 通过。chflags uappnd 后期望拒绝，实测退出 1 并提示条件发布能力不足。chflags nouappnd 后同一目录文本与 JSON 预览均恢复退出 0。前后目录树对照无变化，首轮摘要比较及六种非法调用退出 2 均复验通过。仅验证本机 CLI，首轮正式验收缺口不变。

## 12. 2026-12-25 LA01 ACL 复验

### 版本与验证条件

ENT-02-03，TEST-01。[前轮](#11-2026-12-25-la01-复验)环境和五组隔离样本，另加独立 ACL 样本。8fa5255 加 Darwin ACL 检查及测试，开发版 macaron SHA-256 为 `c863dc8915dc8f352740f3ac4918be491c65a0b0580fec1b5d4a778bafb1e0e4`。

### 执行与复跑

前轮自审发现 0700 目标附加 everyone deny delete_child 后仍退出 0，独立替换失败 EACCES。现只读查询目标目录描述符，拒绝扩展 ACL。根目录 pnpm check:rust、pnpm build:rust、pnpm run test:rust 通过。143 通过、0 失败，仍为 owned_service 忽略及 6 个零测试目标。

### 逐项实测与独立读回

[进程测试](../../../crates/macaron-cli/tests/setup.rs) 6/6 通过。chmod +a "everyone deny delete_child" 后按预期退出 1，提示条件发布能力不足。chmod -N 后同目录文本与 JSON 预览退出 0。目录树、摘要对照和非法调用退出 2 均通过。未区分允许发布的 ACL，含扩展 ACL 的目标统一拒绝。仅本机 CLI，正式验收缺口不变。

## 13. 2026-12-25 LA10

ENT-02-03 / TEST-01，Linux CLI。共用[构建、隔离、独立读回、失败与复跑计数](QRY-01-VERIFICATION.md#13-2026-12-25-la10)。[归档测试](../../../crates/macaron-cli/tests/archive.rs)逐进程解析一个 schemaVersion=1 的 JSON 文档，核对退出状态和 success，检查合成敏感标记未进入标准流。

| 用例 | 预期 | 实测 | 判定 |
|---|---|---|---|
| list_time_boundaries_and_empty_results | 两列表起点包含、终点排除，无命中成功 | 快照以返回创建时间为界，会话以 1970-01-01T00:00:07Z 为界。since 各 1 项，until 与其他项目均空页、游标 null、退出 0。标题未命中为空 | 本层通过 |
| 同例反向 | 失效与用法错误可区分 | bogus 游标退出 1，无 data。会话未指定或指定未知快照退出 1。起止相同退出 2 | 本层通过 |
| legacy_list_and_unchanged_retry | 时间未知时不报告完整无命中 | 两列表带 since 返回 gaps 的 unknownTime，退出 1。混合目录仍返回已知命中 | 本层通过 |

未覆盖正式宿主与其余入口，整体验收受阻。

## 14. 2026-12-25 LA10 列表复验

ENT-02-03 / TEST-01。共用[环境、命令和计数](QRY-01-VERIFICATION.md#14-2026-12-25-la10-列表复验)。第 13 轮两列表起止边界、空页退出 0、无效游标退出 1 无 data、非法时间退出 2 和 unknownTime 缺口均复验通过。[部分结果](../../../crates/macaron-cli/tests/archive/listing.rs)按预期在取消图片许可后仅列无图新版，输出不含第二版 ID。只允许 b 的图片时第二版只列 b。两者均退出 1，success=false，gaps 仅有 reason=unavailable。仅本地 CLI 子集通过。

## 15. 2026-12-25 LA10 主线整合

ENT-02-03 / TEST-01。沿用[第 14 轮](#14-2026-12-25-la10-列表复验)及第 13 轮预期。两列表无命中退出 0，无效游标退出 1 且无 data，时间缺口或图片许可不足时保留可读命中并退出 1，非法区间退出 2。[构建、隔离和复跑计数](QRY-01-VERIFICATION.md#15-2026-12-25-la10-主线整合)。Linux CLI 子集符合预期，正式验收缺口不变。

## 16. 2026-12-25 LA10 导航与时间范围

ENT-02-03 / TEST-01。[构建、隔离、命令与计数](QRY-01-VERIFICATION.md#16-2026-12-25-la10-导航与时间范围)。复跑[第 15 轮](#15-2026-12-25-la10-主线整合)两列表对照，无命中退出 0，无效游标退出 1 且无 data，非法区间退出 2。新增[时间范围对照](../../../crates/macaron-cli/tests/archive/listing.rs)，撤销图片许可，以唯一可读的无图新版创建时间 T 为界。

| 条件 | 预期与实测 | 判定 |
|---|---|---|
| since T 或 since 9999-01-01 | 分别仅新版、空页，gaps 均为空，退出 0 | 本层通过 |
| until T 或不设时间 | 分别为空、仅新版，均只报告 unavailable，退出 1。无时间条件的输出不含第二版 ID | 本层通过 |

Linux 预置 Local CLI 子集通过，其他正式业务及入口缺口不变。

## 17. 2026-12-25 LA10 会话时间复验

ENT-02-03 / TEST-01。共用[构建、隔离、命令与计数](QRY-01-VERIFICATION.md#17-2026-12-25-la10-会话时间复验)。[固定第二版](../../../crates/macaron-cli/tests/archive/listing.rs)的 a、b、c 均在 Unix 第 7 秒更新，仅 b 保留图片许可。按 f1f9088 提交记录，65fccfb 加回归用例时在 crates/ 执行 `cargo test --locked -p macaron-cli --test archive listing::list_pages_keep_original_versions -- --exact`，起点为第 7.001 秒时预期退出 0，实测退出 1，1 项失败。修复后同命令 1 项通过。本轮工作区与断网复跑均覆盖以下断言。

| 条件 | 预期与实测 | 判定 |
|---|---|---|
| since 7.001 秒或 until 7 秒 | items、gaps 均为空，退出 0 | 本层通过 |
| since 7 秒 | 只列 b，gaps 仅含一个匿名 unavailable，退出 1 | 本层通过 |
| 标题 absent，无时间条件 | 无可读命中，不能排除不可读成员，保留同一匿名缺口，退出 1 | 本层通过 |
| [第 16 轮](#16-2026-12-25-la10-导航与时间范围)对照 | 快照范围外缺口不影响空页。两列表无命中退出 0，无效游标退出 1 且无 data，非法区间退出 2 | 本层通过 |

仅 Linux 预置 Local CLI 子集通过，其他业务和正式入口验收仍受阻。

## 18. 2026-12-25 LA10 整合与排序

ENT-02-03 / TEST-01。共用[第 18 轮构建、隔离、命令和计数](QRY-01-VERIFICATION.md#18-2026-12-25-la10-整合与排序)。[空页与拒绝用例](../../../crates/macaron-cli/tests/archive/listing.rs)在工作区和断网环境均通过。

| 条件 | 预期与实测 | 判定 |
|---|---|---|
| 首次备份全部跳过 | 备份退出 1，跳过 1 项。移除合成程序后快照首页退出 0，items、gaps 为空，nextCursor 为 null。无效游标及指定不存在快照均退出 1 | 本层通过 |
| 非空仓库损坏 | 发布后破坏清单，本项目退出 1，其他项目返回空页退出 0。恢复清单再删除发布引用，两项目均退出 1。两组空页和错误游标查询前后独立比对文件，字节不变 | 本层通过 |
| [第 17 轮](#17-2026-12-25-la10-会话时间复验)范围与许可 | 范围外不可读项不影响空页，范围内或仅按标题无法排除时返回匿名 unavailable 并退出 1。两列表无命中退出 0，非法游标退出 1 且无 data，非法区间退出 2 | 本层通过 |

仅 Linux 预置 Local CLI 子集通过，其他业务和正式入口仍待验。

## 19. 2026-12-25 LA10 时间过滤与分页

ENT-02-03 / TEST-01。共用[第 19 轮构建和命令](QRY-01-VERIFICATION.md#19-2026-12-25-la10-时间过滤与分页)。Linux 预置 Local CLI 子集在工作区和断网环境通过。

- [混合页和纯缺口页](QRY-03-VERIFICATION.md#8-2026-12-25-la10-时间过滤与分页)预期各页保留部分完成。实测每次 JSON 均为单文档，success 为 false，退出 1。仅有已知命中的首页 gaps 为空，仍给出下一页游标，续页返回缺口。
- 复跑[第 18 轮](#18-2026-12-25-la10-整合与排序)空仓库、损坏和许可对照。无命中退出 0 且无续页，非法游标退出 1 且无 data，非法区间退出 2。范围外快照无缺口，范围内不可读成员仍报告匿名 unavailable 并退出 1。

新增跨页提示文案未单独核对，正式入口与其他命令仍待验。

## 20. 2026-12-25 LA10 终端状态与年份边界

ENT-02-03 / TEST-01。共用[第 20 轮构建、命令及计数](QRY-01-VERIFICATION.md#20-2026-12-25-la10-终端状态与年份边界)。Linux 预置 Local CLI 在工作区和断网专项实测均符合预期。[边界样本](QRY-03-VERIFICATION.md#9-2026-12-25-la10-终端状态与年份边界)无筛选时退出 0，加时间区间后保留两项命中和两个 unknownTime，success 为 false，退出 1。快照时间越界同样按未知处理。复跑[第 19 轮](#19-2026-12-25-la10-时间过滤与分页)，空列表退出 0 且无续页，失效游标退出 1 且无 data，起止相等退出 2。仅 CLI 子集通过，正式业务入口待验。

## 21. 2026-12-25 LA11

ENT-02-03 / TEST-01，五组非法参数均未分派。独立进程复核页长 0 和 101、缺少轮次三组，均退出 2，stdout 为单个失败 JSON，文件不变。合法分页退出 0，撤权后退出 1。正式业务联调仍待验证。共用[构建、复跑命令、计数与断言](QRY-03-VERIFICATION.md#逐项实测)。

## 22. 2026-12-25 LA11 整合复验

ENT-02-03 / TEST-01，九组非法参数退出 2，含分隔符缺参、错位与选项误用。分隔符后的选项形轮次可读。本层通过，正式业务联调仍受阻。见[构建与命令](QRY-03-VERIFICATION.md#11-2026-12-25-la11-整合复验)及[逐项断言](QRY-03-VERIFICATION.md#整合断言与独立读回)。

## 23. 2026-12-25 LA11 导航复验

ENT-02-03 / TEST-01，分隔符后特殊轮次参数保留原值。九组非法参数退出 2，独立进程复核其中三组的单文档 JSON。Linux CLI 本层通过，正式业务联调仍受阻。见[构建与命令](QRY-03-VERIFICATION.md#12-2026-12-25-la11-导航复验)及[逐项断言](QRY-03-VERIFICATION.md#导航断言与独立读回)。

## 24. 2026-12-25 LA11 主线返修复验

ENT-02-03 / TEST-01，Linux CLI 保留分隔符后的会话和轮次原值。十二组非法调用退出 2 且不分派，独立进程复核三组失败 JSON。正式业务联调仍受阻。见[构建与计数](QRY-03-VERIFICATION.md#13-2026-12-25-la11-主线返修复验)和[独立读回](QRY-03-VERIFICATION.md#返修断言与独立读回)。

## 25. 2026-12-25 LA11 投影返修复验

ENT-02-03 / TEST-01，投影返修后十二组非法参数仍退出 2，独立进程复核三组。 见[第 14 轮构建、命令和断言](QRY-03-VERIFICATION.md#14-2026-12-25-la11-投影返修复验)。仅 Linux 预置 Local 本层通过，正式验收受阻。

## 26. 2026-12-25 LA11 文本边界复验

ENT-02-03 / TEST-01，合法分页成功，十二组非法参数退出 2 且未分派。独立进程三组均返回单个失败 JSON。 仅 Linux 预置 Local 合成样本通过，正式联调仍受阻。见[第 15 轮构建及计数](QRY-03-VERIFICATION.md#15-2026-12-25-la11-文本边界复验)和[独立读回](QRY-03-VERIFICATION.md#文本边界断言与独立读回)。

## 27. 2026-12-25 LA11 跨块复验

ENT-02-03 / TEST-01，Linux 预置明文 Local 合成样本合法分页成功，十二组非法参数退出 2 且未分派，独立进程三组退出 2 并各返回单个失败 JSON。正式业务联调仍受阻。见[第 16 轮被测树与计数](QRY-03-VERIFICATION.md#16-2026-12-25-la11-跨块复验)及[独立读回](QRY-03-VERIFICATION.md#跨块断言与独立读回)。

## 28. 2026-12-25 LA11 协议解析复验

ENT-02-03 / TEST-01，Linux 预置明文 Local 的合法分页成功，十二组非法参数退出 2 且未分派，独立进程三组退出 2。三个读取命令因残留载荷拒读时均退出 1。正式业务联调仍受阻。见[第 17 轮被测树与计数](QRY-03-VERIFICATION.md#17-2026-12-25-la11-协议解析复验)及[独立读回](QRY-03-VERIFICATION.md#协议解析断言与独立读回)。

## 29. 2026-12-25 LA11 列表与阅读复验

ENT-02-03 / TEST-01，Linux 预置 Local 的 read、turns、items 统一解析分隔符，选项形 ID 在终端和 JSON 中均保真。十五组非法参数退出 2 且未分派，独立进程复核三组。共用[第 18 轮版本与复跑](QRY-03-VERIFICATION.md#18-2026-12-25-la11-列表与阅读复验)和[入口断言](QRY-03-VERIFICATION.md#列表与阅读断言及独立读回)。仅入口子集通过，正式业务联调待验。

## 30. 2026-12-25 LA11 命令与媒体复验

ENT-02-03 / TEST-01，Linux 预置单项目明文 Local 默认遮盖，实测 crates 树 `73c85a5b29abf8979f925eebb87642c7249dfb7c`。十五组非法参数退出 2，三个读取命令版本不符退出 1，合法操作读回退出 0。CLI 子集通过，正式验收仍受阻。环境、失败与复跑、独立读回及限制见[第 19 轮对应断言](QRY-03-VERIFICATION.md#命令投影与组合边界)。

## 31. 2026-12-25 LA11 媒体边界复验

ENT-02-03 / TEST-01，Linux 单项目明文 Local 默认遮盖，实测 crates 树 `f1ed969efe0a7621e0cc0d37d42e8cde00716366`。十五组非法参数退出 2，三个读取命令对合法说明退出 0，对残留载荷退出 1，失败 JSON 未带载荷。CLI 子集通过，正式验收受阻。环境、失败对照、复跑与限制见[第 20 轮断言](QRY-03-VERIFICATION.md#说明文字与残留载荷)。

## 32. 2026-12-25 LA11 参数空白复验

ENT-02-03 / TEST-01，Linux 预置单项目明文 Local 默认遮盖，实测 crates 树 `948902576ce7dfdfbe16d5edeca799be66116633`。read、turns、items 对含 U+3000 参数的空尾样本退出 0，带载荷退出 1，失败 JSON 无载荷。十五组非法参数退出 2 且未分派。CLI 子集通过，正式验收受阻。环境、复现、命令和限制见[第 21 轮](QRY-03-VERIFICATION.md#21-2026-12-25-la11-参数空白复验)。

## 33. 2026-12-25 LA11 引号转义复验

ENT-02-03 / TEST-01，Linux 预置单项目明文 Local 默认遮盖，实测 crates 树 `452db5c244ef4ef58e7987c1abb9e431343cedd6`。三个入口对引号内转义空白后的载荷退出 1，失败 JSON 不含载荷，空尾退出 0。十五组非法参数退出 2 且未分派。CLI 子集通过，正式验收受阻。环境、失败对照和复跑见[第 22 轮](QRY-03-VERIFICATION.md#22-2026-12-25-la11-引号转义复验)。

## 34. 2026-12-25 正式配置断源读回

ENT-02-03 / TEST-01。正常终端和 JSON 整读退出 0，待确认与拒读退出 1，非法 limit=0 和无效 --offline-read 值退出 2。 本轮限 macOS 明文 Local 单项目 CLI，整项仍受阻。补其他业务结果、App 与 Skill 入口。

沿用[本轮构建、隔离样本、命令、独立对照、失败及复验计数](QRY-01-VERIFICATION.md#34-2026-12-25-正式配置断源读回)。不重复计数。

## 35. 2026-12-25 联合确认与断源复验

ENT-02-03。终端确认、JSON 结果和非法参数退出复验通过。[复验版本、命令、样本和计数](QRY-01-VERIFICATION.md#35-2026-12-25-联合确认与断源复验)与 QRY-01 共用，上一轮其余适用范围和缺口不变。

## 36. 2026-12-25 双答复复验

ENT-02-03。取消和暂缓返回明确结果与退出码 1。[本轮版本、命令、样本与复验结果](ENT-03-VERIFICATION.md#20-2026-12-25-双答复复验)共用，其他缺口不变。

## 37. 2026-12-25 跨项目单答复复验

ENT-02-03。B 单独取消和暂缓得到明确结果，A 的待答复保持不变。复用[跨项目样本、命令及结果](ENT-03-VERIFICATION.md#21-2026-12-25-跨项目单答复复验)。

## 38. 2026-12-25 原生候选包

ENT-02-03、ENT-02-04 / TEST-01。沿用[原生候选包环境与命令](ENT-01-VERIFICATION.md#10-2026-12-25-原生候选包)的同一轮四项官方宿主测试及独立读回，不重复计数。

ENT-02-03。帮助区分 mask 和 grant，待确认退出 1，终端备份答复提示在 stderr，stdout 为空。JSON 调用 stdout 可整体解析为单个 schemaVersion 1 文档，成功退出 0。项目与会话同时指定在文本和 JSON 下均退出 2。未发现构造的秘密、其他项目正文或图片载荷。

ENT-02-04。无答复的 --non-interactive 退出 1，未发布，目标文件逐字节相同，离线列表仍拒读。取消或暂缓与阅读答复两种顺序合计十二组，均未发布或新增许可。待答复会保存本机确认状态。部分成功与全部跳过均退出 1，[逐项和引用对照](REL-01-VERIFICATION.md#13-2026-12-25-原生候选包)。仅 CLI 子集通过，未验证需凭证入口及 Skill。

## 39. 2026-12-25 许可提示复验

ENT-02-03、ENT-02-04。[同版解包和命令](ENT-01-VERIFICATION.md#11-2026-12-25-许可提示复验)四项及独立子进程通过，沿用上轮断言与缺口。新增 reading_guidance_requires_positive_grant 单测 1 项，覆盖许可缺失、未变、失败和成功四种展示输入。仅 granted 明示已授权，失败时提醒保留来源并核对。实际宿主覆盖仅备份和成功许可，联合授权落盘失败文案仅在展示层验证。

## LV01 macOS 2026-12-25

ENT-02-03 机器结果从 stdout 解析，终端待确认写 stderr，非法参数退出 2。

ENT-02-04 无人值守未代答，退出 1，未发布，目标字节不变。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。
