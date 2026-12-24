# BKP-02 备份完整性结论验收证据

[需求](../../10-requirements/REQUIREMENTS.md#7-业务需求与验收) · [验收矩阵](../ACCEPTANCE-MATRIX.md#bkp-02) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| BKP-02-01 | Core 合成完整快照、Memory | 受阻 | [F03 空附件复验](#5-2026-12-24-f03-空附件复验)验证通过 | 接入真实资源、发布和恢复路径后独立核对目标与基线 |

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

## 3. 2026-12-24 F03 集成复验

BKP-02-01（TEST-35）在 `1db40dbd275044f277bf83e35d431ebc094080d7` 对应的合并树上复跑。整合 main `c6a8803` 时 Cargo.lock 冲突，以主线锁文件离线补入摘要依赖，保留 CLI 的 chrono。Core 源码和用例与[首轮](#2-2026-12-24-f03)相同，沿用其环境、隔离、样本、独立对照与命令。

| 断言 | 实测 |
|---|---|
| 固定向量与重复校验 | 专项连续两轮各 4 项通过，0 失败。根摘要和编码稳定，版本错绑与摘要变化均被识别 |
| 六类损坏和保护状态 | 对象、原因及影响范围与首轮相同。测试调用方根据 references_intact 控制模拟发布和基线更新，均为 0 次。逐例独立读回三个引用及旧清单，全部未变 |
| 查询降级与项目隔离 | 单缺 Message Index 仅告警。独立项目清单异常与查询告警均保留 |
| 回归 | pnpm check:repo、check:rust、build:rust、test:rust 均退出 0。Rust 30 项通过、0 失败，7 个目标各 0 项 |

格式 1 仅描述合成全量快照。版本、清单、History Index 和段使用 serde_json 紧凑 JSON，媒体与消息索引按实际字节检查，未验证正式 JSONL 语义、基版继承、覆盖范围、设备名称、真实资源接入或正式发布与恢复入口。Core 校验只读，未证明生产调用方已拦截写入。正式验收仍受阻。

## 4. 2026-12-24 F03 主线复验

BKP-02-01（TEST-35）被测提交 `85f722e601752041ee7cecbea16f045ff8f315ac` 已整合主线 `9bcc646`。App 生命周期变更未修改 Core、样本及 Cargo.lock。沿用[首轮](#2-2026-12-24-f03)环境、独立摘要及隔离清理步骤，适用[集成复验](#3-2026-12-24-f03-集成复验)的格式限制。

在 crates 下连续两次运行 `cargo test --locked -p macaron-core --test objects`，各 4 通过、0 失败。固定版本往返及重复报告一致，错绑和外部摘要变化被识别。缺段、截断、反序、缺媒体、索引篡改、同长段损坏逐项定位到首轮预期对象。测试调用方根据报告控制模拟发布和基线更新，两者均 0 次。逐例读回三个引用均为版本 1，旧清单字节未变。仅缺查询索引时给出单项告警，另有独立项目损坏时同时报告并阻止推进。

回根目录运行 `pnpm check:repo`（12/12）、`pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust`（32 通过、0 失败、7 个零测试目标、辅助入口 1 项忽略），均退出 0。仅合成 JSON 全量引用层通过，真实资源、发布入口与恢复写入尚未接入，正式验收受阻。

## 5. 2026-12-24 F03 空附件复验

BKP-02-01（TEST-35）追加[审阅意见](https://github.com/thundax-lyp/macaron/pull/12#discussion_r5041633259)中的零字节附件。沿用[主线复验](#4-2026-12-24-f03-主线复验)的隔离环境、命令、原始对照和范围限制。旧版 `3187d21` 加新用例后，专项 3 通过、2 失败。合法空附件和缺失空附件均误报 Structure。修复版本 `7e66f0dcae04eb45a22d1fc671f57697ea98deec` 保留位置检查，统一读取并核对长度与摘要，锁文件未变。

| 样本与预期 | 实测 |
|---|---|
| present_empty_attachment_is_intact 存入空字节，引用应有效 | 报告 0 项异常 |
| damage_blocks_progress 保留空对象引用，分别不写对象或在对应键存入一个字节，应阻止推进 | 记录 0 资源槽 0 分别报告 Storage(Missing)、Length。连同原六组共八组，逐例重复报告一致，模拟发布和基线更新均 0 次，三个引用版本均为 1，旧清单读回一致 |

专项两轮各 5/5，固定向量、跨项目异常及查询降级结果不变。仓库检查 12/12，Rust 检查和构建成功，工作区测试 33 通过、0 失败、7 个零测试目标、1 项忽略。仅 Core 合成引用层通过，未测正式发布与恢复。
