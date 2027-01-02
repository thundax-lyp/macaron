# PRJ-03 唯一的会话归属验证证据

[需求](../../10-requirements/REQ-PROJECT.md#req-prj-03) · [分册](../READINESS-PROJECT.md#prj-03) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-prj-03-01"></a>

## PRJ-03-01 移动唯一归属

### LA05 2026-12-25

单选来源，基线 e60abf8，代码与测试树 743879b0616dda431d9d24bf508c3d0a79657e25。macOS 26.5.1 arm64，pnpm 12.15.0。官方 0.180.0-alpha.5.1 stdio 实验接口。独立临时 HOME、CODEX_HOME、Local 目标与两个同名合成项目，回环服务提供合成模型回答。

从 crates/ 运行 `LA03_CODEX=<应用内绝对路径> cargo test -p macaron-cli --test projects bind_local -- --ignored`，1 通过。每次创建新目录，setup 确认后从 project list 选择 A，project bind 确认并重读 setup，thread/start、thread/inject_items、turn/start 后执行 backup --project <sync-id> --dry-run --json。对照目标目录快照未变，未生成旧配置。成功后清理样本。`cargo test -p macaron-core --test capture` 8 通过。

TEST-24 子集。受控 Provider 在初读、轮次页、两次条目页及完整读之前分别把归属改为 B，五组均返回 WrongIdentity，逐组核对请求数止于元数据。第二次列表缺失返回 Changed。撤销授权后没有轮次请求。仅测预览，不生成删除计划，未在官方宿主执行跨项目移动。 无移动协调、基线保留或双端重试。本层断言通过，正式验收受阻。工程结果及探索失败见[采集记录](BKP-02-VERIFICATION.md#la05-2026-12-25)。

### LA05 分页复验 2026-12-25

单选来源，沿用上轮 macOS 与隔离样本。f11efa1 加入 invalid_first_page_is_the_last_request，运行失败 1 项。保留首个异常页的有效后续游标，期望请求止于本页。修复后代码与测试树 fa10a5aa744a3a6c1c5dc55586e46bfc65b0bf81，在 crates/ 执行 `cargo test -p macaron-core --test capture` 9 通过。核对受控请求方法和总帧数，异轮条目停于首个 thread/items/list，含握手 18 帧降至 15 帧，未再请求下一页。按上轮命令复跑官方 bind_local 1 通过，A 活动和归档各一轮，目标快照不变。正式验收仍受阻，原缺口保留。

### LV01 macOS 2026-12-25

单选来源 Core 移动或撤权停止后续正文请求，断源移走根后两版仍在。未模拟真实跨项目迁移后的删除传播。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。

样本限于 macOS Local CLI。仅开发样本。Linux、真实双机及正式验收未执行。

<a id="move-native"></a>

#### 2026-12-31 官方宿主能力

隔离 HOME 和 CODEX_HOME，回环合成模型完成一轮，用官方 Codex 0.180.0 stdio App Server 的实验接口创建 A、B、C 和线程 T。通过该版本生成的 JSON Schema 核实 thread/resume 不声明 projectId，thread/metadata/update 不提供预期旧项目条件。能力探针仅用于核实限制，产品移动不调用这两项写操作。

| 步骤                                             | 按原 ID 调用 thread/read 的结果            |
| ------------------------------------------------ | ------------------------------------------ |
| 关闭初始服务，重开线程                           | A，目录 a，1 轮                            |
| 第一进程 resume 显式传入 B、目录 b 和根 b        | 仍属 A，目录 b，1 轮，第二进程独立读回一致 |
| 第二进程更新到 C，再由第一进程按过时观察更新到 B | 依次为 C、B，目录 b，1 轮。两次更新均生效  |
| 关闭两个服务，重开后再读                         | B，目录 b，1 轮。四次服务退出均为 0        |

首次探针重启未配置合成模型，resume 返回 -32600。补齐隔离模型配置后取得上表结果。保留脱敏探针别名 PRJ03-C/probe.mjs，SHA-256 为 0d81c53581efc187b8d5e4d4a1ce682e2ac9c15b3c21d7135f674a44bca11fe5。不能依靠 resume 独占项目元数据写入。产品只在原生端已完成移动、同一目标和新映射可核实时认领该事实。

<a id="move-local"></a>

#### 2026-12-31 双侧移动

##### 版本与验证条件

| 项目       | 实际条件                                                                                                                                                                                                                                                                                                    |
| ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 被测交付物 | 基线 a8e68feb7de107b31fd8f88bf2d0f036990dbf03，代码与测试 fc22d973587012f8b1133a268c35759ea4c6a3c9。Debug CLI SHA-256 为 b2191bd88d236b198b94ad5db1c7364218704e8a3480e09a38f2b8986711aa75                                                                                                                   |
| 主测与补证 | Core [批次入口](../../../crates/macaron-runtime/src/backup/formal/batch.rs)、[恢复核对](../../../crates/macaron-runtime/src/restore/project/movement.rs)、[正式 Sync](../../../crates/macaron-runtime/src/sync/execution.rs)，[CLI 专项](../../../crates/macaron/tests/project/movement.rs)经进程内服务复核 |
| 环境       | macOS 26.5.1 arm64，Node.js 24.19.0，pnpm 12.15.0，rustc 1.99.1。LA03_CODEX 指向官方 0.180.0，SHA-256 为 80203a1d83c9e8ec14ae4089f33adc3cd0d9df1007498cb129f14b2fe811316c                                                                                                                                   |
| 隔离       | 独立临时 HOME、CODEX_HOME、Local 明文库、回环随机端口和合成轮次。双端由同机两个独立配置和 App Server 访问共享测试库，原生数据只经 RPC                                                                                                                                                                       |
| 对照       | 移动线程 T、独立成员 U、旧版 A/B 成员清单和设备代次。按设备引用重开目录，按清单对象摘要解码成员。目标另起服务，按交接 ID 查项目、目录及轮数                                                                                                                                                                 |

##### 执行与复跑

在 crates/ 设置 LA03_CODEX 和隔离 CODEX_HOME，运行 `RUST_TEST_THREADS=1 cargo test -p macaron-cli --test projects --locked scope::movement:: -- --ignored`。每项独立创建并回收样本。10 项通过，0 失败，111 项被筛除。首版专项误用批次字段读取旧单项目版本，改为读取实际设备目录。随后发现零轮目标可按 ID 查询但未列出，改为同时验证回执、ID 直读和列表一致性后复跑通过。首次 Rust 检查发现切片复制及多余单元表达式，已修正。

| 场景与断言                                                                                                    | 方向 | 预期与实测                                                                                                                                                                                                                      | 判定 |
| ------------------------------------------------------------------------------------------------------------- | ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---- |
| move_both、legacy_move_keeps_unrelated_update                                                                 | 正反 | A、B 任一单选均不转移 T。独立项更新时保留 T。双选后一次推进设备代次，两项目各新增一版，旧版仍归 A，当前仅 B 含 T                                                                                                                | 符合 |
| move_last_member_and_restore                                                                                  | 正向 | 最后一条移出后 A 清单为空。新接收端按 B 的目录映射首次恢复，重新执行复用同一批目标。首次接收与既有目标移动分开判定                                                                                                              | 符合 |
| sync_pair_default_move                                                                                        | 正向 | 先用 backup 保存原文，明确解除 T 的原生项目，再用 sync 双选 A 和 default。确认前版本未变，确认后仅 Default 包含 T、U。重复原确认返回同批次，再同步 changed=false                                                                | 符合 |
| verify_linked_native_move                                                                                     | 正向 | 原机旧版仅 A 含 T，双选 sync 发布后仅 B 含 T。对端已有目标，原生移动后按 B 的新映射确认 restore，moveVerified 返回原目标 ID。重启后项目 B、目录仍为原嵌套目录、0 个原生轮次。授权来源后重复两次 sync 均返回同一目标，未推进基线 | 符合 |
| verify_linked_native_move                                                                                     | 反向 | 目标未移动时返回 nativeMoveRequired。仅选 B、映射到旧根、确认前移回 A、未授权及撤权后均不能认领。过时答复后独立读取仍为 A。过程中设备目录未变                                                                                   | 符合 |
| removed_project_is_a_gap、retry_removed_first、same_device_default_moved、same_device_project_moved_elsewhere | 反向 | 项目失联、首轮范围变化、Default 或本机旧项目已失去原成员时不按删除或新建替代处理                                                                                                                                                | 符合 |

两侧移动发布仅生成成员清单与批次回执，沿用 T，不生成删除修订。已有关联路径只读核对原生目标，必要时确认保存新映射。未验证并发续写、归属分歧、实际模型续聊或 Desktop 可见性。单项旧证据不外推至这些场景。

<a id="evidence-prj-03-02"></a>

## PRJ-03-02 移动伴随续写

[需求断言](../../10-requirements/REQ-PROJECT.md#prj-03-02) · [分册状态](../READINESS-PROJECT.md#prj-03-02)

<a id="s10-directory"></a>

### S10 设备目录与移动证据

[TEST-24](../READINESS-PROJECT.md#test-24) 专项，基于 `59d8235` 的未提交工作区。macOS arm64、Local、Rust 1.99.1、Codex 0.180.0。测试使用隔离目录、合成项目和会话。限定开发回归，未做 Linux、Windows、真实双机或完整准入验证。

在 `crates/` 运行 `cargo test --locked -p macaron-core --test domain snapshot::directory`，3 项通过。[领域反例](../../../crates/macaron-core/tests/domain/snapshot/directory.rs)覆盖同批两次推进、目录顺序颠倒、同名异设备、同 ID 不同清单及覆盖复用。进入版在目标历史中前有旧版、后有新版，返回范围包含进入版和新版。复用旧版仍可选中该版，但不能证明移动。部分批次保留标记，由调用方按用途判断。

批次 ID 唯一性修正前在根目录运行 `pnpm run check:rust` 和 `pnpm run test:rust:fast`，格式、编译、Clippy 通过，快速测试 338 通过、217 忽略、8 个零测试目标。领域专项已包含在快速测试内。在 `crates/` 设置隔离测试用的 `LA03_CODEX` 后运行下列命令，91 通过、0 失败、112 过滤，耗时 256.21 秒。合并完成证明构造前的同组复跑不重复计数。

```sh
cargo test --locked -p macaron --test projects -- --ignored movement:: selection:: candidates:: cross_project:: initial_pairs sync_increment initial_roundtrip --test-threads=3
```

- [移动续写](../../../crates/macaron/tests/sync/initial/movement.rs)覆盖部分交接、同项目其他成员变化和原文改变。旧确认失效后，前者可保留已完成交接，原文改变时不再提供续写确认。
- [项目移动](../../../crates/macaron/tests/project/movement.rs)覆盖最后一条移出后恢复、同设备项目变更、普通备份不能充当移动同步，以及设备条件写入前中断。
- [选版与核验](../../../crates/macaron/tests/project/selection.rs)覆盖相邻表示复用与无关清单损坏。以上证据不覆盖 PRJ-03-04 的独立归属裁决。

#### 固定选择的 ID 唯一性复验

同设备两批独立推进且分别按批次内容重封回执。修正前 `fixed_selection_requires_one_meaning_per_id` 失败，目录接受重复批次 ID，按 ID 查找会先命中第一批。修正后目录拒绝重复批次 ID 及批次与项目快照同名，仍接受单项目历史前缀的原回执。目录专项 4 项通过。

修正后 Rust 检查通过，快速测试 339 通过、217 忽略、8 个零测试目标。在 `crates/` 复跑下列原生专项，25 通过、178 过滤，耗时 46.32 秒。`dynamic_and_fixed` 覆盖丢失回执后按原确认重试，以及复用旧快照。未重跑上述全部 91 项。

```sh
cargo test --locked -p macaron --test projects -- --ignored scope::selection:: scope::movement:: candidates::partial_batch candidates::versions sync_increment_batch initial_pairs --test-threads=3
```

### 2027-01-01 Linux 与跨端移动接收

[TEST-24](../READINESS-PROJECT.md#test-24)、[TEST-17](../READINESS-SYNC.md#test-17) 中 PRJ-03-02 的移动续写断言。M 为 macOS 26.5.1，L 为 Ubuntu 24.04.5 Docker，均为 ARM64、Rust 1.99.1、Codex 0.180.0、pnpm 12.15.0。两端临时 HOME、CODEX_HOME、项目及设备身份独立。只用合成文本、Local 明文、官方 stdio RPC 和回环模型。

- 基线 f8ef049 加下节修复。工作区跟踪文件包 SHA-256 为 34820dd4f667033884fbc251ed77373fc29d0df2ed568e03d4e8fc89b8aab8bd。后续仅隔离 journal 测试，双端复核包 c3dc7c7af71dd3d9cca08467b726fadac77d28d74e1b52a471de9f5a3b3fad45。CLI 使用下节 M 产物，L SHA-256 为 b891b6b0e09f527d8b085413b1b29ab7f5268fc9f460a86cccd301843a832f8f。
- 在 crates 运行 `cargo test --locked -p macaron --test projects -- --list` 或对固定测试程序传 `--list`，双端 199 个名称一致。下节五个过滤条件各 69 通过，L 耗时 39.10 秒，逐名对照一致。另用 `--ignored representations::representation_orders restart::restart initial::initial_masked_and_revoked scope::batch_retry::batch_representation_orders restart::retry_pinned_version_after_publication` 各 5 通过，覆盖同版顺序、撤权、风险拒绝和指定版本重试。
- 隔离副本扩展 [movement.rs](../../../crates/macaron/tests/sync/initial/movement.rs) 为分阶段夹具，使用 `--ignored --exact initial::movement::bridge`，ENT_BIN 固定本端 CLI。PHASE=source 在旧项目发布 T、U，原端将 T 移至新项目。peer 加入数据集、授权、接收后在 T 续写并发布。finish 由原端授权对端，选择旧新项目接收。各阶段重启进程，核对逻辑 ID、回执、实际模型请求和原生轮次。临时夹具未纳入仓库。

| 样本                               | 实测                                                                                                                                                                                                                                                                   | 边界                                                                                                                                                                                                         |
| ---------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| M→M、M→L、L→M、L→L 双版本恢复      | 4/4。两来源分别发布两版，目标加入各自独立副本，指定旧版、默认新版分别重试，目标 ID 不同。两次重启续聊均只有一次首轮，新增轮仅新版出现，RPC 分别读回项目及一轮本机对话。                                                                                                | 最初以独立副本参数请求默认版本未得到快照。改为加入仓库后，若先在旧目标续聊再应用新版，四组均暂停。最终顺序为先恢复并重试两版，再分别续聊。                                                                   |
| M 移动、L 续写及 L 移动、M 续写    | 2/2。T 交接到新项目，U 仍在旧项目。重试复用后继，续聊与再次重启读回中对端增量仅一次。                                                                                                                                                                                  | 两次传递合成归档，属于迁移证据。                                                                                                                                                                             |
| 两个独立 L 容器共用 Docker ext4 卷 | 3 个阶段均通过。同一卷直接读写，仅交换设备和样本标识及映射信息。T 后继初始零轮，续聊后重试读回一轮，增量不重复，回执、映射及共同基线不变。                                                                                                                             | 同一物理机，未覆盖两台真实 PC。                                                                                                                                                                              |
| M 与 L 直接共用 Docker 绑定目录    | 初次容器工作目录不可写。修正隔离目录属主后，两方向均在 L 的 Local 配置阶段停止。挂载类型 0x6a656a63 不在 [Linux 允许列表](../../../crates/macaron-adapters/src/storage/local/checks.rs) 中，返回“无法确认本地目录可读写和条件发布能力，请检查权限、文件系统和目录锁。” | 未放宽存储检查。缺 [CFG-01-03](../../10-requirements/REQ-CONFIGURATION.md#cfg-01-03) 两台真实 PC 及共用 Local 环境，未覆盖[双机往返](../../10-requirements/REQUIREMENTS.md#双机往返)真实模型和后续 A2 回传。 |

L 的 pnpm test:rust 两次在 journal::lost_response 即时重开时返回 Err(Busy)，中间单例和整轮复跑通过。沿用 Unix PROCESS_CREATION 写锁隔离并行子进程创建，未改变生产锁及断言。L 在 crates 执行 `cargo test --locked -p macaron-runtime --test integration` 后用同一测试程序再跑 20 轮，21 轮各 32 通过。pnpm test:rust 最终 299 通过、214 忽略、8 个目标零执行，另有 precommit 搜索专项通过。Linux 补跑 `cargo test --locked -p macaron --test storage_config -- --ignored readonly_mount_rejects_preview_and_confirmation_before_writes` 1 通过。M 独有的追加目录、删除权限和扫描保护三例不计入 L。

M 的 pnpm check:rust 通过，pnpm test:rust 首轮 capacity_separates_received_archive_and_repository 在保存配置时未获得预期结果，原因未确定。单例复跑 1 通过，integration 32 通过，完整默认复跑 302 通过、213 忽略、8 个目标零执行，另有 precommit 搜索专项通过。

### 2027-01-01 部分交接后来源重新发布

TEST-24、TEST-17，macOS 26.5.1 arm64 Local CLI 开发验证。基线 f8ef049，修复后 [movement.rs](../../../crates/macaron-runtime/src/sync/execution/movement.rs) Git blob 为 4e70f6a09cfed5d364fe3accf541e481c5c69e1a。沿用下文双临时 HOME、CODEX_HOME、合成存储、环回模型及官方 Codex 0.180.0。Rust 1.99.1，pnpm 12.15.0。

在 crates 运行 `cargo test -p macaron --test projects -- --ignored initial::movement::`，16 通过，moved_append_republish 失败。来源新增无关会话后，项目覆盖范围参与计算的 business 摘要改变，导致已交接项无法复用。改为逐版本核验项目、会话信息、原始记录封印、工作目录和重开的事件。修复后用过滤条件 `moved_append_republish` 复跑，2 通过、197 过滤。

- moved_append_republish 按预期拒绝旧确认，重新预览复用已完成的 T，仅补交接 U。两份回执分别指向新项目的不同目标，续聊中各自增量只出现一次。移除 T 的 ready 和 handed 后重试无确认、交接文件不变。
- moved_append_republish_changed 在已接收的 T 上再次追加并发布，旧确认失效，重新预览也未发放许可，已有交接文件逐字节不变。

固定 Debug CLI 与 projects 测试程序到独立临时目录，ENT_BIN 指向该 CLI。运行 `projects --ignored initial::movement:: scope::movement:: initial::sync_increment candidates:: mapping::root_mapping`，69 通过、0 失败、130 过滤，168.10 秒。CLI 前后 SHA-256 均为 f55694407cb85bd33661809ee487a6f679366df9d74efa0a13f13722ba0ebf1f。

根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0。默认 302 通过、213 忽略，8 个目标零执行，另有 precommit 搜索专项 1 通过。pnpm check:repo 在原目录因遗留的未跟踪 packages/macaron-app 构建目录失败，在包含本轮修改的 git ls-files 文件副本通过。本轮未覆盖 Linux 和双机正式验收。

### 整合逐会话选主后复核移动历史与多根映射

第三轮静态自审在 ee915a5054f5db127289ef393147090bc96dbf08 指出移动后插入无关批次、已绑定多根项目仍可能阻断接收。整合 #154 基线 c2a4cc2ca67bcc197d2391956090a4b44af59572，返修 crates 树 fd8bee99763cef45a8b696e0b1b97c35e0cba135。沿用下文 macOS Local CLI 隔离环境、TEST-24 和 TEST-17 合成样本。相对该基线累计生产 +558/−10，测试 +581，新增 1,139 行，较原估算分别多 128、161 行。

在 crates 执行 `cargo test -p macaron --test projects -- --ignored moved_append_multi_root moved_append_later_batch`，修复前两例失败，修复后 2 通过、0 失败、195 过滤，11.95 秒。按共同版本定位移出批次，核对原轮次与事件、移入后历史及唯一归属。多根项目复用已确认的映射。

| 场景                     | 预期                               | 实测与独立读回                                                             |
| ------------------------ | ---------------------------------- | -------------------------------------------------------------------------- |
| moved_append_later_batch | 发布移动后再备份无关项目仍能接收   | 官方 RPC 读回 A、B，目标在 B，重试后续聊请求中的新增内容仅一次             |
| moved_append_multi_root  | 原映射不变，目标落在新项目对应根下 | 读回映射和原生工作目录，核对嵌套路径、未移动成员和续聊内容，重试无重复交接 |

沿用下文固定二进制方法，projects 测试入口参数 `--ignored initial::movement:: scope::movement:: initial::sync_increment candidates:: mapping::root_mapping`。CLI 前后 SHA-256 均为 18315ed78d80c634b6b76cfc73f0f9473fbb437536d1c30e24189b687735b043。67 通过、0 失败、130 过滤，202.42 秒，包含按会话选主、只读计划、目标变化和中断恢复。根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0。默认回归 302 通过、0 失败、211 忽略，8 个目标零执行，另有 precommit 搜索跨页专项 1 通过。正式交接仍为原生零轮，未开展双机正式验收。

### 逐会话核验来源和部分成功重试

第二轮静态自审在 182be81ca334e192b5343e2446520e058ace3495 核实上一轮三项修复，另指出单项目来源和单个待接收成员两个限制。沿用下节 #153 基线、TEST-24 与 TEST-17 的隔离环境及入口。返修 crates 树 97fcd2831cb6156a78637cf47f143e487985f551。相对主线累计生产 +549/−10，测试 +491，合计新增 1,040 行。相对原估算生产多 119 行、测试多 71 行，已核定按必要场景补测。

[移动接收](../../../crates/macaron-runtime/src/sync/execution/movement.rs) 按逻辑 ID 从同一授权设备目录定位唯一来源，[写前复核](../../../crates/macaron-runtime/src/sync/execution/revalidation.rs) 重新读取归属和版本。多个会话分别保留各自的交接许可和回执，不增加通用批量入口。未改变单项目和选主规则。

[专项样本](../../../crates/macaron/tests/sync/initial/movement.rs) 先在 crates 执行 `cargo test -p macaron --test projects -- --ignored moved_append_two moved_append_partial moved_append_unrelated`，3 例均失败、178 过滤，退出 101。初次修改缺分号，格式检查和编译失败，零测试。修正后按下节 moved_append 过滤条件运行两次，均为 13 通过、0 失败、168 过滤，退出 0。最终一次增加逐条回执与旧许可拒绝断言，耗时 41.29 秒。

| 场景                           | 预期                                      | 实测与独立读回                                                                                                                                                                                                        |
| ------------------------------ | ----------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| moved_append_unrelated_project | 对端额外发布无关项目仍能接收 T            | RPC 读回无关会话在独立项目。T 交接到新项目，核对逻辑 ID、两轮摘要、目标、重复同步及续聊后 READBACK 模型请求，新增按序各一次。                                                                                         |
| moved_append_two               | 同批移动 T、U，对端分别续写，两项独立交接 | 两份新建记录、两个不同的后继。按目标反查 ready 的原 ID、新项目、两轮摘要和 handed 文件。两次 RPC 读回均为新归属零轮，模型请求末三项依次为 SCOPE_TEST、各自新增、PROBE，各自新增只出现一次。续聊前后重试均复用两目标。 |
| moved_append_partial           | 容量只够 T，重试仅补 U                    | 在测试配置中将 reserve 设为 998000，U 使用长消息。确认退出 1，T 已完成且项目可读，U 未获目标。恢复预算后旧许可拒绝，新预览保留 T，确认仅补 U，前次回执逐字节未变。随后执行与双成员相同的读回。                        |
| 两项交接结果未知               | 缺少完成证据不再次注入                    | 上述两个多成员样本分别移走其中一项的 ready 和 handed，重新预览退出 1 且没有确认，重交原许可也退出 1，全部剩余交接文件未变。仅操作合成 Macaron 回执。                                                                  |

关联回归沿用固定二进制与三个过滤条件，CLI 前后 SHA-256 均为 e5f6a425a5698c332ce4ad1c2a31c0e0c3a3dfce75e319828d0e81c808433ae5，41 通过、0 失败、140 过滤，140.29 秒，退出 0。根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust、pnpm check:repo 均退出 0。默认回归 302 通过、0 失败、195 忽略，8 个目标零执行，另有 precommit 专项 1 通过。未开展正式验收。

### 整合 #153 后的移动与续聊复验

自审退回 207946a8648e700feb7dab372f485054acbb102b。合入 main 122e4e90ecfb910a384a86881b1fbe0f20f36fb5 后，沿用下节 TEST-24、TEST-17 的 macOS 隔离环境、入口及官方宿主。被测 crates 树 9a6bb0b69f333ad17e876b6e94405cdb416fb836。相对 #153 生产 +483/−9，测试 +363，合计新增 846 行。生产超过原估算 53 行，在已核定调整内。#153 修改查询入口，复核两个分册后重计 268 项中已有实测 227 项，待补证 37 项。

[定向样本](../../../crates/macaron/tests/sync/initial/movement.rs) 在 crates 运行 `cargo test -p macaron --test projects moved_append -- --ignored`。先扩充断言，7 例中 2 通过、5 失败，退出 101。两个 P1 样本均未获得目标项目，三个正例在 PROBE 后再次同步退出 1。修复后 7 通过，再补风险样本后 10 通过、0 失败、168 过滤，退出 0。

| 自审问题        | 修复与预期                                                                                                                  | 实测和独立读回                                                                                                                                                                                                                                                                         |
| --------------- | --------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| P1 历史退役目标 | [按旧项目复核退役目标](../../../crates/macaron-runtime/src/restore/succession.rs)，保留唯一活动目标                         | moved_append_retired 先接收 PRIOR 并发布，再移动活动目标。RPC 读回退役线程仍属旧项目，交接含三轮。moved_append_changed_retired 在确认前续写退役线程，旧确认和新预览均拒绝，交接文件未变。                                                                                              |
| P1 同批移动     | [仅对需要接收的成员判定歧义](../../../crates/macaron-runtime/src/sync/execution/movement.rs)                                | moved_append_sibling 同时移动 T、U，对端只追加 T。新项目中 U 的原 ID 与轮次不变，仅新增 T 的一份交接。                                                                                                                                                                                 |
| P2 先续聊再同步 | [复核已交接线程的严格新增轮次](../../../crates/macaron-runtime/src/sync/execution/increment.rs)，原生零轮保护仍用于首次写入 | moved_append_original_continue_first 和 moved_append_received_continue_first 在首次重试前先发 PROBE。再次同步读回原逻辑 T 和同一后继 ID，原生一轮，归属新项目。再发 READBACK，模型请求按序包含 SCOPE_TEST、REMOTE_ONE、PROBE、READBACK，各一次。退役样本另含一次 PRIOR，位于首轮之后。 |

关联回归沿用下节固定二进制方法及三个过滤条件。CLI 前后 SHA-256 均为 e2ebbb8e1aa1985325993621bc4e6c77477588d6661f47a6703698829574e1be，38 通过、0 失败、140 过滤，160.14 秒，退出 0。根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust、pnpm check:repo 均退出 0。默认回归 302 通过、0 失败、192 忽略，8 个目标零执行，另有 precommit 搜索跨页专项 1 通过。

续聊后再次同步只核验本次交接。独立比对共享存储文件、共同记录、交接回执和项目映射均未改变，published 与 baselineAdvanced 均为 false。未将本地续聊发布回对端，后续跨端往返不计入本项。未修改发布入口、首次选主或正式验收结论。

### 2026-12-31 移动后接收严格续写

[TEST-24](../READINESS-PROJECT.md#test-24)、[TEST-17](../READINESS-SYNC.md#test-17) 开发验证。基线 e3d75f5467a0527c10c8e8493f4cafe63f2a1130，含本轮差异的 crates 树 2be53fca3ade770a97251b6b289c9f09f9cf4ef8。macOS 26.5.1 arm64、Rust 1.99.1、pnpm 12.15.0，LA03_CODEX 指向官方 0.180.0 原生程序。每例使用两个独立临时 HOME、CODEX_HOME、项目根和共享的合成 Local 存储，官方 App Server stdio 与本机环回模型夹具。

[专项用例](../../../crates/macaron/tests/sync/initial/movement.rs) 先同步 T、U。移动端经 thread/metadata/update 将 T 移入已绑定的子目录项目，对端仅追加 REMOTE_ONE 并发布。移动端以 `sync --project <旧项目> --project <新项目> --from <续写设备>` 预览，确认 restore 后重启 CLI 重试。[移动判断](../../../crates/macaron-runtime/src/sync/execution/movement.rs) 复用严格增量，按会话绑定目标，沿用 [ProjectWrite](../../../crates/macaron-runtime/src/restore/native.rs) 与零轮保护。

| 样本                                          | 预期                                     | 实测与独立读回                                                                                                                                                                                                    |
| --------------------------------------------- | ---------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| moved_append_original、moved_append_received  | 交换移动端和续写端，新增仅一次           | 新建回执恰好一份，association 保留 T 并指向新项目，turnHashes 两项，ready 匹配目标，handed 已落盘。重试复用该 ID，全部交接文件及根映射逐字节不变。接收端移动样本还在确认前将 T 移回旧项目，旧确认被拒，未写交接。 |
| moved_append_published                        | 已发布的移动可续写                       | 先由双项目 Sync 提交 T 移动，重新授权后核验同批两侧及移动前原文，按相同断言交接、重试。                                                                                                                           |
| 三个正例的宿主与模型请求                      | T 归新项目，U 留在旧项目，前缀和增量有序 | 重启官方 RPC 读回 T 的原目标和后继均归新项目，后继为零原生轮，U 归属及轮次未变。后继 resume 后发 PROBE，模型请求用户消息末三条依次为 SCOPE_TEST、REMOTE_ONE、PROBE，REMOTE_ONE 只出现一次。                       |
| moved_append_diverged、moved_append_rewritten | 双方独立追加或旧轮被替换均须停下         | 本机分别追加不同消息，或先用 thread/revert 撤回原轮再写入不同消息。thread/read 分别读回两轮、一轮。同步退出 1，无确认，交接文件不变。                                                                             |

开发过程保留失败。基线及初版各 3 例，1 通过、2 未获得确认。单项目旧目录未填充 owners，改用现有目录预览后 3 通过。临时诊断语句首次编译失败，零测试，修正后定位并移除。增加旧轮替换时 4 例中 3 通过，thread/rollback 返回 -32600，按轮次 ID 改用 thread/revert 后单例通过。加入已发布移动后 5 通过。

复跑与结果。进入 crates 执行 cargo test -p macaron --test projects -- --ignored initial::movement:: scope::movement:: initial::sync_increment。首次 33 例中 25 通过、8 失败，退出 101。同期本线运行工作区构建，失败发生在启动 CLI，系统报 Malformed Mach-o file（OS 88）。将同一 Debug CLI 和 projects 测试程序复制到独立临时目录，ENT_BIN 指向该 CLI，测试程序沿用上述 --ignored 和三个过滤条件，不改并发与断言。退出 0，33 通过、0 失败、140 过滤，133.49 秒。CLI 前后 SHA-256 均为 1e2620446694c52a4cbc1a6a76d7c493ceebeb136d760ba84c7722738eb5948d。构建竞争是推断，未独立复现原因。

根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 和 pnpm check:repo 均退出 0。默认回归 302 通过、0 失败、187 忽略，8 个目标零执行，另有 precommit 搜索跨页专项 1 通过。相对基线生产 +380/−3、测试 +249，累计新增 629 行，原估算 430+420。两个方向均可在移动端通过官方 RPC 核实新归属，无需改动批次发布或首次选主逻辑。

仅验证单一授权来源、完整文本、可证明的唯一活动目标和单根映射。原生历史未改写，旧轮与增量通过交接上下文进入续聊。本次接收不发布、不推进共同基线。未验证真实双机、外部模型及正式验收。

### 先前移动核对证据

CLI sync 两次指定 --project，经 [execute_selected](../../../crates/macaron-runtime/src/sync/execution.rs) 在无来源时调用 sync_move，有单一来源时调用 [verify_move → run_projects → moved_target](../../../crates/macaron-runtime/src/restore/project/movement.rs)。后者要求原回执 turnHashes 与新归属历史一致，检查目标映射和原生线程复用，不合并新增轮次。结果 baselineAdvanced=false，单项目严格续写分支不在这条路径中。

[scope::movement::verify_linked_native_move](../../../crates/macaron/tests/project/movement.rs) 验证移动后原逻辑 ID 与目标 ID 保持，重复复核不推进基线，目标原生轮次为零。未给另一端注入严格续写，不能判定新增轮次在新归属下只出现一次。

[实现版本与验证条件](ENGINEERING-VERIFICATION.md#local-entry-1231)。

<a id="evidence-prj-03-03"></a>

## PRJ-03-03 拦截单侧移动

见[本机单选、失联与归属保留](#move-local)。

<a id="evidence-prj-03-04"></a>

## PRJ-03-04 归属分歧

[需求断言](../../10-requirements/REQ-PROJECT.md#prj-03-04) · [分册状态](../READINESS-PROJECT.md#prj-03-04) · [CLI 操作](../../20-interfaces/INTERFACE.md#local-双项目移动)

### TEST-24 验证条件

2027-01-02，基线 `7af28d449612ebecb2d45f6f7142243a6b0ded52`，返修后被测 `crates/` Git 树 `dac652e11617bd0fdb1cbf5002c06d15f0cd5644`。macOS 26.5.1 arm64，Node 24.19.0、pnpm 12.15.0、Rust 1.99.1。每例两个独立临时 HOME、CODEX_HOME，共用合成 Local 仓库，回环模型和官方 Codex 0.180.0 stdio App Server。原生移动由测试通过 thread/metadata/update 模拟用户操作。产品只读核对原生端。

设置 LA03_CODEX 指向该版本，在 crates/ 运行 `cargo test --locked -p macaron --test projects -- --ignored --test-threads=1 initial::ownership:: initial::movement::moved_append_original initial::movement::moved_append_received verify_linked_native_move reject_backup_as_move latest_formal_result_survives_restart`。退出 0，11 通过、0 失败、0 忽略、205 被过滤。含[两种归属选择与决定失效](../../../crates/macaron/tests/sync/initial/ownership.rs)四例、[移动和续写的双向交接及先续聊](../../../crates/macaron/tests/sync/initial/movement.rs)四例、[已移动目标复核及跨入口回执拒绝](../../../crates/macaron/tests/project/movement.rs)两例及[离线摘要](../../../crates/macaron/tests/projects/recent.rs)一例。

根目录 `pnpm check:repo`、`pnpm run check:rust`、`pnpm run build:rust`、`RUST_TEST_THREADS=1 pnpm run test:rust` 均退出 0。Cargo 主测试 353 通过、0 失败、230 忽略，另有 publication::reopen 子进程 1 通过，提交前专项 access::search_crosses_100_once_per_page_and_rechecks_grant 1 通过。macaron 主程序、macaron_web_server 库单测和六个库的 Doc-tests 均为零测试。专项另计。无 TypeScript 改动。Linux 复跑预期与 macOS 一致。

### TEST-24 验证结果

两端经 setup、项目绑定、授权和初始化建立共同历史。原机在 A 创建 T 并同步，接收端恢复为另一原生 ID，确认原文同步。原机将 T 从 A 移到 B 并双选发布。接收端将目标从 A 移到 C。两端原生工作目录不变。

| 断言 | CLI 实测与独立读回 | 开发验证 |
| --- | --- | --- |
| 仅决定归属 | 双选接收端 A、C 并指定原机。--dry-run 仅一条 projectOwnership 动作。执行仅一个同名确认，指向逻辑 ID 和对端项目，不请求历史选主。 | 通过 |
| 暂缓与过期 | defer、original、伪造确认 ID 均退出 1。撤权、重授以及重新初始化后分别提交旧决定均退出 1。逐文件比较 Local 仓库字节未变。 | 通过 |
| 选择本机 | 新确认 local 后发布 A、C，原机按指引手动移到对应 C 后双选同步。同批另一个交接成员仍只有一个归属。 | 通过 |
| 选择对端与并发异动 | peer 先返回 nativeMoveRequired。将目标移入第三处 D，旧 local 决定拒写，重开仍属 D。移入经 init 对应 B 的本机项目后旧决定仍拒写，仓库未变。改选 A 和新绑定重新确认 peer 后发布。 | 通过 |
| 唯一归属和原文 | 两种选择均重启两端 App Server，按各自原 ID 读回所选项目、原工作目录和未变的原生轮次。另开 Local 存储，按两台设备的当前引用展开全部项目最新清单，逻辑 T 恰好出现一次且归属等于移动目标，物理目标 ID 未另列。重新打开旧版与最新版原文回执，非空事件逐项相等，轮次及来源相同，移动清单无删除记录。 | 通过 |
| 同步摘要 | 首轮自审发现 c0c2ddd 发布后跳过同步摘要。返修后两例均先用未绑定项目产生失败摘要。独立执行 status --offline，暂缓及无效决定后 lastResult 和 lastSyncAt 未变。两种成功发布后 lastResult 为 sync 成功，lastSyncAt 均晚于发布前。 | 通过 |

<a id="ownership-stale"></a>

[PR #167 补证](https://github.com/thundax-lyp/macaron/pull/167#discussion_r5121711212)针对 15da69b 缺少真实候选和目标历史异动对照的问题。新增 ownership_choice_stale_local 和 ownership_choice_stale_peer，先按上文取得可发布的 local 或已完成对应移动的 peer 确认，核对选项实际存在。两例均按以下顺序独立取证。

1. 原机在 B 新增其他会话，按 original 备份 B。重开确认原机设备引用和候选成员表已变，T 原文不变，接收端引用、成员与原文不变。使用异动前的确认，CLI 退出 1。新预检仍可选择同一归属，确认 ID 已变。
2. 取得新确认后，在接收端原目标上通过 thread/resume 和 turn/start 续写。重开核实原生轮次增加，存储两端尚未变化。提交续写前的确认，CLI 退出 1。
3. 四次拒写均以各次异动完成后、提交旧确认前的状态为对照。逐次重新打开双方设备引用及最新成员表，逻辑 T 只在原机 B 和接收端已保存的 A 各出现一次，无额外物理 ID。重新打开两侧原文回执，非空事件、引用和成员表与对照逐项相同。Local 仓库文件字节不变，重启原生服务读回原目标，项目和轮次不变。

初测发现单项目旧目录没有预建归属索引，已改用设备分支重读。撤权后须重新初始化，专项已核实重新授权不能恢复旧确认。上述结果来自修正后复跑。

### 限制与未覆盖范围

仅开发验证。原机须先发布可核对的移动，接收端须有可唯一复核的交接目标。用户在另一端完成必要移动，两台设备各自条件发布，不保证跨设备同时生效。多项同时分歧、退役目标链、历史无法核实或关联不唯一时暂停。未验证 Windows、Linux、实体双机、真实模型、Default 分歧或多媒体组合。正式验收未判定。

<a id="evidence-prj-03-05"></a>

## PRJ-03-05 移动中断

适用范围为 macOS Local CLI。未注入整机掉电、文件系统损坏或远端故障，未正式验收。

<a id="move-interrupt"></a>

#### 2026-12-31 提交边界

复用[双侧移动](#move-local)的构建、隔离环境及命令。interrupt_move_before_device_cas 计入上述 10 项。[故障传输与独立读回](../../../crates/macaron/tests/project/scope.rs)仅操作测试 Local 库和 Macaron 日志。测试先令 A 仅有 T、B 仅有 U，保存两表后经宿主移动 T，工作目录不变。

| 操作                 | 注入位置和结果                                                                                                               | 独立读回与重试                                                                                     |
| -------------------- | ---------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| 确认双侧 Backup      | 暂存目录已经写入，在设备引用条件更新前对最后一次 thread/list 注入 BrokenPipe。调用无成功结果，发布日志末条为 MoveIntent（8） | 重新打开设备引用，代次和完整目录与中断前相同。旧清单仅 A 有 T、仅 B 有 U                           |
| 重交旧确认           | 同一前代可核实，末两条为 8、3，旧确认退出 1，返回新问题                                                                      | 原代次未变。重新确认退出 0，日志末两条为 8、4，设备只推进一代，新两表中 T、U 均仅在 B              |
| 移除本次末条发布回执 | 保留已切换设备引用，原确认重放两次均读回 verified，批次 ID 和版本相同                                                        | 日志恢复到原字节，测试库存储无新增写入。再次 Backup 无变化。重启宿主按同一 T 读回原目录及原有 1 轮 |

<a id="move-regression"></a>

#### 2026-12-31 工程检查与专项对照

在仓库根执行 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust` 和 `RUST_TEST_THREADS=1 pnpm test:rust` 均退出 0。Rust 默认回归 285 通过、0 失败、136 忽略，另有 1 项提交前检索专项通过。CLI main 和 Web Server lib 两个单测目标及四个 crate 的文档测试均为零项。移动专项另计，不将默认忽略算作通过。代码增加 491 行、删除 36 行，测试增加 232 行。

##### 首次同步既有失败

- `pnpm test:extended initial::initial_masked_and_revoked initial::initial_unknown_before_receive publication::reopen` 在独立 Release 构建退出 1，1 通过、2 失败。[首次同步](../../../crates/macaron/tests/sync/initial.rs)第 1229、1364 行的配置目录不变断言失败。在克隆内用 `git archive a8e68feb7de107b31fd8f88bf2d0f036990dbf03 crates` 导出只读基线源码并独立构建，运行 `cargo test --release --locked -p macaron-cli --test projects -- --ignored initial::initial_masked_and_revoked initial::initial_unknown_before_receive`，退出 101，2 项在相同行失败。
- 单独导出 fc22d97 的测试源码，仅在原断言前增加仓库字节一致、配置文件删除数、变更数和 observation 前缀分类输出。保留原断言，分别以 ENT_BIN 指向本轮和基线 Release CLI。两轮各执行 2 项，均 2 失败。四次各为 `store_same=true removed=0 changes=1 observation_only=true`。两个用例都走单项目同步，选中来源后写入[观察缓存](../../../crates/macaron-runtime/src/config/recent.rs)，未观察到其他文件变化。未调整既有测试或缓存行为，这两项仍失败。
- `RUST_TEST_THREADS=1` 使嵌套测试进程输出拆分父用例的通过行。bind_local 和 publication::reopen 进程退出 0，脚本无法确认。取消扩展运行的该环境覆盖，指定独立 CARGO_TARGET_DIR 复跑 `pnpm test:extended bind_local` 并在同一命令列出 scope::movement:: 下全部 10 个全名，退出 0，11 项通过。publication::reopen 在上列三项复跑中通过。该轮 Release CLI SHA-256 为 518fefeafb76dafaa69c8fd8818fdb6f88e9327794bcbf4a6ed5274950fefe5b。

##### 扩展清单汇总

`RUST_TEST_THREADS=1 pnpm test:extended --backend local` 退出 1，123 项中 116 通过、4 失败、2 受阻、1 项 Linux 专用挂载在 Mac 不适用。移动 10 项均通过。该轮 Release CLI SHA-256 为 c17ba4f617fad2783984257c79bec7e39bba68b1f9c8da0d992e7a2c8c170799，编译后只移除日志匹配分支的多余单元表达式，另以提交版独立构建复跑上述用例。新增用例的 Linux 预期与 Mac 一致，均应保持同一逻辑 ID、唯一归属和原工作目录。

Local 清单另含 storage::s3::tests::isolated_cas 与 storage::s3::tests::wire_faults，未设 MACARON_RUSTFS 时在 tests/s3_service.rs 第 36 行各失败一次。按[隔离服务证据](CFG-01-VERIFICATION.md#s3-隔离服务-2026-12-27)核对官方 RustFS 1.0.7 macOS aarch64 可执行文件 SHA-256 为 05646b53bc37cc8d0c418158859cfd42a12cfbc2f2bf0588edc1612c506094ef。设置该变量并运行 `pnpm test:extended storage::s3::tests::isolated_cas storage::s3::tests::wire_faults`，动态回环端口与合成访问键，2 项通过。此结果不作为移动跨后端证据。

按全名合并补跑后 120 项通过、2 项首次同步既有失败、1 项不适用。无全量通过结论，未执行 Git 或 S3 完整专项、其他平台及正式验收。

<a id="move-recheck"></a>

#### 2026-12-31 同批会话与 Default 映射

TEST-24，PRJ-03-01、PRJ-03-05。沿用[](#move-local)隔离环境和合成样本。被测提交 be3e5b7a44493ca4c5e11342bb89b32efb1925d5，Release CLI SHA-256 为 09bf5732f95047375a4ad801af0eba9de4588156b1349dc97344df121926f878。相对 a8e68fe，生产 +560/−41、测试 +287，合计新增 847 行，超原估算 27 行。增量用于双项目授权、目标及映射复核和提交保护，已获准。

3b6d3ca 自审后在开发阶段增加[两条用例的断言](../../../crates/macaron/tests/project/movement.rs)，修复前 2 项失败，修复后 2 项通过。

- P1，verify_linked_native_move。在 A 中另留已恢复的 U。预期 T 移动后 U 不需要再次恢复。原计划会冻结或列出额外动作。修复后按原回执、历史、目标与映射复核 U，连续两次 Sync 都只接纳已核实的 T 和未变的 U。独立读回原生目标，未新增线程或推进同步基线。
- P2，verify_linked_default_move。原先首次接纳可跳过 Default 映射确认。现在取消后仍需确认，成功后重开省略映射仍能核实，未沿用旧项目目录授权。原生端未移动、映射错误及撤权仍拒绝。未使用原生写入改变工作目录。
- 重跑[提交边界](#move-interrupt)，中断重开仍归 A，重试后读回两份成员表，仅 B 有同一 ID。

`pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 均退出 0。Rust 285 通过、137 忽略、0 失败，6 个零测试目标同第二轮，另有提交前专项 1 项通过。

`pnpm test:extended` 按全名选择 scope::movement 全部 11 项、scope::default_project 6 项、scope::selection 5 项、project_plan::project_plan、batch_recovery::project_plan_replay 及 initial 下 initial_missing_and_restore、initial_pairs、initial_union，27 项全部通过，含上述两项。另跑 `pnpm test:extended initial::initial_masked_and_revoked initial::initial_unknown_before_receive`，退出 1，2 项仍在 1229、1364 行失败。沿用[诊断](#move-regression)以本轮 CLI 独立读回，两次均为存储未变、仅一个 observation 缓存变化。未修改既有断言。该样本未重跑完整 Local 清单，平台、后端及验收缺口同第二轮。

<a id="move-receipt"></a>

#### 2026-12-31 回执隔离与两表计数

TEST-24，PRJ-03-01、PRJ-03-05。首次独审退回 ee6bb4b75d009e95e120a0d085e63379781f5187，P2 普通 Backup 已发布回执可能被当成移动 Sync 成功。沿用[](#move-local)环境与隔离方式。返修构建 d99115b978d73336f7d85ac812aa0887115f4831，Release CLI SHA-256 为 71274e5e3d1f179cb31d0fc9e7096381aa329bf4f218444ddb4532fc4446effd。相对共同祖先 a8e68fe 生产 +568/−42，测试 +372，合计新增 940 行。经批准按必要量增加，累计超原估算 120 行，第四轮增量用于隔离操作类型及补充独立读回断言。

| [开发样本](../../../crates/macaron/tests/project/movement.rs)      | 预期与实测                                                                                                                                                                                                        | 独立读回                                                                                                                                                                                                 |
| ------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| PRJ-03-01 reject_backup_as_move                                    | 无协调来源。A、B 各新增一条，固定选择两项目按 original 完成普通 Backup。以同一确认 ID 与 original 答复执行双项目 Sync。修复前退出 0，违背预期。修复后核对批次内的 move_sync 标志，退出 1，未报告已发布或 verified | 原 Backup 重放返回相同批次 ID，拒绝与重放前后测试存储逐字节相同                                                                                                                                          |
| PRJ-03-01 verify_linked_native_move、verify_linked_default_move    | 两份清单展开后 T 总数为 1，归 B 或 Default。两表无跳过、无删除记录，成员均含非空内容和回执，T 有业务摘要。Local 当前只支持有效内容修订                                                                            | 首次恢复后普通场景有 2 个不同目标，Default 有 1 个。移动复核、重复 Sync 及撤权拒绝后，全部 restore- 文件含 .created 与原记录逐字节一致，未新增创建记录。通过 thread/read 独立核实原 ID、归属、目录或轮次 |
| PRJ-03-05 interrupt_move_before_device_cas、sync_pair_default_move | 重跑[中断恢复](#move-interrupt)，提交前保留原视图。真实移动 Sync 提交后截去末条本机发布日志回执，连续两次重放均 verified                                                                                          | 日志恢复至原字节，批次、版本和逐条结果与原提交一致，存储无变化。两表中 T 仅一条且在新项目，设备引用仅推进一次                                                                                            |

在 crates 下运行 `cargo test --locked -p macaron-cli --test projects -- --ignored scope::movement::reject_backup_as_move`，修复前 1 失败。改用同命令筛选 `scope::movement::`，首次 9 通过、3 失败，其中一处误把 Restore 结果当成成员清单，另两处用 thread/list 数零轮交接目标均得 0。改正清单输入，尝试 useStateDbOnly 后 10 通过、2 失败，仍漏列零轮目标。改用 Macaron 创建记录与原生 ID 分别读回，最终 12 通过、0 失败、111 过滤。未访问原生内部存储。

`pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 在调整目标计数前后各一轮，全部退出 0。每轮 Cargo 285 通过、0 失败、138 忽略，零测试目标 6 个同第二轮，另有提交前专项 1 通过。

- `pnpm test:extended` 按全名执行[](#move-recheck)的 27 项与 reject_backup_as_move，28 项通过。增跑 scope::batch_retry 全部 6 项、batch_recovery::default_batch_replay、candidates::partial_batch 和 initial::initial_lost_receipt，9 项通过。两组合计 37 通过、0 失败。
- 另跑 `pnpm test:extended initial::initial_masked_and_revoked initial::initial_unknown_before_receive`，退出 1，2 项仍在 initial.rs 第 1229、1364 行失败。沿用[基线对照与诊断](#move-regression)，本轮 CLI 诊断退出 101，2 项均为存储字节相同、仅 1 个 observation 缓存变化。未修改断言，不作全量通过结论。

未整合另行推进的 main，未复跑完整 Local 清单、其他平台及完整跨后端专项。

<a id="move-integration"></a>

#### 2026-12-31 整合批次失败处理与移动恢复

TEST-24，PRJ-03-01、PRJ-03-05。将 main 9f641755b2c9695f4efa6a4ddaed46e7295db303 整合至 a62d00fc543d04605a8955f247da59fb7cb5e709。被测提交 ea58ca2f7e12d3278931efe9a4b71c0d134b78d3，Release CLI SHA-256 为 0eb48ef5771eb7ecb458c6c44d63e9a8b7aac8cf85897c79901e4d7c81eeef2c。沿用[](#move-receipt)的 macOS 隔离环境和样本。

[批次发布](../../../crates/macaron-runtime/src/backup/formal/batch.rs)首次失败保留 first_failure，后续明确失败沿用 discard_failed。移动发布结果不明保留 MoveIntent，以锁内前代和已提交引用判定。首次整合时两条日志调用成功返回类型不同，check:rust 报 E0308，扩展构建失败、0 项执行。统一成功返回值后复验如下。

- `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 退出 0。Cargo 291 通过、0 失败、144 忽略，6 个零测试目标同第二轮，另有提交前专项 1 通过。
- `pnpm test:extended` 按第四轮 37 个全名加 scope::quota_preserves_published_batch，退出 1，37 通过、1 失败。移动 12 项全通过。PRJ-03-01 复验原生目标和创建记录不变、双表合计一条有效成员、拒绝跨入口回执。PRJ-03-05 在 CAS 前中断后重开独立读回原引用和两表，重试仅推进一次，丢失回执后重放两次仍为同一批次。容量限制下保留已发布批次。失败为下述 initial_lost_receipt。
- 在 crates 执行 `cargo test --locked -p macaron-cli --test projects -- --ignored initial:: recent:: --test-threads=1`，退出 101，21 通过、3 失败、105 过滤。initial_lost_receipt 注入单项目发布标记冲突后，initial.rs 第 1129 行最新快照断言失败，第四轮此项通过。initial_masked_and_revoked、initial_unknown_before_receive 在 1229、1364 行仍失败。两组统计有交集，不累加。
- 在克隆内隔离目录通过 `git archive 9f641755b2c9695f4efa6a4ddaed46e7295db303 crates` 导出 main 并独立构建。上述 Cargo 命令筛选条件改为 `initial::initial_lost_receipt initial::initial_masked_and_revoked initial::initial_unknown_before_receive`，退出 101，0 通过、3 失败、121 过滤。逐项复现相同行断言，未修改主线用例。仅证明基线亦失败，不判定其根因或宣称专项整体通过。

未重跑完整 Local 清单、其他平台或完整跨后端专项。

<a id="move-cleanup"></a>

#### 2026-12-31 明确失败清理与未知结果保护

TEST-24，PRJ-03-01、PRJ-03-05。整合独审退回 e7746be5b349907ed150c40ec23cfc11f69a538f。沿用[](#move-integration)环境。P1 确认未提交时遗留命名标记可能阻止其他设备加入。返修 eb34a13965e6d30e15e886a292dd1ddfacb9e312，Release CLI SHA-256 为 65230b11fcdd6e86eb3bd50b54d535cc01e9b3b5f0b31bd4365e93ac1e088bde。

在 crates 运行 `cargo test --locked -p macaron-cli --test projects -- --ignored scope::movement::interrupt_move_before_device_cas`。修复前 1 失败、128 过滤，首次候选标记 Missing 断言失败，未执行到加入步骤。编辑中间版本一次编译报 E0425，0 项执行。修正后 1 通过、128 过滤。后续复用既有加入辅助函数，在 Release 专项重新执行。运行 `cargo test --locked -p macaron-core --lib quota_join_after_failed_cas`，1 通过、46 过滤。

| 样本与条件                                                                                                             | 预期与观察                                                                                           | 独立读回                                                                                                                                                     |
| ---------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| [移动最终扫描中断](../../../crates/macaron/tests/project/movement.rs)，两份清单暂存后、CAS 前注入 BrokenPipe           | 设备引用确定未切换。持锁清理只针对本次新建且摘要匹配的标记，MoveIntent 留待前代核对                  | 重开读回原代次和完整目录，T 仍在 A、U 仍在 B。由暂存目录第二批 changed 取得两个候选快照，各自 published-v1 键均 Missing。原批两枚标记逐字节未变              |
| 原设备重新确认，再由独立合成设备加入                                                                                   | 原设备提交一次、丢失回执后两次重放不重写。另一设备重新绑定自己的项目并首次执行单项目原文 Backup 成功 | 原两表合计 T 仅在 B 一次。按各自身份与数据集重开两端设备引用，校验对象摘要。原设备引用与重试后完全一致，新设备代次为 1、快照与首次发布回执一致。原标记仍未变 |
| [Local 条件写故障](../../../crates/macaron-runtime/src/backup/formal.rs)，真实调用 Journal::run_move 与 discard_failed | 注入容量失败得到 Failed，另一次在引用写入后吞掉应答得到 Unknown，日志各自仍为 MoveIntent             | 重开前者见旧引用、旧标记和候选缺失。后者见新引用及已提交标记，允许新分支首次写入并重开。确认不会因未知结果误删已提交标记                                     |

`pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 均通过，Cargo 291 通过、0 失败、144 忽略，6 个零测试目标同第二轮，另有提交前专项 1 通过。`pnpm test:extended` 按第五轮 38 项加 initial::initial_masked_and_revoked、initial::initial_unknown_before_receive 和 initial::initial_join_publication_probe，退出 1，38 通过，3 项首次同步失败位置仍为 1129、1229、1364，基线对照见第五轮。此前未覆盖的新设备加入与移动结果未知路径已实测。

<a id="move-join"></a>

#### 2026-12-31 整合续写交接后复验新设备加入

TEST-24，PRJ-03-01、PRJ-03-05。被测版本 ec17cba0a9cd23d7bc8bbbcce916631b97827769，整合 main 8c220094bf39dfe5684b47fdb752d37fcbe11d28（#140），Release CLI SHA-256 为 a0775939ef81365d8389c3872693272c4695fd92a2ced9a0a6649f21a19251d1。沿用[](#move-cleanup)的 macOS CLI 环境和隔离样本。相对第五轮增量用于明确失败分流、标记读回、独立设备加入及 CAS 应答丢失注入。

- `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 均通过。Cargo 顶层 291 通过、150 忽略、0 失败，6 个零测试目标同第二轮，另有 publication::reopen 子进程 1 通过（前轮按结果行合计含子进程）、提交前专项 1 通过。quota_join_after_failed_cas 重开核实容量失败清理候选、CAS 应答丢失仍保留已发布标记与新引用。
- `pnpm test:extended` 按第六轮相同的 41 个全名执行，41 通过、0 失败。PRJ-03-01 读回同一 ID 在两表合计恰好一次、无删除记录或新增目标，授权及映射拒绝路径不变。PRJ-03-05 再次确认最终扫描明确失败后候选标记均缺失、原标记字节不变、原视图可读。重试后两次回执修复未重复发布，另一独立设备首次原文发布成功，两端引用重开读回一致。
- 前三项首次同步失败本轮均通过。主线更新了 [initial.rs](../../../crates/macaron/tests/sync/initial.rs)，包括标记冲突时断言原引用和外来标记未变。保留[基线结果](#move-integration)，该样本未改动该文件。另在 crates 执行 `cargo test --locked -p macaron-cli --test projects -- --ignored initial::sync_increment recent:: --test-threads=1`，6 项续写交接与 2 项最近结果均通过，127 过滤。

未覆盖进程硬终止后清理失去本次写入凭据的孤立标记，不据此删除未知对象。未复跑完整 Local 清单、其他平台、完整跨后端或正式验收。
