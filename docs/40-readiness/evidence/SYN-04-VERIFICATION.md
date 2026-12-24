# SYN-04 主会话与侧边历史验收证据

[需求](../../10-requirements/REQUIREMENTS.md#7-业务需求与验收) · [验收矩阵](../ACCEPTANCE-MATRIX.md#syn-04) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| SYN-04-05 | macOS arm64 合成分段历史 | 受阻 | [B13 领域判定](#2-2026-12-24-b13-领域判定)覆盖保留和暂停决定 | 补真实双端续写、侧边落地及重启读回 |

## 2. 2026-12-24 B13 领域判定

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | dae6899 同版 SYN-04-05，TEST-07 的 Core 补证 |
| 被测交付物 | 39715e595fe47ff4fef9d1b9136a8b4b911695d9，[领域模块](../../../crates/macaron-core/src/lineage.rs)由集成测试按路径加载 |
| 环境 | Darwin arm64，rustc 1.99.1，crates/Cargo.lock，Memory |
| 原生接入 | 未启动宿主或 RPC |
| 隔离与样本 | 临时空 CODEX_HOME，每组独立内存存储。合成基版 2 条，本机及远端分别按 1 和 4096 字节目标分段 |
| 独立对照 | 预设序号和决定，先读协调引用、对象数及三份历史，再对照重复判定后的读回值 |

### 执行与复跑

1. 在 crates 下使用 mktemp -d 新建 CODEX_HOME 并导出，退出时用 rmdir 清理。进程结束释放 Memory。
2. 初始占位实现执行 `cargo test --locked -p macaron-core --test lineage`，1 项失败，预期 AtBase 实得 Missing，退出 101。实现后 5 项通过，补齐反例后同命令连续两轮均 7 通过、0 失败，退出 0。
3. `cargo clippy --locked -p macaron-core --test lineage -- -D warnings` 完成。按[用例](../../../crates/macaron-core/tests/lineage.rs)重建索引，替换来源、转换凭据或对象引用可复跑以下对照。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| SYN-04-05 基版和续写 | 正向 | 按相同记录数定位增量 | 基版与相同续写分别识别，两方向首条新增序号均覆盖 2 和 3 | 领域通过 | relations |
| SYN-04-05 双端分叉 | 正向 | 保留本机和完整远端侧边历史 | 两端各 4 条，共同 3 条，返回 KeepLocalAndRemoteSide | 领域通过 | relations |
| SYN-04-05 前缀变化 | 反向 | 不得追加 | 等长改写、交换、截断、改写后增长和资源变化均返回 ChangedPrefix | 领域通过 | rewritten_or_truncated |
| SYN-04-05 相同遮盖结果 | 反向 | 原值不同不得认同版 | 不同原始后缀判分叉，相同遮盖内容返回 Masked，依据缺失返回 MissingBasis | 领域通过 | identical_mask_is_never_original_evidence |
| SYN-04-05 转换关联 | 双向 | 仅使用绑定的原始历史 | 有效依据从序号 2 续写，错绑、数量变化、原件缺失及依据丢失均暂停 | 领域通过 | receipt_binds_both_archives |
| SYN-04-05 来源和基版 | 反向 | 证据不足暂停 | 错基版、跨线程、错来源、修订冲突和基版丢失均拒绝 | 领域通过 | provenance、same_revision_cannot_name_different_histories、lost_base_cannot_be_inferred_from_agreeing_heads |

### 写入与恢复读回

2026-12-24 本地测试进程只在准备样本时写对象及 coord 引用。check 每组判定两次，每次从固定索引重新执行 segments::read，逐份比对记录序列、对象计数及引用版本和目标，均无变化。来源篡改两例仅断言错误。基版丢失另用原引用重读 2 条并核对 coord。未执行原生写入或进程重启。

### 限制与复验

调用方提供可信共同原版、转换关联及稳定单写者条件。本轮未证明其采集与认证、实际追加、侧边会话创建、跨设备重放或协调持久化。待注册后复验公开入口，正式验收仍需 TEST-07。
