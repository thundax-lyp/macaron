# BKP-02 备份完整性结论验收证据

[需求](../../10-requirements/REQUIREMENTS.md#7-业务需求与验收) · [验收矩阵](../ACCEPTANCE-MATRIX.md#bkp-02) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| BKP-02-01 | Core 合成完整快照、Memory | 受阻 | [F03 引用层](#2-2026-12-24-f03)验证通过 | 接入真实资源、发布和恢复路径后独立核对目标与基线 |

BKP-02-02 未执行。资源复用、压缩还原和继承位置不在本轮范围内。

## 2. 2026-12-24 F03

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | BKP-02-01，TEST-35，Core 引用层，验收矩阵基线 cc572aa3 |
| 被测交付物 | 473cd32ed02475ea3d5e758a9e905975a14e25b8，提交前相同源码与锁文件，[实现](../../../crates/macaron-core/src/objects.rs)与[测试](../../../crates/macaron-core/tests/objects.rs) |
| 环境 | Darwin arm64，rustc 1.99.1，sha2 0.10.9，Node.js 22.23.2，pnpm 12.15.0 |
| 隔离与样本 | 临时独立 CODEX_HOME，无原生接入。每例新建 Memory。数据集 d、设备 a、快照 s、项目 p、会话 t、修订 r，记录 0 和 1 各一段，各有一份 Message Index，记录 0 引用一份合成媒体 |
| 独立对照 | 以 Node.js crypto 从叶到根独立重建紧凑 JSON 字节，根 SHA-256 为 13c4af6c152b1cd2a3957b67b2197e21d194763ee1500755dacd86dea1665c79。旧快照 previous 引用空项目 q |

### 执行与复跑

1. 在仓库根目录以 mktemp -d 创建临时目录并导出为 CODEX_HOME。运行 `cd crates && cargo test --locked -p macaron-core --test objects`，回到根目录。首次校准预期摘要占位值 PIN 时 2 通过、1 失败，退出 101。独立核对后固定摘要，3 项两轮通过。增加跨项目对照后最终版本两轮均为 4 通过、0 失败，退出 0。
2. 根目录运行 `pnpm check:repo`（12 通过）、`pnpm check:rust`、`pnpm build:rust` 和 `pnpm test:rust`（27 通过，5 个测试目标各 0 项），均退出 0。专项已计入工作区总数。
3. 进程退出即释放内存对象，移除空临时目录。复跑重新创建临时目录并执行上述命令。

### 逐项实测

| BKP-02-01 断言 | 预期 | 实测与用例 |
|---|---|---|
| 固定版本 | 引用及编码稳定 | fixed_vector_round_trip 根摘要一致，解码再编码逐字节相同，重复报告相同且无异常。错绑快照被阻止，翻转根摘要末字节定位 Manifest 缺失 |
| 缺段、截断、同长篡改 | 定位损坏段及原因 | damage_blocks_progress 分别报告 Segment(1) 的 Missing、Length、Digest |
| 调序 | 重算父摘要仍阻止 | 反转两段后重新封存索引及清单，首个异常为 Segment(0) Structure |
| 删除媒体、篡改 History Index | 定位依赖 | 分别为记录 0 资源槽 0 Missing、History Digest |
| 仅缺查询索引 | 原文引用仍完整 | query_loss_only_degrades_search 仅报告 Messages(1) Missing |
| 多项目同时异常 | 保留各自异常 | independent_project_failure_does_not_hide_query_warning 同时报告 broken 项目清单解码失败与 p 查询索引缺失，整体阻止推进 |

### 写入与恢复读回

六种损坏各自重复校验，报告一致并定位 p、t、r。测试仅在引用完整时尝试条件更新。逐例经 read_ref 独立核对 device、baseline、unselected，三者版本均保持 1，键不变，再经 get 读回旧清单字节与预存对照一致。模拟发布和基线更新均为 0。baseline 是内存替身，未执行真实基线持久化、后端写入、资源采集或原生恢复。该结果仅证明合成引用层的行为。
