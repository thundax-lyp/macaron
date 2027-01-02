# 工程验证记录

## 全项目用例治理

基线 `59d8235` 加本轮工作区。macOS arm64，Rust 1.99.1、Node 24.19.0、pnpm 12.15.0、Codex 0.180.0。按[用例新增与清理](../../00-governance/VERIFICATION-RULES.md#用例新增与清理)核对发现清单和重复候选。数量为本轮前后源码声明，包含条件编译项。首轮全量筛查后，对 580 个 Rust 声明、30 条 TypeScript 用例、脚本入口及 12 条 FLOW 按业务场景逐项复核。以下表格记录首轮结果，后续差异见本节末尾。

| 模块                                                | 清理与接替断言                                                                                                                                                                                                                                                                                                                                |
| --------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Core 59 → 67                                        | SYN 的 `appending_requires_matching_turn_and_record_prefixes` 主测追加条件。观察成员唯一性、未知值和缓存计数分开。Recovery 单例拆为候选顺序、缺失暂停、下载优先、修复范围、正常顺序与戳、重复成员六项。快照能力矩阵与旧段只读限制分开。                                                                                                       |
| Runtime 152 → 152                                   | `equal_redacted_histories_do_not_prove_an_original_prefix` 保留遮盖后相同、原文不同的真实记录证据。CFG 的 `projects_persist_each_combination_of_switches` 每种组合只写一次，保留重开和项目隔离。                                                                                                                                              |
| macaron 308 → 318                                   | SYN-01 的加入发布、双表示顺序、改名时点、缺失与恢复、遮盖与撤权、归档方向共六例拆成十五例。共用接收端初始化和基线定位，保留原始封印、代次、写后重开、跨设备读回。`init_is_separate_from_data_exchange` 核对自动与手动分流和无写入。CLI 首装与无效参数分开，版本由 `version_output_survives_rejected_command` 主测，敏感参数矩阵删除整轮重复。 |
| Adapters 15、App Server 17、CLI 库 1、Web Server 10 | 保留实际存储冲突、传输断开、命令解析、路由与服务生命周期证据。子进程入口、Windows 锁及 Linux 只读挂载不能由内存规则替代。                                                                                                                                                                                                                     |
| TypeScript 32 → 30                                  | Launcher、Desktop、Web 各删一条只检查模块加载的用例，由真实入口启动、宿主进程回收、客户端路由覆盖。Web 拆分错误脱敏和写回复丢失，精简重复冲突输入与手动复制。AUT-01 保留 App 和 Web 各自授权及独立 Chromium 面板。                                                                                                                            |
| 脚本与用户验收                                      | REL-02-02 保留三种退出及目录替换，安装保留两渠道复用及失败矩阵。12 条 FLOW 保留独立用户结果，[FLOW-07](../../10-requirements/ACCEPTANCE.md#flow-07-多设备日常同步)补充手动 Init 前后边界。恢复旧回执只读仍属[接口](../../20-interfaces/INTERFACE.md)要求。                                                                                    |

开发实测用临时 CODEX_HOME、合成会话与独立 Local 存储。以下结果分开统计。

- 在 crates 下执行 `cargo test --workspace --locked -- --list`，macOS 发现 556 → 574。六处源码差异为五项 Windows 实现及一项 Linux 挂载。根目录 `pnpm check:rust`、`pnpm run test:rust:fast` 通过，主进程 348 通过、226 忽略，另有子进程 `publication::reopen` 成功一次，8 个零测试目标。新增数量来自独立定位，未把子进程重复计入。
- `pnpm test:extended --precommit` 的百条分页与重新授权通过。crates 下 `cargo test --locked -p macaron --test projects -- --ignored initial:: candidates:: --skip status_mixed_coordination --test-threads=3` 通过 81 项 initial 和 21 项 candidates。
- `pnpm check:ts`、`pnpm run build:ts`、指定本机 Chrome 执行 `pnpm run test:ts` 通过。Launcher 5、Desktop 8、Web 17。直接执行 `node scripts/tests/sandbox_check.mjs` 通过 4 项。`node scripts/tests/install_check.mjs` 首次在 npm 缺失场景报 `CLI recheck failed`，对照暂存文件 0755 和 tar 条目 0644。临时打包清单声明原生文件可执行后重跑两渠道共 14 种条件通过。
- MNT-02-03 在 crates 下单跑 `cargo test --locked -p macaron --test projects -- --ignored status_mixed_coordination --test-threads=1`，1 项通过，耗时 307.71 秒。独立读回 80 条已协调会话和另增的 20 条遮盖会话，区分查询范围与共同基线。
- 原目录 `pnpm check:repo` 受未登记的旧目录 `packages/macaron-app` 阻断，目录内只有 dist 和 node_modules。保留现场，在仅含现有跟踪和未忽略源码的临时副本中检查结构、链接和格式。未进行全扩展矩阵、外部后端、真实系统凭证、多平台或跨实体设备验收。保留 [Readiness](../INDEX.md) 各项既有状态，自动化通过不代表用户路径验收。

### 逐例复核与去重

按同一前置条件、同一操作和同一观测点判断。源码声明 Rust 580 → 578，TypeScript 30 → 28。与首轮结束时的源码副本比较，16 个 Rust 测试文件及 2 个 TypeScript 测试文件合计净减 61 行，含缩进调整和空行，未改业务实现。

- Core 将版本区间、乱序、跨域和同 ID 异清单集中到 `span_requires_ordered_pinned_endpoints_on_one_branch`。基线推进仍需在实际成员、交接和退役状态下验证。
- QRY 在 [Runtime 投影](../../../crates/macaron-runtime/tests/domain/query.rs)集中测试命令输出、引号、空白及动作元数据。未闭引号并入 `residual_urls`。原先逐样本发布的命令风险矩阵改为内存验证，[归档入口](../../../crates/macaron/tests/history.rs)保留危险输出和非法动作两种持久化对照，核对可重开、轮次与条目拒读、仓库不变。附件仅采集一次再独立破坏副本。跨页搜索只保留 100 条边界与撤权全过程，随 `pnpm test:rust` 的 precommit 专项执行，单独执行 fast 不覆盖该项。
- CLI 将 history 的 15 个非法参数输入去掉已有的尾分隔符与不支持游标两项，另 13 项交给 [args](../../../crates/macaron/tests/args.rs) 核对退出码和零分派。保留空字符串参数。帮助文案和无写入检查只在双版本离线场景执行一次，另一项目取消仍有独立现场。
- App Server 用实际回调序列检查授权分派，拒绝时回调即失败。移除无状态版本、诊断、RPC 和遮盖的重复轮次。备份读回直接比较事件，保留独立清单和资源校验。完整与降级遮盖副本直接验证仅可查询，删除测试自行模拟的写入计数。Sync 待处理只重读一次，断网只读、真正重试和后续写入再观察保持独立。
- AUT-01 两端的部署适配器共用非法输入、手动复制和宿主异常矩阵。保留 App、Web 各自预览与取消，确认中分别改变开关和页面来源。临时授权只用路由匹配的请求验证，路由错误另测。凭证、安装、沙箱、子进程以及用户验收各有独立边界，未按名称合并。

同一 macOS 隔离环境执行 `pnpm check:rust`、`RUST_TEST_THREADS=1 pnpm test:rust`。macOS 发现 572 项，主进程 346 通过、226 忽略，另有 8 个零测试目标、1 次独立重开和 1 项百条专项通过。并发初跑 `capacity_separates_received_archive_and_repository` 在确认保存处失败，单独复跑 local 测试目标 4 通过、2 忽略，串行工作区复跑通过。未确认并发失败根因。

在 crates 下运行 `cargo test --locked -p macaron --test projects -- --ignored initial:: --skip status_mixed_coordination --test-threads=3` 通过 81 项，另以 `offline:: --test-threads=1` 通过 2 项。80＋20 规模和候选专项沿用上轮独立记录。`pnpm check:ts`、`pnpm run build:ts` 及带 Chrome 的 `pnpm run test:ts` 通过。再指定 K10_SERVER 为 App Server 的 parent 测试二进制，Launcher 5、Desktop 8、Web 15 通过。以上为开发验证，未执行完整扩展矩阵及跨平台验收。

<a id="module-split"></a>

## Rust 模块拆分

REQ=NONE。基线 `c9edd7804684dedf1943783b15d3ccef8ab24fa6`，被测 crates Git 树 `07beb0a3a12b480d8bfb38f8a57864c1a2e89e17`。macOS arm64、Rust 1.99.1、Node 24.24、pnpm 12.15.0，临时 CODEX_HOME、串行 Rust 测试。此工程回归不改变业务验收结论。

- 在 crates/ 核对 Cargo metadata 和正常、构建依赖树。七个包，唯一产品二进制为 macaron。生产代码仅[装配入口](../../../crates/macaron/src/bootstrap.rs)引用 Adapters。CLI 与 Web Server 各自只依赖 App Server，后者依赖 Runtime 和 Core，Runtime 与 Adapters 各自只依赖 Core。开发依赖保留合成宿主。CI 分流对 crates/macaron 源码选择 Rust 二进制和启动器，对 packages/macaron 源码仅选择启动器。
- Git 以 50% 相似度识别 crates、scripts 和 deploy 中的 175 次重命名，其中 36 个文件内容相同。以相同脚本近似统计各包 src 与 tests 下的 Rust 非空非整行注释行，将顶层测试模块与测试函数单列。生产代码 33,385 → 35,005（+1,620），内嵌测试 1,908 → 2,013，集成测试 37,032 → 37,658。整行注释 1,294 → 1,301，空行 1,600 → 1,677。
- 新增宿主契约、显式装配、用例参数和测试夹具。删除线程局部凭证替换，合并 Git 与 S3 端点解析入口、仓库数据集探测、图片校验及六处状态文件替换与目录落盘逻辑。配置切换另行同步已持锁的目录，以便区分提交失败和提交后持久化未知。生产代码仍净增，未达到规模目标。
- [同步规则](../../../crates/macaron-core/src/sync/coordination.rs)可独立验证。[Runtime](../../../crates/macaron-runtime/src/sync/execution.rs)协调授权、写入与[结果复核](../../../crates/macaron-runtime/src/sync/execution/readback.rs)。[存储](../../../crates/macaron-adapters/src/storage/mod.rs)、[日志落盘](../../../crates/macaron-adapters/src/journal.rs)和[图片编解码](../../../crates/macaron-adapters/src/images.rs)由 Adapters 实现。Runtime 仍直接访问部分配置和恢复状态文件，未验证全部用例可脱离磁盘执行。Linux、Windows 和真实系统凭证未实测。

### 构建与测试结果

PR #145 评论 5106024095，修复被测 crates 树 `54f84a94bad407f1eb30eed90c1e9421c79b795e`。macOS arm64、隔离 CODEX_HOME 和临时 Git 裸仓库。修复前 git::git_restore 在初始化后的 setup --json 误报凭证库不可用。连接能力与 Preview 分离后，在 crates 下执行 `cargo test --locked -p macaron --test projects git:: -- --ignored`，git_restore 和 setup_rechecks_before_writing 均通过。绑定后读回 syncId 与确认结果相同，读回前后远端 main 未改变。pnpm run ci 通过，Rust 默认 297 通过、173 忽略、8 个零测试目标，TypeScript 32 通过。Git 和 S3 复用连接传递路径，未实测 RustFS。

PR #145 的增量复核覆盖 610c048 到 524cb58。前一版本的 Ubuntu Clippy（Actions 运行 52900884529，任务 163775177297） 因恢复批次的 platform 参数未使用而失败。修复只在非 macOS 分支显式忽略两个监听参数，保留目录扫描。macOS 复跑 pnpm check:rust、pnpm build:rust、pnpm test:rust 均通过，默认 297 通过、173 忽略、8 个零测试目标，搜索专项通过。下列全量与发布产物证据对应上方原始被测树。并发调整后以当前 HEAD 的 Actions 结果核对 Linux 和汇总门禁。

- `pnpm run ci` 退出 0，含仓库检查、Rust 格式与 Clippy、构建、默认回归和提交前搜索边界。迁移前 467 个测试全名含重名逐项匹配，新增标题、归档和修复后待同步判定三例。默认 Rust 297 通过、173 忽略，macaron 二进制单元目标、Web Server 库单元目标及六个文档测试目标各 0 项。计数排除发布测试启动的嵌套子进程。TypeScript 32 通过、0 跳过，含隔离 Chromium 下的 Web 包 17 项。进程内读取夹具补齐平台能力后，交付期间排斥写锁、交付后释放的断言单测及全量回归均通过。
- `cargo build --locked --release -p macaron --bin macaron` 退出 0。产物 SHA-256 为 `a4bb406b2213d74ec7c4991885f224dcfef2d176f1a2c09d7feceb28e66188fa`。临时目录按启动器约定放置 darwin-arm64 产物，经 dist/index.js 运行版本、帮助和离线状态均退出 0，版本 0.1.0-dev、schemaVersion 1，空 HOME 返回 configured=false。空配置下 `restore --json` 暂停并退出 1，`restore --thread` 与 `restore --source --json` 缺少参数值，均退出 2。Plugin Skill 仍是开发占位，未验证 Skill 端到端执行。
- Codex 0.180.0 下用 `pnpm test:extended` 运行 initial 模块的 initial_archive_verified_backup、archived_target_on_uncertain_change、sync_increment_stale、sync_title_archive_named，以及 restart::restart、single::single_pack_versions、git_anonymous_probe、storage::git::tests::{competing_push_and_lost_reply, revoked_http_read} 和 storage::s3::tests::namespace，以及 cross_project::both_devices、chromium 和 unattended，13 项全部通过，退出 0。此前 cross_project::both_devices 在 macaron/tests/fixtures/machine.rs 第 71 行启动进程失败，整组退出 1。单独复测四次和本轮整组均通过，首次失败原因未确认。未配置 RustFS，未验证真实 S3 存取及 S3 页面交接。
- 45 份需求验证正文与 268 项三级需求映射一致。按当前分册保留已有实测 224、待补证 42、通过 1、受阻 1。

<a id="archive-fixed-host"></a>

## archive 固定合成宿主与逐例隔离 2026-12-30

REQ=NONE，macOS CLI 工程验证。预期同一 archive 测试构建只编译一次[固定程序](../../../crates/macaron/tests/archive/host.rs)，每次采集独立启动，保留双扫描、拒绝与断源路径、15 秒逐帧等待及回收逻辑。范围见[总体设计](../../30-designs/DESIGN.md#archive-host)和[适用范围](../CURRENT-READINESS.md#工程验证适用范围)。

### 构建与复核方法

基线 `c0e6830e8fafa9456ee4d0dbc6d355dee93075cf`，被测 crates 树 `1f883b10634250c328df880f4ff47921110cefe5`。macOS 26.5.1 arm64，rustc 1.99.1、Node 24.24.0、pnpm 12.15.0。SHA-256 读回如下。

| 产物                     | SHA-256                                                            |
| ------------------------ | ------------------------------------------------------------------ |
| macaron                  | `0c5c550ad723bb0955b48f40aac19e26ef93981af09a773712818846cdc5c06f` |
| archive-04d5edfc1a31b839 | `d8082a257feb9c8ca089d5c3f8e5a8781e029339aa091f1579448fdbdc2422c6` |
| 测试宿主 codex           | `81aec761d31252ba7189f443185b20406faf51d240e5168d1db0049d468e7c72` |

全程本线 Rust 串行，设置 `RUST_TEST_THREADS=1` 和临时 CODEX_HOME。以下时刻均为 CST。在 crates 于 15:59:45–16:00:57 执行 `cargo test --locked -p macaron-cli --test archive --no-run`，退出 0，Cargo 报 1 分 11 秒，零测试。随后逐轮使用新的 TMPDIR 与 CODEX_HOME，执行 `MACARON_ARCHIVE_TIMING=1 cargo test --locked -p macaron-cli --test archive -- --nocapture`。三轮 Cargo 准备分别为 1.03、0.95、1.25 秒。第一轮用例内编译宿主 960.18 毫秒，已计入测试耗时，后两轮未再编译。

### 等价性与限制

- 对照基线差异，原测试名、断言及[双向扫描样本](../../../crates/macaron/tests/archive.rs)保留。方法顺序仍按请求原文检查，initialized 无响应，其他应答从 id 0 递增。每次重新打开本例输入。[时间变更用例](../../../crates/macaron/tests/archive/saving.rs)只替换 updatedAt，独立读回快照 ID 及完整文件内容不变。
- [离线用例](../../../crates/macaron/tests/archive/offline.rs)保留误启动写标记并退出、两次 thread/list 的 archived 顺序、thread/read 参数、成功与拒绝应答及额外请求检测。JSON 和终端路径均读回六条请求，核对原存储和计数。未改 Provider、产品、CI 或提交规则。
- [先前隔离原型](../../80-lessons/ARCHIVE-HOST.md#隔离原型)与本次同基线、同单线程用例集，但驱动、负载和时段不同。原型数据不并入本轮。无同版并发对照，未验证 Linux、Windows、官方服务或长期超时率。

<a id="archive-trap"></a>

### 断源陷阱修订及修订版三轮

首次静态自审覆盖 `c0e6830` 到 `bfd3a86`。P2 指出原脚本和首版 Rust 陷阱均尝试在已移走的 source 下写 started，无法保证误启动会留下根目录标记。修订仅将写入位置改为断言检查的本例根目录。

同日同环境，crates 树 `3eb02fdcbe4b32bb500b0c34021db10067814ead`，CLI 摘要不变，archive 和固定程序 SHA-256 分别为 `6b529b73baadd16a8630d5891045b76c2429af1ee7be24f711b984eeddd70abc`、`1e188df5c47b42a4899d7a11f006c94c59318fa6e83c66edfc0a2c6ed4591aa4`。沿用上文全部命令、隔离和计时口径。16:10:43–16:10:48 预编译 4.46 秒，零测试。三轮 Cargo 准备 0.43、0.84、2.04 秒，第一轮测试内编译新宿主一次 183.66 毫秒。

| 时段 CST          | 测试耗时 | 通过 / 失败 / 忽略 / 过滤 | 首帧超时 / 观测启动 | 每轮首次 / 全轮中位 / 其余最大（毫秒） |
| ----------------- | -------: | ------------------------: | ------------------: | -------------------------------------: |
| 16:10:48–16:11:07 | 16.11 秒 |            29 / 0 / 0 / 0 |              0 / 87 |             1568.352 / 10.424 / 23.632 |
| 16:11:07–16:11:23 | 15.52 秒 |            29 / 0 / 0 / 0 |              0 / 87 |             669.744 / 10.496 / 107.464 |
| 16:11:23–16:11:42 | 16.49 秒 |            29 / 0 / 0 / 0 |              0 / 87 |              710.437 / 10.704 / 98.629 |

三轮均退出 0。首次通过约 19 秒，连续三轮墙钟约 54 秒，未重试。从首版首次执行到修订版三轮结束约 630 秒，含首版检查、自审和修订。每轮首次入口标记至首帧 0.147、0.093、0.100 毫秒。仍为每轮 49 个临时根目录、28 项调用宿主，未启动项同首版。261 个不同 PID 全部匹配首帧，观测超时率 0%，结束后无对应在运行进程，已清理计时文件及临时根目录。

- 正常路径逐轮核对 offline::offline_denials_are_indistinguishable 均通过，各只记录一次备份启动及首帧，之后移走 source，离线允许和拒绝均未产生 started 或重建 source，完整文件比较通过。
- 16:11:56 在新建临时根目录把 source 改名为 gone，archive.rpc 写入单行 trap，codex 链接到上述修订版程序。执行 `env -i HOME="$p/source" CODEX_HOME="$p/source" "$p/codex" app-server </dev/null`，p 为该根目录。预期并实测退出 1。另用 test -f、wc -c 和 test ! -e 读回根目录 started 存在且为 0 字节，source 仍不存在，清理成功。故障注入不计入三轮首帧。

根目录 pnpm check:rust（16:11:56–16:12:03）、pnpm build:rust（16:12:03–16:12:04）及 `RUST_TEST_THREADS=1 pnpm test:rust`（16:12:04–16:13:15，约 71 秒）均一次退出 0。默认回归 277 通过、0 失败、122 忽略，六个零测试目标同首版，提交前专项另 1 通过。archive 29 项通过，14.58 秒，未开启计时。三份产物摘要复核一致。首版首次执行至本次 Rust 检查全部通过约 723 秒。pnpm check:repo 沿用首版遗留目录隔离与恢复方式，5417 个链接及格式检查通过。
<a id="archive-main-123"></a>

### 2026-12-30 合入 #123 后复验

基线 `0f8b660a567ac033c48918b7a8094240a7209efa` 与已审 `575abaa76a933791488ca4e85532074bdefa7857` 整合，crates 树 `ec9e5d220778ae6419a17a455b7f71098a7332bc`。archive 驱动、宿主源码和断言不变。[归档入口](../../../crates/macaron-app-server/src/in_process/archive/execution.rs)在存在 setup.json 时才把备份交给正式配置。archive 使用 local.json 调用 backup::publish，临时写 setup.json 只验证离线拒绝。[正式备份](../../../crates/macaron-runtime/src/backup/formal.rs)的 projects 传 check=None，sync 才传 Some(check)。#123 的[已存原图授权与读取](../../../crates/macaron-runtime/src/backup/formal/uploads.rs)需要此同步上下文。此次回归核对合入后的 CLI 行为，不据此重判 [实测](SYN-01-VERIFICATION.md#union-local)。

沿用首版环境、命令、隔离及计时口径。CLI、archive、测试宿主 SHA-256 依次为 `8f919a4c3113a632644a74f98ef295e04e040743c9fd15161458c2e8952e8bcb`、`bfece871d8692fea4ee3a19f6d00412026f439a6c1c7682372c450bef7a8cdb3`、`6f84f3e64d855775233cecfcd3a80870280c711334b8bced8d502fd4b58f22c1`。16:17:13–16:17:35 CST 预编译 22.13 秒，零测试。三轮 Cargo 准备 1.90、0.70、0.52 秒，第一轮测试内编译宿主一次 281.756 毫秒。

| 时段 CST          | 测试耗时 | 通过 / 失败 / 忽略 / 过滤 | 首帧超时 / 观测启动 | 每轮首次 / 全轮中位 / 其余最大（毫秒） |
| ----------------- | -------: | ------------------------: | ------------------: | -------------------------------------: |
| 16:17:35–16:17:59 | 19.48 秒 |            29 / 0 / 0 / 0 |              0 / 87 |             1399.432 / 13.235 / 43.513 |
| 16:17:59–16:18:18 | 17.92 秒 |            29 / 0 / 0 / 0 |              0 / 87 |              828.092 / 13.039 / 63.757 |
| 16:18:18–16:18:35 | 16.49 秒 |            29 / 0 / 0 / 0 |              0 / 87 |              866.261 / 12.798 / 24.164 |

三轮退出 0，首次通过约 24 秒，三轮墙钟约 60 秒，无重试。只有第一轮第一次为新程序冷启。三轮首次宿主入口标记至首帧分别为 0.147、0.128、0.130 毫秒。每轮 49 个临时根目录，28 项调用宿主，未调用项仍为 damage::unknown_package_is_never_imported_or_rewritten。261 个独立 PID 各匹配一次首帧，观测超时率 0%，结束后均不在进程表，目录和计时文件已清理。无同版并发对照。

三轮离线拒绝用例均只有断源前一次启动，断源后未产生根目录标记。16:18:45 按[修订版故障注入](#archive-trap)主动触发本轮宿主，退出 1，独立读回根目录 started 为 0 字节，source 仍不存在，临时目录已清理。

根目录 pnpm check:rust（16:18:45–16:18:58）、pnpm build:rust（16:18:58–16:19:01）和 `RUST_TEST_THREADS=1 pnpm test:rust`（16:19:01–16:23:51，290 秒）均一次退出 0。首次执行 archive 到专项结束约 376 秒。按进程统计默认回归 277 通过、0 失败、125 忽略，六个零测试目标同首版。archive 29 通过，14.17 秒，未开启计时，提交前专项另 1 通过。三份摘要复核一致。未重跑 #123 官方宿主专项，保留原业务状态与索引。pnpm check:repo 沿用首版目录隔离和恢复方式，链接及格式检查通过。

<a id="local-1231"></a>

## Local 定向验证共用条件 2026-12-31

macOS 26.5.1 arm64，Node v24.24.0、pnpm 12.15.0、rustc 1.99.1。隔离 CODEX_HOME、合成会话与临时存储，RUST_TEST_THREADS=1，原生恢复使用 Codex 0.180.0 和回环模型服务。基线 a3b8fe1bf27c2019971807d8b375358a94b0198e，以下摘要取自 `git diff -- crates | shasum -a 256`。

- Release 定向验证的差异摘要为 `76374fe601ee8012bd5c8a4a69be032f9801f4a069a344bbd735901667bb00ec`。根目录执行下列命令，10 项均通过。包括[归档整合记录](SYN-02-VERIFICATION.md#archive-main-135)涉及的 initial_masked_and_revoked 和 initial_unknown_before_receive，仅确认两例当前结果，未重跑完整 initial 和 recent 组合。

```sh
pnpm test:extended restart::restart single::single_pack_versions initial::initial_missing_and_restore initial::sync_increment_source_changed initial::sync_increment_stale cross_project::archived_sources cross_project::both_devices initial::initial_archive_verified_backup initial::initial_masked_and_revoked initial::initial_unknown_before_receive
```

- Debug 在上述版本新增 Local 交错发布测试，差异摘要为 `1e57ee2c5d533a95cdc56b70542cc9a42eda4f463b88597b56cbb9b8a92d977f`。根目录 `pnpm check:rust` 与 `pnpm test:rust` 均退出 0。按 test result 行汇总含子进程共 295 通过、0 失败、172 忽略，6 个目标零测试。忽略项不计作通过。

<a id="local-entry-1231"></a>

## Local 正式入口验证 2026-12-31

沿用[定向验证环境](#local-1231)与基线，`git diff -- crates | shasum -a 256` 为 `8e23a56794a6941672707b39adce51df9f23b3626f3faeaed4cd07ed581b452e`。仅对比隔离的合成环境。静态调用链检查与相邻路径对照均不作缺失功能的通过证据。

根目录执行以下 Release 专项，11 项通过。

```sh
pnpm test:extended initial::initial_archive initial::initial_archive_append initial::initial_archive_new_peer_member initial::initial_archive_new_local_backup initial::sync_title_archive_named initial::sync_title_archive_renamed initial::archived_target_on_uncertain_change initial::initial_archive_verified_backup initial::initial_join_publication_probe scope::movement::verify_linked_native_move cross_project::both_devices
```

加入 Sync RPC 锁内拒绝和释放后成功的对照后，差异摘要为 `8e0904b48c7d9ea20ab7d8978fe9d0393bb6fed76ea111497e8e6626cd88ec13`。根目录执行 `pnpm test:extended initial::initial_archive_verified_backup initial::archived_target_on_uncertain_change`，两例均通过，与上列用例重叠。另在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- --ignored --exact initial::initial_archive_verified_backup`，Debug 通过 1 项，过滤 157 项。根目录 `pnpm check:rust`、`pnpm test:rust` 退出 0。常规测试按 test result 行含子进程合计 295 通过、0 失败、173 忽略、6 个零测试目标。
