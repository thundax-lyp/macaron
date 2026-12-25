# ENT-03 已确认的操作决定验收证据

[需求](../../10-requirements/REQUIREMENTS.md#ent-产品入口与交互) · [验收矩阵](../ACCEPTANCE-MATRIX.md#ent-03) · [当前状态](../CURRENT-READINESS.md#逐项需求状态) · [证据索引](INDEX.md)

## 1. 当前结论

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| ENT-03-01 | Darwin arm64，服务授权层 | 通过 | [4/4](#4-2026-12-24-k10-集成复验) | 仅限下列合成样本 |
| ENT-03 全项 | 正式验收 | 受阻 | 缺完整入口 | 补测四入口决定、Skill 确认和历史查询 |
| ENT-03-01 | macOS CLI Local | 通过 | [LA02](#5-2026-12-25-la02) 取消、换目录与并发答复不会重复提交。[复验](#6-2026-12-25-la02-复验) 空目录替换后重新提问，旧答复不写入 | 补四入口一致性、Skill 与无人值守 |

## 2. 2026-12-24 F09 原记录

[PR #8](https://github.com/thundax-lyp/macaron/pull/8) 的 `be0d1d0211207c2f7cf0539b7493b4c2cbd3e00d` 记录专项 4/4、Rust 集成 13/13、仓库检查 12/12，未测实际监听。

## 3. 2026-12-24 K10 补录

### 版本与验证条件

ENT-03-01 授权前置补证，关联 TEST-01、TEST-20、TEST-22、TEST-24。被测代码和矩阵版本 `702736ef5553881e2fd924780ef764ce83401c03`。[Session::dispatch](../../../crates/macaron-app-server/src/session.rs) 和[测试](../../../crates/macaron-app-server/tests/session.rs)与原提交无差异。rustc 1.99.1，隔离 CODEX_HOME，合成服务与配置会话、内存探针，无真实凭证或原生 RPC。

### 复跑

在 crates 执行 `cargo test --locked -p macaron-app-server --test session`，退出 0，4 通过、0 失败。每轮重建探针，分别改变来源、会话或操作，独立读回调用数和操作向量。退出释放内存，复跑使用新的临时目录。

### 逐项实测

| ENT-03-01 断言 | 方向 | 预期 | 实测及定位 | 本层判定 |
|---|---|---|---|---|
| 授权派发 | 正向 | 每次只调用一次 | dispatches_each_authorized_request_once 中 Decide 和 SaveConfig 各执行两次，计数依次 1、2，向量逐项匹配 | 通过 |
| 来源与授权 | 反向 | 拒绝且不触及业务 | rejected 辅助检查覆盖非环回、错误 Host、5 种 Origin、2 种令牌、5 组范围或授权错误。14 组各两次均仅 Denied，调用 0，保护向量仍为单项 SaveConfig | 通过 |
| 会话初始化 | 反向 | 无效配置拒绝 | refuses_invalid_session_setup 中非环回监听、零端口、空白令牌均失败 | 通过 |

### 限制与复验

仅检查授权，没有业务写入和重启。实际监听与重复头处理待接入。ENT-03-01 尚缺四入口同一决定、候选变化、暂缓及无人值守的业务读回，ENT-03-02 与 ENT-03-03 未测。

## 4. 2026-12-24 K10 集成复验

被测代码 `ea61566dbcec0556498668d7d790eef40e7266ad` 合入主线 `c6a8803` 的 CLI、Core 和 Cargo.lock 变化。按[补录轮次](#3-2026-12-24-k10-补录)的环境、样本和命令复跑，4/4。合法操作逐次调用，14 组拒绝各两次，业务调用数保持 0，保护向量未变。本层通过，正式验收缺口不变。

## 5. 2026-12-25 LA02

ENT-03-01 仅 macOS CLI 明文 Local 层通过。取消、换目录与并发答复不会重复提交。版本、隔离方式、命令、断言及独立读回见 [CFG-01 同轮](CFG-01-VERIFICATION.md#6-2026-12-25-la02)。正式验收受阻。补四入口一致性、Skill 与无人值守。

## 6. 2026-12-25 LA02 复验

ENT-03-01 仅 macOS CLI 明文 Local 层通过。空目录替换后重新提问，旧答复不写入。复现、构建、命令及读回见 [CFG-01 同轮](CFG-01-VERIFICATION.md#7-2026-12-25-la02-复验)。前轮正式验收缺口保留。
