# 工程验证记录

<a id="archive-fixed-host"></a>

## archive 固定合成宿主与逐例隔离 2026-12-30

REQ=NONE，macOS CLI 工程验证。预期同一 archive 测试构建只编译一次[固定程序](../../../crates/macaron-cli/tests/archive/host.rs)，每次采集独立启动，保留双扫描、拒绝与断源路径、15 秒逐帧等待及回收逻辑。范围见[总体设计](../../30-designs/DESIGN.md#archive-host)和[适用范围](../CURRENT-READINESS.md#工程验证适用范围)。

### 构建与复核方法

基线 `c0e6830e8fafa9456ee4d0dbc6d355dee93075cf`，被测 crates 树 `1f883b10634250c328df880f4ff47921110cefe5`。macOS 26.5.1 arm64，rustc 1.99.1、Node 24.24.0、pnpm 12.15.0。SHA-256 读回如下。

| 产物 | SHA-256 |
|---|---|
| macaron | `0c5c550ad723bb0955b48f40aac19e26ef93981af09a773712818846cdc5c06f` |
| archive-04d5edfc1a31b839 | `d8082a257feb9c8ca089d5c3f8e5a8781e029339aa091f1579448fdbdc2422c6` |
| 测试宿主 codex | `81aec761d31252ba7189f443185b20406faf51d240e5168d1db0049d468e7c72` |

全程本线 Rust 串行，设置 `RUST_TEST_THREADS=1` 和临时 CODEX_HOME。以下时刻均为 CST。在 crates 于 15:59:45–16:00:57 执行 `cargo test --locked -p macaron-cli --test archive --no-run`，退出 0，Cargo 报 1 分 11 秒，零测试。随后逐轮使用新的 TMPDIR 与 CODEX_HOME，执行 `MACARON_ARCHIVE_TIMING=1 cargo test --locked -p macaron-cli --test archive -- --nocapture`。三轮 Cargo 准备分别为 1.03、0.95、1.25 秒。第一轮用例内编译宿主 960.18 毫秒，已计入测试耗时，后两轮未再编译。

### 等价性与限制

- 对照基线差异，原测试名、断言及[双向扫描样本](../../../crates/macaron-cli/tests/archive.rs)保留。方法顺序仍按请求原文检查，initialized 无响应，其他应答从 id 0 递增。每次重新打开本例输入。[时间变更用例](../../../crates/macaron-cli/tests/archive/saving.rs)只替换 updatedAt，独立读回快照 ID 及完整文件内容不变。
- [离线用例](../../../crates/macaron-cli/tests/archive/offline.rs)保留误启动写标记并退出、两次 thread/list 的 archived 顺序、thread/read 参数、成功与拒绝应答及额外请求检测。JSON 和终端路径均读回六条请求，核对原存储和计数。未改 Provider、产品、CI 或提交规则。
- [先前隔离原型](../../80-lessons/ARCHIVE-HOST.md#隔离原型)与本次同基线、同单线程用例集，但驱动、负载和时段不同。原型数据不并入本轮。无同版并发对照，未验证 Linux、Windows、官方服务或长期超时率。

<a id="archive-trap"></a>

### 断源陷阱修订及修订版三轮

首次静态自审覆盖 `c0e6830` 到 `bfd3a86`。P2 指出原脚本和首版 Rust 陷阱均尝试在已移走的 source 下写 started，无法保证误启动会留下根目录标记。修订仅将写入位置改为断言检查的本例根目录。

同日同环境，crates 树 `3eb02fdcbe4b32bb500b0c34021db10067814ead`，CLI 摘要不变，archive 和固定程序 SHA-256 分别为 `6b529b73baadd16a8630d5891045b76c2429af1ee7be24f711b984eeddd70abc`、`1e188df5c47b42a4899d7a11f006c94c59318fa6e83c66edfc0a2c6ed4591aa4`。沿用上文全部命令、隔离和计时口径。16:10:43–16:10:48 预编译 4.46 秒，零测试。三轮 Cargo 准备 0.43、0.84、2.04 秒，第一轮测试内编译新宿主一次 183.66 毫秒。

| 时段 CST | 测试耗时 | 通过 / 失败 / 忽略 / 过滤 | 首帧超时 / 观测启动 | 每轮首次 / 全轮中位 / 其余最大（毫秒） |
|---|---:|---:|---:|---:|
| 16:10:48–16:11:07 | 16.11 秒 | 29 / 0 / 0 / 0 | 0 / 87 | 1568.352 / 10.424 / 23.632 |
| 16:11:07–16:11:23 | 15.52 秒 | 29 / 0 / 0 / 0 | 0 / 87 | 669.744 / 10.496 / 107.464 |
| 16:11:23–16:11:42 | 16.49 秒 | 29 / 0 / 0 / 0 | 0 / 87 | 710.437 / 10.704 / 98.629 |

三轮均退出 0。首次通过约 19 秒，连续三轮墙钟约 54 秒，未重试。从首版首次执行到修订版三轮结束约 630 秒，含首版检查、自审和修订。每轮首次入口标记至首帧 0.147、0.093、0.100 毫秒。仍为每轮 49 个临时根目录、28 项调用宿主，未启动项同首版。261 个不同 PID 全部匹配首帧，观测超时率 0%，结束后无对应在运行进程，已清理计时文件及临时根目录。

- 正常路径逐轮核对 offline::offline_denials_are_indistinguishable 均通过，各只记录一次备份启动及首帧，之后移走 source，离线允许和拒绝均未产生 started 或重建 source，完整文件比较通过。
- 16:11:56 在新建临时根目录把 source 改名为 gone，archive.rpc 写入单行 trap，codex 链接到上述修订版程序。执行 `env -i HOME="$p/source" CODEX_HOME="$p/source" "$p/codex" app-server </dev/null`，p 为该根目录。预期并实测退出 1。另用 test -f、wc -c 和 test ! -e 读回根目录 started 存在且为 0 字节，source 仍不存在，清理成功。故障注入不计入三轮首帧。

根目录 pnpm check:rust（16:11:56–16:12:03）、pnpm build:rust（16:12:03–16:12:04）及 `RUST_TEST_THREADS=1 pnpm test:rust`（16:12:04–16:13:15，约 71 秒）均一次退出 0。默认回归 277 通过、0 失败、122 忽略，六个零测试目标同首版，提交前专项另 1 通过。archive 29 项通过，14.58 秒，未开启计时。三份产物摘要复核一致。首版首次执行至本次 Rust 检查全部通过约 723 秒。pnpm check:repo 沿用首版遗留目录隔离与恢复方式，5417 个链接及格式检查通过。
<a id="archive-main-123"></a>

### 2026-12-30 合入 #123 后复验

基线 `0f8b660a567ac033c48918b7a8094240a7209efa` 与已审 `575abaa76a933791488ca4e85532074bdefa7857` 整合，crates 树 `ec9e5d220778ae6419a17a455b7f71098a7332bc`。archive 驱动、宿主源码和断言不变。[归档入口](../../../crates/macaron-app-server/src/in_process/archive/execution.rs)在存在 setup.json 时才把备份交给正式配置。archive 使用 local.json 调用 backup::publish，临时写 setup.json 只验证离线拒绝。[正式备份](../../../crates/macaron-core/src/backup/formal.rs)的 projects 传 check=None，sync 才传 Some(check)。#123 的[已存原图授权与读取](../../../crates/macaron-core/src/backup/formal/uploads.rs)需要此同步上下文。此次回归核对合入后的 CLI 行为，不据此重判 [实测](SYN-01-VERIFICATION.md#union-local)。

沿用首版环境、命令、隔离及计时口径。CLI、archive、测试宿主 SHA-256 依次为 `8f919a4c3113a632644a74f98ef295e04e040743c9fd15161458c2e8952e8bcb`、`bfece871d8692fea4ee3a19f6d00412026f439a6c1c7682372c450bef7a8cdb3`、`6f84f3e64d855775233cecfcd3a80870280c711334b8bced8d502fd4b58f22c1`。16:17:13–16:17:35 CST 预编译 22.13 秒，零测试。三轮 Cargo 准备 1.90、0.70、0.52 秒，第一轮测试内编译宿主一次 281.756 毫秒。

| 时段 CST | 测试耗时 | 通过 / 失败 / 忽略 / 过滤 | 首帧超时 / 观测启动 | 每轮首次 / 全轮中位 / 其余最大（毫秒） |
|---|---:|---:|---:|---:|
| 16:17:35–16:17:59 | 19.48 秒 | 29 / 0 / 0 / 0 | 0 / 87 | 1399.432 / 13.235 / 43.513 |
| 16:17:59–16:18:18 | 17.92 秒 | 29 / 0 / 0 / 0 | 0 / 87 | 828.092 / 13.039 / 63.757 |
| 16:18:18–16:18:35 | 16.49 秒 | 29 / 0 / 0 / 0 | 0 / 87 | 866.261 / 12.798 / 24.164 |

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
