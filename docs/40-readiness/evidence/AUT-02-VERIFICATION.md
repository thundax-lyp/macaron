# AUT-02 无人值守任务结果验收证据

[归档规则](../../00-governance/VERIFICATION-RULES.md#验收证据归档) · [判定口径](../CURRENT-READINESS.md#判定口径)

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
