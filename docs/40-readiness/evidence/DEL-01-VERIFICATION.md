# DEL-01 生效的删除记录

[需求](../../10-requirements/REQ-DELETION.md#req-del-01) · [验收分册](../READINESS-DELETION.md#del-01) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

<a id="evidence-del-01-02"></a>

## DEL-01-02 同步时补回缺项

| 现行需求号 | 旧样本号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
| --- | --- | --- | --- | --- | --- |
| [DEL-01-02](../../10-requirements/REQ-DELETION.md#del-01-02) | [SYN-01-03](SYN-01-VERIFICATION.md#sample-syn-01-03) | macOS Local，单根双设备 | — | [首次补回](#recover) · [续写复验](#continued) | 开发验证，未作正式验收 |

<a id="recover"></a>

### 2026-12-30 首次补回

#### 版本与验证条件

[TEST-21](../READINESS-SYNC.md#test-21) 的补回分支。基线 52ce3f4860fb0b5bf3f07a6c64f4308ff5713478 加本轮 Rust 差异，定向通过时 `git diff -- crates | shasum -a 256` 为 4b3c06ef8f90e19c967ca92c16b34a39c2cd01a55cb7081c2b0eb7c0c2b38735。macOS 26.5.1 arm64、Rust 1.99.1、pnpm 12.15.0、Codex 0.180.0 官方 App Server stdio。临时 HOME、CODEX_HOME、独立项目根和共享临时 Local 库。合成模型回复只构造样本。

#### 执行与复跑

[initial_missing_and_restore](../../../crates/macaron-cli/tests/sync/initial.rs) 每次重建隔离环境。A 原文备份 a、b、c 后通过 thread/delete 移除 a，B 在本机 d 之外接收三项并发布，A 授权 B。分别以 Sync 和项目 Restore 引入 d，核对 a 仍缺失。LA03_CODEX 指向固定版本原生程序，在 crates/ 运行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects initial_missing_and_restore -- --ignored`。

#### 逐项实测

| 场景与断言 | 预期与实测 | 判定 |
| --- | --- | --- |
| 首次接收及取消 | 普通 Restore 的 a 为 localMissing，仅准备 d。未答复和 cancel 均未推进基线，A、B 身份库与原值逐字节相同 | 开发通过 |
| 换版 | B 新增会话并同步，快照 ID 改变。A 提交旧 restore 答复退出 1，原生列表与 A 身份库不变 | 开发通过 |
| 单项补回 | 仅对 recoverThreadId=a 确认 restore，目标交接可读。暂移该目标 ready 回执后同步退出 1，Local 库、目标列表及身份库无变化 | 开发通过 |

#### 写入与恢复读回

准备退出 1，复用 verify_created 重开 created、ready、handed 并通过官方 RPC 核对目标关联。补回 ready 后重新执行 Sync，确认 original 退出 0，再执行退出 0 且 baselineAdvanced=false。重开两个设备引用及 A 的共同记录引用，核对对象摘要。a 只有一条第 1 代记录，本机版本等于 A 最新版本，业务摘要等于 A 清单成员，来源版本等于 B 最新版本及确认时快照，目标 ID 等于交接目标。原生列表重读无重复。

#### 限制与复验

以下均为 CST，单线程，每轮定向运行 1 项。16:41:46–16:44:08 误用 Node 启动入口，RPC TimedOut 1 次。改用原生程序后，16:44:13–16:44:43 和 16:44:47–16:45:12 缺确认，定位为同版回流被分叉检查拒绝。限定同版新目标后，16:45:35–16:47:09 仍缺确认。16:47:23–16:48:25 尝试通过 Backup 发布续写未取得确认，改用新增会话使来源项目换版。16:48:39–16:49:41 复现 dependencyReview，已投影的 d 被当作范围外成员导致映射未保存。将已验证投影记为 unchanged 后，16:49:54–16:52:42 首次通过。补充回执中断和共同记录读回后，16:53:02–16:54:13 通过 1、失败 0、过滤 110。首次至该轮通过含等待 12 分 27 秒。原生程序定向轮次未报告超时，启动总数和首帧时间未采集，无同版并发对照，不推断耗时变化。

未验证实际模型续聊、来源同一会话续写后正式发布、其他平台或正式验收。中断注入覆盖目标准备后到登记前的回执不可用窗口。

### 2026-12-30 同版复核复用与串行回归

上一版 16:54:19 起 pnpm check:rust、pnpm build:rust 通过。16:55:43–16:58:51 执行 RUST_TEST_THREADS=1 pnpm test:rust，累计 39 通过、1 失败、2 忽略，含 1 个零测试目标。archive 28 通过、1 失败，damage::corrupt_index_and_segment 在 archive.rs:98 未见“仅供查询”提示，未运行提交前专项。该轮未启用计时，入口前等待、首帧、超时数及启动数未知。

该轮基线不变，Rust 差异 SHA-256 为 77b171e4d1a4130ff30bdb94e3c703883fca92999fe0d4275a3c35e227e39b0e。复用来源遍历及同版回流摘要，仍对现存线程比对实时摘要。只对备份缺项、无共同记录、来源全量同版及无旧目标的会话给出单项恢复确认。复用已核验的映射范围，无新增存储。生产新增 77 行、删除 15 行，测试新增 113 行，文档另计。

16:59:26–16:59:28 首次多过滤参数放在 Cargo 一侧，参数错误，执行 0 项。16:59:39–17:02:52 在 crates/ 改用 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- --ignored --exact initial::initial_missing_and_restore initial::initial_union divergence::exchange_preserves_local_main`，3 通过、0 失败、108 过滤。上述补回断言、同版回流、分叉主线保护通过。

17:02:57 开始复验，pnpm check:rust、pnpm build:rust 通过。17:04:57 起在独立 TMPDIR 使用 `MACARON_ARCHIVE_TIMING=1 RUST_TEST_THREADS=1 pnpm test:rust`。archive 29 通过、0 失败，22.47 秒。49 份 .timing 按同一临时根最近 cli 及同 PID start、frame 配对，87 个不同 PID，未见首帧缺失或超时。首例 damage::corrupt_index_and_segment 于 17:06:31 发起，cli 至 start 4038.503 ms，start 至 frame 0.321 ms，共 4038.824 ms。第二次启动对应 14.906、0.326、15.232 ms，首启后最大总耗时 72.190 ms。未修改任何超时或断言。该计时仅覆盖 archive 合成宿主，不能归因旧轮失败。

仓库检查首次受旧包 packages/macaron-app 的忽略产物干扰，检查期间临时移出 packages 后原样还原。修正证据表重复场景号后 pnpm check:repo 通过。分支保护要求 check，审批数 0，GitHub CI 待建 PR。

17:10:21 退出 0，默认回归 277 通过、0 失败、125 忽略，含 6 个零测试目标。提交前专项 access::search_crosses_100_once_per_page_and_rechecks_grant 另 1 项通过。首轮 pnpm test:rust 至通过共 14 分 38 秒，首次定向测试至本轮结束共 28 分 35 秒，均含失败、调整和等待。

<a id="continued"></a>

### 2026-12-30 确认前来源续写复验

基线 52ce3f4860fb0b5bf3f07a6c64f4308ff5713478 至 5bf7d526c08dd3055be00c98860064501321a27b 的 10 个文件首次只读自审发现 P2 缺证。项目换版不足以证明同一会话续写后的保护。本轮保留原断言，在相同环境和入口补充 changed_source，复用设备头读回。生产与契约未变，沿用同版回流及分叉回归结果。相对基线的 Rust 差异 SHA-256 为 51b652ec95358dcc17948552f05709c34ae5ba4ecf4f7e56e4ff4efea136f406。累计生产新增 77 行、测试新增 235 行，未超预算。

沿用[首次补回](#recover)的隔离配置和定向命令，每轮重新创建单会话样本。17:12:38–17:13:43 初测通过 1 项，17:14:04–17:15:12 增加独立版本读回后通过 1 项，各失败 0、过滤 110。均未报告超时，官方宿主首帧和启动总数未采集。

| TEST-21 操作 | 预期及实测 | 判定 |
| --- | --- | --- |
| 提示后来源续写 | A 删除已备份的 a，B 引入并发布，A 取得 a 的补回问题。B 通过单项 Restore 确认阅读并核对复用原目标，经 thread/resume、turn/start 新增一轮。Backup 部分发布退出 1，published=true | 开发通过 |
| 独立核对来源 | 重开 B 的设备引用、目录和最新清单，核对对象摘要。快照已换版，按 B 原目标 ID 读到两轮，首轮继承自 A 的 a 和原快照，次轮无继承标记 | 开发通过 |
| 拒绝旧确认 | A 使用原确认退出 1，重新 Sync 退出 1，无 recoverThreadId 或确认问题。重开 A 身份库逐字节不变，官方 RPC 重读活动及归档线程集合不变 | 开发通过 |

该样本补足前轮未验证的来源续写发布保护。B 的发布包含保留缺项的部分批次，不据此判定批次完整或真实模型续聊通过。

17:15:20 起 pnpm check:rust、pnpm build:rust 通过。17:15:33–17:17:50 以 MACARON_ARCHIVE_TIMING=1 和 RUST_TEST_THREADS=1 执行 pnpm test:rust，退出 101，74 通过、1 失败、115 忽略，含 1 个零测试目标，后续目标未执行。archive 29 通过、0 失败，21.89 秒。49 份计时文件，87 次启动、87 个首帧、0 次观测超时。首启 cli 至 start 6089.074 ms，start 至 frame 1.003 ms，总计 6090.077 ms。第二次分别 10.546、0.067、10.613 ms，首启后最大总耗时 133.669 ms。

失败项 publication::synthetic_local 在 [publication.rs](../../../crates/macaron-cli/tests/projects/publication.rs) 第 171 行未取到 Backup 确认 ID。于 crates/ 单线程执行 `cargo test --locked -p macaron-cli --test projects publication::synthetic_local -- --exact`。17:18:03–17:18:48、17:19:04–17:19:59（RUST_BACKTRACE=1 和 --nocapture）、17:20:11–17:20:50、17:21:21–17:21:59（子进程使用 Node 22.23.2 对照）、17:22:08–17:22:54（克隆内独立临时目录）每轮 1 失败、0 通过、110 过滤。回溯定位到第 175 行首次 prompt。常规 Node 24.24.0。该合成宿主无 archive 计时标记，首帧、启动总数与超时原因均未知。第二次失败后在其隔离样本单独调用相同 CLI 的 backup 预览，0.18 秒返回两个问题，不能替代回归。17:21:59 起单独 pnpm test:extended --precommit 通过 1 项。补证回归至停止 7 分 21 秒，首轮定向至停止共 41 分 8 秒。未改该公共测试、宿主、超时或断言。补证版回归受阻，未静态复审。

### 2026-12-30 公共回归隔离诊断与分项补跑

续办时 Rust 差异仍为 51b652ec95358dcc17948552f05709c34ae5ba4ecf4f7e56e4ff4efea136f406。临时副本仅记录首次 CLI 时间、退出码、响应类型、确认数量，以及合成宿主 JS 入口与各 RPC 回应时间。未改入仓文件、断言、超时和产品。以 git archive 导出本克隆 main 的 52ce3f4860fb0b5bf3f07a6c64f4308ff5713478，在隔离 crates/ 运行 cargo build --locked -p macaron-cli --bin macaron。相同测试副本用 ENT_BIN 指向不同 CLI，Node 24.24.0，合成样本独立。同一设备首次失败后沿用其临时目录重做 Backup 预览。

| 样本及 CST 时段 | CLI 总耗时 ms | CLI 到 JS 入口 ms | 入口到 initialize 首帧 ms | 首次 project/list 到末次 thread/attachment/list ms | 确认数 |
| --- | --- | --- | --- | --- | --- |
| 候选 17:25:40–17:25:55 | 15242.983 | 未观测到入口 | 无 | 无 | 0 |
| main 17:28:25–17:29:00 | 34758.945 | 未观测到入口 | 无 | 无 | 0 |
| 候选 17:29:18 复查 | 354.403 | 98.321 | 6.346 | 122.974 | 2 |
| main 17:29:18–17:29:20 复查 | 1647.213 | 1455.231 | 3.989 | 136.523 | 2 |

两次冷启动各 1 项失败，均退出 1、success=false、无结构化 code 和 reason，返回“备份未完成”通用提示。两次复查均为预期的待确认退出 1。未观测入口的两次没有 PID 标记，不能计为两个已证实的超时。单独用相同环境运行临时宿主，不经过 Macaron，发送 initialize、initialized、project/list、thread/list。17:26:17–17:26:44 首次约 27.42 秒，前 10 秒进程仍为 /bin/sh，JS 入口到首帧 15.194 ms。原样复跑约 0.10 秒，入口到首帧 6.604 ms。均输出 3 帧。对照 [Provider](../../../crates/macaron-core/src/provider/mod.rs) 的 15 秒接收时限，入口前等待足以导致失败。基线也复现，且未进入扫描，可排除本项首次同步补回逻辑造成该差异。未定位操作系统等待原因，也不追溯认定旧轮错误码。

17:29:24–17:29:47 从 crates/ 执行未修改的 target/debug/deps/projects-ad2a7f185b6df90a publication::synthetic_local --exact，1 失败、110 过滤，仍在第 171 行，首帧未知。原始测试程序 SHA-256 为 b97a84c323b6fc4606eabd8c8a63819d8123053d8929b8c2567edcecfcd3a31c，候选 CLI 为 e8843d7c4e91c86b51e09ecc601686f871f40eaf2571be73478b491785ec9172，main CLI 为 0da657257aac4de3db2d99415b591b74d408baed8572778c3ef650ce903c63ce。按续办授权保留此基线失败，交独审复核。

17:29:59–17:32:59 在 crates/ 设置 RUST_TEST_THREADS=1 串行补跑未进入的目标。依次执行 `cargo test --locked -p macaron-cli --test storage_config --test version`、`cargo test --locked -p macaron-core -p macaron-web-server --lib --tests`、`cargo test --locked --workspace --doc`。共 201 通过、0 失败、10 忽略，含 Web 库和四个文档零测试目标。补证版回归开始至分项补跑结束共 17 分 26 秒，含失败、等待及隔离诊断。前轮通过的 277 计数包含 publication::reopen 子进程 1 项。本版完整回归仍为失败，不能将分项补跑与已通过的专项合称完整回归通过。

<a id="evidence-del-01-05"></a>

## DEL-01-05 暂缓缺项

| 现行需求号 | 旧样本号 | 适用条件 | 开发状态 | 验证状态 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [DEL-01-05](../../10-requirements/REQ-DELETION.md#del-01-05) | — | macOS Local 首次 Sync CLI | 已实现 | 已有实测 | — | [TEST-21](../READINESS-SYNC.md#test-21) · [逐项复核](#defer-pair) | Local 无正式删除记录格式，待该能力落地后单独读回。未作正式验收 |

<a id="defer-pair"></a>

### 2026-12-31 逐项暂缓与重启复核

基线 90452da8634ee9d982955998b7bd240a6e5085fa。三轮生产差异相同，`git diff -- crates ':!crates/macaron-cli/tests' | shasum -a 256` 为 4df73c66f4adc32016651325c36ff8511d0bd9c130089fdc89481e24c032df7a。macOS 26.5.1 arm64、Rust 1.99.1、pnpm 12.15.0，LA03_CODEX 指向官方 Codex 0.180.0。每轮使用隔离 HOME、CODEX_HOME，A、B 独立项目，共享临时 Local 库，合成回复，原生读写走 App Server stdio。开发验证只覆盖本机 CLI。

在 crates/ 执行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects initial_missing_and_restore -- --ignored`。每轮运行 [initial_missing_and_restore](../../../crates/macaron-cli/tests/sync/initial.rs) 1 项，过滤 117 项。

1. 第一轮 1 失败。正常项已准备，预期列表从 1 增至 2，重启后 thread/list 仅列出 1。空目标不能只靠列表判定。
2. 第二轮改为核对列表差集并按目标 ID 调 thread/read，读回空目标和零轮次，1 通过。Rust 差异 SHA-256 为 90610218917d2b99177d4700dbb8c7ff2e3bb721620a90f5514c53167250e29d。
3. 第三轮补核创建回执、B 端目标及旧答复拒绝，1 通过。最终 `git diff -- crates | shasum -a 256` 为 03dcdd7122e3fa36c7cc036b1120153964ad59695cabe3f60b0f01449b158014。生产 41 行、测试 183 行，按非空新增或修改行统计，未超原预算。

| 暂缓操作 | 预期与独立读回 | 结果 |
| --- | --- | --- |
| A 备份三项后缺失两项，B 引入原三项并带独立 d 发布，A 同步 | 只准备 d。A 创建回执 0 到 1，按 ID 读到 d 的空目标。原生列表仅允许该目标新增 | 符合 |
| 对首项答 defer，再重放旧 restore | 退出 1，deferred、prepared=false、published=false、baselineAdvanced=false。旧答复无执行结果。每次重启核对 A、B 活跃及归档列表、A 的 d 目标及 B 四个线程，B 自有 d 为 1 轮，三个接收目标均为 0 轮。A 创建回执仍为 1 | 符合 |
| 指定另一缺项，先错用首项新确认，再用指定项的确认补回 | 再预览仍有两个 paused。跨项答复无执行结果，回执仍为 1。有效补回后回执为 2，按 ID 读回第二目标，下一次仅剩首项待定 | 符合 |
| 上述各阶段对照共享存储与双方基线 | 双方指向同一 Local 库，完整文件集合和逐文件字节均未变。分别从 Device Ref 取目录、版本与清单，校验对象摘要，两个争议 ID 在双方成员中，成员引用及两端 identity 文件集合和内容不变。未发布删除，无法直接读回正式删除记录 | 符合当前格式 |
| 独立样本暂缓后重新预览，B 续写并发布 | 读回新清单中 2 轮，首轮继承 A 快照，后轮为新增。旧恢复答复未推进基线，A 原生列表及 identity 未变，新预览 snapshotId 与 B 新版本一致，不再提供同版补回 | 符合 |

第二、三轮均执行 `pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust`，退出 0。每轮 Cargo 285 通过（含 publication::reopen 子进程 1）、0 失败、133 忽略，CLI main、Web 库及四个文档目标均为 0 项。另有提交前搜索分页专项 1 通过。第三轮 `pnpm test:extended initial::initial_missing_and_restore initial::initial_rpc initial::initial_partial_retry initial::initial_union` 4 通过、0 失败，覆盖本项、RPC、部分重试及首次汇合。未执行全部忽略项、其他平台、跨机或其他后端验证。

首次 `pnpm check:repo` 因两张表首列同用 TEST-21 操作而报重复场景编号，改用暂缓操作区分表头，保留同一场景链接。复查通过，核对 5679 个本地链接及格式。

<a id="defer-recheck"></a>

### 2026-12-31 旧确认创建回执补证

首轮静态自审核对 90452da8634ee9d982955998b7bd240a6e5085fa 至 65697e46a10897b2d3d250da678124d89da50134 全部 12 个文件及调用方，未确认生产缺陷。续写拒绝样本仅凭 thread/list 无法排除空目标，返回开发阶段补证。沿用上轮环境、命令和隔离方式，生产代码不变。以下摘要按 `git diff 90452da8634ee9d982955998b7bd240a6e5085fa -- crates | shasum -a 256` 计算。

- 第四轮 e8d53b3b3302d9a5e8bc743d2ffba90db68d5fc42e292a7abfde999a4fabc24e。四项专项 3 通过、1 失败，定向复查 1 失败、117 过滤。误要求 results 为空。实际返回 sourceDenied 和 unverified 两条拒绝结果，均为 prepared=false 且无目标 ID。
- 第五轮 3c985d0ced71fa9a054d5b295e2d5b1522efdd60c5df2513e5fc3a3aa88a5b9a。四项专项 4 通过。TEST-21 改为拒绝任何已准备结果和目标 ID，允许逐项拒绝。来源续写发布后，A 使用旧确认前后独立枚举 .created 均为 0。新预览显示 B 的新快照，原生列表及基线未变。生产 41 行、测试 193 行，补证使用授权增加的 3 行测试预算，合计 234 行。
- 两轮 check:rust、build:rust、串行 test:rust 均通过，每轮 Cargo 285 通过（含子进程 1）、0 失败、133 忽略，零测试目标同第三轮，另有提交前专项 1 通过。开发状态已实现，验证状态已有实测，正式验收未判定。正式删除记录读回及跨平台缺口不变。
