# MNT-02 同步状态与差异验收证据

[需求](../../10-requirements/REQ-MAINTENANCE.md#req-mnt-02) · [验收分册](../READINESS-MAINTENANCE.md#mnt-02) · [当前状态](../CURRENT-READINESS.md#mnt-状态检查与维护)

<a id="evidence-mnt-02-04"></a>

## MNT-02-04 同步差异

| 现行需求号 | 旧样本号 | 适用条件 | 开发状态 | 验证状态 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|---|---|---|
| [MNT-02-04](../../10-requirements/REQ-MAINTENANCE.md#mnt-02-04) | — | macOS Local 开发验证 | 已实现 | 通过 | — | [TEST-30 四项清单和断连](#diff-local) · [多项目及进程复验](#diff-multi) | 完成开发验证，正式验收另行执行 |

<a id="diff-local"></a>

### 2026-12-30 单项目差异开发验证

#### 版本与验证条件

- 基线 `0f8b660a567ac033c48918b7a8094240a7209efa`。四例复验的 Rust 差异 `git diff 0f8b660a567ac033c48918b7a8094240a7209efa -- crates | shasum -a 256` 为 `ef9f0c4475ff9478978d64fc42630907c7fb05122832c02fe1bbd2ff72d04c71`。生产新增 173 行、删除 6 行，首轮测试新增 170 行。
- [TEST-30](../READINESS-MAINTENANCE.md#test-30) 的单项目差异断言。macOS 26.5.1 arm64，pnpm 12.15.0，官方 Codex 0.180.0 App Server stdio，临时 HOME、CODEX_HOME、独立项目根与 Local 库。两个合成设备，测试响应只用于生成历史，无模型交付断言。
- [project_sync_diff](../../../crates/macaron-cli/tests/sources/selection.rs) 先保存三条原文的 ID 和发布快照，再移走一条、续写一条、新增一条。另设其他项目和未授权设备各一条。用预置 ID 对照，独立读取存储文件、本机状态和宿主清单。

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

正式 diff 与 SyncDiff 的 data 一致，RPC 首页与 CLI 续页各两项，对照整页无遗漏。四项 action 和 reason 与 SyncPreview 逐条一致，三条既有成员的设备和快照对应原发布。查询前后 Local 全库文件字节、本机 .macaron 全文件摘要和宿主清单相同，设备引用未变化，未新建共同版本。另在 [initial_roundtrip](../../../crates/macaron-cli/tests/sync/initial.rs) 已建立两端共同版本后，接收端 diff 返回原逻辑 ID。通过 Local 对象存储独立重开两端设备引用、第 1 版基线和关联版本，核对两端基线内容与查询前相同，共享库字节及接收端配置目录摘要未变。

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

### 2026-12-30 独审 1 返修，双端汇合后单端续写

[TEST-30](../READINESS-MAINTENANCE.md#test-30) · [initial_union](../../../crates/macaron-cli/tests/sync/initial.rs)。基线 `52ce3f4860fb0b5bf3f07a6c64f4308ff5713478`，返修前 `e3160e09a3b018939d2317adaf1ff0c8486c0eb6`，返修后 Rust 差异按上式计算 SHA-256 为 `987e32fdc76d5ddb234ee940e76e34dd64057b008e1ded69f8a8e26fa117b6ed`。累计生产 +216/-12，测试 +256。沿用上述 macOS Local 隔离环境、Codex 0.180.0 和串行设置。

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

- 首轮失败在 [provider.rs 第 60 行](../../../crates/macaron-core/tests/integration/provider.rs)，等待 wrapper.sh 子进程号返回 Kind(TimedOut)，未进入后续回收断言。crates/ 单跑 `cargo test --locked -p macaron-core --test integration provider::only_owned_process_is_reaped`，17:31:48 起和 17:32:28–17:32:46 各 0 过 1 败，均 15.02 秒。后者的合成路径仅匹配到 17:32:48.935 清理后文件不存在，未确认超时原因。三次失败的实际启动总数未知。
- 17:32:56–17:33:14 独立临时目录原用例 1/1，14.78 秒。仅按本轮合成脚本完整路径及对应摘要核对 syspolicyd，17:32:57.913 排队，17:33:12.244–17:33:12.416 工作。随后上述第二轮覆盖原先未进入的目标，未修改超时或公共用例。
- 对照 [QRY-04 第 19 轮](QRY-04-VERIFICATION.md#locator-process)，从其基线 9bdbe69 至本候选，Core provider 及该测试文件无差异。临时测试副本沿用原进程锁、脚本、15 秒接收超时和全部断言，仅在 spawn 前至首次 receive 计时。crates/ 执行 `cargo test --locked --no-run -p macaron-core --test mnt0204prov` 后移除临时源码。程序 SHA-256 为 `3408d64a508bacaa6bd43c94bd1c1441a0f2348b65aeafa09e949331c3587d1f`，隔离 HOME、CODEX_HOME、TMPDIR，参数 `--nocapture --exact provider::only_owned_process_is_reaped --test-threads=1`。
- 17:38:45–17:39:05 单例 1/1，两个 wrapper 启动均收到首帧，超时 0/2。17:39:00.926 首次 4391.101 ms，17:39:05.504 复用同一脚本 19.944 ms。系统日志匹配一次排队 17:39:00.897、工作 17:39:04.720–17:39:05.270。不同计时来源分别记录。两次前置重复 close 检查通过。显式 close 后 drop 与仅 drop 均核实所属宿主 1 秒内退出、4 MiB 发送后 1 秒内完成清理，kill -0 和 try_wait 分别核实非所属子进程和外部 sleep 仍存活。首次定向至补证结束 1699 秒。

<a id="diff-echo"></a>

### 2026-12-30 独审 1 返修，整合缺项补回与单向接收

静态自审发现 `8c8e0d5` 依赖反向恢复记录，单向接收时 A 缺少该记录。整合 [#125](https://github.com/thundax-lyp/macaron/pull/125) 基线 `63208ea34c6341c19b237daf2206b0d4f7469cd3`。沿用其 returned_digest 签名及校验，逐个核对参与预演的授权设备。仅对本机原有成员补入可证明为同版回传的原文依据，不依赖另一条会话。保留 [缺项补回](DEL-01-VERIFICATION.md#evidence-del-01-02) 的确认、取消和重新核对语义，diff 不申请确认或补回。保留双方契约、分册和汇总索引。相对新基线 Rust 差异 SHA-256 为 `20dfe38e12fe259c6ddaa86ad83d34e498b83e45e2bbce748a00e5720dc479cf`，生产 +211/-11、测试 +257。

- 复用上述 macOS Local 合成设备、官方 0.180.0、独立 CODEX_HOME 及 RUST_TEST_THREADS=1。CST 17:42:34–17:47:53 在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- --ignored --exact initial::initial_roundtrip initial::initial_union initial::initial_missing_and_restore authorization::selection::project_sync_diff authorization::selection::source_switch authorization::service_boundaries`，319 秒含构建，6 过 0 败。官方宿主启动总数及首帧不可观测。
- [check_continuation](../../../crates/macaron-cli/tests/sync/initial.rs) 对照两组。单向接收并发布后，A 授权 B，A 续写至两轮。双向汇合后仅 A 续写至三轮。B 目标均保留零原生轮。两个入口 data 一致，目标均为 blocked / unknown / noCommonVersion。每次独立从设备引用重开已发布快照，逐一对应 versions 两项。查询前后两端原生 thread/read 轮次及 ID、identity 全目录含共同基线和全库文件含设备引用均一致。
- 同轮核对 #125 缺项补回、原四类清单和来源切换、授权边界。正式验收未执行。主线和返修均未改动 provider 及回收用例，沿用上一轮计时补证，无法由通过轮次倒推旧超时原因。

#### 整合后回归与分段复验

- pnpm check:rust、pnpm build:rust 通过。CST 17:50:55–18:01:51 隔离 TMPDIR，MACARON_ARCHIVE_TIMING=1、RUST_TEST_THREADS=1 pnpm test:rust 退出 101，39 过 1 败 2 忽略 1 组零测试。archive.rs:98 的 damage::corrupt_index_and_segment 缺“仅供查询”。首次编译 382.449 ms，18:00:28.014 记录 cli，未见 start 或 frame。其余 86 次已记录的启动均有首帧，最早一条从 cli 至 start 14319.608 ms、至 frame 14320.013 ms，余 85 次总耗时中位数 11.256 ms。未记录入口的这次不能计为已测得的首帧超时。
- 按本次 CLI 和合成宿主可执行文件路径及摘要读取 syspolicyd。CLI 扫描完成于 18:01:07.543，宿主排队 18:01:07.572，工作 18:01:36.397–18:01:36.887，下一例 cli 标记已于 18:01:22.697 出现。宿主扫描排队 28.825 秒，原断言只证明缺提示，不能确定底层错误。18:02:08–18:02:48 在 crates/ 运行 `cargo test --locked -p macaron-cli --test archive -- --exact damage::corrupt_index_and_segment` 1/1，cli 至 start 37766.058 ms，start 至 frame 0.340 ms，超时 0/1。CLI 扫描 18:02:10.343 排队，18:02:48.072 完成。各轮独立临时目录保留 .timing，不修改安全设置。
- 补齐未进入目标。18:02:48–18:12:53 在 crates/ 依次运行 `cargo test --locked --no-fail-fast -p macaron-cli --test args --test cli --test credential_handoff --test doctor --test history --test projects --test storage_config --test version`、`cargo test --locked --no-fail-fast -p macaron-core -p macaron-web-server` 和 `cargo test --locked --doc -p macaron-cli -p macaron-app-server`。234 过 2 败 124 忽略 5 组零测试。publication.rs:171 未取得确认 ID，原因未证实。provider.rs:60 等待 PID 超时，次数 1，启动总数未采集。18:12:53–18:12:59 根目录 pnpm test:extended --precommit 专项 1/1。
- 18:13:04–18:14:06 在独立临时目录用同一构建 projects-ad2a7f185b6df90a 和 integration-54d46ad471aca976 分别执行 `--exact publication::synthetic_local --test-threads=1` 和 `--exact provider::only_owned_process_is_reaped --test-threads=1`，各 1/1，均退出 0。另有 publication::reopen 子进程 1/1，重开两个版本各两条记录。原回收保护通过。新基线首测至分段完成 1892 秒，含失败等待。所有失败项原样复验通过，未取得整合后单次 pnpm test:rust 全绿结果，保留 GitHub check 门槛。

<a id="diff-multi"></a>

### 2026-12-30 独审 1 返修，接收设备保留其他项目

静态复审核对 `63208ea..9c72311` 发现接收端备份无关项目后会跳过整台设备。现复用已核验的目录成员归属，只对所选设备下含候选成员的项目核对回传原文，保留项目、移动和归档检查。相对 `63208ea34c6341c19b237daf2206b0d4f7469cd3` 的 Rust 差异 SHA-256 为 `0ccf0e46f8e89b2ea3f95f55c96d579b4357e6eae7e1c0cf92cdaf1f4c52c80a`，生产 +220/-11，测试 +250。

沿用[整合复验](#diff-echo)的环境、隔离及六例串行命令。CST 18:16:40–18:18:50 含构建 130 秒，6 过 0 败，官方宿主启动总数和首帧不可观测。[check_diff](../../../crates/macaron-cli/tests/sync/initial.rs) 在 B 仅有接收项目时检查一次，再新增一条未分配会话并备份 default 后重查。两次 items 相同，CLI 与 RPC 一致，A 的目标仍为 blocked / unknown / noCommonVersion。两端设备和快照逐项对应，A 两轮、B 目标零原生轮，各次查询前后均核实双方轮次、基线和库文件不变。双向汇合、缺项补回、四类差异、来源切换和服务权限回归通过。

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
- 相对 1078d6d，最终 git diff -- crates 的 SHA-256 为 `e0800d750024503971cec7da2d6af58b65dd49aaa624053f0faa6eee2a3a1257`。生产 +4/-3、测试 +14。CST 22:29:19–22:30:53 pnpm check:repo、build:rust、RUST_TEST_THREADS=1 pnpm test:rust 通过，277 过 0 败 126 忽略，六组零测试同上，提交前 1 过。pnpm check:rust 首次仅 rustfmt 换行失败，格式化后复查通过。
- 格式化后提交 `ef7d64a5c341ffd0c193515116234827b2deac6a` 对应源码重跑 pnpm build:rust 和 RUST_TEST_THREADS=1 pnpm test:rust，均退出 0，277 过、0 败、126 忽略、六组零测试，提交前专项 1 过。CST 22:29:20–22:39:14 使用同一逻辑（启动后仅上述换行变动），指定 LA03_CODEX 0.180.0、MACARON_RUSTFS 1.0.7，取消 RUST_TEST_THREADS，pnpm test:extended 默认 Local 清单退出 0，112 过、0 败、0 受阻、Linux 只读挂载 1 项不适用。含上述六例、data_rpc::independent、bind_local、publication::reopen 与两项 RustFS 回归。未执行 Git/S3 全专项、跨平台矩阵或正式验收。

整合 main 2c9e42c（#126、#127）仅涉及派单、治理与 Readiness，保留原各轮记录。Rust 与验证脚本相对 ef7d64a 无变化，沿用上述测试结果。验证状态仅覆盖 macOS Local 开发范围，正式验收未执行。
