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

本轮限定 macOS Local 单项目开发验证。未验证跨平台、真实计划调度或多机共享写权。合成调用与普通线程并置验证 CLI，插件宿主回归单独运行。双向扫描不能保证全局原子快照，未取得可信起止时间的中断末轮仍暂缓。其他稳定新增记录逐项列为待确认，不以截短项目执行发布。待应用沿用已发布归档，未创建新恢复目标。新增原文仍需用户确认。该轮未验证自动遮盖版交付，见下方整合复验。

## AUT-03-02 与 AUT-03-03 共用验证条件

2027-01-02，macOS 26.5.1 arm64、Node 24.19.0、pnpm 12.15.0、Rust 1.99.1。需求与代码基线 `0e6c05a546cab122fb032d81f10f67e60a12c3db`，叠加本分支实现、Skill 和用例。用 `git diff 0e6c05a546cab122fb032d81f10f67e60a12c3db HEAD -- crates plugins | git hash-object --stdin` 核对差异摘要 `22532c31d80b8c04e67dfefb96b07b32f9659ba5`。生产含 Skill 增 215 删 46 行，测试增 254 行，含 PR 补证新增 81 行。

[专项入口](../../../crates/macaron/tests/sync/initial.rs) 为每台合成设备创建临时 HOME、CODEX_HOME、Local 明文库，使用动态回环端口，经官方 App Server RPC 建立合成项目和会话。指定 LA03_CODEX 为 Codex CLI 0.180.0 独立程序，RUST_TEST_THREADS=1。在 crates 目录执行以下命令，12 通过、0 失败、229 过滤，退出 0。

```sh
cargo test --locked -p macaron --test projects -- --include-ignored --exact initial::stable_save initial::busy_apply initial::masked_revocation initial::masked_project_risks initial::masked_publication initial::masked_repeat initial::masked_batch initial::sensitive_input_requires_confirmation initial::query_only_then_revocation_invalidates_consent initial::unattended_access initial::unattended_plugin initial::unattended_plugin_revoked
```

整合 #179 后沿用 Sync::unattended 和现场复验。stable_save、busy_apply 均通过。masked_project_risks 四次均读回同一会话的 cutoffs，unstableTail 为假，saved 为空，遮盖版未冒充原文截止点。

独审第 1 轮指出项目分类缺失。统一[项目字段解析与风险合计](../../../crates/macaron-runtime/src/backup/preparation.rs)，将名称、标题和根路径按正式准备口径计入限制，次数仍取封存回执。整合 #177 后保留每次运行的独立标识与离线复核。另在 crates 执行 `cargo test --locked -p macaron-runtime --lib project_mask_scope`，最初测试变量与通配导入重名导致 E0659，未执行。更名后 1 通过、36 过滤，退出 0。标题、对象数组根路径、字符串数组根路径单独命中时均触发遮盖，Password 各 1 次。

