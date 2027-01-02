# AUT-02 无人值守任务结果验收证据

[归档规则](../../00-governance/VERIFICATION-RULES.md#验收证据归档) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-aut-02-01"></a>

## AUT-02-01 独立执行

[需求断言](../../10-requirements/REQ-AUTOMATION.md#aut-02-01) · [分册状态](../READINESS-AUTOMATION.md#aut-02-01) · [TEST-32](../READINESS-AUTOMATION.md#test-32)

### 验证条件

- 2027-01-02，macOS 26.5.1 arm64，Node 24.19.0、pnpm 12.15.0、Rust 1.99.1、Codex CLI 0.180.0。需求及正式 CLI 基线 ff1cf59b8fd9afb60d7fc9dc73d79b564d0bed76（整合 #175 写任务锁）。[Skill](../../../plugins/macaron-session-sync/skills/session-sync/SKILL.md#unattended-sync)、[宿主驱动](../../../scripts/tests/plugin.mjs)、[用例](../../../crates/macaron/tests/sync/initial.rs) 的 Git blob 依次为 b20b773e15294b04742cfa4f5695963f006343b8、8450e83c0b05afadbd932316c962114cfbfbe4c9、e464847a7cdf5397c6558dc93da3955a0a3cb4fd。生产新增 47 行，测试新增 161 行、删除 16 行。
- 暂缓和撤权各自从空库准备，每例三套独立 HOME、CODEX_HOME、合成项目与随机回环端口，共用隔离明文 Local 库。A 发布，B 绑定并授权 A，手动确认初始化、接收与原文发布。固定 B 的账户、目录、数据集、设备、项目同步 ID 和来源 A 后再授权 C。测试期间不启动 Macaron App 或 Web。
- LA03_CODEX 指向官方独立程序。进入 crates，执行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron --test projects -- --include-ignored --exact git::concurrent_writers data_rpc::independent data_rpc::binding_contention data_rpc::setup_lock_failure initial::unattended_access initial::unattended_plugin initial::unattended_plugin_revoked`。每次触发由 Codex exec 临时会话加载本机测试市场安装的正式插件，回环模型固定发出一次工具调用，执行 Skill 的两个代码块。核对注入指令和宿主收到的工具输出，分开判断宿主退出与 CLI 退出。整合后宿主 2 项、写任务竞争与访问保护回归 5 项均通过，227 过滤，退出 0。补强断言时曾预期暂缓覆盖最近任务而失败，按[摘要写入规则](../../../crates/macaron-runtime/src/config/recent.rs)修正为保留原摘要后复验。
- 整合后复跑根目录 `ENT_HOST=$LA03_CODEX node scripts/tests/plugin.mjs` 的 TEST-01、TEST-38 通过。整合后复跑 `pnpm run check:rust`、`pnpm run build:rust`、`RUST_TEST_THREADS=1 pnpm run test:rust` 退出 0，361 通过、0 失败、247 忽略，另有提交前搜索专项 1 通过。macaron 主程序、macaron_web_server 单测与六个 Doc-tests 均为零。串行套件忽略的两个宿主用例已另跑。无 TS 变更。证据表去除重复场景编号后 `pnpm check:repo` 通过。

### 验证结果

| 场景与断言 | 主测层 | 预期 | 实测与独立读回 | 判定 | 脱敏证据定位 |
| --- | --- | --- | --- | --- | --- |
| 账户不符 | 宿主 | 探测前停止 | 注入另一 UID，退出 78，无版本输出或同步结果，配置与存储不变 | 符合 | unattended_plugin / mismatch |
| 授权增加 | 宿主 | 只执行原项目与 A | 退出 0，schemaVersion 1，success=true，projectId 与来源符合，published 和 changed 均为 false。重开 status --offline 确认 sync 成功且 lastSyncAt 更新。snapshotId 与重新打开的 B 分支目录末版一致 | 符合 | unattended_plugin / reused |
| 新增会话 | 宿主 | 不代答原文发布 | 退出 1，schemaVersion 1，success=false，来源仍只有 A，published=false，有待办。重开后 lastResult 和 lastSyncAt 保留上次结果 | 符合 | unattended_plugin / pending |
| 撤销 A | 宿主 | 禁止写入或改选 C | 独立样本未新增会话。先复用成功，重开 lastResult.pending 为空数组。仅撤销 A，触发前后 device list 均只授权 C。同一任务退出 1，schemaVersion 1，success=false，无 data 或 confirmations。执行前后 Macaron 配置未变 | 符合 | unattended_plugin_revoked / revoke-device |

两例共六次触发，每次对照全库文件和 B 引用指向的目录摘要、末版，均未变。撤权时逐字核对 CLI 通用错误「未核实初始化或同步状态，请检查授权、来源和本机状态，结果未知时先查批次。」该提示不独立标识撤权。通过同一任务成功后仅撤销来源授权的对照，排除先前待确认造成的退出 1。若改选 C 并返回业务范围，要求无 data 的断言将失败。

### 限制与未覆盖范围

开发已实现，已有实测，正式验收未判定。宿主直接触发，未创建用户计划。未验证 Codex Automations 定时触发、真实模型自主选参、持久任务会话持续新增、图形入口开关过程、执行中并发换权、其他平台和后端。结果对照依赖宿主提供可信且稳定的任务字段。新遮盖版发布另见 [AUT-03-02](../READINESS-AUTOMATION.md#aut-03-02)。

<a id="evidence-aut-02-02"></a>

## AUT-02-02 无人值守待确认

[需求断言](../../10-requirements/REQ-AUTOMATION.md#aut-02-02) · [分册状态](../READINESS-AUTOMATION.md#aut-02-02) · [TEST-33](../READINESS-AUTOMATION.md#test-33)

### 验证条件

- 2027-01-02，macOS 26.5.1 arm64、Node 24.19.0、pnpm 12.15.0、Rust 1.99.1、Codex CLI 0.180.0。基线与需求版本 a4b26d41885cade8d459785e68405ded5591ffb5，加本轮 [CLI](../../../crates/macaron-cli/src/sources.rs) 和 [projects 用例](../../../crates/macaron/tests/sync/candidates.rs)，Git blob 分别为 a531c16c1eddeb6a54a90d0d1f2722175516b89e 和 7725a9ad358602f98a7289dd1a5e65387aa1a0af。
- 每台合成设备独立 HOME 与 CODEX_HOME，明文 Local 临时库，回环动态端口。空目标收到一条多版本分叉与一条同版会话。LA03_CODEX 指向上述测试二进制，临时 CODEX_HOME 下进入 crates 执行 `RUST_TEST_THREADS=1 cargo test -p macaron --test projects candidates::independent_sync -- --ignored --exact`，最终 1 通过、215 过滤，退出 0。初版把存储当作配置目录检查，因缺 setup.json 失败一次，改用存储文件对照后通过，加 macOS 沙箱后再通过。
- 两次正式 `sync --non-interactive --json` 均保持 stdin 管道打开且不送数据，30 秒超时即杀进程并判失败。macOS sandbox-exec 禁止执行 /usr/bin/open。分派从 [sync](../../../crates/macaron-cli/src/dispatch.rs) 直接返回，未调用 setup 的凭证页面回调。

### 验证结果

| 场景与断言 | 主测或补证层、环境 | 预期 | 实测与独立读回 | 判定 | 脱敏证据定位 |
| --- | --- | --- | --- | --- | --- |
| 两条待确认 | macOS CLI | 不代选主版本或授权接收 | 限时内退出 1，stderr 空，schemaVersion=1、success=false，data.pending 两个不同逻辑 ID 均 deferred，无 confirmations。配置文件摘要和存储字节不变，新进程 status --offline 无远端观察或共同记录 | 通过 | independent_sync 首次 unattended |
| 已授权项与分叉并存 | macOS CLI | 单独核实成功项，分叉保持暂缓 | 手动 defer 分叉并确认独立 restore。第二次无人值守限时内退出 1，stderr 空，仅一条待办。独立项 unchangedVerified 且目标 ID 不变，分叉无目标，创建回执仍一份，存储字节不变。重启查回原来源和版本，两条未核实，未推进共同记录 | 通过 | independent_sync 第二次 unattended 与 status |
| 当前决定重试 | CLI 与原生 RPC | 只引入本轮所选版本，不重复创建 | 重新获取问题后按来源确认。多来源尚无共同发布，退出 1。再次启动不再询问选主，两个目标 ID 稳定，创建回执两份。分别 thread/read、thread/resume 续聊，独立上下文只含同版样本，另一目标只含所选分叉 | 通过 | independent_sync 的 adopted、retry 与合成服务读回 |

### 限制与未覆盖范围

开发验证限 macOS CLI。未运行真实 Automations 调度或桌面 UI 监测，未逐类实测发布、归档等全部确认。已有主线分叉及 [DEL-03-03](../READINESS-DELETION.md#del-03-03) 删除与非追加修改冲突待联验。执行账户拒绝、通知、其他平台及正式验收未判定。

### 工程检查

根目录 pnpm run check:rust、pnpm run build:rust、RUST_TEST_THREADS=1 pnpm run test:rust 均退出 0。工作区 355 通过、0 失败、230 忽略，含 sources::unattended_decisions 对初始化、未知问题和无问题成功结果的对照。macaron 主程序与 macaron_web_server 库单测为零，六个库文档测试均为零。另执行提交前专项 access::search_crosses_100_once_per_page_and_rechecks_grant，1 通过。其余忽略项除上文专项未补跑。pnpm check:repo 首次发现证据表场景号重复，保留统一入口后通过。无 TypeScript 改动。CLI 文件新增 66 行（含单测 27 行），集成用例文件新增 102 行（含格式调整）。

首轮静态自审覆盖基线至 179e3cc，发现归档和解档问题以 subject 表示逻辑会话，宿主待办缺 threadId。修正后仅在 archiveConfirmation 时读取该字段。补充同一单测的归档对照，重新执行上述 Rust 检查、构建、工作区与提交前专项，数量、零测试和结果一致。独立分叉专项再通过 1 项，耗时 7.81 秒。归档补证限输出转换。

### 首轮独审返修与移动交接复验

2027-01-02，沿用上述环境。首轮独审版本 f9ed291756366295b31f686c6c0a630c7fa6457f 未从单条移动续写结果提取逻辑会话 ID。修正后仅在 restore 问题对应单行且行内有 from 和 to 项目标识时补取。被测版本为该提交加下列 Git blob，覆盖此前版本对应文件。

- [CLI](../../../crates/macaron-cli/src/sources.rs) ed84e7e7cebf5e7f699e6587db1776816ed4641f
- [分叉与共用进程检查](../../../crates/macaron/tests/sync/candidates.rs) 5e7223a4f557dfd04de5ca856d4ed2db474db39b
- [移动交接](../../../crates/macaron/tests/sync/initial/movement.rs) 62de01d89581da0f55d57747d0128f3de2bf7e4b

TEST-33 使用合成设备分别移动项目与追加历史。首次把多个过滤项放在 Cargo 分隔符前，参数被拒，未执行测试。改在 crates 运行 `RUST_TEST_THREADS=1 cargo test -p macaron --test projects -- --ignored --exact initial::movement::moved_append_original initial::movement::moved_append_two candidates::independent_sync`，退出 0，3 通过、213 过滤，26.22 秒。分叉样本复核上表全部断言。

| 场景与断言 | 主测层 | 预期 | 实测与独立读回 | 判定 | 证据定位 |
| --- | --- | --- | --- | --- | --- |
| 单条移动续写 | macOS CLI | 暂缓指向逻辑会话 | restore 待办的 threadId 和唯一结果行均为原逻辑 ID。手动重新取题确认后退出 0，新增一份创建回执，后继 ID 与原目标不同，重启复用 | 通过 | moved_append_original |
| 两条移动续写 | macOS CLI | 批量问题不指向第一条 | 保留两行结果，唯一 restoreProjects 待办无 threadId。手动确认后退出 0，新增两份创建回执，重试分别复用不同目标 | 通过 | moved_append_two |

两种无人值守调用均在上述 30 秒限制内退出 1，success=false，decision=deferred，无 confirmations，不推进基线。所有结果均未准备目标且无目标 ID。对照 Local 存储字节、恢复记录及目录映射均未变。通过新连接 thread/read 复核首个原目标的 ID、项目、工作目录和轮次不变。批量第二条另在手动确认后核验后继及续聊。正式验收范围与上述限制不变。

返修版根目录复跑 pnpm check:repo、pnpm run check:rust、pnpm run build:rust、RUST_TEST_THREADS=1 pnpm run test:rust 均通过，工作区 355 通过、230 忽略、0 失败，零测试目标同上，另有提交前专项 1 通过。相对 main 的 CLI 文件新增 76 行（含单测 27 行），集成测试文件合计新增 131 行。

<a id="evidence-aut-02-03"></a>

## AUT-02-03 并发写入同一目标时后到任务返回忙碌

[需求断言](../../10-requirements/REQ-AUTOMATION.md#aut-02-03) · [分册状态](../READINESS-AUTOMATION.md#aut-02-03) · [TEST-31](../READINESS-ENTRY.md#test-31)

### 验证条件

- 2027-01-02，macOS 26.5.1 arm64，Node 24.19.0、pnpm 12.15.0、Rust 1.99.1、Codex CLI 0.180.0、Git 2.50.1。基线与需求版本 `f08af448c8c5deb42617e7497565fb9f8245054b`，被测 crates 树 `196911586e94c8f9bc5f5b96d4145da9d4d8bade`。相对主线生产 +231/−2，测试 +334/−7，增量包含独审要求的绑定、配置 RPC 和锁故障回归。
- 每个样本隔离 HOME、CODEX_HOME、仓库与环回端口，使用官方 App Server RPC 建立合成项目和会话。A 与 B 分别绑定同一临时 Git 裸库，C 使用 Local。父进程启动 CLI 分派子进程，在 A 首次连接 Codex 前以管道暂停，放行后调用正式连接器。B 另起进程，C 仅在竞争阶段共用 A 的 CODEX_HOME。
- 在 crates 下设 LA03_CODEX 指向上述测试程序，RUST_TEST_THREADS=1，运行 `cargo test --locked -p macaron --test projects -- --include-ignored --exact git::concurrent_writers data_rpc::independent data_rpc::binding_contention data_rpc::setup_lock_failure initial::unattended_access`，退出 0，5 通过、227 过滤。包含新主线 AUT-02-04 的访问限制回归。
- 初始同库反例 code 为空，首次 RPC 自审发现错误项目可见 BUSY 和 CLI 版本字段。原 RPC 样本曾在清理时报 DirectoryNotEmpty，原版复跑通过。独审返修前，持锁时绑定确认错误地退出 0，注入任务锁 PermissionDenied 时响应缺少 data.code，两个新增反例均失败。整合期间默认回归也命中后一反例。

### 验证结果

| 场景与断言 | 主测或补证层、环境 | 预期 | 实测与独立读回 | 判定 | 脱敏证据定位 |
| --- | --- | --- | --- | --- | --- |
| 同库及切换竞争 | CLI，Git | 先到任务独占，不切换目标 | B 非交互 restore、A 重复确认 backup、A 切换 Local 均退出 1，schemaVersion=1、success=false、code=BUSY，无问题，published 和 baselineAdvanced 为 false。B 无恢复意图，Git main 未动，A 最终仍向原库发布 | 通过 | [并发进程](../../../crates/macaron/tests/projects/git.rs) concurrent_writers |
| 异库共用与独立宿主 | CLI，Local | 只拒绝重叠目标 | C 共用宿主时非交互 sync 返回同一忙碌结果，Local 存储逐文件不变。换回独立宿主，在 A 放行前确认备份成功，存储已变化 | 通过 | concurrent_writers 的 untouched、before |
| 持锁进程中止、释放及远端复核 | CLI，Git | 无残锁，只发布一次，重试读取真实远端 | 杀掉首个持锁进程并等待退出，相同命令可再次进入。放行后 main 只增加一次提交，A 设备引用一份、版本 1。暂移裸库后原确认退出 1，无快照 ID，恢复裸库重试退出 0、changed=false，main 不变 | 通过 | concurrent_writers 的 first、offline、replay |
| 目标只生效一次 | CLI 与原生 RPC | 恢复重试复用目标 | B 不再忙碌，按 A 发布的快照和映射确认恢复两次。第二次 reused=true、目标 ID 相同，Macaron 创建回执仅一份且 ID 一致，重连 thread/read 核实项目，Git main 未变 | 通过 | concurrent_writers 的 created、target |
| 任务锁竞争不消费确认 | Local 数据 RPC | 忙碌无副作用，原确认可重新核实 | 直接持有同一 Runtime 任务锁，错误项目和替换目标后已失效的连接均按协议拒绝，不泄露 BUSY。已授权连接 Backup 和 Confirm 均返回 BUSY，Backup 结果无 CLI 的 schemaVersion，目标文件未变。释放后原连接可重新备份、取消及提交原确认，读回快照 | 通过 | [数据会话](../../../crates/macaron/tests/projects/data_rpc.rs) independent |
| 绑定提案、确认与重新预检 | CLI 与配置 RPC，Local | 竞争不改绑定和待答，释放后核实目录 | 持同一 Runtime 写锁，CLI project bind 提案、确认均退出 1，RPC Bind 同样 BUSY。setup.json 和 bind.pending 逐字节未变。释放后移走项目根，原确认被拒，配置不变。恢复根后重新签发，RPC Decide 遇竞争仍保留待答。释放后用原票据保存，独立 setup 读到相同原生项目和同步 ID，待答已删除 | 通过 | [binding_contention](../../../crates/macaron/tests/projects/data_rpc.rs) |
| Setup 锁故障 | CLI 分派子进程，Local | 锁故障与普通访问错误分开，恢复后可重试 | 仅替换任务锁适配函数，注入 PermissionDenied。退出 1，schemaVersion=1、success=false、data.code=LOCK_UNAVAILABLE。目标空且未建配置目录。换回正常适配器，确认成功，新进程 setup 读回一致。单独占用目标目录时为普通配置错误，无 data | 通过 | setup_lock_failure 和 [rejects_occupied_locked_and_inaccessible](../../../crates/macaron/tests/setup.rs) |

### 限制与未覆盖范围

单机开发验证，正式验收未判定。未运行 Linux、Windows、跨账户、真实调度器、图形入口和双机矩阵。S3 跨设备测试驱动按模拟主机隔离锁，缺 RustFS，未执行该后端专项。Unix 使用共享 /tmp 下无载荷的摘要目录，依赖协作进程及稳定目录，不能在写入中删除或替换；跨机仍依靠远端条件发布。

架构检查初次拒绝 Core 的平台句柄，改由适配层持有后 5 项通过。额外并行回归发现旧归档用例共用固定数据集名，31 项中 28 失败。改用各自样本标识后，在 crates 运行 `cargo test -p macaron --test archive --locked -- --test-threads=4`，含主线插件用例 32 通过。根目录 `ENT_HOST="$LA03_CODEX" node scripts/tests/plugin.mjs` 退出 0，TEST-01 和 TEST-38 通过。Setup 负对照初次指定 setup 测试目标不存在，未运行用例。改在 crates 运行 `cargo test --locked -p macaron --test storage_config -- --exact rejects_occupied_locked_and_inaccessible`，1 通过、24 过滤。

根目录 `pnpm check:repo`、`pnpm run check:rust`、`pnpm run build:rust`、`RUST_TEST_THREADS=1 pnpm run test:rust` 均退出 0。工作区 361 通过、245 忽略、0 失败，macaron 主程序、macaron_web_server 单元目标和六个库的文档测试均为零测试。提交前专项 access::search_crosses_100_once_per_page_and_rechecks_grant 另 1 通过。无 TypeScript 变更。逐行核对 268 项，已有实测 233、待补证 31、通过 3、受阻 1。正式验收 267 未判定、1 受阻。

<a id="evidence-aut-02-04"></a>

## AUT-02-04 无人值守访问受阻

[需求断言](../../10-requirements/REQ-AUTOMATION.md#aut-02-04) · [分册状态](../READINESS-AUTOMATION.md#aut-02-04) · [TEST-33](../READINESS-AUTOMATION.md#test-33)

### 验证条件

- 2027-01-02，macOS 26.5.1 arm64，Node 24.19.0、pnpm 12.15.0、Rust 1.99.1、Codex CLI 0.180.0。需求和实现基线 `84228eaa6db5248fafcefc5544004bbf1bd214fd`，加本轮 `git diff 84228ea -- crates` 的 SHA-256 `f898c5315e36c561a6117cb94bf8fd6707869602330f1eb25a1c62565e89b253`。生产 Rust 新增 84 行，依赖与锁文件新增 4 行，测试新增 164 行。
- 临时 HOME、CODEX_HOME、明文 Local、回环随机端口和合成项目。LA03_CODEX 指向上述官方二进制。在 crates 运行 `RUST_TEST_THREADS=1 cargo test -p macaron --test projects --test credential_handoff --no-fail-fast -- --include-ignored --exact initial::unattended_access revoked_unattended unattended candidates::independent_sync`，退出 0，两组各通过 2，分别过滤 227 和 8，无失败。
- 初版测试错误地预期无变化同步需确认，实际退出 0。子进程测试输出前缀干扰 JSON 解析，已分行。修正后两轮专项均通过，后一轮包含参数终止符处理。

### 验证结果

| 场景与断言 | 主测或补证层、环境 | 预期 | 实测与独立读回 | 判定 | 脱敏证据定位 |
| --- | --- | --- | --- | --- | --- |
| 撤销写权限 | macOS CLI | 停止并说明原因 | 已发布合成会话，sync --non-interactive --json 先退出 0。Local 从 0700 改为 0500 后退出 1，STORAGE_ACCESS_DENIED 指明执行账户权限，无路径、确认题或 stderr。未发布、未推进基线，存储与 identity 文件名和字节不变 | 通过 | [unattended_access](../../../crates/macaron/tests/sync/initial.rs) |
| 重新授权 | macOS CLI | 原命令恢复成功 | 改回 0700，重新启动相同命令退出 0，success=true。另保持 0700，添加 everyone deny add_file,delete_child 扩展 ACL，再次退出 1，原因、存储和身份读回同上。移除 ACL 后原命令退出 0。五次均打开 stdin 不写入，限时 30 秒，沙箱禁止执行 /usr/bin/open | 通过 | [unattended_exit](../../../crates/macaron/tests/sync/candidates.rs) |
| 撤销凭证 | CLI 分派与正式二进制 | 无索密或备用写入 | 已配置 Local，向内存凭证库写入并读回合成 S3 凭证再删除。分派返回 1，MISSING，未调用凭证交接。随机新账户另走正式 CLI，退出 1。两者均在 15 秒内结束，stdin 保持打开，无确认、秘密、端点或 stderr，整个临时目录逐文件比对未变，监听端无连接 | 通过 | [revoked_unattended](../../../crates/macaron/tests/credential_handoff.rs) |
| 交互回退 | macOS CLI | 禁止凭证页和匿名探测 | 回环 HTTP Git 配置退出 1，显式叠加凭证管理退出 2，无连接且目录未变。分叉暂缓和独立项回归通过 | 通过 | [unattended](../../../crates/macaron/tests/credential_handoff.rs) 与 [independent_sync](../../../crates/macaron/tests/sync/candidates.rs) |

另用临时 HOME 运行 S3 非交互配置，首次因 /var 非规范路径退出 1，改用规范路径后退出 1，返回“系统凭证库不可用，未使用明文回退。”。实际缺项由合成凭证库验证。[无人值守适配器](../../../crates/macaron-adapters/src/credential.rs)在单命令 macOS 进程关闭钥匙串交互，Linux 只取唯一已解锁项，Windows 沿用 CredReadW。普通交互路径继续使用 System。

首轮静态自审（84228ea 至 f013eba）发现仅核对目录模式会漏报扩展 ACL 拒写。修复后复用平台 writable_local 核对目录与挂载能力，锁竞争不推断为权限拒绝。补入上述 ACL 样本，复跑四项专项全部通过，只读挂载未实测。

### 限制与未覆盖范围

开发已实现，验证已有实测，正式验收未判定。同步入口当前仅支持 Local，远端凭证在 setup 入口验证。恢复权限后重试为无变化同步。未对真实钥匙串加锁或修改，未监控系统窗口，未执行 Linux、Windows、真实宿主调度、远端发布及正式跨机验收。

根目录 `pnpm run check:rust`、`pnpm run build:rust`、`RUST_TEST_THREADS=1 pnpm run test:rust` 通过。工作区 359 通过、0 失败、243 忽略，另有提交前专项 1 通过。macaron 主程序、macaron-web-server 单元目标及六个库的文档测试均为零测试。未改 TS。首次 `pnpm check:repo` 指出表格重复场景编号，改为章节统一关联 TEST-33 后通过。分册逐行复核 268 项，其中 232 已有实测、32 待补证、3 通过、1 受阻。

<a id="evidence-aut-02-05"></a>

## AUT-02-05 通知缺失

[需求断言](../../10-requirements/REQ-AUTOMATION.md#aut-02-05) · [分册状态](../READINESS-AUTOMATION.md#aut-02-05) · [TEST-33](../READINESS-AUTOMATION.md#test-33)

### 验证条件

- 2027-01-02，macOS 26.5.1 arm64，Node 24.19.0、pnpm 12.15.0、Rust 1.99.1。基线 4fe4a165cef20c7f111f71fa7cb24778d7173dcb，本轮 `git diff 4fe4a165cef20c7f111f71fa7cb24778d7173dcb HEAD -- crates plugins scripts | git hash-object --stdin` 为 e5a8c5ffff6711af3485aa034d3b5136bdb7999a。生产 +109/-12，测试 +100/-3。
- 沿用本页 AUT-02-01 的三套 HOME、CODEX_HOME 和合成项目隔离样本，B 已接收 A 并确认发布，任务限定 B 的设备、数据集、项目与来源 A。每次由临时 Codex exec 和回环模型执行已安装的 [Skill](../../../plugins/macaron-session-sync/skills/session-sync/SKILL.md#unattended-sync)。[宿主驱动](../../../scripts/tests/plugin.mjs) 在真实 CLI 返回后改变通知，逐例统计原任务调用次数。[用例](../../../crates/macaron/tests/sync/initial.rs) 另开 CLI 进程读取离线摘要，比较完整 Local 存储文件集合、字节和 B 的末版。
- 首次误用 0.149.1，2 例在准备确认时缺少预期字段失败。将 LA03_CODEX 与 ENT_HOST 指向 A 线官方 0.180.0 独立程序，在 crates 执行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron --test projects -- --include-ignored --exact initial::unattended_plugin initial::unattended_plugin_revoked`，首次和补充反向矛盾、旧成功对照后均 2 通过、0 失败、232 过滤。根目录 `node scripts/tests/plugin.mjs` 的 TEST-01、TEST-38 均通过。
- 根目录 `pnpm run check:rust`、`pnpm run build:rust`、`RUST_TEST_THREADS=1 pnpm run test:rust` 退出 0，361 通过、0 失败、247 忽略，另有提交前搜索专项 1 通过。macaron 主程序、macaron_web_server 单测和六个 Doc-tests 零测试。串行套件忽略上述两项宿主测试，新增故障在专项中复验。无 TS 变更。根目录 `pnpm check:repo` 通过，逐行核算 268 项中已有实测 235、待补证 29、通过 3、受阻 1。

### 验证结果

| 场景与断言 | 主测层 | 预期 | 实测与独立读回 | 判定 | 定位 |
| --- | --- | --- | --- | --- | --- |
| 完整通知 | 宿主 | 可确认本次成功 | 退出 0、版本 1、成功，项目与来源匹配，重启后 run 一致，成功时间更新，快照复用 | 符合 | current |
| 无通知、损坏、版本错误 | 宿主 | 提示无法确认且保留成功 | CLI 退出 0，宿主均退出 1、提示结果无法确认。按设备、数据集、项目、来源及运行标识查回 sync 成功，重启时间与查回一致且区别于前次 | 符合 | drop、broken、schema |
| 退出矛盾或标识错误 | 宿主 | 不能按成功通知处理 | true 配退出 1、false 配退出 0、替换通知标识均提示无法确认，原任务成功和时间仍可独立读回 | 符合 | contradiction、reverse、wrong |
| 并发覆盖 | 宿主 | 不引用另一任务成功 | 原 CLI 成功后、宿主读回前另一标识的同范围 CLI 完成，重启只见另一标识。原宿主返回 unknown、unverified，时间为空 | 符合 | overlap |
| 旧成功 | 宿主 | 不将上次成功归给待办 | 新增合成会话，分别丢弃暂缓通知、替换暂缓通知运行标识。宿主提示无法确认，时间为空。重启仍为原成功标识和时间，正常通知显示待办 | 符合 | stale、misdirected、current |
| 不重发、不撤销 | 宿主及 Local | 不新增发布 | 每个注入点原任务仅调用一次，存储逐字节及末版相同，新增发布 0 次。覆盖对照另有一次独立调用 | 符合 | plugin_task |

### 限制与未覆盖范围

开发实测限同机 Local 复用与暂缓，未覆盖真实 Automations 调度、系统推送、正向新增发布丢通知及跨平台。运行标识仅用于关联，摘要覆盖后无法还原被覆盖记录。正式验收未判定。

### 静态自审返修

基线同上，首次 HEAD 6a9d6cc401b4723bf8687ad961357899b70fb72b。隔离 codex exec 未登录，按派单改用只读子代理核对完整差异、调用者和证据。P2 失败通知未核对任务范围，可能显示其他任务待办。已校验失败通知的标识、项目和来源，初始化或存储提前返回也携带关联信息，无 data 的前置拒绝保留。补测 misdirected，结果见上表。返修中间回归曾在 archive 的 damage::corrupt_index_and_segment 未见“仅供查询”提示（31 通过、1 失败），原因未定位，最终构建串行复跑该项通过。
