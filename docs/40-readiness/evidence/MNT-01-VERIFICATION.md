# MNT-01 环境检查报告验收证据

[需求](../../10-requirements/REQUIREMENTS.md#mnt-状态检查与维护) · [验收矩阵](../ACCEPTANCE-MATRIX.md#mnt-01) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

| 场景编号 | 适用条件 | 本层验证 | 正式验收 | 判定依据 | 剩余缺口与下一步 |
|---|---|---|---|---|---|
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
