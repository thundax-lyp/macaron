# SYN-01 首次同步开发证据

[需求](../../10-requirements/REQ-SYNC.md#req-syn-01) · [分册](../READINESS-SYNC.md#syn-01) · [判定口径](../CURRENT-READINESS.md#判定口径)

## S13 批次与观察证据开发验证

macOS arm64，基于 59d8235 的 S13 工作区，Local 隔离存储、合成会话、LA03_CODEX 0.180.0。预期观察证据只在同一现场复用，缺失、交接、增量恢复、来源授权、跨项目移动和写后读回仍遵循原判定。

- 根目录 `pnpm run check:rust` 通过，`pnpm run test:rust:fast` 340 项通过、217 项忽略、8 个零测试目标。
- 在 crates 执行 `cargo test --locked -p macaron --test projects -- --ignored initial:: candidates:: authorization:: cross_project:: sync_pair_default_move verify_linked latest_formal_result --skip status_mixed_coordination --test-threads=3`，123 项通过，360.09 秒。
- 在 crates 执行 `cargo test --locked -p macaron --test projects -- --ignored status_mixed_coordination --test-threads=1`，80 会话混合状态通过，375.42 秒。两批并行运行，时长不作性能对比。

本轮复用范围由调用链核对，未计量实际 I/O 次数和峰值内存。未运行 Linux、跨平台矩阵及全量 CI，不更新正式验收结论。

## S12 基线与交接开发验证

macOS arm64，基于 59d8235 的 S12 工作区，Local 隔离存储、合成会话、LA03_CODEX 0.180.0。预期同版摘要冲突拒绝复用，跨版本另查历史，移动时原项目退出目标发生变化须暂停。标题及归档变更仍须核对写入目标并独立读回。

- 根目录 `pnpm run check:rust` 通过，`pnpm run test:rust:fast` 340 项通过、217 项忽略、8 个零测试目标。新增 publication_requires_the_same_member_or_history_evidence 通过。
- 在 crates 执行 `cargo test --locked -p macaron --test projects -- --ignored initial:: --skip status_mixed_coordination --test-threads=3`，72 项通过，含 moved_append_changed_retired、增量恢复、归档及标题竞态。
- 同一入口单独执行 `cargo test --locked -p macaron --test projects -- --ignored status_mixed_coordination --test-threads=1`，80 会话混合状态通过，324.39 秒。

本轮未运行 Linux、跨平台矩阵及全量 CI，不更新正式验收结论。

<a id="init-sync"></a>

## 初始化与同步调度 2027-01-01

[Core 协调测试](../../../crates/macaron-core/tests/domain/sync/coordination.rs)覆盖授权代次、项目选择和观察差异。[本机记录故障测试](../../../crates/macaron-runtime/tests/integration/identity.rs)区分缺失、损坏、并发冲突和写入回执丢失。两组均通过，仅作为开发证据。

运行标识 `init-sync-separation`。基于 59d8235 的工作区，macOS arm64、Local、Codex CLI 0.180.0。使用 [projects 合成设备](../../../crates/macaron/tests/sync/initial.rs)，每端独立 HOME、CODEX*HOME 和测试项目。指定 LA03_CODEX 后从 crates 执行 `cargo test --locked -p macaron --test projects -- --ignored initial::init* --test-threads=4`，4 项通过。

- SYN-01-02、SYN-01-04 / TEST-15。双空 Sync 自动建关系，重复 Init 不写。增加有历史的来源后，正式 Sync 返回 INIT_REQUIRED。预演、取消和错误答复均不改变本机状态。业务 RPC Init 确认后仍无共同记录，存储逐文件一致，Sync 单独询问接收。
- SYN-01-04 / TEST-15。来源含多个项目时拒绝无效选择。确认一个来源项目后再增加其他项目，Sync 仍只接收已选项目的会话，后续同步沿用该映射。
- SYN-01-04 / TEST-15。补充执行 `initial::initial_masked_and_revoked`。撤权后旧接收确认不能写入，重新授权同一设备后按原来源执行 Sync 返回 INIT_REQUIRED。
- SYN-01-04 / TEST-15。破坏本机关系对象，Init、Sync 和 Sync 预演均返回 INIT_STATE_INVALID，未覆盖损坏对象或写入存储。恢复对象后可再次核实。
- SYN-01-06 / TEST-21。仅备份后删除本机会话，自动初始化暂停。Sync 不能代答 Init。新增会话后旧答复失效，重新确认关系后未补回缺失历史、未发布、未建共同版本。

以上仅覆盖本机隔离样本。未验证 Linux、Windows 或真实双机。原有证据的命令和结果对应各自记录的构建。

### 同步对象开发验证 2027-01-01

同一 macOS arm64 Local 合成环境，按[同步对象与不变量](../../30-designs/SYNC-DESIGN.md#5-同步对象与不变量)核对。基准取本分支拆除首次同步专用路径后的工作区，不将此前的 Init 改动计为去重。下表按三个包的 src 目录统计 Rust 文本行，含注释和空行，内嵌测试净变化为零。

| 阶段                 | Core | Adapters | Runtime | 合计 |
| -------------------- | ---: | -------: | ------: | ---: |
| 关系、基线与存储收敛 | +288 |      +75 |    -211 | +152 |
| 按对象合并业务规则   | +281 |        0 |    -270 |  +11 |
| 两阶段合计           | +569 |      +75 |    -481 | +163 |

- [对象读取](../../../crates/macaron-core/src/snapshot/objects.rs)取代 Backup 上传、Restore 单包、Sync 图片定位和遮盖回执各自的读取与摘要核对。项目绑定、设备来源、关系和基线复用本机条件写入。调用者仍负责授权与业务读回。
- [轮次分组](../../../crates/macaron-core/src/session.rs)和[前缀比较](../../../crates/macaron-core/src/sync/lineage.rs)取代候选选择、Restore 交接和 Sync 增量的重复扫描。Restore 交接仍核验继承来源。Sync 与 Restore 移动检查共用单次移出规则。
- Runtime 直接查找快照成员、采集会话及同时检查跳过项和项目归档的代码分别从 25、9、14 处降到 0。模型声明、成对发布比较和接收前复核的迁移不计入去重点。没有整文件纯移动。
- 三包之外 App Server 调度与结果转换净增 55 行。独立测试净增 179 行，包含 [Core 协调测试](../../../crates/macaron-core/tests/domain/sync/coordination.rs)和[存储故障注入](../../../crates/macaron-runtime/tests/integration/identity.rs)。文档单独维护。
- `pnpm run check:rust` 通过。`pnpm run test:rust:fast` 通过 308 项，失败 0 项，忽略 217 项，8 个测试目标运行 0 项。覆盖离线撤权与重授代次、错误清单、基线逆序、移出后回归及缺失证据。未验证 Linux、Windows 和真实双机。
- 原生开发回归曾有批次重叠。含来源授权的 123 项中 120 项通过，两个 `verify_linked` 用例和 `latest_formal_result_survives_restart` 失败。移动和增量等 61 项中 57 项通过，`sync_increment_missing_echo`、`sync_increment_mixed`、`sync_increment_new_peer`、`sync_increment_partial` 失败。均在 [wait_turn](../../../crates/macaron/tests/support/official.rs) 收到 `failed`，预期 `completed`。按原名过滤并用 `--test-threads=1` 复跑，3 项和 4 项均通过。并发失败原因未确定。各轮用例有重叠，数量不累加。
- 前两阶段工作区停止其他测试批次后，在 crates 单独执行 `cargo test --locked -p macaron --test projects -- --ignored initial:: candidates:: authorization:: cross_project:: sync_pair_default_move verify_linked latest_formal_result --skip status_mixed_coordination --test-threads=5`，123 项通过，0 失败，80 项未选择，耗时 253.29 秒。80 会话的 `status_mixed_coordination` 在此前构建通过，该阶段构建没有复跑。

### 同步对象状态约束与复核 2027-01-01

沿用上述本机隔离环境。以第二阶段结束时的工作区为基准。按 Rust 源文件文本行统计，含空行和注释，独立测试及内嵌测试单列。

| 生产代码变化                 |  Core | Adapters | Runtime | 合计 |
| ---------------------------- | ----: | -------: | ------: | ---: |
| 本轮                         |  +860 |       +3 |    -361 | +502 |
| 拆除首次同步路径后的三轮合计 | +1429 |      +78 |    -842 | +665 |

- 原设备授权、Init 选项和 Sync 预演分别检查来源。[来源策略](../../../crates/macaron-core/src/sync/sources.rs)统一校验授权代次和项目选择。Runtime 在锁内重读，只有 Init 保存关系。
- 候选历史改为每对比较一次。Backup、Restore 和 Sync 共用快照成员定位和原文核验。相同内容不能替代来源凭据。
- 原增量、交接、标题和归档分别解释数组字段。[基线](../../../crates/macaron-core/src/sync/baseline.rs)统一约束活动会话、退出记录、字段回执与版本推进。适配器保留数组编解码和条件写后读回。跨数据集的待确认标题在变更前被拒绝。
- 传输和读回共用 [Recovery](../../../crates/macaron-core/src/sync/coordination.rs) 的成员范围。观察缓存去掉重复汇总，详情和总数从同一组事实生成。重复身份、未知变化和跨项目移动由 Core 判断。
- 没有整文件纯移动。关系、基线和观察类型的迁移计入包间变化，不作为去重成果。增加的代码包括私有状态访问、合法转换和证据检查。App Server 净变化为零。独立测试增加 311 行，Runtime 移出内嵌测试 13 行（含分隔空行），测试合计增加 298 行。
- Core 协调测试 12 项通过，覆盖无效变更的原子性、缓存重载、恢复范围与历史证据。分阶段的 38 项与 123 项原生回归均通过，与下列复跑有重叠，不累加。
- `pnpm run check:rust` 通过。`pnpm run test:rust:fast` 通过 314 项，失败 0 项，忽略 217 项，8 个测试目标为 0 项。隔离源码副本执行 `pnpm check:repo` 通过。
- 取消上一阶段的 status_mixed_coordination 过滤后，以 5 线程运行 124 项，123 项通过（含 80 会话混合状态）。sync_title_window_independent 在准备授权时等待已退出子进程的输出，手动终止测试进程，批次未通过。未确定挂起根因。
- 增加跨数据集标题变更前检查后，在 crates 用相同的 cargo test --locked -p macaron --test projects -- --ignored 入口分组复跑。`initial:: --skip status_mixed_coordination --test-threads=3` 通过 72 项，含此前挂起项。`candidates:: authorization:: cross_project:: sync_pair_default_move verify_linked latest_formal_result --test-threads=3` 通过 51 项。两组失败均为 0。80 会话场景未在该修正后复跑。未做跨平台或真实双机验收。

### 增量接收和中断恢复复核 2027-01-01

- [增量取证](../../../crates/macaron-runtime/src/sync/execution/increment.rs)提供本机、对端和已交接版本证据。Baseline::reception 同时确定接收动作、来源与消费位置。删除 Runtime 的前缀覆盖和交接优先判断，不再重复查询当前版本是否已交接。
- [传输规划](../../../crates/macaron-runtime/src/sync/execution/transfer.rs)将候选接收清单交给 Recovery::resolve。领域对象持有有效清单，在构造批次时统一收敛增量动作，删除传输层对 receive 和 consumed 的二次改写。独立读回仍须验证实际交接结果。
- 对第三轮末工作区统计生产代码，Core +104、Runtime -7、Adapters 0，净增 97 行。独立测试 +99 行，设计文档 +2 行，验证记录另计。无整文件移动。未计入并行任务的架构检查和开发依赖。
- 同一隔离环境下，Core 协调 13 项通过，含中断后对端追加、严格前缀与继承回显的区别、普通接收与缺失候选并存、新成员与重放并存。Rust 格式、检查和 Clippy 通过。快速测试 315 项通过，失败 0，忽略 217，8 个目标为 0 项。
- 在 crates 运行 `cargo test --locked -p macaron --test projects -- --ignored status_mixed_coordination --test-threads=1`，80 会话场景通过，273.47 秒。随后相同入口改用 `initial:: candidates:: authorization:: cross_project:: sync_pair_default_move verify_linked latest_formal_result --skip status_mixed_coordination --test-threads=3`，123 项通过，331.78 秒。两组合计 124 项，失败 0。覆盖之前挂起的标题用例，未查明原五线程挂起原因。未验证 Linux、Windows 或真实双机。

### 恢复批次单一结果与代码量复核

[Recovery](../../../crates/macaron-core/src/sync/coordination.rs) 按快照顺序消费逐项取证结果。原 [Check](../../../crates/macaron-runtime/src/sync/execution.rs) 独立持有的增量表已删除。resolve 不再修改外部 Reception。重放名单从每项动作推导，补回目标复用唯一接收项，缺失名单从 Transfer 和 Readback 中删除。传输、移动、元数据、写前重查及独立读回使用同一批次。标题回执只能刷新对应指纹。

- [传输规划](../../../crates/macaron-runtime/src/sync/execution/transfer.rs) 把接收清单、增量及恢复范围一起纳入确认凭据。新成员取证时短暂借用已计划的会话标识，批次中不保存该索引。
- 删除仅为修复比较创建的 PublishedFields。批次直接核对 ThreadInfo，保留对端可较短、本机长度必须相等及字段必须一致的规则。前缀后的本机追加复用完整轮次校验，取消前缀与自身比较。
- [读回](../../../crates/macaron-runtime/src/sync/execution/readback.rs) 在同一次独立读回内复用已重新核实的原文。写前授权、锁内重读、写后打开发布对象、基线条件提交和结果复核均保留。预演与读回共用已有 Observation 的构建与保存，删除 Transfer 上分散的来源、总量和汇总参数。

| 三包生产代码净变化             |  Core | Adapters | Runtime | 合计 |
| ------------------------------ | ----: | -------: | ------: | ---: |
| 本轮相对第四轮末               |   +80 |        0 |    -115 |  -35 |
| 拆除首次同步专用路径后至本轮末 | +1613 |      +78 |    -964 | +727 |

统计采用相同工作区的阶段快照，按 src 中 Rust 文本行计，含注释和空行。Runtime 本轮原始差额为 -114，另计内嵌测试 +1。独立测试 +43，测试合计 +44。设计与本节记录单列。无整文件纯移动。Increment 字段和既有核验逻辑在包间的迁移不作为去重收益。不含并行架构检查改动。

五轮累计的增量按目录分解如下。

| 范围               |  Core | Adapters | Runtime | 合计 |
| ------------------ | ----: | -------: | ------: | ---: |
| 各包 src/sync/     | +1343 |        0 |    -878 | +465 |
| 各包 src/snapshot/ |  +193 |        0 |     -55 | +138 |
| 其余 src           |   +77 |      +78 |     -31 | +124 |

前几轮将运行时判断改成显式状态转换，增加了字段访问、来源代次、回执、归档检查点及版本有效性校验。旧调用者仍需采集证据与执行写前复核，且一度并存独立的重放索引、增量和接收结果。新增文件的总长度包含迁移，不能直接当作新增业务逻辑。第一至第五轮的生产净变化依次为 +152、+11、+502、+97、-35。

- 同一隔离环境下，Core 的 sync 测试通过 23 项。检查显式补回冲突、普通接收顺序、新成员与重放并存、已准备交接、指纹更新、重复增量及不完整字段。`pnpm run check:rust` 通过，`pnpm run test:rust:fast` 通过 320 项，失败 0，忽略 217，8 个目标为 0 项。快速测试总数含同一工作区内的架构检查。
- 沿用上一节的两条原生回归命令并串行运行。3 线程组 123 项通过，341.97 秒。单线程的 80 会话混合状态场景 1 项通过，261.99 秒。合计 124 项，失败 0。隔离源码副本运行 `pnpm check:repo` 通过。此前五线程挂起原因未确定，本轮未做跨平台或真实双机验收。

### 修复成员资格复核

[Recovery::repair_member](../../../crates/macaron-core/src/sync/coordination.rs) 统一增量筛选和读回资格。延后投影不影响新增成员参与读回。[跨项目移动](../../../crates/macaron-runtime/src/sync/execution/movement.rs) 仍在构造批次前排除重放。相对第五轮生产代码减少 2 行，领域测试增加 8 行，未增加状态或包装层。

同一隔离环境下，Core 协调测试 13 项通过。`pnpm run check:rust` 通过。`pnpm run test:rust:fast` 通过 320 项，失败 0，忽略 217，8 个目标为 0 项。在 crates 运行 `cargo test --locked -p macaron --test projects -- --ignored initial::sync_increment sync_pair_default_move verify_linked --test-threads=3`，16 项增量及 3 项移动通过，失败 0，过滤 184，耗时 78.51 秒。上节 124 项结果对应第五轮，未在本次局部调整后全量复跑。

### 基线资格与观察状态复核

- [Baseline](../../../crates/macaron-core/src/sync/baseline.rs) 的 continue_from 和 advance_from 各自调用 accepts_prior，分别验证计划行和重新读取的旧记录。后者单独检查版本顺序、新成员限制及待确认标题。交接通过 accepts_handoff 核对，标题回执通过 TitleReceipt::fits 核对。存储和变更入口口径一致。适配器在 valid 通过后只负责编码成对归档证据。
- [State::status](../../../crates/macaron-core/src/sync/coordination.rs) 同时为逐项明细和汇总提供判定。原 Counts 改为共用的 Status，布尔值和计数使用相同字段。缺失观察时已同步数未知，仅未核实时仍能统计已同步数。恢复资格沿用 repair_member。
- 本轮 Core -9、Adapters -1、Runtime -2，生产代码净减 12 行，领域测试增加 38 行，无纯文件移动。相对拆除首次同步路径后的累计生产净变化为 +713 行。新增断言覆盖两种变更入口、反序列化的无效凭据、拒绝跨项目或会话、分支不符以及未知观察和未核实的区别。
- 同一隔离环境下 Core 协调测试 13 项通过。`pnpm run check:rust` 通过，`pnpm run test:rust:fast` 通过 320 项，失败 0，忽略 217，8 个目标为 0 项。
- 按增量接收和中断恢复复核的两条命令串行复跑。3 线程组 123 项通过，341.90 秒。单线程 80 会话场景通过，262.51 秒。合计 124 项，失败 0。隔离源码副本执行 `pnpm check:repo` 通过。此前五线程挂起原因未确定，未验证 Linux、Windows 和真实双机。

### 归档候选状态和内容证据复核

- [ArchiveState::fits](../../../crates/macaron-core/src/sync/baseline.rs) 在确认候选状态及读写基线时分别核对待确认版本的设备与数据集、检查点分支及前一对象引用。确认先检查实际观察值，单独写入字段还要求应用对端值且旧基线相等。任何检查失败均不替换现有归档状态。
- 删除 fields::Archive 中间结果及 ArchiveUpdate 上重复的 apply、expected、remote 字段。只有双方不同且已有共同值才可选择一侧。双方不同且本机保留自己的变更时，对端仍处于共同值，待确认版本标记本机有待发布的变更。
- [Content](../../../crates/macaron-core/src/sync/coordination.rs) 取代可矛盾的 masked 和 digest 组合，统一判定仅查询、待核实媒体与可比较摘要。预演对来源集合先判断绑定和内容限制，离线观察保留归属、基线和原文核对。正式执行仍核验媒体、原生依赖及交接历史。摘要相等不授予写权限。
- 本轮 Core +3、Runtime -10、Adapters 0，三包生产净减 7 行，独立领域测试净增 63 行，无整文件移动。累计生产净变化 +706 行。Core 的 sync 测试通过 23 项，含两个布尔方向、旧记录变化、跨分支、待确认版本跨数据集、缺失前一引用、遮盖与媒体并存。Rust 检查通过，快速测试通过 320 项，失败 0，忽略 217，8 个目标为 0 项。
- 沿用上述原生回归命令串行运行，3 线程组 123 项通过，338.49 秒。单线程 80 会话混合场景通过，256.64 秒。合计 124 项，失败 0。隔离源码副本执行 `pnpm check:repo` 通过。未验证 Linux、Windows 和真实双机，原五线程挂起原因仍未确定。

### 缓存观察状态与资源判断复核

- 修复前在 Core 的 cached_observations_recompute_totals_and_reject_repeated_members 中复现。构造单成员缓存 Changed { local: false, remote: false } 后反序列化成功，拒绝断言失败 1 项。这是领域反序列化的反例，未证明现场执行会产生该记录或错误缓存能绕过存储封印。
- [State](../../../crates/macaron-core/src/sync/coordination.rs) 仅以 Compared 保存核实后的两个变化标记，是否同步由两侧都无变化推导。[现场分类](../../../crates/macaron-runtime/src/sync/execution/classification.rs) 与重载不再分别决定 Synced 和 Changed。缺少观察和 Unverified 继续分开。含旧标签的开发期可丢弃缓存按不可用处理，不影响共同基线。
- [Record::has_assets](../../../crates/macaron-core/src/snapshot/objects.rs) 统一 Sync、Backup、Restore 和查询的 8 处资源存在性判断。预演仍看完整回执的遮盖数和原文声明，增量在原文核实后仍要求成员未遮盖及索引未降级。观察、增量和正式接收共用版本范围组装。同次观察的目标版本复用已核实历史，直接回显由 returned_digest 核实本机历史。保留原生读回、授权和写前检查。
- 本轮 Core +4、Runtime -19、Adapters 0，生产净减 15 行，领域测试净增 26 行。范围组装函数从增量模块移至执行模块，移动本身不计去重。累计生产净变化 +691 行。Core 协调测试 14 项通过，含修复前失败用例、四种变化组合和资源遮盖优先级。Rust 检查通过，快速测试通过 321 项，失败 0，忽略 217，8 个目标为 0 项。
- 按上述原生回归命令串行复跑，3 线程组 123 项通过，335.18 秒。单线程 80 会话混合状态场景通过，258.37 秒。合计 124 项，失败 0。隔离源码副本执行 `pnpm check:repo` 通过。未验证 Linux、Windows 或真实双机，原五线程挂起原因未确定。

### 基线成员与标题分支复核

- 传输、观察分类和跨项目移动均经 [read_row](../../../crates/macaron-runtime/src/sync/execution/increment.rs) 进入 [Local 基线读取](../../../crates/macaron-adapters/src/storage/local.rs)。读取时以 baseline_bytes 核对内容和 valid。删除增量计划对同一不可变行中活动标识的重复排除。原生历史、目录、归档、活动与退出指纹、写前重读保持独立。
- [Baseline::matches_member](../../../crates/macaron-core/src/sync/baseline.rs) 统一会话标识和业务摘要判断。删除标题核对的成员遍历，传输、分类和移动复用 Snapshot::member 定位的成员。跨版本时 [same_member](../../../crates/macaron-runtime/src/sync/execution/handoff.rs) 仍核对共同版本和完整中间跨度，兄弟成员变化引起摘要变化不能直接判断分歧或通过。
- 修复前用同设备、不同数据集直接调用 TitleState::acknowledged，拒绝断言失败 1 项。实际入口已有基线命名空间与快照数据集校验，未证实真实路径串用。标题判断收进 Baseline::confirmed_title，检查基线与对端数据集，待确认引用再核对同一发布分支，允许同一分支后续版本。
- 相对第九轮 Core +16、Runtime -40、Adapters 0，生产净减 24 行，独立测试 +39 行，无整文件移动。累计生产净变化 +667 行。Core 协调测试 15 项通过，包含直接及交接活动会话与退出记录冲突、标题分支、版本及成员身份。Rust 检查通过，快速测试通过 322 项，失败 0，忽略 217，8 个目标为 0 项。
- 沿用上述原生回归命令串行运行，3 线程组 123 项通过，336.94 秒。单线程 80 会话混合状态场景通过，257.36 秒。合计 124 项，失败 0。隔离源码副本执行 `pnpm check:repo` 通过。未验证 Linux、Windows 或真实双机，原五线程挂起原因未确定。

### 归档来源及目标指纹复核

- 修复前直接向 [Baseline](../../../crates/macaron-core/src/sync/baseline.rs) 传入同设备、不同数据集的版本，归档观察返回 Some(true)，规划也成功，拒绝断言失败 1 项。常规路径按策略限定来源快照和基线命名空间，未证实正常同步可串用。观察与规划现在共用 archive_for，待确认版本也按相同的来源约束校验。待确认时观察返回未知，规划仍可核实中间版本。
- [本机存储](../../../crates/macaron-adapters/src/storage/local.rs) 使用 Baseline::matches 核对数据集、项目及会话。增量、归档、投影和读回删除各自对引用缺失的解释。只有缺失引用返回 Ok(None)，缺失对象、内容损坏和身份不符仍为 Corrupt。读回保留版本顺序和条件写入检查。
- 分类和接收复核共用 [Increment::expected_stamp](../../../crates/macaron-core/src/sync/coordination.rs)。[增量执行](../../../crates/macaron-runtime/src/sync/execution/increment.rs) 合并两套列表查找、列表外原生读取和指纹核验。跨项目移动仍只清理退出会话，标题写前仍单独核对活动标识。两种接收路径共用接收资格检查，保留各自的发布与项目依据。
- 相对上轮 Core +12、Adapters +3、Runtime -29，生产净减 14 行。领域测试 +36，存储集成测试 +14，无整文件移动。相对拆除首次同步路径后 Core +1637、Adapters +80、Runtime -1064，生产累计 +653 行，已剔除 Runtime 内嵌测试净减的 12 行。设计和验证记录单列。
- 同一隔离环境下 Core 同步测试 25 项、存储专项 1 项通过。Rust 格式、检查和 Clippy 通过，快速测试 322 项通过，失败 0，忽略 217，8 个目标为 0 项。沿用上述原生回归命令，3 线程组 123 项通过，349.58 秒。单线程 80 会话混合状态场景通过，251.12 秒。共 124 项通过。隔离源码副本运行 `pnpm check:repo` 通过。未验证 Linux、Windows 和真实双机，此前五线程挂起原因未确定。

### 继承轮次与中断重放

- [OriginTurn](../../../crates/macaron-core/src/session.rs) 统一核对数据集、设备、逻辑会话和轮次。精确回显再核实快照。删除 lineage::inherited_from、Baseline::receives 和增量恢复中的重复身份组合。较早版本仍须重开快照证明原文前缀和轮次覆盖范围。Restore 拼接和分叉核验共用 TurnInfo::origin，保留已有来源。
- 反例将第二个新增轮次的来源改成前一轮。旧路径用 extension 比较内容，拒绝断言失败 1 项。未证实常规操作可以产生该数据。[恢复规划](../../../crates/macaron-runtime/src/sync/execution/increment.rs) 按首个新增轮次定位历史版本并核实交接，重开后复用原文。[继承前缀](../../../crates/macaron-core/src/sync/lineage.rs) 比较完整内容并逐项核实新增跨度的精确来源。新成员从零开始核验。旧前缀仍由 Increment::normalize 在核对轮次标识后还原，批次资格和读回不变。
- 相对上轮 Core +6、Runtime -15、Adapters 0，生产净减 9 行，领域测试 +42 行，无整文件移动。相对拆除首次同步路径后生产累计 +644 行。设计和本节单列。
- 同一隔离环境，Core 同步测试 25 项通过。Rust 格式、检查和 Clippy 通过。快速测试通过 322 项，失败 0，忽略 217，8 个目标为 0 项。上述 3 线程命令增加 divergence:: 筛选，124 项通过，343.75 秒。单线程 80 会话场景通过，255.90 秒。共 125 项通过。隔离源码副本运行 pnpm check:repo 通过。未覆盖 Linux、Windows 和真实双机，原五线程挂起原因未确定。

### 项目间移动与归属裁决

- [预演](../../../crates/macaron-runtime/src/sync/sources/planning.rs) 在多项目采集间可能两次看到无旧归属的会话。diff 只允许一个项目，observed 拒绝重复本机标识，versions 按会话合并各设备版本。每个键只产生一行，diff_page 在全量统计后分页。未复现同一会话出现第二条 diff 动作。
- 修改前在 [first_move](../../../crates/macaron/tests/sources/selection.rs) 增加单项目 diff 捕获后移至未选项目的场景。与 project_moves、project_sync_diff、final_owner_disconnect 合计 4 项通过。两项目预演只计一项暂停，隐藏目标。单项目 diff 保留所选项目、观察及版本，changed 为 0、threads 和 skipped 均为 1，单项页无后续游标。
- [Ownership::resolve](../../../crates/macaron-core/src/sync/coordination.rs) 按会话合并移动和复核结果，归属未核实覆盖原移动建议。完整预演统一追加匿名项目行。diff 消费唯一的项目内行，保留原展示顺序。两次 moved_from 调用独立取证，复用错误处理。暂停动作及原因共用 decision 映射。
- 相对上轮 Core -2、Runtime -3、Adapters 0，生产净减 5 行。领域测试 +6，项目测试 +16，无整文件移动。拆除首次同步路径后生产累计 +639 行。设计及本节单列。
- 同一隔离环境下，Core 同步测试通过 25 项。Rust 格式、检查和 Clippy 通过。快速测试通过 322 项，失败 0，忽略 217，8 个目标为 0 项。原生 projects 按 authorization::、candidates::、cross_project:: 筛选，3 线程通过 47 项，失败 0，111.86 秒。隔离源码副本 pnpm check:repo 通过。本轮未重跑 80 会话场景、其他原生组、跨平台和真实双机。

### 原始前缀和发布跨度

- [基线](../../../crates/macaron-core/src/sync/baseline.rs) 对较早来源和已交接版本共用 prefix_len，拒绝空轮次、空原文、继承标记不同或事件不同。已交接版本另查同分支和正向延伸。extension 允许继承标记变化，不能替代精确前缀。[增量](../../../crates/macaron-runtime/src/sync/execution/increment.rs) 两个回调共用历史取证，只提交轮次及原文。同一规划内复用已读的本机原文，独立写前、写后核验保留。
- [VersionRef::span](../../../crates/macaron-core/src/snapshot/objects.rs) 按完整引用返回同分支闭区间。第一版直接使用包含终点的切片，相邻倒序返回空切片，拒绝断言失败 1 项。改为在起点及其后定位终点。基线允许同版，成员核验重开起点到末版之前并将检查点限制在闭区间，归档仅重开两端之间的版本，标题排除起点并包含末版。中断前驱仍要求最后两版相邻，未合并。
- 相对上轮 Core +10、Runtime -14、Adapters 0，生产净减 4 行，独立测试 +24 行，无整文件移动。相对拆除首次同步路径后生产累计 +635 行。设计和本节单列。
- 同一隔离环境下 Core 同步测试 25 项通过，Rust 格式、检查和 Clippy 通过。快速测试 322 项通过，失败 0，忽略 217，8 个目标为 0 项。沿用不含 divergence:: 的 3 线程命令，123 项通过，332.54 秒。单线程 80 会话场景通过，251.93 秒。共 124 项通过。隔离源码副本 pnpm check:repo 通过。未覆盖 Linux、Windows 和真实双机，原五线程挂起原因未确定。

### 补回顺序与批次取证

- [Transfer](../../../crates/macaron-runtime/src/sync/execution/transfer.rs) 保留基线及依赖核实，排除已有基线且缺失的非增量行。删除候选变量和二次遍历生成的增量 ID 集合。[Recovery::resolve](../../../crates/macaron-core/src/sync/coordination.rs) 消费缺失集合并按快照成员顺序取证。仅为符合指定范围的缺失行请求回显，首个通过后停止补回取证。普通接收优先，显式请求与普通接收冲突则暂停。无候选且有增量时才向新成员核验借出增量表。保留缺历史、依赖未核实和补回重查的不同结果。
- 删除缺失集合克隆和独立 restore 标志。补回标识从唯一接收项及缺失集合推导。确认凭据包含序列化批次，旧开发版本凭据未做兼容。[归档检查](../../../crates/macaron-runtime/src/sync/execution/archive.rs) 在首次中间版本命中时核实末版，后续命中复用同一次调用内的结果。中间版本逐一验证，未跨成员、授权或读回缓存。
- 相对上轮 Core +14、Runtime -16、Adapters 0，生产净减 2 行。独立测试净增 70 行，其中修复发布的字段测试从 fields 移至 coordination 共用增量样本，移动本身不计收益。生产无整文件移动。拆除首次同步路径后生产累计 +633 行，设计和本节单列。
- 同一隔离环境下 Core 同步测试 25 项通过，含候选顺序、回显失败后继续、指定非首个、混合普通接收及跳过新成员取证。Rust 格式、检查和 Clippy 通过，快速测试通过 322 项，失败 0，忽略 217，8 个目标为 0 项。沿用上轮原生命令，3 线程组 123 项通过，333.52 秒。单线程 80 会话场景通过，252.13 秒。共 124 项通过。隔离源码副本 pnpm check:repo 通过。未覆盖 Linux、Windows 或真实双机，未测量归档读取次数，原五线程挂起原因未确定。

### 接收来源与父版本复核

- [Recovery::source](../../../crates/macaron-core/src/sync/coordination.rs) 以已消费版本及轮次数为先，否则取核实过的准备版本或对端版本。准备版本由批次接管，仍有缺失成员时不采用。删除 Check 的独立准备表，准备版本随批次进入确认凭据。未兼容旧开发版确认凭据。
- [写前复核](../../../crates/macaron-runtime/src/sync/execution/revalidation.rs)、标题写入、[独立读回](../../../crates/macaron-runtime/src/sync/execution/readback.rs) 和跨项目移动复用来源判断。只有已消费前缀固定轮次数，其他情况在读回时取对端快照的成员轮次数。未接收新内容时按原交接同时核对父版本和目标标识。回执记录仍使用本轮来源。归档与复核共用 Increment::direct。
- 本轮 Core +16、Runtime -26、Adapters 0，生产净减 10 行，独立测试 +26 行。准备表在包间移动不计去重收益，无整文件移动。相对拆除首次同步路径后 Core +1681、Runtime -1138、Adapters +80，生产累计 +623 行。设计和本节单列。
- 同一隔离环境下 Core 同步测试 25 项通过，覆盖已消费前缀、准备版本、当前对端版本、缺失时排除准备版本和直接会话。Rust 格式、检查和 Clippy 通过。快速测试通过 322 项，失败 0，忽略 217，8 个目标为 0 项。沿用上轮原生命令，3 线程组 123 项通过，332.85 秒。单线程 80 会话场景通过，252.84 秒。共 124 项通过。隔离源码副本 pnpm check:repo 通过。未覆盖 Linux、Windows 或真实双机，原五线程挂起原因未确定。

### 父快照比较和基线独立重读

- [unchanged](../../../crates/macaron-runtime/src/sync/execution/increment.rs) 接受外部会话标识及预期 Baseline。接收前、标题写前、增量投影和已确认标题投影分别按当前数据集、基线项目、外部会话重新读取并比较完整行。存储专项增加项目和会话不符的断言。
- [compare_handoff](../../../crates/macaron-runtime/src/sync/execution/handoff.rs) 为分类、准备和回流按调用方的来源范围重开父快照。只有已确认名称可替换。历史相等仍由 VerifiedHistory::same 核对原生和内联两种表示。分类在未延续且版本不同时判断变化，执行另查目录包含和项目根路径，回流先核实每个继承轮次和回显。各自核验当前历史，不跨阶段缓存。
- [Baseline](../../../crates/macaron-core/src/sync/baseline.rs) 保存已确认交接及退出会话的约束。[Recovery](../../../crates/macaron-core/src/sync/coordination.rs) 决定本轮来源，未接收时核验既有目标必须按原交接重开。目标身份、当前内容等价和授予执行许可分别需要不同证据，本轮未增加 Core 接口。
- 相对上轮 Runtime -11、Core 和 Adapters 0，独立测试 +3 行。分类中的直连分支调整顺序，移动不计收益。相对拆除首次同步路径后生产累计 +612 行，设计与本节单列。
- 同一隔离环境下 Core 同步测试 25 项、存储专项 1 项通过。Rust 格式、检查和 Clippy 通过。快速测试通过 322 项，失败 0，忽略 217，8 个目标为 0 项。沿用上轮原生命令，3 线程组 123 项通过，334.25 秒。单线程 80 会话场景通过，253.19 秒。共 124 项通过。隔离源码副本 pnpm check:repo 通过。未覆盖 Linux、Windows 或真实双机，原五线程挂起原因未确定。

### 回流观察与原文复用

回流成功时，projection 和 classification 各取消一次本机原文重开，直连分类另取消一次对端重复核验。按调用链计数，未测底层读取次数。历史等价忽略归档，状态签名保留归档。直连仍排除降级、遮盖和带资源记录。目录绑定的父版本、写前授权与独立读回均重新取证。

本轮生产代码 Core +3、Runtime +4、Adapters 0，测试 +15，设计原位更新，无纯移动。Sync 领域 25 项通过，覆盖归档改变和缺失。Rust 检查通过，快测 322 通过、217 忽略、8 个零测试目标。macOS arm64 Local 原生三线程 123 项通过（333.67 秒），单线程 80 会话混合状态通过（251.56 秒）。未确定此前五线程挂起原因，未验证 Linux、Windows 或真实双机。

### 标题写入目标与回执

增量的接收角色只读取一次。活动目标核对原生戳并刷新戳，待交接目标核对原名。TitleUpdate 只携带本次要写的标题状态或交接回执。适配器 read_member 原已拒绝错误 ID，运行时写前也核实两条路径的目标 ID，写后独立读取并比较投影，再条件保存。未单独注入错误 RPC 返回。

本轮生产代码 Core +2、Runtime −2、Adapters 0，测试 +2，设计原位更新，无纯移动。Sync 领域 25 项通过，覆盖两类更新互不覆盖、空目标与跨数据集。Rust 检查通过，快测 322 通过、217 忽略、8 个零测试目标。macOS arm64 Local 原生三线程 123 项通过（334.69 秒），单线程 80 会话混合状态通过（254.04 秒）。此前五线程挂起原因未定，未验证 Linux、Windows 或真实双机。

### 改名资格与历史回执

Increment::rename 统一选择无需写入、活动目标与交接目标。删除公开 can_rename、TitleReceipt::verified，收窄 accepts_target。交接写入前后均检查来源、目标与原名，历史回执依旧可读。独立读回投影相符后用实读名称生成回执。TitleUpdate 是公开计划，调用方仍须保证 RPC 和写后取证真实、基线未换。Recovery::restamp 拒绝接收成员与空戳。

本轮生产代码 Core +30、Runtime −5、Adapters 0，测试 +44，设计原位更新，无纯移动。Sync 领域 25 项通过，覆盖空目标、已退出目标、异数据集、回执错配及换戳限制。Rust 检查通过，快测 322 通过、217 忽略、8 个零测试目标。macOS arm64 Local 原生三线程 123 项通过（357.47 秒），单线程 80 会话混合状态通过（252.14 秒）。未确定此前五线程挂起原因，未验证 Linux、Windows 或真实双机。

### 批次确认输入和基线公开接口

按固有公开方法统计，Baseline 27、TitleState 2、ArchiveState 0、Recovery 12、Increment 4。生产调用仅见于 baseline_bytes 的是 Baseline::business 和 receipt。valid 还检查旧基线，TitleState::confirmed 在 Core 初始化标题，两者跨包用途较窄。没有仅供测试调用的方法。保留基线形态校验和本地规范字节复核。归档 checked 与 previous 分别定位核验版本与旧记录，标题 pending 期间 key 保留共同值。

常规确认摘要覆盖原输入，避免长期保存完整批次的第二份 JSON。旧确认需重新生成。移动仍按原始凭据复核。准备版本与已消费前缀的轮次数来源不同，修复批次的新成员可同时延后和允许读回。历史轮次只在增量成立时复制。字段更新及读回共用 Check 的绑定，接收映射单独持有目标根。归档按映射投影，失败中止。标题需先保留原生列表证据，空映射投影失败返回 titleChanged。写前与写后各自重取、复核链接和版本。

本轮生产代码 Runtime −29、Core 和 Adapters 0，测试 0，设计原位更新，无纯移动。Rust 检查通过，快测 322 通过（含 Sync 领域 25 项）、217 忽略、8 个零测试目标。macOS arm64 Local 原生三线程 123 项通过（332.96 秒），单线程 80 会话混合状态通过（252.96 秒）。未测峰值内存，未确定此前五线程挂起原因，未验证 Linux、Windows 或真实双机。

### 本机基线具名编码

当前开发版以具名 JSON 对象替代本机位置数组。适配器直接序列化已验证的 Baseline，读时复核对象引用、范围、领域形态及规范字节。旧数组不迁移。移除 Baseline::business 和 receipt 两个仅供编码的访问方法，标题回执类型私有。独立原生断言仍从存储读取 JSON，按字段核实发布版本、交接、退出目标、偏移与回执。仅字段变更核对其余全部字段。身份存储测试增加实存非规范字节、非法退出集合的拒绝断言。

Recovery 与 Increment 只参与确认摘要，不读取本机基线格式。Recovery::resolve 对无增量项以输入会话唯一为前提。常规入口从仓储已验证成员唯一性的快照逐项索引，移动只传单成员。没有新建第二份去重集合。

本轮生产代码 Core +3、Adapters −26、Runtime 0，测试 +53，设计原位更新，无纯移动。Rust 检查通过，快测 322 通过（含 Sync 领域 25 项和身份记录测试）、217 忽略、8 个零测试目标。macOS arm64 Local 原生三线程 123 项通过（333.27 秒），单线程 80 会话混合状态通过（256.02 秒）。未确定此前五线程挂起原因，未验证 Linux、Windows 或真实双机。

### 成员唯一性与接收范围

快照、观察和历史轮次共用非空唯一标识检查，空集合仍由各自业务判断。来源索引借用原成员，分类和传输删掉按 ID 回查对端成员的步骤，跨来源规划才生成 Seen。

直接构造 Recovery 输入可重复传入无增量项，或让其与增量同名。生产入口中，移动只传单项，常规传输从已验证快照逐项取证，命中增量后跳过普通分支。稳定现场下普通接收没有依赖链接，下载增量在带映射的投影阶段跳过链接建立。两次依赖取证仍独立。Restore 以范围作成员资格检查并绑定确认，按所选快照成员执行，未发现重复写入路径。未另设去重集合。

本轮生产代码 Core −4、Runtime 和 Adapters 0，测试 +5，设计原位更新，无纯移动。Rust 检查通过，快测 322 通过（含 Sync 领域 25 项）、217 忽略、8 个零测试目标。macOS arm64 Local 原生三线程 123 项通过（331.91 秒），单线程 80 会话混合状态通过（252.87 秒）。未确定此前五线程挂起原因，未验证 Linux、Windows 或真实双机。

### 完整项目观察与目录版本

常规传输和仅查询分支在筛选会话前共用完整观察，独立读回也以最新目录版本和已核实的项目快照采集。候选分派要求完整原文证据，预演不保存，未证实按单会话筛选后写入仅查询缓存的问题。多来源局部计划不进入共同版本读回。配对原文与遮盖版的版本差异已由 initial_masked_and_revoked 实测，离线 remoteVersion 以目录最新版本为准。

缓存只存成员明细或已知总数。数量不符时只保留快照总数。未分类时不生成明细游标。旧开发版缓存失效，等待下次授权观察。本轮生产代码 Runtime +11、Core 和 Adapters 0，测试 +51（含内嵌 +46），设计原位更新，无纯移动。Rust 检查通过，快测 323 通过、217 忽略、8 个零测试目标。macOS arm64 Local 原生三线程 123 项通过（333.31 秒），单线程 80 会话混合状态通过（252.71 秒）。未确定此前五线程挂起原因，未验证 Linux、Windows 或真实双机。

### 试算、接管与观察时间

Group::dispatch 逐项试算时不再构造观察。多来源分支要求本机无旧发布和会话，原分类会遍历成员，但在 local 缺失处停止，未发现此处重复读取历史或原生调用。正式传输复用同阶段已计算的本机摘要，写后读回仍重新采集。观察时间随采集确定，保存仍复核授权并绑定授权摘要。

未发现同一观察连续保存两次。提前保存要求无答案且无单会话选择，补记接管要求已选择会话并在该分支返回。接收时 started 在确认通过后才置位，试算各自使用独立标记。pending_adoption_sync 实测首次接管刷新观察，重复执行保持观察 ID 和时间，错误答案不改变缓存。

本轮生产代码 Runtime −2、Core 和 Adapters 0，测试 +9（含内嵌 +2），设计原位更新，无纯移动。Rust 检查通过，快测 323 通过、217 忽略、8 个零测试目标。macOS arm64 Local 原生三线程 123 项通过（334.11 秒），单线程 80 会话混合状态通过（252.95 秒）。未确定此前五线程挂起原因，未验证 Linux、Windows 或真实双机。

### 恢复字段与延续目标重读

Recovery::pending 和延续分类共用 ThreadInfo::sync_fields。名称、标题和归档须一致，轮次数在本机和延续分类要求相等，恢复允许对端较短。未延续路径单独核对归档和交接历史。原始观察先对照计划戳，重新读取的副本先核对 ID，再由 prune 对照同一计划戳。原始观察、新副本和计划三方相等关系不变。按成功路径静态统计每份副本少算一次戳，未测实际耗时收益。

本轮生产代码 Core +5、Runtime −2、Adapters 0，领域测试 +9，设计原位更新，无纯移动。Rust 检查通过，快测 323 通过、217 忽略、8 个零测试目标。macOS arm64 Local 原生三线程 123 项通过（336.01 秒），单线程 80 会话混合状态通过（255.91 秒）。未确定此前五线程挂起原因，未验证 Linux、Windows 或真实双机。

### 本机缺失成员与配对清单

跨来源传输用同一次核验的目录最新清单确定缺失，用配对原文比较内容。候选选择复用已核验的遮盖版。完成证明失败仍停止，本机最新版本核验失败现在也返回 incompleteOrArchived。Init 和仅本机同步只加载本机清单，缺少合法会话 ID 时停止。领域断言覆盖缺失、齐全、跳过和归档。

传输、分类与补回借用同一现场的 ID 索引，写后重新采集。旧快照读取只保证 ID 唯一，未假设有序，prior.member 仍线性查找。未实测 I/O 次数和耗时收益。

本轮生产代码 Core +12、Runtime +4、Adapters 0，测试 +9，设计原位更新，无纯移动。Rust 检查通过，快测 323 通过、217 忽略、8 个零测试目标。macOS arm64 Local 原生三线程 123 项通过（335.97 秒），单线程 80 会话混合状态通过（254.77 秒）。未确定此前五线程挂起原因，未验证 Linux、Windows 或真实双机。

### 目录前缀和相邻版本配对

Restore 以所选代次的前缀调用 publication::check_marker，在传播失败前恢复目录尾部。Backup、目录核验和 Restore 共用 Snapshot::companion。Backup 只判断一次全员业务摘要是否相同。固定选择、Verify 的发布批次核验和恢复额外原文要求保留。Sync 的 archived 直接复用 candidates::selected。领域断言覆盖互补、同表示、未标明表示和读取失败。目录尾部恢复顺序经静态核对，未单独注入序列化故障。

本轮生产代码 Core +8、Runtime −29、Adapters 0，合计 −21。测试 +22，设计原位更新，无纯移动。Rust 检查通过，快测 323 通过、217 忽略、8 个零测试目标。macOS arm64 Local 原生三线程 125 项通过（含两个离线场景，336.64 秒），单线程 80 会话混合状态通过（256.86 秒）。未确定此前五线程挂起原因，未验证 Linux、Windows 或真实双机。

### 成员业务版本与投影范围

基线、相邻配对与备份复用共用 Member::matches_business。复用额外比较原文描述、会话信息、内容引用及遮盖数，仍独立重开凭据。新增领域用例核对时间和凭据变化、内容变化、业务摘要变化及改换会话。

计划与复核共用 Check::projection，排除已回流或本轮延后的成员。冲突检查提前至同一锁内的计划末尾，复用 ID 索引。退出与交接会改变项目成员，执行时继续查当前项目，仍可能有二次复杂度。修复中新成员可同时延后投影和参与读回，保留两项独立判断。未增加持久状态。

本轮生产代码 Core +15、Runtime −1、Adapters 0，合计 +14。测试 +16，设计原位更新。观察保存和缺失暂停随冲突检查调整位置，未将缩进或移动计为删减。Rust 检查通过，快测 324 通过、217 忽略、8 个零测试目标。macOS arm64 Local 原生三线程 125 项通过（337.72 秒），单线程 80 会话混合状态通过（251.58 秒）。未确定此前五线程挂起原因，未验证 Linux、Windows 或真实双机。

### 补回与修复的执行边界

显式补回经 Recovery::resolve 成功后必有接收项。自动补回仍先处理已有归档变更。接收在标题处理前返回，标题只在正常发布分支处理。修复的待处理清单在独立读回后附加，保留读回失败原因，删除 Readback.pending 和预先写入响应的副本。

Transfer 不再传出目录，计划借用锁内读取的目录，普通路径在计划后释放。settled 会核验发布并对账日志，接收或空现场在计划末检查，修复在投影后排除无效确认才执行。投影可能改变空现场，未用早期结果替代后续核验。没有单独统计调用次数。

本轮生产代码 Runtime −11，Core 和 Adapters 0，测试 0，设计原位更新。待处理结果从读回移至调用方，移动不计为净删减。Rust 检查通过，快测 324 通过、217 忽略、8 个零测试目标。macOS arm64 Local 原生三线程 125 项通过（335.26 秒），单线程 80 会话混合状态通过（255.24 秒）。未确定此前五线程挂起原因，未验证 Linux、Windows 或真实双机。

### 修复历史前缀与现场索引

中断判定和读回共用严格延续规则，轮次包含继承来源，事件须匹配前缀，允许历史不变。中断不符转查对端，读回不符拒绝推进。普通延续仍允许已有轮次继承标记不同。元数据比较保留未知归档状态，统计仍要求归档和轮次证据齐全。删除轮次克隆与重复工作目录判断，原文和媒体仍独立核验。

读回在重新采集并投影后按 ID 建索引，不重新计算全文摘要。全现场 ID 都须有效且唯一，包括本轮未接纳的成员。未测峰值内存或实际耗时收益。

本轮生产代码 Core +18、Runtime +2、Adapters 0，测试 +32，设计原位更新，无纯移动。测试初次编译 E0382，调整断言顺序后 Rust 检查通过，快测 324 通过、217 忽略、8 个零测试目标。macOS arm64 Local 原生三线程 125 项通过（334.30 秒），单线程 80 会话混合状态通过（253.73 秒）。未确定此前五线程挂起原因，未验证 Linux、Windows 或真实双机。

### 接收目标与交接链接

ReceiveGuard::before_receive 完成授权、基线与版本检查后返回增量计划的只读引用。预检、加载和复核不再各自收集目标列表。Increment 按退出会话在前、活动会话在后的顺序提供目标和预期戳。预检和写前复核共用 Route::known_prior，写前仍检查反向覆盖（逻辑会话自身除外）、每条链接、原生项目与现场戳。适配器核实 RPC 返回 ID，未发现串号。跨项目仅退出目标沿用旧绑定，未缓存外部核验结果。

本轮生产代码 Core +1、Runtime −4、Adapters 0，合计 −3。测试 +1，设计原位更新，指纹计算及对照从增量执行移至 session 供两侧使用，移动不计为删减。Rust 检查通过，快测 324 通过、217 忽略、8 个零测试目标。macOS arm64 Local 原生三线程 134 项通过（含跨项目移动 12 项，344.58 秒），单线程 80 会话混合状态通过（254.15 秒）。未测分配次数，未确定此前五线程挂起原因，未验证 Linux、Windows 或真实双机。

### 轮次标识、采集终态与恢复分组

修复前，直接构造空轮次 ID 及同 ID 消息时，history_requires_complete_unambiguous_turns 的候选拒绝断言失败。原生分页已有空白和重复检查，Runtime 另有 clean 保护，未证实正常入口可生成此数据。ThreadInfo::groups 与完整追加共用非空唯一检查后，同一测试通过。采集终态在 Core 定义，failed、interrupted 可采集，不能作为完整追加。Restore 消息构建共用分组和首尾检查，保留命令限制、媒体位置及命令 ID 唯一检查。

本轮生产代码 Core +3、Runtime −15、Adapters −3，合计 −15，测试 +28，设计原位更新，无纯移动。Rust 检查通过，快测 324 通过、217 忽略、8 个零测试目标。macOS arm64 Local 原生三线程 137 项通过（含恢复链、媒体往返及位置，341.99 秒），单线程 80 会话混合状态通过（246.86 秒）。未确定此前五线程挂起原因，未验证 Linux、Windows 或真实双机。

### 主会话选择与恢复意图

候选构建时计算来源证明。Sync 和 Restore 共用范围、绑定及原版本定位。首次选择和替换未登记旧意图只在 Choose 阶段应用答案，仍由确认入口核对提示标识和选项。Resume 核对完整意图，Registered 核对登记依据及目标，只有已登记的选择区分待接管与已接管。替换前继续检查残件并在发布前重读旧意图。原生回归覆盖旧确认失效、中断续办、待接管、重复执行和目标变化。

本轮生产代码 Runtime −2，Core 和 Adapters 0，测试 0，设计原位更新，无纯移动。Rust 检查通过，快测 324 通过、217 忽略、8 个零测试目标。macOS arm64 Local 原生三线程 137 项通过（含候选选择 21 项，338.84 秒），单线程 80 会话混合状态通过（248.01 秒）。未确定此前五线程挂起原因，未验证 Linux、Windows 或真实双机。

### 逐会话候选报告与执行前核验

完整计划按 ID 取出各冲突会话自己的版本，只复制不含会话行的共同报告头。无可执行项仍返回完整歧义报告。Group::current 独立重读授权范围、目录头、版本与成员证据，复核各冲突的原文、完整历史及选项标识，保持至少一项可用的要求。不再构造分派组、选项标签和候选报告。未缓存跨时点证据。仅消除报告逐项复制全部会话的二次开销，未实测耗时和内存。

本轮 Runtime 生产代码 +43，Core 和 Adapters 0，测试 +12，设计原位更新，无纯移动。Rust 检查通过，快测 324 通过、217 忽略、8 个零测试目标。macOS arm64 Local 原生三线程 137 项通过（含候选选择 21 项及双冲突预演顺序、标识和版本数量断言，338.87 秒），单线程 80 会话混合状态通过（247.76 秒）。未确定此前五线程挂起原因，未验证 Linux、Windows 或真实双机。

### 指定会话的候选复核

固定目录和首次成员证据齐全不能保证随后重开原文成功。旧的全项目任一项通过判断可能掩盖指定项失败。后续选中版本独立核验不能证明其他冲突来源仍然可用，未证实实际发生错误写入。

首次规划与复核共用完整性、全员同版判断及单项 Choice::resolve。重新核实全项目成员后，逐项只裁决所请求的会话，整组直接执行要求全员同版。选中版本和目录最新版本按来源成对保存，确认材料借用这两个版本。内存测试构造已完成首轮取证的同版与冲突两项，以空对象存储模拟重开失败，验证同版通过、冲突项和未知项拒绝，以及整组和证据缺失路径。未向真实存储注入时序故障。

本轮 Runtime 生产代码 +12，Core 和 Adapters 0，内嵌测试 +42，设计原位更新，无纯移动。Rust 检查通过，快测 325 通过、217 忽略、8 个零测试目标。macOS arm64 Local 原生三线程 137 项通过（含候选选择 21 项，338.07 秒），单线程 80 会话混合状态通过（246.35 秒）。未确定此前五线程挂起原因，未验证 Linux、Windows 或真实双机。

### 移动续写与下载清单

普通批次和跨项目移动共用 Recovery::register。Download 登记为有序下载项并转成 Tip，已准备的 Tip 不进入清单。修复仍清空下载清单并压制无关增量。移动仅允许单项非修复交接，免去缺失集合、新成员发现与回显回调。移动执行在锁内重新检查已准备凭据和归属，不以队列状态授权写入。普通传输还收集回流、图片、字段目标和名称证据，移动的 Check 仍显式置空这些集合。

本轮生产代码 Core +12、Runtime −6、Adapters 0，合计 +6，测试 +25，设计原位更新，无纯移动。Rust 检查通过，快测 326 通过、217 忽略、8 个零测试目标。macOS arm64 Local 原生三线程 137 项通过（含移动 12 项，338.33 秒），单线程 80 会话混合状态通过（248.54 秒）。未确定此前五线程挂起原因，未验证 Linux、Windows 或真实双机。

### 交接历史范围（DDD-033）

Baseline::earlier 统一增量准备和跨项目移动的倒序区间。领域断言覆盖选中版本后另有遮盖版、首版、同名不同 manifest 的父版本以及找不到选中版本。增量仍在首次命中时停止。移动逐项检查封存，匹配后消耗唯一预期，拒绝缺失、多份和错版，仍逐版验证原文。移动确认仍在写前从新目录取回执并重建确认材料。

本轮生产 Core +9、Runtime −14、Adapters 0，净 −5，领域测试 +12，设计及证据各更新一处，无纯移动。沿用上轮拆分后基准，排除 Runtime 内嵌测试净增 78 行后，三个包生产累计分别 +1798、−1195、+51，合计 +654。

macOS arm64 Local、隔离合成数据、Codex 0.180.0。三线程原生 137 项通过（365.83 秒），之后单线程 80 会话混合场景通过（248.17 秒）。137 项启动后简化了迭代器表达式并整理缩进，最终代码另跑 pnpm run check:rust、pnpm run test:rust:fast（326 通过、217 忽略、8 个零测试目标）及单线程移动 12 项（33.10 秒）均通过，重跑不累加。未覆盖 Linux、Windows、真实双机，既往五线程标题场景挂起原因仍未确定。

### 发布后基线推进（DDD-034）

读回重新取得 home、配置和仓库锁，Check::project 通过 unchanged 复核参与投影的增量。返回原文分支与登记增量互斥，恢复仅推进本轮接纳的成员。独立标题或归档写入后直接返回，移动走独立交接。未证实遵循锁的正常调用能拼接新旧状态。

删除 continue_from，advance_from 仅对有增量计划的成员要求实读旧行存在且与计划一致。继承或退出活动目标、转移退役表、继承协调字段共用同一旧行，仍以实读引用版本条件提交并独立核验。领域断言覆盖缺行、同身份仅变标题、目标缺失或未切换、恢复保留交接和新增成员意外已有基线。未模拟外部绕锁写入。

本轮生产 Core +3、Runtime −8、Adapters 0，净 −5，领域测试 +54，设计与证据各一处，无纯移动。沿上轮口径累计 +1801、−1203、+51，净 +649。macOS arm64 Local 隔离合成数据、Codex 0.180.0。pnpm run check:rust 通过，快速测试 326 通过、217 忽略、8 个零测试目标。三线程原生 137 项通过（341.38 秒），单线程 80 会话混合场景通过（247.66 秒）。未覆盖 Linux、Windows、真实双机，既往五线程标题挂起原因仍未确定。

### 批次关联与单行继承（DDD-035）

Recovery::advance 以新行的会话 ID 关联实读行与批次计划，校验新增成员和旧行一致性。Baseline::inherit 只处理单行的版本、协调字段、目标和退役约束，不再引用 Recovery 或 Increment。非接收保留匹配的原交接，不读取远端轮次。已消费前缀使用原有计数。领域断言增加空目标、异 ID 不得借用前缀、无计划本机行及远端轮次不可用时仍使用已消费计数。

静态核对读回需附加目标、投影复核及移动执行，原先先取增量再查来源的两次增量表查找合为一次。未测吞吐。baseline.rs −12、coordination.rs +38，Core +26、Runtime −1、Adapters 0，生产净 +25。批次入口、可选远端分流和关联逻辑超过删减量。领域测试净 +38，设计及证据各一处，无纯移动。沿上轮口径累计 +1827、−1204、+51，净 +674。

macOS arm64 Local、Codex 0.180.0 隔离合成测试。pnpm run check:rust 通过，快速测试 326 通过、217 忽略、8 个零测试目标。三线程原生 137 项通过（340.92 秒），单线程 80 会话混合场景通过（251.32 秒）。未覆盖 Linux、Windows、真实双机，既往五线程标题挂起原因仍未确定。

### 标题比较与确认（DDD-036）

Increment::title 合并原 fields::title、TitleState::resolve 和 Runtime 对交接空名称的回退。基线标题及回执摘要用字符串，保持正常 JSON 编码，非字符串在解码时拒绝。只在存在 pending 时调用 title_adopted，原文延续证明仍覆盖所选末版，归档区间保持排除两端。未改名允许两端同为无名，实际写入仍要求名称、目标资格、写前复核及写后读回。metadata 遍历中仍通过 Recovery::source 再查一次增量表，未另写来源优先级。

Core −11、Runtime −12、Adapters 0，生产净 −23。测试净 +45，标题用例改为验证增量决策和待确认状态，未重复计数。原 TitleError 定义随调用迁移 4 行，净变化 0。两份设计、工程验证链接及本证据原位更新。沿上轮口径累计 +1816、−1216、+51，净 +651。

macOS arm64 Local、Codex 0.180.0 隔离合成数据。pnpm run check:rust 通过。快速测试 326 通过、217 忽略、8 个零测试目标。三线程原生 137 项通过（340.12 秒），含标题冲突、双向改名与追加、待确认、并发及归档。单线程 80 会话混合场景通过（252.87 秒）。未覆盖 Linux、Windows、真实双机，既往五线程标题挂起原因仍未确定。

### 交接比较与复用资格（DDD-037）

分类需要同分支，未延续且父版本不同时以历史比较判断变化。执行复用父版本另需目录包含、项目根相同。两者共用 same_member、confirmed_title 和 compare_handoff，保留独立读证和不同失败结果。confirmed_title 直接返回核实的非空选项，缺名时不能允许标题例外。verified_history 使用已定位的成员，交接及回传比较移交已调整的轮次信息。分类在同一轮使用已核验的本机副本比较原始事件，仍检查降级、遮盖和媒体限制，省去一次原文重开及事件复制。未测性能。

Core −2、Runtime −5、Adapters 0，生产净 −7。领域测试净 +6，设计和证据各一处，无纯移动。沿上轮口径累计 +1814、−1221、+51，净 +644。Core 中 coordination +591、baseline +519、sources +260、lineage +175、fields −69，Sync 合计 +1476，其余 +338。Runtime 仍需锁内重读、现场取证、写入和失败恢复。Check 的 returned、field_targets 和 named 分别保存指纹、目标和预期基线，不能仅按键相同删表。

macOS arm64 Local、Codex 0.180.0 隔离合成数据。pnpm run check:rust 通过，快速测试 326 通过、217 忽略、8 个零测试目标。三线程原生 137 项通过（340.79 秒），单线程 80 会话混合场景通过（247.73 秒）。未覆盖 Linux、Windows、真实双机，既往五线程标题挂起原因仍未确定。

### 归档和标题写入（DDD-038）

Update::archive 消费确认令牌、Update::titles 完成名称裁决后，各自进入 Update::apply。两条路径共用现场核对、授权复查、关闭写连接、独立重连、复核和条件提交，删除 save_field 回调。投影没有结果时归档中止，标题仍分别报告 titleChanged 或 titleVerificationFailed。标题另查基线、目标、名称或指纹，活动目标更新 stamp。归档先更新 returned 再核实投影和 archive_only。读回按 ID 建索引比较，允许重排和 recencyAt 更新，拒绝重复 ID、目标缺失、归档值错误和其他会话变化。

本轮生产 Runtime −10、Core 和 Adapters 0，内嵌测试 +30，设计及证据各一处。条件提交逻辑随合并保留，未按删除独立函数重复计减。按拆分后口径排除内嵌测试净增 108 行，累计 Core +1814、Runtime −1231、Adapters +51，净 +634。

macOS arm64 Local、Codex 0.180.0 隔离合成数据。pnpm run check:rust 通过，快速测试 327 通过、217 忽略、8 个零测试目标。三线程原生 137 项通过（340.70 秒），单线程 80 会话混合场景通过（247.44 秒）。未覆盖 Linux、Windows、真实双机，既往五线程标题挂起原因仍未确定。

### 批次动作与接收映射（DDD-039）

Recovery::action 从已有队列、延后范围和缺失集合派生 Receive、Repair、Pause 或 Publish，未增存储状态。Publish 表示可进入普通流程，仍受空项目、多来源、确认和授权约束。补回候选可与成员 Replay 并存，此时按队列接收。批次进入 Repair 时下载队列已清空。Pause 拒绝推进，保留先检查发布状态、再按资格保存观察、最后返回缺失的时序。接收后的补回提示和修复后的未完成清单分别基于实际接收成员和剩余缺失，不能等同。修复直接使用已验证快照。

普通接收与跨项目移动共用 Check::mapping 读取唯一根对应，移除项目 ID、源路径、目标路径的复制和 Update 的映射参数。多根普通接收仍暂停，移动仍交给既存映射核验。删除多来源已接收响应的第二次来源描述。

本轮生产 Core +16、Runtime −17、Adapters 0，净 −1，领域测试净 +32，设计及证据各一处，无纯移动。沿上轮口径累计 +1830、−1248、+51，净 +633。macOS arm64 Local、Codex 0.180.0 隔离合成数据。pnpm run check:rust 通过，快速测试 327 通过、217 忽略、8 个零测试目标。三线程原生 137 项通过（353.38 秒），单线程 80 会话混合场景通过（256.49 秒）。未覆盖 Linux、Windows、真实双机，既往五线程标题挂起原因仍未确定。

<a id="evidence-syn-01-01"></a>

## SYN-01-01 首次发布

<a id="join-probe"></a>

### 首次发布路径对照 2026-12-29

在 f4141f2ea2501ac15821fb49730060a971bc574e 上加入设备引用及目录归属复用和[诊断用例](../../../crates/macaron/tests/sync/initial.rs)。对照构建的 crates 差异 SHA-256 为 c28ea3598fd5b67a4e382138c46165fd2296abdc69ff91dacf8ac9d7a872c92d，debug/macaron 为 b33f50803a1222cb2e0dd3fafb97eadb32b21048817bc351ed022105ef19e931。macOS 26.5.1 arm64，官方 Codex 0.180.0 stdio RPC。每次在 crates 使用临时 CODEX_HOME，LA03_CODEX 指向官方原生程序。夹具单独建临时宿主、项目、Local 库和合成会话，用后清理。

- 先运行 `cargo test --locked -p macaron-cli --test projects sel03::single_device -- --ignored`，1 通过，0 失败，87 过滤。单设备空库、首次发布计划、Backup 后无变化和续写预演符合原断言。
- 加入对照后运行 `cargo test --locked -p macaron-cli --test projects sel03::syn01_join_publication_probe -- --ignored --nocapture`，1 通过，0 失败，88 过滤。两组 A、B 各有一条独立历史。A 用原文策略分别按单项目和全范围批次首次发布。B 加入、绑定并授权 A，独立预演两组均读到 A 的一条会话。B 对自身项目请求原文 Backup 确认，两组退出 1，前者有确认项，后者无确认项。逐文件比较请求前后仓库均未变。只核对确认资格，未执行 B 发布。
- 对照符合[原有加入边界](RST-04-VERIFICATION.md#已发布设备批次复验-2026-12-28)。批次首次封存目录根，现有 joined::select 要求首版单项目目录封口。该结果不能推导正式同步通过。未测加密、接收、删除争议、回执恢复或业务 RPC。

<a id="first-local"></a>

### Local 首次同步开发验证 2026-12-29

#### 版本和条件

基线 f4141f2ea2501ac15821fb49730060a971bc574e，候选 Rust 差异摘要见本轮检查记录。macOS 26.5.1 arm64，pnpm 12.15.0，Cargo 1.99.1，官方 Codex 0.180.0 stdio。仅开发层。每个测试用临时 HOME、CODEX_HOME、合成项目、回环模型、独立 Macaron 配置和测试库。明文走真实 CLI，加密用现有 CLI dispatch 驱动，凭证输入与系统存储由测试夹具代替。业务 RPC 用独立环回连接。官方命令 `codex app-server generate-ts` 在隔离临时目录确认 thread/delete 参数。用例结束清理临时样本。未访问原生内部文件。

在 crates 设置隔离 CODEX_HOME 和指向原生可执行文件的 LA03_CODEX。运行 `cargo test --locked -p macaron-cli --test projects -- --ignored sel03:: syn01_risk joined_first_original project_plan --test-threads=4`。入口见[合成样本](../../../crates/macaron/tests/sync/initial.rs)、[加密驱动](../../../crates/macaron/tests/backup/representations.rs)、[既有加入和项目恢复](../../../crates/macaron/tests/restore/restart.rs)。两平台使用相同断言，本轮只执行 macOS。

#### 对照、写入和独立读回

| 场景                        | 样本和预期                                                                                                   | 实测及限制                                                                                                                                                                                                                                                                      |
| --------------------------- | ------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 首次同步 / TEST-15          | syn01_roundtrip 双空、仅本机、仅来源、已有自身分支                                                           | 未先 Backup。双空退出 0，逐文件核对无发布。首次确认原文后读到本机版本。空 B 确认接收后仍退出 1，原库不变，再确认原文才发布自身分支。按逻辑 ID 核对不同原生目标。重复同步不推进，固定本机项目二次预演 unchanged=1、changed=0                                                     |
| 首次同步                    | syn01_missing_and_restore 双方有数据，syn01_lost_receipt 仅自身续写，syn01_rpc 独立权限                      | B 本机 d 与 A 的 a、b、c 合计四项。A 单设备续写后新快照与旧版不同，二次预演 changed=0。Sync 专用连接确认后返回共同版本，SyncPreview 连接不能调用 Sync                                                                                                                           |
| 缺项处理 / TEST-21          | A 原文备份三项后经 thread/delete 删除 a。B 通过首次 Sync 引入三项并随 d 发布。A 对照项目 Restore 与首次 Sync | A 的 Restore 计划将 a 标为 localMissing。Sync 只准备 d，复跑仍暂停 a，不推进基线。再执行 Restore 保留 a 缺项。重开 A 读 b、c 各一轮及 d 的零轮准备目标，普通和归档列表均无原 a。B 按 ID 重读三个准备目标和 d 的原生轮次。仓库逐文件不变。零轮只证明准备目标，不代表原生历史重建 |
| 发布与重试 / TEST-34        | syn01_lost_receipt 移除测试发布日志末条完成回执，重放原确认                                                  | 复用原批次核实，快照 ID 不变，changed=false、baselineAdvanced=false，日志逐字节恢复、仓库不变                                                                                                                                                                                   |
| 遮盖版接收 / TEST-07        | syn01_masked_and_revoked 遮盖版、两来源及撤权                                                                | 备份读回 queryOnly，B 首次同步拒绝，双列表为空，仓库和本机记录不变。多个来源暂停，指定来源后撤权，旧确认不写。其他查询和独立包证据见 [SEC-02](SEC-02-VERIFICATION.md)                                                                                                           |
| 原文确认 / TEST-02、TEST-07 | syn01_risk 明文和加密命中合成风险                                                                            | 两组均取消，重放旧确认仍未发布。新确认选择 original 才返回原文核验与共同版本。CLI 问题不含合成敏感值                                                                                                                                                                            |
| 首次同步、发布与重试        | syn01_join_publication_probe 新旧首版封口对照                                                                | 单项目和完整批次均可经已有单项目原文路径取得确认。暂存记录损坏、丢失、完成标记损坏、目录损坏、未知对象均拒绝，仓库和 B 状态不变。修复样本后确认发布，重放同一确认不再写库，A 的文件原样保留                                                                                     |

#### 复用边界

- 同次预演由目录验证返回归属和不完整标志，旧版无 batches 仍取归属。读取错误不能当作 Missing。正式发布保留全版本及 marker 核验。只读观察摘要只用于比较。确认绑定策略、来源版本、宿主、项目及调用渠道。接收、发布、逐项共同版本写入各有独立核验。
- 首次同步从已授权默认库按版本核对原文、登记、交接和唯一附件，复用回执检查、原生读回和 OriginTurn。投影只在本轮内存中使用。原 Backup 的 extend 需要单独阅读许可并会访问登记的副本，首次同步不调用这一路径。未续写目标才能映射。外部副本、续写分叉和删除裁决不自动处理。
- 首版封口按目录历史区分。已提交批次的目录、项目版本前缀、暂存项目清单、意图槽及完成标记均核验。批次 UUID 规范化了版本和变体位，按原有命名核对唯一暂存对象。新设备没有旧设备的私有比较密钥，不能独立重算外来暂存 MAC，不能凭它授权或继承意图。重试残留、未知对象或无法核实的首版均停写。没有开放批次入口首次加入。
- 范围限一个普通项目和一个有效来源，跨设备自动提议只覆盖唯一来源项目与单根映射。未覆盖复杂映射、跨平台、远端后端、真实系统凭证及正式验收。本机移除 交 M8。

<a id="qry-integration"></a>

### 整合 #91 后复验 2026-12-29

5089397 静态复审指出成功路径读回缺口，后续见[补证](#both-readbacks)。

在 078ea28dc0bec1f45a7f0217deb6140ae6164dbf 整合 03d22424b25f079721818876dee939b483d28547。相对该 main 的 `git diff origin/main -- crates | shasum -a 256` 为 beeeb75d6e7ba20050dbeef358ec991518cfd47ca8f790ecc4018c080de6c814。删除 154 行，净增 1578 行。

目录核验按成员登记归属并拒绝重复，保留预演未完整标记和无 batches 旧目录处理。成员按引用遍历，继续把已核实快照交给 #91 的读取回调。离线查询、同步与发布统一调用 backup 中的设备引用名函数。保留[查询侧既有证据](QRY-03-VERIFICATION.md)及第 5 节全部断言。

沿用第 3 节隔离环境和合成样本。在 crates/ 运行 `cargo test --locked -p macaron-cli --test projects -- --ignored qry03:: sel03:: syn01_risk joined_first_original project_plan --test-threads=4`。在原 31 项上增加 qry03 的两设备、断源隔离、归档授权、长页及超长授权请求 5 项。

- 首次 34 通过、2 失败、67 过滤。service_boundaries 取消撤权未读到 cancelled，syn01_rpc 原文确认后未读到共同版本 threadId，两者断言实际均为 Null。未据此判断是否写入。
- 同入口改用 `--ignored service_boundaries syn01_rpc data_rpc::independent --test-threads=1`，3 通过、0 失败、100 过滤，含固定版本检索 CLI 与 RPC 对照。
- 同一构建完整组合改为单线程 36 通过、0 失败、67 过滤。随后原 4 线程命令 36 通过、0 失败、67 过滤。两次均维持第 5 节的引用、基线、双方历史和重复执行断言。未修改测试或放宽断言。首次失败原因未定位，保留为间歇性风险。重复运行不累计计数。

仅 macOS Local 开发验证，未执行全量扩展测试、正式验收或 本机移除。

根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0。常规 Rust 269 通过、0 失败、117 忽略。5 个零测试目标同第 4 节。

<a id="both-readbacks"></a>

### 首次同步 双方独立读回 2026-12-29

本节 A 未反向授权时暂停为旧版本观察，已按[第 8 节](#pr92-scope)修正。

结束 5089397 静态复审后仅改测试与文档。环境与命令同第 6 节。相对 03d22424b25f079721818876dee939b483d28547 的 `git diff origin/main -- crates | shasum -a 256` 为 d0d2c231e6e7fa1452d94f593c940671f9863f55d69a74413330745e0bc34b6a。

syn01_roundtrip、syn01_pairs、syn01_partial_retry 首次定向 1 通过、2 失败、100 过滤。误期望 B 发布后 A 已授权 B，实际未反向授权。保留原始授权方向，明确要求 A 暂停。随后第 6 节四线程组合 36 通过、0 失败、67 过滤。pnpm check:rust 通过。生产代码与 5089397 一致，常规构建和测试沿用第 6 节，本轮只复跑受影响专项。

单原文、先原文后遮盖、先遮盖后原文三组在 B 发布后，重复操作前后各经官方 thread/read 核对 A、B 原生 ID 和项目。A 的一轮含合成输入，B 为不同 ID 的零轮交接目标。按目标 ID 核对唯一创建记录并复用 verify_handoff 复核关联。两端分别预演 unchanged=1、changed=0。A 重复 Sync 退出 1，authorizationRequired 且未发布。B 退出 0。双方 baselineAdvanced=false，独立重读设备引用和双方基线记录一致，仓库逐文件未变。第 6 节首次并行失败原因仍未定位。

<a id="pr92-scope"></a>

### 首次发布范围与授权 2026-12-29

首次同步，基于 aa9180af8694b4513d8098f36ef1df679b1d2a53。相对 03d22424b25f079721818876dee939b483d28547 的 `git diff origin/main -- crates | shasum -a 256` 为 ce17863fbe3d16c3393ba77fe9a94e8123269c16bcdd22ed81068448129b34ef。沿用第 6 节环境与隔离命令。删除 154 行，净增 1708 行。新增断言覆盖两项审阅意见及旧确认重放。

- PR #92 未授权来源（评论 5081520980）。第 7 节记录的阻断不符合默认跳过未授权来源的要求。syn01_independent 显式指定未授权设备仍退出 1 且仓库不变，默认只发布本机项。排除该设备后本机新增一轮，确认后快照变化，只有本机一条原生会话。两次均列出待授权设备，原有仓库文件逐一未变。syn01_roundtrip 和 syn01_pairs 在 B 发布后，A 未反向授权，独立重复 Sync 现退出 0，列出 B 待授权，双方未推进基线。其余双方预演、原生历史、关联、引用和基线断言同第 7 节。
- PR #92 准备目标改名（评论 5081520990）。在零轮投影前检查原生名称和标题。syn01_rename 分别在接收后发布前及建立基线后经 thread/name/set 修改目标名称。两组均以新请求和旧确认执行，退出 1、dependencyReview、未推进基线。原生 thread/read 读回本机名称和零轮，仓库与 identity 全文件不变。已发布组二次预演退出 1，明确 observationFailed，不再报告一致。
- 初次定向 syn01_independent、syn01_rename、syn01_roundtrip 共 3 通过、102 过滤。追加已发布组后运行第 6 节四线程组合，38 通过、0 失败、67 过滤。第 6 节首次并行失败原因仍未定位。仅 macOS Local 开发层，未执行全量扩展测试和正式验收。

根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0。常规 Rust 269 通过、0 失败、119 忽略，5 个零测试目标同第 4 节。

<a id="result-sources"></a>

### 正式同步来源范围 2026-12-29

首次同步，基于 a038d8bf7ae88f0030c510a78a7b5e7362395141。相对 03d22424b25f079721818876dee939b483d28547 的 `git diff origin/main -- crates | shasum -a 256` 为 647ce3c9d2f8590b93c20f84e902cec9524460ed9812394c6394cfb8c7fef095。复用预演的选择、排除、待授权和原因字段。授权计算、显式来源拒绝、确认绑定及存储格式不变。范围核实前的选项目提示及无效请求不声明来源集合。

沿用第 6 节 macOS Local 隔离环境和四线程专项命令。先用 syn01_independent、syn01_rename、syn01_roundtrip 过滤，3 通过、0 失败、102 过滤。完整组合 38 通过、0 失败、67 过滤。以下断言均通过。

- syn01_independent 核对未授权、未授权且排除、已授权且排除三种状态。实际选择均为空。授权后仍排除，待授权清空，sourceReason 为 allExcluded。重复请求前后仓库和本机 identity 逐文件一致，只有本机原生会话。
- syn01_roundtrip 双空时三列表为空，原因为 noOtherDevices，仓库未变。B 同时有 A 参与、C 已授权且排除、D 待授权。恢复问题、接收、原文确认问题和发布分别返回 A、C、D 对应集合。双端重复执行与各自预演逐字段对照，包含 sourceReason。保留双方原生历史、唯一目标、交接证明、设备引用、基线记录和仓库全文件读回。syn01_pairs 两种表示顺序同样核实范围。
- syn01_rename 接收后及已发布后改名，两组新请求与旧确认均按预期暂停，返回选定来源及空排除、空待授权集合。目标保留新名称和零轮，仓库及 identity 不变。

删除 173 行，净增 1793 行。含抽取预演范围字段及组合断言。第 6 节间歇性失败原因仍未定位，未运行全量扩展测试、跨平台及正式验收。

根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0。常规 Rust 269 通过、0 失败、119 忽略，5 个零测试目标同第 4 节。

<a id="evidence-syn-01-02"></a>

## SYN-01-02 首次接收

<a id="receive-retry"></a>

### 接收前核实与部分重试 2026-12-29

首次静态自审覆盖 f4141f2ea2501ac15821fb49730060a971bc574e 到 7f525fa8b97105d94837398677187798a0afc148 的全部 24 个文件。发现两个 P1，结束审查后回到开发验证。沿用[第 3 节的环境和命令](#first-local)，测试入口为 [initial.rs](../../../crates/macaron/tests/sync/initial.rs)。本轮 `git diff origin/main -- crates | shasum -a 256` 为 a4da5f60314f265e809c8dffb7c6f0c733eb9d5adbe89e0aaf984be3e5911ec8。

| 场景、问题                                           | 修正与预期                                                                                                  | 实测和独立对照                                                                                                                                                                                                                                         |
| ---------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 发布与重试 / TEST-34，已有分支时接收可能绕过未决批次 | 保留本机目录，接收前在锁内验证已有版本、完成标记并复用 Journal::reconcile。无引用但日志残留或结果未知时停写 | syn01_unknown_before_receive 先建立自身版本，再授权另一有数据设备并取得恢复问题。用产品 Journal::run 注入未决发布。重新请求和带旧确认均退出 1，verifyCurrentBatch、无问题。分别重读普通与归档列表、含登记和基线的整个 Macaron 目录及仓库全文件，均不变 |
| 首次同步 / TEST-15，部分接收后重试                   | 用本次映射核实同库同版已交接项，交由项目恢复原有 verifyExisting 流程复核。独立项仍检查附件和登记            | syn01_partial_retry 对两条合成会话临时提高容量预留，短项成功、长项失败。身份库和仓库逐文件未变。还原预算重试，短项目标 ID 相同且 reused=true，长项成功。逐项核对唯一创建记录、交接摘要、原生附件及 owner。原文发布前两库仍不变，发布后两条均有共同版本 |

首次定向补测 1 项失败、95 过滤。断言误用单项回执的 operationId，项目结果没有该字段。改为从 Macaron 自有创建记录按目标 ID 唯一匹配，沿用交接验证。修正后完整定向组 30 通过、0 失败、67 过滤，包含 9 项 SYN-01 新用例。两项 P1 的回归均通过。未扩大验收结论。

相对 1350 行估算，新增多 203 行，含首版封口、最小身份映射及两项自审返修和故障取证。

返修后 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0。常规 Rust 测试 265 通过、0 失败、111 忽略。5 个零测试目标为 macaron_app_server 库、CLI main 和三个 crate 的文档测试。专项结果单列，未执行完整扩展套件。

<a id="same-version"></a>

### 同版原文与独立接收 2026-12-29

本轮成功路径缺少发布后双方完整读回，后续见[补证](#both-readbacks)。

独审在 200ac68e559df86bb6f7cf275f81480b52a64500 静态指出同版原文后发布遮盖表示时，Sync 固定按目录末项选取和核实的 P1。未在旧构建动态复现。沿用[第 3 节](#first-local)的 macOS Local、隔离 CODEX_HOME、合成会话、官方 App Server 和专项命令。相对 f4141f2ea2501ac15821fb49730060a971bc574e 的 `git diff origin/main -- crates | shasum -a 256` 为 d468cfa0912d7c6e7eb375fbcfb3edf86b3064f7fd63094639ecc8355dc7d238。

从项目 Restore 提取默认表示选择，保留指定快照语义。先验当前目录前缀和完成标记，仅相邻、完整、项目与成员业务摘要匹配的原文可替代遮盖表示。Sync 确认同时绑定来源目录末版和选定版本，写前再核。发布后读回、共同版本和预演按选定原文核对。未改存储格式。

| 场景及入口                                                 | 预期和实测                                                                                                                                                                                                                                                                                                                                                                                         |
| ---------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 首次同步、遮盖版接收、原文确认，syn01_pairs                | 对无风险历史分别发布原文再遮盖、遮盖再原文。本机 Sync 未改仓库。另一设备从授权来源引入，确认原文后发布。独立打开设备引用和清单并验封，来源引用代次 2、接收端 1。两份清单策略不同、业务摘要一致，原文含完整记录。双方基线代次 1，来源基线指向实际原文，接收端记录自身版本、来源原文和目标 ID。当轮 A 在 B 发布前重复执行，B 在发布后重复执行，均未推进。B 二次预演 unchanged=1、changed=0，仓库未变 |
| 发布与重试，syn01_pairs、syn01_lost_receipt                | 原文后遮盖组截去末次发布日志最后 129 字节。Sync 后日志逐字节恢复，引用仍为第二代，仅建立原文基线。保留首次同步自身丢回执的原确认重放对照，verified 且不重复发布或推进                                                                                                                                                                                                                              |
| 遮盖版接收、原文确认，syn01_masked_and_revoked、syn01_risk | 仅风险遮盖版、较旧原文后新增风险轮次再遮盖两组均 queryOnly。同版风险原文后遮盖组选择原文快照，Restore 风险决定 risk 暂停。三组原生列表空，仓库和本机状态未变。明文和加密发布确认及取消保护仍通过                                                                                                                                                                                                   |
| 缺项处理，syn01_missing_and_restore                        | 分别新建两套等价初态。A 发布 a/b/c 后删除 a，B 有 d 并引入 a/b/c 后发布。第一套仅 Restore 实际接收，第二套仅 Sync 实际接收。两套均仅 d prepared，独立核对仅一份创建记录。A 列表无 a，thread/read 读回 b/c 各一轮和 d 的零轮目标。B 四项逐条读回，d 一轮、其余为零轮目标。接收后 Sync 仍暂停 a，仓库全文件及双方 identity 逐文件一致                                                                |

首次定向 1 通过、2 失败、95 过滤。风险原文触发 risk，不能用作无风险接收样本，单项诊断两次各 1 失败、97 过滤。保留风险暂停断言并另用无风险样本核实双表示。零轮交接目标不能按普通列表总数断言，改用创建记录和原生 ID 逐条读回。两项复跑通过、96 过滤。补齐清单和日志读回后完整专项 31 通过、0 失败、67 过滤。

删除 149 行，净增 1578 行。本轮含原有 Restore 核验迁移、两种顺序、风险及独立初态补证。仅开发层，未运行完整扩展套件，本机移除 仍交 M8。

pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0。常规 Rust 测试 265 通过、0 失败、112 忽略，5 个零测试目标同第 4 节。

<a id="receive-images"></a>

### SYN-01-02 空白设备首次接收授权图片 2026-12-30

#### 版本与验证条件

基线 `d2e0a107539c023d99d674d8a7a0d9f15e5ab22f`，`git diff -- crates` SHA-256 为 `d6a5aa3b943440f219e03e16cfa9540ee9535fdbe19861a51ec39b68bd30b5b4`，Debug macaron 为 `c9955f5deb11adccbd790538a6713288f9bc93e511f7648dbfe7f3d0186594cb`。macOS 26.5.1 arm64，pnpm 12.15.0，官方 Codex 0.180.0 原生程序，stdio App Server。临时 CODEX_HOME，A、B 各有隔离身份、项目、宿主及配置，共享测试 Local。回环 Responses 只提供合成对话和观测请求，未调用真实模型。

#### 执行与复跑

在 crates 设置 LA03_CODEX 为上述原生程序绝对路径。运行 `cargo test --locked -p macaron-cli --test projects initial_images -- --ignored`，1 通过、0 失败、107 过滤。每次运行[用例](../../../crates/macaron/tests/sync/initial.rs)重建临时样本，结束由 Temp 清理。A 首轮纯文本，第二轮带 1 张已授权本地 PNG，原文发布后移除原文件。空白 B 加入并授权 A，分别确认恢复与本机原文发布。

#### 逐项实测与独立读回

| 场景                                                   | 预期                                 | 实测                                                                                                                                                                                                                                                                             |
| ------------------------------------------------------ | ------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [TEST-15](../READINESS-SYNC.md#test-15) 损坏和撤权     | 拒绝旧确认，不引入目标               | 破坏图片对象、修复后撤销设备授权，两次 sync 均退出 1，列表无新增，恢复对象后仓库与原始快照一致                                                                                                                                                                                   |
| [TEST-15](../READINESS-SYNC.md#test-15) 准备与恢复     | 先核实目标及资源，再推进共同记录     | 重新授权并确认后，重启 thread/read 核对项目和原生零轮，attachment/list 及反向归属核对同一交接。此时无基线。确认发布前再次损坏图片，退出 1，仍无基线，修复后成功                                                                                                                  |
| [TEST-15](../READINESS-SYNC.md#test-15) 发布版本       | 双端原文与 A 实际轮次一致            | 独立打开两端设备引用，版本均为 1，重算目录对象摘要。CLI backup --thread --snapshot --output 分别授权导出 A、B 指定版本，独立 inspect/query 对照 A 重启后 thread/read 的轮次、消息 ID 和文本。各 4 条记录，唯一资源在零起算记录 2、槽 0，非缺失，摘要与完整 data URL 匹配预置 PNG |
| [TEST-15](../READINESS-SYNC.md#test-15) 共同记录与重试 | 关联双方版本及真实目标，不重复建目标 | 独立读取 B identity 中唯一基线，核对逻辑线程、B 版本及 A 版本与目标 ID。无变化重试后 B 引用版本仍为 1，基线对象不变、版本 1，创建记录仅 1 份，按 ID 读回同一零轮目标                                                                                                             |
| [TEST-16](../READINESS-SYNC.md#test-16) 接收端宿主     | 脱离归档仍能从目标读取两轮继承内容   | 移走共享仓库，重启 B 官方服务，thread/resume 核对 ID、工作目录与原生零轮。用不含原文的合成输入触发 turn/start，独立捕获宿主发出的请求。两轮用户和助手文本逐项匹配 A，第二轮原图字节相同且仅出现一次，末尾为新输入                                                                |

普通离线查询不开放原文版本，精确导出仅证明发布内容。断源请求独立证明目标继承上下文。未证明原生界面显示旧轮次、真实模型理解、两台 PC 共享挂载往返、其他平台或正式验收。

#### 失败与复验

初次及重试使用 Node 启动器各 1 失败，隔离 PATH 下 RPC 返回 TimedOut，切至官方原生程序。首次原文 thread turns 读取 1 失败，查明 project_readable 排除原文，改为授权导出后 1 通过。三线程并行 4 项中 1 通过、3 项 setup 返回“需要确认。”，未判定根因。另一次 1 失败因零轮目标未列出，改核创建记录、附件正反向归属、按 ID 重开及列表无其他目标。

最终串行复验使用临时目录中同摘要的 macaron（ENT_BIN）与 projects 测试程序（SHA-256 `8884dcafa0c59ae1e01af696931ab85b0f5126bbe8cae4aa675f6eda551c0234`），运行 `projects --ignored --test-threads=1 initial::initial_images initial::initial_masked_and_revoked initial::initial_partial_retry initial::initial_roundtrip`，4 通过、0 失败、104 过滤。含遮盖与撤权、部分恢复重试、纯文本往返对照。

#### 固定构建并发对照（2026-12-30 CST）

沿用上列最终源码、projects 及 CLI 摘要，LA03_CODEX 固定为原生 0.180.0（SHA-256 `80203a1d83c9e8ec14ae4089f33adc3cd0d9df1007498cb129f14b2fe811316c`）。两窗口各按上列四项命令先 --test-threads=3 再 1，每组新建临时 CODEX_HOME，进程重新启动，单例另有隔离目录。未改变超时。每组启动前与返回后记录 top，uptime 取启动前一分钟负载。下列时间包括抽样等待，耗时列为测试程序报告。

| 时段              | 线程 | 通过/执行 | 耗时    | 负载 | CPU 空闲 % 起→止 | 压缩内存 MiB 起→止 | 其他负载                                    |
| ----------------- | ---- | --------- | ------- | ---- | ---------------- | ------------------ | ------------------------------------------- |
| 13:34:27–13:34:40 | 3    | 4/4       | 11.64 s | 4.55 | 71.84→62.22      | 4683→4732          | 单线窗口                                    |
| 13:34:40–13:35:01 | 1    | 4/4       | 19.96 s | 4.20 | 68.54→69.89      | 4732→4714          | 单线窗口                                    |
| 13:42:02–13:42:19 | 3    | 4/4       | 15.03 s | 6.96 | 56.65→61.19      | 5364→5298          | 13:42:03、05、07、09 采到 C 的 archive 进程 |
| 13:42:20–13:42:41 | 1    | 4/4       | 19.86 s | 6.31 | 61.13→72.58      | 5297→5211          | 未观测到 C 同跑                             |

各组退出 0、失败 0、过滤 104，物理内存已用约 15 GiB。约 2 秒按进程名及父子关系抽样，首组采样表达式有误，13:34:34 起纠正，早段无数据。第二窗口采到的 B 子 CLI 与 Codex 进程已运行 0–1 秒，非完整寿命。首启和重启 RPC 均在对应组总时长内成功，未分解单次 RPC，不能据此推断其延迟分布。首组前同一产物已运行，未清缓存，三线程固定先跑，无法隔离冷暖影响。C 仅观测到部分重叠。此前三线程 setup 失败在较早测试构建，固定最终构建未复现，不能排除共享资源、调度延迟或确认状态变化。

<a id="receive-pre-resume"></a>

### SYN-01-02 接收前读回 2026-12-30

基线及环境同[](#receive-images)，对 `1a7f3bf9beecb83190176d0c5098acc2f9921be7` 静态自审提出两个 P2 读回缺口。仅修改[定向测试](../../../crates/macaron/tests/sync/initial.rs)与记录，生产未变。`git diff d2e0a107539c023d99d674d8a7a0d9f15e5ab22f -- crates` SHA-256 为 `4eafd2473284ebb0c3e8fd9b534a053fe972ce9d14cb1a44c9d4b990f835632b`，projects 测试程序为 `dd264342303899f56869f79cbfa0e97b8d5d370d9c1eec38664cbf5569c6d317`。

在 crates 执行 `cargo test --locked -p macaron-cli --test projects initial_images -- --ignored --nocapture`，1 通过、0 失败、107 过滤，包含「空白设备首次接收授权图片」正反例及断源首轮请求。另核对以下两项。

- [TEST-15](../READINESS-SYNC.md#test-15) 破坏图片、撤销来源后分别重查。每次预期并实测列表无新增，Macaron 配置内无 restore 意图、创建记录、ready 或 handed 回执，identity 下无共同引用。失败时无交接键可供反查。成功后确认唯一创建记录、附件及其反向归属，避免只凭列表判断。
- [TEST-16](../READINESS-SYNC.md#test-16) 移走共享仓库后，先重启官方服务检查列表与 thread/read(includeTurns=true)，核对项目、目标 ID、cwd、零轮和交接归属，再执行 thread/resume。实测 `offline listed before=0 after=0`，前后按 ID 均可读，归属、目录和原生零轮一致。随后才发合成输入并捕获继承请求。断开的是 Local 存储，RPC 与回环请求继续可用。未证明旧轮次在原生列表可见或模型实际回复。

本轮 pnpm check:rust、pnpm build:rust、默认并发 pnpm test:rust 通过，工作区 274 通过、0 失败、122 忽略，零测试目标同「空白设备首次接收授权图片」，提交前专项另 1 通过。沿用「空白设备首次接收授权图片」旧目录隔离方式执行 pnpm check:repo。

<a id="evidence-syn-01-03"></a>

## SYN-01-03 单设备更新

syn01_lost_receipt 中 A 仅自身续写后产生不同快照，再次预演 changed=0。见[共用对照](#evidence-syn-01-01)。

<a id="evidence-syn-01-04"></a>

## SYN-01-04 双空同步

见[双空与未授权来源对照](#result-sources)。

<a id="evidence-syn-01-05"></a>

## SYN-01-05 首次汇合

#### <a id="union-local"></a>2026-12-30 SYN-01-05 双方已有独立会话

[TEST-17](../READINESS-SYNC.md#test-17) 本轮仅覆盖[首次汇合](../../10-requirements/REQ-SYNC.md#syn-01-05)。macOS 26.5.1 arm64，Codex CLI 0.180.0，Local 明文，独立临时 CODEX_HOME、设备目录、合成项目与会话。CLI 通过官方 App Server RPC 操作。基线 `9bdbe691a907fdce2e0868de07d7e32bf638cf2f`，候选 `git diff origin/main -- crates | shasum -a 256` 为 `cc1c5abe555dcbdf788af13ec8c99897b5cf58b440f35014f2d65a1cfcf123e2`。

##### 复现与修复

在 crates/ 设置 LA03_CODEX 指向原生程序，运行 `cargo test --locked -p macaron-cli --test projects initial_union -- --ignored`。见 [initial_union](../../../crates/macaron/tests/sync/initial.rs)。基线探针六次各执行 1 项、失败 1 项。前四次依次纠正原生零轮与继承历史、事件整对象比较、本机会话无目标 ID、列表漏列零轮目标的读回假设。后两次定位 A 回程无法取得发布确认，B 已发布四条，A 将自己的两条判为未覆盖，随后报 noCommonVersion。

中间实现三次各 1 项失败。匹配回流后两次停在接收后的 dependencyReview，查到映射未保存。将核实的本机成员计为 unchanged 后，在重试发现发布版本推进使原生交接依据失配。现逐轮核对继承来源、发布目录中的原版、当前发布与本机内容。对已有交接只在同版成员可核实且无新增接收或缺失时复用原依据。首次双端重试通过 1 项，加入续写拒绝后再通过 1 项。

##### 独立读回

- 预期 A 的 T1、T3 和 B 的 T2、T4 全部保留。A 先发布，B 绑定同一项目，双方依次授权对方、接收、发布。另有未授权 C 发布一条。实测双方各自的来源只有对方，C 留在待授权，四个逻辑 ID 均可解析到各自项目的四个不同原生 ID。两端分别从自己的发布版本逐 ID 导出并重新打开独立包，各 4 条，每条两轮四项，按顺序与源 RPC 的轮次 ID、项目内事件 ID、类型、用户内容和回复文本核对。
- 各端本机两条由 thread/read 核对全部轮次，接收两条另核对创建与交接回执。原生列表可能缺少零轮目标，合并列表与创建回执后逐 ID 核对。各自重试成员不变，双方完成后再按 B、A 重试，基线未推进，共享库逐文件相同。
- A 对同 ID 新增本机轮次后同步退出 1，noCommonVersion，身份目录和共享库逐文件不变，RPC 重读第三轮仍在。未覆盖严格续写合并、媒体回流、多项目、真实模型续聊或双机正式验收。

##### 回归

在 crates/ 运行 `cargo test --locked -p macaron-cli --test projects initial:: -- --ignored --test-threads=3`。首次 12 通过、2 失败，构建并行期间 initial_missing_and_restore、initial_masked_and_revoked 启动 CLI 报 Malformed Mach-o file。分开执行后 14 通过、0 失败，含 initial_images、部分重试及授权撤销，95 项被过滤。

初始基线上的候选 pnpm check:rust、pnpm build:rust 通过。pnpm test:rust 首次 71 通过、1 失败、113 忽略，publication::synthetic_local 在 publication.rs:171 缺确认 ID。后五轮在 archive 中止，依次为默认并发未设 LA03_CODEX 29 通过 9 失败、单线程 31 通过 7 失败、四线程短临时路径 23 通过 15 失败、默认并发 30 通过 8 失败、双线程 32 通过 6 失败。各轮 2 忽略，含 archive.rs:107 的提示断言失败。六轮均有 1 个零测试目标，未到提交前专项。单跑 saving::clean_backup 通过 1 项。克隆内 git archive 解出原基线，crates/ 运行 cargo test --locked -p macaron-cli --test archive，27 通过，未复现失败，根因未定。

##### 整合 #121

任务分支快进到 `0e0e66eda467151554d2f0bb197a128548630587` 后复核，生产和测试差异摘要不变。保留 QRY-04-04 及原图证据。归档查询改动后重跑同一 initial:: 命令 14 通过、0 失败、95 过滤。正式读回沿用 CLI backup --thread 按 ID、快照、原文确认导出，再通过 single::inspect 和 query 核对完整记录，不依赖分页显示。未执行 GitHub CI。

整合后 pnpm check:rust、pnpm build:rust 通过。pnpm test:rust 默认并发 31 通过 8 失败 2 忽略，archive 提示断言失败。改用克隆内新的 CARGO_TARGET_DIR 后 73 通过 1 失败 113 忽略，synthetic_local 再次缺确认 ID，单独复跑与 reopen 子进程各 1 通过。两轮各 1 个零测试目标。

同一新构建目录，RUST_TEST_THREADS=1 pnpm test:rust，CST 15:07:27–15:08:24 共 57 秒，38 通过 1 失败 2 忽略，1 个零测试目标，damage::degraded_index 缺提示。15:08:28–15:09:42 共 74 秒，276 通过 0 失败 123 忽略，6 个零测试目标，提交前专项 access::search_crosses_100_once_per_page_and_rechecks_grant 另 1 通过。单线程从首次到通过含等待 135 秒。两轮输出均无显式 TimedOut。未观测宿主首启、复跑首帧时间、超时数及启动总数。较早并发轮次无同口径起止时间，不推断因果。

pnpm check:repo 初次发现遗留的 Git 忽略目录 packages/macaron-app，只有 dist 和 node_modules。检查时临时移至 local-env，结束后原样恢复。未改仓库检查、超时和断言。

##### 2026-12-30 静态补证

首次静态自审覆盖 0e0e66e 至 5cc6737 全部七个文件。P1 要求独立证明目标原生会话实际继承内容，P2 要求双方全部完成后核对重试成员。原轮次只核对发布归档与交接，B 的本机成员检查早于 A 回程。新增测试断言后相对 0e0e66e 的 crates 差异 SHA-256 为 `a75e40f45ebe7211fd51aaf994d5415dc74d193ec4548f18045b278849e59292`，生产仍新增 138 行，测试共新增 238 行。沿用同一构建目录与隔离方式，单线程执行上述 initial_union 命令，15:11:52–15:12:29 CST，含构建 37 秒，测试程序 24.44 秒，1 通过、0 失败、108 过滤。

- 双方完成后 B、A 再次同步，各端分别复核 4 个原生 ID、2 份创建记录、对应逻辑 ID 的交接凭据及逐文件不变的身份存储。逐 ID 重新 thread/read，接收目标在 resume 前仍为零轮。
- 移走共享库，分别为 A 接收的 T2、T4 和 B 接收的 T1、T3 重启官方宿主。按目标 ID 执行 thread/resume，核对返回 ID 和本机项目，追加探针。四次独立读取发往隔离回环端点的请求，源首轮标记起均为用户、助手、用户、助手、探针五条消息，逐轮角色及文本与源端读回一致，第二轮各自的唯一标记匹配。仅验证宿主请求，未用模拟回答证明真实模型交付。未观测宿主启动总数、首帧耗时及超时率。

补证后 pnpm check:rust、pnpm build:rust 通过。RUST_TEST_THREADS=1 pnpm test:rust 在 15:13:16–15:14:52 CST 一次通过，96 秒，276 通过、0 失败、123 忽略、6 个零测试目标，提交前专项另 1 通过。

##### <a id="union-images"></a>2026-12-30 原图回流与保护

静态复审 9eaa4e1 确认首次自审两项已补，另发现带图成员因无普通摘要而无法回流。按 [SYN-01-05](../../10-requirements/REQ-SYNC.md#syn-01-05) 和 [TEST-17](../READINESS-SYNC.md#test-17) 续验。基线 0e0e66eda467151554d2f0bb197a128548630587，git diff 0e0e66e -- crates 的 SHA-256 为 `6230d1fd75faf2299ce183bf24c8c4f1908c54f2ccd4eedb3993b9c4d360ab0a`。获准增加的 37 行测试覆盖原图和拒绝条件。沿用前述 macOS Local、独立构建目录、原生程序与临时 CODEX_HOME。全程 RUST_TEST_THREADS=1。

A 用 backup --allow-image 只授权 T1 第二轮的一张合成 PNG，发布后移除本机文件。回流核验原发布版本、当前版本、原生历史、对端逐轮继承来源、图片所在位置和实际字节。原有会话不重新接收。发布并集时仅按核实的位置、原定位串和内容摘要取既有对象，未给本机路径增加读取权限。普通备份不带同步校验上下文。

在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects initial_union_images -- --ignored`。每轮 1 项，CST 15:26:47–15:28:11 三次失败，前两次修正导出资源与文本分开读回以及撤权更新身份状态的测试假设，第三次未取得确认。15:28:52–15:31:15 三次失败，前两次定位单项目发布仍报“同步需要完整原文。”，接入单项目后纠正 A 的导出资源比较。15:31:25–15:31:50 加 --nocapture 首次通过，发现对象失败仅返回通用错误。15:32:59–15:33:41 增加错误定位及发布前损坏断言后 1 通过、0 失败、109 过滤。跨版本从首次探针至首次通过含开发时间 303 秒，最终版本单次含构建 42 秒，测试程序 22.20 秒。无逐次宿主首帧和超时率数据。

- 实测两端各自四条，逐 ID 核对两轮内容。两份 T1 导出各一张图，摘要和数据 URL 均与原 PNG 一致。双方重试成员、身份记录和共享库不变。断源重开四个接收目标，只有 T1 的宿主请求包含该图，位于第二轮且仅一次。
- 确认接收前分别损坏、移除图片对象，均退出 1，mediaReview 指向 T1，拒绝后对象集合和身份记录未变。修复后撤销 B 的授权，旧确认被拒绝，无新增目标回执。重新授权接收后在发布确认前破坏对象，再次退出 1，mediaReview，未推进身份或修改存储。修复后重新确认成功。A 本机 T1 新增一轮后退出 1，原文第三轮仍可读，未覆盖双方版本。未测真实模型、跨机验收与其他资源类型。

pnpm check:rust、pnpm build:rust 通过。pnpm test:rust 在 15:34:02–15:35:18 有 38 通过、1 失败、2 忽略、1 个零测试目标，offline::navigate_offline_by_lists_only 缺“仅供查询”提示。15:35:24–15:37:02 复跑 276 通过、0 失败、124 忽略、6 个零测试目标，提交前专项另 1 通过。含首次失败与等待共 180 秒。15:37:23–15:38:27 运行 `cargo test --locked -p macaron-cli --test projects -- --ignored initial::initial_union initial::initial_images initial::initial_pairs initial::initial_masked_and_revoked initial::initial_partial_retry`，6 通过、0 失败、104 过滤，含构建 64 秒。未见显式 TimedOut，无法观测宿主启动总数及首帧分布。

拟合并基线 c0e6830e8fafa9456ee4d0dbc6d355dee93075cf 新增查询比较入口，published.rs 新增 common_history，未改变本轮单条导出、同步和原生接收路径。保留 QRY-04-05 记录。上述结果来自任务分支，未在拟合并树重复运行。

##### 2026-12-30 多图故障定位复验

73edd0d 静态复审确认原图回流、授权和断源补证，另提资源级定位及逐图读放大两项 P2。本轮改用同一轮中两个不同 PNG，按会话内图片出现顺序从 0 编号，错误不含本机路径。接收和投影边界按摘要和长度去重核验，单次图片读取只检查当前授权、定位和该对象内容。未测性能增益。相对 0e0e66e 的 crates 差异 SHA-256 为 `20a72f7e85d43247421ace9e1916ecf2fac00bd95d0e35babc3cd088585c107c`，生产新增 291 行、测试新增 387 行，合计 678 行，比原估多 98 行，包括经协调追加的原图保护和定位。

同环境、同命令，单线程，以下时段均为 CST。15:40:56–15:42:20 带图样本一次通过 1 项，109 过滤。接收前损坏和移除第二个对象均只报 T1 位置 1，发布前破坏第一个对象只报 T1 位置 0。拒绝后共享库与故障现场一致，身份记录不变。修复后双方逐 ID 导出 T1 各两张，分别核对对象摘要与 URL。断源后仅 T1 目标请求出现两张对应原图，各一次，位置和顺序正确。15:47:54–15:48:58 复跑上一轮同组 6 项全部通过、104 过滤。

pnpm check:rust、pnpm build:rust 通过。pnpm test:rust 在 15:42:41–15:44:49 有 35 通过 4 失败，15:45:04–15:47:45 有 33 通过 6 失败，均为 archive 组中止，含 archive.rs:107 提示断言，各 2 忽略、1 个零测试目标。15:49:08–15:50:29 复跑 276 通过、0 失败、124 忽略、6 个零测试目标，提交前专项另 1 通过。从首次到通过共 468 秒，含等待与中间专项。未观测到明确超时信息，宿主启动总数和首帧耗时仍不可得。

##### <a id="union-pair"></a>2026-12-30 项目名遮盖后的双端首次汇合

PR #123 的 P2（评论 5095690075） 对应 SYN-01-05、TEST-17。上一轮 e706e68 静态自审及独审通过，GitHub CI 五项通过，GitHub 审阅发现 A 目录末版为遮盖版时遗漏配对原文。修复后相对 0e0e66e 的 crates 差异 SHA-256 为 `3a3698315fe6972481d9c52b7037bd70288f860b7338427f7203e6df23c75b19`，生产新增 295 行，测试新增 424 行，累计比原估多 139 行。沿用上述 macOS、隔离目录及单线程环境。

- 在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects initial_union_masked_project -- --ignored`。A 的项目名含合成风险标记，正文正常，先发布原文再发布遮盖版，独立核对遮盖快照的两个成员均无 original。16:04:16–16:05:29 CST 在 e706e68 加测试，1 失败，回程实际返回 noCommonVersion，未取得原文发布确认。
- 目录末版继续用于缺失检查，回流与重试改用已核验的同业务版本配对原文和对应版本引用。16:05:41–16:07:05 同命令 1 通过，110 过滤。从复现开始含修改、等待及复跑共 169 秒。两端按 ID 导出四条完整历史，重试后成员、交接和身份记录未变，断源逐目标核对两轮问答。C 未混入，同 ID 本机新增轮次仍拒绝覆盖。
- 16:07:10–16:08:45 复用原图回流轮的组合命令，initial::initial_union 过滤同时选中新样本，7 通过、0 失败、104 过滤，含原图保护、双版本和遮盖撤权。未观测宿主启动总数、首帧耗时和超时率。
- pnpm check:rust、pnpm build:rust 通过。16:08:59–16:10:57 CST 单线程 pnpm test:rust 一次通过，118 秒，276 通过、0 失败、125 忽略、6 个零测试目标，提交前专项另 1 通过。

<a id="evidence-syn-01-06"></a>

## SYN-01-06 防止误补回

见[同版缺项暂缓](DEL-01-VERIFICATION.md#evidence-del-01-05)。

<a id="evidence-syn-01-07"></a>

## SYN-01-07 限定写入设备

syn01_join_publication_probe 中 B 发布后 A 的文件原样保留。未验证多来源并发。见[共用对照](#evidence-syn-01-01)。

<a id="evidence-syn-01-08"></a>

## SYN-01-08 区分发布与接收

空 B 接收后退出 1，原库不变，另行确认原文后才发布自身分支。对端离线情况待验。见[共用对照](#evidence-syn-01-01)。