[PR #178 授权复验补证](https://github.com/thundax-lyp/macaron/pull/178#discussion_r5122268303) 使用 masked_revocation。整合前 9498200 单独执行 --ignored --exact 仅选 initial::masked_revocation 时 1 通过、238 过滤。使用 CLI 建立真实原文共同记录和成功时间，经官方 RPC 追加合成风险文本。复用组额外先成功发布一次并核对首次告警。四组使用独立临时目录，经 [Runtime 非交互同步](../../../crates/macaron-runtime/src/sync/execution.rs) 的连接回调分别在第 2 次连接（计划采集后，正式发布前）和第 3 次连接（独立读回中，重新采集现场前）将 Local 目录从 0700 改为 0500。记录注入前设备引用指向的已验封目录及最新版本、全库文件字节，再恢复权限独立比对。四组均到达注入点。Runtime 无结果由[进程内入口](../../../crates/macaron-app-server/src/in_process/sources.rs)映射为错误，有结果时要求 success=false 且无告警抑制字段。注入层不推断 CLI 退出码。

初次对比整个身份目录时两例失败。改用 common_rows 读取 Macaron 共同版本引用、对象与代次，区分其他登记。批次样本已通过 Backup 保存原文，首次误期望再次确认，实际直接复用，修正初态断言后通过。手动风险确认、仅查询接收、写权限及两项隔离插件回归均通过。根目录 `ENT_HOST="$LA03_CODEX" node scripts/tests/plugin.mjs` 通过 TEST-01 和 TEST-38。

根目录 `pnpm check:repo`、`pnpm run check:rust`、`pnpm run build:rust` 和 `RUST_TEST_THREADS=1 pnpm run test:rust` 最终均退出 0。默认 Rust 回归 362 通过、0 失败、254 忽略，另有提交前搜索专项 1 通过。macaron 主程序、macaron_web_server 单测和六个 Doc-tests 为零。初版 93e15a0 验证期间与另一轮重叠运行时，archive 的 damage::corrupt_index_and_segment 未收到 Backup 的仅供查询提示，退出 101，原因未确定。未改产品或断言，单独重跑全套通过。未改 TS，未跑 TS 或远端 CI。

<a id="evidence-aut-03-02"></a>

## AUT-03-02 仅发布遮盖版

[需求断言](../../10-requirements/REQ-AUTOMATION.md#aut-03-02) · [分册状态](../READINESS-AUTOMATION.md#aut-03-02) · [发布读回](../../../crates/macaron-runtime/src/sync/execution/readback.rs)

### 验证结果

| 场景与断言 | 预期 | macOS Local CLI 实测与独立读回 | 判定 |
|---|---|---|---|
| [TEST-32](../READINESS-AUTOMATION.md#test-32) 仅发布 | 返回仅供查询，更新时间，原文基线不动 | masked_publication 使用合成风险文本运行 sync --project ID --non-interactive --json。退出 0，新发布 verified、queryOnly 为真、restorable 为假。另起 status --offline 读到成功和原为空的 lastSyncAt 已写入。无共同记录。masked_repeat 与 masked_batch 从既有原文追加风险文本，成功时间变化，原共同记录及代次保持一致 | 通过 |
| 新发布中撤权 | 停止发布或保留已授权成果，不报成功 | Runtime 两组均失败。第 2 次连接撤权时引用和全库与运行前相同。第 3 次连接时已授权提交新版本，快照 ID 与运行前不同。两组从撤权点到结束均无库字节或引用变化，原共同记录、代次及独立 status --offline 的 lastSyncAt 不变 | 通过 |
| 项目单独命中 | 只计一次项目风险，限制分类不为空 | masked_project_risks 通过 project/update 仅改项目名称，正文为普通合成文本。CLI 限制读回 maskedCount=1、risks=`{Password: 1}`，与逐项回执次数相同，queryOnly 为真，共同版本为空 | 通过 |
| 损坏与必须接收 | 无法验证时不成功 | 同一用例将已发布库中含 masked 字段的对象损坏，重跑退出 1，success 为假，原成功时间不变。另一个已初始化设备必须接收时退出 1、reason 为 queryOnly，宿主列表为空，成功时间为空，库字节不变 | 通过 |

### 限制与未覆盖范围

已实现，已有实测，正式验收未判定。仅核对单项目、单独发布。未联验跨平台、混合接收与发布、其他改权时点和中断恢复。存在待协调项时保留原同步保护。

<a id="evidence-aut-03-03"></a>

## AUT-03-03 防止重复告警

[需求断言](../../10-requirements/REQ-AUTOMATION.md#aut-03-03) · [分册状态](../READINESS-AUTOMATION.md#aut-03-03) · [本机结果记录](../../../crates/macaron-runtime/src/config/recent.rs) · [宿主告警约定](../../../plugins/macaron-session-sync/skills/session-sync/SKILL.md#unattended-sync)

### 验证结果

| 场景与断言 | 预期 | macOS Local CLI 实测与独立读回 | 判定 |
|---|---|---|---|
| [TEST-33](../READINESS-AUTOMATION.md#test-33) 重复发布 | 每次重验，重复限制仅提示一次 | masked_repeat、masked_batch 分别用单项目与已有批次目录连续运行，两次 restrictions 一致且均说明仅供查询，restrictionAlert 依次为真、假。第二次复用同一 snapshotId，published 为假，存储字节不变 | 通过 |
| 复用中撤权 | 不用既有成功或去重状态替代授权 | Runtime 两组均失败，未返回成功去重结果。运行前、撤权时与恢复权限后目标引用和全部文件字节一致。原共同记录、代次和独立读回的 lastSyncAt 不变 | 通过 |
| 项目与正文混合 | 保留项目分类，新增类别重新提示 | masked_project_risks 在同一会话追加另一类风险。限制读回 maskedCount=2、risks=`{ApiKey: 1, Password: 1}`。两组各执行两次，限制组内相同，restrictionAlert 依次为真、假、真、假。四次 CLI 均退出 0，未写原文共同版本 | 通过 |
| 限制变化与新故障 | 新限制重新提示，撤权拒写 | 新增另一条敏感会话后 queryOnly 变为 2，告警恢复。单项目另行手动保存同版原文后仍复用指定遮盖副本。撤销库写权限后退出 1，返回 STORAGE_ACCESS_DENIED，存储和共同记录未变。损坏对照同样未返回抑制标记 | 通过 |

### 限制与未覆盖范围

已实现，已有实测，正式验收未判定。按 CLI 结果及 Skill 约定核对告警，未验证用户实际收到通知的次数、真实计划定时触发、其他平台或其他后端。未判定通知丢失后的宿主行为。
