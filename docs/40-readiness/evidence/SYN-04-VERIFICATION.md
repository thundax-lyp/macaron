# SYN-04 主会话与侧边历史验收证据

[需求](../../10-requirements/REQUIREMENTS.md#7-业务需求与验收) · [验收分册](../READINESS-SYNC.md#syn-04) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| <a id="sample-syn-04-01"></a><a id="sample-syn-04-02"></a><a id="sample-syn-04-03"></a>SYN-04-01～03 | macOS arm64 Local 单线程 | 受阻 | [双端交换](#7-2026-12-28-local-双端分叉)与[最终复验](#22-2026-12-29-整合多来源候选)覆盖重启续聊、离线读回和授权 | 待正式 Sync 及跨平台验收 |
| <a id="sample-syn-04-05"></a>SYN-04-05 | macOS arm64 合成分段历史 | 受阻 | [B13 主线复验](#4-2026-12-24-b13-主线复验)覆盖保留和暂停决定 | [开发层复验](#8-2026-12-28-侧边授权与旧版兼容)已覆盖双端及侧边保存失败，待跨平台验收 |

## 2. 2026-12-24 B13 领域判定

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | dae6899 同版 SYN-04-05，TEST-07 的 Core 补证 |
| 被测交付物 | 39715e595fe47ff4fef9d1b9136a8b4b911695d9，[领域模块](../../../crates/macaron-core/src/sync/lineage.rs)由集成测试按路径加载 |
| 环境 | Darwin arm64，rustc 1.99.1，crates/Cargo.lock，Memory |
| 原生接入 | 未启动宿主或 RPC |
| 隔离与样本 | 临时空 CODEX_HOME，每组独立内存存储。合成基版 2 条，本机及远端分别按 1 和 4096 字节目标分段 |
| 独立对照 | 预设序号和决定，先读协调引用、对象数及三份历史，再对照重复判定后的读回值 |

### 执行与复跑

1. 在 crates 下使用 mktemp -d 新建 CODEX_HOME 并导出，退出时用 rmdir 清理。进程结束释放 Memory。
2. 初始占位实现执行 `cargo test --locked -p macaron-core --test lineage`，1 项失败，预期 AtBase 实得 Missing，退出 101。实现后 5 项通过，补齐反例后同命令连续两轮均 7 通过、0 失败，退出 0。
3. `cargo clippy --locked -p macaron-core --test lineage -- -D warnings` 完成。按[用例](../../../crates/macaron-core/tests/domain/sync/lineage.rs)重建索引，替换来源、转换凭据或对象引用可复跑以下对照。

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
| 变更 | [测试](../../../crates/macaron-core/tests/domain/sync/lineage.rs)直接调用 macaron_core::lineage，判定逻辑及样本未变 |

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

[测试](../../../crates/macaron-core/tests/domain/sync/lineage.rs)的 check 两次独立重开并比对三份历史、对象数和 coord 引用，均未变化。来源篡改仅断言错误，基版丢失另从原引用读回 2 条并核对 coord。

### 限制与复验

新增身份模块未改变本层输入契约。调用方仍须提供可信基版和转换凭据，正式验收待双端原生应用、协调持久化及重启续聊。

## 5. 2026-12-28 侧边归档开发验证

### 版本与验证条件

基线 `712a608443dff5f49220431baf7145ec274a385f`，未提交工作区 `git diff -- crates | shasum -a 256` 为 `f8dfcccfdb472716b97384bbe2b42af9b537633a30c4fdc123069c2cc79ae5fc`。macOS arm64，Cargo 1.99.1，pnpm 12.15.0。使用临时 CODEX_HOME 和独立临时 Local 明文目录。合成共同祖先、A1、B1、B2 与异常版本。仅调用 [Core 测试](../../../crates/macaron-core/src/restore/single_tests.rs)，直接提供已打开的样本和模拟阅读有效性，未调用原生服务。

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

## 7. 2026-12-28 Local 双端分叉

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | SYN-04-01～03、05，SYN-02-02 分叉输入和 RST-04-03 回退再换机。开发层以官方 RPC 及真实 CLI 为主，业务 RPC 对照只读预演，Core 注入异常 |
| 被测交付物 | main `f4141f2ea2501ac15821fb49730060a971bc574e`，工作区 `git diff origin/main -- crates \| shasum -a 256` 得 `33a58607178c93faf7ba0b52210e4c6e2da416ee9f92d8ee843242c831db1a41`。生产 609 行，测试 498 行，按差异新增非空行计 |
| 环境 | macOS arm64，pnpm 12.15.0，Cargo 1.99.1，Local 明文。LA03_CODEX 使用官方 0.180.0 原生可执行文件，stdio initialize 启用 experimentalApi。临时 HOME、CODEX_HOME、绑定项目、外部副本及本机接收归档分离，模型使用回环 Responses |
| 独立对照 | A 的原生线程及 B 的新目标分别在分叉前取 ID，预先指定两端互斥的消息标记。对照本机配置目录文件摘要、仓库对象字节和基线引用。测试清理各自临时样本 |

### 执行与复跑

1. 仓库根目录使用隔离的临时 CODEX_HOME。用 `pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust` 检查并构建当前版本。专项使用下列命令。
2. [syn04_exchange](../../../crates/macaron-cli/tests/sync/divergence.rs) 通过 project/create、thread/start、turn/start 生成祖先。A 备份，B 加入同一数据集并绑定，按设备授权后用 restore --snapshot 和 --thread 选中原文，分别确认恢复及阅读。B 用 thread/resume 续写并回备，A 独立续写并备份。用单版 grant 授予本机主线及祖先的读取权限。跨端输入使用独立副本，先核验未授权暂停，再授权并交换。
3. 逐次重开宿主，以固定版本恢复 B1、A1、B2，再恢复 B2。删除外部副本后，按原 --replica 路径、--snapshot 和线程 ID 调用 thread read，撤销 B1 的阅读许可后再次查询。重启宿主后按原 ID 续写，另起服务通过 thread/read 独立核对。
4. [Core 对照](../../../crates/macaron-core/src/restore/single_tests.rs) 使用独立临时存储逆序投递，并在计划后阻断 received 目录。每次重新运行都重建初态。

```sh
pnpm test:extended offline::restore::syn04_exchange offline::restore::restore_chain offline::restore::sel03::service_boundaries offline::restore::sel03::imported_dependency offline::restore::sel03::pack_registry offline::restore::joined_first_original offline::restore::single::single_pack_versions offline::restore::single::representation_inherited_mask offline::restore::retry_pinned_version_after_publication
```

### 逐项实测

| 场景与断言 | 预期 | 实测及定位 |
|---|---|---|
| SYN-02-02、SYN-04-01 | 分叉双方保留本机主线，逻辑 ID 一致，未授权不写 | syn04_exchange 未授权时无确认且目录摘要一致。授权后两端 targetThreadId 各自不变，logicalThreadId 均为 A 原 ID。重启后两端分别新增 1 轮，读回各自标记，均无对方分叉标记 |
| SYN-04-02 | B2 增长不覆盖 B1，不重复收纳 | 两次恢复 B2 均返回 2 条侧边引用。exchange_and_reopen_without_source 正逆序均在 A 读回 2 版、B 读回 1 版。prior_side_remains_after_changed_prefix_or_store_failure 保存失败后恢复目录，登记与先前相同，仅 B1 可读 |
| SYN-04-03 | 断源逐版读取，Restore 不推进协调基线 | 删除外部副本后逐版命中 B1、B2、A1，B1 不含 B2，双方均不混入本机分叉，断源撤权后 B1 拒读。双方 baseline 引用均缺失，预演 changed 为 0。正式 Sync 留给 SYN-02 |
| SYN-04-05 | 无依据不判同版 | insufficient_evidence_and_failed_save 覆盖同长前缀改写、相同遮盖、缺继承来源，均未创建侧边登记。既有领域测试另覆盖不同原值遮盖碰撞 |
| SEL-03 兼容 | 合法侧边无原生目标仍为依赖，普通回执缺失及未知或损坏侧边暂停 | CLI 与 SyncPreview 对照为 dependencyReview，配置与仓库保持原样。损坏侧边分别填 null、未知字符串、空对象，均 observationFailed，复原后恢复依赖判定。imported_dependency 检查普通登记及原生回执缺失 |
| RST-04-03 | 撤销轮不进入下一端上下文，保留图片、工具结果及 B 新轮 | restore_chain 在 A 执行 thread/revert 后续写，B 续写再交 C。核对回环模型输入的轮次顺序、原图、缺图占位、工具调用与结果 ID，撤销标记缺失，重启后读回原生新增轮 |

### 失败与限制

首次使用 Node 启动器时隔离环境 initialize 返回 Kind(TimedOut)，改用同版本原生程序。接入分流前真实交换出现新目标 ID。初次使用项目授权时原文预览暂停，按接口改用单版本阅读许可后复测。前两轮静态检查缺口见第 5、6 轮。

本轮限同一数据集的 Local 单线程、可重开直接祖先及已发布且可核对的本机主线。缺少逐版本授权、原生内容已变化或跨多层来源不能核实时暂停。离线测试删除外部副本，保留已绑定的本机仓库和配置。普通项目授权及业务 RPC 不开放显式原文。未验证项目批量收纳、正式 Sync、跨平台或用户验收。

第 7 轮仓库根目录 check:rust、build:rust、test:rust 均退出 0，默认 268 通过、0 失败、103 忽略，5 组零测试。定向扩展 8 通过、1 失败，退出 1。single_pack_versions 在 single.rs:987 的严格追加预览未返回 newThread。将分叉授权检查移至核实存在本机回备后，未回备目标沿用既有独占与未续写校验。修正差异 SHA-256 为 `72a873feacc40309485eb1159efeecb6ff484594281b32af45829a24bb0bf77c`，在 crates 运行 `cargo test --locked -p macaron-cli --test projects single_pack_versions -- --ignored --nocapture`，1 通过、0 失败、88 过滤。后续完整复验见第 8 轮。

## 8. 2026-12-28 侧边授权与旧版兼容

### 版本与验证条件

沿用第 7 轮 main、平台、版本、样本与隔离条件。相对 main 的 crates 差异 SHA-256 为 `8be78f78be874a689b12b06578b3c170f4469aa60fe411dbd9dec561a35d0829`。按新增或修改的非空行计算，生产 653 行，测试 537 行，分别比估算少 27 行和 183 行。合计 1190 行，另计文档。复用了已有的换机、旧版连续恢复、授权与损坏回执回归。

### 执行与复跑

复跑第 7 轮命令及逐项断言。[真实交换用例](../../../crates/macaron-cli/tests/sync/divergence.rs)另在 crates 下用 `cargo test --locked -p macaron-cli --test projects syn04_exchange -- --ignored --nocapture` 定向运行，1 通过、0 失败、88 过滤。只记录合成标记的命中与否。以下对照均以独立 CLI 进程重开配置，读取前后比对配置文件摘要。

### 逐项实测与读回

| 场景 | 独立改变的条件 | 预期和实测 |
|---|---|---|
| SYN-04-02、03 | 已保存 B1 和 B2，单独撤销 B1 阅读许可，再恢复 B2 | B1 读取退出 1，无 B1 正文。列表仅剩 B2，重新授予 B1 许可后列表恢复两条，未重复登记 |
| SYN-04-03、SEL-03 | 仅排除 B 的协调资格 | B1 固定版本读取退出 0，恢复固定 B2 仍列两版 |
| SYN-04-03、SEL-03 | 保留单版阅读许可，撤销设备授权 | 在线 B1 退出 1，旧快照恢复不返回侧边引用或恢复确认。再授权并移除外部副本后，读取、撤权后拒读、再授权读取依次退出 0、1、0。断源单独撤销阅读后退出 1 |
| SYN-02-02、SYN-04-05 | 同一组历史分别检查同设备追加顺序、跨设备分叉及本机当前轮次 | 复用顺序分组，原始摘要保留所有字段。跨设备仅在原文封印验证后规范化线程 ID 和继承定位字段，逐轮另验 OriginTurn 和祖先。原生读回只对照本机轮次，继承轮次由归档核对 |

### 复核范围

[接收登记](../../../crates/macaron-core/src/restore/succession.rs)和[依赖检查](../../../crates/macaron-core/src/restore/dependencies.rs)共用侧边类型校验、接收键和已重开的 manifest 摘要。严格追加与分叉复用 [lineage](../../../crates/macaron-core/src/sync/lineage.rs) 的判定，同设备仍需世代方向一致及严格前缀。断源阅读逐版核验登记、来源策略和阅读许可，不依赖仍可连接到原副本。第 7 轮限制继续适用。

第 8 轮根目录 pnpm check:rust、build:rust、test:rust 和第 7 轮列出的定向 test:extended 均退出 0。默认 268 通过、0 失败、103 忽略，5 组零测试。定向扩展 9 通过、0 失败，含旧版 single_pack_versions、回退换机 restore_chain 和新增 syn04_exchange。未执行完整扩展清单。

更新 Readiness 后 pnpm check:repo 退出 0，3575 个本地链接与格式检查通过，git diff --cached --check 通过。

## 9. 2026-12-28 祖先缺失和副本重放

### 版本与复验

首次自审基线 `f4141f2ea2501ac15821fb49730060a971bc574e`，HEAD `3c504c8b92cf4edd1b39be93bcc29b42561917e4`。静态审查后返回开发验证阶段。相对该 main 的返修 crates 差异 SHA-256 为 `2bed1c187d66cbef7d6331b4e8f6b5cc3cb2584c6dfed56728ba33518c48db20`。生产 666 行、测试 591 行，分别低于估算 14、129 行。环境、隔离、准备与命令同第 7～8 轮。

### 逐项实测

- SYN-04-05。第 5 轮直接构造 Fork 的缺失继承字段对照不能证明入口行为。本轮 [syn04_exchange](../../../crates/macaron-cli/tests/sync/divergence.rs) 在授权后、B1 首次收纳前分别拿走 A0 的单版本许可和发布完成定位记录，执行真实 restore。两次均退出 1，无确认，Macaron 文件摘要与官方 RPC 线程集合不变，baseline 仍缺失。逐次恢复原文件后双向收纳成功。已知存在本机继承记录但首轮无法定位时暂停。完全无继承标记且无任何交接记录时不能从内容反推身份。
- SYN-04-02～03。撤销外部副本的 B1 阅读许可后，改用默认仓库相同快照。预览退出 1，无确认或配置变化。回到原副本重新授权仍可读。A1 已收纳后重放 A0，预览 newThread=false，确认时因 B 目标已有续写退出 1。通过交接文件和官方 RPC 核实无新增或改写，保留原有主线保护。
- 同一版本定向 syn04_exchange 1 通过、88 过滤。根目录 pnpm check:rust、build:rust、test:rust、定向 test:extended 均退出 0。默认 268 通过、0 失败、103 忽略，5 组零测试。第 7 轮所列 9 项专项全部通过，覆盖回退换机、严格追加、业务 RPC 和双向分叉。其余限制同第 7 轮。

## 10. 2026-12-28 线程回备与同历史快照

对 `8923f93f1c336fec5270f6b028f804ed87daf5c4` 的静态复审结束后返回开发验证。相对第 9 轮同一 main 的 crates 差异 SHA-256 为 `ff8751e5410081f113d2ed2cedbd2c5c6fdb6de96407409e3b86d27aee9822c4`。生产 680 行，测试 664 行，较估算分别相差 0 和少 56 行。环境、隔离、准备、命令及验收限制同第 7～9 轮。

- SYN-02-02、SYN-04-05。在 [syn04_exchange](../../../crates/macaron-cli/tests/sync/divergence.rs) 中，C 已回备同项目其他线程，恢复 A0 后未续写目标。预期并实测 A1 仍可严格追加，确认后新旧目标不同，官方 thread/read 分别核实两个目标和无关线程。B 已发布目标，拿走 B1 完成记录后，新预览无确认，旧确认退出 1，交接文件与 RPC 列表不变，恢复记录后成功。为排除目标曾发布后移出，按设备目录核对历史清单，未测大型仓库耗时。
- SYN-04-01～03。B 仅新增另一会话得到 B3，目标历史与 B2 一致。两次恢复 B3 均保留 A 主线 ID 和原生线程集合，列表保持三个快照，断源后 B2、B3 分别读到 SIDE_B2，B1 不含该轮。内容复用沿用按内容寻址的接收存储，未计量磁盘空间。CLI 只保留 restore 操作确认及 offlineRead 授予或撤销，确认文案无分叉选择。恢复操作仍须明确确认，避免在预览撤权时写入。
- 定向测试前两次各 1 失败，先误用 thread/list 断言空目标可见，再误判已有许可时没有撤销选项。改为按 ID 读回和核对确认主题后 1 通过、88 过滤。pnpm check:rust、build:rust、test:rust 和第 7 轮定向 test:extended 均退出 0，默认 268 通过、0 失败、103 忽略、5 组零测试，9 项专项全部通过。

## 11. 2026-12-29 外部祖先副本

基线 `f4141f2ea2501ac15821fb49730060a971bc574e` 至 `a1ec447dbbaf132ccedba36f81dcd7a8d685d372` 的全量静态复审发现首次外部恢复后祖先误用默认仓库。退出审查后返修，12 月 28 日按第 7 轮环境、隔离和命令实测，29 日续办核对相对基线的 crates 差异 SHA-256 仍为 `d00b212d2533664882f7ebe32dd513619ccaef32cc5402cb4fad4b863f50e2ff`。原估算生产 680、测试 720 行，实际 701、682 行。生产多 21 行用于原交接回执、目录指纹和读前读后许可核验，不搜索其他副本。

- SYN-04-01～03/05、SYN-02-02。[syn04_exchange](../../../crates/macaron-cli/tests/sync/divergence.rs) 改由 B 经 --replica 恢复外部 A0。双端续写发布后，保留默认仓库相同快照，将外部目录换成同路径同内容的新目录。预期拒绝错误祖先。实测 A1 预览退出 1 无确认，旧确认退出 1，交接文件和官方 RPC 线程集合不变。恢复原目录后交换成功，逻辑 ID 仍为 A 原线程。移除外部副本后分别读回 B1、B2、B3 和 A1，重启后两端按各自主线 ID 续聊并以 thread/read 排除混入对方内容。
- 定向初跑及定位复跑各 1 失败，A1 无确认，原因是误查原生回执中不存在的 selection。改为从单版许可取得选版并核对实际祖先，定向 1 通过、88 过滤。pnpm check:rust、build:rust、test:rust 及第 7 轮 test:extended 均退出 0。默认 268 通过、0 失败、103 忽略、5 组零测试，专项 9 项全通过，含 RST-04-03 回退换机。第 10 轮默认 A0 交换证据对应上轮构建。正式 Sync、多来源和跨平台验收仍未覆盖。

## 12. 2026-12-29 显式纳入归档项目

基线同第 11 轮。静态复审至 `7f9bcc546d7832de923d105be3adaa2294df9500` 全部差异发现分叉入口固定使用普通恢复目的。结束审查后让计划、分叉检查、确认复核与接收共用归档选择，不改变来源与阅读许可。返修 crates 差异 SHA-256 为 `1bbc1752d727c0c9949a68142abda3a927eaba0b1d0519f623ee96900b9e3086`。生产 716 行、测试 735 行，较原估算 680/720 多 36/15 行，含第 11 轮祖先校验及本轮选择透传和归档正反例。

- SYN-04-01 入口兼容。沿用第 7 轮隔离环境及命令。[syn04_exchange](../../../crates/macaron-cli/tests/sync/divergence.rs) 初跑与定位复跑各 1 失败，已有交换项目无法取得归档确认，未到恢复断言。改用独立合成来源发布并归档，同数据集另一设备获来源授权后首次恢复。默认退出 1 且无确认，显式纳入后取得恢复和阅读两份确认，去掉 --include-archived 提交原答复退出 1。两次均独立比较接收端配置目录摘要、RPC 线程集合及仓库文件，未发生写入。保留该选项提交相同答复成功，关联 verified，官方 thread/read 核对 ID、目标项目及空原生轮次。
- 定向 1 通过、88 过滤。pnpm check:rust、build:rust、test:rust 退出 0，默认 268 通过、0 失败、103 忽略、5 组零测试。pnpm test:extended 在第 7 轮 9 项后追加 offline::restore::scope::archive_preserves_replica_grant，10 项全部通过，含外部 A0 和断源复验。未验证已交换项目的归档操作，正式验收限制同第 11 轮。

## 13. 2026-12-29 归档前回备的分叉

基线同第 11 轮。静态复审至 `ad112158268796eaf57b532c28556001523ebd27` 发现第 12 轮只覆盖首次恢复。退出复审后补齐同一数据集、来源设备和线程的直接祖先核验。返修 crates 差异 SHA-256 为 `b4243885a75d039073486525bb26e0cc909eb46526da785830580ac5e93f5450`。生产 720、测试 833 行，比原估算 680/720 多 40/113 行。本轮增加 4 行生产和 98 行测试用于限制同来源及验证完整交换。

- SYN-04-01～03/05。[syn04_exchange](../../../crates/macaron-cli/tests/sync/divergence.rs) 中 E 先恢复 A 的初版，独立续写并回备、取得本机单版许可。A 再续写发布并归档。E 从外部副本默认恢复退出 1，无确认。显式纳入后去掉选项提交答复仍退出 1，两次操作前后接收端文件摘要、RPC 线程集合、默认仓库和外部副本文件一致。保留选项提交后，目标仍为 E 原线程、逻辑 ID 仍为 A 原线程。删除外部副本后 CLI 读回 A 的续写，RPC 重开 E 读回本机续写，两边均无对方新增轮次。
- 环境、隔离与命令同第 12 轮。定向 1 通过、88 过滤。pnpm check:rust、build:rust、test:rust、test:extended 均退出 0，默认 268 通过、0 失败、103 忽略、5 组零测试，10 项专项全部通过。git diff --exit-code origin/main 核对 backup.rs 和 restore/chain.rs 无变化。Backup 仍用普通恢复目的核验继承，未向其传递 Restore 选择。源项目归档后再回备的能力未扩展、未验证，正式验收限制同第 11 轮。

## 14. 2026-12-29 首轮独审返修

基线 `f4141f2ea2501ac15821fb49730060a971bc574e`，首轮独审 HEAD `7470f707e0463b7b1259d26848ac5fb485b50879`。独审结束后返回开发验证，修复侧边完成时遗漏映射和正常撤权误报冻结。返修 crates 差异 SHA-256 为 `f4eff39aca2fcd74104c2346cfcf2b07ca3b16374428805c2b4bda9c00d54214`。生产 748 行、测试 912 行，较原估算 680/720 多 68/192 行。本轮增加 28/79 行，用于共用映射保存条件、核验侧边登记和补充两项回归。

- SYN-04-01～03/05。[syn04_exchange](../../../crates/macaron-cli/tests/sync/divergence.rs) 在 A 首次显式映射接收 B1 前核实拒绝后无 roots 文件。预览后用普通文件阻断 received 目录，确认退出 1，仍无映射。解除阻断后恢复 B1，独立读取唯一 roots 文件的 pairs 与返回 mappings 一致。新 CLI 省略 --map 恢复 B2 并重复，均核实 previousMappings、映射文件字节、目标和逻辑 ID 不变，列表包含 B1 和 B2。
- 正常在线、断源撤销 B1 阅读均返回 readGranted=false、frozen=false，独立读取被拒。重新授权后破坏 side 登记仍可撤权，返回 readGranted=false、frozen=true，恢复登记原件后仍不可读。撤权核对接收槽、清单和登记，不以原生 ready 文件判定侧边成功。
- 环境、隔离与命令同第 12 轮。定向首跑误读目录失败 1 次，改为筛选映射文件。随后运行及定位复跑各失败 1 次，映射生效使在线确认首项变为 restore，改按 offlineRead 主题选取撤权确认。最终定向 1 通过、88 过滤。pnpm check:rust、build:rust、test:rust、test:extended 均退出 0，默认 268 通过、0 失败、103 忽略、5 组零测试，10 项专项全部通过。范围限制同第 13 轮。

## 15. 2026-12-29 残留登记撤权

第 14 轮基线不变。静态复审 `7470f70..3713790` 发现仅剩 scope 的登记撤权误报正常。结束复审后补核残留文件，返修 crates 差异 SHA-256 为 `25085b22319ab4843f27175457a3732d7d24f7518507b0150a32436558ce25cb`。生产 751、测试 925 行，较原估算 680/720 多 71/205 行，本轮增加 3/13 行。

- SYN-04-03/05。[syn04_exchange](../../../crates/macaron-cli/tests/sync/divergence.rs) 分别破坏 side 内容、移除登记主体并保留 scope。两次在线撤权均返回 readGranted=false 和 frozen=true，断言读取退出 1、再恢复预览冻结且配置文件摘要不变，恢复登记原件后仍拒读。第 14 轮正常在线、断源撤权和映射复用同步复验。
- 首次定向 1 失败，重建登记原件后未恢复私有权限，后续仅出现撤权选项。恢复 0600 后定向 1 通过、88 过滤。环境、隔离和命令同第 12 轮，pnpm check:rust、build:rust、test:rust、test:extended 均退出 0，默认 268 通过、0 失败、103 忽略、5 组零测试，10 项专项全部通过。限制同第 13 轮。

## 16. 2026-12-29 整合共享读取路径

首轮独审返修静态复审覆盖 `7470f70..866500f`，第 14～15 轮两项修复通过。随后在原分支整合 #91，基线更新为 `03d22424b25f079721818876dee939b483d28547`。相对此 main 的 crates 差异 SHA-256 为 `7f00ebff83fb6899175542da5c28b8f292fd365887e712d48ed436d1e571c8b8`，生产 751、测试 925 行，偏差同第 15 轮。核对 [QRY-03 证据](QRY-03-VERIFICATION.md) 与新 main 一致，Readiness 与证据索引仅 SYN-04 行有差异。

- SYN-02-02、SYN-04-01～03/05、RST-04-03。沿用第 12 轮环境、隔离和命令，pnpm test:extended 在原 10 项后追加 offline::restore::qry03::archived_sources、offline::restore::qry03::fixed_without_unrelated_source、offline::restore::qry03::both_devices。pnpm check:rust、build:rust、test:rust 及上述专项均退出 0。默认 272 通过、0 失败、108 忽略、5 组零测试，专项 13 通过、0 失败。
- 整合后复跑第 14～15 轮映射文件读回、无映射参数重复恢复、拒写与撤权状态对照，保留第 7～13 轮双向交换、断源逐版读回和重启续聊断言。共享读取路径补验归档来源、固定版本与双设备读取。未跑其余专项、全量 CI、正式 Sync、跨平台验收或归档后回备。

## 17. 2026-12-29 断源且登记主体缺失

第 16 轮基线不变，静态复审至 `055b106d715c344c8e59d163949729dbb365f5a3` 后补验两种异常叠加。返修 crates 差异 SHA-256 为 `151f043112202911e4dc8330e3af0eedddfa5e0122f102326d46aeae0dafa3c4`。生产 755、测试 932 行，较原估算 680/720 多 75/212 行，本轮增加 4/7 行。

- SYN-04-03/05。[syn04_exchange](../../../crates/macaron-cli/tests/sync/divergence.rs) 删除 B1 登记主体、保留 scope，并移走外部副本。仅在撤权入口核对原许可路径和 scope 的版本、线程。实测撤权成功，readGranted=false、frozen=true。放回副本后读取退出 1，恢复预览冻结且文件摘要不变。再还原私有登记原件仍拒读。正常在线与断源撤权、映射保存及省略映射重放同步复验。
- 环境、隔离、命令及限制同第 16 轮。初版定向 1 通过、93 过滤。进一步限定仅登记主体缺失时启用该判断后，pnpm check:rust、build:rust、test:rust、test:extended 退出 0，默认 272 通过、0 失败、108 忽略、5 组零测试，13 项专项全部通过。

## 18. 2026-12-29 断源且登记截断

第 16 轮基线不变，静态复审至 `6eeeb739408d2b078754f181345c144c4698383d` 后补验登记主体存在但不可解析的情况。返修 crates 差异 SHA-256 为 `82fa7a7c1c312b76b0a1f01bf8f4114754db60861fd68b8a33d11e06af77048e`。生产 754、测试 934 行，较原估算 680/720 多 74/214 行。

- SYN-04-03/05。仅撤权时，原副本缺失且原许可路径和 scope 绑定版本、线程均吻合，不再要求登记主体也缺失。[syn04_exchange](../../../crates/macaron-cli/tests/sync/divergence.rs) 将登记截断至一个左花括号并移走副本，撤权返回 readGranted=false、frozen=true。还原副本后读被拒，预览冻结且配置摘要不变，再还原登记原件仍拒读。同步复验第 14～17 轮映射和撤权对照。
- 环境、隔离、命令及限制同第 16 轮。pnpm check:rust、build:rust、test:rust、test:extended 退出 0，默认 272 通过、0 失败、108 忽略、5 组零测试，13 项专项全部通过。

## 19. 2026-12-29 独立撤销原许可

第 16 轮基线不变，静态复审至 `3d8876a4347fb6648314a1db0612b526d3d5ae99` 后将撤权身份与交接状态分开核验。返修 crates 差异 SHA-256 为 `069e15cf73798b6b4aaba89e69d33ed5eca698478a700ba51aeaf19ea098a103`。生产 768、测试 961 行，较原估算 680/720 多 88/241 行。本轮增加 14/27 行，覆盖接收清单旁证和仅授权对照。

- SYN-04-03/05。仅撤权按本机原许可路径、完整选版证明（含数据集、设备和版本）、线程及当前撤权绑定核对。确认摘要绑定整份许可与操作世代。未更改读取或恢复授权。主体缺失时，残留交接文件或连续接收槽中同一证明和线程的清单可证明结果待核。没有证据不能推断曾交接，所有旁证同时丢失无法识别。
- [syn04_exchange](../../../crates/macaron-cli/tests/sync/divergence.rs) 移走外部副本并删除 B1 主体与 scope，保留接收内容。撤权返回 readGranted=false、frozen=true。放回副本后读取退出 1，恢复预览冻结且文件摘要不变，再还原登记与 scope 仍拒读。仅授权未交接的 A1 撤权返回 readGranted=false、frozen=false。正常侧边在线及断源、主体损坏、截断和残留 scope 均同步复验。
- 环境、隔离、命令及限制同第 16 轮。补仅授权对照前定向 1 通过、93 过滤。最终 pnpm check:rust、build:rust、test:rust、test:extended 退出 0，默认 272 通过、0 失败、108 忽略、5 组零测试，13 项专项全部通过。正式 Sync、多来源、跨平台验收和归档后回备未验证。

## 20. 2026-12-29 接收槽缺口与原生回执

第 16 轮基线不变，静态复审至 `8e92f4312b98b4362e02e18e22d7c35945a88dc1` 后复用原生 receipt 校验，按文件名摘要格式和内容一致的同系列登记数限定槽核对次数。跳过缺口，只有完整证明与线程匹配才算交接旁证。系列登记本身缺失可能使范围不足，不能据此认定后续版本不存在。crates 差异 SHA-256 为 `5482df962c2c1144d583194f513f9ab544bd8c04466b5ecdd760503bb1386b31`。生产 802、测试 1032 行，较原估算多 122/312 行，本轮增加 34/71 行。

- SYN-04-03/05。[syn04_exchange](../../../crates/macaron-cli/tests/sync/divergence.rs) 断源后分别删除 B1 接收清单及 B2 主体和 scope、删除 B 端 A0 的 handed。撤销 B2 和 A0 均返回 frozen=true、readGranted=false。放回副本后 B2 预览冻结，A0 预览 newThread=false 且未补 handed，配置摘要均不变。还原全部原件后两项独立读取仍退出 1。
- 初版定向 1 通过。加强读回后两次各失败 1 项，先未在第二组前重新断源，再误将原生未完成交接预览等同侧边冻结。保留原生确认机制，改查撤权冻结、预览不建目标和无写入。最终定向 1 通过、93 过滤。环境、隔离、命令和限制同第 16 轮，pnpm check:rust、build:rust、test:rust、test:extended 退出 0，默认 272 通过、0 失败、108 忽略、5 组零测试，13 项专项全部通过。

## 21. 2026-12-29 整合首次同步

原分支整合 #92，基线 `cc914d2541eb0e2bc6dfb6b9d5edaadbec6cda54`。相对新 main 的 crates 差异 SHA-256 为 `da9ecfd9ee13fd56ac9067a5b088441b048f1e9a9a015ef6ebafdf4a263671fa`，生产 802、测试 1032 行，较 680/720 多 122/312 行。保留 [SYN-01 证据](SYN-01-VERIFICATION.md) 与索引。指定快照仍按原版核验，不替换为其他快照。

- SYN-02-02、SYN-04-01～03/05、RST-04-03。环境、隔离及命令同第 16 轮，pnpm test:extended 在 13 项后追加 offline::restore::sel03::syn01_pairs、offline::restore::sel03::syn01_rpc、offline::restore::sel03::syn01_missing_and_restore、offline::restore::sel03::syn01_masked_and_revoked。pnpm check:rust、build:rust、test:rust 与上述专项均退出 0，默认 272 通过、0 失败、120 忽略、5 组零测试，17 项专项通过、0 失败。
- 复验同版原文、业务 RPC、来源缺失与撤权，重跑双端主线重启续聊、断源逐版读回、回退换机和第 14～20 轮映射、回执及撤权断言。系列登记缺失限制同第 20 轮。未覆盖分叉主线最新仅有遮盖时另选原文、归档后回备、正式 Sync、多来源及跨平台验收。

## 22. 2026-12-29 整合多来源候选

第 21 轮独审通过的 `ef8a4fabda9467597da95d18c1951784a32b0131` 整合 #93，基线更新至 `d4fa7ecc7839022f207f75ab19a60706284f7a8c`。Readiness 相邻行冲突分别保留双方最新记录，[SYN-03 证据](SYN-03-VERIFICATION.md) 与 main 一致。相对新 main 的 crates 差异 SHA-256 仍为 `da9ecfd9ee13fd56ac9067a5b088441b048f1e9a9a015ef6ebafdf4a263671fa`。生产 802、测试 1032 行，偏差同第 21 轮。

- SYN-02-02、SYN-04-01～03/05、RST-04-03。隔离环境和命令同第 21 轮，在 pnpm test:extended 的 17 项后追加 offline::restore::sel03::syn03::versions、offline::restore::sel03::syn03::projects、offline::restore::sel03::syn03::partial_batch 和 offline::restore::sel03::syn03::missing_companion。pnpm check:rust、build:rust、test:rust 与上述专项均退出 0，默认 272 通过、0 失败、124 忽略、5 组零测试，21 项专项全部通过。
- 来源解析与发布成员核验变化后，复验候选版本、项目、部分批次和配对缺失，重跑来源撤权、同版原文、RPC、双端分叉、重启续聊、断源逐版读取、映射和损坏登记对照。仅验证候选预览及已有 Restore 路径，未覆盖多来源选主执行、正式 Sync、归档后回备或跨平台验收。系列登记缺失限制同第 20 轮。
