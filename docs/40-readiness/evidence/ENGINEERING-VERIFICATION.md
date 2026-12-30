# 工程验证记录

<a id="archive-fixed-host"></a>

## 2026-12-30 archive 固定合成宿主与逐例隔离

REQ=NONE，macOS CLI 工程验证。预期同一 archive 测试构建只编译一次[固定程序](../../../crates/macaron-cli/tests/archive/host.rs)，每次采集独立启动，保留双扫描、拒绝与断源路径、15 秒逐帧等待及回收逻辑。连续三轮全部通过。范围见[总体设计](../../30-designs/DESIGN.md#archive-host)和[适用范围](../CURRENT-READINESS.md#工程验证适用范围)。

### 构建与复核方法

基线 `c0e6830e8fafa9456ee4d0dbc6d355dee93075cf`，被测 crates 树 `1f883b10634250c328df880f4ff47921110cefe5`。macOS 26.5.1 arm64，rustc 1.99.1、Node 24.24.0、pnpm 12.15.0。SHA-256 读回如下。

| 产物 | SHA-256 |
|---|---|
| macaron | `0c5c550ad723bb0955b48f40aac19e26ef93981af09a773712818846cdc5c06f` |
| archive-04d5edfc1a31b839 | `d8082a257feb9c8ca089d5c3f8e5a8781e029339aa091f1579448fdbdc2422c6` |
| 测试宿主 codex | `81aec761d31252ba7189f443185b20406faf51d240e5168d1db0049d468e7c72` |

全程本线 Rust 串行，设置 `RUST_TEST_THREADS=1` 和临时 CODEX_HOME。以下时刻均为 CST。在 crates 于 15:59:45–16:00:57 执行 `cargo test --locked -p macaron-cli --test archive --no-run`，退出 0，Cargo 报 1 分 11 秒，零测试。随后逐轮使用新的 TMPDIR 与 CODEX_HOME，执行 `MACARON_ARCHIVE_TIMING=1 cargo test --locked -p macaron-cli --test archive -- --nocapture`。三轮 Cargo 准备分别为 1.03、0.95、1.25 秒。第一轮用例内编译宿主 960.18 毫秒，已计入测试耗时，后两轮未再编译。

### 连续三轮

| 时段 | 测试耗时 | 通过 / 失败 / 忽略 / 过滤 | 首帧超时 / 观测启动 | 每轮首次 / 全轮中位 / 其余最大（毫秒） |
|---|---:|---:|---:|---:|
| 16:01:12–16:01:53 | 21.84 秒 | 29 / 0 / 0 / 0 | 0 / 87 | 3150.976 / 12.928 / 61.339 |
| 16:01:53–16:02:21 | 26.99 秒 | 29 / 0 / 0 / 0 | 0 / 87 | 13979.805 / 10.502 / 20.648 |
| 16:02:21–16:02:39 | 16.09 秒 | 29 / 0 / 0 / 0 | 0 / 87 | 2617.406 / 10.656 / 57.021 |

三个命令均退出 0。首条测试命令至首次通过约 41 秒，至三轮结束约 87 秒，含 Cargo 准备及测试进程进入用例前的等待，无重试。仅首轮第一次为新编译宿主首启，无法控制系统缓存。每轮首次均为 damage::corrupt_index_and_segment，从 CLI 调用标记到宿主写出并刷新首帧，包含 CLI 开销。宿主入口标记到写出首帧分别为 0.167、1.274、0.133 毫秒。第二轮首次长等待主要发生在入口标记前。未测 Provider 实际接收时刻或系统扫描，不能将 CLI 总耗时直接认作超时。

逐轮按临时根目录读取同级 .timing 文件，以 home 行关联测试名，start 行核对独立 PID，frame 行匹配同一 PID 并减去最近 cli 时间。每轮 49 个临时根目录对应 29 项，28 项启动宿主，[unknown_package_is_never_imported_or_rewritten](../../../crates/macaron-cli/tests/archive/damage.rs) 未启动。前置拒绝不计启动。三轮共 261 个不同 PID，261 个首帧，观测超时 0%。计时不覆盖未进入宿主的进程创建失败，本次未见用例失败或首帧缺失。结束后反查 PID 均不存在，各轮目录仅余计时文件，汇总后清理。

### 等价性与限制

- 对照基线差异，原测试名、断言及[双向扫描样本](../../../crates/macaron-cli/tests/archive.rs)保留。方法顺序仍按请求原文检查，initialized 无响应，其他应答从 id 0 递增。每次重新打开本例输入。[时间变更用例](../../../crates/macaron-cli/tests/archive/saving.rs)只替换 updatedAt，独立读回快照 ID 及完整文件内容不变。
- [离线用例](../../../crates/macaron-cli/tests/archive/offline.rs)保留误启动写标记并退出、两次 thread/list 的 archived 顺序、thread/read 参数、成功与拒绝应答及额外请求检测。JSON 和终端路径均读回六条请求，核对原存储和计数。未改 Provider、产品、CI 或提交规则。
- [先前隔离原型](../../80-lessons/ARCHIVE-HOST.md#隔离原型)与本次同基线、同单线程用例集，但驱动、负载和时段不同。原型数据不并入本轮。无同版并发对照，未验证 Linux、Windows、官方服务或长期超时率。

### 提交检查

根目录 pnpm check:rust（16:02:51–16:03:34）和 pnpm build:rust（16:03:34–16:03:37）退出 0。

16:03:37–16:08:55，`RUST_TEST_THREADS=1 pnpm test:rust` 一次退出 0，墙钟约 318 秒。默认回归按进程汇总 277 通过、0 失败、122 忽略，CLI main、Web Server lib 和四个 Doc-tests 零测试。提交前专项 access::search_crosses_100_once_per_page_and_rechecks_grant 另 1 通过。archive 29 项通过，21.53 秒，未开启计时，不加入前三轮。结束后 CLI、archive、宿主三份摘要与表中一致。首条 archive 命令到提交前专项结束约 463 秒，含检查间隔，未重试。

补入历史引用后 pnpm check:repo 报错，修正第 15 轮锚点后复查通过，5414 个本地链接及格式核对通过。沿用 [QRY 第 15 轮](QRY-04-VERIFICATION.md#record-locator)做法，仅检查期间临时改名隔离 packages/macaron-app 内的忽略产物目录，退出即恢复并回读 dist 和 node_modules。相对基线按新增或修改非空行计，生产 0，测试 208，低于估算 142 行。文档另计。
