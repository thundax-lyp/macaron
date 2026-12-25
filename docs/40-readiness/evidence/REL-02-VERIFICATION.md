# REL-02 中断后的最终结果验收证据

[需求](../../10-requirements/REQUIREMENTS.md#rel-可靠性与兼容性) · [验收矩阵](../ACCEPTANCE-MATRIX.md#rel-02) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

[LV01 本轮实测](#lv01-macos-2026-12-25)，双平台验收受阻。

| 场景编号 | 适用条件 | 本层验证 | 正式验收 | 判定依据 | 剩余缺口与下一步 |
|---|---|---|---|---|---|
| REL-02-01 | macOS arm64 正式配置 Local CLI | 通过 | 受阻 | [6b22799 双平台复验](#18-2026-12-25-la08-双平台复验)、[回执用途](#17-2026-12-25-la08-回执用途)、[连续取回](#16-2026-12-25-la08-连续取回)、[离线核实](#15-2026-12-25-la08-离线核实)、[首发暂存](#13-2026-12-25-la08-首发暂存)、[列表整合](#12-2026-12-25-la08-列表整合)、[失败重试](#10-2026-12-25-la08-失败重试)、[原确认复验](#9-2026-12-25-la08-原确认复验)、[LA08](#8-2026-12-25-la08-macos) 丢回执先核批次，本层通过 | 模拟回执缺失，未验证整机断电及跨端恢复 |
| REL-02-01 | Linux x86_64 合成 stdio、真实 Local CLI | 通过 | 受阻 | [6b22799 双平台复验](#18-2026-12-25-la08-双平台复验)、[c1d4bc2 历史补验](#linux-c1d4bc2-历史补验)、[eced720](#14-2026-12-25-la08-linux-列表整合)、[4f5bed2](#11-2026-12-25-la08-linux) 丢回执、未决停止与明确失败重试，本层通过 | 官方宿主未验。模拟回执缺失，未验证整机断电及跨端恢复 |
| REL-02-01 | 本机日志与合成发布端 | 通过 | 受阻 | [F08 主线复验](#7-2026-12-24-f08-媒体恢复整合复验) | 接入业务入口和真实发布端，断网并重启核对批次、发布次数和新版本 |
| REL-02-02 | 隔离测试设施 | 通过 | 受阻 | [F02 实测](#逐项实测) | 接入实际恢复，重启核对原生发现、跳过已验证项、复验暂存并补缺，确认无重复创建 |

## 2. 2026-12-24 F02

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | REL-02-02，TEST-34，Core 产品流程的补证，按 d098851 矩阵归档 |
| 被测交付物 | [be53b292bf10da37fd3749768837d6177caca3cb](https://github.com/thundax-lyp/macaron/blob/be53b292bf10da37fd3749768837d6177caca3cb/scripts/tests/sandbox_check.mjs)，按已合并记录补录，未在本轮复跑，见 [PR #5](https://github.com/thundax-lyp/macaron/pull/5) |
| 环境与接入 | Darwin arm64，Node 22.23.2，pnpm 12.15.0。未接原生服务 |
| 隔离与样本 | 同名设备两组，分别分配 HOME、CODEX_HOME、端口及存储前缀。已验证、暂存、未导入及未选保护样本 |
| 独立对照 | 另一组四项保持原样，进程退出后目录消失且端口可重新绑定 |

### 执行与复跑

根目录 `node scripts/tests/sandbox_check.mjs` 连跑四轮各 4/4，`pnpm check:repo` 12/12。每轮重新分配，使用 cleanup 和退出钩子释放。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 本层判定 | 证据定位 |
|---|---|---|---|---|---|
| REL-02-02 并发隔离 | 正向 | 资源互异 | 四类资源均不同，目录读写、连接和样本读回成功 | 通过 | 同名设备 |
| REL-02-02 异常退出 | 反向 | 清理且保留退出语义 | 注入断言退出 1。修复前默认 SIGTERM、SIGINT 均残留目录，be53b29 修复后两种信号均按原语义退出并回收 | 通过 | 信号子进程 |
| REL-02-02 越界保护 | 反向 | 另一组不变 | 重复清理、根替换及外链后保护样本四项不变，伪造及已释放环境被拒绝 | 通过 | 替换根目录用例 |

### 写入与恢复读回

异常退出后独立检查目录已消失、端口可重新绑定。归属异常拒绝清理。SIGKILL 无退出钩子，端口交接后仍需及时绑定。没有产品重启读回。

### 限制与复验

仅覆盖隔离测试设施。接入实际恢复，重启核对原生发现、跳过已验证项、复验暂存并补缺，确认无重复创建。其余子场景未在本轮验证。

## 3. 2026-12-24 F08

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | REL-02-01，TEST-34，按 dae6899 的验收矩阵做 Core 领域补证 |
| 被测交付物 | d0cfec6，按路径加载 [journal.rs](../../../crates/macaron-core/src/journal.rs)，尚未注册公开模块 |
| 环境 | macOS arm64，Rust 1.99.1，pnpm 12.15.0，本机临时文件 |
| 原生接入 | 未调用宿主或 RPC |
| 隔离与样本 | 临时 CODEX_HOME，独立临时目录，Backup、Sync 各一个合成批次，内存模拟发布端 |
| 独立对照 | 发布回调外计数器，旧版本全 01、新版本全 02，失败前后重读文件逐字节比对 |

### 执行与复跑

1. 仓库根目录设置空临时 CODEX_HOME，进入 crates，运行 `cargo test --locked -p macaron-core --test journal`。加强新版保护和中断断言后连续两次各 4 通过、0 失败。此前初跑 4 通过。
2. 同目录运行 `cargo clippy --locked -p macaron-core --test journal -- -D warnings`，回根目录运行 `pnpm check:repo`，均退出 0，仓库测试 12 通过、0 失败。
3. [测试](../../../crates/macaron-core/tests/journal.rs)每次新建日志，用例结束自动删除样本目录，Shell 退出时删除临时 CODEX_HOME。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| REL-02-01 丢失响应 | 正向 | 查原批次复用 | 两种操作各连续复用两次，发布各 1 次，新版本不变 | 通过 | lost_response |
| REL-02-01 查询未知或身份变化 | 反向 | 暂停 | 查无结果、回执身份或操作变化时日志字节不变，已确认版本不符也被拒绝，日志无合成原文标记 | 通过 | lost_response |
| REL-02-01 意图后中断 | 反向 | 避免重入和重放 | 重入 Busy，回调 panic 后重开读到 Intent，未查明返回 Unknown | 通过 | interrupted_and_busy |
| REL-02-01 尾部损坏 | 反向 | 不误判成功 | 末条少 1 字节仍可读前批回执，后批只见意图，禁止追加。翻转校验字节报 Corrupt，缺文件报 Io 且未重建 | 通过 | damage |
| REL-02-01 明确失败 | 反向 | 保留结果 | 重开仍为 Failed，未再次调用发布 | 通过 | confirmed_failure |

### 写入与恢复读回

每次调用独立打开文件。首次响应丢失后读到 Unknown，查证后两次重开均读到原版本 Published。截断和损坏后再次读取文件，字节与故障样本一致。

### 限制与复验

仅验证本地文件重开和合成回调。需稳定可信的日志位置和发布端原子条件写入，未验证整文件回滚、掉电、实际进程重启、网络或真实后端。正式验收仍受阻，REL-02-02～04 未在本轮执行。

### 公开接口复验

2026-12-24 在同一环境以 c5ca4da 注册 `macaron_core::journal`，测试移除路径加载。独立空临时 CODEX_HOME 随命令退出清理。未整合后续主线。

- 在 crates 运行 `cargo fmt --all -- --check`、`cargo test --locked -p macaron-core --test journal`、`cargo test --workspace --locked`、`cargo clippy --workspace --all-targets --locked -- -D warnings`，均退出 0。
- 定向及工作区各执行上述 4 个用例一次，两次均通过，重开、发布计数和受保护对象断言不变。工作区共 74 通过、0 失败、1 忽略（parent.rs 由 lifecycle.test.ts 单独启动），7 个测试目标各运行 0 项。
- 根目录 `pnpm check:repo` 退出 0，12 通过。正式验收缺口不变。

## 4. 2026-12-24 F08 主线复验

### 版本与验证条件

REL-02-01，TEST-34。被测提交 `f1497bc` 合入主线 `98fb93a`，公开接口 `c5ca4da` 不变。沿用[首轮](#3-2026-12-24-f08)的 macOS arm64、合成样本与独立对照，不接宿主。

### 执行与复跑

使用新建临时 CODEX_HOME，按[公开接口复验](#公开接口复验)的命令和清理步骤复跑，全部退出 0。定向 4 通过，工作区 74 通过、0 失败、1 忽略（parent.rs），7 个目标运行 0 项。格式与 Clippy 通过，仓库检查 12 通过。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| REL-02-01 失联与回查 | 正反 | 仅复用匹配批次 | Backup、Sync 各发布一次，未知及身份不符暂停，查证后各复用两次，新版本保留 | 通过 | lost_response |
| REL-02-01 中断或失败 | 反向 | 不重放 | 重入被拒，重开保留意图或失败状态 | 通过 | interrupted_and_busy、confirmed_failure |
| REL-02-01 截断及损坏 | 反向 | 不误报成功 | 前批确认可读，残尾停止追加，损坏或缺文件报错 | 通过 | damage |

### 写入与恢复读回

[公开接口测试](../../../crates/macaron-core/tests/journal.rs)重新打开日志核对 Unknown 与 Published，独立计数发布调用。失败后日志字节及受保护版本均与预期一致。

### 限制与复验

领域层通过。缺正式业务入口与真实后端中断、重启证据，尚需核对实际条件发布、恢复写入边界、两端基线与候选可见性。REL-02-02～05 本轮未执行。

## 5. 2026-12-24 F08 身份模块整合复验

### 版本与验证条件

REL-02-01，TEST-34。合并提交 `276784b` 保留主线 `4510578` 的 identity、依赖和锁文件，新增 journal 导出。沿用[首轮](#3-2026-12-24-f08)的 macOS arm64 环境、独立计数与合成样本。

### 执行与复跑

新建空临时 CODEX_HOME，按[公开接口复验](#公开接口复验)命令运行并清理，退出均为 0。定向 4 通过，工作区 79 通过、0 失败、1 忽略（parent.rs），7 个目标各 0 项。格式和 Clippy 通过，仓库检查 12 通过。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| REL-02-01 发布失联 | 正反 | 查证才复用 | Backup 和 Sync 各发布一次，匹配后各复用两次，未知及身份不符停止，新版本不变 | 通过 | lost_response |
| REL-02-01 中断和失败 | 反向 | 禁止重放 | 重入 Busy，重开仍见 Intent 或 Failed | 通过 | interrupted_and_busy、confirmed_failure |
| REL-02-01 截断与损坏 | 反向 | 保留前批且不误报 | 截断保留前批回执并停止写入，损坏和缺文件均报错 | 通过 | damage |

### 写入与恢复读回

[日志用例](../../../crates/macaron-core/tests/journal.rs)逐次重开核对 Unknown 和 Published，独立检查发布次数、受保护版本与故障样本字节，全部符合预期。

### 限制与复验

只验证模块共存与领域接口。未接业务入口或真实宿主，仍缺真实后端断网重启、条件发布及两端状态复核。REL-02-02～05 本轮未执行，正式验收受阻。

## 6. 2026-12-24 F08 历史判定整合复验

### 版本与验证条件

REL-02-01，TEST-34。合并提交 `448cb02` 保留主线 `aef0cbf` 的 identity、lineage、依赖和锁文件。沿用[首轮](#3-2026-12-24-f08)的 macOS arm64 环境、独立计数与合成样本。

### 执行与复跑

在空临时 CODEX_HOME 按[公开接口复验](#公开接口复验)步骤运行并清理，全部退出 0。定向 4 通过，工作区 86 通过、0 失败、1 忽略（parent.rs），7 个目标各 0 项。格式和 Clippy 通过，仓库检查 12 通过。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| REL-02-01 发布失联 | 正反 | 查证才复用 | Backup 和 Sync 各发布一次，匹配各复用两次，未知及身份不符暂停，新版本未变 | 通过 | lost_response |
| REL-02-01 中断和失败 | 反向 | 禁止重放 | 重入被拒，重开仍见 Intent 或 Failed | 通过 | interrupted_and_busy、confirmed_failure |
| REL-02-01 截断与损坏 | 反向 | 不误报成功 | 截断保留前批回执并停止追加，损坏和缺文件均报错 | 通过 | damage |

### 写入与恢复读回

[公开接口测试](../../../crates/macaron-core/tests/journal.rs)逐次重开核对 Unknown 和 Published，独立检查发布次数、受保护版本与故障样本字节，均符合预期。

### 限制与复验

领域验证通过。缺正式入口、真实后端断网重启和两端状态复核，未验证实际宿主与历史判定联调。REL-02-02～05 本轮未执行，正式验收受阻。

## 7. 2026-12-24 F08 媒体恢复整合复验

### 版本与验证条件

REL-02-01，TEST-34。合并提交 `56b152b` 保留主线 `9b3035d` 的 identity、lineage、media_restore、依赖和锁文件。沿用[首轮](#3-2026-12-24-f08)的 macOS arm64 环境、独立计数与合成样本。

### 执行与复跑

在空临时 CODEX_HOME 按[公开接口复验](#公开接口复验)步骤运行并清理，全部退出 0。定向 4 通过，工作区 90 通过、0 失败、1 忽略（parent.rs），7 个目标各 0 项。格式和 Clippy 通过，仓库检查 12 通过。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| REL-02-01 发布失联 | 正反 | 查证才复用 | Backup 和 Sync 各发布一次，匹配各复用两次，未知及身份不符暂停，新版本未变 | 通过 | lost_response |
| REL-02-01 中断和失败 | 反向 | 禁止重放 | 重入被拒，重开仍见 Intent 或 Failed | 通过 | interrupted_and_busy、confirmed_failure |
| REL-02-01 截断与损坏 | 反向 | 不误报成功 | 截断保留前批回执并停止追加，损坏和缺文件均报错 | 通过 | damage |

### 写入与恢复读回

[公开接口测试](../../../crates/macaron-core/tests/journal.rs)逐次重开核对 Unknown 和 Published，独立检查发布次数、受保护版本与故障样本字节，均符合预期。

### 限制与复验

领域验证通过。缺正式入口、真实后端断网重启和两端状态复核，未验证实际宿主与媒体恢复联调。REL-02-02～05 本轮未执行，正式验收受阻。

## 8. 2026-12-25 LA08 macOS

[REL-02-01](../ACCEPTANCE-MATRIX.md#rel-02-01)，本机单项目明文 Local，默认遮盖。首发后截去 J1 最后一条 129 字节 Published 记录，仅保留 Intent。移走首发新增对象与引用再发起备份，退出 1，无新确认，目标保持 setup 初态。恢复原对象及引用后再次运行，按日志身份匹配快照，补回记录，日志逐字节等于原件，changed=false，快照 ID 相同，目标无新增或改写。 预期与实测一致，本层通过。模拟回执缺失，未验证整机断电及跨端恢复，Linux 待同提交复验，正式验收受阻。

[同轮构建、输入、命令、实机与合成样本、测试数和独立读回摘要](BKP-01-VERIFICATION.md#15-2026-12-25-la08-macos)，各场景共用同一组进程，不重复计数。

## 9. 2026-12-25 LA08 原确认复验

REL-02-01 沿用[前轮](#8-2026-12-25-la08-macos)条件、命令和预期，macOS 两种来源全部断言复验通过。原确认重发取回相同清单，错误确认及内容变化后重放均退出 1，目标不变。Linux 待同提交验证，正式验收受阻。

964727d 自审发现仅普通命令能在丢回执后取回复用结果。以已绑定采集内容、目标和目录代次的确认 ID 标识批次。截掉末条发布记录、验证缺失引用拒绝并还原目标后，直接以原 --confirm 重试。实测 changed=false、清单相同、日志恢复原字节。错误 token 被拒，随后普通调用仍返回同一快照。目标逐文件不变。

本轮归档前 Git 树 e7ca23723a4522b1241620fa8c1a6cea63bc3da2。相对 866f407 新增非空生产 665 行、测试 391 行（含共用校验迁移），较预算多 220、56 行。沿用[运行环境及步骤](BKP-01-VERIFICATION.md#15-2026-12-25-la08-macos)。pnpm check:rust、pnpm build:rust、pnpm run test:rust 通过，主测试 175 通过、0 失败、5 忽略，6 个零测试目标，合成读回子进程另 1 通过。官方 bind_local 及其读回子进程各 1 通过。独立重开每版 2 条，顺序和摘要符合预期。

| 来源 | 顺序 | 快照 ID | 清单 SHA-256 |
|---|---|---|---|
| 官方 | 1、3 | c83b420b-7ce2-4eaf-bd13-e73889336e0d | c67206059e69891d90d3476fe39fafbfb6fcb0ffdd5ba9159e9defdfa26762cb |
| 官方 | 2 | 2699222e-5409-4df0-9e36-12a4c3595266 | 92663e3769e286843afd6de9493e548a6acc69554cd7d47e612190e1537bebdc |
| 合成 | 1、3 | 2a972083-82c2-43ed-be3f-e7db7f8dd6e4 | 5e6bcfea54dc3c290463e90c0492a1250dafaca7fce71c6f1cfebe679e528e63 |
| 合成 | 2 | 0172ff00-1ad2-4669-88d6-1ad12e592721 | 85d6bfb610c927e039144f5dd732626b85b6714c65f09fb5d5d42d866fabd1ea |

## 10. 2026-12-25 LA08 失败重试

REL-02-01 沿用[前轮](#9-2026-12-25-la08-原确认复验)样本和断言，macOS 两种来源复验通过。第二版在明确失败后重新确认发布。Linux 同提交待复验，正式验收受阻。

ccc4b15 复审发现明确失败时确认 ID 不变，日志拒绝再次发布。将确认与核实后的日志链摘要绑定。第二版发布前通过 Journal::run 注入未写目标的 Failed，实测旧确认退出 1，目标逐文件不变，新预览 ID 改变，重新确认退出 0。未知批次无引用仍停止，有匹配引用仍可重发原确认取回结果。未模拟掉电或文件系统只读切换。

归档前 Git 树 d7fa2e7c180ff79055b6d6d5074128cb169faed5。相对 866f407 非空生产 676 行、测试 422 行，含共用校验迁移，比原预算多 231、87 行。沿用[环境与命令](BKP-01-VERIFICATION.md#15-2026-12-25-la08-macos)。pnpm check:rust、pnpm build:rust、pnpm run test:rust 通过，主测试 175 通过、0 失败、5 忽略、6 个零测试目标。合成读回子进程另 1 通过。官方 bind_local 和独立读回各 1 通过，均按第一版、第二版、第一版核对引用及每版 2 条记录。

| 来源 | 顺序 | 快照 ID | 清单 SHA-256 |
|---|---|---|---|
| 官方 | 1、3 | ab640e49-7a32-40d3-8ccc-bb36070bce72 | 77b92cdbe51c375bb1c65d1940c16164fe985e4b21ecf1290c3ac9b4e93a2364 |
| 官方 | 2 | de95e645-cf2b-42f9-ab8c-fa568fb7b8cc | 8eaa6a286bd58711ce3211359ded06834e6abde5954247cfa2f8f48eaf0ca9fb |
| 合成 | 1、3 | 1de44337-111a-4ede-8e83-bb6213ea7e9c | ff731463a955162727bdce7a8e722d0581dd74ae61b7c78e5215b4361aab04be |
| 合成 | 2 | 312c971e-d3bb-4785-9a34-e3245d870dd7 | 53a5a6f1003c5a3174a78a49d6664d4daf7e5c346b088e7576bfab7059cc9007 |

## 11. 2026-12-25 LA08 Linux

[REL-02-01](../ACCEPTANCE-MATRIX.md#rel-02-01)，据 E 回传的 4f5bed2 脱敏实测记录。首发后截去日志末条 129 字节记录，再移走新增对象与引用。预期未决批次停止，实测退出 1，无确认，目标不推进。还原对象与引用，重发原确认退出 0，changed=false，清单和日志逐字节恢复一致。错误确认及来源变化后的旧确认均被拒。第二版写目标前注入持久化 Failed，原确认退出 1、目标不变，新预览 ID 改变，新确认成功发布。 与[macOS 同版用例](#10-2026-12-25-la08-失败重试)核对，指定断言在各自来源条件下通过。Linux 官方宿主未验证，正式验收受阻。

[Linux 同轮环境、样本、命令、测试数、权限与锁、独立读回摘要](BKP-01-VERIFICATION.md#18-2026-12-25-la08-linux)。各场景共用同组测试，计数不累加。

## 12. 2026-12-25 LA08 列表整合

REL-02-01，macOS arm64 官方隔离宿主与合成 stdio 两组样本复跑[上轮写链断言](#10-2026-12-25-la08-失败重试)。丢回执且缺引用时停止，恢复引用重发原确认复用清单，日志恢复。明确失败后旧确认失效，新确认发布成功。 预期与实测一致，本层通过。Linux 旧轮次不覆盖此次整合，待同版复验，正式验收受阻。

[同轮构建、样本、命令、测试数与离线列表读回](BKP-01-VERIFICATION.md#19-2026-12-25-la08-列表整合)。

## 13. 2026-12-25 LA08 首发暂存

REL-02-01，macOS 官方隔离项目与合成 stdio 沿用[列表整合轮次](#12-2026-12-25-la08-列表整合)输入与断言。首发暂存重试通过，缺引用的未决批次仍停止。恢复引用后凭原确认取回原清单，日志一致。 本层预期与实测一致，Linux 新版待复验，正式验收受阻。

[PR #46 意见 5052576448](https://github.com/thundax-lyp/macaron/pull/46#discussion_r5052576448)指出设备引用缺失时，非空目标在日志核实前被拒。修复后以[实机及合成测试](../../../crates/macaron-cli/tests/projects/publication.rs)首次成功写入的标记和一段正文，在隔离目标重建 CAS 前的残留状态。无日志时拒绝。注入明确 Failed 后，分别放入封闭标记或外来命名对象，均退出 1、无确认、文件不变。移除故障对象，旧确认仍退出 1，新预览确认后首发成功。此处为重建暂存状态，另有 Core retry_first_publication 注入 Storage::Denied 通过，未模拟真实断电。

[环境及命令](BKP-01-VERIFICATION.md#19-2026-12-25-la08-列表整合)不变，归档前代码所在 Git 树 cd7fb954b238170b8dd4d328c49359d21b663f1c。相对 7caed97 生产 704、测试 505 个非空新增行（含迁移），较预算多 259、170 行。pnpm check:rust、pnpm build:rust、pnpm run test:rust 通过，主测试 186 通过、0 失败、5 忽略、6 个零测试目标，另有合成读回 1 通过。官方 bind_local 和读回子进程各 1 通过。两来源分别离线列出两个快照、每版一条遮盖会话，时间与按引用打开一致。旧、新、旧每次读回 2 条记录。

| macOS 来源 | 顺序 | 快照 ID | 清单 SHA-256 |
|---|---|---|---|
| 官方 | 1、3 | 25947a19-4d0d-43ab-b4bb-ab53322aa06e | 447c45f957672ba7eba0203ec2852c7d324bff068c207d7e845186873cdffa88 |
| 官方 | 2 | 00835ec9-a7f9-484b-ba1e-44d538ee42bb | cf58bcc9e2f4e73a9677994da1032eb5c3941fc99179a6f28e305cfecf15af80 |
| 合成 | 1、3 | 1bbebdfc-c1b6-4d60-bc29-990649966e35 | e1871a34cf6ad90cf19f525b0b4d392c8ade1754b199c85dd6703635bdd43ac0 |
| 合成 | 2 | 89606032-b6e6-40e4-b7e6-f42a71b2fe5a | dede63488b64fdc7b924ff4c9d09f3336a4b9a9b6473549bc6d4ff44be368149 |

## 14. 2026-12-25 LA08 Linux 列表整合

REL-02-01，E 回传 eced720 实测。丢回执缺引用时停止，恢复引用后复用清单并修复日志。未封闭暂存可重试，测试中的不完整 CLOSED 被拒绝。本轮未测宿主离线或完整 CLOSED 后 CAS 拒绝。 本轮指定断言通过，Linux 官方宿主未验证，不能覆盖后续返修，正式验收受阻。

[历史轮次环境、命令、样本、计数和读回摘要](BKP-01-VERIFICATION.md#21-2026-12-25-la08-linux-列表整合)。

## 15. 2026-12-25 LA08 离线核实

REL-02-01，macOS 官方隔离宿主和合成 stdio，沿用[首发暂存轮次](#13-2026-12-25-la08-首发暂存)用例并补测独审问题。来源不可启动或分页失败时先核实批次，原确认取回相同引用。完整 CLOSED 后明确失败可重新确认，未决或已发布引用丢失仍拒绝。 本层预期与实测一致。Linux 新版待验，正式验收受阻。

### 被测版本与复现

代码提交 e17da5369fa85f37bc1148670c98efee990d194e，Git 树 07d8bccaac59714059493a08728c0430c966ef35，crates 树 4f3da5b9cf9065c11ccbd1c00b7cb48b75764480，合成脚本 Git blob 775e024fe10978aa16875ec6a63d4db2a3b72e07。以远端可达的代码提交复核，证据单独提交。对照 eced720 旧实现仅加入新断言，在 crates/ 运行 cargo test -p macaron-cli --test projects synthetic_local -- --nocapture 两次分别复现 offline receipt 返回 1 和 retry after CLOSED 缺少确认。

- P1。按[共同测试](../../../crates/macaron-cli/tests/projects/publication.rs)截去末条 129 字节 Published 日志。分别清空 PATH 和提供缺少游标的 project/list 来源。原确认均退出 0，未触发分页，快照 ID、清单、日志与目标字节匹配，changed=false。再次截帧后普通调用先修复日志，再因无法采集退出 1，分页故障组另核对请求标记。未核实批次无对应引用时停止。没有从归档推导当前线程授权。
- P2。运行 cargo test -p macaron-core --test backup denied_after_first_seal -- --nocapture，1 通过。[Core 注入](../../../crates/macaron-core/tests/backup.rs)在 CLOSED 已持久化时令 CAS 返回 Denied，核对目录摘要、快照 ID、设备引用缺失，普通无日志写入仍被拒。CLI 另用真实暂存文件重建该边界，分别对照 Published 丢引用、未决、明确 Failed。前两者拒绝。Failed 组损坏分段拒绝，恢复后旧确认仍拒绝，新确认成功，保留全部原暂存字节及封闭标记。新槽位按上次明确失败快照标识派生。未模拟整机断电。

### macOS 读回

沿用[实机环境及步骤](BKP-01-VERIFICATION.md#15-2026-12-25-la08-macos)。pnpm check:rust、pnpm build:rust、pnpm run test:rust 通过，主测试 187 通过、0 失败、5 忽略、6 个零测试目标，另有合成读回 1 通过。定向 synthetic_local 和官方 bind_local 各 1 通过，各自新进程读回 1 通过。各组列出两版，每版 1 条遮盖会话，按旧、新、旧每次读回 2 条记录。相对 7caed97 非空生产 841 行、测试 645 行，含共用校验迁移，较原预算多 396、310 行。

| 来源 | 顺序 | 快照 ID | 清单 SHA-256 |
|---|---|---|---|
| 官方 | 1、3 | 3c1f344b-11f8-48b6-b861-6de84d48cfd5 | a165492638f4b420790fc0957e1a89ee67d2a239a74b8576f80884953ac1331b |
| 官方 | 2 | ab1bb762-0a04-4082-b645-c8695d1bd15a | 01c2653bab9f849866a6a7ece6a99e42e9c003adc0ea3b1db11cb4cc5b6533f3 |
| 合成定向 | 1、3 | 7874220e-0dd2-47dd-8ef8-4b84c3cd09d7 | 8a515bf6f6057cf75c39331ec3cff17ed5478c4be53d44656e5d25e21cb24e0e |
| 合成定向 | 2 | fe25123e-99a4-42a2-966d-702a1f5d42a5 | 4f2ae80b9f2878f573639e95d3fd37c7f1f056cdfdd54275fd8de0801fbfc6ba |
| 合成工作区 | 1、3 | c7f6c808-d12e-406c-8727-b6b8a7a58d6c | cd91faf5d66fdf0aaedf1bb2edad9b7862f855fba1857c75e6883c39535b975d |
| 合成工作区 | 2 | 40a5840c-4086-4744-b84a-b2a8a8b36669 | 5cc760536d3d48661fc08fbe24faf50c66b1f6f33252a7c762339a431d245799 |

## 16. 2026-12-25 LA08 连续取回

REL-02-01，macOS 两种来源复跑[上轮断言](#15-2026-12-25-la08-离线核实)。连续离线取回及普通调用先修复后再取回通过，错误确认被拒。 本层通过，Linux 新版待验，正式验收受阻。

自审指出已补记 Published 的批次不能再次离线取回。在 a11153d 只加连续调用断言，定向 synthetic_local 复现第二次 offline receipt 退出 1。修复后以 120d88bd1acf4dd556c9c99aab14848b3d5235e4 复跑上轮命令，Git 树 fbc3087332b3a337e20c0c54293ecca19a826f42，crates 树 003aa5de1ccdaed13fbc49c8ced9215fac1c22d7。相对 7caed97 非空生产 853 行、测试 654 行，含校验迁移，较预算多 408、319 行。

在空 PATH 和 project/list 缺游标两种条件下各截掉末帧，原确认连续调用两次，第一次未发起分页，第二次不重置日志。再独立截帧，普通命令补记后因来源故障退出 1，再携原确认取回。各次取回退出 0，原 ID、清单、日志一致，changed=false，目标逐字节不变。错误确认退出 1；恢复来源并改变内容后，旧确认仍无法发布。CLOSED 后明确拒绝的 Core 注入、完整暂存重试、未决拒绝及旧版读回均复验通过。

pnpm check:rust、pnpm build:rust、pnpm run test:rust 通过。主测试 187 通过，0 失败，5 忽略，6 个零测试目标，另计读回 1 通过。定向 synthetic_local、官方 bind_local 及各自读回子进程各 1 通过。两版各 2 条记录。

| 来源 | 顺序 | 快照 ID | 清单 SHA-256 |
|---|---|---|---|
| 官方 | 1、3 | 54371df5-1276-47c1-aeba-3f9bfec929ca | 8460e0557a4150117821a7d063be5041e4ede8a3a3079c916dfcfba6895693e1 |
| 官方 | 2 | f0babd12-840e-4cb0-9a3e-c9cb6eebcf2a | ea95b84a736ee3b82582a06ffc0cfe24ca8a08fac56d27bc9c03e15f6599d5b7 |
| 合成定向 | 1、3 | d8ef7ac5-c731-486a-8ab3-0a1b6f73254b | 1e948ead1fea6d0d84b37e2119558e517d11b61020a5f829e2dbaa18cba48719 |
| 合成定向 | 2 | 314c8107-4298-4cf4-b804-8b1bf8e9db4b | 6b57141032b6563c579751a9fde86137a76ef14013964ba88740971b3b281eca |
| 合成工作区 | 1、3 | 450e8c58-bd20-454e-956d-60b03e8f200c | 684e15a9ea5979081f831aaa2e39b6f13de7188028f322f5aa30f3f6fb9360bc |
| 合成工作区 | 2 | f286aec7-5abf-4180-a151-2db3e7fa1e2f | cc472ca0436d2721945beccec5a2dd983a2cbfdf22cb1452a588de3b287136fd |

### Linux c1d4bc2 历史补验

REL-02-01，E 核对 c1d4bc2223146b917dc34c564b961c4355727052 解包树一致，合成 stdio 与真实 CLI、Core、Local 通过上轮断言。未测新增回执用途及官方宿主。权限、锁、封闭后拒绝、缺引用、外来对象、连续取回及重开通过。pnpm check:repo 2107 链接通过，pnpm run test:rust 170 通过、0 失败、3 忽略、8 组零测试，另有读回 1 通过。crates/ 下 cargo test -p macaron-core --test backup denied_after_first_seal -- --nocapture 和 cargo test -p macaron-cli --test projects synthetic_local -- --nocapture 各 1 通过，独立读回 1 通过。列表两版各一个会话，均遮盖，各 2 条记录，first → second → first，旧版摘要一致。清单 SHA-256 依次为 ab3a4ba07189ddf5dabaf4f00b817f004ddd4fcb1c229477669fdc4e072ba574、554d4e66397028ce7cf01c33a20834de5a9a713fa82a5c6fe935943ea500227a。

## 17. 2026-12-25 LA08 回执用途

REL-02-01，macOS 两种来源复跑[上轮断言](#16-2026-12-25-la08-连续取回)。原确认首次修复、连续取回及普通调用补记后再取回均保留用途限制，错误确认拒绝，目标不变。 本层通过，Linux 新版待验，正式验收受阻。

独审第 2 轮 P2 在 c1d4bc2 加断言后复现，synthetic_local 首次取回 queryOnly 为 null，预期 1。新增混合样本第一次运行遗漏还原阶段，部分完成用例实际退出 0，恢复阶段 2 后复跑通过。代码提交 56d4c6af0237b71dc718eacf697c78e2d02c5ad0，Git 树 7fe43f6cb10eb594ed1688d9b692319d9e023d0d，crates 树 e57e45128143db4e9f0334f4707f3dde798c702a。相对 7caed97 非空生产 863 行、测试 701 行，较预算多 418、366 行。

沿用上轮环境、隔离输入与命令。空 PATH 和分页失败分别截帧，JSON 及无 --json 终端独立修复，连续重试与普通调用先补记后取回均退出 0，遮盖 1 个，仅供查询不可恢复，恢复资格待核验 0 个。合成阶段 4 另加普通会话，分别为 1 和 1。部分完成回执两种输出均退出 1 并说明跳过，日志复原，目标字节不变。未验证 Linux 新版及原生恢复。

pnpm check:rust、pnpm build:rust、pnpm run test:rust 通过。主测试 187 通过，0 失败，5 忽略，6 个零测试目标，另计读回 1 通过。定向 synthetic_local、官方 bind_local 及各自读回子进程各 1 通过。两版各 2 条记录。

| 来源 | 顺序 | 快照 ID | 清单 SHA-256 |
|---|---|---|---|
| 官方 | 1、3 | 035f778c-49cf-464a-9eb1-c92495169353 | 222d040bc8869071a839d60f53b01673e24adf61197a3f44e26617744a694a70 |
| 官方 | 2 | 48ca0ac9-6572-4202-84e7-788bfc4849ff | e30f99bcb31aabacb7319a1666fdbfe3ebdd1b1a7644312486635494a490b6ea |
| 合成定向 | 1、3 | dae6a7a7-ce01-4074-a014-84149025a7ed | 5814117237cfa9b81f5c5d3eae7f673969899c6e6f506d94b7b2796ad43ebe71 |
| 合成定向 | 2 | cc2c481e-33df-4221-ba74-1d0bc5064899 | 023f79089a9ece7464784011555e1084fb9c143d928f6f96f3c2d992de84b206 |
| 合成工作区 | 1、3 | d4a5da2f-dccc-439b-afc7-9e5849cedcdb | 20fb0217064b3930c1f1c68eedd40433c853dd2ee5ca4b9ba2813c6b7c30d2db |
| 合成工作区 | 2 | e9fb14b3-057f-4952-aaff-1d2ec355ae8d | a5b2b34fedcb45a36234f7f785cbc9fdc0e88b3070f0d7b46aaa0c1350ffe349 |

## 18. 2026-12-25 LA08 双平台复验

REL-02-01，6b22799，macOS 与 Linux 指定 CLI 子集通过。Linux 官方宿主、物理断网、跨设备迁移和原生续聊未验，正式验收受阻。

预期先核批次，未知停止。两端截去 Published 末帧 129 字节，无宿主和分页故障下首次修复未发起分页，连续取回及普通调用先补记后重试均复用 ID 和清单，changed=false，日志恢复原字节。缺引用退出 1，无新确认，目标不推进。配置锁、目标锁、比较材料权限 0644 及冲突配置均拒绝，目标与故障前一致。

Linux lost_response 连续取回两次仅写一次，保留较新 HEAD。failure_race_and_lost_ack 写入失败 CAS 0 次，竞争返回 Conflict，保留胜者。首发封闭后 CAS 拒绝一次，目录摘要匹配，重开 Missing，普通重试 Conflict，目标不变。正式入口另验明确失败重新确认。Journal 重入 Busy，未知不重复执行，one_winner 通过。

### 同版环境与命令

两端固定 6b227995ea4369a46e1f49ee1719bb4c89d85b86，Git 树 de15ea0f31b94e76c62f9a69245901d3f3b7958b，相对 56d4c6a 仅归档文档。使用临时 CODEX_HOME、隔离项目及存储。合成 stdio sample/0.180.0 通过真实 CLI、Core、Local，项目 p、线程 a/b，阶段 0 至 4 覆盖两版、部分、全部跳过和混合。两端 publication.mjs SHA-256 一致，为 c8905bcf6e0ff81a90244df22eb1323d60c7cc417de97dac7d260b33d813f8c3。

两端 pnpm check:repo（2120 链接和格式）、pnpm run test:rust、crates/ 下 cargo test -p macaron-cli --test projects synthetic_local -- --nocapture 均退出 0。定向父子各 1 通过，0 失败。

- macOS arm64 同提交重跑上轮官方隔离非空项目，Codex 0.180.0-alpha.5.1、回环模型，crates/ 下指定 LA03_CODEX 运行 cargo test -p macaron-cli --test projects bind_local -- --ignored --nocapture，父子各 1 通过。pnpm check:rust、pnpm build:rust 通过。全量主测试 187 通过、0 失败、5 忽略、6 个零测试目标，另有读回 1 通过。
- Linux 由 E 在 Ubuntu 24.04.5 x86_64、7.0.0-44-generic、Node 22.23.2、pnpm 12.15.0、Cargo/rustc 1.99.1、并行度 2 执行。source bin/dev-e.sh 后 gh api 读取 git/commits 和 tarball，解包重算树一致，归档 SHA-256 为 d26abf8aa8918bbda87480c2f784167cb86e68e36ca124212d3dbf84fde7e577。首次安装 ERR_PNPM_STORE_DIR_OPEN_OPERATION_LOCK，隔离 HOME、XDG 和 store 后 pnpm install --frozen-lockfile 成功。全量两轮每轮主测试 170 通过、0 失败、3 忽略（owned_service、official_projects、publication::reopen），另计读回 1 通过。8 个零测试目标为 App Server lib 和 local、CLI lib、main 和 setup、三个 Doc-tests。crates/ 下 cargo test -p macaron-core --test backup denied_after_first_seal -- --nocapture 通过 1，过滤 21。CLI 定向四轮通过，父子各过滤 2，仅归档末轮。临时环境已清理。

### 独立读回

Linux 见[同轮两版摘要](BKP-01-VERIFICATION.md#25-2026-12-25-la08-双平台复验)。macOS 各组按旧、新、旧重开，每次 2 条记录，旧版复读一致。

| 来源 | 顺序 | 快照 ID | 清单 SHA-256 |
|---|---|---|---|
| 官方 | 1、3 | 4689f763-222f-41f4-af80-e4778d6bb5f0 | b03f49027cfad848dbd55b82213f382bbf91f5a430eeef0f8a70ca39f15f031d |
| 官方 | 2 | a779b327-a092-49f0-ba55-343e4fa302c0 | e4393cecc4a1d60466895f14f785b4de61c548bb32a39f507fc98c8c60fbddda |
| 合成定向 | 1、3 | c149e987-5402-4164-88f4-e86d32427cee | 25e8ca2b48b069ac5a76cd683d332d17a1a4e9787df86714ea6b7b34c549b40c |
| 合成定向 | 2 | 103e80b3-d949-47da-8602-e1eb49bd194c | 707cef470437bf2e2805ea9d1164c1fdc846bc66a78d09f89d392548bcb31a0b |
| 合成工作区 | 1、3 | 5959afb2-910e-47de-b654-3fcb9b44d0cb | a6eb691d3011068eb0e0e73b5a74135341b0b17a9de49cf5bcd923b45ff97e8f |
| 合成工作区 | 2 | f9cb42c0-3dd1-4691-9413-d65596647e6f | 03e387e88c7128afe71d7f6c51a76509fca12cbdbdfe84255dee81bf35235f8a |

## LV01 macOS 2026-12-25

REL-02-01 第二次提交丢弃响应，重连先查 Batch 得新版，未知批次拒绝，断源重查一致。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。
