# AUT-03 自动保存的有效版本验收证据

[归档规则](../../00-governance/VERIFICATION-RULES.md#验收证据归档) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-aut-03-01"></a>

## AUT-03-01 保存稳定历史

[需求断言](../../10-requirements/REQ-AUTOMATION.md#aut-03-01) · [分册状态](../READINESS-AUTOMATION.md#aut-03-01) · [TEST-32](../READINESS-AUTOMATION.md#test-32) · [TEST-13](../READINESS-RESTORE.md#test-13)

### 验证条件

- 2027-01-02，macOS 26.5.1 arm64，Node 24.19.0、pnpm 12.15.0、Rust 1.99.1、官方 Codex 0.180.0。需求与主线基线 `1c870a914e0c8eefc6bbf2b7ea5370800dc01140`，被测 crates 树 `06ba26dfb99873136406cc9a6924b6f8b1836608`。生产 +337/−48，测试 +337/−1。超出原估算的改动用于交接身份、原生轮次偏移及中断终态复核。
- 每台合成设备使用独立 HOME、CODEX_HOME 与项目，明文 Local 临时库，回环动态端口。使用 Debug CLI 和真实 App Server RPC。两个写入实例分别在回环模型收到请求后等待测试释放。第三个实例独立读回。调用者由合成 CODEX_THREAD_ID 标识，产品对所有会话按相同的轮次状态判定，不依赖该变量授权或筛选。
- 设置 LA03_CODEX 指向上述官方二进制、临时 CODEX_HOME 和 RUST_TEST_THREADS=1。在 crates 运行 `cargo test --locked -p macaron --test projects -- --include-ignored --exact initial::stable_save initial::busy_apply initial::unattended_access initial::unattended_plugin initial::unattended_plugin_revoked restart::restart`。最终 6 通过，0 失败，230 过滤，退出 0。含主线 #177 的宿主通知核验、插件暂缓及撤权、存储访问限制、重启和独占保护回归。
- 根目录运行 `pnpm run check:rust`、`pnpm run build:rust`、`RUST_TEST_THREADS=1 pnpm run test:rust` 和 `pnpm check:repo`。Rust 检查、构建和测试退出 0。默认回归 361 通过、0 失败、249 忽略，另有提交前搜索专项 1 通过。macaron 主程序、macaron_web_server 单测及六个 Doc-tests 为零测试。首次仓库检查因表内场景号重复失败，合并编号后通过。无 TypeScript 变更。

### 验证结果

| 场景与断言 | 主测或补证层、环境 | 预期 | 实测与独立读回 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| TEST-32 固定输入与同标题 | macOS CLI | 保留普通会话和已持久化的调用记录 | 同名三线程各一轮，手动确认原文后非交互连跑三次。每次重开目录、核对清单摘要和三份记录，结果中的快照及末轮 ID 对应归档，库文件未变 | 通过 | [stable_save](../../../crates/macaron/tests/sync/initial.rs) |
| 同场景写入中 | 官方 RPC 与 CLI | 排除不稳定尾轮，不能误报恢复 | 写入线程在另一个实例显示 notLoaded，第二轮显示 interrupted。当前调用和写入线程均标 unstableTail，普通线程未标。显式项目与唯一绑定自动选择返回相同截止点。CLI 退出 1，三份原文仍各一轮，无在途消息，无恢复结果或基线推进 | 通过 | [源端采集](../../../crates/macaron-adapters/src/provider/capture/history.rs) |
| 同场景停止新增 | macOS CLI | 区分候选和已保存，确认后补齐且不重复 | 两实例完成后自动执行退出 1，写入和调用线程候选均到第二轮，已保存仍为第一轮。原文确认前库未变。手动确认后自动重试两次均退出 0，独立重开两条各两轮、普通线程一轮，核对末轮 ID、用户记录数及新增消息，两次库文件与字节不变 | 通过 | [截止核对](../../../crates/macaron-runtime/src/sync/execution/saving.rs) |
| TEST-13 目标写权 | 同机双配置、官方 RPC | 无法独占时留存归档，释放后重验 | 对端已归档两轮，另一实例 resume 持有旧目标。自动任务和人工确认尝试均退出 1，逐项 pendingApply，未准备新目标。对照库文件、宿主列表及创建回执，占用期间和单独释放后无变化。重新查询并确认后得到不同目标，发布后重开原文核对两轮，再试两次无新增目标、归档或基线写入 | 通过 | [busy_apply 共用增量样本](../../../crates/macaron/tests/sync/initial/incremental.rs) |

### TEST-32 持久中断与同名会话续写

[stable_save](../../../crates/macaron/tests/sync/initial.rs) 追加真实中断对照。返修前，人工确认后第一次自动重试预期退出 0，实际退出 1。以相同入口复验以下断言。

- 写入实例等待第三轮响应，另一实例观察活动末轮为 interrupted 且缺少完成时间。同名普通会话已完成第二轮。非交互 Sync 退出 1，写入线程保留已保存两轮、无新候选，待确认清单仅列普通会话，候选截止第二轮。库文件未变。
- 写入实例确认第三轮为 inProgress，调用 turn/interrupt 后释放。独立重启 App Server，第三轮仍为 interrupted 且有完成时间。双向复核起止时间和内容后，非交互 Sync 退出 1，该会话已保存两轮、候选三轮，普通会话候选两轮。未自动发布。
- 手动确认原文后两次自动执行均退出 0。逐次独立重开清单与原文，三条会话分别有三、二、二轮，核对用户记录序列、快照、末轮 ID 和中断状态。中断会话截止点等于释放后重开的第三轮 ID，不再标作不稳定。重试期间库文件及字节未变。
- 中断会话保持原状，仅普通会话再追加一轮。自动任务将普通会话第三轮列作候选，中断会话无重复候选，存储未变。手动确认后自动执行退出 0，独立核对三、三、二轮的清单、末轮 ID 和原文，重试未改写存储。

### 交接后截止位置复核

[增量样本](../../../crates/macaron/tests/sync/initial/incremental.rs)继续使用释放后建立的目标。接收端新增一轮并确认发布，独立重开逻辑会话的三轮原文，前两轮为继承历史。以末条记录的 turnId 为对照，自动重试退出 0，再阻塞下一轮模型响应时退出 1。两次均按原生目标报告已保存一轮，末轮 ID 与重开值一致，候选为空，仅写入中标记不稳定，存储文件和字节未变。

### 限制与未覆盖范围

本轮限定 macOS Local 单项目开发验证。未验证跨平台、真实计划调度或多机共享写权。合成调用与普通线程并置验证 CLI，插件宿主回归单独运行。双向扫描不能保证全局原子快照，未取得可信起止时间的中断末轮仍暂缓。其他稳定新增记录逐项列为待确认，不以截短项目执行发布。待应用沿用已发布归档，未创建新恢复目标。新增原文仍需用户确认，未验证自动遮盖版交付。
