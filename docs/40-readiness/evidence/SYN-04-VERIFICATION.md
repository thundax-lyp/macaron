# SYN-04 主会话与侧边历史验收证据

[需求](../../10-requirements/REQUIREMENTS.md#7-业务需求与验收) · [验收矩阵](../ACCEPTANCE-MATRIX.md#syn-04) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| SYN-04-01～03 | macOS arm64 Local 合成归档 | 受阻 | [开发验证](#5-2026-12-28-侧边归档开发验证)仅覆盖 Core 归档 | 待授权整合、真实入口及重启续聊 |
| SYN-04-05 | macOS arm64 合成分段历史 | 受阻 | [B13 主线复验](#4-2026-12-24-b13-主线复验)覆盖保留和暂停决定 | 补真实双端续写、侧边落地及重启读回 |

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

## 3. 2026-12-24 B13 公开接口复验

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | SYN-04-05，TEST-07 领域补证，验收矩阵与[前轮](#2-2026-12-24-b13-领域判定)相同 |
| 被测交付物 | cacbeca 注册公开模块，合入 origin/main 98fb93a 后在 3340eaa1622f31e0a09f36d4bcf82c7948b5c69e 复验 |
| 环境与隔离 | Darwin arm64，rustc 1.99.1，Node v22.23.2，pnpm 12.15.0。沿用前轮 Memory、合成样本和独立对照，不启动宿主 |
| 变更 | [测试](../../../crates/macaron-core/tests/lineage.rs)直接调用 macaron_core::lineage，判定逻辑及样本未变 |

### 执行与复跑

两版各新建临时空 CODEX_HOME，按下列顺序运行，退出时 rmdir 清理。以下为每版本地结果，命令均退出 0。

1. crates 下执行 `cargo fmt --all -- --check`、`cargo test --locked -p macaron-core --test lineage`，7 通过，0 失败。
2. `cargo test --workspace --locked` 共 77 通过，0 失败，含上述 7 项。另有 7 组零测试，不作业务证据。`cargo clippy --workspace --all-targets --locked -- -D warnings` 通过。
3. 根目录执行 `pnpm check:repo`，12 通过，0 失败。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| SYN-04-05 基版、续写与分叉 | 正向 | 仅严格前缀给出增量，分叉保留两份 | 增量起点 2、3，分叉返回 KeepLocalAndRemoteSide | 领域通过 | relations |
| SYN-04-05 改写与相同遮盖 | 反向 | 不得认定一致 | ChangedPrefix、Masked 或 MissingBasis | 领域通过 | rewritten_or_truncated、identical_mask_is_never_original_evidence |
| SYN-04-05 来源与转换 | 双向 | 有据重开原版，无据暂停 | 有效转换从 2 续写，错版、失据和来源冲突返回错误 | 领域通过 | receipt_binds_both_archives、provenance、same_revision_cannot_name_different_histories、lost_base_cannot_be_inferred_from_agreeing_heads |

### 写入与恢复读回

两版均重复前轮的 check 对照，三份历史重开结果、对象数及 coord 引用未变。错来源只验证错误，基版缺失时原引用仍能读回 2 条。

### 限制与复验

本次验证公开入口及主线兼容性。可信来源和转换凭据由调用方提供。原生写入、重启续聊、侧边持久化与协调推进仍待 TEST-07。

共享表基线更正时，在 1cd3215 加基线说明的工作区重跑上述检查，结果相同。用 `git diff --exit-code 3340eaa HEAD -- crates` 确认 Rust 代码无差异，沿用本轮结论。

## 4. 2026-12-24 B13 主线复验

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | SYN-04-05，TEST-07 Core 补证，验收条件同[公开接口复验](#3-2026-12-24-b13-公开接口复验) |
| 被测交付物 | ce6e684bbeb17be02fc8d5ec22057d4c338ca7b2，合入 origin/main 4510578 的 identity 模块、依赖与锁文件。保留两个模块的导出，判定逻辑和测试未变 |
| 环境与隔离 | Darwin arm64，rustc 1.99.1，Node v22.23.2，pnpm 12.15.0。临时空 CODEX_HOME，沿用[首轮样本与对照](#2-2026-12-24-b13-领域判定)，不启动宿主 |

### 执行与复跑

在 crates 下执行 `cargo fmt --all -- --check`、`cargo test --locked -p macaron-core --test lineage`（7 通过）、`cargo test --workspace --locked`（82 通过，含定向 7 项，另有 7 组零测试）、`cargo clippy --workspace --all-targets --locked -- -D warnings`。根目录执行 `pnpm check:repo`（12 通过）。全部退出 0，无失败。每次以新 Memory 初始化，进程结束释放，rmdir 清理临时目录。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| SYN-04-05 基版和严格续写 | 正向 | 识别相同历史及单方增量 | AtBase 与 SameContinuation 区分，双方向增量起点 2、3 | 领域通过 | relations |
| SYN-04-05 分叉与遮盖 | 双向 | 分叉保留两份，不从遮盖推定一致 | 原始分叉返回 KeepLocalAndRemoteSide，遮盖返回 Masked | 领域通过 | relations、identical_mask_is_never_original_evidence |
| SYN-04-05 改写、来源和转换 | 反向 | 基版、修订或转换依据异常时暂停 | 同长改写返回 ChangedPrefix，转换失据返回 MissingBasis，错来源、失基版和修订冲突均拒绝 | 领域通过 | rewritten_or_truncated、receipt_binds_both_archives、provenance、lost_base_cannot_be_inferred_from_agreeing_heads、same_revision_cannot_name_different_histories |

### 写入与恢复读回

[测试](../../../crates/macaron-core/tests/lineage.rs)的 check 两次独立重开并比对三份历史、对象数和 coord 引用，均未变化。来源篡改仅断言错误，基版丢失另从原引用读回 2 条并核对 coord。

### 限制与复验

新增身份模块未改变本层输入契约。调用方仍须提供可信基版和转换凭据，正式验收待双端原生应用、协调持久化及重启续聊。

## 5. 2026-12-28 侧边归档开发验证

### 版本与验证条件

基线 `712a608443dff5f49220431baf7145ec274a385f`，未提交工作区 `git diff -- crates | shasum -a 256` 为 `f8dfcccfdb472716b97384bbe2b42af9b537633a30c4fdc123069c2cc79ae5fc`。macOS arm64，Cargo 1.99.1，pnpm 12.15.0。使用临时 CODEX_HOME 和独立临时 Local 明文目录。合成共同祖先、A1、B1、B2 与异常版本。仅调用 [Core 测试](../../../crates/macaron-core/src/backup/restore/single_tests.rs)，直接提供已打开的样本和模拟阅读有效性，未调用原生服务。

### 执行与复跑

在 crates 目录设置隔离的临时 CODEX_HOME，执行 `cargo test -p macaron-core --locked --lib backup::restore::single::tests`。首轮过滤 syn04 的 2 项通过，增加保存失败回归后两轮均 6 通过、0 失败、0 忽略、33 过滤，退出 0。含新增 3 项和原有 3 项，不累计轮次。每次重建样本，删除来源目录后重开接收存储。根目录 `pnpm run check:rust` 首轮报告多余单元表达式，修正后格式和编译通过，Clippy 退出 101，剩余 4 条 dead_code，涉及 comparable、Fork、proof、preserve 和 read_side。等待 SEL-03 后接入生产路径。

### 逐项实测

| 场景与断言 | 预期和独立读回 | 结果与定位 |
|---|---|---|
| SYN-02-02、SYN-04-01～03 分叉输入 | B1、B2 正反顺序和重复保存，反向保存 A1。移除来源后按版本重开，A 侧 2 条、B 侧 1 条，逐版核对首尾和轮数，主线程引用各自保留，逻辑引用一致 | 符合，exchange_and_reopen_without_source |
| SYN-04-05 证据不足 | 同长改写祖先、遮盖相同、缺失继承信息均拒绝，未创建接收登记 | 符合，insufficient_evidence_and_failed_save |
| SYN-04-02、05 保存失败 | 改写 B1 前缀或在计划后阻断接收目录，恢复目录后登记不变，B1 可读、B2 不可读。移除登记后再次查找失败 | 符合，prior_side_remains_after_changed_prefix_or_store_failure |

### 限制

尚未从真实授权范围定位主线和祖先。未验证 CLI、业务 RPC、官方 RPC 重启续聊、RST-04-03 回退再换机、跨端媒体转换、正式 Sync 协调记录或产品验收。当前遇到侧边登记时冻结原生写入。不得据此判定业务场景通过。

更新 Readiness 和索引后，根目录 `pnpm check:repo` 退出 0，检查 3542 个本地链接，格式检查通过。`git diff --check` 退出 0。

独立部分提交前补跑同一源码，临时 CODEX_HOME 下根目录 `pnpm build:rust`、`pnpm test:rust` 均退出 0。合计 268 通过、0 失败、84 忽略，5 组零测试。未运行扩展专项。上述 Clippy 缺口仍在。

## 6. 2026-12-28 来源授权基线整合

合并前独立提交 `90a440458bcdacbada9bd8cfd09e58327c6e3ff6`，整合 main `f4141f2ea2501ac15821fb49730060a971bc574e`。相对 main 的 crates 暂存差异 SHA-256 为 `82800c0c0b4cda80b7072e1b1d4c36e73ee3b1ec1b525abd5a0bba8324e433f7`。保留 received_header 校验及完整版本读回。环境、隔离和 SYN-04-01～03、05 合成样本同第 5 轮。

根目录临时 CODEX_HOME 下依次执行 pnpm check:repo、check:rust、build:rust、test:rust，退出码依次为 0、101、0、0。Rust 测试 268 通过、0 失败、102 忽略、5 组零测试，未执行扩展专项。Clippy 仍有第 5 轮所列 4 条 dead_code。此轮仅验证基线整合，未接入生产入口。SEL-03 的依赖检查要求原生回执，侧边登记没有原生目标，需兼容后再验证。正式验收仍受阻。
