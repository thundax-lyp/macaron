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
