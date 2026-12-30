# DEL-01 生效的删除记录

[需求](../../10-requirements/REQ-DELETION.md#req-del-01) · [验收分册](../READINESS-DELETION.md#del-01) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

<a id="evidence-del-01-02"></a>

## DEL-01-02 同步时补回缺项

| 现行需求号 | 旧样本号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
| --- | --- | --- | --- | --- | --- |
| [DEL-01-02](../../10-requirements/REQ-DELETION.md#del-01-02) | [SYN-01-03](SYN-01-VERIFICATION.md#sample-syn-01-03) | macOS Local，单根双设备 | — | [首次补回](#recover) | 开发验证，未作正式验收 |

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

最终版基线不变，Rust 差异 SHA-256 为 77b171e4d1a4130ff30bdb94e3c703883fca92999fe0d4275a3c35e227e39b0e。复用来源遍历及同版回流摘要，仍对现存线程比对实时摘要。只对备份缺项、无共同记录、来源全量同版及无旧目标的会话给出单项恢复确认。复用已核验的映射范围，无新增存储。生产新增 77 行、删除 15 行，测试新增 113 行，文档另计。

16:59:26–16:59:28 首次多过滤参数放在 Cargo 一侧，参数错误，执行 0 项。16:59:39–17:02:52 在 crates/ 改用 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- --ignored --exact initial::initial_missing_and_restore initial::initial_union divergence::exchange_preserves_local_main`，3 通过、0 失败、108 过滤。上述补回断言、同版回流、分叉主线保护通过。

17:02:57 开始复验，pnpm check:rust、pnpm build:rust 通过。17:04:57 起在独立 TMPDIR 使用 `MACARON_ARCHIVE_TIMING=1 RUST_TEST_THREADS=1 pnpm test:rust`。archive 29 通过、0 失败，22.47 秒。49 份 .timing 按同一临时根最近 cli 及同 PID start、frame 配对，87 个不同 PID，未见首帧缺失或超时。首例 damage::corrupt_index_and_segment 于 17:06:31 发起，cli 至 start 4038.503 ms，start 至 frame 0.321 ms，共 4038.824 ms。第二次启动对应 14.906、0.326、15.232 ms，首启后最大总耗时 72.190 ms。未修改任何超时或断言。该计时仅覆盖 archive 合成宿主，不能归因旧轮失败。

仓库检查首次受旧包 packages/macaron-app 的忽略产物干扰，检查期间临时移出 packages 后原样还原。修正证据表重复场景号后 pnpm check:repo 通过。分支保护要求 check，审批数 0，GitHub CI 待建 PR。

17:10:21 退出 0，默认回归 277 通过、0 失败、125 忽略，含 6 个零测试目标。提交前专项 access::search_crosses_100_once_per_page_and_rechecks_grant 另 1 项通过。首轮 pnpm test:rust 至通过共 14 分 38 秒，首次定向测试至本轮结束共 28 分 35 秒，均含失败、调整和等待。
