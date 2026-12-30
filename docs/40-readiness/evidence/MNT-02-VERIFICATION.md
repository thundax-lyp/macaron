# MNT-02 同步状态与差异

[需求](../../10-requirements/REQ-MAINTENANCE.md#req-mnt-02) · [验收分册](../READINESS-MAINTENANCE.md#mnt-02) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

<a id="evidence-mnt-02-02"></a>

## MNT-02-02 重启后查看最近一次正式任务结果

| 现行需求号 | 旧样本号 | 适用条件 | 开发状态 | 验证状态 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [MNT-02-02](../../10-requirements/REQ-MAINTENANCE.md#mnt-02-02) | [旧 MNT-02-03](../READINESS-MAINTENANCE.md#old-mnt-02-03) | macOS Local，进程内服务和 CLI | 已实现 | 已有实测 | — | [TEST-30](../READINESS-MAINTENANCE.md#test-30) 的[重启读回](#mnt-02-02-restart-20261230)、[返修读回](#mnt-02-02-repair-20261230)、[项目恢复](#mnt-02-02-project-20261230)与[同步接收](#mnt-02-02-sync-20261230) | Linux 待验证，正式验收另行安排 |

<a id="mnt-02-02-restart-20261230"></a>

### 2026-12-30 最近失败与上次成功

#### 版本与验证条件

2026-12-30 CST，基线 63208ea34c6341c19b237daf2206b0d4f7469cd3 加本线差异。生产 +266/-6，测试 +119/-3。macOS 26.5.1 arm64，rustc 1.99.1，pnpm 12.15.0，Node 24.24.0，官方原生 Codex 0.180.0 stdio experimentalApi。隔离 HOME、CODEX_HOME、Local 存储、合成项目及会话，回环 Responses 仅生成样本。未进行正式验收，不证明真实模型、其他平台、远端状态或分类。所有 Rust 测试 RUST_TEST_THREADS=1，未改接收时限和断言强度。

最终构建 SHA-256

- 2a0828ea8e358dec27bf42e70550522f5574f35c93b7a6cbbdd44f165ffc5b89  target/debug/macaron
- 575fb91c969038ce481a352079814189179cd2047a18b48db79b6734b59b0b50  target/debug/deps/projects-ad2a7f185b6df90a
- 442b0421f6263e6445099862badcf43968169fe8aee453481059c0e97f1428d9  基线 CLI

#### 执行与复跑

[定向用例](../../../crates/macaron-cli/tests/projects/recent.rs) 将 LA03_CODEX 指向原生程序，在 crates/ 下执行 `cargo test --locked -p macaron-cli --test projects -- recent::latest_formal_result_survives_restart --ignored --exact`。每轮一项。首次 cargo check 因 chrono 无 serde 支持失败，改为存毫秒、读回 RFC3339。17:45:12–17:46:24 通过。增加同操作、隔离错置、确认和同步断言后 17:47:03–17:47:52 失败，无变化备份直接成功。新增合成轮次触发真实待确认，17:48:00–17:48:36 通过，首测至通过 204 秒。最终构建 18:14:06–18:14:30 通过 1，过滤 111。

#### 实测与独立读回

对照正式原文备份回执 threadId 和 snapshotId，使用无效确认使真实成员和无关 UUID 恢复失败。独立读取本机记录，核对操作、失败标志和成员，仅真实成员出现在 pending，其余为 null。重启 CLI 连查两次，去掉 checkedAt 后结果一致且文件字节不变，lastBackupAt 保持，lastRestoreAt 未推进。无关 ID、快照 ID、正文标记、确认值和 HOME 均未泄露。无关项目备份失败，等待确认不覆盖。分别替换隔离 setup.json 的 device 或 dataset，查无原结果，故意错放文件查询失败，还原后读回原结果。同步失败后仍保留备份时间。真实宿主启动数、超时数及首帧未观测。

#### 回归与失败复查

根目录 pnpm check:rust、pnpm build:rust 两轮通过，分别为 17:48:43–17:50:04、17:50:04–17:50:11 和 18:00:29–18:01:25、18:01:26–18:01:30。RUST_TEST_THREADS=1 pnpm test:rust 首轮 17:50:11–17:57:31 57 通过 1 失败 6 忽略 1 零目标，doctor 旧断言仍要求 status 不可用。按首次安装契约改查 configured=false 和无写入，17:57:50–18:00:29 执行 cargo test --locked -p macaron-cli --test doctor -- first_install_and_invalid_arguments --exact 通过。第二轮 18:01:30–18:08:40 74 通过 1 失败 116 忽略 1 零目标，publication::synthetic_local 在 publication.rs:171 取不到确认。18:08:52–18:09:39、18:09:51–18:10:15 执行 cargo test --locked -p macaron-cli --test projects -- publication::synthetic_local --exact 各失败 1，首次 prompt。直接 Node 合成宿主对照首帧 50/44 ms，不能代表 CLI 启动。git archive 导出本克隆基线，在隔离 crates/ 执行 cargo build --locked -p macaron-cli --bin macaron。相同 projects 二进制、独立 TMPDIR、ENT_BIN 选择 CLI 执行 publication::synthetic_local --exact，18:13:00–18:13:24 基线同点失败，18:13:24–18:14:01 候选含 reopen 子进程通过。未判断为超时，原因未定。

最终在独立 TMPDIR 设置 MACARON_ARCHIVE_TIMING=1，18:14:30–18:16:13 pnpm test:rust 通过 277（含 reopen 子进程），0 失败 126 忽略，CLI main、Web 库和四个 doc 目标零测试。另 precommit 通过 1。回归首轮至通过 26 分 02 秒，含失败等待。首次定向至回归通过 31 分 01 秒。archive 49 份 timing，按 PID start 到 frame 配对 87/87，超时 0/87。前两次不同样本宿主首帧 0.692、0.050 ms，从所在样本最近 CLI 起 1687.374、8.196 ms。无同版并发基线，不推断提速。

pnpm check:repo 首次失败，既有 packages/macaron-app 仅含忽略的 dist 和 node_modules。暂移至本线隔离位置后通过 5459 个本地链接和格式检查，已原样放回。

<a id="mnt-02-02-repair-20261230"></a>

### 2026-12-30 第二轮正式回执与摘要写入故障

#### 版本与验证条件

TEST-30，macOS 26.5.1 arm64 Local CLI 开发验证。以 6a7fd46cc45587c15ebf8d356f1862676b7a3ff6 为起点，`git diff 6a7fd46 -- crates` 的 SHA-256 为 806deef92ffa7642756a7dc679f7781ad19fff1cf37cb06bde9680b6c5eee8c2。Node 24.19.0、pnpm 12.15.0、Rust 1.99.1，LA03_CODEX 指向官方 0.180.0，stdio experimentalApi。独立 TMPDIR、临时 CODEX_HOME、合成项目与设备、隔离 Local 存储、回环模型。Rust 测试串行，按 CLI 新进程核对重启，未重启操作系统。未做正式验收、其他平台、Git、S3 或全量专项。

#### 执行与复跑

在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- recent::latest_formal_result_survives_restart --ignored --exact`。首次失败 1，摘要路径被目录占用时正式备份及告警断言已通过，随后 snapshot list 退出 1，改用独立读取 Local 发布标记对照快照。加入 bind_local 和 restart::restart 同跑，2 通过、1 失败，另 reopen 子进程通过 1。恢复与阅读授权同时确认时，原逻辑跳过正式成功摘要，读回仍为失败。区分单独授权后 restart::restart 定向复跑 1 通过。补入原子替换故障与临时文件清理后执行以下最终验证。

22:18:16–22:19:56 CST，根目录 pnpm check:repo、pnpm check:rust、pnpm build:rust、RUST_TEST_THREADS=1 pnpm test:rust 均通过。默认回归 278 通过（含 reopen 子进程），失败 0，忽略 126，CLI main、Web 库与四个 doc 目标零测试。precommit 的 access::search_crosses_100_once_per_page_and_rechecks_grant 另通过 1。Debug CLI SHA-256 为 52f00f30e01e47f91fcbe1e5a3149b3aa6ea060f03733c86b296a026e40e88fe。相对接管点，生产 +73/-20，测试 +107/-2，含 Core 同文件测试 36 行。main 后续 #126 仅更新派单模板，未影响代码或验证。

22:20:02–22:21:17 CST，`pnpm test:extended bind_local recent::latest_formal_result_survives_restart restart::restart`。首轮继承 RUST_TEST_THREADS=1，2 通过，bind_local 受阻 1（exit=0，未确认目标通过）。Debug 串行输出中 reopen 子进程将父项名称与 ok 分隔，专项入口要求完整单行。去掉该环境变量，仍由入口逐项串行执行相同命令，3 通过，0 失败，0 受阻，依次 4912、1083、11172 ms。Release CLI SHA-256 为 6bbf6eac205e0d10658cad5af1268b84ffeb2cae91e1f556f1b6e2ecce3dfc8f。未统计宿主首帧或超时率。

#### 预期、实测及独立读回

- [最近结果](../../../crates/macaron-cli/tests/projects/recent.rs)以无变化 Sync 和原文 Backup 成功回执对照两次离线状态。无关项目失败后再次连读，两类操作对应成功时间保持。逐项替换 device、dataset 不见原摘要，错置文件拒读，复原后结果一致。真实与无关 UUID 的恢复失败分别读到单成员和 null。文件与输出未见合成正文、路径、快照和无关标识。
- [恢复](../../../crates/macaron-cli/tests/restore/restart.rs)在第二台合成设备加入副本后同时确认恢复和授权。成功及无效确认失败均重启 CLI 连读两次，与各自回执一致，失败保留 lastRestoreAt。
- [部分发布](../../../crates/macaron-cli/tests/projects/publication.rs)核对两条会话一条失败、全部失败。两次离线查询均只列回执失败成员，正式宿主对应 1、2 个 UUID，合成 stdio 的非 UUID 不进入摘要。
- 摘要文件位置被目录占用时，正式备份仍退出 0，保留发布状态、成员及 summaryWarning。独立核对 Local 发布标记与回执 snapshotId 相同，移回旧摘要后原状态未变。[Core 故障注入](../../../crates/macaron-core/src/config/recent.rs)在加载后占用目标令 rename 失败，验证告警之外的失败回执逐字段不变，临时文件已清理。未单测文本告警、断电或磁盘耗尽。

<a id="mnt-02-02-project-20261230"></a>

### 2026-12-30 第三轮项目恢复失败成员

#### 版本与验证条件

实现 901d5e1b3873992e9aa8cb964f924189952c9b78。正式入口为 backup、restore、sync，重启后执行 status --offline --json。TEST-30，补第二轮未核对的项目恢复回执。起点 a09ae8566ae4f3c9a779d1e0dae8cef6efb04aa3，`git diff a09ae85 -- crates` SHA-256 为 8025dba95ebe270a86ee9b20806b62fcc73d1bf4780d30d6840884dda7b2cc3d。本轮生产 +16/-3、测试 +103。相对接管点 6a7fd46 合计生产 +86/-20、测试 +210/-2。沿用第二轮 macOS Local、隔离目录、工具版本和官方 RPC 条件，每个用例新建合成来源、目标和测试存储。

#### 执行与复跑

在 crates/ 执行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- recent::project_restore_pending --ignored --exact`。原实现加新断言失败 1（6.24 秒），单项目正式回执已确认一个成员暂停，一个准备成功，离线 pending 无数组。修复后通过 1（6.31 秒），两轮各过滤 112 项。

#### 预期与独立读回

[项目恢复专项](../../../crates/macaron-cli/tests/projects/recent.rs)按官方 thread/start 回执预先登记两个项目共三条源会话。先在目标设备成功恢复两项目，记录 lastRestoreAt。按来源 ID 找到合成 Macaron 交接标记，依次破坏两个项目各一个标记，不修改宿主数据。单项目确认恢复后，正式回执一条 prepared=true、一条 paused。再确认两项目恢复，嵌套回执一条成功、两条 paused。两次失败后各启动两个独立 CLI 进程，核对最近操作为 restore、失败与正式回执一致、原成功时间未变。pending 排序后分别等于预先指定的 1 个和 2 个失败 UUID，未混入准备成功成员。

[Core 回归](../../../crates/macaron-core/src/config/recent.rs)另以构造的回执验证 unchanged、unverified 和无效 UUID 不进入 pending，只有未知项时为 null，改为 targetOrSourceChanged 后返回对应 UUID。该分支只在成员提取层验证，未在宿主制造并发变化。

22:27:54–22:29:24 CST，根目录 pnpm check:repo、pnpm check:rust、pnpm build:rust 和 RUST_TEST_THREADS=1 pnpm test:rust 通过。默认 279 通过，0 失败，127 忽略，零测试目标仍为 CLI main、Web 库和四个 doc 目标。precommit 另通过 1。22:29:24–22:31:06 CST，按默认线程设置运行 `pnpm test:extended recent::project_restore_pending recent::latest_formal_result_survives_restart restart::restart bind_local`，4 通过，0 失败，0 受阻。Debug CLI SHA-256 为 a7c794d240df30e335eb10331bc284e808705b04dbd2b45d6716aeada5cae791，Release 为 f456038a67c78839bd122f1423a3b5a91ebcb4842a8f711006693d222fbcc50d。仍限 macOS Local CLI 开发验证，未执行其他平台、全量专项或正式验收。

#### 主线整合复验

合入 2c9e42c038fd4734e59035ceed8f1afde97615b6 的分项判定模板，维护分册按新列保留本项三轮证据。22:32:06–22:33:23 CST，以相同命令再次运行仓库检查、Rust 检查、构建、串行回归和上述四项 Release 专项。两份 CLI 摘要与整合前一致，检查和构建通过，默认 279 通过、0 失败、127 忽略、相同六个零测试目标，precommit 1 通过，Release 4 通过、0 受阻。开发状态按本项正式入口判定，已有实测仅覆盖上述环境，验收未判定。

<a id="mnt-02-02-sync-20261230"></a>

### 2026-12-30 第四轮同步部分接收和缺失成员

#### 版本与验证条件

TEST-30，延续第三轮的 macOS Local CLI、官方 0.180.0 stdio RPC、临时 CODEX_HOME 和隔离合成设备。起点 40dc1a97bbf3aa93bd3005a0ed04f8ddcc86a6cd，`git diff 40dc1a9 -- crates` SHA-256 为 4feb648254a93a2eeae3aa256f3f6239d93e955104e84f305c18e66149ccdbd0。相对接管点 6a7fd46，生产 +106/-20、测试 +258/-2，含 Core 同文件测试 63 行。第三轮已核实项目恢复，本轮补核 Sync 同类回执。

#### 执行与复跑

在 crates/ 执行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- initial::initial_partial_retry initial::initial_missing_and_restore --ignored --exact`。原实现加断言 2 失败（6.82 秒），两例均应列出 1 个会话，实际 pending 为 null。修复后 2 通过（25.23 秒），两轮各过滤 111 项。

#### 预期与独立读回

[正式同步](../../../crates/macaron-cli/tests/sync/initial.rs)先在同设备和数据集执行无变化 Sync，对照成功回执记录 lastSyncAt。以下每次正式失败后均启动两个独立 CLI 进程执行 status --offline --json，核对 operation、success、pending 和原成功时间。

- 长短两条源会话以 thread/start 的 ID 为独立清单。收紧合成目标的上下文预算后，正式回执短会话准备成功，长会话暂停。重启只见长会话 ID。恢复预算后核实短会话复用、长会话准备成功，仍需后续发布，摘要保留最近失败，pending 为 null。
- 三条本机会话原文备份后通过 RPC 删除一条，独立枚举确认缺失。仅有 data.paused 且无 results 时读回该 ID。接收另一设备会话后，摘要仍只列原缺失项。正式补回成功后排除回执中执行前的缺失项，pending 为 null。各次 lastSyncAt 未变。
- [Core 成员提取](../../../crates/macaron-core/src/config/recent.rs)用构造回执组合发布失败、接收时目标或来源变化与已核实缺失，去除重复、已补回、未核实、无效及全零 UUID。组合场景仅验证提取逻辑，未在真实宿主同时触发多类故障。

#### 最终构建与回归

22:36:50–22:38:30 CST，根目录 pnpm check:repo、pnpm check:rust、pnpm build:rust、RUST_TEST_THREADS=1 pnpm test:rust 通过。默认 280 通过，0 失败，127 忽略，CLI main、Web 库和四个 doc 目标零测试，precommit 另通过 1。22:38:30–22:39:47 CST，按默认线程设置执行 `pnpm test:extended initial::initial_missing_and_restore initial::initial_partial_retry recent::project_restore_pending recent::latest_formal_result_survives_restart restart::restart bind_local`，6 通过，0 失败，0 受阻。Debug CLI SHA-256 为 6ec5199b2971df274b9338293777b339a7cbe37065826ddad40fdc5e7a7d9295，Release 为 1db1aee3fa568de9c91fb2c0a4b366af115130a3f95f54f7e776a9a9c9a35414。仅 macOS Local CLI 开发验证，未做其他平台、全量专项及正式验收。

<a id="evidence-mnt-02-05"></a>

## MNT-02-05 离线查看

| 现行需求号 | 旧样本号 | 适用条件 | 开发状态 | 验证状态 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [MNT-02-05](../../10-requirements/REQ-MAINTENANCE.md#mnt-02-05) | [旧 MNT-02-01](../READINESS-MAINTENANCE.md#old-mnt-02-01) | macOS Local CLI、独立授权 RPC | 已实现 | 已有实测 | — | [TEST-30](../READINESS-MAINTENANCE.md#test-30) [断源重启](#mnt-offline-20261231)、[服务端网络取证](#mnt-status-rpc-20261231) | Linux 待测，未正式验收 |

<a id="mnt-offline-20261231"></a>

### 2026-12-31 第一轮断源重启与授权隔离

两项共用基线 a9c119ab4133a484bdd94c533615859e57472643 加本轮变更，`git diff a9c119a -- crates` SHA-256 为 e0a5cd98834041134433dae1a65e6a149a1ab4644eb030b523adde65308a33a1。按非空新增行计生产 186、测试 197，含独立授权和拒绝路径。macOS 26.5.1 arm64、Node 24.19.0、pnpm 12.15.0、Rust 1.99.1，LA03_CODEX 指向官方 0.180.0，stdio RPC、临时 CODEX_HOME、两套合成设备、私有目录、Local 仓库及独立环回端口。未使用真实会话。

[initial::offline_status](../../../crates/macaron-cli/tests/sync/initial.rs) 在无记录和有旧观察两种状态下移走仓库目录。预期只用本机记录，配置和观察均不改变。分别执行以下核对。

- macOS sandbox-exec 同时禁止 network* 和 file-write*，两次新进程执行 `status --offline --json`，均成功且版本符合预期。重启指 CLI 进程重启。
- 另起两个 CLI 进程配置六个大小写代理变量，独立环回监听器统计连接为 0。各次新建 [Status RPC](../../20-interfaces/INTERFACE.md#离线状态) 并读回相同观察。递归比较 .macaron 全部文件路径及内容摘要，无增删或变化。代理计数覆盖经过代理的请求，禁网沙箱单独约束直接连接。未抓取主机全网流量，RPC 本身使用环回传输。
- 错令牌、Status 令牌调用 Doctor、配置令牌调用 Status 均被拒绝，配置内容不变。RPC 不返回 pending 会话 ID。正式 setup 切换回 B 自有数据集后，CLI 读到不同数据集且无观察，原连接返回 -32000。切回共享数据集后原观察可读。另发令牌后撤销 A 的设备授权，旧连接返回 -32000，CLI 降级为未知。

<a id="evidence-mnt-02-06"></a>

## MNT-02-06 离线不冒充实时

| 现行需求号 | 旧样本号 | 适用条件 | 开发状态 | 验证状态 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [MNT-02-06](../../10-requirements/REQ-MAINTENANCE.md#mnt-02-06) | [旧 MNT-02-01](../READINESS-MAINTENANCE.md#old-mnt-02-01) | macOS Local，正式同步所选来源项目 | 已实现 | 已有实测 | — | [TEST-30](../READINESS-MAINTENANCE.md#test-30) [新旧观察](#mnt-observation-20261231)、[断源复验](#mnt-status-rpc-20261231) | Linux 待测，未正式验收 |

<a id="mnt-observation-20261231"></a>

### 2026-12-31 第一轮核对观察版本、范围与时效

沿用[断源重启](#mnt-offline-20261231)版本、样本和用例。用正式备份生成 A 的项目快照，在 B 授权 A 后运行 [Sync](../../../crates/macaron-core/src/sync/sources/first.rs)。独立读取 A 的设备引用及目录，核对对象摘要和最新版本，再经 [Core](../../../crates/macaron-core/src/config/recent.rs) 的 CLI 与 RPC 入口读回。

- 未观察时 remoteStatus 为 unknown，版本、观察时间和八项会话数均为 null。首次同步待确认即有观察，设备、项目及快照与来源相符，lastSyncAt 仍为 null。确认接收后再次核实相同版本，观察时间更新。
- 断源后均为 stale，原时间和版本不变，checkedAt 与观察时间不同，total 为 1，synced 未知。A 新增第二条会话并发布后，B 再次正式同步，返回新快照和不同观察时间，total 更新为 2。破坏缓存后读到 unknown 和 null。切换及撤权结果见上节。
- 仅验证所选来源项目清单，不判定实时协调、其他分类或差异。未运行 Linux、Windows、Git、S3、全量扩展及正式验收。

#### 两项共用的开发验证记录

2026-12-31 CST，独立临时目录，RUST_TEST_THREADS=1。最终 Debug CLI SHA-256 为 76518f4d868cae406cfe0e8ce9317f7789ff494e121230a0e5866c5ae7cef226，Release 为 192b432d561f5a3b915b148427bf8b2e17b9c81f8d0ebf9fdca2907f3a742771。

- crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- initial::offline_status --ignored --exact`。基础断源、加入禁网与真实切换、扩至无记录断源和授权持锁三次各通过 1，过滤 116。
- 根目录 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust` 通过。`RUST_TEST_THREADS=1 pnpm test:rust` 开发回归和最终复跑各通过 284、失败 0、忽略 132。嵌套 publication::reopen 不重复计数。CLI main、Web 库与四个 doc 目标零测试，precommit 搜索边界各另通过 1。
- `pnpm test:extended initial::offline_status initial::initial_roundtrip recent::latest_formal_result_survives_restart recent::project_restore_pending initial::initial_partial_retry` 通过 5，失败 0，受阻 0。此处只核对 macOS Local 开发范围。

<a id="mnt-status-rpc-20261231"></a>

### 2026-12-31 第二轮 TEST-30 独立核对 RPC 服务端出站访问

**版本与范围。** 首轮 e893df60bcc347f4cb419c4b709eec6ac95b964a 的代理计数和禁网沙箱只覆盖 CLI，缺少对 RPC 服务进程的独立约束。第二轮沿用首轮环境和正式入口，只修改[测试](../../../crates/macaron-cli/tests/sync/initial.rs)与文档。相对首轮的 `git diff e893df6 -- crates` SHA-256 为 f5ed59065eedbb81128585c69f50cb38bde1aa0a01e38373eec8825ca41a0253，相对 a9c119ab4133a484bdd94c533615859e57472643 为 d1ee53a6363a4a2e17487983676d21403d83ced2d86a1df8c468cb3575480e5b。独立服务进程、私有通道和出站对照使累计非空新增行变为生产 186、测试 284，按独立授权与补证范围调整。

**MNT-02-05。** 移走共享仓库后，父进程对每次查询创建独立的计数端口和禁止端口。在 macOS 用 sandbox-exec 启动当前测试程序的 `--exact initial::offline_status --ignored` 子进程。只向子进程传入 MNT_STATUS_CONTROL 作为禁止端口，六个代理变量指向计数端口。沙箱拒绝文件写入及主动出站，唯一出站例外为本轮环回计数端口。子进程先验证连接禁止端口得到 PermissionDenied，再成功连接计数端口一次。父进程消费这一次正对照。受信子进程通过私有 Unix 套接字交付动态地址和令牌。父进程主动连接，执行 Initialize 和 Status，断开后等待服务进程成功退出，再检查计数端口没有新连接，并独立读回 .macaron 全部文件路径及内容摘要。

| 断源状态 | 独立服务进程 | 禁止端口拒绝 | 计数端口正对照 | 查询新增连接 | 配置与观察逐次读回 |
| --- | --- | --- | --- | --- | --- |
| 无观察 | 连续 2 次 | 2/2 | 2/2 | 0、0 | 均不变 |
| 有旧观察 | 连续 2 次 | 2/2 | 2/2 | 0、0 | 均不变 |

两组均只使用必要的环回 RPC，服务端无对外请求发出。计数针对唯一放行端口，其他出站由沙箱禁止，未统计被内核拒绝的系统调用次数。**MNT-02-06** 同轮复核无观察的八项数量均为 null，旧观察为 stale、版本与原观察时间不变、检查时间单列、total 为 1 且 synced 未知。切换、撤权、损坏降级和新版本 total 为 2 的断言一并复跑。两项维持已实现、已有实测，正式验收未判定，范围仍限 macOS Local。

**执行记录。** 在 crates/ 执行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- initial::offline_status --ignored --exact`。首次 1 失败，父进程提前关闭输出管道，子进程退出时 Broken pipe。延长管道生命周期后 1 通过。改为独立私有套接字交付并丢弃子进程标准输出后 1 通过。每次过滤 116。四个受限服务进程由父用例启动，不另计独立用例。

根目录 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 通过。默认 284 通过、0 失败、132 忽略，CLI main、Web 库及四个 doc 目标零测试，precommit 另通过 1。执行 `pnpm test:extended initial::offline_status initial::initial_roundtrip recent::latest_formal_result_survives_restart recent::project_restore_pending initial::initial_partial_retry`，5 通过、0 失败、0 受阻。Debug 与 Release CLI 摘要与第一轮一致。
