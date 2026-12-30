# MNT-04 容量与限制说明

[需求](../../10-requirements/REQ-MAINTENANCE.md#req-mnt-04) · [验收分册](../READINESS-MAINTENANCE.md#mnt-04) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

<a id="evidence-mnt-04-01"></a>

## MNT-04-01 分开查看本地与仓库用量及统计依据

| 现行需求号 | 旧样本号 | 适用条件 | 开发状态 | 验证状态 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|---|---|---|
| [MNT-04-01](../../10-requirements/REQ-MAINTENANCE.md#mnt-04-01) | [旧 MNT-04-01](../READINESS-MAINTENANCE.md#old-mnt-04-01) | macOS Local，受信本机 RPC | 已实现 | 已有实测 | — | [TEST-36](../READINESS-MAINTENANCE.md#test-36) [容量开发验证](#capacity-20261230)、[同步锁复验](#capacity-lock) | Linux 与正式验收待安排 |

<a id="capacity-20261230"></a>

### 2026-12-30 Local 容量开发验证

#### 版本与验证条件

基线 `42912c97df96ad2747a01d121fb05c120030e528`，生产新增 95 行，测试新增 96 行。验证代码树 `ca8950ef45223d304fbc70a5b5fb286465ea2de9`（文档更新前）。macOS 26.5.1 arm64，Rust 1.99.1、Node 24.19.0、pnpm 12.15.0，专项使用 Codex CLI 0.180.0、Chrome。隔离 CODEX_HOME，独立临时 HOME、Local 目标与环回随机端口。

#### 执行与复跑

[独立客户端](../../../crates/macaron-app-server/tests/local.rs) 的 `capacity_separates_received_archive_and_repository` 通过 Initialize、Preview 和 Decide 保存合成配置，随后只发 Capacity。进入 crates 执行 `cargo test -p macaron-app-server --test local capacity_`。初次 1 失败，漏授 Capacity 导致返回空，补齐服务授权后 1 通过。补充重叠和替换断言后最终专项 1 通过、2 过滤。首次 check:rust 因测试权限字面量触发 non_octal_unix_permissions，改为等值 0o000，复查与构建均通过。

#### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| 断言 A | 正向 | 分开计量，重复引用不重复计对象 | 归档未创建时 0 且目录仍不存在。写入后本机 measured 5 B。仓库 estimated 与独立逐文件读回总长相同，含初始化文件、6 B 对象和两份各 7 B 引用。两侧有来源、范围、限制及共同观测时间 | 符合 | first、snapshot |
| 断言 B | 正向 | 单侧变更不影响另一侧 | 本机增至 7 B，仓库不变。仓库增加 3 B，本机不变 | 符合 | second、third |
| 断言 C | 反向 | 局部不可读不报总量 | 先后将两侧各一个文件设为 000，受影响侧 unknown、bytes 为 null 且说明权限限制，另一侧不变 | 符合 | partial |
| 断言 D | 反向 | 拒绝重叠，目录替换不误报空仓库 | 跨侧硬链接两侧均未知，配置与目标嵌套或来源等于目标时 Core 拒绝，仓库换成同名空目录仅仓库未知 | 符合 | linked、replaced |

#### 写入与恢复读回

容量请求无写入。测试直接枚举归档和仓库并读回文件名与完整字节，正常查询前后相同。不可读时读回权限仍为 000，由夹具恢复 0600 后再次逐文件对账一致。未改配额或触发回收，无恢复和重启写入流程。

#### 限制与复验

仅覆盖 Local 受信服务，使用扁平合成对象与共享引用样本。未测不同物理卷、Linux、图形入口、其他后端及历史到期或超限保护。Local 无独立计费用量接口，按可见文件估算。无正式验收结论。

#### 工程检查与未决专项

根目录 pnpm check:repo 首次通过，补文档时发现重复场景编号，改为同一场景下四条断言后通过。pnpm check:rust、pnpm build:rust 最终均退出 0。RUST_TEST_THREADS=1 pnpm test:rust 在权限字面量修正前后各 283 通过、0 失败、127 忽略、6 个零测试目标，另各有提交前专项 1 通过。

RUST_TEST_THREADS=1 pnpm test:extended 退出 1，报告 100 通过、11 失败、2 受阻、1 Linux 专用不适用。失败项如下，尚无基线对照，未判定归因。

- data_rpc::independent 在 projects/data_rpc.rs 第 319 行比较 CLI 和 RPC 的分页结果失败。
- divergence::exchange_preserves_local_main、initial::initial_join_publication_probe、initial::initial_masked_and_revoked、initial::initial_unknown_before_receive 在 sync/divergence.rs 第 163 行及 sync/initial.rs 第 52、974、1109 行失败。
- mapping::root_mapping、project_plan::project_hundred、single::representation_title、single::single_pack_versions 分别在 restore/mapping.rs 第 124 行、restore/project_plan.rs 第 539 行、backup/package.rs 第 585 行及 restore/import.rs 第 59 行失败。
- 默认清单还运行了 storage::s3::tests::isolated_cas 和 storage::s3::tests::wire_faults，未设置 MACARON_RUSTFS，两项均在 crates/tests/s3_service.rs 第 36 行失败。
- bind_local 和 publication::reopen 子进程退出 0，专项入口未确认目标通过，按受阻记录。

容量断言已通过，整套专项未通过。涉及同步、恢复、历史查询和专项入口的处置范围待协调。

### 2026-12-30 合入 #130 后的定向复验

同机同工具，基线 `6de069065cb64a033b482bba30bb06a84f8dd8b8`，文档更新前代码树 `89c40d11328d7f8daebb02eda7c98e83247e9a88`。#130 修改恢复、交接登记及相关测试，未改容量实现与测试。按受影响范围复验，pnpm check:rust、pnpm build:rust 退出 0。在 crates 执行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-app-server --test local capacity_`，1 通过、2 过滤，A 至 D 及独立文件读回均符合首轮预期。文档整合后核对 MNT-03 与 MNT-04 条目及链接，需求总数不变。

- 不设置 RUST_TEST_THREADS，运行 `pnpm test:extended bind_local publication::reopen` 退出 0，2 个清单项通过。专项逐行核对完整的 test 名与 ok。第二项由 publication::synthetic_local 执行，两个父用例均通过 publication::exercise 启动 reopen 并断言子进程成功，子进程不另加计。首轮串行输出未匹配，保留原受阻记录。
- 按派单续办提供的独立基线复现结果核对，首轮同步 4 项、恢复 2 项、独立包 2 项与既有 recent 摘要相关断言一致，data_rpc 第 319 行也已在容量改动前复现。#130 已修订 import.rs 第 59 行附近的断言，显式核对 recent，`pnpm test:extended single::single_pack_versions` 退出 0，1 通过。其余未复跑，保留原失败。
- 新增方法仅由配置服务显式分派 Capacity，既有 CLI、数据服务 Items、同步及恢复路径均不调用，未改共享统计或摘要写入。上述失败不由本次容量查询引入。两个 S3 服务测试缺 RustFS，未计入 Local。未重跑无关全量，不推定整套专项通过。

<a id="capacity-lock"></a>

### 2026-12-30 容量查询与同步锁复验

前版 `cda9e987671f64163faf91dfa795935c996b3bce` 在扫描期间持有共享锁，可能阻止同步获得非等待独占锁。返修代码树 `95920116ac65c9524c7e299badeb0dec749d66c7`，相对 #130 新增生产 122 行、测试 109 行。移除容量路径的目录锁，前后核查配置与身份，每侧两次比对文件名、长度和修改时间，目录身份变化或清单不符时该侧未知。两侧按需观察，不保证跨目录原子快照。

同机、同工具和隔离样本。pnpm check:rust、pnpm build:rust 通过。crates 下容量定向测试 1 通过，随后 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-app-server --test local` 2 通过、1 忽略。设置 LA12_CLI 为本轮 debug/macaron 的绝对路径并指定官方 0.180.0，追加 `-- --include-ignored` 后 3 通过、0 忽略。原 A 至 D 与独立读回仍符合预期。

断言 E 在客户端按同步顺序持有 HOME、配置、仓库的独占锁，并持有接收归档独占锁。服务线程在锁未释放期间成功返回两项与首次一致的统计。客户端仍持锁时写入 2 B，下一次查询读回本地 7 B、仓库不变。仅验证锁互不排斥和写后读回，未执行完整并发同步或外部进程竞态注入。按本轮范围未重复无关全量，首轮专项失败记录保留。

### 2026-12-30 合入 #131 后的同入口复验

基线 `5d1b87459b2b4f74926e36f68b14375bb0d5224f`，代码树 `6bbc82898999f206618853fa675ab41d072bae93`。保留同一测试文件中新增的 Doctor 与 Capacity 用例，核对独立方法、授权、接口表、MNT-01 与 MNT-04 的分册和证据索引。与上一轮相同的环境与构建检查，pnpm check:rust、pnpm build:rust 均通过。crates 下指定 LA12_CLI 和 LA03_CODEX 执行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-app-server --test local -- --include-ignored`，6 通过、0 失败、0 忽略，包括 A 至 E 的容量读回、3 条 Doctor、official 和 restricted。上轮范围限制不变。

<a id="evidence-mnt-04-02"></a>

## MNT-04-02 文件或仓库超限后仍能打开上次有效版本

| 现行需求号 | 旧样本号 | 适用条件 | 开发状态 | 验证状态 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|---|---|---|
| [MNT-04-02](../../10-requirements/REQ-MAINTENANCE.md#mnt-04-02) | [旧 MNT-04-04](../READINESS-MAINTENANCE.md#old-mnt-04-04) | macOS Local、独立包 | 已实现 | 已有实测 | — | [TEST-36](../READINESS-MAINTENANCE.md#test-36) [限额与旧版读回](#quota-20261231)、[提交边界复验](#quota-recheck)、[失败标记与接入](#quota-join) | Linux 和正式验收待安排 |

<a id="quota-20261231"></a>

### 2026-12-31 Local 写入限额与旧版读回

#### 版本与验证条件

基线 `9eaf758d0fc49653438993c9c71a55b7c9c6f749`，候选相对该基线的 `git diff 9eaf758d0fc49653438993c9c71a55b7c9c6f749 -- crates` 的 SHA-256 为 `dae2bcb4f290e5f2e7df209b7db5320673997725632268872506a99292b87105`。Debug macaron 的 SHA-256 为 `76da19e770793de61d31cb9e3c59b4efdb7f4ca46b87c6aadc7d5ce42b133eca`。Rust 新增 494 行，其中生产 243 行，测试 251 行，含首次超限、重开导出和项目缺项补证。

macOS 26.5.1 arm64，Rust 1.99.1、pnpm 12.15.0。指定 LA03_CODEX 为本线已核对的 Codex CLI 0.180.0。独立临时 CODEX_HOME，CLI 样本另建隔离 HOME、宿主目录、合成项目和仓库，使用随机回环端口及官方 App Server stdio RPC。无真实会话。每轮从新样本开始，用例退出后清理样本目录。

#### 逐项实测与独立读回

| TEST-36 断言 | 预期 | 实测与对照 |
|---|---|---|
| [Local 对象边界](../../../crates/macaron-core/src/storage/local/limits.rs) | 不超过限额可写，超过时保留旧版 | 固定新对象 256 字节。单文件上限 257、256 时读回一致，255 时拒绝且新键缺失。仓库限额以旧版文件长度之和加 257、256、255 分别重复，结果一致。六次重开均读到原引用和 prior 内容。 |
| 引用切换 | 核验后才可见 | 新对象已写入，等长引用替换后总量超 1 字节时 CAS 拒绝。恢复上限到精确总量，在暂存引用写到一半时中断，重开仍为原版本且总长度未变。重试 CAS 后沿新引用读回完整 256 字节，旧对象仍能读。 |
| [正式 CLI](../../../crates/macaron-cli/tests/project/scope.rs) | 超限可定位，未知不估算 | 初次仓库限额 1 字节，确认后退出 1，仓库逐文件不变。移除限制后发布成功，storageLimits 三项均为 null。再增加一个会话，分别限制单文件 1 字节和仓库不允许增长，确认两次均退出 1，报告限制类型及重试办法。逐文件内容、设备引用代次和根对象、清单摘要均与成功版一致。每次从旧快照另导出，verify 退出 0，包摘要与失败前一致。解除限制后两成员均归属原项目。 |
| 项目缺项 | 不按缺项删除 | 通过 project/delete 移除合成项目，再新增无归属会话。预览列出缺项，单文件超限时根引用不变。解除限制后重新确认，部分发布退出 1，published 为 true，根目录保留原项目记录，旧清单仍可读。 |
| [独立包](../../../crates/macaron-app-server/src/in_process/portable.rs) | 旧包保留，新包不提前可见 | 对 4194304 字节上限检查下界相邻值、等值、上界相邻值，仅超 1 字节拒绝。在真实暂存文件写入一半后分别注入 StorageFull、QuotaExceeded、FileTooLarge，报告 --output、额度未知与重试提示。每次目录内只剩旧包，重新解码及 SHA-256 对照一致。短写后返回成功也因读回不符被拒。同名竞写由先建文件保留内容。腾出新路径后再次导出，新旧两包分别读回。 |

#### 执行与复跑

在仓库根目录设置上述隔离环境，运行 `pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust`。首次 Clippy 指出测试中不必要的 clone，改用 std::slice::from_ref 后复验。两项库内用例可在 crates 目录用 `cargo test --locked -p macaron-core -p macaron-app-server --lib quota_` 定位。

最终仓库规范、Rust 检查和构建均退出 0。串行 Rust 回归退出 0，各测试摘要合计 287 通过（含 publication::reopen 子进程 1 项），0 失败，134 忽略。CLI main、Web Server lib 及四个 crate 的 Doc-tests 为零测试。预提交检索专项另计 1/1 通过。

Release macaron 的 SHA-256 为 `22575da8c8f92f076dd8aafa897772eee9304d21ad3d0177a77da9690f3ea745`。以下专项退出 0，5/5 通过，依次覆盖限额与重试、首次批次中断、结果未知、独立包与正式快照共用恢复目标、移除项目缺项。

```sh
pnpm test:extended scope::quota_preserves_published_batch scope::batch_retry::first_batch_interrupted scope::batch_retry::first_batch_uncertain scope::selection::batch_and_single_package_share_target scope::movement::removed_project_is_a_gap
```

#### 限制

两类导出共用暂存与独占发布。空间错误采用真实部分写入后注入 I/O 错误，未耗尽物理卷。竞写在暂存期间创建同名目标，独占改名拒绝覆盖。未验证断电、文件系统损坏、Linux、Windows 或正式验收。首阶段仅覆盖 Local，Git 和 S3 暂缓。引用切换后若目录同步失败仍按回执未知处理。

<a id="quota-recheck"></a>

### 2026-12-31 单项目完成标记和首次批次提交边界复验

首轮候选 `901e1a2dcd36cdfea819843f92a54492a3701b73` 静态自审发现两处缺口。固定单项目可能在 CAS 后才遇到完成标记写满，首次批次可能在暂存证据缺失或 Intent 后给出不适用的重试建议。首轮记录仅覆盖当时的样本。结束审查后复用上述 macOS 环境返修。第二轮相对同一基线的 crates 差异 SHA-256 为 `15a47a298e7a0a4dc8680ce23acf477ca7e957e5de71dad07d0660c44a086193`。累计新增 Rust 692 行，含生产约 297 行和测试约 395 行。按本次预算调整授权，增量主要用于这两个窗口的故障注入与读回。

| 提交边界补证 | 预期与实测 |
|---|---|
| [单项目完成标记](../../../crates/macaron-core/tests/backup/publication.rs) | publication::quota_before_single_project_marker 通过。使用与固定单项目共用的 Reviewed::commit，已有一版时在 published-v1 写入处返回 Capacity，CAS 调用 0 次。重开仓库只列旧版，读回清单摘要、事件和图片内容一致。解除故障后重新确认，版本数从 1 到 2，新版内容读回一致。 |
| [首次批次](../../../crates/macaron-core/src/backup/formal/batch.rs) | quota_first_write_requires_reconciliation 通过。在真实 Local 暂存文件写到一半后注入 StorageFull，分别命中首个暂存对象、封存对象和设备引用。独立打开仓库，三次均未出现引用或残留临时文件，前置对象分别保留 0、1、2 件。读回日志末态依次为 Failed、Intent、Intent，均要求按批次核对，禁止直接重发。这里没有上次有效版本，也没有自动恢复的证据。 |
| 已有版本、独立包与缺项 | 复跑首轮边界、部分写入、同名竞写、旧版独立导出、项目缺项及重试。沿用首轮独立读回断言。 |

开发时测试夹具新增字段漏初始化及测试模块缺少 fs 导入导致编译失败，修正后定向运行 `cargo test --locked -p macaron-core --test backup quota_before` 1/1 和 `cargo test --locked -p macaron-core --lib quota_` 2/2 通过。正式复验命令同首轮，Release 专项增加固定范围和首批失败后更新范围。

```sh
pnpm test:extended scope::quota_preserves_published_batch scope::batch_retry::first_batch_interrupted scope::batch_retry::first_batch_uncertain scope::selection::batch_and_single_package_share_target scope::movement::removed_project_is_a_gap scope::selection::dynamic_and_fixed scope::batch_retry::retry_new_first
```

第二轮 Debug 和 Release macaron 的 SHA-256 依次为 `c7b9e94d11b2f058d422378e0d5bbc579d9e25b81edd2cddf8b8e9c1d8201fe6`、`f8cba2ac7a483ef19589d2441d9d33236996852ad81435ac262dcf3022b50d06`。两轮表头重复使用场景号导致仓库检查失败，调整表头后通过。Rust 检查和构建退出 0，串行回归摘要合计 289 通过（含 publication::reopen 子进程 1 项），0 失败，134 忽略。CLI main、Web Server lib 和四项 Doc-tests 为零测试。预提交专项另计 1/1，Release 专项 7/7，均退出 0。首轮的平台和物理卷限制仍适用，首批无可靠恢复证明时仅验证安全暂停，未执行人工核销或正式验收。

<a id="quota-join"></a>

### 2026-12-31 引用未切换时清理本次候选标记

[PR #139 审阅意见](https://github.com/thundax-lyp/macaron/pull/139#discussion_r5100911173)指出第二轮 HEAD `280278f28bffed23b4bd64654108a243aec42828` 在已有版本的完成标记写入之后、设备引用切换之前失败，可能遗留无法归属的命名对象，影响新设备发布。本轮沿用前两轮基线和隔离环境。crates 差异 SHA-256 为 `f332fddbfe33c2f7e9b984b06baca6de1f36dd98975ebb2b74f2a4d283c1bfac`。本轮新增 Rust 138 行，含测试约 73 行，累计新增 830 行。

[定向回归](../../../crates/macaron-core/src/backup/formal.rs)首次编译时 metadata 名称有歧义，限定到 Local 后，crates 下执行 `cargo test -p macaron-core --locked --lib quota_join`，1/1 通过。用例在持锁的 Local 仓库预置首版和完成标记，登记旧标记及本次新建标记，引用暂存写到一半注入 StorageFull。向正式清理函数传入 Failed，重新打开后对照首版引用与旧标记，新标记为 Missing。随后另写新标记并模拟 CAS 成功后回执丢失，传入 Unknown，重新打开后新版引用与标记仍在。按已发布标记集合建立新设备视图，bootstrap 和新设备发布成功，另开句柄读回该设备引用。

该用例直接构造日志结果和接入所需的已核实标记集合。真实 CLI 的双设备接入另由 initial::initial_join_publication_probe 覆盖，未在同一 CLI 进程内强制磁盘写满。现有版本的单项目和批次写入在持锁期间只追踪本次实际创建的完成标记，清理前重新核对内容。日志或回执未确认时不删除，保留人工核对要求。平台、物理卷与正式验收限制同前两轮。

```sh
pnpm test:extended scope::quota_preserves_published_batch scope::batch_retry::first_batch_interrupted scope::batch_retry::first_batch_uncertain scope::selection::batch_and_single_package_share_target scope::movement::removed_project_is_a_gap scope::selection::dynamic_and_fixed scope::batch_retry::retry_new_first initial::initial_join_publication_probe
```

本轮 Debug、Release macaron 的 SHA-256 分别为 `f54f3362f230908d594646f3a97a2a1cef78a8b2a231a02af5ac5a49e4d01156`、`2662d9017bef497355058c23b027f8d8ae43ea1a7f10423a3d844d5915666731`。按首轮命令执行仓库规范检查、Rust 检查、构建与串行回归，全部退出 0。回归摘要合计 290 通过（含 publication::reopen 子进程 1 项）、0 失败、134 忽略。CLI main、Web Server lib 和四项 Doc-tests 为零测试。预提交专项另计 1/1，Release 专项 8/8 通过。
