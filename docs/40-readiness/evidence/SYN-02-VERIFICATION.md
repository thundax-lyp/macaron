# SYN-02 双方协调结果验证证据

[需求](../../10-requirements/REQ-SYNC.md#req-syn-02) · [分册](../READINESS-SYNC.md#syn-02) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-syn-02-06"></a>

## SYN-02-06 同步会话归档状态

| 现行需求号 | 旧样本号 | 适用条件 | 开发状态 | 验证状态 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|---|---|---|
| [SYN-02-06](../../10-requirements/REQ-SYNC.md#syn-02-06) | [TEST-25](../READINESS-PROJECT.md#test-25) | macOS Local CLI | 已实现 | 已有实测 | — | [双向归档与解档](#archive-local)、[成员隔离复验](#archive-siblings)、[独立备份复验](#archive-verified-backup)及[连续切换复验](#archive-repeated-backup)、[主线整合复验](#archive-main-135) | Linux、两台实体设备和正式验收待验证 |

<a id="archive-local"></a>

### 2026-12-31 Local 开发验证

#### 版本与验证条件

- 基线 `0e25183cfa1dfdb340cd872860f0b9752edfdf70`，本轮 Rust 差异 `git diff crates | shasum -a 256` 为 `01b3535d06bedb86c4c77a655d5c3515ad78904d46f89aedebb4bccf3b8225da`。入口为 [Sync](../../../crates/macaron-core/src/sync/sources/first.rs) 和 [CLI 样本](../../../crates/macaron-cli/tests/sync/initial.rs)。
- macOS 26.5.1 arm64，pnpm 12.15.0，Debug CLI，LA03_CODEX 指向官方 Codex 0.180.0。每套 A、B 分开临时 HOME、CODEX_HOME、项目根和本机配置。只共享本套 Local 测试仓库。stdio 使用实验能力查询项目及交接，合成模型使用回环临时端口。无真实账户、用户会话或实际模型。
- A 创建一轮合成对话，B 接收为不同原生 ID 的零轮目标。双方互相授权。按逻辑 ID 重开 identity 引用，校验对象摘要、映射、共同版本及独立归档记录。按原生 ID 读取 thread/read、双列表和 B 的关联。对照初始轮次、内容、项目 ID、项目归档字段及 metadata。

#### 执行与复跑

在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- --ignored initial:: --test-threads=1`，单独定位时改用 initial_archive。样本结束由 Temp 回收。执行 `sync --project <本机同步ID>`，按提示分别确认接收、原文发布和原生状态写入。确认前和字段写完待发布时退出 1，整体核实后退出 0。字段应用不发布消息。对端有追加时只核对字段，历史协调另判。

| TEST-25 断言 | 预期与实际读回 | 判定 |
|---|---|---|
| 隔离宿主探查 | 先用 thread/start、thread/inject_items 和 thread/attachment/add 构造零轮关联。thread/read 未给出归档字段。普通与归档列表按 ID 查询先为 0/0，归档后 0/1，解档后 0/0。thread/attachmentOwner/list 在相同 ID 上依次读回 false、true、false。先前一轮进程未退出时收到 active writer，等待退出后重新隔离执行。 | 不用缺席推断解档 |
| initial_archive 双向切换 | 两端轮流发起归档、解档，接收端确认后重新连接读回。A 双列表命中预期状态，B 唯一 owner 与逻辑映射匹配。原生轮次始终为 1、0，消息及项目标记与初始值一致。字段写后基线前五项不变，独立布尔值随状态切换。 | 符合预期 |
| 重试及保护 | 重放确认未再次返回 archiveVerified，重复 Sync 的 baselineAdvanced=false，仓库逐文件相同，基线和原生状态不变。B 在 A 再次观察前连续接收归档又解档，A 依据中间版本核实解档。取消后旧确认被拒，改名后原确认返回 dependencyReview，基线不动。 | 符合预期 |
| 回执不明 | [Provider](../../../crates/macaron-core/src/provider/mod.rs) 的 archive_requires_a_bound_receipt_without_replay 分别模拟断流、解档返回其他 ID 和空值，均未确认成功。每例初始化后仅一条写请求。 | 模拟 RPC，未在真实进程注入断流 |
| initial_archive_append 同步时对端续写 | 两端交换角色。在目标收到归档问题后用本机合成模型追加一轮，旧确认返回 archiveChanged，基线不变。重新确认归档、解档各一次，宿主列表按原生 ID 命中相应状态，thread/read 仍含新增文本，字段记录更新，消息版本引用不动。 | 符合预期 |

#### 修复与复验

- 初版归档正向各轮为单例。首次在交接来源换版时被 dependencyReview 阻断。保留经核实的原始交接版本后，写后核对因项目 recencyAt 更新而失败。诊断复跑确认只有 recencyAt 变化，消息摘要一致。改为独立核对状态和项目其他字段。期间一次诊断插入位置错误导致编译失败，修复后双向切换和补充读取各复跑 1 项通过。加入单独写入确认、取消和旧确认失效后再跑 1 项通过。
- 首次扩大至 initial:: 为 11 通过、6 失败、99 过滤。三项 initial_union 系列在未变重试时错误新增基线，改为复用未变化的活动原文依据。复跑 14 通过、3 失败、99 过滤。另三项 initial_join_publication_probe、initial_masked_and_revoked、initial_unknown_before_receive 在 [initial.rs](../../../crates/macaron-cli/tests/sync/initial.rs) 第 52、974、1109 行的本机目录与存储联合不变断言失败。单独在干净派发基线运行同一命令并将过滤器改为这三个名称，0 通过、3 失败、112 过滤，均在相同行失败。基线也会写最近任务摘要，联合断言未区分具体差异，根因未定。未改这些断言，不能据此判整个首次同步通过。
- 追加样本首轮 1 失败，交接目标已有轮次时按未列出的零轮目标复核，被 dependencyReview 拒绝。改为只在归档字段路径使用项目双向分页已核实的目标。归档两例复跑 2 通过、115 过滤。补解档后追加单例 1 通过、116 过滤。普通 Restore 仍要求零轮、未归档且关联唯一。
- Rust 新增生产 439 行、测试 302 行，分别较初估增加 149、52 行，共增加 201 行。包含校验唯一 owner 与载荷、绑定明确写入确认、独立条件更新字段、追溯错过的中间状态，以及双向续写时的确认失效和消息保护。未增加消息接收或项目选择逻辑。

#### 候选结果与限制

- 根目录 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 均退出 0。默认 Rust 输出 28 组汇总（含子进程），共 286 通过、0 失败、132 忽略。零项为 CLI main、Web Server lib 和四个 crate 的文档测试。另有提交前搜索边界专项 1 项通过。
- 最终 initial:: 宿主专项退出 101，15 通过、3 失败、99 过滤。两项归档和三项首次汇合均通过。失败仍为上述基线复现的三项，未据此宣称整组通过。仅在本次开发验证范围报告，未做两台 PC、Linux、真实续聊、全量扩展清单和正式验收。当前 main 保护要求 check，审批人数 0，未运行 PR CI。

<a id="archive-siblings"></a>

### 2026-12-31 TEST-25 成员隔离复验

沿用[首轮](#archive-local)的基线、环境、命令和隔离条件。首轮提交 `abde82c1e2dba89719a493a1ac584b8f76476016` 静态核对发现两项组合缺口。返修版 `git diff 0e25183cfa1dfdb340cd872860f0b9752edfdf70 -- crates | shasum -a 256` 为 `548a1c1b7a208d118ab45c26dc84720f87204e6bc6086ec21b519f6414376b8d`。

| 场景 | 首次失败及修复 | 复验和独立读回 |
|---|---|---|
| initial_archive_new_peer_member | A 同批发布 T 归档和新增 C。B 先前丢失 T 的交接版本，返回 dependencyReview。现保留已核实的交接版本，先核对已有成员的字段，再单独走接收确认。 | B 收到 archiveConfirmation，仅确认 T。重开 B 的 T 关联，唯一 owner 已归档。B 的创建记录仍为 1，未自动接收 C。 |
| initial_archive_new_local_backup | 首轮样本在来源发布前即让另一端出现新会话，无法取得预期原文确认。改为 B 先发布 T 归档，A 在接收之前新增 C 并独立原文备份，复现 archiveUnknown。仅比较业务标签仍失败，标签含项目覆盖范围。现逐版本核验 T 的原文、历史、资源、元数据和路径。 | A 确认后在归档列表命中 T，C 仍在活动列表。两种组合均经 thread/read 核对 T 的原有一轮与交接端零轮。重开 identity 后字段为 true，基线前五项不动，Local 仓库逐文件相同。 |

两项定向首跑 0 通过、2 失败，调整本机备份样本单跑 1 失败，首次修复后 1 通过、1 失败，补齐连续性核验后 2 通过。新增生产 508 行、测试 360 行，相对初估增加 218、110 行，新增部分覆盖字段与新增接收的独立处理、逐版校验和两个组合反例。

根目录四项命令均退出 0。Rust 汇总 28 组，286 通过、0 失败、134 忽略，6 个零项目标同首轮，提交前专项 1 通过。initial:: 最终复验 17 通过、3 失败、99 过滤，退出 101。四项归档及三项汇合均通过。三项失败与首轮及派发基线的断言位置一致。其余限制沿用首轮，未做正式验收。

<a id="archive-verified-backup"></a>

### 2026-12-31 TEST-25 已核实归档进入独立备份后解档

沿用[首轮](#archive-local)隔离环境与命令。返修起点 `d6db806da0f0fbbe2d7aa60fc21bcb77099703ee`，被测 Rust 差异 `git diff 0e25183cfa1dfdb340cd872860f0b9752edfdf70 -- crates | shasum -a 256` 为 `0b7d091c0d973fc78e89bbfb8bde298808eb30a3c2c7a5a08943734c61359526`。在 crates/ 用 `cargo test --locked -p macaron-cli --test projects -- --ignored initial_archive_verified_backup --test-threads=1` 定位。

- 正向样本中 B 先归档并确认原文发布，A 确认归档后只更新字段。A 不执行整体 Sync，改用 `backup --project <本机同步ID> --redaction original` 确认发布。独立读取 A 最新项目版本，已与共同记录不同，字段仍为 true。B 解档并确认发布，A 再确认解档。
- 首跑和加阶段标记的诊断各 1 失败。B 未识别 A 最新备份已采用 B 发布的归档状态，发布解档时退出 1。将获准且核实的当前版本一并纳入已采用状态判断后，复跑 1 失败，A 返回 archiveUnknown。连续版本比较只允许从旧值转到已核实且无待发送记录的字段值，保持历史与内嵌资源摘要、其他会话元数据及路径核验。修复后定向 1 通过、119 过滤。
- 写后两次均返回 archiveVerified，archiveBaselineAdvanced=true。按逻辑 ID 重开基线，前五项和原消息版本未变，独立字段由 true 变为 false。A 双列表、B 唯一 owner 与原生 ID 一致。两端 thread/read 的消息、项目 ID 以及 project/list 的归档字段与 metadata 和初始对照一致。A 解档后独立备份仍为原最新版本，仓库逐文件未变。
- 反向再由 B 归档发布，A 经 thread/name/set 改名并独立备份。Sync 退出 1，noCommonVersion，无确认问题。基线与仓库逐文件对照不变，A 仍活动且 thread/read 保留本机新名称及原消息。此例验证整体入口的元数据保护。

最终复跑进一步要求重放旧确认返回 archiveChanged 且基线不变。根目录四项命令均退出 0，Rust 汇总 28 组、286 通过、0 失败、135 忽略，6 个零项目标同首轮，提交前专项 1 通过。initial:: 退出 101，18 通过、3 失败、99 过滤。五项归档通过，三项失败仍是首轮派发基线复现的第 52、974、1109 行断言。整组未通过。未合入并行主线变更，未验证整合结果，未做正式验收。相对派发基线累计新增生产 524 行、测试 416 行，本轮净增 16、56 行，覆盖字段确认与独立备份顺序、改名拒绝及重试。

<a id="archive-repeated-backup"></a>

### 2026-12-31 TEST-25 连续切换与独立备份

沿用[首轮](#archive-local)的 macOS Local 隔离环境与[独立备份复验](#archive-verified-backup)的定向命令。上一轮 `5812491615b9d9e9463e24abbb24c3249ba95ec8` 只支持一次状态转换。扩展 initial_archive_verified_backup 后定向 1 失败、119 过滤，第三次归档返回 archiveUnknown，开发状态据此判为部分实现。修复后定向 1 通过、119 过滤。被测版本按 `git diff 0e25183cfa1dfdb340cd872860f0b9752edfdf70 -- crates | shasum -a 256` 定位，摘要为 `bc866f5fbee4986d4f497c512cbf0c3723e681f45faed324aac2f6938a15a9dc`。

每次原生写入经新连接核实后，字段记录保留本次写前已核对的本机版本及上条记录的对象引用。后续独立备份必须逐版符合已确认值。较早版本仍逐版核对原文资格、消息、其他元数据、资源与路径。待发送记录不能用作已核实转换的依据。

| 操作与对照 | 原生读回与结果 | 字段及版本读回 |
|---|---|---|
| B 依次归档、解档、归档、解档并分别发布。A 每轮只确认字段并独立原文 Backup，不通过整体 Sync 推进消息版本 | A 每轮退出 1，archiveVerified 且 archiveBaselineAdvanced=true。重连后 A 按 ID 查双列表，B 按映射核对唯一 owner，依次为 true、false、true、false。thread/read 仍为原一轮与零轮，项目 ID、归档标记及 metadata 保持初态 | 每轮逻辑 ID 和映射不变，基线前五项不动。逐轮按引用重开上条记录，摘要和内容一致。字段写入前后 Local 仓库逐文件不变，旧确认返回 archiveChanged。四次独立备份分别生成不同的最新版本，不修改已核实字段记录 |
| A 直接经原生 RPC 归档、解档，各独立备份一次，均未通过 Sync 确认。B 再发布归档 | A 退出 1，archiveUnknown，无确认问题，仍活动。首尾状态相同没有掩盖未核实的中间变化 | 两次独立备份均推进项目版本且不改字段记录。拒绝前后仓库逐文件一致，基线不变。再改名备份仍返回 noCommonVersion，保留本机名称及原消息 |

据上述复验，本项开发状态恢复为已实现，验证状态为已有实测，正式验收仍为 —。相对派发基线累计新增生产 546 行、测试 447 行，本轮净增 22、31 行，覆盖已核实版本定位、上条记录读回、多次切换及未核实中间状态。

根目录四项命令均退出 0，Rust 汇总 28 组、286 通过、0 失败、135 忽略，6 个零项目标同首轮，提交前专项 1 通过。initial:: 退出 101，18 通过、3 失败、99 过滤。五项归档通过，三项失败仍为派发基线复现的第 52、974、1109 行断言。宿主专项整体未通过。未合入并行主线变化，未验证整合结果，未做正式验收。

<a id="archive-main-135"></a>

### TEST-25 主线整合与最近任务记录

沿用[首轮](#archive-local)隔离环境及四项根目录命令。候选 7f995d2 整合 90452da 后的 bbc3f61a54f0f1217280a86ab15096d39dbdd457 和再整合 9eaf758d0fc49653438993c9c71a55b7c9c6f749 后的版本均通过四项检查。后者被测差异 `git diff 9eaf758d0fc49653438993c9c71a55b7c9c6f749 -- crates | shasum -a 256` 为 `fda418949fdb54a9ae8c19de530188f00e963bd4b7944d36d0adfa6dab988c2d`。两版 Rust 各 28 组、286 通过、0 失败、138 忽略、6 个零项目标，提交前专项各 1 通过。

两版五项归档均通过。沿用连续备份轮次的正反样本与独立读回。新增预期及实测一致，分别从两端经官方 RPC 读回切换结果，消息、项目标记及逻辑映射保持，核实后推进字段记录。离线 status 在归档询问时保留原 lastResult，实际写入后记录 sync、success=false，lastSyncAt 保持上次成功时间。重放旧确认不改该结果或字段记录。

在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- --ignored initial:: --test-threads=1`，首版 20 通过、2 失败、101 过滤，另将过滤条件换为 recent::，2 通过、121 过滤。

再整合版合并过滤条件 `--ignored initial:: recent:: --test-threads=1`，22 通过、2 失败、99 过滤。两版 initial_join_publication_probe 已通过，initial_masked_and_revoked、initial_unknown_before_receive 仍在 initial.rs 第 1193、1328 行状态不变断言失败，派发基线有同类失败，根因未定，宿主整组未通过。相对 9eaf758 新增生产 548 行、测试 455 行，超出原预算 258、205 行，整合新增 2、8 行用于写入记录与离线读回。SYN-02-06 已实现，已有 macOS Local 实测，正式验收 —。未覆盖 Linux、实体双机及真实进程断流。

#### 回流预演返修

59a1553 静态自审发现原始端回流预演漏计归档值。返修后仅字段协调排除归档，预演用已核验原始内容及对端归档状态。沿用本轮环境和 9eaf758 差异命令，摘要 `7875a6f62bb98ffdabd335afd90ff7c814eec919f2589ac0861544e037bfb7d1`。测试参数类型错误首次编译未执行，修正后单筛 initial_archive_verified_backup 通过 1、过滤 122，组合筛选 initial_archive initial_roundtrip 通过 6、过滤 117。初始活动及四轮切换各自备份后一致时，原始端 diff 与 SyncPreview 均为 unchanged，对端单改时分别为 unknown、pause。逐次核对逻辑 ID、两端最新设备和快照、仓库文件及两端基线，预演无写入。根目录四项检查通过，Rust 28 组、286 通过、138 忽略、6 个零项目标，提交前专项 1 通过。未重跑其余宿主用例，保留上轮两项失败。

#### 整合指定缺失会话恢复

13dda8a 整合 a8e68feb7de107b31fd8f88bf2d0f036990dbf03，保留恢复筛选与缺失暂停的快照标识。沿用本轮环境，`git diff a8e68feb7de107b31fd8f88bf2d0f036990dbf03 -- crates | shasum -a 256` 为 `3f5d812adc16735d88552d1b07c34a1c31f289834eb113444e9432e98ccebfa4`。四项根目录命令通过，Rust 28 组、286 通过、0 失败、138 忽略、6 个零项目标，提交前专项 1 通过。在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- --ignored initial_archive initial_roundtrip initial_missing_and_restore --test-threads=1`，7 通过、0 失败、116 过滤。五项归档、回流预演及最近任务读回与上轮一致，往返及指定缺失恢复均通过。未重跑其余宿主专项，不消除上轮两项失败。相对 a8e68fe 新增生产 569 行、测试 480 行，分别比原预算多 279、230 行，较首次整合多 21、25 行用于预演摘要、缺失快照与双端版本断言。开发、验证和正式验收三列维持已实现、已有实测、—。

#### 指定恢复与待解档并存

e75c1a7 静态自审发现指定缺项 X 仍可能询问修改 Y。返修沿用上一轮环境与命令，Rust 差异摘要 `25f274880af3754fa44234777dca6b3b33e42655a00ef57b0e839805c0ca539f`。扩展 initial_archive_new_local_backup，定向 1 通过、122 过滤。A 已核实 Y 归档，B 接收 X 后解档 Y 并发布，A 原生删除 X。预期和实测均为指定恢复仅给出 X 恢复选择，快照与 B 最新版本一致，A 原生列表 Y 仍归档、Y 字段记录及仓库不变。随后普通 Sync 确认解档，返回 archiveVerified，独立读回 Y 活动且字段为 false。

四项根目录命令通过，Rust 28 组、286 通过、0 失败、138 忽略、6 个零项目标，提交前专项 1 通过。上轮七项组合复跑 7 通过、116 过滤，未重跑其余宿主专项，保留两项历史失败。累计生产 574 行、测试 515 行，比原预算多 284、265 行，本轮新增净额 5、35 行。三列判定及未覆盖范围不变。

<a id="evidence-syn-02-04"></a>

## SYN-02-04 单方增量

| 现行需求号 | 旧样本号 | 适用条件 | 开发状态 | 验证状态 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|---|---|---|
| [SYN-02-04](../../10-requirements/REQ-SYNC.md#syn-02-04) | TEST-16 | macOS Local CLI | 已实现 | 已有实测 | — | [本轮严格续写](#increment-handoff)、[初测](#increment-red)、[定位](#increment-diagnosis)、[开发验证](#increment-local)、[返修复验](#increment-retry)、[#120 整合](#increment-integration)、[基线恢复](#increment-recovery)、[回传后恢复](#increment-echo)、[交错恢复](#increment-prefix)、[交接及多成员恢复](#increment-pending)、[交接目标追加](#increment-target)、[跨成员与 #123 整合](#increment-union)、[精简及 #124 复验](#increment-compact)、[#125 整合](#increment-125)、[中断后新增成员](#increment-deferred)、[接管复验](#increment-final)、[本机新增成员与原成员变更](#increment-local-add)、[同批首次发布成员恢复](#increment-batch)、[提前回传与 #128 整合失败](#increment-early)、[正式失败与未授权隔离复验](#increment-formal)、[#129 分项交付](#increment-parts)、[多成员中断恢复与缺项补回](#increment-member-repair)、[部分恢复摘要复验](#increment-partial-summary)、[待接收与暂缓摘要](#increment-deferred-summary)、[归档待办](#increment-archive-pending) | 双机共享挂载、真实模型及跨平台验收待补 |

以下至「#129 整合后的分项交付」保留原分支 `63bd668861347a8e00439cd5418002678d7fd1f0` 的历史轮次及失败。原分支未整体合入，历史结果不能用于判定本次交付。当前边界与结论见[本轮](#increment-handoff)。

<a id="increment-red"></a>

### 2026-12-30 开发初测

#### 版本与验证条件

基线 `d2e0a107539c023d99d674d8a7a0d9f15e5ab22f` 加 [sync_increment 初版](../../../crates/macaron-cli/tests/sync/initial.rs)，未接入增量逻辑。macOS 26.5.1 arm64，Codex CLI 0.180.0 App Server stdio。A、B 各用临时 HOME、CODEX_HOME 和项目根，共享合成 Local 存储。模型响应使用本机测试夹具，仅测开发路径，不证明实际模型续聊。

#### 执行与复跑

在 crates/ 指定 LA03_CODEX 为上述原生程序，执行 `cargo test -p macaron-cli --test projects sync_increment -- --ignored --nocapture`。预期 A1 首发、B 接收并发布，随后 B1、A2 各回传一次。每次运行新建隔离样本。

#### 逐项实测

运行 1，失败 1，过滤 107，退出 101。首次接收的 prepared 断言与 Macaron 创建回执读回通过，后续提取确认项时在 fixtures/offline.rs 第 27 行遇到 `Option::unwrap()` 空值。未定位具体确认阶段，不能据此判定失败原因。未完成双向历史及重试独立读回，未运行正式验收。

<a id="increment-diagnosis"></a>

### 2026-12-30 正式入口定位与复跑

沿用[初测](#increment-red)环境和命令。接入正式 Sync 后单项复跑 1 项失败，加入旧计划反例后 2 项均失败，退出 101。把确认项缺失改成带阶段的断言，2 项均定位到 B1 发布前的 `dependencyReview`，退出 101。增加临时阶段标记后双项和单项分别失败 2、1 项，退出 101。未记录原文。B 的续写目标经 thread/read 可见 1 轮，工作目录匹配，名称和标题为空。投影沿用未列出线程的读取方式，采集层拒绝返回非空历史。

改用已列出的项目成员校验续写目标，保留原有零轮回执校验。重新构建 CLI 后以原测试二进制运行 `sync_increment --ignored --nocapture`，2 项通过。移除标记并增加对端回传后双方各重试，原 Cargo 命令 2 项通过。另以 projects 测试目标执行 initial_roundtrip、initial_rename、initial_partial_retry、initial_masked_and_revoked，4 项通过。以上为中间工作区定位记录，交付判定以下轮为准。

<a id="increment-local"></a>

### 2026-12-30 Local 条件写入与双向重试

#### 版本与验证条件

基线 `d2e0a107539c023d99d674d8a7a0d9f15e5ab22f`，仅含本轮 Rust 差异的 Git 树 `3e5c2ce6f97b8dbc17ecffe317115d6e1a9532e3`。在上轮基础上补齐接收前本机版本、共同记录、历次原生目标复核和同遮盖异原文对照。macOS 26.5.1 arm64、Codex 0.180.0，隔离条件同初测。测试在 macOS 和 Linux 上预期相同，本轮仅执行 macOS。

#### 执行与复跑

从 crates/ 运行，LA03_CODEX 指向本机 0.180.0 原生可执行文件。每次创建独立临时目录，App Server 使用 stdio 及 experimentalApi，CLI 与读回进程分别启动。测试结束回收临时样本。

```sh
cargo test --locked -p macaron-core --lib original_prefix_and_new_business
cargo test --locked -p macaron-cli --test projects -- --ignored sync_increment initial::initial_roundtrip initial::initial_rename initial::initial_partial_retry initial::initial_masked_and_revoked --test-threads=3
```

#### 逐项实测

增加遮盖对照后的首次 Core 单测运行 1 项，失败 1 项，退出 101。样本把 userMessage 文本直接放到 text 字段，遮盖层返回 Unsupported。改为官方 content 数组结构，生产校验保持不变。复跑 Core 1 项通过、40 项过滤，CLI 6 项通过、103 项过滤，均退出 0。Core 在同一测试内核对完整前缀、缺失新增事件、同长及增长改写、旧轮状态修改、失败轮次和遮盖碰撞。两组不同等长的合成值经实际遮盖产生相同分段，比较原文拒绝追加。CLI 通过 sync_increment、sync_increment_stale 及首次往返、改名保护、部分接收重试、遮盖与撤权 4 项回归。

#### 写入与恢复读回

[CLI 隔离用例](../../../crates/macaron-cli/tests/sync/initial.rs)每次以 sync --project 发起，显式确认 restore 或 original。接收命令返回 1、prepared 为真时，只确认原生目标已准备，须再运行同步核实本机发布，确认后返回 0。用 Macaron 创建回执、官方附件及 thread/read 核对目标。通过独立的设备引用及当前版本清单按逻辑 ID 重开原文，比较全部事件与预定用户消息序列。

| 阶段 | 实测与独立对照 |
|---|---|
| A 首发，B 接收 | 取得 A1 原文和 B 的新目标，B 在该目标通过 thread/resume、turn/start 完成 B1 |
| B → A | B 归档以前一份 A1 的完整事件开头，A 接收后重试，原文与 B 一致，用户消息依次为 A1、B1，各 1 次 |
| A → B | A 在新目标续写 A2，归档以原 A1、B1 事件开头，B 接收后重试，原文与 A 一致，用户消息依次为 A1、B1、A2，各 1 次 |
| 位置和幂等 | 两次交接都检查新旧原生 ID 不同，双方重试前后共享存储及本机 identity 文件逐字节不变，baselineAdvanced 为假。独立重启服务读取原生 A1、B1、A2 各自目标，均在预定项目且各有 1 轮 |
| 旧计划 | 预览后来源再发布，拒绝旧确认并重算，确认 ID 改变。移开共同引用再恢复、本机新增一轮后分别拒绝旧确认。对照共享存储、本机配置状态及原生列表不变，分歧不提供拼接确认，A 的已发布原文仍为 A1 |

#### 限制与复验

同长改写、改写后增长和遮盖碰撞在 [Core 比较用例](../../../crates/macaron-core/src/sync/sources/first/increment.rs)核对。CLI 用例覆盖正式接收及复跑，不向原生服务伪造非法历史。只验证单机两套隔离环境的文本历史，原生旧轮从 Macaron 归档独立读回。未覆盖媒体增量、真实模型上下文交付、两台 PC 共享挂载、Linux 或正式验收。

#### 提交前回归

两轮 pnpm test:rust 在本机并发期间先后启动，均退出 101。每轮至 archive 为止累计 30 项通过、8 项失败、2 项忽略，CLI main 目标 0 项，未进入提交前专项。archive 的 27 项中 19 项通过、8 项失败。7 项在 archive.rs 的提示断言未见“仅供查询”，listing::snapshot_list_after_skipped_first_backup 读到 skipped 为 Null，预期 1。两轮执行有重叠，期间构建过后续候选，不用于最终版本判定。仅凭这组结果无法确认并发是否为原因。

13:46 CST 后在 crates/ 单独运行 `cargo test --locked -p macaron-cli --test archive -- --test-threads=1`，27 项全部通过，未修改 archive 用例。根目录 `pnpm check:rust`、`pnpm build:rust` 和 `RUST_TEST_THREADS=1 pnpm test:rust` 均退出 0。工作区默认 274 项通过、0 失败、123 忽略，另有 projects 子进程回报 1 项通过，未重复计数。CLI main、Web Server lib 及四组 Doc-tests 各 0 项。提交前专项 access::search_crosses_100_once_per_page_and_rechecks_grant 1 项通过。未运行全部扩展用例。串行通过不能证明此前失败由并发引起。

#### 首轮变更范围

按 Git 新增行计算，生产 635 行、测试 275 行，共 910 行，另删除生产 31 行。生产较分项预算多 95 行，用于对端回传后仍按原始交接定位、本机历次目标复核及重试防重。总量比 970 行预算少 60 行。未改变普通 Restore 的零轮校验。

<a id="increment-retry"></a>

### 2026-12-30 连续发布、旧前缀及中断重试复验

#### 版本与验证条件

首轮静态自审核对 `d2e0a107539c023d99d674d8a7a0d9f15e5ab22f` 至 `056c211abd49942a3eb030e7c009ebd0266b0865` 全部 12 个文件，发现两项 P1 和一项 P2，结束审查后返回开发验证。该提交叠加本轮代码和测试的 Git 树为 `8d85ae77ee2503c015b0d9e58a9af03022dec747`。沿用[上一轮](#increment-local)隔离条件、独立读回方法和验收限制。确认版本时可比较对应树与交付提交的 crates 子树。

#### 执行与复跑

在 crates/ 运行以下命令。首次 7 项通过、1 项失败，退出 101。故障注入用例遍历含子目录的配置目录时返回 IsADirectory，改用首次接收的 verify_created 定位目标回执。复跑 8 项通过，0 失败、103 项过滤，退出 0。

```sh
cargo test --locked -p macaron-cli --test projects -- --ignored sync_increment initial::initial_roundtrip initial::initial_rename initial::initial_partial_retry initial::initial_masked_and_revoked --test-threads=2
```

#### 逐项实测与写入读回

| 自审意见与场景 | 变更和对照 | [CLI 用例](../../../crates/macaron-cli/tests/sync/initial.rs)实测 |
|---|---|---|
| P1 连续发布 | 以对端实际消费的快照核对来源，历史版本须仍在本机目录且原文和轮次可验证 | sync_increment_continuous 中 B 分别发布 B1、B2，A 只接收一次。A 的清单中 B 两轮均指向 B2 发布的快照，设备为 B。A 回传后独立重开原文，A1、B1、B2、A2 顺序一致，各出现一次。双方重试无新发布 |
| P1 交接中断 | 区分预留、注入完成和交接完成。仅在注入结果可证时复用原目标补交接 | 同一用例在合成 Macaron 存储移走 handed 和 ready。未提供写确认，目标列表不变。恢复 ready 后确认接收，原生目标 ID 相同，创建记录唯一，附件校验通过，handed 恢复，目标列表不变。随后按上行核对完整原文 |
| P2 来源仍为旧前缀 | 反向核对前缀及本机有效增量 | sync_increment_behind 中 B 仍为 A1，A 续写并发布后重试，仓库和本机 identity 字节不变。B 接收后两端各重试，B 独立重开原文与 A 一致 |
| 回归 | 沿用前轮双向交替及旧确认保护 | sync_increment、sync_increment_stale 和首次往返、改名、部分重试、遮盖与撤权共 6 项通过 |

#### 限制与复验

故障注入仅改变合成 Macaron 回执。未强杀原生进程，未模拟结果未知时重新注入。缺少注入完成证明时保留冻结，避免重复创建。总计生产新增 684 行、测试新增 362 行，删除 32 行。新增合计 1046 行，比原总预算多 76 行。M1 追加授权用于验证实际消费的历史版本、区分中断状态和增加上述回归。

根目录 pnpm check:rust、pnpm build:rust、RUST_TEST_THREADS=1 pnpm test:rust 及 pnpm check:repo 均退出 0。默认回归 274 通过，125 忽略，子进程 1 项不重复计数。提交前搜索专项 1 项通过。零测试目标同前轮。

<a id="increment-integration"></a>

### 2026-12-30 整合 #120 授权原图保护

#### 版本与验证条件

将 main `9bdbe691a907fdce2e0868de07d7e32bf638cf2f` 整合到 `2ae5533cce5b32f8a05c820c8e41b3d42ed9db60`，复验树 `e0b9c6d119c80aaeb7e943c6bbbfb342891f4fbf`。环境、样本与判定沿用[交接重试复验](#increment-retry)。chain.rs 保留完整媒体和注入内容核对，first.rs 仅对有文本摘要的成员进入续写判定，图片沿用[首次接收路径](SYN-01-VERIFICATION.md#receive-images)。保留 initial.rs 双方用例和证据。

#### 执行与复跑

在 crates/ 运行，LA03_CODEX 指向 0.180.0 原生程序。

```sh
cargo test --locked -p macaron-cli --test projects -- --ignored sync_increment initial::initial_images initial::initial_roundtrip initial::initial_rename initial::initial_partial_retry initial::initial_masked_and_revoked --test-threads=2
```

#### 逐项实测与写入读回

9 项通过、0 失败、103 过滤，退出 0。前轮 8 项全部复验，双向事件前缀、顺序、次数、双方重试、旧确认拒绝、连续发布来源和中断后目标 ID 读回均符合前轮预期。initial_images 另核对原图破损及撤权不创建目标、交接后损坏不推进共同记录、恢复后双方版本重开、断源后按 ID 读取零轮目标和宿主请求中的原图仅 1 次。此项采用合成响应，只作首次接收回归，不判定图片续写或真实模型交付。

#### 限制与复验

按与最新基线的差异统计，生产新增 683 行，测试新增 362 行，共 1045 行，删除 32 行。相比初始 970 行新增预算多 75 行，差额原因见[返修记录](#increment-retry)。仍限单机 macOS Local 开发验证。

整合同树回归在根目录依次执行 `pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust`，均退出 0。Rust 顶层汇总 274 通过、0 失败、126 忽略，projects 嵌套子进程 1 通过、111 过滤不重复计入。CLI main、Web server lib 和 4 组文档测试各为 0 项。扩展 precommit 另 1 项通过。原文前缀及新业务轮、相同遮盖不能证明原文两项均通过。

<a id="increment-recovery"></a>

### 2026-12-30 发布与共同基线之间中断

#### 版本与验证条件

静态复审在 `56b4457c6d036c68d32be880bca84470df89318a` 发现旧共同记录与已发布版本不一致会阻塞重试。返修构建树 `bad6741a788a0cb022670fb6042f53e9b7748361`，TEST-16，沿用[#120 整合轮](#increment-integration)的隔离环境与合成样本。

#### 执行与复跑

在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- --ignored sync_increment_behind --nocapture`，1 通过、111 过滤。复跑上一轮相同的 9 项定向命令，9 通过、103 过滤。两次均 0 失败、退出 0。

#### 逐项实测与写入读回

期望只补共同记录，保持发布和目标不变。A 原生追加发布后及 B 换目标接收并发布后，各将测试 identity 中共同引用单独还原至前一版，模拟写回中断。正式 Sync 均返回 baselineAdvanced 为真，共同引用逐字节恢复至成功写回值。含设备引用的整个 Local 存储逐字节未变，原生目标 ID 集合未变。再次执行双方均未推进。分别重开双方原文，旧前缀保留，SCOPE_TEST、A_MORE 各一次且顺序一致，完整事件相同。改写、撤权、来源及本机变化和交接中断沿用前轮断言，均通过。

#### 限制与复验

恢复仅接受相邻发布，重验旧共同记录、来源、原生目标及完整投影与最新原文。跨版缺证保持暂停。未模拟进程强杀，双机真实模型验收仍受阻。相对 #120 生产新增 731 行、测试 392 行，共 1123 行，删除 32 行。比 540/430 预算分别多 191、少 38 行，总计超 153 行。较整合轮多 78 行用于相邻版本恢复和双端故障注入，沿用 M1 追加授权。

根目录 `pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 退出 0。顶层 274 通过、0 失败、126 忽略，另有嵌套 1 通过、111 过滤，6 组零测试同上轮，扩展 precommit 1 通过。main 前进至 `0e0e66eda467151554d2f0bb197a128548630587` 后静态核对 #121，归档 thread read、turns、items 定位参数及输出不参与本项 sync --project、原生 RPC 或 Local 版本重开，复用上述结果。未在拟合并树执行测试。

<a id="increment-echo"></a>

### 2026-12-30 对端回传后恢复共同记录

#### 版本与验证条件

`d89f576a8aef895de532df16bbe9fdab2fd98e8e` 静态复审发现 B 已回传时，A 可能把自己的继承轮误当作 B 的新增轮。返修树 `dfc8538fae25e98cf1c450c60af0281196a2d5f9`。TEST-16，沿用[基线恢复轮](#increment-recovery)的环境与方法。

#### 执行与复跑

在 crates/ 按[#120 整合轮](#increment-integration)的原命令复跑 9 项，9 通过、0 失败、103 过滤，退出 0。

#### 逐项实测与写入读回

sync_increment_behind 保留前轮断言，另将 A 共同引用再次还原到追加之前，B 接收 A_MORE 并回传后才重试 A。期望并实测 A 补齐共同引用，字节与原成功写回一致，含设备引用的 Local 存储及双方原生目标 ID 集合不变。重开 A、B 完整原文均与 A 追加后的事件逐项相同，SCOPE_TEST 在前、A_MORE 在后，各一次。双方再重试均无新增发布。

#### 限制与复验

本机严格追加须通过前一版和当前版的原文、轮次及来源核对，恢复先补共同记录，后续新轮须重新计算。仅覆盖合成单机开发样本，正式验收限制沿用前轮。增加 30 行生产和 11 行测试用于交错恢复，累计生产 761、测试 403，新增 1164、删除 32，较 970 行预算多 194 行，按 M1 追加授权记录。

根目录 `pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 均退出 0。串行测试日志 CST 14:54:34–15:08:48，墙钟 14 分 14 秒，一次通过。顶层 274 通过、0 失败、126 忽略，嵌套 1 通过、111 过滤另计，6 组零测试同整合轮，扩展 precommit 1 通过。无超时报错，宿主启动总数及首帧耗时未观测。同树定向 9 项双线程执行 49.81 秒，未记录准确起止，与串行套件范围不同，不作并发归因。

<a id="increment-prefix"></a>

### 2026-12-30 中断后本机或来源继续追加

#### 版本与验证条件

`7a663b516cd999c70b9474cf8a465d184ba7bf8d` 静态复审指出本机新轮和来源新版本分别会阻塞恢复。TEST-16 返修树 `85dea7c4dec222ac459eb542866dc38b90f5e242`，沿用[回传轮](#increment-echo)隔离条件，两个独立临时 CODEX_HOME、合成原文、Local 测试库及官方 0.180.0 RPC。

#### 执行与复跑

在 crates/ 运行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- --ignored sync_increment initial::initial_images initial::initial_roundtrip initial::initial_rename initial::initial_partial_retry initial::initial_masked_and_revoked --test-threads=1`。CST 15:11:43–15:15:07，含前置格式化、编译、启动 204 秒，用例 108.57 秒。9 通过、0 失败、103 过滤、退出 0。无超时报错，首帧耗时和启动总数不可观测，同版无并发对照。

#### 逐项实测与写入读回

沿用前轮追加后中断、对端已回传、交接标记中断和重试断言。sync_increment_behind 再将 A、B 各自的共同引用还原至 A2 发布前，验证以下两次恢复。

| 交错 | 预期与实测 |
| --- | --- |
| A 原生入口已写 A3，A2 基线未写回 | A 仅恢复 A2 引用，重开仍为 SCOPE_TEST、A_MORE。新计划单独发布 A_THREE，前两轮完整事件不变。 |
| A 已发布 A3，B 已消费 A2 但基线未写回 | B 以继承轮来源、原版本和交接回执恢复 A2 引用。重开仍只有前两轮。重新计算后接收 A3，目标 ID 更新。 |

两次恢复均逐字节核对共同引用等于各自 A2 成功写回值，含设备引用的整个 Local 存储、双方原生目标集合在恢复前后不变。双方再重试无存储及共同记录变化。B 完整事件与 A 相等，三条用户事件按序各一次。缺依据、改写、同遮盖异原文、来源或本机变化仍沿用前轮拒绝断言。

#### 限制与复验

相对 #120 生产新增 856 行、测试 431 行，总计新增 1287 行、删除 34 行。比 540/430 预算分别多 316 和 1 行，共多 317 行。按 M1 授权，本轮增加 95 行生产及 28 行测试，复用交接投影、已发布前缀核验和条件写回，区分恢复及后续发布。仅测相邻版本的记录中断，未做真实断电、双机或真实模型正式验收。

根目录 CST 15:15:16–15:26:08 依次执行 `pnpm check:rust`、`pnpm build:rust` 和 `RUST_TEST_THREADS=1 pnpm test:rust`，均退出 0。串行测试 15:17:18–15:26:08，530 秒一次通过。顶层 274 通过、0 失败、126 忽略，嵌套 1 通过、111 过滤另计，6 组零测试同整合轮，扩展 precommit 1 通过。未观察到超时报错，启动总数及首帧耗时不可观测。

<a id="increment-pending"></a>

### 2026-12-30 交接后来源前进与多成员共同记录恢复

#### 版本与验证条件

`45647ff1877dfeb25104858ab9e67803975dc6fe` 静态复审发现未变化成员缺少新增轮时无法恢复引用，已交接未发布时来源前进可能误用新版本。沿用[前缀恢复轮](#increment-prefix)的 TEST-16 隔离环境，新增一个项目两条合成文本会话，仅一条续写。官方 App Server 0.180.0，模型响应使用本机夹具。

#### 执行与复跑

在 crates/ 按前缀恢复轮相同单线程命令运行。首项仅保留筛选词 `sync_increment_pending`。CST 起止含格式化、构建及等待。

| 构建树 | 时段 | 实测 |
| --- | --- | --- |
| `f3ac6b7cd6e75f298850f36a5e57268dc6cbbdb4` | 15:29:30–15:31:18 | 双引用同时回退，1 通过、112 过滤，退出 0 |
| `35431062ad5c0f1e4963f7745a91ea486de0b279` | 15:31:46–15:33:43 | 加逐条回退，9 通过、1 失败、103 过滤，退出 101。pending 在共同记录恢复期提前进入下一次接收，CLI 退出 1 |
| `fdce763db8c17bdbae80ef2678be9a4be5251940` | 15:33:58–15:37:08 | 延后同项目下一次接收，10 通过、0 失败、103 过滤，退出 0。用例 131.73 秒，构建有包缓存锁等待 |

从逐条回退首次运行至通过共 322 秒，含失败等待及修改。计入双引用初测共 458 秒。未观察到超时报错，首帧和宿主启动总数不可观测，同树无并发基线。

#### 逐项实测与写入读回

| 中断点 | 核验依据与预期 | 实测 |
| --- | --- | --- |
| 交接前、回执不完整 | 沿用交接重试轮的来源、ready、handed 与原生目标检查 | 缺依据暂停，补回后复用原目标 |
| B 已交接 A2，尚未发布，A 已发布 A3 | 先核实 A2 交接及其与 A3 的原文、轮次和来源关系 | B 发布时目标集合不变，独立打开共同记录，来源和目标为 A2、B2。完整事件等于 A2，未包含 A3 |
| A、B 分别发布后中断 | 各自两条引用分别回退一条再同时回退，已写回成员不启动下一次接收 | 逐条仅恢复 1 条，同时恢复 2 条。恢复后两引用字节均与成功结果相同，Local 存储和双方原生 ID 集合不变 |
| 恢复后新计划及重试 | B 再接收 A3，未变化会话保持原文 | B3 与 B2 不同，共同记录绑定 A3、B3。A、B 最新完整事件相同，SCOPE_TEST、A_MORE、A_THREE 顺序各一次。另一成员的完整事件始终与最初原文相同。双方重试不改存储、共同记录和目标集合 |

#### 限制与复验

相对 #120 新增生产 914 行、测试 560 行，合计 1474 行、删除 34 行。较 540/430 预算分别超 374 和 130 行，总计超 504 行。按本项追加授权，本轮新增 58 行生产和 129 行测试用于恢复未变化成员、核实已交接历史来源、逐条及同时回退。未扩展独立成员同步。#121 与 #122 静态核对至 `c0e6830e8fafa9456ee4d0dbc6d355dee93075cf`，归档定位与查询比较不参与 Sync 或本轮读回，published.rs 新方法仅供 query 调用。未在拟合并树运行测试，双机及真实模型正式验收待补。

根目录 CST 15:37:18–15:48:40 依次执行 `pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust`，均退出 0。串行测试 15:38:57–15:48:40，583 秒一次通过。顶层 274 通过、0 失败、127 忽略，嵌套 1 通过、112 过滤另计，6 组零测试同整合轮，扩展 precommit 1 通过。未观察到超时报错，启动总数及首帧不可观测。

<a id="increment-target"></a>

### 2026-12-30 交接目标先续写再发布

#### 版本与验证条件

`a1abc1951bd256fdb0d98928ea3aba7bf7a7b23a` 静态复审发现交接后目标先续写会被零轮要求阻断，且共同记录恢复时错误地要求来源与目标轮数相同。返修树 `9830effa45b1bbeb8d951d897a59a09ce846d21c`，TEST-16，沿用[多成员恢复轮](#increment-pending)隔离环境及其他用例，新增单会话双向目标追加。

#### 执行与复跑

在 crates/ 复跑上一轮相同单线程筛选命令。CST 15:50:39–15:53:34，含格式化和构建 175 秒，用例 115.22 秒。11 通过、0 失败、103 过滤，退出 0。未观察到超时报错，首帧和启动总数不可观测，无同版并发对照。

#### 逐项实测与写入读回

sync_increment_target 预期允许已核实交接的增量目标继续追加，恢复时只按来源实际轮数记录继承长度。B 接收 A_MORE 后先写 B_ONE，再发布。A 接收后先写 A_TWO，再发布。两次分别回退共同引用，正式 Sync 均精确恢复对应引用字节，仓库及本机原生目标集合不变。逐次重开原文均保留前轮完整事件。B 再接收时使用新目标，双方最终完整事件相等，SCOPE_TEST、A_MORE、B_ONE、A_TWO 顺序各一次。重试后双方目标集合及各自共同引用、共享存储均不变。首次接收和图片回归通过，普通 Restore 保留原校验。

#### 限制与复验

相对 #120 新增生产 943 行、测试 595 行，总计 1538 行、删除 34 行。较 540/430 预算分别超 403 和 165 行，总计超 568 行。本轮按同一恢复链追加授权增加 29 行生产和 35 行测试，核对目标新增业务轮、实际来源长度和原文。双机、真实模型、跨平台及正式验收仍待补。

根目录 CST 15:55:15–16:07:14 依次执行 `pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust`，均退出 0。串行测试 15:56:17–16:07:14，657 秒一次通过。顶层 274 通过、0 失败、128 忽略，嵌套 1 通过、113 过滤另计，6 组零测试同整合轮，扩展 precommit 1 通过。无超时报错，首帧和启动总数不可观测。

<a id="increment-union"></a>

### 2026-12-30 跨成员追加与 #123 整合

#### 版本与验证条件

`01cf96457f5f22686bd89ef3a5d0844d4d3cf0b6` 静态复审发现已交接目标追加后，其他成员待接收会阻塞投影，项目版本变化也可能误报同会话分叉。沿用[目标追加轮](#increment-target) TEST-16 环境，X、Y 两条合成会话，官方 0.180.0 RPC。整合 #123 `0f8b660a567ac033c48918b7a8094240a7209efa` 时保留首次汇合、授权原图复用与发布前复核，复用未变化成员判定。#124 `52ce3f4860fb0b5bf3f07a6c64f4308ff5713478` 仅涉及归档测试宿主和文档。本轮使用 #123 的归档宿主。

#### 执行与复跑

在 crates/ 执行，整合前去掉 initial::initial_union，单项只保留 sync_increment_mixed。诊断仅输出代码位置，不记录会话。CST 时段含编译、格式化与等待。

```sh
RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- --ignored sync_increment initial::initial_union initial::initial_images initial::initial_roundtrip initial::initial_rename initial::initial_partial_retry initial::initial_masked_and_revoked --test-threads=1
```

| 构建树或定位版本 | 时段 | 退出及实测 |
| --- | --- | --- |
| `d9a9edae3f12822004a4b0c848912592b02eb678` | 16:09:31–16:10:38 | 101，0 通过、1 失败、114 过滤。A 回程发布 dependencyReview |
| 上行加临时分段定位 | 16:11:08–16:12:23、16:12:33–16:13:53 | 各 101，分别 0 通过、1 失败、114 过滤。已验证成员被算成缺项，映射未保存，后续交接计划无法重开。定位输出已移除 |
| `36decc0a075fb4165518dd1d27f5739cf718bd6f` | 16:14:13–16:15:23 | 0，1 通过、114 过滤，首次运行至通过共 352 秒 |
| `0370675ec7511feb6d00aadea26e0340d91d6ecd` | 16:15:40–16:19:01 | 0，13 通过、103 过滤，含真实分叉拒绝 |
| `27dcb53e58b4912d970afa35938813db6c721ce8` | 16:20:02–16:25:44 | 101，12 通过、4 失败、103 过滤。union 文本两项沿用旧暂停断言，mixed、pending 两项同版回流跳过未写回引用 |
| `cffe0ede5e80c367adc522214733d772271293a6` | 16:26:16–16:32:17 | 101，15 通过、1 失败、103 过滤。文本改走共同引用后，多图已核实交接版本被清空 |
| `9c4f75a8031d3f97245e108a44379363fb6ab688` | 16:32:27–16:37:17 | 0，16 通过、0 失败、103 过滤，用例 213.13 秒。整合首测至通过共 1035 秒，含失败、等待和修复 |

#### 逐项实测与写入读回

- mixed 中 B 已交接 X 后在新目标追加 B_ONE，A 仅对 Y 追加 Y_MORE。B 只接收 Y，X 无新目标。独立读回 X 共同引用绑定原 A2 和 B2，继承长度 2。X 保留原两轮，B_ONE 一次，Y 保留旧事件并仅增加一次 Y_MORE。双方最终原文相同，重试共同记录、共享存储、目标集合未变。
- fork 在同一 X 交接后双方分别追加，连续两次拒绝且无确认，B 共同引用、目标集合、共享存储和已发布前缀未变。
- 依据 [SYN-02-04](../../10-requirements/REQ-SYNC.md#syn-02-04)，#123 的 LOCAL_NEW_TURN 是已有两轮之后的第三轮。共同记录和原文可证时必须请求原文发布确认，未确认不写入。移开对应引用后仍报 noCommonVersion，无确认。图片同 ID 变化仍报 mediaReview。恢复引用后逐文件核对 identity 和 Local 不变，RPC 重读第三轮仍在。保留原汇合、遮盖项目、两张授权图片顺序与破损定位、重试和断源读回断言。改写拒绝另由原文前缀用例覆盖。

#### 限制与复验

按 #123 三点差异，生产新增 993 行、测试 722 行，合计 1715 行、删除 51 行。较 540/430 预算分别超 453 和 292 行，总计超 745 行。按同项授权，本轮新增差额用于部分交接、跨成员来源核实、同会话分叉反例和共享入口整合。未观察到超时报错，首帧及启动总数不可观测，无同版并发对照。未执行双机、跨平台或真实模型正式验收。

根目录 CST 16:37:30 起，`pnpm check:rust`、`pnpm build:rust` 均退出 0。`RUST_TEST_THREADS=1 pnpm test:rust` 16:39:24–16:45:09 退出 101，累计 38 通过、2 失败、2 忽略、1 组零测试。archive 27 通过、2 失败，listing::snapshot_list_skips_unrelated_manifests_but_requires_catalog 与 offline::empty_lists_preserve_count_and_prior_version 均在旧宿主 archive.rs:107 失败于 notice.contains("仅供查询")，未判定为超时。其后套件未进入。16:45:29–16:46:33 单独执行 `RUST_TEST_THREADS=1 node scripts/tests/extended.mjs --precommit`，1 通过、退出 0。后续以 #124 新宿主复验。

<a id="increment-compact"></a>

### 2026-12-30 整合固定测试宿主并精简恢复逻辑

#### 版本与验证条件

`25629123ed7e3fe868f73ab44f7bdd478c08e23e` 整合 #124 `52ce3f4860fb0b5bf3f07a6c64f4308ff5713478`，整合树 `4f936d2c5aced37b32a7f7db5752c43535ba220f`，精简后构建树 `115f59789b1608b59745bfcd9727c5c713feb92e`。TEST-16 沿用[跨成员轮](#increment-union)环境和全部断言。macOS arm64，正式 Sync 通过官方 0.180.0 RPC 使用独立临时 CODEX_HOME 及合成会话。Rust 均设置 RUST_TEST_THREADS=1。归档回归使用[固定宿主](ENGINEERING-VERIFICATION.md#archive-fixed-host)，计时仅针对工程回归。

#### 执行与复跑

以下时间均为 CST。pnpm 从根目录、Cargo 从 crates/ 运行。

- 16:46:53–16:53:08 整合树的 `pnpm check:rust` 和 `pnpm build:rust` 退出 0。`pnpm test:rust` 16:48:49–16:53:08 退出 101，39 通过、1 失败、2 忽略、1 组零测试。archive 28 通过，前轮两项通过，damage::corrupt_index_and_segment 缺提示。16:53:16–16:53:30 执行 `cargo test --locked -p macaron-cli --test archive -- damage::corrupt_index_and_segment listing::snapshot_list_skips_unrelated_manifests_but_requires_catalog offline::empty_lists_preserve_count_and_prior_version --test-threads=1`，3 通过、26 过滤，退出 0。
- 16:53:39–16:57:38 隔离 TMPDIR，`MACARON_ARCHIVE_TIMING=1 pnpm test:rust` 退出 101，74 通过、1 失败、123 忽略、1 组零测试。archive 29 通过，49 份计时文件，87 次 start 均匹配 frame，0 次观测首帧超时，首个 cli 至 frame 11458.251 毫秒，其余最大 21.483 毫秒。未计时的失败轮不能据此归因。projects 的 publication::synthetic_local 在 publication.rs:171 未取得确认令牌。
- 16:57:59–17:02:06 依次执行 `cargo test --locked -p macaron-cli --test projects --test storage_config --test version`，projects 1 通过、1 同处失败、117 忽略，退出 101，后两个目标未进入。`cargo test --locked -p macaron-core -p macaron-web-server` 177 通过、9 忽略、3 组零测试。`cargo test --locked -p macaron-cli -p macaron-app-server --doc` 两组零测试。`pnpm test:extended --precommit` 1 通过。后三条均退出 0。17:03:47–17:06:22 精简中间构建执行 `cargo test --locked -p macaron-cli --test projects publication::synthetic_local -- --test-threads=1`，1 通过、118 过滤，独立重开子进程另 1 通过、118 过滤，退出 0。该用例未观测首帧及启动总数，不推断原因。
- 17:07:00–17:13:29 最终构建按[跨成员轮](#increment-union)相同 16 项命令执行，含构建墙钟 389 秒，用例 210.99 秒，16 通过、0 失败、103 过滤，退出 0。

#### 逐项实测与写入读回

双向追加、连续发布、交接前后续写、来源前进和逐条或同时回退共同记录均按前轮读回通过。X、Y 分别追加保留各自来源和目标，原文事件顺序与次数一致，重试不改引用、共享存储和原生目标集合。真实分叉、缺引用和旧确认未触发写入。独立汇合三项、首次接收及图片保护五项通过，保留同 ID 变化未确认不写入和原图缺损定位。

#### 限制与复验

相对 #124，精简前生产新增 993 行、测试 722 行，删除 51 行，净增 1664 行。精简后生产新增 918 行、测试 622 行，共新增 1540 行、删除 57 行，净增 1483 行。新增缩减 175 行。较 540/430 预算分别超 378 和 192 行，按同项追加授权共超 570 行。复用版本范围、历史重开、成员轮次、共同记录、目标和事件读回。已交接未发布需核实回执，已发布未写回需核实实际消费来源和发布前缀，两处不能用最新版本替代。保留逐条中断、分叉、撤权和同遮盖反例。未执行正式验收，合成响应不证明真实模型交付。

最终树提交检查和补验如下，保留单次失败结果。

- 17:13:36 起 `pnpm check:rust`、`pnpm build:rust` 退出 0。使用临时 TMPDIR、MACARON_ARCHIVE_TIMING=1 的 `pnpm test:rust` 于 17:15:27–17:23:06 退出 101。39 通过、1 失败、2 忽略、1 组零测试。archive 28 通过，damage::corrupt_index_and_segment 缺提示，只有 home 和 cli 标记，无 start 或 frame，无法认定超时。其余 86 次启动均有首帧，首个 3072.158 毫秒，后续最大 16.903 毫秒。
- 17:23:15–17:23:40 同树新临时目录同计时设置执行 `cargo test --locked -p macaron-cli --test archive`，29 通过、退出 0。87 次启动均匹配首帧，首次 8928.374 毫秒，后续最大 24.565 毫秒。前后两轮观测到的启动均无首帧超时，未进入宿主者未纳入启动分母。无同版并发对照。
- 17:23:40–17:29:03 补跑 `cargo test --locked -p macaron-cli --test args --test cli --test credential_handoff --test doctor --test history --test projects --test storage_config --test version --no-fail-fast`，退出 101，59 通过、1 失败、122 忽略。唯一失败仍为 publication::synthetic_local 在 publication.rs:171 未取得确认。17:29:03–17:35:09 按上文相同 core、web-server、文档和 precommit 命令补齐，三条退出 0，177 通过、9 忽略、5 组零测试，专项另 1 通过。
- 17:35:16–17:35:26 同树单独运行上文 publication::synthetic_local 指令，使用默认临时路径和独立 CODEX_HOME，1 通过、118 过滤，重开子进程另 1 通过、118 过滤，退出 0。从最终树首次串行回归起至补齐共 1199 秒，含等待和复跑。按目标去重顶层 277 项最终通过、133 忽略、6 组零测试。单次 pnpm test:rust 未全绿，宿主启动波动原因待核实。

<a id="increment-125"></a>

### 2026-12-30 独审第 1 轮暂停后整合 #125

#### 版本与验证条件

原候选 `051734ab149552c08fcc9742abbae6bb26fa8728` 整合 main `63208ea34c6341c19b237daf2206b0d4f7469cd3`。TEST-16 结合 [TEST-21 同版补回](DEL-01-VERIFICATION.md#recover)及[来源变化](DEL-01-VERIFICATION.md#continued)复验。沿用[精简轮](#increment-compact)隔离条件，macOS arm64、Codex 0.180.0 官方 App Server RPC、合成会话和临时 Local 仓库。定向树 `77c1a8ee42f3db008e90878a4fb6871b92129e7d`，提交检查树 `e97df9821e12345ec67d4b91eae65eb6db061023`。两树 crates 仅 restore/project.rs 的注释和空白不同。

#### 执行与复跑

在 crates/ 执行以下命令。CST 17:41:29–17:51:14 含编译及等待 585 秒，用例 401.22 秒，18 通过、0 失败、101 过滤，退出 0。无超时报错，真实宿主首次及后续首帧、启动总数不可观测，无同版并发对照。

```sh
RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- --ignored initial::initial_missing_and_restore divergence::exchange_preserves_local_main sync_increment initial::initial_union initial::initial_images initial::initial_roundtrip initial::initial_rename initial::initial_partial_retry initial::initial_masked_and_revoked --test-threads=1
```

#### 逐项实测与写入读回

- 已有共同记录才进入文本续写计划。核实同项目归属、旧原文和实际目标。双向事件前缀、顺序、次数、重试、部分交接、跨成员追加与中断回退等 8 项均符合前轮断言。旧确认、改写、缺依据和真实分叉保持拒绝。
- 缺共同记录时，同版回流核对原始发布、来源及当前内容。缺失会话只在同版来源可证时单独请求补回确认。取消、确认前来源变化、缺回执均未推进。来源继续追加后旧许可无效，重新计算不再提出同版补回。明确补回后再授权发布，独立读回两端设备版本、业务摘要、来源快照及目标 ID，补回成员仅有一条共同引用且代次为 1，重试不推进、不创建新目标。普通 Restore 仍返回 localMissing。
- 独立汇合、原图授权和破损定位、同 ID 未确认不写入、分叉主线及首次接收回归均通过。明确补回与增量独占校验使用不同原生操作，普通恢复不借用上述授权。

#### 限制与复验

相对 #125，生产新增 899 行、测试 622 行，共新增 1521 行、删除 51 行，净增 1470 行。比 540/430 预算多 359 和 192 行，共超 551 行，沿用 M1 追加授权。保留前轮全部证据及失败记录。单机开发验证不覆盖双机、跨平台或真实模型正式验收。

本轮提交检查和补验均在提交检查树串行执行，命令及计时口径沿用[精简轮](#increment-compact)，不改超时及断言。

- 17:51:41 起根目录 `pnpm check:rust`、`pnpm build:rust` 退出 0。17:57:14–18:04:55 `MACARON_ARCHIVE_TIMING=1 RUST_TEST_THREADS=1 pnpm test:rust` 退出 101，39 通过、1 失败、2 忽略、1 组零测试。archive 28 通过，damage::corrupt_index_and_segment 缺少“仅供查询”提示，只有 home 和 cli 标记，未观测到宿主入口，不能确认超时。其余 86 次启动均有首帧，首次 cli 至 frame 3979.530 毫秒，后续最大 17.392 毫秒。
- 18:05:00–18:05:38 更换临时目录，同树 `cargo test --locked -p macaron-cli --test archive` 退出 0，29 通过。87 次 start 均有 frame，首次 cli 至 frame 18220.519 毫秒，后续最大 24.255 毫秒。首个数值包含 CLI 启动，未见测试超时。
- 18:05:38–18:10:48 按精简轮相同 8 个 CLI 目标 --no-fail-fast 命令补验，59 通过、1 失败、122 忽略，退出 101。publication::synthetic_local 在 publication.rs:171 未取得令牌。18:10:48–18:14:53 同前轮补齐 core、web-server、文档及 precommit，均退出 0，177 通过、9 忽略、5 组零测试，专项另 1 通过。
- 18:15:00–18:15:08 独立临时 CODEX_HOME 和默认临时路径下 `cargo test --locked -p macaron-cli --test projects publication::synthetic_local -- --exact --test-threads=1` 退出 0，1 通过、118 过滤，独立重开子进程另 1 通过、118 过滤。未观测此宿主首帧和启动总数。串行回归首测至补齐 1074 秒，含等待与重试。去重后顶层 277 项最终通过，133 忽略、6 组零测试。单次 pnpm test:rust 未全绿，失败原因待核实。

<a id="increment-deferred"></a>

### 2026-12-30 共同引用中断后对端新增会话

#### 版本与验证条件

`b62aa6d22ccec1a07e6609cbf8db076684076181` 静态复审发现对端新增成员会阻挡本机共同引用恢复。返修树 `e8369dc32c4147565f774cb082d1c4ce1960f684`，基线 `63208ea34c6341c19b237daf2206b0d4f7469cd3`。TEST-16 环境与隔离沿用[#125 整合轮](#increment-125)。

#### 执行与复跑

在 crates/ 使用 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- --ignored sync_increment_new_peer --test-threads=1`。CST 18:17:04–18:18:30，1 通过、119 过滤，用例 14.26 秒。18:18:36–18:23:30 复跑 #125 整合轮同一筛选命令，19 通过、101 过滤，用例 291.91 秒。两次均 0 失败、退出 0，首测至组合通过共 386 秒。无超时报错，原生宿主启动次数及首帧不可观测。

#### 逐项实测与写入读回

A 追加 A_MORE，发布后将共同引用回退至前一版。B 接收并新增另一条合成会话后发布。预期 A 先恢复已发布记录，再主动确认新增会话。实测 A 仅恢复 1 条引用，字节与中断前的成功写回值一致，共享存储及双方目标集合不变。下一次正式 Sync 重新确认接收，发布后独立读回两条共同记录，新增会话绑定确认所得目标。双方重试不改引用、存储或目标集合，完整事件一致，原会话 SCOPE_TEST 在前、A_MORE 在后，各一次。原 18 项均通过。

#### 限制与复验

相对 #125 生产新增 902 行、测试 654 行，共新增 1556 行、删除 52 行，净增 1504 行。按同项追加授权较原预算超 586 行，本轮增加 3 行生产和 32 行测试用于恢复时暂缓新会话及独立读回。仍限单机 macOS 开发验证，独审、CI 和正式验收未完成。

下班交接截至 CST 18:32:37，根目录 `pnpm check:rust`、`pnpm build:rust` 已退出 0，`RUST_TEST_THREADS=1 pnpm test:rust` 已运行至 macaron_core，未收取最终状态。按用户最新指令直接提交推送，最终 HEAD 静态复审及剩余校验待续，不报审。

<a id="increment-final"></a>

### 2026-12-30 接管复验

#### 版本与验证条件

TEST-16 在 macOS arm64 上复验 `84a19717aabb46efc3b2b2952d573f7425aaccf0`，合并基点 `63208ea34c6341c19b237daf2206b0d4f7469cd3`。#126 只增加派单模板一行，不涉及实现、测试或证据。本轮生产和测试均新增 0 行。pnpm 12.15.0，独立临时 CODEX_HOME，Local 测试存储，合成 A、B 端通过官方 RPC 操作。

#### 执行与复跑

- CST 22:15:24–22:17:00 根目录依次运行 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust`，均退出 0。工作区顶层 277 通过、134 忽略、6 组零测试，publication::reopen 子进程另 1 通过，precommit 另 1 通过，0 失败。
- 在 crates/ 复用 [#125 整合轮](#increment-125) 的 projects 组合命令。22:17:00 首次未设 LA03_CODEX，首项 machine.rs:125 解包失败，清理时中止，退出 101，无完整统计。22:17:18–22:17:24 误用 0.149.1，19 项均在 offline.rs:27 未取得确认 ID，101 过滤，退出 101。
- 22:17:39–22:21:41 更换临时目录并将 LA03_CODEX 指向 A 线官方原生 0.180.0，同命令 19 通过、0 失败、101 过滤，退出 0，用例 242.27 秒。从首次专项至通过共 281 秒，含定位及重试。无超时报错，宿主启动次数和首帧未测。

#### 逐项实测与写入读回

9 项 sync_increment 和 10 项关联场景复核前两轮断言。双向交换来源后读回完整事件，旧前缀不变，SCOPE_TEST、A_MORE、B_ONE 按预期位置各一次。pending 逐个和同时回退两条引用，分别恢复 1、2 条，存储与目标集合不变。先读回旧目标两轮，再接收 A_THREE，重试仍为三轮。mixed 在另一成员接收时保留本地追加，回传后两端事件一致。new_peer 先恢复一条引用，下一次确认新增成员后读回两条，重试不新增目标。分叉未覆盖，同版缺项补回未重复。仅覆盖单机开发验证，双机共享挂载、真实模型及跨平台验收待补。

<a id="increment-local-add"></a>

### 2026-12-30 本机新增独立成员后恢复共同引用

#### 版本与验证条件

上一轮 `codex exec --sandbox read-only` 返回 `model_not_found`，按授权改用只读子代理。对 `63208ea` 至 `0d183ef` 全部差异静态自审发现 first.rs 在恢复旧快照时要求项目成员等量，导致本机独立新增阻塞原引用恢复。返修 `1e4f09bf51d5738a00f515a922f4617250259d3e` 增加生产 13 行、测试 53 行。普通发布仍核对总数，恢复时两次投影须一致，已发布成员逐一匹配且唯一。沿用[接管轮](#increment-final)的 macOS Local 隔离环境及 A 线 0.180.0 原生程序。主线至 `2c9e42c` 仅调整文档与模板，合入新分项判定口径，产品和测试树未变。

#### 执行与复跑

- CST 22:24:23–22:24:31 在 crates/ 用 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- --ignored sync_increment_new_local --test-threads=1`，旧实现加新样例 1 失败、120 过滤，恢复命令退出 1，测试退出 101。22:24:41–22:24:56 修复后 1 通过、120 过滤。22:25:12–22:25:37 加入改名反例后 2 通过、120 过滤。两次均退出 0。
- 收紧未推进断言后，22:25:48–22:27:07 依次执行根目录 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust`，全部退出 0。顶层 277 通过、136 忽略、6 组零测试，重开子进程与 precommit 各 1 通过，0 失败。
- 22:27:07–22:31:27 按 [#125 组合命令](#increment-125) 复跑原 19 项及新增两项，21 通过、0 失败、101 过滤、退出 0，用例 259.61 秒。从首次复现至组合通过共 424 秒，含返修和等待。无超时报错，宿主启动次数、首帧未测。

#### TEST-16 写入与独立读回

A 发布 A_MORE，回退共同引用，再经 RPC 创建本机独立会话。恢复后原引用字节等于中断前已发布结果，仅有一条引用，存储及两端目标集合不变。A 继续追加 A_THREE 并发布，B 确认接收并发布，读回两条引用，新成员指向确认返回的目标。重试两端均未推进，存储、引用与目标集合不变。两端原会话完整事件相同，SCOPE_TEST、A_MORE、A_THREE 依次各一次，旧事件前缀不变，另一成员独立事件一致。反例对原会话改名后连续两次同步均退出 1，基线未推进，引用、存储和目标集合不变。双机真实模型及跨平台正式验收未执行。

<a id="increment-batch"></a>

### 2026-12-30 首轮独审返修 · 同批新增成员的共同引用

#### 版本与验证条件

基线 `2c9e42c038fd4734e59035ceed8f1afde97615b6`，原候选 `c177bbbdc2932423eec9bfc1a7c5e5a66301fb7c` 全量静态自审通过后，独审发现 P1。X 追加与本机 Y 首次发布同批写回中断，恢复只处理对端已有的 X。返修被测 Git 树 `acb52df9e302c9f7bccf4689cf9cd1fca4477f34`，本轮生产新增 54 行、测试新增 81 行，接管累计 67、134 行。沿用[上轮](#increment-local-add) macOS arm64 Local、临时 CODEX_HOME、合成会话和官方 0.180.0 RPC。自审工具因前述 model_not_found 按授权沿用只读子代理。

#### 执行与复跑

- CST 22:35:57–22:36:04 在 crates/ 执行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- --ignored sync_increment_batch --test-threads=1`。旧实现加样例在 initial.rs:1775 恢复后两条共同记录不相等，1 失败、122 过滤、退出 101。22:36:28–22:36:48 修复后 1 通过、122 过滤。22:37:10–22:37:34 补齐单条缺失和旧成员缺证断言后 2 通过、122 过滤，两次退出 0。
- 22:37:38–22:39:02 根目录依次执行 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust`，均退出 0。顶层 277 通过、138 忽略、6 组零测试，重开子进程与 precommit 各 1 通过，0 失败。
- 22:39:02–22:42:27 执行 [#125 组合命令](#increment-125)，23 通过、0 失败、101 过滤，退出 0，用例 204.76 秒。首次复现至组合通过共 390 秒，含返修和重试。无超时报错，宿主启动次数、首帧未测。

#### TEST-16 写入与独立读回

A 发布 X 的 A_MORE 与首次新增 Y，保存两条引用文件及解码对象。回退 X、移除 Y 后重试，返回两条共同记录。仅移除 Y 再试，只返回 Y。两次逐项比较引用文件字节及完整对象，代次、版本、业务摘要和来源绑定均与发布结果一致，X、Y 同版，Y 无继承绑定。共享存储和原生目标集合均不变。

B 接收并发布，在 Y 追加 Y_MORE 回传。A 接收并发布，Y 引用绑定确认所得目标。重试双方均未推进，引用、存储和目标集合不变。重新打开双方最新清单与原文，X 的 SCOPE_TEST、A_MORE 和 Y 的 SCOPE_TEST、Y_MORE 分别按序各一次，旧事件前缀保留，双方完整事件一致。

若 Y 已出现在更早快照，再次发布 X 后回退 X 并移除 Y 引用，连续两次返回 dependencyReview，不推进任一引用，存储和目标集合不变。原有中断后新增、改名拒绝、分叉及同版补回场景通过。按已验证的 CLI 正式入口及断言重新核定本项为已实现、已有实测。双机共享挂载、真实模型及跨平台正式验收仍待执行。

<a id="increment-early"></a>

### 2026-12-30 对端提前回传与 #128 整合

#### 版本与验证条件

对 `2c9e42c` 至 `91df2d7` 的 12 文件静态复审发现 B 先发布 Y_MORE 时 A 缺少 Y 引用，仍无法恢复。以下沿用[同批新增轮](#increment-batch) 的 macOS Local 隔离环境、官方 0.180.0、串行设置和组合命令。返修 `e5cba12d5a073b6c6c849d9d4cb3fb37a7d265b9` 相对接管点生产新增 90 行、测试新增 142 行。当前只记录开发验证。

#### TEST-16 执行与复跑

- CST 22:43:57–22:44:07 旧实现加提前回传断言，用上轮定向命令改为 `--ignored --exact initial::sync_increment_batch --test-threads=1`，A 恢复退出 1，1 失败、123 过滤、测试退出 101。中间树 `a4ac0c05122bff47a8861d64b6b96d83b1ea0736` 在 22:44:27–22:44:48 用上轮 batch 筛选，2 通过、122 过滤。
- 22:46:07–22:50:39 组合 21 通过、2 失败、101 过滤。initial_union 和 initial_union_masked_project 缺失依据时得到 dependencyReview，预期 noCommonVersion。仅增加版本数条件后 22:50:52–22:51:47 改筛选为 initial::initial_union，1 通过、2 同样失败、121 过滤。两次均退出 101。
- 保留 noCommonVersion 拒绝契约后，22:53:14–22:57:21 在 e5cba12 组合 23 通过、101 过滤、退出 0。A 在 B 续写 Y 并发布后再次模拟 X 回退和 Y 引用缺失，先恢复两条本机引用，文件字节及对象与原发布相同，存储和目标集合不变。下一次才接收 Y，双端重试与原文读回同上轮。旧 Y 缺失引用连续两次拒绝且未推进。
- 整合 main `014298cb2252a6cac14327893cbb39e89f68fc37` 后树 `77d8469985f140876b37f31c6e016ada5e6d443d`，22:59:11–23:02:35 组合 20 通过、3 失败、103 过滤、退出 101，用例 203.73 秒。两项 batch 均通过。
- 三轮分别在 22:44:53–22:46:06、22:51:59–22:53:14、22:57:42–22:59:11 依次执行根目录 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust`，均退出 0。前两轮顶层各 277 通过、138 忽略，整合轮 280 通过、140 忽略。各轮 6 组零测试，重开子进程与 precommit 各 1 通过。无超时报错，宿主启动次数和首帧未测。

#### 失败定位与交接

23:03:34–23:03:55 在整合树三个断言前临时比对配置目录双向文件摘要和当前设备、数据集的唯一 recent 文件，保留原断言。复用组合命令，筛选改为下表三个全名，0 通过、3 失败、123 过滤、退出 101。从提前回传首次复现至定位共 1198 秒。诊断代码已撤回，树恢复至 77d8469。

| 用例 | 首个失败点 | 唯一变化及读回 |
|---|---|---|
| divergence::exchange_preserves_local_main | 主线 divergence.rs:163，未授权恢复 | 既有摘要改为 restore 失败，pending 一项。未授权路径不豁免 |
| initial::initial_masked_and_revoked | 主线 initial.rs:975，首次正式同步暂停 | 新增 sync 失败摘要，pending 为 null。未运行到后续撤权断言 |
| initial::sync_increment_stale | A 独有 initial.rs:2037，来源已变化的确认 | 既有摘要改为 sync 失败，pending 为 null。后续缺引用及本机变化断言未运行到 |

仅证明首次失败点配置目录其余内容不变。摘要写入是否允许及完整字段、成功时间和后续路径仍须逐项复核。保留原断言，等待共享修复后复验。未作正式验收判定。

<a id="increment-formal"></a>

### 2026-12-30 #128 整合返修 · 正式失败与未授权隔离

#### 版本与验证条件

被测树 `4e082bb5852c5203d853d463144efc5990d44af7`，基线 `014298cb2252a6cac14327893cbb39e89f68fc37`。沿用[上轮](#increment-early) macOS Local CLI 合成环境和串行隔离。本轮获准扩展 #128 共享修复，相对上轮整合树生产新增 56 行、测试新增 105 行。加上整合前相对接管点的 90、142 行，按两段新增累计 146、247 行，分别超原剩余额度 46、47 行。仅认领 SYN-02-04，MNT-02-02 作为关联回归。

#### 执行与复跑

在 crates/ 用 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- --ignored` 加下列筛选及 `--test-threads=1`，宿主为 A 线官方 0.180.0。

- CST 23:13:01–23:13:24 用[前轮三例](#increment-early)全名筛选，中间树 2 通过、1 失败、123 过滤。divergence::exchange_preserves_local_main 通过未授权检查后，在授权后缺少证明的正式失败断言第 174 行发现摘要变化。23:13:53、23:14:27、23:15:06 单独复跑该例，依次在第 459、591、708 行发现冻结或归档失败的同类变化，每次 1 失败、125 过滤。上述四次退出 101。逐处核对正式失败的唯一预期摘要后，23:15:45–23:16:10 单例 1 通过、125 过滤。
- 23:17:55–23:18:19 筛选 recent::latest_formal_result_survives_restart 和 restart::restart，2 通过、124 过滤。23:19:04–23:20:23 根目录依次执行 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust`，顶层 280 通过、140 忽略、6 组零测试，重开子进程和 precommit 各 1 通过。
- 23:20:24–23:25:51 [#125 组合](#increment-125)追加 recent:: 和 restart::restart，26 通过、0 失败、100 过滤，327.46 秒。以上通过轮均退出 0，无超时报错，启动次数和首帧未测。首个整合失败至本次通过含交接等待。

#### 独立读回与判定

正式失败事先按当前设备和数据集构造唯一预期摘要，仅替换 latest，逐文件比对整个配置目录。授权后缺证明、冻结及归档限制分别核对已证实成员或 null，保留原成功时间。预览、未授权、撤权和过期确认仍比较完整原状态。撤权反例先写入不同类型的备份结果，避免重复失败值掩盖改写。来源追加、共同引用缺失及本机追加使原 token 失效，均未新建目标、发布或修改配置。

单会话 invalid=restore 对已知和无关 UUID 均未改变目录。有效令牌通过后在 Restore 接入点注入连接失败，断言实际进入连接且未取得结果，重启读取失败摘要仅列已核实成员。不存在的对象未列入 pending。另在成功恢复后注入相同故障，前次成功时间不变。项目恢复部分失败保持各成员核对。双向严格续写、同批恢复、缺项补回互斥和非前缀拒绝均通过，SYN-02-04 正式 CLI 入口开发状态已实现，验证状态已有实测，正式验收未判定。

#### #129 整合后阶段收口

2026-12-30 CST，任务提交 `3f7fb7009489ce08b2d37d70d66d3cc85e6967d4` 与主线 `42912c97df96ad2747a01d121fb05c120030e528` 的未提交合并树 `3cfdc78a00005738964f4ba87983eb7188a9bfad`，环境、样本和命令沿用本轮。23:26:49–23:28:11 仓库检查、Rust 检查、构建及串行回归依次退出 0，顶层 282 通过、140 忽略、6 组零测试，重开子进程与 precommit 各 1 通过。23:28:11–23:32:42 组合 26 通过、0 失败、100 过滤，退出 0，用例 270.77 秒。两段共 353 秒，无超时报错，宿主启动次数和首帧未测。上述引用、原文、受保护状态和摘要独立读回断言均通过。

按阶段收口要求保留合并现场，完整交付范围待拆分核定。SYN-02-04 当前记为已确认部分路径、已有实测，正式验收未判定。末轮尚无最终提交静态自审和独审结论，未推送，未运行 PR CI，不据此判整项通过。

<a id="increment-parts"></a>

### #129 整合后的分项交付

本轮沿用同一分支和全部实现，按下表分项复核 SYN-02-04。产品与测试使用[末轮被测树](#increment-formal)的 crates 子树 `9062140966d7f20216c3ea08ed258b4b08a7f7d3`，仅续补文档。26 项为同一次组合运行，跨项引用不重复计数。

| 子项 | 已实测的开发路径 | 依赖与核对依据 |
|---|---|---|
| ① 严格续写与交接 | 双端交换来源，核对旧前缀、逐轮顺序和次数，重试不重复，分叉拒绝覆盖，同版缺项不重复补回 | 复用原生恢复链与目标交接。[双向追加](#increment-local)及[多成员交接](#increment-pending) |
| ② 中断恢复 | 同批 X 续写、Y 首次发布后恢复两条或仅缺的 Y 引用，允许中断后新增成员延后。对端已续写时先复原引用，再接收一次。旧成员缺依据时暂停 | 依赖①的来源与前缀核验。[同批写回](#increment-batch)、[提前回传与历史失败](#increment-early) |
| ③ 任务摘要隔离 | 正式失败只改变预期摘要，已核实成员与未知对象分别读回。未授权、无效确认及预览核对完整状态，合法确认后注入连接故障，保留成功时间 | 依赖 #128 摘要机制，与①②共用 Sync 和 Restore 入口。[授权边界与失败读回](#increment-formal) |

三项仅覆盖 macOS Local 开发验证。双机共享挂载、真实模型及跨平台正式验收均未判定，独审按本轮版本另行核对。

<a id="increment-handoff"></a>

### 2026-12-31 TEST-16 双向严格续写与一次性交接

#### 版本与验证条件

基线 `332c8be54f1a01369e04495f2cf8f5561a98c206`，从上述历史版本提取单方严格续写和原生交接。沿用主线 #134 的正式任务摘要与来源观察、#137 的归档检查点及指定补回。macOS 26.5.1 arm64，Rust 1.99.1、pnpm 12.15.0。LA03_CODEX 指向按发布包完整性校验的官方 Darwin arm64 0.180.0 程序。每例使用独立临时 HOME、CODEX_HOME、项目根与合成 Local 存储，两套身份在本机交替运行。仅经官方 App Server stdio 操作宿主，响应由本机临时环回端口提供。

#### 执行与复跑

专项在 crates/ 下设置 `RUST_TEST_THREADS=1`，调用 `cargo test --locked -p macaron-cli --test projects -- --ignored` 加全名或模块过滤。初测等效命令未加 --locked。所有失败均在开发阶段处理。

- 首轮 sync_increment 过滤 4 例全败，发布时误读归档字段。分开保存归档检查点、旧目标摘要和已消费轮数，单例双向往返复跑通过。
- initial:: 26 例通过 19、失败 7。遮盖来源、未知批次和过期确认提前改写观察缓存。两例汇合仍断言合法追加应暂停。回传多版本来源未走逐轮核对，缺 handed 时过早以依赖不明退出。
- 增加交接后分叉，复跑 8 例通过 5、失败 3。离线观察未见新版本、落后端回传及 ready 恢复失败。把观察时点限制到已核验的最新来源与有效接收，复用来源快照核验，交由原生接入点核对同一操作的 ready 回执。汇合场景同时保留移走共同引用后的拒绝断言。
- `crates` 树 `8f6c9529b77f8fb7d5439ac5a97ecfd718c3bf71`，过滤 initial::sync_increment、initial::initial_masked_and_revoked、initial::initial_unknown_before_receive、initial::offline_status、initial::initial_union，11 通过，117 过滤，100.09 秒。继续增加目标 ID 和位置的独立读回，树 `257fc838f4c552d29279c4da9968bffd4c364951` 对 sync_increment 与下列 4 个恢复、分叉专项按全名执行，5 通过，123 过滤。扩大至 initial:: 共 27 例，26 通过、1 失败，期间重建过 CLI，仅用于定位。发现 initial_archive 在解档后仍读到 true，单独复跑 1 失败。已让未更换原生目标的直接回传也核对归档检查点，拒绝把标题或名称变化当做单纯续写。

#### 逐项实测与独立读回

[正式 Sync 入口](../../../crates/macaron-core/src/sync/sources/first.rs)与[专项断言](../../../crates/macaron-cli/tests/sync/initial.rs)使用同一 CLI 路径。存储侧独立重开 Local 最新成员，核对清单摘要、逻辑 ID、原文事件完整前缀及逐条用户消息。宿主侧重开 RPC 并核对目标，另读本机共同记录；对比重试前后存储文件、身份引用与宿主线程集合。

| TEST-16 开发样本 | 预期与读回内容 |
|---|---|
| sync_increment，B → A | 初始 1 轮。B 在接收目标追加第 2 轮，A 接收后原文逐事件等于 B，旧目标保留第 1 轮，A 的新目标与原 ID 不同。 |
| sync_increment，A → B | A 在新目标追加第 3 轮，B 接收后原文逐事件等于 A。三条用户消息按原顺序各一次。两端重试后共同记录分别指向 A、B 的新目标，已消费位置为 2、3，均保留旧目标摘要。RPC 读回前 3 个物理目标各 1 轮，B 最新目标 0 个本地轮次，交接回执可核验。 |
| sync_increment_behind、continuous | A 先行发布后 B 接收，A 再核对回流。反向连续发布两次，接收的两轮均指向实际使用的来源快照。移走 handed 和 ready 后拒绝新建，归还 ready 后只复用原 ID，重建 handed，再发布及回传。 |
| sync_increment_stale、fork | 来源变化、移走共同引用、本机另写后拒绝旧确认，存储、配置及目标集合不变。交接后双方均有新增，连续两次拒绝，不增加目标、不推进共同记录。 |
| initial_missing_and_restore、initial_union | 普通同版缺项仍走指定补回。原文可证的追加需重新确认发布，缺共同记录时不提供确认。图片路径沿用专门保护。 |
| [原文判定](../../../crates/macaron-core/src/sync/sources/first/increment.rs) | 正向追加成立，旧事件被改写、遮盖结果相同而原文不同、缺业务事件或轮次未完成均拒绝。 |

#### 本轮构建与范围

初审提交 `60ed22ef7f561cc5482fac0445cb417140e4c967` 的 `crates` 树 `11dde2fbd24d632fa596cbe520f6a6e4b964e5f1`，可用 `git rev-parse 60ed22e:crates` 对照。按手写非空新增与修改行计，生产 694、测试 428，共 1122。比原估算生产多 34、测试少 32，合计多 2。保留归档、来源观察和中断保护，未带入同批多成员恢复。

- 根目录 `pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 依次退出 0。01:24:54–01:26:19 CST，顶层 286 通过，0 失败，143 忽略，6 组零测试。publication::reopen 子进程和 precommit 分页专项各 1 通过，单列不重复累计。
- 过滤 `recent::` 2 通过，126 过滤，12.59 秒，核对重启摘要和恢复待办。普通同版恢复与归档复用主线保护。
- 01:24:53–01:30:05 CST，过滤 `initial:: divergence::exchange_preserves_local_main project_plan::project_plan restart::restart restart::retry_pinned_version_after_publication`，31 通过、0 失败、97 过滤，退出 0，用例 305.54 秒。上表断言均通过，解档后两端共同检查点为 false，重跑不变。根目录 `pnpm check:repo` 核对链接、锚点和格式，退出 0。未统计宿主启动数或首帧时间。

#### 限制与复验

SYN-02-04 部分实现、已有实测，正式验收未判定。限合成文本与单方严格续写。交接证据不完整或分叉时暂停，保留原有依据。发布后共同记录中断、同批多成员及交错新增的自动恢复留待下一项。未执行整套 Local 扩展清单、Git、S3、跨平台矩阵、双机共享挂载、第三端、工具落点与真实模型上下文验收。当前结果仅覆盖 TEST-16 的开发断言。

<a id="increment-native-proof"></a>

### 2026-12-31 TEST-16 零轮目标与实际输入补证

基线仍为 `332c8be54f1a01369e04495f2cf8f5561a98c206`。初审在隔离环境调用只读命令行服务返回 401，按授权改由只读 Codex 子代理静态核对 12 个文件、调用方、断言和证据。初审发现 P2 取证缺口，thread/list 可能不显示零轮目标。结束审查后仅更新测试和证据，生产代码不变。补证版 `crates` 树 `f62c249e74407d1f6a5af39bd5f21456ebb48704`，生产 694 行，测试 481 行，合计 1175 行，较估算多 55 行。

- 同上环境，01:33:01–01:33:51 CST，根目录 `pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 均退出 0。顶层 286 通过，0 失败，143 忽略，6 组零测试，重开子进程及 precommit 各 1 通过。`pnpm check:repo` 通过。
- crates/ 执行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- --ignored initial::sync_increment`，5 通过、0 失败，123 过滤，46.39 秒。初审版本其余 26 项及 recent:: 2 项的源码、生产逻辑和依赖未变，沿用上轮结果。
- 每次重试、过期确认、分叉拒绝、缺 ready 拒绝与归还 ready 后复用，均独立比较宿主列表和所有 .created 路径到 UUID 的完整映射，前后相同。拒绝结果无 prepared 成功或新增目标。恢复时仅原 ID 的 handed 恢复。
- B → A 接收后在 A 发送第 3 轮，捕获本机模拟端点收到的 5 条用户与助手消息。A → B 接收并重试后断开存储，在 B 发送探针，收到 7 条。两次从首条合成消息起角色严格交替，用户消息逐位等于原始轮、B 追加、A 追加，第二次末尾仅多一个探针。未将模型回文作为交接证据。状态和未验范围沿用上轮。

<a id="increment-pr140"></a>

### 2026-12-31 TEST-16 整合 #139 与交接后先续聊

#### 版本与验证条件

[PR #140](https://github.com/thundax-lyp/macaron/pull/140) 首次独审覆盖 main `9f641755b2c9695f4efa6a4ddaed46e7295db303` 与 HEAD `5fca3e7177a679e7687af36bb4151ccca42ea163`。复用[上轮环境](#increment-handoff)。按本次 main 整合，保留 #139 发布前标记检查与 MNT-04 证据。下列构建以 `git rev-parse HEAD:crates` 可核的源码树标识。所有专项在 crates/ 设置 LA03_CODEX 和 RUST_TEST_THREADS=1，命令为 `cargo test --locked -p macaron-cli --test projects -- --ignored` 加所列过滤条件。根目录基础检查为 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust`。

#### 整合初测与返修

- 自动合并的 crates 树 `90b406075689ac8cb5c1e437e03ff269890d6b7c`。Rust 检查、构建和串行回归成功，顶层 291 通过，144 忽略，6 组零测试，重开子进程及 precommit 各 1 通过。联合专项 33 通过、1 失败、95 过滤，310.15 秒，退出 101。initial_lost_receipt 仍预期冲突后已切换引用，实际仍指向旧快照。按 #139 的先标记再 CAS 顺序修正断言。分别从 Backup 与 Sync 注入冲突，独立读回旧快照、冲突内容和最近任务失败摘要，原成功时间不前进。保留原有丢回执重放断言。
- [GitHub Codex P2](https://github.com/thundax-lyp/macaron/pull/140#discussion_r5101131232) 在相同生产树增加 `--exact initial::sync_increment_before_publish`，1 失败、129 过滤，首次交接后先续聊，发布返回 dependencyReview。原生投影现在仅在有严格续写计划时允许同一已交接目标继续写入。核对来源轮数之后的完整业务轮与原文，按实际接收长度记录消费位置。未增加中断后多成员恢复。
- 修复后 `--exact initial::initial_lost_receipt initial::sync_increment_before_publish initial::sync_increment_fork` 3 通过、127 过滤，20.02 秒。A 先发布第 2 轮，B 在新目标续写第 3 轮再发布，A 在新目标续写第 4 轮再发布。两次独立读取共同记录，目标 ID 对应本次交接，B 仅消费 2 轮、A 仅消费 3 轮。B 最终接收第 4 轮，重试后四轮事件与 A 逐条一致，旧前缀保留，目标和创建回执均不增加。分叉时仍拒绝新建和发布。

#### 最终复验

- `crates` 树 `d01b56f703fd78d20af9017c9897885e15c0c842`。四项基础检查退出 0，Rust 三项 01:44:08–01:45:28 CST，顶层 291 通过，0 失败，145 忽略，6 组零测试，publication::reopen 子进程和 precommit 各 1 通过。
- 两轮联合专项过滤条件相同，`initial:: recent:: scope::quota_preserves_published_batch divergence::exchange_preserves_local_main project_plan::project_plan restart::restart restart::retry_pinned_version_after_publication`。01:44:09–01:49:56 CST，35 通过、0 失败、95 过滤，346.76 秒，退出 0。覆盖原轮次双向实际输入、同版补回、零轮创建回执、分叉和中断保护，并核对限额失败保留已发布批次。未统计宿主启动数、首帧和跨机性能。
- 相对 main，生产 714 行、测试 524 行，合计 1238，比估算多 118 行。增加主线适配、发布前追加核验及独立读回。SYN-02-04 仍为部分实现、已有实测，正式验收未判定。[未覆盖范围](#increment-handoff)不变。

<a id="increment-member-repair"></a>

### 2026-12-31 TEST-16 共同引用写回中断后恢复多成员并安全补回缺项

#### 版本与验证条件

基线 `8c220094bf39dfe5684b47fdb752d37fcbe11d28` 已含 [#140](https://github.com/thundax-lyp/macaron/pull/140)。本轮 crates 树 `73aa06bc29abb716fd0c76b7ad7f82830c3f911d`。从 `63bd668` 选取恢复逻辑和样例，保留主线归档检查点、指定补回、正式任务摘要和交接后先续聊的检查。入口为 [sync --project](../../20-interfaces/INTERFACE.md)，[成员计划](../../../crates/macaron-core/src/sync/sources/first/increment.rs)核对版本、来源、继承前缀和目标，[同步写回](../../../crates/macaron-core/src/sync/sources/first.rs)区分可核实的本机成员、缺项和已交接目标。

macOS 26.5.1 arm64，Rust 1.99.1、pnpm 12.15.0。LA03_CODEX 指向独立临时目录中按发布包 SHA-512 校验的官方 Darwin arm64 0.180.0。沿用[首项隔离条件](#increment-handoff)，两套合成身份、临时 CODEX_HOME、Local 和环回响应服务。用官方 RPC 删除合成会话及改名，写回故障仅在合成 Macaron 共同引用上模拟。各命令设 `RUST_TEST_THREADS=1`。

#### 开发中间轮次

在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- --ignored` 并追加下表过滤条件。简写均加 `initial::sync_increment_` 前缀。[用例及读回](../../../crates/macaron-cli/tests/sync/initial.rs)与生产代码同批交付。

| 过滤条件 | 通过 / 失败 / 过滤 | 观察及调整 |
|---|---|---|
| missing_echo | 0 / 1 / 138 | 同版确认后创建一次，重新发布失败。已交接替代目标不能再当作原生首次新增成员恢复，改为按本机逻辑 ID 是否仍在场区分 |
| `initial::sync_increment` | 12 / 3 / 124 | batch 提前回传被长度检查拦下，fork 错误出现确认，mixed 的旧断言读取了退役目标表。保留失败，分别修正 |
| batch、missing_echo 精确匹配 | 1 / 1 / 137 | 缺项补回通过，提前回传仍暂停 |
| batch、mixed、pending 精确匹配 | 3 / 0 / 136 | 长度不同仍须通过首次出现、原文与继承来源核验。按主线第 8 项读取消费轮数。验证完待写成员后才逐项交换引用 |
| fork | 1 / 0 / 138 | 已交接旧前缀后本机与来源分别追加，拒绝确认和写入 |

中间轮次失败用例对应 Cargo 退出 101，成功轮次退出 0。中间树四项基础检查退出 0，默认回归顶层 291 通过、0 失败、154 忽略，6 组零测试。publication::reopen 子进程及提交前专项各 1 通过。以下以末轮复验为准。

#### 首次候选树开发验证与独立读回

- 根目录 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 均退出 0。顶层 291 通过、0 失败、154 忽略、6 组零测试。另计 publication::reopen 子进程 1 通过，提交前 access::search_crosses_100_once_per_page_and_rechecks_grant 1 通过。
- crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- --ignored initial:: recent:: scope::quota_preserves_published_batch divergence::exchange_preserves_local_main project_plan::project_plan restart::restart restart::retry_pinned_version_after_publication`，44 通过、0 失败、95 过滤，372.74 秒，退出 0。包含 [#140 联合专项](#increment-pr140)的 35 项及本次 9 项。生产新增或修改非空 351 行、测试 434 行，合计 785 行。

| [TEST-16](../READINESS-SYNC.md#test-16) 断言 | 样本与实测 |
|---|---|
| X 已写回、Y 首发未写回，B 原样发布后 A 丢失 Y | missing_echo 移走 Y 引用并用 thread/delete 删除 A 的 Y。预览只列 Y，双端目标和创建回执、共同记录与 Local 文件不变。确认后读回 prepared 目标和创建记录，旧确认再用遭拒。重新发布后 X、Y 各一条引用，Y 指向新目标。两端重试后 A 仍只有一次创建，双端 X 原文均为原前缀加 A_MORE，Y 与先前原文相等 |
| 保护未决项 | source_changed 在预览后由 B 追加并发布，旧确认不能创建目标、写引用或改存储。原有多个缺项的暂缓、指定恢复和其他成员保持未决的断言同轮通过 |
| 按成员重建 | pending 逐条及同时回退两条引用，修复数为 1、1、2，引用文件恢复至中断前发布对应内容。batch 覆盖仅缺 Y、与 X 同缺及 B 已先续写 Y，先恢复引用且不创建目标，再接收一次 Y_MORE。旧 Y 曾在更早版本出现而引用缺失时两次暂停，未推进 |
| 交错追加及重试 | mixed 复核消费快照和 2 轮偏移。new_peer、new_local 在恢复后才处理新增成员，new_local_changed 改名后两次拒绝推进。恢复与重试分别比对 Local、引用或目标集合。双端重试另用 status --offline 读回 sync 成功及 lastSyncAt，重开清单及原文比对次序和次数。首项双向交接、实际输入、先续写再发布、分叉及拒绝保护通过 |

按 SYN-02-04 单方可核实严格续写断言，两项在本候选树集成后已实现、已有实测，正式验收未判定。仅覆盖 macOS 本机 Local 合成文本。未执行全套 Local 扩展、媒体增量、Git、S3、Linux、Windows、双机挂载、第三端、真实模型及工具落点验收。独审、合并及标题同步依赖解除另行核对。

<a id="increment-partial-summary"></a>

### 2026-12-31 TEST-16 部分恢复摘要复验

基线同[上一轮](#increment-member-repair)。隔离环境的只读命令行自审返回 401，按授权采用只读 Codex 子代理。对 `8c220094bf39dfe5684b47fdb752d37fcbe11d28` 至 `f59f22e554d41a5bd5e086a8579edfa172d075aa` 的七文件差异、调用方和证据静态自审发现 P2。B 尚未接收 Y 时 A 丢失 Y，修复 X 后仍有缺项，原结果会误记成功并清空待办。结束自审后返回开发验证。返修 crates 树 `143eb6c5732a6125dd7596667f4385e7c0cb1748`，相对基线生产 356 行、测试 450 行，合计 806 行。

- 沿用上轮环境和命令。单项筛选 `initial::sync_increment_partial` 通过 1、失败 0、过滤 139，退出 0。X 退回上一版引用，Y 无引用且本机原生会话已删除。同步退出 1，baselineAdvanced 为真，commonVersions 指向 X，paused 只含 Y。重读仅有 X，内容与本次发布的 X 引用一致。存储和双方目标、创建回执不变。两次 status --offline 均为 sync 失败，pending 只含 Y，lastSyncAt 保持原值。
- B 随后接收并发布，A 再次预览及确认补回 Y，沿用 missing_echo 的唯一创建、拒绝重放、重新发布、双端重试、引用与原文及摘要读回断言。联合专项 45 通过、0 失败、95 过滤，347.29 秒，退出 0。
- 四项基础检查均退出 0，顶层 291 通过、0 失败、155 忽略，6 组零测试。publication::reopen 子进程及提交前专项各 1 通过。SYN-02-04 已实现、已有实测，正式验收未判定，范围与缺口同上轮。

<a id="increment-deferred-summary"></a>

### 2026-12-31 TEST-16 独审返修与 #141 整合

首次独审核对 main `080b286116847c1ee162e40c51991b51b81a47d2`、共同祖先 `8c220094bf39dfe5684b47fdb752d37fcbe11d28` 和候选 `cf395bc87a6082dc513b7ead28100219d8a6b400`。原 P1 已通过静态核对。P2 指出 new_peer 误期望退出 0，X 写回后 Y 尚未接收，摘要却清空待办并推进成功时间。前轮通过数不证明此断言。

返修整合 [#141](https://github.com/thundax-lyp/macaron/pull/141) 移动、授权与交接，保留[移动验证轮次](PRJ-03-VERIFICATION.md#move-join)。沿用[恢复轮](#increment-member-repair)隔离环境，最终 crates 树 `519ed1b4784a1ff0b6552a412da2945eb1edfb10`。相对本轮 main，生产 379 行、测试 450 行，共 829 行。恢复仅写回已发布快照可核实的引用，独立比对快照、来源及本机投影，将缺项、新成员和仍需同步的追加列入 paused。本次刚修复的首发成员不会因被跳过接收而自动列入待办。

#### 实测与读回

- 在 crates/ 设 `RUST_TEST_THREADS=1`，使用 `cargo test --locked -p macaron-cli --test projects -- --ignored`。中间轮筛选 `initial::sync_increment`，16 通过、0 失败、129 过滤，156.34 秒。随后精简来源变化断言取值，联合轮筛选 `initial:: recent:: scope::quota_preserves_published_batch divergence::exchange_preserves_local_main project_plan::project_plan restart::restart restart::retry_pinned_version_after_publication scope::movement:: joining:: mapping:: chain::`，63 通过、0 失败、82 过滤，417.64 秒。其中移动 12 项，另含合成 Git 的 chain::trusted_git_restore_chain 1 项，单列且不计作 Local。联合轮启动后仅为 initial_missing_and_restore 增加暂缓摘要读回，最终树用 `initial::initial_missing_and_restore --exact` 单独复验 1 通过、0 失败、144 过滤，33.79 秒。各轮退出 0，重复项不累加。
- new_peer 中 A 只修复 X，退出 1，baselineAdvanced 为真。X 引用文件与原发布一致，引用仅一条，Local、目标和创建回执不变。paused 仅 Y，两次 status --offline 均为 sync 失败、pending 仅 Y，lastSyncAt 保持原值。接收并发布后引用两条，Y 指向核实目标，A 创建回执只增 1。两端重试无新增，离线摘要恢复成功，X、Y 原文与预期一致。
- pending 中 B 已消费 A 的第二轮，A 已发布第三轮。分别回退单个及两个引用，恢复结果只列未接收的 X 为待办，引用与实际消费快照对应。batch 中 Y 首发无引用且对端已追加，恢复两条引用后仅 Y 待办。new_local 中新增成员留待下一次发布。以上均核对退出 1、两次离线读回和原成功时间。没有剩余任务的单纯写回仍退出 0。partial、missing_echo、旧确认、改名及分叉保护均复验通过。
- initial_missing_and_restore 两缺项同时存在时，暂缓不创建、不发布、不推进基线，离线两次仍保留原缺项集合与成功时间，指定补回一项后另一项仍待决。移动、拒绝未授权来源、加入、映射、交接重试与批次保护按上述筛选复验。
- 根目录 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 均退出 0。顶层 291 通过、0 失败、160 忽略、6 组零测试，另计 publication::reopen 子进程与提交前专项各 1 通过。

SYN-02-04 两项集成后已实现、已有实测，正式验收未判定。仅 macOS 开发验证，未执行全套扩展、跨平台、双机共享挂载、真实模型及工具落点验收。标题同步依赖待独审和合并证据核对。

<a id="increment-archive-pending"></a>

### 2026-12-31 TEST-16 PR #142 恢复期间的归档待办

[GitHub Codex P2](https://github.com/thundax-lyp/macaron/pull/142#discussion_r5101707685) 指出共同引用恢复时忽略仅归档变化。基线 `080b286116847c1ee162e40c51991b51b81a47d2`，沿用[上一轮环境、四项基础检查和联合专项命令](#increment-deferred-summary)。恢复时对照本机发布快照，分别比较本机投影及对端成员的轮数和归档状态，归档变化保留为待办。保留原生交接及归档确认流程，恢复引用本身不替用户执行归档。

- 生产版本 `3ef484d21e216192690f61c835d972dd6c40177d` 加测试文件 Git 对象 `7dfe69dd7b91495b42d1de007364fca37e3d4dfd`，在 crates/ 执行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- --ignored initial::sync_increment_pending --exact`，0 通过、1 失败、144 过滤，退出 101。仅归档 Y 后回退 X 的共同引用，预期同步退出 1，实际退出 0。
- 修复后 crates 树 `febe26506e53704acc3ae3e7315f4cb0b73da276`，同命令 1 通过、0 失败、144 过滤，16.91 秒。A 已发布 X、Y 后用 thread/archive 归档 Y，模拟 X 写回中断。重试退出 1，baselineAdvanced 为真，仅 Y 位于 paused。两次 status --offline 读回 sync 失败、pending 只有 Y，lastSyncAt 保留原值。两条引用逐字节与本次发布一致，Local、两端目标及创建回执与修复前一致。通过 thread/unarchive 恢复样本后继续验证无待办写回和双向增量。对端归档比较随同修正，未单独注入镜像中断。
- 最终树四项基础检查均退出 0。Rust 顶层 291 通过、0 失败、160 忽略、6 组零测试，publication::reopen 子进程及提交前专项各 1 通过。联合专项 63 通过、0 失败、82 过滤，390.72 秒，含上轮单列的合成 Git 恢复链 1 项，退出 0。相对 main 生产 388 行、测试 443 行，共 831 行。

SYN-02-04 已实现、已有实测，正式验收未判定。限 macOS 开发验证，其他缺口沿用上一轮。旧 HEAD 的独审和 GitHub 审阅结论不转用。

<a id="evidence-syn-02-05"></a>

## SYN-02-05 同步标题

| 现行需求号 | 旧样本号 | 适用条件 | 开发状态 | 验证状态 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|---|---|---|
| [SYN-02-05](../../10-requirements/REQ-SYNC.md#syn-02-05) | [TEST-25](../READINESS-PROJECT.md#test-25) | macOS Local 活动文本会话 | 已实现 | 已有实测 | — | [双向改名及续写](#title-local)及[归档交叉复验](#title-archive)、[交接期间再次改名](#title-window)、[恢复期间标题待办](#title-pending) | 双机、Linux 和正式验收待验证 |

<a id="title-local"></a>

### 2026-12-31 双向改名及续写

#### 版本与验证条件

基线 `09fe5159ecf21b0a3908a07334cc1edbf8fd0f03`，被测 crates 树 `a43e171322f933e9b64cf4441b1af594bc884982`。macOS 26.5.1 arm64，Rust 1.99.1、pnpm 12.15.0、LA03_CODEX 为官方 0.180.0。每例在独立临时目录建立 A、B 两套 HOME、CODEX_HOME、项目及测试 Local，使用合成文本和独立环回模型端口。宿主只经 App Server stdio RPC 操作。入口为 [initial.rs](../../../crates/macaron-cli/tests/sync/initial.rs) 的 incremental，CLI sync --project 配合原文确认。故障注入直接驱动 Core Sync。

#### 开发轮次

初次接入时编译失败，校正标题比较所在的正式同步分支。初版在 crates 运行 `RUST_TEST_THREADS=1 cargo test -p macaron-cli --test projects -- --ignored initial::sync_title initial::initial_rename`，3 通过、3 失败、144 过滤。left_append、right、right_append 未得到 titleVerified，非空会话缺项目列表依据。补齐列表核验后 6 通过、144 过滤。改用独立连接重新投影并单独保存标题依据，补写前变化和发送失败，7 通过、144 过滤。再增加反向改名和后续交接读回，7 通过、144 过滤。最终树另核实中间确认版本的原文前缀。

#### TEST-25 写入与独立读回

| 样本 | 预期 | 实测与独立读回 |
|---|---|---|
| sync_title_left、right | A、B 交换改名，原 ID 保留 | 各 1 个原生目标。titleVerified 退出 1，titleBaselineAdvanced 为 true。重开本地共同记录，前 8 项含归档和历史偏移全部不变，标题依据改变。新宿主 thread/read 按原 ID 读到新名称，原生轮次逐项相同，未进入归档列表。接收方发布后再次改名，原发送方跳过中间确认轮仍读到第二个名称 |
| left_append、right_append | 对端多 1 轮仍接收标题 | 接收端先追加，再按原 ID 读回改名前后全部原生轮次相同，归档状态和目标集合不变。确认发布退出 0，独立重开 Local 清单和原文，初始及追加用户消息依序各 1 次，原事件为前缀。回传增量经既有交接产生后继目标，新 ID 也读到同一标题和两轮逻辑历史。重试退出 0，目标、创建回执、存储与身份引用均未增加 |
| conflict | 双方异名不代选 | 连续两次 titleConflict，双方分别重开仍各自保留名称，共同记录不变 |
| race | 失败或写前变化不得误推进 | 仅在 Transport 发送 thread/name/set 前拒绝，得到 titleReceiptUnknown，原目标仍无名称。再在写连接建立时用独立 RPC 改名，得到 titleChanged，保留并发值。两次重开历史和共同记录均未变化 |
| initial_rename | 区分首次接收与已交接 | 首次发布前改名两次 dependencyReview。已发布目标改名进入新原文确认，旧确认不能发布。两组按 ID 读回本地名称及零轮状态，存储和身份引用不变 |

#### 最终检查与限制

- 根目录 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 均退出 0。工作区顶层 291 通过、0 失败、166 忽略，6 组零测试不算业务证据。publication::reopen 子进程和提交前分页专项各 1 通过。
- crates 下 `RUST_TEST_THREADS=1 cargo test -p macaron-cli --test projects -- --ignored initial::sync_title initial::initial_rename initial::initial_archive initial::sync_increment initial::initial_lost_receipt` 共 29 通过、0 失败、122 过滤，213.46 秒。含上述 7 例和续写、归档、交接回执回归。相对基线新增生产 235 行，测试 185 行。
- 只覆盖本机两套隔离身份、活动纯文本会话和官方宿主可写的 name。标题写入 RPC 不提供条件更新，最后一次读取与写入之间的外部竞争无法原子排除。未执行整套 Local 扩展、媒体、Git、S3、跨平台、双机、真实模型或正式验收。零轮交接的历史按逻辑原文读回，未将其计为重建的原生轮次。

<a id="title-archive"></a>

### 2026-12-31 TEST-25 标题同步后连续归档、解档

同[上一轮](#title-local)基线、环境和隔离方式。为核对静态自审发现的交接投影问题，在 `698a1028a4a544f0edddd8a7a8a62c26e8a52841` 的生产代码上新增两个样本。运行 `RUST_TEST_THREADS=1 cargo test -p macaron-cli --test projects -- --ignored initial::sync_title_archive`，0 通过、2 失败、151 过滤。首次发布已有标题的 named 在归档确认前返回 dependencyReview。交接后改名的 renamed 在归档发布前返回 noCommonVersion。修复后先按发送方已同步回执的顺序复跑，2 通过、151 过滤。

最终 crates 树 `9016fe122ab04805e3194ba8fb0fe08b4ea05de6` 进一步覆盖接收端已发布同名回执、发送方尚未再次同步便归档的顺序。仅在共同记录和双方发布值可核对时按已确认名称比较旧交接，原文与内联表示仍分别验证，原生目标和名称必须匹配。

- 两组均在 A、B 互换来源后依次归档、解档，再由 A 归档、B 解档。逐次核对 archiveConfirmation、单独确认、archiveVerified、独立读回和旧许可拒绝。按原生 ID 重开，双方标题保持，A 的一轮原消息与 B 的零原生轮次不变，A 列表和 B 唯一附件所有者的归档值同步切换，项目状态不变。共同记录仅推进归档字段，标题依据与原交接保持。发布及无变化重试后复核存储与引用。
- 另测取消后复用旧许可、确认前目标再次改名。后者返回 dependencyReview，原生目标保留再次修改的名称、仍未归档，共同记录不变。
- 上轮四项基础检查均退出 0。工作区顶层 291 通过、0 失败、168 忽略，6 组零测试。publication::reopen 子进程、提交前分页专项各 1 通过。重跑上轮完整专项命令，31 通过、0 失败、122 过滤，257.42 秒。相对 main 新增生产 304 行、测试 233 行，超出原估算用于交接名称核实和连续归档解档回归。
- SYN-02-05 已实现、已有实测，正式验收未判定。环境和未覆盖项沿用上一轮，未扩展归档决策范围。

<a id="title-window"></a>

### 2026-12-31 TEST-25 后继目标发布前再次改名

环境与[双向改名及续写](#title-local)相同。先在 `fcdae69d661f9dc215b3352fc946b11d9706c5db` 的生产代码上执行新增样本。crates 下运行 `RUST_TEST_THREADS=1 cargo test -p macaron-cli --test projects -- --ignored initial::sync_title_window`，1 通过、1 失败、153 过滤。active 在原活动会话单方改名后返回 titleChanged，未得到 titleVerified。independent 保留后继目标独立改名。修复后在 crates 树 `d4436e95c94e9bfefa43cd4cb1ef344489077e12` 补核写入依据和回传读回，同命令 2 通过、0 失败、153 过滤。

| 样本 | 预期与操作 | CLI 和重开读回 |
|---|---|---|
| sync_title_window_active | 两端确认 T1 后，B 追加一轮并发布。A 接收后继目标，写入 T1 并核实。发布前只将 A 原活动会话改为 T2 | 首次 titleVerified 后原记录前 9 项不变，新增依据对应 B 的交接版本、A 后继原生 ID 和 T1 摘要。再次同步返回 titleVerified，依据只更新名称摘要。逐个重开 A 原目标、后继目标和 B 目标，依次读到 T2、T2、T1，均未归档，三处原生轮次与改名前一致。发布后临时依据移除，交接绑定后继 ID，共同标题仍为 T1。B 接收 T2 后发布，A 再同步，双方标题依据相等且已离开 T1。两端重开 Local 原文，初始和追加消息各一次，顺序不变，重试不增加目标或回执 |
| sync_title_window_independent | 交换方向，B 原活动会话改为 T2，后继目标另改为 T3 | 两次重试均返回 titleChanged，逐个重开 B 原目标、后继目标和 A 目标，依次保留 T2、T3、T1。均未归档，原生历史、目标集合、创建回执、共同记录与临时依据不变 |

按[归档交叉复验](#title-archive)相同命令重跑四项基础检查，均退出 0。工作区顶层 291 通过、0 失败、170 忽略，6 组零测试。publication::reopen 子进程和提交前分页专项各 1 通过。按[首轮完整专项命令](#title-local)重跑，33 通过、0 失败、122 过滤，272.75 秒。相对 main 新增生产 327 行、测试 323 行，增加了后继目标写入依据及正反向交接窗口验证。SYN-02-05 已实现、已有实测，正式验收未判定。原生 RPC 最后读写间的并发窗口和前述平台范围限制仍在。

<a id="title-pending"></a>

### 2026-12-31 TEST-25 共同记录恢复期间的标题待办

按[GitHub 审阅意见](https://github.com/thundax-lyp/macaron/pull/143#discussion_r5102213810)补测。沿用[本机双身份环境](#title-local)，在 `55fa485039817888c6ca2cb7015471ada302baf3` 的生产代码上加入 sync_title_pending_local、sync_title_pending_remote。在 crates 运行 `RUST_TEST_THREADS=1 cargo test -p macaron-cli --test projects -- --ignored initial::sync_title_pending`，0 通过、2 失败、155 过滤。两例均在仍有标题差异时错误退出 0。修复后 crates 树 `09c4f5bc15d6f810f0b3943e2c96bbe9e232c231` 同命令 2 通过、0 失败、155 过滤。

| 样本与预期 | 操作与独立读回 |
|---|---|
| remote，修复 X 时保留对端 Y 的待接收标题 | A 发布 X 的追加轮次，B 接收 X 并单独改名 Y 后发布。仅将 Macaron 的 X 共同引用还原至发布前模拟写回中断。A 运行 sync 退出 1，只修复 X，data.paused 仅 Y。重开两端 Y 的原生 ID，标题和历史均未改变。共同引用与先前完整记录一致，存储、目标及创建回执不变。连续两次 status --offline 均返回失败和待办 Y，lastSyncAt 未推进。下一次 sync 才返回 titleVerified，原文确认后按 ID 读到 Y 新标题，原生轮次不变 |
| local，修复 X 时保留本机 Y 的待发布标题 | A 发布 X 的追加轮次后仅在本机改名 Y。同样模拟 X 中断。相同的恢复、离线状态和拒写断言通过。下一轮确认发布，重开 Y 保留本机名称和原轮次。两例发布后重试均退出 0，引用及存储不变，重开 Local 中 X 初始与追加消息依次各 1 次 |

与[交接窗口复验](#title-window)相同的四项基础检查均退出 0。工作区顶层 291 通过、0 失败、172 忽略，6 组零测试。publication::reopen 子进程和提交前分页专项各 1 通过。[完整专项](#title-local) 35 通过、0 失败、122 过滤，285.81 秒。相对 main 新增生产 335 行、测试 396 行，新增范围为恢复待办判定及本机和对端两个回归样本。SYN-02-05 已实现、已有实测，正式验收未判定，原生 RPC 非原子窗口和前述平台限制不变。
