# REL-02 中断后的最终结果验收证据

[需求](../../10-requirements/REQUIREMENTS.md#rel-可靠性与兼容性) · [验收分册](../READINESS-RELIABILITY.md#rel-02) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

[首次同步开发验证](SYN-01-VERIFICATION.md#first-local) 补充 REL-02-01 首次同步发布丢回执及[未决批次阻断接收](SYN-01-VERIFICATION.md#receive-retry)，仅 macOS Local。 见[同版原文与独立接收对照](SYN-01-VERIFICATION.md#same-version)。

[第 23 轮单项目查询限制](#23-2026-12-27-单项目查询限制) 核对根路径遮盖后的逐项回执。[第 22 轮 Local 多项目补回执](#22-2026-12-27-local-多项目补回执) 验证历史逐项结果和缺口数。[第 21 轮整合复验](#21-2026-12-27-多项目与远端恢复整合) 覆盖加密 Default、远端范围拒绝、日志与撤权。[第 20 轮加密远端补证](#20-2026-12-27-加密远端完成记录补证) 复核缺记录与错代停写、第三客户端拒绝恢复和独立目录前缀读回。[第 19 轮 Mac CLI](#19-2026-12-27-三种存储批次复验) 验证三后端明密文、项目恢复与撤权，正式三端验收受阻。此前见 [LV01 本轮实测](#lv01-macos-2026-12-25)，双平台验收受阻。

| 场景编号 | 适用条件 | 本层验证 | 正式验收 | 判定依据 | 剩余缺口与下一步 |
|---|---|---|---|---|---|
| <a id="sample-rel-02-01"></a>REL-02-01 | macOS arm64 正式配置 Local CLI | 通过 | 受阻 | [6b22799 双平台复验](#18-2026-12-25-la08-双平台复验)、[回执用途](#17-2026-12-25-la08-回执用途)、[连续取回](#16-2026-12-25-la08-连续取回)、[离线核实](#15-2026-12-25-la08-离线核实)、[首发暂存](#13-2026-12-25-la08-首发暂存)、[列表整合](#12-2026-12-25-la08-列表整合)、[失败重试](#10-2026-12-25-la08-失败重试)、[原确认复验](#9-2026-12-25-la08-原确认复验)、[LA08](#8-2026-12-25-la08-macos) 丢回执先核批次，本层通过 | 模拟回执缺失，未验证整机断电及跨端恢复 |
| REL-02-01 | Linux x86_64 合成 stdio、真实 Local CLI | 通过 | 受阻 | [6b22799 双平台复验](#18-2026-12-25-la08-双平台复验)、[c1d4bc2 历史补验](#linux-c1d4bc2-历史补验)、[eced720](#14-2026-12-25-la08-linux-列表整合)、[4f5bed2](#11-2026-12-25-la08-linux) 丢回执、未决停止与明确失败重试，本层通过 | 官方宿主未验。模拟回执缺失，未验证整机断电及跨端恢复 |
| REL-02-01 | 本机日志与合成发布端 | 通过 | 受阻 | [F08 主线复验](#7-2026-12-24-f08-媒体恢复整合复验) | 接入业务入口和真实发布端，断网并重启核对批次、发布次数和新版本 |
| <a id="sample-rel-02-02"></a>REL-02-02 | 隔离测试设施 | 通过 | 受阻 | [F02 实测](#逐项实测) | 接入实际恢复，重启核对原生发现、跳过已验证项、复验暂存并补缺，确认无重复创建 |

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
| 被测交付物 | d0cfec6，按路径加载 [journal.rs](../../../crates/macaron-core/src/journal/mod.rs)，尚未注册公开模块 |
| 环境 | macOS arm64，Rust 1.99.1，pnpm 12.15.0，本机临时文件 |
| 原生接入 | 未调用宿主或 RPC |
| 隔离与样本 | 临时 CODEX_HOME，独立临时目录，Backup、Sync 各一个合成批次，内存模拟发布端 |
| 独立对照 | 发布回调外计数器，旧版本全 01、新版本全 02，失败前后重读文件逐字节比对 |

### 执行与复跑

1. 仓库根目录设置空临时 CODEX_HOME，进入 crates，运行 `cargo test --locked -p macaron-core --test journal`。加强新版保护和中断断言后连续两次各 4 通过、0 失败。此前初跑 4 通过。
2. 同目录运行 `cargo clippy --locked -p macaron-core --test journal -- -D warnings`，回根目录运行 `pnpm check:repo`，均退出 0，仓库测试 12 通过、0 失败。
3. [测试](../../../crates/macaron-core/tests/integration/journal.rs)每次新建日志，用例结束自动删除样本目录，Shell 退出时删除临时 CODEX_HOME。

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

[公开接口测试](../../../crates/macaron-core/tests/integration/journal.rs)重新打开日志核对 Unknown 与 Published，独立计数发布调用。失败后日志字节及受保护版本均与预期一致。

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

[日志用例](../../../crates/macaron-core/tests/integration/journal.rs)逐次重开核对 Unknown 和 Published，独立检查发布次数、受保护版本与故障样本字节，全部符合预期。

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

[公开接口测试](../../../crates/macaron-core/tests/integration/journal.rs)逐次重开核对 Unknown 和 Published，独立检查发布次数、受保护版本与故障样本字节，均符合预期。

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

[公开接口测试](../../../crates/macaron-core/tests/integration/journal.rs)逐次重开核对 Unknown 和 Published，独立检查发布次数、受保护版本与故障样本字节，均符合预期。

### 限制与复验

领域验证通过。缺正式入口、真实后端断网重启和两端状态复核，未验证实际宿主与媒体恢复联调。REL-02-02～05 本轮未执行，正式验收受阻。

## 8. 2026-12-25 LA08 macOS

[REL-02-01](../READINESS-RELIABILITY.md#old-rel-02-01)，本机单项目明文 Local，默认遮盖。首发后截去 J1 最后一条 129 字节 Published 记录，仅保留 Intent。移走首发新增对象与引用再发起备份，退出 1，无新确认，目标保持 setup 初态。恢复原对象及引用后再次运行，按日志身份匹配快照，补回记录，日志逐字节等于原件，changed=false，快照 ID 相同，目标无新增或改写。 预期与实测一致，本层通过。模拟回执缺失，未验证整机断电及跨端恢复，Linux 待同提交复验，正式验收受阻。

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

[REL-02-01](../READINESS-RELIABILITY.md#old-rel-02-01)，据 E 回传的 4f5bed2 脱敏实测记录。首发后截去日志末条 129 字节记录，再移走新增对象与引用。预期未决批次停止，实测退出 1，无确认，目标不推进。还原对象与引用，重发原确认退出 0，changed=false，清单和日志逐字节恢复一致。错误确认及来源变化后的旧确认均被拒。第二版写目标前注入持久化 Failed，原确认退出 1、目标不变，新预览 ID 改变，新确认成功发布。 与[macOS 同版用例](#10-2026-12-25-la08-失败重试)核对，指定断言在各自来源条件下通过。Linux 官方宿主未验证，正式验收受阻。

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

## 19. 2026-12-27 三种存储批次复验

### 版本与验证条件

- 基线 e534e05e80c9047228d7a9e30a30480b7557cb7a，被测代码 93e6d2d2e9b6ffd37c1c400d0d16f42d11b21e0f 相对基线的 `git diff --binary origin/main -- crates` SHA-256 为 e551f364d23af1b8ac0b7500c9a3fbeb56833c2cba497cfe245a21e747dd6ffe。生产新增 261 行，测试新增 424 行，分别比预估少 889、526 行。复用 Local v1 保护、发布日志与 M1 目标关联流程。复核边界包括远端初始化、条件改密、两类完成记录读取、项目来源、旧确认和 CLI。
- macOS 26.5.1 arm64，Rust 1.99.1、Node 24.19.0、pnpm 12.15.0、Chrome 159.0.8154.113。正式 CLI 与替换系统凭证交接的 CLI 测试入口，Codex 0.180.0 经 stdio RPC。合成问答使用本机回环服务。各设备独立临时 HOME、CODEX_HOME 和项目根，Git 可信私有 bare 库及回环 HTTP，RustFS 1.0.7 独立回环端口和临时桶，二进制 SHA-256 为 05646b53bc37cc8d0c418158859cfd42a12cfbc2f2bf0588edc1612c506094ef。无真实云账号。
- 沿用 [RST-03 来源推进](RST-03-VERIFICATION.md#3-2026-12-26-来源推进复验)、[Git 迟到发布](CFG-01-VERIFICATION.md#git-迟到发布复验-2026-12-27)、[S3 批次](CFG-01-VERIFICATION.md#s3-探测与正式批次复验-2026-12-27)、[同版表示](SEC-03-VERIFICATION.md#3-2026-12-27-同版及断源补证)的边界。此次重跑受影响的 Mac 用例，不外推跨端结论。

### 执行与复跑

在根目录运行，MACARON_RUSTFS 指向上列已核对的本机程序。各专项独立执行。各端业务预期相同，Chromium 仅 Mac。

```sh
export CODEX_HOME="$(mktemp -d)"
export LA03_CODEX=/Volumes/storage/utm-data/setup/macaron-ci/bin/codex
export PATH="$(dirname "$LA03_CODEX"):$PATH"
export MACARON_HEADLESS_SHELL="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
export LA12_CLI="$PWD/crates/target/debug/macaron"
pnpm check:repo
pnpm run ci
cd crates
cargo test -p macaron-core --lib s3::tests -- --ignored
cargo test -p macaron-cli --test projects -- --ignored sealed_batches git_restore s3_restore retry_pinned_version_after_publication encrypted_project_plan encrypted_restart representation_orders representation_sealed root_mapping project_plan restart --test-threads=5
cargo test -p macaron-cli --test credential_handoff -- --ignored --test-threads=1
cargo test -p macaron-cli --test storage_config -- --include-ignored
cargo test -p macaron-cli --test projects -- --ignored two_versions representation_title representation_inherited_mask media_locked media_project --test-threads=2
```

pnpm check:repo 和 pnpm run ci 均退出 0。Rust 262 通过（含 publication::reopen 子进程 1），39 忽略，0 失败。零测试为 macaron-app-server lib、macaron main 和三个 crate 的 doc-tests。TS 三包分别 6、9、17 通过。下列专项单独统计，未列出的忽略项不作通过结论。

[适配器](../../../crates/macaron-core/src/storage/s3_tests.rs) 2 通过，项目首组 14 通过、20 过滤，Chromium 3 通过、7 过滤，仓库配置 25 通过（含 24 项常规用例），项目次组 5 通过、29 过滤。均退出 0，不与常规测试重复累计。配置测试修复只改 setup 测试目录，原项目专项和适配器结果仍适用。

### 场景及独立读回

| 场景与入口 | 预期与实测 | 判定 |
|---|---|---|
| REL-02-01、REL-02-05，TEST-07、TEST-34，[Local](../../../crates/macaron-cli/tests/projects/publication.rs) | 目录已发布但缺日志尾帧时，完成记录代次 1 改为 2 后重试退出 1，状态 unknown，仓库与未决日志不变。移除损坏的合成记录模拟完成前中断，原确认查证退出 0，batchItems 返回原线程，补回后全仓字节及日志与完整样本一致。再次丢回执仍复用原快照 | 本层通过 |
| REL-02-01、REL-02-05，[Git](../../../crates/macaron-cli/tests/projects/git.rs)、[RustFS](../../../crates/macaron-cli/tests/projects/s3.rs) 明文 | Git 准备中断可重新预览，可能在途时无新确认，迟到提交后日志只增一帧 129 字节。Git 竞争用独立适配器拒绝旧提交。RustFS 拒绝竞争写入 412，胜者 200 响应被丢弃仍可查证。HEAD 写入共 3 次，含初始化。独立解析目录和完成记录共两版，设备引用从 1 到 2。两端第二版后重放首个确认均取回首版，物理分支或 HEAD 不变 | 本层通过 |
| REL-02-01～03、REL-02-05，TEST-07、TEST-11、TEST-34，[远端加密双样本](../../../crates/macaron-cli/tests/projects/s3.rs) | 每后端发布端 A 保存一个线程，去掉末帧 129 字节后用恢复密钥核对原 ID，补齐日志逐字节相同。B 按 ID 恢复，移除交接回执后重新确认，目标 ID 不变。独立 RPC 核对关联 1、所有者 1。续写 1 轮后再次确认退出 1，frozen 为真，prepared 为假，轮次不变，活动与归档合计 1 个目标。C 按设备预览相同快照和线程，目标 0 个。补原文后再请求两种表示及旧确认，均 changed=false，物理版本不移动 | 本层通过 |
| REL-02-02～03，[项目及单项](../../../crates/macaron-cli/tests/restore/restart.rs) | Local 明密文项目、多根、原版本重试及来源推进复验通过。已交接项复用原目标，受阻项单列，已续写目标不重复注入 | 本层通过 |
| REL-01-01～02，TEST-15、TEST-35 | 三后端无变化不再次发布。denied_only_keeps_previous_snapshot、missing_or_truncated_segment_with_intact_index 与损坏完成记录反例通过。读取失败保留原快照，不推断删除 | 本层通过 |
| REL-03-01，TEST-38 | legacy_list_and_unchanged_retry、legacy_replay_keeps_project_access、legacy_is_read_only_and_never_replaced 和 unknown_nonempty_or_unsafe_target_is_not_empty 通过。旧记录可读，未知内容拒绝覆盖 | 本层通过，未做跨 Codex 版本验收 |
| CFG-03-03，TEST-02 | 两远端均拒绝明文加入加密库和错误改密。B 在旧版本等待，A 改密后 B 退出 1。旧密码无法新加入，C 用新密码加入并读取原快照。B 用最新密码更新本机锚点，原目标只创建一次。Local 自动解锁撤销由 encrypted_restart 复验。[Git HTTP](../../../crates/macaron-core/src/storage/git_tests.rs) 在公布引用后撤权，同一合成授权后续抓取和重新打开均 403，分支不变。S3 回环代理撤权后原确认退出 1，无新确认，独立直读 HEAD 不变 | 本层通过，撤权不控制已下载内容 |

### 失败与复验

1. 两个加密样本初次均误以为零轮目标必然出现在列表。改按唯一关联和 owner 读回，续写后再核对列表。第二次目标缺少合成模型配置，thread/resume 返回 -32600。第三次将已续写项预期成成功，实测退出 1。对照 M1 冻结规则后明确断言暂停、历史未变、关联唯一。两例随后通过，并在加入同版复用断言后的 14 项中复验。
2. 额外执行 storage_config 的独立仓库切换用例首次 1 失败。旧 ask 递归比较整个夹具，纳入正在运行的临时宿主目录，失败可能打印字节，已删除该次失败日志。未读取内部文件定位差异。[修改后](../../../crates/macaron-cli/tests/setup/switch.rs)只比较 Macaron 配置及隔离仓库路径、权限和内容，失败只显示计数。[真实宿主复跑](../../../crates/macaron-cli/tests/setup/host.rs)核对两库各自快照、独立日志、切回后首库不变，25 项全部通过。

本轮只作 macOS CLI 开发验证。各故障按上表分层取证，未逐一排列所有故障和保护模式。未验证正式三端 54 格、真实云账号、整机断电、双向同步、原生旧轮重建或远程收回离线副本。历史表示首次补齐仍按现有目录生成一代，复用时不再推进引用。未新增第二个 HEAD。

## 20. 2026-12-27 加密远端完成记录补证

### 版本和执行

REL-02-01、REL-02-05，TEST-07、TEST-34。被测提交 5aa1864e33975a3c1e6236b9128bd5410be971e8。相对首轮候选 941be7639b65cb120d826bac9de69dfbee3bf36c 只新增 509 行测试，生产代码及依赖未变。全分支累计生产新增 261 行，测试新增 933 行。沿用[第 19 轮](#19-2026-12-27-三种存储批次复验)的 Mac 环境和原有覆盖，专门复核加密远端异常时的未决保护及物理读回。三端预期一致，本轮仅 macOS 26.5.1 arm64、Codex 0.180.0、隔离 bare Git 和回环 RustFS 1.0.7。

根目录按第 19 轮设置环境和 MACARON_RUSTFS，运行 pnpm check:repo 和 pnpm run ci，均退出 0。Rust 262 通过、42 忽略、0 失败，零测试仍为 macaron-app-server lib、macaron main 及三个 doc-tests。TS 三包分别 6、9、17 通过。新增忽略项为下列两项宿主用例及其专用读回子进程，均另行执行。

```sh
cd crates
set -eo pipefail
export MACARON_REL02_READER="$(cargo test -p macaron-core --lib --no-run --message-format=json | node --input-type=module -e 'import fs from "node:fs";let files=fs.readFileSync(0,"utf8").trim().split("\n").map(JSON.parse).filter(x=>x.executable);if(files.length!==1)process.exit(1);process.stdout.write(files[0].executable)')"
test -x "$MACARON_REL02_READER"
cargo test -p macaron-cli --test projects remote_proofs -- --ignored --nocapture
```

初编译时 S3 测试入口缺少合成输入类型参数，补齐后两项通过。随后增加第一代物理文件读回、逐文件对照及仅改代次的反例，最终复跑 git_remote_proofs 和 s3_remote_proofs 均通过，0 失败、34 过滤，退出 0。每后端读回子进程执行 5 次，已计入父用例的断言，不重复累计。

### 独立读回和异常对照

[CLI 夹具](../../../crates/macaron-cli/tests/projects/proofs.rs)为每个后端新建隔离项目、发布端 A、第三客户端 C 和独立物理读回进程。A 的一个合成线程分两轮发布，两个不同快照依次记为 V1、V2。C 独立加入并绑定目标，在故障前取得 V2 恢复确认。各宿主只经官方 stdio RPC 操作。Git 直接从固定分支提交列树和读取 blob，S3 从 HEAD 经签名 GET 取索引和对象，逐项重算摘要。

[独立读回进程](../../../crates/macaron-core/src/wire_tests.rs)不调用发布、批次查证或恢复逻辑，只复用仓库头解锁与文件编解码。按设备及数据集计算引用地址，核对唯一设备引用、版本、目录摘要。逐代比对快照 ID、清单摘要、设备、数据集、项目及完成记录。读取各记录指向的目录对象，核对长度和摘要，并与当前目录截到该代的完整前缀比较。异常样本保留正确目录、设备引用和其他全部文件。错代样本仅把 V2 完成记录中的代次从 2 改为 3，在原地址重新认证加密，独立解密成功。

| 读回点 | Git 和 S3 实测 | 业务结果 |
|---|---|---|
| 初始化、首次和第二次发布 | Git 提交数和 S3 产品 HEAD PUT 数依次 1、2、3，含一次初始化。唯一设备引用从 1 到 2，完成记录由 1 条 V1 增至 2 条 V1、V2。两代目录前缀均匹配 | 两次业务发布 |
| 第二代已生效但本机末帧丢失 | 删除合成日志末尾 129 字节的 Published 帧，末帧为在途标记 5。移除 V2 完成记录后设备引用仍为 2，目录仍有 V1、V2，仅余 V1 完成记录 | 两端均暂停 |
| 同一未决批次，V2 记录错代 | 设备引用及目录仍为第 2 代，2 条记录分别为 V1 代次 1、V2 错代 3 | 两端均暂停 |
| 恢复 V2 正确记录 | 物理文件集合与故障前逐字节相同。引用 2，记录 2，分别匹配 V1、V2 及其目录前缀。原确认连续两次退出 0，均 verified、changed=false、返回 V2 | 第一次恰补 129 字节，第二次日志仍等于完整对照，无新增发布。C 再次取得 V2 的 prepare，目标仍为 0 |

每种异常分别执行 A 原确认、A 无确认预览、C 新恢复预览、C 故障前的恢复确认。A 两次均退出 1、unknown、无确认，未决日志逐字节不变。C 两次均退出 1、无确认，无恢复意图，RPC 读回活动和归档目标合计 0。每组操作前后对照物理引用、全部文件和写入计数，差异均为 0。

Git 夹具为缺失、错代、恢复分别创建一个后继提交，最终提交数 6，其中产品 3、故障夹具 3。S3 夹具直写隔离服务，产品经过计数代理，最终产品 HEAD PUT 仍为 3。独立核对每次夹具写入后的 HEAD 和完整文件集合，未把故障注入计作产品发布。只验证受控中断及重试，未模拟整机断电，不代替正式三端 54 格。

## 21. 2026-12-27 多项目与远端恢复整合

### 范围与版本

REL-02-01～03、REL-02-05，回归 REL-01-01～02、REL-03-01、CFG-03-03。将 #74 基线 05e2732b3e92005b5a2cdfdadfdebdec01957e85 整合到 74a666b9b16057f66f0c4b36e31121f6f3d11a29，被测提交 e84ef80e39abfa92c05efafc006de7aefd9a7a18。相对新基线生产新增 261 行，测试新增 1010 行，分别比估算少 889 行、多 60 行。第 20 轮后增加的 77 行测试覆盖加密 Default、远端范围拒绝和共用夹具。项目发现返回列表前复核远端，单项入口仍要求唯一匹配。Local 多项目及 Default 沿用 #74 的目录与首批日志，远端仍限单项目。

沿用[第 19 轮](#19-2026-12-27-三种存储批次复验)环境、隔离与命令，macOS arm64、Codex 0.180.0、Chrome、Git、RustFS 1.0.7。三个平台业务预期一致，本轮仅 Mac。根目录 pnpm check:repo 和 pnpm run ci 均退出 0。Rust 含子进程 263 通过、69 忽略、0 失败，macaron-app-server lib、macaron main 和三个 doc-tests 为零测试。TypeScript 启动器 6、App 9、Web 17 通过，无失败。

### 宿主与独立读回

在 crates 运行以下两组，另按[第 20 轮](#20-2026-12-27-加密远端完成记录补证)重新构建独立读回程序并运行 remote_proofs。各组存在交叉，不累加。

```sh
cargo test -p macaron-cli --test projects scope:: -- --ignored --test-threads=3
cargo test -p macaron-cli --test projects -- --ignored sealed_default_batch sealed_batches git_restore s3_restore retry_pinned_version_after_publication encrypted_project_plan encrypted_restart representation_orders representation_sealed root_mapping project_plan restart --test-threads=4
```

- scope 首跑及最终各 26 通过，最终 37 过滤。覆盖首批中断、结果未明、切换范围、移动、多根、同机 Default、归档和独立包。第二组 16 通过、47 过滤，含 Git/S3 明密文、来源推进、同版表示和加密项目恢复。两组最终均 0 失败。
- [加密 Local](../../../crates/macaron-cli/tests/restore/restart.rs) 的命名项目及 Default 各一条，发布两项。重放确认返回原 batchId、changed=false。另一客户端仅选 Default，错误恢复材料下活动和归档列表均空。正确解锁后来源 ID 一致、关联 verified。单独初跑 sealed_default_batch 失败 1 次，准备后 thread/list 实际 0，原断言预期 1。改用 thread/read 按返回 ID 直接核实原生项目，并重新确认，目标 ID 不变、reused=true、恢复意图文件不变。仓库文件与首次发布后逐字节相同。未据此断言未续写目标的列表可见性。
- [Git 和 S3 加密批次](../../../crates/macaron-cli/tests/projects/s3.rs) 均先尝试 Default 和命名项目加 Default，退出 1、无 results、物理 HEAD 不变。随后单项目改密竞争、旧密码拒绝、新客户端读取、补关联和续写冻结均通过。remote_proofs 2 通过、61 过滤，缺失及错代时两端停写，修复后只补一帧，引用代次及前缀核对同第 20 轮。
- 按第 19 轮命令另跑 s3::tests、credential_handoff、storage_config、五项媒体及版本专项，分别通过 2、3、25、5，过滤 30、7、0、58，均 0 失败。Git revoked_http_read 在 CI 复核服务拒绝对象读取，S3 恢复专项中撤权后原发布确认失败、无新确认、HEAD 不变。未验证撤回离线副本。未扩展远端多项目发布，未覆盖真实云、整机断电、跨版本实机和正式三端 54 格。Readiness 保留部分实现、验收受阻。

## 22. 2026-12-27 Local 多项目补回执

REL-02-01、REL-02-05，关联 REL-03-01。第 3 轮独审 P2，起点 cc27f376ab43f7e4057999393044e81780c0cb75，被测提交 8ed67b9ff57cc5d52a529fb02df5bf4a4a15736e。沿用[第 21 轮](#21-2026-12-27-多项目与远端恢复整合)的 macOS arm64 隔离环境、合成会话及 Codex 0.180.0 stdio RPC。三端预期一致，仅实测 Mac。相对上轮生产新增 31 行、测试 69 行（含内联 8 行），相对 #74 累计 292、1079 行，分别比估算少 858 行、多 129 行。

根目录 pnpm check:repo、pnpm run ci 均退出 0。Rust 含子进程 264 通过、0 失败、69 忽略，macaron-app-server lib、macaron main 和三个 doc-tests 零测试。TypeScript 启动器 6、App 9、Web 17 通过，0 失败。以下命令在 crates 执行，各组重叠。

```sh
cargo test -p macaron-cli --test projects -- --ignored mixed_scan_failures batch_representation_orders sealed_default_batch --test-threads=3
cargo test -p macaron-cli --test projects -- --ignored dynamic_and_fixed mixed_scan_failures batch_representation_orders sealed_default_batch --test-threads=3
cargo test -p macaron-cli --test projects -- --ignored scope:: sealed_default_batch --test-threads=3
```

初跑夹具把 Published 标记误写为 2，3 项失败。按日志定义改为 4 后，修复前 3 项均复现 publicationStatus 为 null。修复后 3 项通过，扩展固定范围后 4 项通过，最终范围集 27 通过、0 失败、36 过滤。

[共用断言](../../../crates/macaron-cli/tests/project/scope.rs)在确认发布后截去最后 129 字节，连续两次提交原确认。每次读回 verified、published=true、changed=false，batchId、versions、success、skipped 与首次一致，complete=false、enumeration=unknown。按项目、快照、会话和 queryOnly 逐项比对，核对成员数与发布标记。首次日志逐字节恢复到完整对照，第二次仍相同。两次独立读回仓库全部文件包括设备引用，差异均为 0。

- 固定两项目仅新增一个版本，另一个复用先前单项目快照，回执覆盖两项。固定项目与 Default 的遮盖样本逐项区分可恢复成员和仅查询成员。
- 动态部分发布注入读取不可用、格式错误、身份不符和成员缺失。仅返回已保存的独立更新及 Default，保留 success=false 和首次 gaps 条数。skipped 按缺口计，不推算受影响会话总数。
- [加密动态批次](../../../crates/macaron-cli/tests/restore/batch_recovery.rs)包含命名项目及 Default 各一条，补帧后另一客户端仍可单独恢复 Default 并复用同一目标。

[旧部分批次序列化回归](../../../crates/macaron-core/src/repository/directory.rs)核对缺字段样本解码后重新编码字节不变。旧部分记录缺口数未知，回执为 null。新部分批次保存正数 skipped，旧版严格读取器会拒绝未知字段，未跑跨版本实机。完整批次不增加字段。远端实现未变，沿用第 20、21 轮证据。正式三端 54 格、真实云和整机断电仍未验证。

### 文档版本复核

首次静态复审指出原记录未区分代码验证与完成文证更新后的检查。返回开发验证，在干净提交 7472ba27e371596ca4ace787d6dbe79714dfc27d 根目录运行 pnpm check:repo，退出 0，3251 个本地链接、工程结构与格式检查通过。用 grep 核对 Readiness 和证据索引指向本节的锚点与标题一致，REL-02-01、REL-02-05、REL-03-01 均在验收矩阵及证据中存在，退出 0。补记本段及 Readiness 后的相同检查以提交说明中的完整 Git 树标识为准，本次仅复核文档，未新增或重跑产品测试。

## 23. 2026-12-27 单项目查询限制

REL-02-01、REL-02-05，[PR #75 意见 5062705226](https://github.com/thundax-lyp/macaron/pull/75#discussion_r5062705226)。从 ba55db340bce33c343d543179684983ceea6e151 返修，被测代码 e6473b874f49c9acbc7e40f3043652ee314acef9。相对 #74 累计生产新增 318 行、测试 1114 行，分别比估算少 832 行、多 164 行。三端预期相同，沿用[第 19 轮](#19-2026-12-27-三种存储批次复验)的 macOS arm64、隔离 Codex 0.180.0 官方 RPC、Git 和回环 RustFS 1.0.7。

[单项目反例](../../../crates/macaron-cli/tests/project/selection.rs)仅在项目根路径放合成敏感样本，使用普通消息。首次遮盖发布后删除末尾 129 字节 Published 帧。修复前单跑 root_only_receipt 失败 1 次，首次仅查询、查证汇总 1 条仅查询，逐项却为 false。改为同一次打开脱敏回执计算汇总及逐项限制。首次修复后补帧断言通过，但再次在线执行返回 results，夹具仍读取补帧汇总，实际 null 导致 1 次失败。分开核对两种返回结构后通过。

在 crates 执行以下命令，最终 5 通过、0 失败、59 过滤。Local 补帧返回 verified、原快照及原线程，汇总 1、逐项 queryOnly=true，再次在线读取仍仅查询。两次日志与原完整对照逐字节一致，设备引用及仓库文件无变化。加密 Git 和 S3 普通成员补回执均为 queryOnly=false，另覆盖加密 Default 和双表示顺序。按[第 20 轮](#20-2026-12-27-加密远端完成记录补证)重新构建读回程序并执行 remote_proofs，2 通过、0 失败、62 过滤。

```sh
cargo test -p macaron-cli --test projects root_only_receipt -- --ignored
cargo test -p macaron-cli --test projects -- --ignored root_only_receipt sealed_batches sealed_default_batch batch_representation_orders --test-threads=3
```

根目录 pnpm check:repo 和 pnpm run ci 退出 0。Rust 含子进程 264 通过、70 忽略、0 失败，macaron-app-server lib、macaron main 和三个 doc-tests 零测试。TypeScript 启动器 6、App 9、Web 17 通过。最终文档检查见提交说明中的完整树。根路径遮盖反例仅实测 Local，三后端共用单项目查证代码。正式三端、跨版本实机及真实云缺口不变。
