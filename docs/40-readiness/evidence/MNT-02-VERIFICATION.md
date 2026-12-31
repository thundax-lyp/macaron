# MNT-02 同步状态与差异

[需求](../../10-requirements/REQ-MAINTENANCE.md#req-mnt-02) · [分册](../READINESS-MAINTENANCE.md#mnt-02) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-mnt-02-01"></a>

## MNT-02-01 核对同版计数

[需求](../../10-requirements/REQ-MAINTENANCE.md#mnt-02-01) · [TEST-30](../READINESS-MAINTENANCE.md#test-30) · [CLI 分页](../../20-interfaces/INTERFACE.md#离线状态)

2026-12-31，macOS 26.5.1 arm64，Local CLI，基线 `c5138113ce1acb02dd9a37d1a7534f20754fea95`，`git diff c5138113 -- crates` 的 SHA-256 为 `933f4c7b089550b5e864928c50c4d004be9bcdb41bd9c325a5a500140299cd78`。生产新增 104 行，测试新增 120 行。pnpm 12.15.0，LA03_CODEX 指向官方原生 Codex 0.180.0。独立 TMPDIR、临时 CODEX_HOME、合成设备与会话、隔离存储，宿主经 App Server RPC 访问。在 crates/ 执行

```sh
cargo test --locked -p macaron --test projects -- --ignored --exact initial::status_mixed_coordination candidates::same_version_sync initial::sync_increment_fork initial::initial_archive_append initial::initial_union_images initial::offline_status --test-threads=2
```

[独立复算](../../../crates/macaron/tests/sync/initial.rs)每页重启 CLI，核对 observationId、版本、时间、范围和汇总。按 threadId 建表，重复即失败。总数比对键数，每类单独计 true，有未知项则该类汇总应为 null。conflicts 和 pendingDeletion 均无可靠依据，逐项和总计均未知。

| 样本 | 预期与独立读回 |
| --- | --- |
| [重复来源](../../../crates/macaron/tests/sync/candidates.rs) | 两个来源同版，接收重试后仅原逻辑 ID 一条，unverified 为真 |
| [两端变化](../../../crates/macaron/tests/sync/initial/archive.rs) | 首轮仅核实两项汇总均为 1，总数仍为 1。逐项读回见下方返修 |
| [分叉](../../../crates/macaron/tests/sync/initial/incremental.rs) | 两次拒绝均复算到原逻辑 ID 一条，未把目标 ID 另计，未推断冲突数 |
| [缺媒体](../../../crates/macaron/tests/sync/initial/union.rs) | 损坏和移除图片均触发 mediaReview。旧观察仍标 stale，标识、时间、版本、范围、计数和首批明细与故障前一致 |
| [失效](../../../crates/macaron/tests/sync/initial/offline_status.rs) | 两条取一条后损坏记录、恢复后撤权，原游标均退出 1，无 data |
| 混合与换版 | 100 条每页 17 条，两次各读 6 页。初次 80 已协调、20 仅查询，逐 ID 对照宿主样本。另取 1 条后发布原文并刷新，版本和观察标识均变化，旧游标退出 1 提示重新查询且不返回 data。新观察仍为相同 100 个 ID，80 已协调、0 仅查询、20 未核实 |

定向退出 0，6 通过、0 失败、159 过滤，693.05 秒。根目录 pnpm check:rust、pnpm build:rust 退出 0。pnpm test:rust 首轮退出 101，107 通过、1 失败、177 忽略、1 个零测试目标。macaron-app-server/tests/local.rs:304 的 capacity_separates_received_archive_and_repository 在保存配置时未取得 result 对象。当时混合专项并行执行，未确认原因。在 crates 执行 `cargo test --locked -p macaron-app-server --test local`，分别用系统临时目录下独立目录和 /private/tmp 下独立短目录，各 4 通过、0 失败、2 忽略。短目录重跑 pnpm test:rust 退出 0，300 通过、0 失败、180 忽略、8 个零测试目标，提交前搜索专项另 1 通过。未改断言或调低默认并发。未做正式验收、其他平台或全部扩展专项。

### TEST-30 自审返修与复验

静态自审覆盖 c5138113..697feeb3 的 17 个文件，发现双端断言误放在首轮未执行的单端分支，且缺少删除与修改并存的明细证据。仅调整[归档场景](../../../crates/macaron/tests/sync/initial/archive.rs)及验证记录，生产和其他五项定向用例未改。累计生产新增 104 行、测试新增 134 行。相同基线和环境，最终 crates 差异 SHA-256 为 `33b58d920daf648af079b5a5849239d6482a42c32c98cf9d1bce9390b8b17e10`。在 crates/ 执行

```sh
cargo test --locked -p macaron --test projects -- --ignored --exact initial::initial_archive_append initial::initial_archive_new_local_backup --test-threads=2
```

退出 0，2 通过、0 失败、163 过滤。initial_archive_append 在一端追加、另一端归档的确认前，按原逻辑 ID 读回 localChanged 和 remoteChanged 均为 true，总数 1。initial_archive_new_local_backup 先核对单端归档，唯一成员本机变化为 false、远端变化为 true。随后本机经 thread/delete 删除另一会话，远端解档原会话。宿主独立枚举确认删除项已不在本机，观察版本与来源快照一致，两条逻辑 ID 均保留，逐类复算与汇总一致，pendingDeletion 两侧仍为 null。返修后 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0，默认 300 通过、0 失败、180 忽略、8 个零测试目标，提交前专项另 1 通过。

<a id="evidence-mnt-02-02"></a>

## MNT-02-02 查看最近任务

样本限于 macOS Local，进程内服务和 CLI。Linux 待验证，正式验收另行安排。

<a id="mnt-02-02-restart-20261230"></a>

### 2026-12-30 最近失败与上次成功

#### 版本与验证条件

2026-12-30 CST，基线 63208ea34c6341c19b237daf2206b0d4f7469cd3 加本线差异。macOS 26.5.1 arm64，rustc 1.99.1，pnpm 12.15.0，Node 24.24.0，官方原生 Codex 0.180.0 stdio experimentalApi。隔离 HOME、CODEX_HOME、Local 存储、合成项目及会话，回环 Responses 仅生成样本。未进行正式验收，不证明真实模型、其他平台、远端状态或分类。所有 Rust 测试 RUST_TEST_THREADS=1，未改接收时限和断言强度。

最终构建 SHA-256

- 2a0828ea8e358dec27bf42e70550522f5574f35c93b7a6cbbdd44f165ffc5b89  target/debug/macaron
- 575fb91c969038ce481a352079814189179cd2047a18b48db79b6734b59b0b50  target/debug/deps/projects-ad2a7f185b6df90a
- 442b0421f6263e6445099862badcf43968169fe8aee453481059c0e97f1428d9  基线 CLI

#### 执行与复跑

[定向用例](../../../crates/macaron/tests/projects/recent.rs) 将 LA03_CODEX 指向原生程序，在 crates/ 下执行 `cargo test --locked -p macaron-cli --test projects -- recent::latest_formal_result_survives_restart --ignored --exact`。每轮一项。首次 cargo check 因 chrono 无 serde 支持失败，改为存毫秒、读回 RFC3339。17:45:12–17:46:24 通过。增加同操作、隔离错置、确认和同步断言后 17:47:03–17:47:52 失败，无变化备份直接成功。新增合成轮次触发真实待确认，17:48:00–17:48:36 通过，首测至通过 204 秒。最终构建 18:14:06–18:14:30 通过 1，过滤 111。

#### 实测与独立读回

对照正式原文备份回执 threadId 和 snapshotId，使用无效确认使真实成员和无关 UUID 恢复失败。独立读取本机记录，核对操作、失败标志和成员，仅真实成员出现在 pending，其余为 null。重启 CLI 连查两次，去掉 checkedAt 后结果一致且文件字节不变，lastBackupAt 保持，lastRestoreAt 未推进。无关 ID、快照 ID、正文标记、确认值和 HOME 均未泄露。无关项目备份失败，等待确认不覆盖。分别替换隔离 setup.json 的 device 或 dataset，查无原结果，故意错放文件查询失败，还原后读回原结果。同步失败后仍保留备份时间。真实宿主启动数、超时数及首帧未观测。

#### 回归与失败复查

根目录 pnpm check:rust、pnpm build:rust 两轮通过，分别为 17:48:43–17:50:04、17:50:04–17:50:11 和 18:00:29–18:01:25、18:01:26–18:01:30。RUST_TEST_THREADS=1 pnpm test:rust 首轮 17:50:11–17:57:31 57 通过 1 失败 6 忽略 1 零目标，doctor 旧断言仍要求 status 不可用。按首次安装契约改查 configured=false 和无写入，17:57:50–18:00:29 执行 cargo test --locked -p macaron-cli --test doctor -- first_install_and_invalid_arguments --exact 通过。第二轮 18:01:30–18:08:40 74 通过 1 失败 116 忽略 1 零目标，publication::synthetic_local 在 publication.rs:171 取不到确认。18:08:52–18:09:39、18:09:51–18:10:15 执行 cargo test --locked -p macaron-cli --test projects -- publication::synthetic_local --exact 各失败 1，首次 prompt。直接 Node 合成宿主对照首帧 50/44 ms，不能代表 CLI 启动。git archive 导出本克隆基线，在隔离 crates/ 执行 cargo build --locked -p macaron-cli --bin macaron。相同 projects 二进制、独立 TMPDIR、ENT_BIN 选择 CLI 执行 publication::synthetic_local --exact，18:13:00–18:13:24 基线同点失败，18:13:24–18:14:01 候选含 reopen 子进程通过。未判断为超时，原因未定。

最终在独立 TMPDIR 设置 MACARON_ARCHIVE_TIMING=1，18:14:30–18:16:13 pnpm test:rust 通过 277（含 reopen 子进程），0 失败 126 忽略，CLI main、Web 库和四个 doc 目标零测试。另 precommit 通过 1。回归首轮至通过 26 分 02 秒，含失败等待。首次定向至回归通过 31 分 01 秒。archive 49 份 timing，按 PID start 到 frame 配对 87/87，超时 0/87。前两次不同样本宿主首帧 0.692、0.050 ms，从所在样本最近 CLI 起 1687.374、8.196 ms。无同版并发基线，不推断提速。

pnpm check:repo 首次失败，既有 packages/macaron-app 仅含忽略的 dist 和 node_modules。暂移至本线隔离位置后通过 5459 个本地链接和格式检查，已原样放回。

<a id="mnt-02-02-repair-20261230"></a>

### 2026-12-30 正式回执与摘要写入故障

#### 版本与验证条件

TEST-30，macOS 26.5.1 arm64 Local CLI 开发验证。以 6a7fd46cc45587c15ebf8d356f1862676b7a3ff6 为起点，`git diff 6a7fd46 -- crates` 的 SHA-256 为 806deef92ffa7642756a7dc679f7781ad19fff1cf37cb06bde9680b6c5eee8c2。Node 24.19.0、pnpm 12.15.0、Rust 1.99.1，LA03_CODEX 指向官方 0.180.0，stdio experimentalApi。独立 TMPDIR、临时 CODEX_HOME、合成项目与设备、隔离 Local 存储、回环模型。Rust 测试串行，按 CLI 新进程核对重启，未重启操作系统。未做正式验收、其他平台、Git、S3 或全量专项。

#### 执行与复跑

在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- recent::latest_formal_result_survives_restart --ignored --exact`。首次失败 1，摘要路径被目录占用时正式备份及告警断言已通过，随后 snapshot list 退出 1，改用独立读取 Local 发布标记对照快照。加入 bind_local 和 restart::restart 同跑，2 通过、1 失败，另 reopen 子进程通过 1。恢复与阅读授权同时确认时，原逻辑跳过正式成功摘要，读回仍为失败。区分单独授权后 restart::restart 定向复跑 1 通过。补入原子替换故障与临时文件清理后执行以下最终验证。

22:18:16–22:19:56 CST，根目录 pnpm check:repo、pnpm check:rust、pnpm build:rust、RUST_TEST_THREADS=1 pnpm test:rust 均通过。默认回归 278 通过（含 reopen 子进程），失败 0，忽略 126，CLI main、Web 库与四个 doc 目标零测试。precommit 的 access::search_crosses_100_once_per_page_and_rechecks_grant 另通过 1。Debug CLI SHA-256 为 52f00f30e01e47f91fcbe1e5a3149b3aa6ea060f03733c86b296a026e40e88fe。main 后续 #126 仅更新派单模板，未影响代码或验证。

22:20:02–22:21:17 CST，`pnpm test:extended bind_local recent::latest_formal_result_survives_restart restart::restart`。首轮继承 RUST_TEST_THREADS=1，2 通过，bind_local 受阻 1（exit=0，未确认目标通过）。Debug 串行输出中 reopen 子进程将父项名称与 ok 分隔，专项入口要求完整单行。去掉该环境变量，仍由入口逐项串行执行相同命令，3 通过，0 失败，0 受阻，依次 4912、1083、11172 ms。Release CLI SHA-256 为 6bbf6eac205e0d10658cad5af1268b84ffeb2cae91e1f556f1b6e2ecce3dfc8f。未统计宿主首帧或超时率。

#### 预期、实测及独立读回

- [最近结果](../../../crates/macaron/tests/projects/recent.rs)以无变化 Sync 和原文 Backup 成功回执对照两次离线状态。无关项目失败后再次连读，两类操作对应成功时间保持。逐项替换 device、dataset 不见原摘要，错置文件拒读，复原后结果一致。真实与无关 UUID 的恢复失败分别读到单成员和 null。文件与输出未见合成正文、路径、快照和无关标识。
- [恢复](../../../crates/macaron/tests/restore/restart.rs)在第二台合成设备加入副本后同时确认恢复和授权。成功及无效确认失败均重启 CLI 连读两次，与各自回执一致，失败保留 lastRestoreAt。
- [部分发布](../../../crates/macaron/tests/projects/publication.rs)核对两条会话一条失败、全部失败。两次离线查询均只列回执失败成员，正式宿主对应 1、2 个 UUID，合成 stdio 的非 UUID 不进入摘要。
- 摘要文件位置被目录占用时，正式备份仍退出 0，保留发布状态、成员及 summaryWarning。独立核对 Local 发布标记与回执 snapshotId 相同，移回旧摘要后原状态未变。[Core 故障注入](../../../crates/macaron-runtime/src/config/recent.rs)在加载后占用目标令 rename 失败，验证告警之外的失败回执逐字段不变，临时文件已清理。未单测文本告警、断电或磁盘耗尽。

<a id="mnt-02-02-project-20261230"></a>

### 2026-12-30 项目恢复失败成员

#### 版本与验证条件

实现 901d5e1b3873992e9aa8cb964f924189952c9b78。正式入口为 backup、restore、sync，重启后执行 status --offline --json。TEST-30，补第二轮未核对的项目恢复回执。起点 a09ae8566ae4f3c9a779d1e0dae8cef6efb04aa3，`git diff a09ae85 -- crates` SHA-256 为 8025dba95ebe270a86ee9b20806b62fcc73d1bf4780d30d6840884dda7b2cc3d。相对接管点 6a7fd46 合计生产 +86/-20、测试 +210/-2。沿用第二轮 macOS Local、隔离目录、工具版本和官方 RPC 条件，每个用例新建合成来源、目标和测试存储。

#### 执行与复跑

在 crates/ 执行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- recent::project_restore_pending --ignored --exact`。原实现加新断言失败 1（6.24 秒），单项目正式回执已确认一个成员暂停，一个准备成功，离线 pending 无数组。修复后通过 1（6.31 秒），两轮各过滤 112 项。

#### 预期与独立读回

[项目恢复专项](../../../crates/macaron/tests/projects/recent.rs)按官方 thread/start 回执预先登记两个项目共三条源会话。先在目标设备成功恢复两项目，记录 lastRestoreAt。按来源 ID 找到合成 Macaron 交接标记，依次破坏两个项目各一个标记，不修改宿主数据。单项目确认恢复后，正式回执一条 prepared=true、一条 paused。再确认两项目恢复，嵌套回执一条成功、两条 paused。两次失败后各启动两个独立 CLI 进程，核对最近操作为 restore、失败与正式回执一致、原成功时间未变。pending 排序后分别等于预先指定的 1 个和 2 个失败 UUID，未混入准备成功成员。

[Core 回归](../../../crates/macaron-runtime/src/config/recent.rs)另以构造的回执验证 unchanged、unverified 和无效 UUID 不进入 pending，只有未知项时为 null，改为 targetOrSourceChanged 后返回对应 UUID。该分支只在成员提取层验证，未在宿主制造并发变化。

22:27:54–22:29:24 CST，根目录 pnpm check:repo、pnpm check:rust、pnpm build:rust 和 RUST_TEST_THREADS=1 pnpm test:rust 通过。默认 279 通过，0 失败，127 忽略，零测试目标仍为 CLI main、Web 库和四个 doc 目标。precommit 另通过 1。22:29:24–22:31:06 CST，按默认线程设置运行 `pnpm test:extended recent::project_restore_pending recent::latest_formal_result_survives_restart restart::restart bind_local`，4 通过，0 失败，0 受阻。Debug CLI SHA-256 为 a7c794d240df30e335eb10331bc284e808705b04dbd2b45d6716aeada5cae791，Release 为 f456038a67c78839bd122f1423a3b5a91ebcb4842a8f711006693d222fbcc50d。仍限 macOS Local CLI 开发验证，未执行其他平台、全量专项或正式验收。

#### 主线整合复验

合入 2c9e42c038fd4734e59035ceed8f1afde97615b6 的分项判定模板，维护分册按新列保留本项三轮证据。22:32:06–22:33:23 CST，以相同命令再次运行仓库检查、Rust 检查、构建、串行回归和上述四项 Release 专项。两份 CLI 摘要与整合前一致，检查和构建通过，默认 279 通过、0 失败、127 忽略、相同六个零测试目标，precommit 1 通过，Release 4 通过、0 受阻。

<a id="mnt-02-02-sync-20261230"></a>

### 2026-12-30 同步部分接收和缺失成员

#### 版本与验证条件

TEST-30，延续第三轮的 macOS Local CLI、官方 0.180.0 stdio RPC、临时 CODEX_HOME 和隔离合成设备。起点 40dc1a97bbf3aa93bd3005a0ed04f8ddcc86a6cd，`git diff 40dc1a9 -- crates` SHA-256 为 4feb648254a93a2eeae3aa256f3f6239d93e955104e84f305c18e66149ccdbd0。相对接管点 6a7fd46，生产 +106/-20、测试 +258/-2，含 Core 同文件测试 63 行。第三轮已核实项目恢复，本轮补核 Sync 同类回执。

#### 执行与复跑

在 crates/ 执行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- initial::initial_partial_retry initial::initial_missing_and_restore --ignored --exact`。原实现加断言 2 失败（6.82 秒），两例均应列出 1 个会话，实际 pending 为 null。修复后 2 通过（25.23 秒），两轮各过滤 111 项。

#### 预期与独立读回

[正式同步](../../../crates/macaron/tests/sync/initial.rs)先在同设备和数据集执行无变化 Sync，对照成功回执记录 lastSyncAt。以下每次正式失败后均启动两个独立 CLI 进程执行 status --offline --json，核对 operation、success、pending 和原成功时间。

- 长短两条源会话以 thread/start 的 ID 为独立清单。收紧合成目标的上下文预算后，正式回执短会话准备成功，长会话暂停。重启只见长会话 ID。恢复预算后核实短会话复用、长会话准备成功，仍需后续发布，摘要保留最近失败，pending 为 null。
- 三条本机会话原文备份后通过 RPC 删除一条，独立枚举确认缺失。仅有 data.paused 且无 results 时读回该 ID。接收另一设备会话后，摘要仍只列原缺失项。正式补回成功后排除回执中执行前的缺失项，pending 为 null。各次 lastSyncAt 未变。
- [Core 成员提取](../../../crates/macaron-runtime/src/config/recent.rs)用构造回执组合发布失败、接收时目标或来源变化与已核实缺失，去除重复、已补回、未核实、无效及全零 UUID。组合场景仅验证提取逻辑，未在真实宿主同时触发多类故障。

#### 最终构建与回归

22:36:50–22:38:30 CST，根目录 pnpm check:repo、pnpm check:rust、pnpm build:rust、RUST_TEST_THREADS=1 pnpm test:rust 通过。默认 280 通过，0 失败，127 忽略，CLI main、Web 库和四个 doc 目标零测试，precommit 另通过 1。22:38:30–22:39:47 CST，按默认线程设置执行 `pnpm test:extended initial::initial_missing_and_restore initial::initial_partial_retry recent::project_restore_pending recent::latest_formal_result_survives_restart restart::restart bind_local`，6 通过，0 失败，0 受阻。Debug CLI SHA-256 为 6ec5199b2971df274b9338293777b339a7cbe37065826ddad40fdc5e7a7d9295，Release 为 1db1aee3fa568de9c91fb2c0a4b366af115130a3f95f54f7e776a9a9c9a35414。仅 macOS Local CLI 开发验证，未做其他平台、全量专项及正式验收。

<a id="evidence-mnt-02-03"></a>

## MNT-02-03 分类准确

[需求断言](../../10-requirements/REQ-MAINTENANCE.md#mnt-02-03) · [TEST-30](../READINESS-MAINTENANCE.md#test-30) · [分册状态](../READINESS-MAINTENANCE.md#mnt-02-03)

### 验证条件

2026-12-31，macOS 26.5.1 arm64，Local 单项目 CLI。基线 d4d8e2f4314806e6162ecb5d3e3d23f1fecf2f28，本轮 Rust 差异摘要 d10c02d359b173c027b588d6f42ac20146de2fc6（对基线执行 git diff，仅取 crates，再用 git hash-object --stdin）。生产新增 255 行，测试新增 119 行。pnpm 12.15.0，Rust 1.99.1。临时 CODEX_HOME，LA03_CODEX 指向官方 0.180.0 原生程序，两套隔离设备及合成会话，stdio RPC 和本地模拟模型。

从 crates 执行以下命令，专项入口为 [projects 的 initial 模块](../../../crates/macaron/tests/sync/initial.rs)。每次 status --offline --json 均由独立进程读取本机观察记录。样本表来自 thread/start 返回的逻辑 ID，接收目标 UUID 不另计。

```sh
cargo test --locked -p macaron --test projects initial::status_mixed_coordination -- --ignored --exact
cargo test --locked -p macaron --test projects -- --ignored --exact initial::initial_masked_and_revoked initial::initial_roundtrip initial::initial_pairs initial::offline_status --test-threads=1
```

### 验证结果

| TEST-30 场景 | 预期 | 实测与独立读回 |
| --- | --- | --- |
| 无观察、仅发布、接收待确认 | 未知不填零，未协调不计成功 | 无缓存时八项均为 null。来源发布后首次观察 synced 为 null。接收后重开目标身份库，共同版本仍为空 |
| 同一项目 80 条原文完成协调，再新增 20 条敏感会话并遮盖发布 | total 100、synced 80、queryOnly 20 | 重开共同版本引用及对象，逐 ID 核对 80 条。发布成功后按 queryOnly 分组与两个不相交 ID 集逐一比对。同步退出 1，原因为 queryOnly、baselineAdvanced 为 false。身份目录逐文件内容不变，离线连读两次均为 100、80、20 |
| 对同一批次补发合格原文，尚未确认新增会话 | 保持总数和协调数，仅供查询归零 | 同步退出 1，离线读回 total 100、synced 80、queryOnly 0、unverified 20。身份目录及 80 条共同版本 ID 不变 |
| 同版顺序、旧原文、撤权与离线回归 | 仅同版合格表示有效，协调完成才计入 | 旧原文不能解除新遮盖暂停。同版配对可进入风险确认。正式同步后立即读回 total 1、synced 1、queryOnly 0，独立核对目标及共同版本。撤权和断源回归通过 |

混合专项首次 1 项通过，619.94 秒。初次 check:rust 在 clippy::question_mark 失败，改用等价的 ? 后补充重复身份、证据不足及协调后立即读回断言。最终构建在 crates 直接运行 `target/debug/deps/projects-c5c39cbaf9253a99 --ignored --exact initial::status_mixed_coordination`，1 项通过、0 失败，516.35 秒。四项 CLI 回归通过，0 失败。根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0。默认 299 通过、0 失败、174 忽略，8 个目标零项，另有提交前专项 1 项通过。

### TEST-30 续写和标题协调复验

首轮静态自审覆盖 d4d8e2f..83725a2 全部差异。P1 指出续写目标在项目列表中出现时被拒绝，P2 指出已确认的改名未参与交接原文比对。结束自审后在 [增量场景](../../../crates/macaron/tests/sync/initial/incremental.rs) 添加独立离线读回，83725a2 加断言后 3 项均复现 synced 为 null、unverified 为 1。首次修正通过 2 项改名，续写仍失败。按已列出目标的元数据重读历史后通过。

沿用本节环境和基线，修正后 Rust 差异摘要 2daea0e055e864f7a6eba758bc5d38e7e886abdb。累计新增生产 314 行、测试 130 行。以下均退出 0。

- crates 下执行 `cargo test --locked -p macaron --test projects -- --ignored --exact initial::sync_increment_before_publish initial::sync_title_left initial::sync_title_right --test-threads=1`。3 项通过，0 失败。续写四轮汇合后在双方读回，两个改名方向分别在接受改名端读回，均为 synced 1、unverified 0。重试前后仓库、身份引用、目标与回执不变。
- 同一测试程序 target/debug/deps/projects-c5c39cbaf9253a99 按上节 --ignored --exact 名单运行混合专项和四项串行回归，1 + 4 项通过，0 失败。100 条样本复跑 510.46 秒，暂停、补原文和共同版本对照结果同上。
- 根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 复验。默认 299 通过、0 失败、174 忽略，8 个目标零项。提交前专项另 1 项通过。

<a id="mnt-02-03-overlap"></a>

### TEST-30 独审返修与重叠变化读回

2026-12-31，沿用本节 macOS Local CLI 环境。首轮自审修复版 [6f4c8d05ea855d18dfe6d84f46d8c058bd492881](https://github.com/thundax-lyp/macaron/commit/6f4c8d05ea855d18dfe6d84f46d8c058bd492881) 的 crates 树为 `4fa4867f7713f2a40cd2b9943aa692be8f34e05d`。独审返修后实际复测 [7855aeb4a6309a70138029e8b65abc89363dce5c](https://github.com/thundax-lyp/macaron/commit/7855aeb4a6309a70138029e8b65abc89363dce5c)，`git rev-parse 7855aeb4a6309a70138029e8b65abc89363dce5c:crates` 为 `cc9c464f9209e9b9c1c29092a3f8890328251fa2`。用提交及目录树核对代码与用例，无需从远端补丁还原本地差异摘要。相对共同祖先 d4d8e2f 累计新增生产 316 行、测试 142 行。

- [归档续写](../../../crates/macaron/tests/sync/initial/archive.rs)在原文端与对端建立共同版本后，对端归档并发布，本机续写。原实现加断言后运行 `cargo test --locked -p macaron --test projects initial::initial_archive_append -- --ignored --exact`，1 项失败，remoteChanged 为 0，预期 1。
- 修正后按同一逻辑 ID 分别判断两端变化。旧确认被拒绝，再次提示 archiveConfirmation 时尚未确认。独立进程读取 status --offline --json 得到 total 1、localChanged 1、remoteChanged 1、synced 0。重新打开身份库核对完整共同版本记录，与续写后首次确认前一致。随后确认归档和取消归档，续写内容仍在。
- 初次九项回归 8 通过、1 失败。并行构建期间 sync_increment_before_publish 在启动 CLI 时返回 `Malformed Mach-o file`，未据此判定业务结果。构建结束后在干净的 7855aeb 上从 crates 执行下列命令，退出 0，10 通过、0 失败、149 过滤，692.80 秒。混合样本仍为 100/80/20，补原文后为 100/80/0、未核实 20。
- 相同源码在提交前执行根目录 pnpm check:repo、pnpm check:rust、pnpm build:rust、pnpm test:rust，均退出 0。默认 299 通过、0 失败、174 忽略，8 个目标零项，提交前专项另 1 通过。该轮十项未在拟合并树上执行。

```sh
cargo test --locked -p macaron --test projects -- --ignored --exact initial::initial_masked_and_revoked initial::initial_roundtrip initial::initial_pairs initial::offline_status --test-threads=2 initial::initial_archive_append initial::initial_archive initial::sync_increment_before_publish initial::sync_title_left initial::sync_title_right initial::status_mixed_coordination
```

#### 归档确认后与同项目重新备份

对 d4d8e2f..0c79db1 完整自审后，补测归档字段已确认、历史尚未协调，以及同项目其他会话新增后重新备份的情形。原版加断言时前者仍报远端变化 1。后者初次把正常同步预期为退出 1，实际退出 0，改在已有归档确认前只读对照，复现未变成员被计为未核实、synced 为 null。修正后沿用本节环境，按已确认归档值和逐版成员证明判断，两个用例均通过。

2026-12-31 最终被测代码及测试提交 [227542e01b205f6a968f310d3c1aa610fe59b2dd](https://github.com/thundax-lyp/macaron/commit/227542e01b205f6a968f310d3c1aa610fe59b2dd)，crates 树 `5e28431990a73ffccc2ceb86695dd22ad784275e`，生产新增 327 行、测试新增 159 行。根目录 pnpm check:repo、pnpm check:rust、pnpm build:rust、pnpm test:rust 退出 0，默认 299 通过、0 失败、174 忽略，8 个目标零项，提交前专项另 1 项通过。在该提交干净目录下从 crates 运行上方十项命令，末尾追加 `initial::initial_archive_new_local_backup`。11 通过、0 失败、148 过滤，578.22 秒，退出 0。

- 初次归档确认前总数 1，本机与远端变化各 1，已协调 0。确认后再次观察，本机续写仍计 1，远端归档变化降至 0，已协调仍为 0。观察前后重新读取共同版本记录相等，归档确认只推进归档字段，原发布版本未变。
- 本机新增另一会话并备份后，对端归档等待确认。观察范围仍为 1，未核实 0、本机变化 0、远端变化 1、已协调 0。共同版本记录不变。原十项断言及 100 条样本结果均与上节一致。

<a id="mnt-02-03-multi"></a>

#### TEST-30 多来源接收不计为协调

2026-12-31，沿用本节 macOS Local CLI 隔离环境。PR #149 拟合并提交 `1db4b57896712a54b4f1d3045ad6569db44b02c9`（main a6a88c3 含 #147，分支 19117f8），crates 树 `4bf965ee960b41defc832df09410a5fc68c89e20`。在本克隆 local-env 下导出该树，保持生产源码不变。仅在导出副本的 crates/macaron/tests/sync/candidates.rs 中为 same_version_sync 增加以下读回。由 crates 执行 `cargo test --locked -p macaron --test projects candidates::same_version_sync -- --ignored --exact --nocapture`，退出 0，1 通过、0 失败、161 过滤。

- 两个获准来源提供同一逻辑会话同版原文。预期只建立一个接收目标，未建立共同版本时不能计入 synced。执行接收前保存本地 identity 目录逐文件内容，接收后及重试后分别用独立 CLI 进程执行 `status --offline --json`，两次 threads 均为 total 1、queryOnly 0、synced null、unverified 1，identity 均与接收前相同。
- 重试复用原目标，reason 为 received、changed 为 0、baselineAdvanced 为 false。原用例另以创建记录及 thread/read 核对唯一目标。只补证本项与 #147 交叉的多来源分支，不替代单来源专项或正式验收。

##### 多来源测试增量与脱敏读回

上方 crates 树是追加断言前的输入。基于同一导出副本，仅修改测试，复跑上方命令，退出 0。可从 [#147 合入后的原始用例](https://github.com/thundax-lyp/macaron/blob/a6a88c3d6162b057398e7e3fccfd55b4772ff23c/crates/macaron/tests/sync/candidates.rs#L818-L854) 核对两次 verify 和目标 ID 相等断言。原用例两次检查唯一 created 记录及 thread/read 目标，新增断言分别将接收后、重试后的 [identity 文件名和字节映射](https://github.com/thundax-lyp/macaron/blob/a6a88c3d6162b057398e7e3fccfd55b4772ff23c/crates/macaron/tests/fixtures/offline.rs#L12-L21) 与接收前非空映射比较。只输出对照结果与分类，未记录身份文件内容。

以下为相对 1db4b57 的完整测试增量。在导出根目录应用后以 git hash-object crates/macaron/tests/sync/candidates.rs 对照 index 行右侧的 Git blob SHA。生产代码与其余测试文件均未修改。

```diff
diff --git a/crates/macaron/tests/sync/candidates.rs b/crates/macaron/tests/sync/candidates.rs
index 585269cee984fb5edd8b3e3cd2b43f2447d7f2fc..f344891d594bda3d7e9fa306dbc999ad9d08974a 100644
--- a/crates/macaron/tests/sync/candidates.rs
+++ b/crates/macaron/tests/sync/candidates.rs
@@ -816,5 +816,19 @@ fn same_version(sync: bool, single: bool) {
         assert!(!preview.to_string().contains(&ids[4]));
     }
+    let identity = config(&a).join("identity");
+    let before = files(&identity);
+    assert!(!before.is_empty());
+    let check_counts = |phase: &str| {
+        let status = a.run(&["status","--offline"],0);
+        let counts = &status["data"]["threads"];
+        assert_eq!(counts["total"],1);
+        assert_eq!(counts.get("synced"), Some(&Value::Null));
+        assert_eq!(counts["queryOnly"],0);
+        assert_eq!(counts["unverified"],1);
+        assert!(before == files(&identity));
+        eprintln!("{phase} identity_equal=true counts={counts}");
+    };
     let result = apply(&permit(), if sync { 1 } else { 0 });
+    if sync { check_counts("receive"); }
     let id = &result["results"][0]["targetThreadId"];
     assert!(id.is_string());
@@ -845,4 +859,7 @@ fn same_version(sync: bool, single: bool) {
         assert_eq!(retry["results"][0]["targetThreadId"], *id);
         assert_eq!(retry["data"]["changed"], 0);
+        assert_eq!(retry["data"]["reason"],"received");
+        assert_eq!(retry["data"]["baselineAdvanced"],false);
+        check_counts("retry");
     } else {
         assert_eq!(retry["results"][0]["decision"], "verifyExisting");
@@ -852,4 +869,5 @@ fn same_version(sync: bool, single: bool) {
     }
     verify();
+    if sync { eprintln!("unique_target=true same_target=true"); }
     let mut host = a.start();
     let (tx, rx) = std::sync::mpsc::channel();
```

```text
receive identity_equal=true counts={"conflicts":null,"localChanged":null,"pendingDeletion":null,"queryOnly":0,"remoteChanged":null,"synced":null,"total":1,"unverified":1}
retry identity_equal=true counts={"conflicts":null,"localChanged":null,"pendingDeletion":null,"queryOnly":0,"remoteChanged":null,"synced":null,"total":1,"unverified":1}
unique_target=true same_target=true
test candidates::same_version_sync ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 161 filtered out; finished in 3.26s
```

2026-12-31，main 合入 #148 后按同一环境复验。以 ab965c77ecb5a8b0740f36d347b03ef830028e65 与 63a404cc5af461aa62bb1dd1e3b560f0573b964a 的拟合并树 091c3701af49505576815497b1e36b819d0b2bd4 为输入，crates 树 2804086e3bac34311d82fdf28d599e8ffdfab6a1。另行导出并应用上述测试增量，核对修改后 blob 仍为 f344891d594bda3d7e9fa306dbc999ad9d08974a。由 crates 执行 `cargo test --locked -p macaron --test projects -- --ignored --exact candidates::same_version_sync initial::initial_pairs initial::initial_masked_and_revoked --test-threads=1 --nocapture`，退出 0，3 通过、0 失败、162 过滤。两次身份对照、各项计数和唯一目标均与上方输出一致。同版原文两种顺序及遮盖、撤权回归通过。未在此组合重跑其余专项。

### 限制与未覆盖范围

只覆盖已授权的 Local 来源观察。无法核实共同版本或依赖时不推断协调成功，缺少冲突和待删除证据时相应字段保留 null。此处未执行跨平台、正式验收或相邻需求的同版明细验收。

<a id="evidence-mnt-02-04"></a>

## MNT-02-04 同步差异

适用范围为 macOS Local 开发验证。[摘要整合复验](#diff-recent)和[双确认](#diff-pair)通过，未正式验收。

<a id="diff-local"></a>

### 2026-12-30 单项目差异开发验证

#### 版本与验证条件

- 基线 `0f8b660a567ac033c48918b7a8094240a7209efa`。四例复验的 Rust 差异 `git diff 0f8b660a567ac033c48918b7a8094240a7209efa -- crates | shasum -a 256` 为 `ef9f0c4475ff9478978d64fc42630907c7fb05122832c02fe1bbd2ff72d04c71`。
- [TEST-30](../READINESS-MAINTENANCE.md#test-30) 的单项目差异断言。macOS 26.5.1 arm64，pnpm 12.15.0，官方 Codex 0.180.0 App Server stdio，临时 HOME、CODEX_HOME、独立项目根与 Local 库。两个合成设备，测试响应只用于生成历史，无模型交付断言。
- [project_sync_diff](../../../crates/macaron/tests/sources/selection.rs) 先保存三条原文的 ID 和发布快照，再移走一条、续写一条、新增一条。另设其他项目和未授权设备各一条。用预置 ID 对照，独立读取存储文件、本机状态和宿主清单。

#### 执行与复跑

设置 LA03_CODEX 指向上述原生程序，临时 CODEX_HOME，RUST_TEST_THREADS=1。在 crates/ 运行 `cargo test --locked -p macaron-cli --test projects -- --ignored project_sync_diff final_owner_disconnect single_device service_boundaries`。每轮新建临时目录，用例结束释放。

- CST 16:19:58–16:23:00 初版单跑 project_sync_diff 1/1。随后保留末次归属不明项的版本依据，加入断连及预演对照。
- 16:24:24–16:25:34 四例 3 过 1 败。宿主启动清除环境变量，故障代理未到预期位置，取 items 失败。改用临时链接和合成 ID 定位请求。16:25:43–16:26:20 原四例 4/4，首次至通过 382 秒，含等待和返修。没有报告超时，宿主启动数、首启和复跑首帧耗时不可观测，缺同版并发基线。

#### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 |
|---|---|---|---|---|
| 新增 | 出站 | 无归档版本 | added / localOnly，versions 为空 | 符合 |
| 未变 | 无 | 同版 | unchanged / sameObservedHistory | 符合 |
| 修改 | 出站 | 本机续写 | modified / localChanged | 符合 |
| 缺失 | 阻断 | 只报告缺失 | missing / moveNeedsBoth，不暴露目标 | 符合 |
| 归属核实断连 | 阻断 | 禁止推断删除 | CLI 退出 1，missing / ownershipUnknown，恢复后重查与原结果相同 | 符合 |
| 项目与设备限制 | 反向 | 拒绝越权 | RPC 拒绝换项目、无权设备、null、零页长、非法及换页长游标。CLI 拒绝未授权项目和设备，正常结果无越界成员 | 符合 |

#### 写入与恢复读回

正式 diff 与 SyncDiff 的 data 一致，RPC 首页与 CLI 续页各两项，对照整页无遗漏。四项 action 和 reason 与 SyncPreview 逐条一致，三条既有成员的设备和快照对应原发布。查询前后 Local 全库文件字节、本机 .macaron 全文件摘要和宿主清单相同，设备引用未变化，未新建共同版本。另在 [initial_roundtrip](../../../crates/macaron/tests/sync/initial.rs) 已建立两端共同版本后，接收端 diff 返回原逻辑 ID。通过 Local 对象存储独立重开两端设备引用、第 1 版基线和关联版本，核对两端基线内容与查询前相同，共享库字节及接收端配置目录摘要未变。

#### 限制与复验

未执行正式验收、跨平台或 GitHub CI。其他 MNT 子项不在本轮结论内。

### 2026-12-30 双端补证与主线整合

- 原基线 pnpm check:rust、pnpm build:rust 通过。CST 16:26:41–16:36:19 串行 pnpm test:rust 常规 277 过、0 败、126 忽略、6 组零测试，提交前专项 1 过。16:36:23–16:36:56 在同一产品构建追加上述双端读回，crates/ 下 `cargo test --locked -p macaron-cli --test projects initial_roundtrip -- --ignored` 1/1。首次定向至双端通过共 1018 秒。
- pnpm check:repo 初查因更名前 packages/macaron-app 遗留的 dist 和 node_modules 失败，保留至本机忽略目录后复验通过。
- 快进至 `52ce3f4860fb0b5bf3f07a6c64f4308ff5713478`，主线仅变更 archive 测试和文档。保留工程证据及索引。首轮提交 Rust 差异按上式换用新基线，SHA-256 为 `e846e4cee8cf6bc96d282f0c258b387d93a6793356c9cb3a61ab254cc2e09078`。相对四例复验仅新增 initial_roundtrip 的 10 行断言，产品及定向样本未变，沿用实测。
- 新基线 CST 16:37:04–16:41:05 顺序执行 pnpm check:rust、pnpm build:rust、RUST_TEST_THREADS=1 pnpm test:rust 均退出 0。常规 277 过、0 败、126 忽略、6 组零测试，提交前专项 1 过。首次测试至整合验证通过共 1267 秒。

<a id="diff-recheck"></a>

### 2026-12-30 来源变更复验

首轮静态自审 `52ce3f4..d9b2063` 指出两处 P2。排除来源后无法核实映射，不能凭缺少逻辑 ID 判为 missing。切换采集来源时也应按 diff 契约交付 notices。两处均已修正。基线、隔离和宿主同上，最终 Rust 差异 SHA-256 为 `653a4f924f9b431544b26550ee8de5e2cc858127fb3215d02852aec11ec6c08f`，生产 +179/-9，测试 +204。

- CST 16:43:09–16:44:50 在 crates/ 串行执行 `cargo test --locked -p macaron-cli --test projects -- --ignored initial_roundtrip authorization::selection::source_switch project_sync_diff`。2 过 1 败。四项清单和故障恢复仍通过。source_switch 切换临时 CODEX_HOME，CLI 退出 1，RPC 与 CLI data 相同，items 为空、nextCursor 为 null、首项 notices 为 sourceMismatch，原状态、库和宿主清单未变。
- initial_roundtrip 初次把逻辑 ID 和恢复目标预期为两项，实际仅一项。补充按 ID 独立读回，16:45:01–16:46:47 单跑该例 1/1。来源参与时一条逻辑记录，排除后仍一条，localObserved=false，blocked / unknown / dependencyReview。官方 thread/read 核实实际目标 ID 和项目仍一致。重开共同版本、对比配置摘要和库文件均不变，恢复来源后继续原往返验证。两轮之间只调整此用例。返修定向含等待 218 秒，未报告超时，启动总数与首帧不可观测。
- pnpm check:rust、pnpm build:rust 通过。CST 16:49:50–16:56:52 RUST_TEST_THREADS=1 pnpm test:rust 退出 101，39 过、1 败、2 忽略、1 组零测试。archive 的 damage::corrupt_index_and_segment 在 archive.rs:98 检查 stderr 缺“仅供查询”，宿主编译 375.862541 ms，入口前、启动及首帧耗时未知，不能确定根因。16:57:00–16:57:04 在 crates/ 单跑 cargo test --locked -p macaron-cli --test archive damage::corrupt_index_and_segment 1/1，16:57:04–17:05:34 原串行命令退出 0，277 过、0 败、126 忽略、6 组零测试，提交前专项 1 过。未改超时、断言或代码。两轮均在收到分段计时安排前启动，未开启 MACARON_ARCHIVE_TIMING。首测以来含失败等待 2736 秒。

<a id="diff-one-sided"></a>

### 2026-12-30 双端汇合后单端续写

[TEST-30](../READINESS-MAINTENANCE.md#test-30) · [initial_union](../../../crates/macaron/tests/sync/initial.rs)。基线 `52ce3f4860fb0b5bf3f07a6c64f4308ff5713478`，返修前 `e3160e09a3b018939d2317adaf1ff0c8486c0eb6`，返修后 Rust 差异按上式计算 SHA-256 为 `987e32fdc76d5ddb234ee940e76e34dd64057b008e1ded69f8a8e26fa117b6ed`。沿用上述 macOS Local 隔离环境、Codex 0.180.0 和串行设置。

- 在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- --ignored --exact initial::initial_union`。两端各两条合成会话，完成汇合后仅 A 的第一条从两轮续写至三轮。CST 17:10:46–17:12:19 原实现 0 过 1 败。两端项目 ID 不同，预演遗漏 B 回传的版本，实际方向为 outgoing。另据独审，noCommonVersion 不能证明分叉。
- 在已授权、已核实的项目交接内，复用 returned_digest 核对回传原文，只补入本机已发布且完全匹配的成员依据。noCommonVersion 保持阻断并显示未知。17:12:38–17:14:17 单例 1/1。再补逐设备快照断言，17:14:29–17:15:50 同命令追加 `initial::initial_roundtrip authorization::selection::source_switch authorization::selection::project_sync_diff authorization::service_boundaries`，5 过 0 败。首测至定向通过 304 秒，含失败等待。官方宿主首帧及启动次数未采集。
- CLI diff 和业务 RPC SyncDiff 的 data 相同，目标逻辑 ID 返回 blocked / unknown / noCommonVersion。两条版本依据逐一对应两端发布时的设备及共同记录快照。查询前后经官方 thread/read 读取 A 原会话三轮和 B 恢复目标零原生轮，轮次内容分别不变。独立比较两端 identity 全目录和共享库全文件，基线、设备引用及对象字节均未变。正式验收和 GitHub CI 未执行。

#### 串行回归及独立宿主取证

pnpm check:rust、pnpm build:rust 均退出 0。两轮均用独立临时 TMPDIR、CODEX_HOME，根目录 `MACARON_ARCHIVE_TIMING=1 RUST_TEST_THREADS=1 pnpm test:rust`。计时按各目录 .timing 中最近一次 cli 至 start、start 至 frame 配对。archive 两轮 damage::corrupt_index_and_segment 均通过。

| CST | 常规结果（过 / 败 / 忽略 / 零测试目标） | 专项 | archive 超时 / 启动 | 首次 cli 至 start / start 至 frame（ms） | 后 86 次 cli 至 frame 中位数 / 最大（ms） |
|---|---|---|---|---|---|
| 17:18:30–17:31:39 | 266 / 1 / 126 / 1，退出 101 | 未进入 | 0 / 87 | 2267.442 / 0.117 | 10.066 / 386.974 |
| 17:33:17–17:37:56 | 277 / 0 / 126 / 6，退出 0 | 1 过 | 0 / 87 | 2141.695 / 0.722 | 9.672 / 31.712 |

首次定向至回归通过 1630 秒，含等待及失败。无同版并发对照。下列计时仅解释测试环境，与会话差异产品结论分开。

- 首轮失败在 [provider.rs 第 60 行](../../../crates/macaron-runtime/tests/integration/provider.rs)，等待 wrapper.sh 子进程号返回 Kind(TimedOut)，未进入后续回收断言。crates/ 单跑 `cargo test --locked -p macaron-core --test integration provider::only_owned_process_is_reaped`，17:31:48 起和 17:32:28–17:32:46 各 0 过 1 败，均 15.02 秒。后者的合成路径仅匹配到 17:32:48.935 清理后文件不存在，未确认超时原因。三次失败的实际启动总数未知。
- 17:32:56–17:33:14 独立临时目录原用例 1/1，14.78 秒。仅按本轮合成脚本完整路径及对应摘要核对 syspolicyd，17:32:57.913 排队，17:33:12.244–17:33:12.416 工作。随后上述第二轮覆盖原先未进入的目标，未修改超时或公共用例。
- 对照 [QRY-04 ](QRY-04-VERIFICATION.md#locator-process)，从其基线 9bdbe69 至本候选，Core provider 及该测试文件无差异。临时测试副本沿用原进程锁、脚本、15 秒接收超时和全部断言，仅在 spawn 前至首次 receive 计时。crates/ 执行 `cargo test --locked --no-run -p macaron-core --test mnt0204prov` 后移除临时源码。程序 SHA-256 为 `3408d64a508bacaa6bd43c94bd1c1441a0f2348b65aeafa09e949331c3587d1f`，隔离 HOME、CODEX_HOME、TMPDIR，参数 `--nocapture --exact provider::only_owned_process_is_reaped --test-threads=1`。
- 17:38:45–17:39:05 单例 1/1，两个 wrapper 启动均收到首帧，超时 0/2。17:39:00.926 首次 4391.101 ms，17:39:05.504 复用同一脚本 19.944 ms。系统日志匹配一次排队 17:39:00.897、工作 17:39:04.720–17:39:05.270。不同计时来源分别记录。两次前置重复 close 检查通过。显式 close 后 drop 与仅 drop 均核实所属宿主 1 秒内退出、4 MiB 发送后 1 秒内完成清理，kill -0 和 try_wait 分别核实非所属子进程和外部 sleep 仍存活。首次定向至补证结束 1699 秒。

<a id="diff-echo"></a>

### 2026-12-30 整合缺项补回与单向接收

静态自审发现 `8c8e0d5` 依赖反向恢复记录，单向接收时 A 缺少该记录。整合 [#125](https://github.com/thundax-lyp/macaron/pull/125) 基线 `63208ea34c6341c19b237daf2206b0d4f7469cd3`。沿用其 returned_digest 签名及校验，逐个核对参与预演的授权设备。仅对本机原有成员补入可证明为同版回传的原文依据，不依赖另一条会话。保留 [缺项补回](DEL-01-VERIFICATION.md#evidence-del-01-02) 的确认、取消和重新核对语义，diff 不申请确认或补回。保留双方契约、分册和汇总索引。相对新基线 Rust 差异 SHA-256 为 `20dfe38e12fe259c6ddaa86ad83d34e498b83e45e2bbce748a00e5720dc479cf`，生产 +211/-11、测试 +257。

- 复用上述 macOS Local 合成设备、官方 0.180.0、独立 CODEX_HOME 及 RUST_TEST_THREADS=1。CST 17:42:34–17:47:53 在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- --ignored --exact initial::initial_roundtrip initial::initial_union initial::initial_missing_and_restore authorization::selection::project_sync_diff authorization::selection::source_switch authorization::service_boundaries`，319 秒含构建，6 过 0 败。官方宿主启动总数及首帧不可观测。
- [check_continuation](../../../crates/macaron/tests/sync/initial.rs) 对照两组。单向接收并发布后，A 授权 B，A 续写至两轮。双向汇合后仅 A 续写至三轮。B 目标均保留零原生轮。两个入口 data 一致，目标均为 blocked / unknown / noCommonVersion。每次独立从设备引用重开已发布快照，逐一对应 versions 两项。查询前后两端原生 thread/read 轮次及 ID、identity 全目录含共同基线和全库文件含设备引用均一致。
- 同轮核对 #125 缺项补回、原四类清单和来源切换、授权边界。正式验收未执行。主线和返修均未改动 provider 及回收用例，沿用上一轮计时补证，无法由通过轮次倒推旧超时原因。

#### 整合后回归与分段复验

- pnpm check:rust、pnpm build:rust 通过。CST 17:50:55–18:01:51 隔离 TMPDIR，MACARON_ARCHIVE_TIMING=1、RUST_TEST_THREADS=1 pnpm test:rust 退出 101，39 过 1 败 2 忽略 1 组零测试。archive.rs:98 的 damage::corrupt_index_and_segment 缺“仅供查询”。首次编译 382.449 ms，18:00:28.014 记录 cli，未见 start 或 frame。其余 86 次已记录的启动均有首帧，最早一条从 cli 至 start 14319.608 ms、至 frame 14320.013 ms，余 85 次总耗时中位数 11.256 ms。未记录入口的这次不能计为已测得的首帧超时。
- 按本次 CLI 和合成宿主可执行文件路径及摘要读取 syspolicyd。CLI 扫描完成于 18:01:07.543，宿主排队 18:01:07.572，工作 18:01:36.397–18:01:36.887，下一例 cli 标记已于 18:01:22.697 出现。宿主扫描排队 28.825 秒，原断言只证明缺提示，不能确定底层错误。18:02:08–18:02:48 在 crates/ 运行 `cargo test --locked -p macaron-cli --test archive -- --exact damage::corrupt_index_and_segment` 1/1，cli 至 start 37766.058 ms，start 至 frame 0.340 ms，超时 0/1。CLI 扫描 18:02:10.343 排队，18:02:48.072 完成。各轮独立临时目录保留 .timing，不修改安全设置。
- 补齐未进入目标。18:02:48–18:12:53 在 crates/ 依次运行 `cargo test --locked --no-fail-fast -p macaron-cli --test args --test cli --test credential_handoff --test doctor --test history --test projects --test storage_config --test version`、`cargo test --locked --no-fail-fast -p macaron-core -p macaron-web-server` 和 `cargo test --locked --doc -p macaron-cli -p macaron-app-server`。234 过 2 败 124 忽略 5 组零测试。publication.rs:171 未取得确认 ID，原因未证实。provider.rs:60 等待 PID 超时，次数 1，启动总数未采集。18:12:53–18:12:59 根目录 pnpm test:extended --precommit 专项 1/1。
- 18:13:04–18:14:06 在独立临时目录用同一构建 projects-ad2a7f185b6df90a 和 integration-54d46ad471aca976 分别执行 `--exact publication::synthetic_local --test-threads=1` 和 `--exact provider::only_owned_process_is_reaped --test-threads=1`，各 1/1，均退出 0。另有 publication::reopen 子进程 1/1，重开两个版本各两条记录。原回收保护通过。新基线首测至分段完成 1892 秒，含失败等待。所有失败项原样复验通过，未取得整合后单次 pnpm test:rust 全绿结果，保留 GitHub check 门槛。

<a id="diff-multi"></a>

### 2026-12-30 接收设备保留其他项目

静态复审核对 `63208ea..9c72311` 发现接收端备份无关项目后会跳过整台设备。现复用已核验的目录成员归属，只对所选设备下含候选成员的项目核对回传原文，保留项目、移动和归档检查。相对 `63208ea34c6341c19b237daf2206b0d4f7469cd3` 的 Rust 差异 SHA-256 为 `0ccf0e46f8e89b2ea3f95f55c96d579b4357e6eae7e1c0cf92cdaf1f4c52c80a`，生产 +220/-11，测试 +250。

沿用[整合复验](#diff-echo)的环境、隔离及六例串行命令。CST 18:16:40–18:18:50 含构建 130 秒，6 过 0 败，官方宿主启动总数和首帧不可观测。[check_diff](../../../crates/macaron/tests/sync/initial.rs) 在 B 仅有接收项目时检查一次，再新增一条未分配会话并备份 default 后重查。两次 items 相同，CLI 与 RPC 一致，A 的目标仍为 blocked / unknown / noCommonVersion。两端设备和快照逐项对应，A 两轮、B 目标零原生轮，各次查询前后均核实双方轮次、基线和库文件不变。双向汇合、缺项补回、四类差异、来源切换和服务权限回归通过。

下班交接。pnpm check:rust、pnpm build:rust 通过。CST 18:19:49–18:28:14 独立临时目录 MACARON_ARCHIVE_TIMING=1 RUST_TEST_THREADS=1 pnpm test:rust 退出 101，266 过 1 败 126 忽略 1 组零测试。provider.rs:60 等待测试宿主 PID 超时，未验证本次回收，未进入后续目标和提交前专项。与此前相同行号，原因未确定，旧轮通过不能替代本轮。archive 超时 0/87，首次 cli 至 start 2438.076 ms、start 至 frame 0.116 ms，后 86 次 cli 至 frame 中位数 10.974 ms、最长 22.784 ms。定向首测至停止 694 秒。未再复跑，待续办时补齐未通过及未执行项。

#### 2026-12-30 续办，TEST-30 与进程回收复验

被测 HEAD `1078d6d199583606c3c352ca7f3ea9ec5e5ae9a2`，基线和 Rust 差异摘要同本节。macOS 26.5.1 arm64、pnpm 12.15.0、独立 TMPDIR 和 CODEX_HOME，沿用合成设备、Local 库和官方 0.180.0 stdio。未修改产品、测试或超时。

- CST 22:16:28–22:17:31 重跑[整合复验](#diff-echo)六例串行命令，6 过 0 败。新增、未变、单改和缺失四项按预置清单逐项核对，外项目未混入。CLI diff 与 RPC SyncDiff 一致，缺失未判删除。单端续写在接收设备新增其他项目后仍为 blocked / unknown / noCommonVersion，未误报冲突。沿用本节快照、引用、身份目录和原生轮次前后读回，断言均通过。
- 在 crates/ 执行 `cargo test --locked -p macaron-core --test integration -- --exact provider::only_owned_process_is_reaped`，1 过，测试耗时 0.59 秒。另按前轮方法复制原 Unix 用例及进程锁，仅增加计时，执行 `cargo test --locked -p macaron-core --test mnt0204timing -- --exact provider::only_owned_process_is_reaped --nocapture`，1 过，程序 SHA-256 为 `26a1a8e67a1a495131172c23d507ad42bad9422feef4370c970ccbf2133abfb5`，临时源码已移出。显式 close 后 Drop 与仅 Drop 两次从启动到 PID 分别为 992.481、3.774 ms，超时 0/2。从收到 PID 至宿主退出、4 MiB 发送、等待 100 ms 和清理完成合计分别为 106.036、102.870 ms。两次 kill -0 和 try_wait 均核实非所属进程存活。首帧等待发生在清理之前，旧轮超时原因未证实。
- CST 22:15:19–22:16:59 根目录 pnpm check:repo、pnpm check:rust、pnpm build:rust、MACARON_ARCHIVE_TIMING=1 RUST_TEST_THREADS=1 pnpm test:rust 全部退出 0。默认 277 过 0 败 126 忽略，含原回收用例及后续目标。CLI main、web-server lib 与四组 doc-tests 共六组零测试。提交前搜索专项另 1 过。
- Local 扩展尚未通过。首轮 pnpm test:extended 缺 LA03_CODEX 和 MACARON_RUSTFS，7 过、103 受阻、2 败、1 Linux 专用不适用。指定与 REL-02 记录摘要一致的 RustFS 1.0.7 定向补跑 storage::s3::tests::{isolated_cas,wire_faults} 2 过。指定 LA03_CODEX 0.180.0 的第二轮 107 过、2 受阻、3 败、1 不适用，未设置 MACARON_RUSTFS，故上述两例再次失败。bind_local 和 publication::reopen 退出 0 但未识别目标，去掉 RUST_TEST_THREADS 后 pnpm test:extended bind_local publication::reopen data_rpc::independent 为 2 过 1 败。data_rpc::independent 两轮均在 data_rpc.rs:319 失败，crates/ 下 cargo test --locked --release -p macaron-cli --test projects -- --ignored --exact data_rpc::independent 另两次复现。历史分页 CLI data 含 datasetId，RPC data 缺少该字段。未修改历史接口，尚未核实基线复现。正式验收未执行。

#### 2026-12-30 主线对照和历史分页补证

- 在独立临时目录解出 git archive 442285ab5fe6d8381b52f9cd8447f1e24b37d45f（#126 只增加派单模板一行），在其 crates/ 单独执行 cargo build --locked --release -p macaron-cli --bin macaron，LA12_CLI 指向该构建，沿用上轮官方宿主和独立临时目录。重跑上述 release 单例，0 过 1 败，同在 data_rpc.rs:319 缺 datasetId。确认基线已存在，阻断 Local 专项，不影响 SyncDiff 六例。
- 第一次尝试在 RPC 输出读取配置，pnpm test:extended data_rpc::independent 和同名 release 直跑各 0 过 1 败，data_rpc.rs:94 首段为空。原因是项目阅读配置本身缺 dataset。改由共用 query::page 读取已授权视图，去掉 CLI 对分页的重复赋值，保留详情逻辑。在 crates/ 运行 cargo test --locked -p macaron-cli --test projects -- --ignored --exact data_rpc::independent 两次均通过 Turns 和 Items 整页比对，随后 offline.rs:119 失败。第二次用 RUST_BACKTRACE=1 定位到 data_rpc.rs:413，CLI 拒绝 RPC 搜索续页。首次尝试的 check:rust、build:rust 和串行 test:rust 已通过（277 过、126 忽略、6 组零测试，另提交前专项 1 过），不能证明扩展用例通过。
- 固定快照与项目阅读对同一目标、项目和授权轮次构造搜索游标时，前者还绑定 dataset。项目阅读补入已用于打开该视图的 dataset，保留所有绑定、授权及游标检查。未开放新入口或跨项目读取。上述 Debug 单例 1 过，旧、新、旧快照分别按 limit=1 核对 Turns 的 datasetId 和完整 data，保留 Items 整页、跨入口续页、跳转、撤权及旧游标拒绝断言。
- 相对 1078d6d，最终 git diff -- crates 的 SHA-256 为 `e0800d750024503971cec7da2d6af58b65dd49aaa624053f0faa6eee2a3a1257`。CST 22:29:19–22:30:53 pnpm check:repo、build:rust、RUST_TEST_THREADS=1 pnpm test:rust 通过，277 过 0 败 126 忽略，六组零测试同上，提交前 1 过。pnpm check:rust 首次仅 rustfmt 换行失败，格式化后复查通过。
- 格式化后提交 `ef7d64a5c341ffd0c193515116234827b2deac6a` 对应源码重跑 pnpm build:rust 和 RUST_TEST_THREADS=1 pnpm test:rust，均退出 0，277 过、0 败、126 忽略、六组零测试，提交前专项 1 过。CST 22:29:20–22:39:14 使用同一逻辑（启动后仅上述换行变动），指定 LA03_CODEX 0.180.0、MACARON_RUSTFS 1.0.7，取消 RUST_TEST_THREADS，pnpm test:extended 默认 Local 清单退出 0，112 过、0 败、0 受阻、Linux 只读挂载 1 项不适用。含上述六例、data_rpc::independent、bind_local、publication::reopen 与两项 RustFS 回归。未执行 Git/S3 全专项、跨平台矩阵或正式验收。

仅覆盖 macOS Local 开发范围，正式验收未执行。

#### 2026-12-30 来源端新增无关项目后由接收端查询

[TEST-30](../READINESS-MAINTENANCE.md#test-30) 补足相反方向。沿用本节 macOS Local、官方 0.180.0 stdio、合成 A/B、独立 TMPDIR、CODEX_HOME 和临时库。原先只核对 B 新增项目后 A 的续写，不能证明 A 新增项目后 B 的恢复关联仍生效。

- 在 `bacc1ebce48a0777d14a4007aee1f6e8b728584b` 先加入反向样本，在 crates/ 执行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- --ignored --exact initial::initial_roundtrip`，0 过 1 败。initial.rs:414 实得 dependencyReview，预期 sameObservedHistory。来源设备有两个项目时，以设备仅含一个项目为条件的映射直接跳过。
- [projected](../../../crates/macaron-runtime/src/sync/sources/first.rs) 在所选授权来源按目录中唯一的逻辑会话归属找项目，仍比对完整 peer 版本和恢复目标身份。归属缺失、无法排除重复归属、项目有待核移动或版本不符时不认定已映射。修复后原命令 1 过。进一步增加快照读回后，`5bcd8ef73f56d9220419492150ef53719765931e` 生产 +8/-3、测试 +59/-10。
- [initial_roundtrip](../../../crates/macaron/tests/sync/initial.rs) 中 B 已接收并发布，A 增加未分配会话并单独备份 default。A 的设备引用版本从 1 到 2，目录从一个项目变为两个，原项目只有原版本，B 的设备引用版本仍为 1。按项目重开两端目录和清单，核对对象摘要、快照 ID 与两端共同版本记录，B 的 peer 仍指向 A 原版和已恢复目标。两次 B CLI diff 与 RPC SyncDiff 的 data 相同，前后 items 和 SyncPreview actions 分别全等。均只有原逻辑 ID 一行，none / unchanged / sameObservedHistory，预演动作 unchanged。无重复目标或 dependencyReview。
- 两轮查询各自前后经 thread/read 核对双方原生 ID、项目、A 一轮及 B 目标零轮，复核恢复关联、库内所有文件和双方身份目录。整合 #128 后扩大为双方 Macaron 配置目录全部文件摘要，含共同版本及最近任务摘要。查询前后均不变。另保留排除来源时阻断、单端续写、B 新增项目与双向汇合断言。
- 5bcd8ef 在 CST 22:45:44–22:47:17 复跑[六例命令](#diff-echo) 6 过，pnpm check:repo、pnpm check:rust、pnpm build:rust、RUST_TEST_THREADS=1 pnpm test:rust 通过，277 过 0 败 126 忽略，提交前专项另 1 过。22:45:55–22:55:10 pnpm test:extended 以整合前 release 构建运行，112 过，Linux 专用 1 不适用。
- 整合 main `014298cb2252a6cac14327893cbb39e89f68fc37`，相对该基线 git diff -- crates 的 SHA-256 为 `405539e2e0aea6c2c3328459d95155ec5752542fc761ecc67277764582f13e38`。22:48:08–22:49:52 同命令六例 6 过，仓库、Rust 检查及构建通过，串行 280 过 0 败 128 忽略，含 provider 回收，提交前专项另 1 过。两轮零测试均为 CLI main、web-server lib 和四组 doc-tests。
- CST 22:55:10–23:02:11 同环境 pnpm test:extended 默认 Local 清单退出 1，106 过、8 败、Linux 专用 1 不适用。上述六例均通过。失败发生在本地状态或写入意图不变断言，涉及 divergence::exchange_preserves_local_main（divergence.rs:163）、initial::initial_join_publication_probe（initial.rs:52）、initial::initial_masked_and_revoked（initial.rs:1113）、initial::initial_unknown_before_receive（initial.rs:1248）、mapping::root_mapping（mapping.rs:124）、project_plan::project_hundred（project_plan.rs:539）、single::representation_title（package.rs:585）、single::single_pack_versions（import.rs:59）。整合前同清单无此失败。尚未隔离对照 #128 主线或确定变动文件，不能断定原因。未放宽断言，待核对最近任务摘要写入与原只读约束。正式验收未执行。

#### 2026-12-30 #129 隔离对照与摘要时机排查（未通过）

- git archive 解出 `42912c97df96ad2747a01d121fb05c120030e528`，独立构建，macOS Local、官方 0.180.0、临时 CODEX_HOME、合成 HOME 及存储。根目录执行 pnpm test:extended 后接上一轮八个完整用例名，0 过 8 败，断言与整合 #128 后一致。隔离副本仅在 macaron_state 中追加前后路径摘要差异统计，保留全部断言。在 crates/ 指向同版 release CLI，cargo test --release --locked -p macaron-cli --test projects -- --ignored --exact --test-threads=1 --nocapture 后接同八例，0 过 8 败。每例首个失败处比较范围内仅 recent-{device}-{dataset}.json 变化。未读取或记录真实会话。
- 按上轮顺序，摘要分别为未授权 Restore 失败（覆盖，pending 1）、加入库前置验证失败 Backup（新建，null）、仅查询 Sync（新建，null）、待核批次 Sync（覆盖，null）、无有效映射 Restore（新建，1）、已确认百会话 Restore（新建，null）、仅查询 Restore（新建，null）、已确认部分恢复 Restore（新建，null）。前置拒绝不应改写摘要或披露会话。已确认正式项目恢复按设备和数据集校验完整摘要字节，将该文件的预期摘要加入原全目录对照，仍核对其余文件和原生目标。百会话第二轮只应记录已执行后暂停的分歧成员。
- 本分支合入 #129 的 `25f66d4692da2f89e4f9c36e54f958dde10108ae`，保留双方状态。未修摘要前 pnpm check:repo、pnpm check:rust、pnpm build:rust、RUST_TEST_THREADS=1 pnpm test:rust 通过，282 过 0 败 128 忽略，六组零测试同上，提交前专项 1 过。未执行正式验收。
- 返修草稿使用 crates/ 下 RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- --ignored --exact 加完整用例名。初版 check:rust 通过，八例去掉 project_plan::project_hundred，另加 recent::latest_formal_result_survives_restart、recent::project_restore_pending、restart::restart，7 过 3 败。divergence.rs:713 归档限制下重用确认、initial.rs:52 备份前置拒绝、import.rs:363 信任检查后状态不符。百会话另 0 过 1 败，project_plan.rs:641 第二轮需验证新的 pending。补齐分歧成员独立对照及备份拒绝保护后，initial::initial_join_publication_probe、project_plan::project_hundred 串行 2 过。
- 相对 25f66d4 的 git diff -- crates SHA-256 为 `c582df7f42ae3809d7b0d346478b3e6d97c3fa8d820ba037b67a28af4352b77d`。以原生连接前完成恢复确认核验为界复跑 4 项，divergence::exchange_preserves_local_main 通过，single::single_pack_versions 仍在 import.rs:363 失败。recent::latest_formal_result_survives_restart 在 recent.rs:61 仍读到 backup，restart::restart 在 restart.rs:255 仍读到上次成功。两例均用 invalid=restore 要求最近任务变为失败，与未确认拒绝不写有冲突，尚未调整原断言。最终组合及全部专项待复验。

<a id="diff-recent"></a>

#### 2026-12-30 TEST-30 正式失败与拒绝对照及八项回归复验

- 基线 `42912c97df96ad2747a01d121fb05c120030e528`，被测源码 `32ad55c8ad918627ed36a84d6d14c2831137ed52`。macOS Local、官方 Codex 0.180.0、RustFS 1.0.7，沿用独立临时 CODEX_HOME、合成会话与测试存储。原剩余预算 70、140 已超出，用于区分正式执行、拒绝与只读检查，以及补齐故障注入和文件对照。
- 保留 invalid=restore，真实成员与无关 ID 均拒绝，检查完整配置、存储和原生线程不变。单项目和多项目无效确认也做相同对照。旧轮以无效确认模拟正式失败的结论由本轮替代。取 CLI 当前有效确认，调用同一恢复实现，在连接回调启动不存在的宿主，确认尝试一次且失败。可复核的已授权成员仅列该 ID，临时移除版本标记后及来源未获当前策略授权时 pending 为 null，标记原样恢复。以原摘要仅替换 latest 后计算预期文件摘要，对照整个配置，重启读回失败和上次成功时间。其余拒绝路径保留原状态断言，正式项目恢复按前轮列出的精确文件预期对照。
- 调试阶段沿用上述 cargo 定向命令。recent::latest_formal_result_survives_restart 和 restart::restart 先 2 过，加 single::single_pack_versions 后 3 过。补项目执行标记及精确读回时两次 cargo check 分别因参数和引用类型错误未运行测试，修正后前两例加 recent::project_restore_pending 共 3 过。首轮 pnpm check:rust 因 chunks_exact_to_as_chunks 失败，同轮仓库检查、构建、串行测试通过，282 过 0 败 128 忽略，提交前专项 1 过。
- 改用 as_chunks 后 CST 23:21–23:23 依次 pnpm check:repo、pnpm check:rust、pnpm build:rust、RUST_TEST_THREADS=1 pnpm test:rust 均退出 0。282 过 0 败 128 忽略，含 provider::only_owned_process_is_reaped，提交前专项另 1 过。两轮 CLI main、web-server lib 和四组 doc-tests 均零测试。原 PID 超时根因仍未确定。
- 同版同命令定向六例 6 过，含 initial_roundtrip 双向多项目原快照、引用、共同版本、目标身份及轮次对照。23:20:56–23:30:54 取消 RUST_TEST_THREADS 执行 pnpm test:extended，退出 0，114 过 0 败，Linux 只读挂载 1 项不适用。逐名核对上列八例全部通过。以上轮次重复覆盖不累加。
- CLI diff 和 RPC SyncDiff 复用项目成员与来源判定，逐会话返回方向、变化和可核实原因，未核实缺失不作删除。macOS Local 开发验证通过。MNT-02-02 仅记录整合回归，保留其原验证范围。未执行正式验收。

#### 2026-12-30 至 31 日 TEST-30 发布后故障及主线整合

- 首轮静态自审在 `79c30b3` 发现 P2，带确认的正式发布在设备引用更新后若无法写入完成标记，返回空结果会漏记失败。结束审查后回开发阶段，在上述隔离环境用同一 cargo 命令定向 initial::initial_lost_receipt，先 0 过 1 败（initial.rs:1093 仍返回上次成功）。编辑期间一次格式化、编译因生命周期拼写失败，修正后单例 1 过，继而补充摘要原始字节对照。
- `d5c06772e8b9e450d99392925619c9a2e66bfad8` 在有效确认完成核验、准备写入时标记执行阶段，覆盖单项目与批次发布，并传递给同步。单项目 backup 和 sync 分别先成功，再续写。无效确认前后配置和测试存储完全相同。以当前有效确认构造对应标记键，预占后正式发布，读回设备引用已到新快照、原冲突标记未被覆盖。摘要仅 latest 变更为对应操作失败、pending 为 null，连续两次新进程 status --offline 保留上次成功时间且配置和存储不变。未单独注入批次提交故障。
- 下列各轮均执行 pnpm check:repo、pnpm check:rust、pnpm build:rust、RUST_TEST_THREADS=1 pnpm test:rust，全部退出 0。每轮另有提交前专项 1 过、CLI main、web-server lib 和四组 doc-tests 共六组零测试。定向七例为上轮六例加 initial::initial_lost_receipt。扩展均取消 RUST_TEST_THREADS，运行 pnpm test:extended 默认 Local，Linux 专用 1 项不适用。
- d5c0677 补字节对照前后两轮串行各 282 过 0 败 128 忽略，定向七例 7 过，23:34:56–23:43:52 扩展 114 过 0 败。
- 合入 #130 后 `cbe057b74f8216c9ecffc62d4888bbca572bcc3e` 保留 MNT-03、MNT-02 分册与索引。串行 282 过 0 败 130 忽略，定向 7 过，23:44:12–23:53:46 扩展 115 过 1 败，single::single_pack_versions 在 import.rs:72 两端测试重复插入同一摘要。
- `34e02f1f60ef804e4d04072faf8454975205ae64` 统一为先检查不存在，再校验完整字节并加入预期，保留状态入口断言和全目录对照。串行 282 过 0 败 130 忽略，定向 single::single_pack_versions 1 过，23:54:06–次日 00:02:03 扩展 116 过 0 败。
- 合入 #131 后 `e90f93a80b9dcb1bd293b2c5baeb1579d17f078c` 保留 MNT-01 第七轮和本项状态。相对 main `5d1b87459b2b4f74926e36f68b14375bb0d5224f` 全分支 crates 新增生产 326、测试 570 行，含前述授权追加的发布故障修正及测试。串行 284 过 0 败 131 忽略，定向 7 过。
- 12 月 31 日 CST 00:02:23–00:11:15 同版扩展 117 过 0 败，未执行正式验收。#132、#133 在验证期间合入主线，未包含在上述实测版本。

#### 2026-12-31 TEST-30 首次批次日志故障

- 静态复审 d691f18 发现批次执行标记落后于日志创建。回到开发阶段，沿用上述 macOS Local 隔离环境与命令。batch_recovery::default_batch_replay 新增项目及默认范围首次备份的反例，无效确认不改配置。有效确认在日志不存在检查后、连接真实测试宿主时用空目录占用日志路径。原版定向 0 过 1 败，batch_recovery.rs:51 重启后操作为 null。
- `7312e6314c904776ff3649ef6ec9119e379d4153` 将执行标记移至 bootstrap 核验后、首次创建日志前。清除注入的空目录，核对测试存储文件全量未变，设备引用未推进。两次独立 status --offline 均读到 backup 失败，pending 与首次成功时间均为空。全配置仅新增精确匹配的失败摘要。原有同票重试和重放断言继续执行。
- pnpm check:repo、pnpm check:rust、pnpm build:rust、RUST_TEST_THREADS=1 pnpm test:rust 均通过，284 过 0 败 131 忽略，六组零测试同前，提交前专项另 1 过。cargo 定向上述批次、initial::initial_lost_receipt、initial::initial_join_publication_probe 共 3 过。pnpm test:extended 指定上述批次、scope::batch_retry::first_batch_interrupted、scope::batch_retry::first_batch_uncertain 共 3 过。其余沿用 e90f93a 的 117 项，不重复累计。正式验收未执行。

<a id="diff-pair"></a>

#### 2026-12-31 TEST-30 双确认取消、暂缓与阅读取消对照

- 独审首次复审反馈 MNT-02-02 摘要回归。macOS Local，官方 0.180.0，独立临时 CODEX_HOME、合成项目、会话及测试存储。原候选 `5b5479bacf63dadd1bf7ad81159c2c8923a744c8` 加新样本，crates/ 下 RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- --ignored --exact recent::latest_formal_result_survives_restart，0 过 1 败。recent.rs:117 原备份成功被覆盖为失败，双确认绕过单回答保护。
- `8dc99fa3c47cf79e7748a95f1ace0482b92823b8` 在未进入发布阶段时按全部回答检查取消或暂缓。先成功发布遮盖表示，再续写。发布 cancel、defer 各与阅读 grant、cancel、defer 组合，分别交换顺序，共 12 组。每组均未发布，独立两次新进程 status --offline 读回最近结果和成功时间不变，逐字节比较原摘要，通过 Local 设备引用重读代数与目标内容均不变。反向顺序提交阅读 cancel 与发布 mask，发布成功，设备引用代数加一，成功时间更新，两次读回均为备份成功。
- CST 00:19–00:21 同命令定向 recent::latest_formal_result_survives_restart、batch_recovery::default_batch_replay、initial::initial_lost_receipt、restart::restart 共 4 过。取消 RUST_TEST_THREADS，pnpm test:extended 指定上述前三例和 offline::two_versions、offline::other_project_cancel 共 5 过。保留无效确认、有效确认后故障和首次批次日志故障断言。pnpm check:repo、pnpm check:rust、pnpm build:rust、RUST_TEST_THREADS=1 pnpm test:rust 均退出 0，284 过 0 败 131 忽略，六组零测试同前，提交前专项另 1 过。
仅复验受影响路径，未重复执行全量扩展。MNT-02-04 双向多项目判定未变，沿用原轮次。未执行正式验收。

<a id="evidence-mnt-02-05"></a>

## MNT-02-05 离线查看

适用范围为 macOS Local CLI、独立授权 RPC。Linux 待测，未正式验收。

<a id="mnt-offline-20261231"></a>

### 2026-12-31 断源重启与授权隔离

两项共用基线 a9c119ab4133a484bdd94c533615859e57472643 加本轮变更，`git diff a9c119a -- crates` SHA-256 为 e0a5cd98834041134433dae1a65e6a149a1ab4644eb030b523adde65308a33a1。按非空新增行计生产 186、测试 197，含独立授权和拒绝路径。macOS 26.5.1 arm64、Node 24.19.0、pnpm 12.15.0、Rust 1.99.1，LA03_CODEX 指向官方 0.180.0，stdio RPC、临时 CODEX_HOME、两套合成设备、私有目录、Local 仓库及独立环回端口。未使用真实会话。

[initial::offline_status](../../../crates/macaron/tests/sync/initial.rs) 在无记录和有旧观察两种状态下移走仓库目录。预期只用本机记录，配置和观察均不改变。分别执行以下核对。

- macOS sandbox-exec 同时禁止 network* 和 file-write*，两次新进程执行 `status --offline --json`，均成功且版本符合预期。重启指 CLI 进程重启。
- 另起两个 CLI 进程配置六个大小写代理变量，独立环回监听器统计连接为 0。各次新建 [Status RPC](../../20-interfaces/INTERFACE.md#离线状态) 并读回相同观察。递归比较 .macaron 全部文件路径及内容摘要，无增删或变化。代理计数覆盖经过代理的请求，禁网沙箱单独约束直接连接。未抓取主机全网流量，RPC 本身使用环回传输。
- 错令牌、Status 令牌调用 Doctor、配置令牌调用 Status 均被拒绝，配置内容不变。RPC 不返回 pending 会话 ID。正式 setup 切换回 B 自有数据集后，CLI 读到不同数据集且无观察，原连接返回 -32000。切回共享数据集后原观察可读。另发令牌后撤销 A 的设备授权，旧连接返回 -32000，CLI 降级为未知。

<a id="evidence-mnt-02-06"></a>

## MNT-02-06 离线不冒充实时

适用范围为 macOS Local，正式同步所选来源项目。Linux 待测，未正式验收。

<a id="mnt-observation-20261231"></a>

### 2026-12-31 核对观察版本、范围与时效

沿用[断源重启](#mnt-offline-20261231)版本、样本和用例。用正式备份生成 A 的项目快照，在 B 授权 A 后运行 [Sync](../../../crates/macaron-runtime/src/sync/sources/first.rs)。独立读取 A 的设备引用及目录，核对对象摘要和最新版本，再经 [Core](../../../crates/macaron-runtime/src/config/recent.rs) 的 CLI 与 RPC 入口读回。

- 未观察时 remoteStatus 为 unknown，版本、观察时间和八项会话数均为 null。首次同步待确认即有观察，设备、项目及快照与来源相符，lastSyncAt 仍为 null。确认接收后再次核实相同版本，观察时间更新。
- 断源后均为 stale，原时间和版本不变，checkedAt 与观察时间不同，total 为 1，synced 未知。A 新增第二条会话并发布后，B 再次正式同步，返回新快照和不同观察时间，total 更新为 2。破坏缓存后读到 unknown 和 null。切换及撤权结果见上节。
- 仅验证所选来源项目清单，不判定实时协调、其他分类或差异。未运行 Linux、Windows、Git、S3、全量扩展及正式验收。

#### 两项共用的开发验证记录

2026-12-31 CST，独立临时目录，RUST_TEST_THREADS=1。最终 Debug CLI SHA-256 为 76518f4d868cae406cfe0e8ce9317f7789ff494e121230a0e5866c5ae7cef226，Release 为 192b432d561f5a3b915b148427bf8b2e17b9c81f8d0ebf9fdca2907f3a742771。

- crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- initial::offline_status --ignored --exact`。基础断源、加入禁网与真实切换、扩至无记录断源和授权持锁三次各通过 1，过滤 116。
- 根目录 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust` 通过。`RUST_TEST_THREADS=1 pnpm test:rust` 开发回归和最终复跑各通过 284、失败 0、忽略 132。嵌套 publication::reopen 不重复计数。CLI main、Web 库与四个 doc 目标零测试，precommit 搜索边界各另通过 1。
- `pnpm test:extended initial::offline_status initial::initial_roundtrip recent::latest_formal_result_survives_restart recent::project_restore_pending initial::initial_partial_retry` 通过 5，失败 0，受阻 0。此处只核对 macOS Local 开发范围。

<a id="mnt-status-rpc-20261231"></a>

### 2026-12-31 TEST-30 独立核对 RPC 服务端出站访问

**版本与范围。** 首轮 e893df60bcc347f4cb419c4b709eec6ac95b964a 的代理计数和禁网沙箱只覆盖 CLI，缺少对 RPC 服务进程的独立约束。第二轮沿用首轮环境和正式入口，只修改[测试](../../../crates/macaron/tests/sync/initial.rs)与文档。相对首轮的 `git diff e893df6 -- crates` SHA-256 为 f5ed59065eedbb81128585c69f50cb38bde1aa0a01e38373eec8825ca41a0253，相对 a9c119ab4133a484bdd94c533615859e57472643 为 d1ee53a6363a4a2e17487983676d21403d83ced2d86a1df8c468cb3575480e5b。独立服务进程、私有通道和出站对照使累计非空新增行变为生产 186、测试 284，按独立授权与补证范围调整。

**MNT-02-05。** 移走共享仓库后，父进程对每次查询创建独立的计数端口和禁止端口。在 macOS 用 sandbox-exec 启动当前测试程序的 `--exact initial::offline_status --ignored` 子进程。只向子进程传入 MNT_STATUS_CONTROL 作为禁止端口，六个代理变量指向计数端口。沙箱拒绝文件写入及主动出站，唯一出站例外为本轮环回计数端口。子进程先验证连接禁止端口得到 PermissionDenied，再成功连接计数端口一次。父进程消费这一次正对照。受信子进程通过私有 Unix 套接字交付动态地址和令牌。父进程主动连接，执行 Initialize 和 Status，断开后等待服务进程成功退出，再检查计数端口没有新连接，并独立读回 .macaron 全部文件路径及内容摘要。

| 断源状态 | 独立服务进程 | 禁止端口拒绝 | 计数端口正对照 | 查询新增连接 | 配置与观察逐次读回 |
| --- | --- | --- | --- | --- | --- |
| 无观察 | 连续 2 次 | 2/2 | 2/2 | 0、0 | 均不变 |
| 有旧观察 | 连续 2 次 | 2/2 | 2/2 | 0、0 | 均不变 |

两组均只使用必要的环回 RPC，服务端无对外请求发出。计数针对唯一放行端口，其他出站由沙箱禁止，未统计被内核拒绝的系统调用次数。**MNT-02-06** 同轮复核无观察的八项数量均为 null，旧观察为 stale、版本与原观察时间不变、检查时间单列、total 为 1 且 synced 未知。切换、撤权、损坏降级和新版本 total 为 2 的断言一并复跑。

**执行记录。** 在 crates/ 执行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- initial::offline_status --ignored --exact`。首次 1 失败，父进程提前关闭输出管道，子进程退出时 Broken pipe。延长管道生命周期后 1 通过。改为独立私有套接字交付并丢弃子进程标准输出后 1 通过。每次过滤 116。四个受限服务进程由父用例启动，不另计独立用例。

根目录 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 通过。默认 284 通过、0 失败、132 忽略，CLI main、Web 库及四个 doc 目标零测试，precommit 另通过 1。执行 `pnpm test:extended initial::offline_status initial::initial_roundtrip recent::latest_formal_result_survives_restart recent::project_restore_pending initial::initial_partial_retry`，5 通过、0 失败、0 受阻。Debug 与 Release CLI 摘要与第一轮一致。

<a id="mnt-offline-134"></a>

### 2026-12-31 TEST-30 整合 #134 后核对最近任务与来源观察

**版本。** 在 a3b8ae4bcab2bd320b674287b1fc3e8aaa3a30a2 合入 main 9d712762dfcef0d0171f9c9a45a3973fead6556a，保留 [MNT-02-04](#diff-local) 至[双确认复验](#diff-pair)和本线前两轮记录。相对该 main 的 `git diff 9d71276 -- crates` SHA-256 为 c209bfb69f25d05cdd74f17945466a21598c8b11d646572a4250f9cd5e7ef742。沿用前轮 macOS Local、官方 0.180.0 stdio RPC、隔离临时目录和合成样本。

**相互隔离。** 在 crates/ 执行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- initial::offline_status --ignored --exact`，1 通过，0 失败，过滤 117。预期正式任务摘要与可信来源观察各自更新。B 首次正式同步等待确认时，重启可见 A 的项目和快照，lastResult 与同步前相同，lastSyncAt 仍为 null。确认接收后观察时间更新。再对随机未绑定项目执行正式备份，退出 1。新进程读到最近任务变为 backup 失败，remoteObservedAt 保持不变，独立逐字节读回观察文件与备份前一致。此后断源仍读到原版本与时间。[](#mnt-status-rpc-20261231)两组各两次服务端计数及切换、撤权、未知数量与更新断言均继续执行。

**整合回归。** 根目录 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 通过。默认 284 通过、0 失败、133 忽略，CLI main、Web 库、四个 doc 目标零测试，precommit 另通过 1。串行执行 `pnpm test:extended initial::offline_status initial::initial_roundtrip recent::latest_formal_result_survives_restart recent::project_restore_pending initial::initial_partial_retry initial::initial_lost_receipt initial::initial_missing_and_restore authorization::selection::project_sync_diff authorization::selection::source_switch batch_recovery::default_batch_replay restart::restart`，11 通过、0 失败、0 受阻。Debug CLI SHA-256 为 4c1b83f110ec4b1a00806a4dd389458cc91d83f4ca064db5c2ce3b2c35cf16b9，Release 为 60a483b28f407a036001babf4713e38be5d3ba420e058cd529df848932fd6d82。未执行其他平台、其他后端、全量扩展或正式验收。

<a id="evidence-mnt-02-07"></a>

## MNT-02-07 只读查询

见[单项目只读差异](#diff-local)。

<a id="evidence-mnt-02-08"></a>

## MNT-02-08 最近结果隔离

见[CLI 重启、身份隔离与成员核实](#mnt-02-02-repair-20261230)。

<a id="evidence-mnt-02-09"></a>

## MNT-02-09 未确认对象

见[CLI 重启、身份隔离与成员核实](#mnt-02-02-repair-20261230)。
