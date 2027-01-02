# AUT-03 自动保存的有效版本验收证据

[验收证据归档](../../00-governance/VERIFICATION-RULES.md#验收证据归档) · [判定口径](../CURRENT-READINESS.md#判定口径)

## 共用验证条件

2027-01-02，macOS 26.5.1 arm64、Node 24.19.0、pnpm 12.15.0、Rust 1.99.1。需求与代码基线 `1c870a914e0c8eefc6bbf2b7ea5370800dc01140`，叠加本分支实现、Skill 和用例。用 `git diff 1c870a914e0c8eefc6bbf2b7ea5370800dc01140 HEAD -- crates plugins | git hash-object --stdin` 核对差异摘要 `3fc9f3e38fb7d78edfaf6a23d730f9d0e28ccbcf`。生产含 Skill 增 232 删 49 行，测试增 254 行，含 PR 补证新增 81 行。

[专项入口](../../../crates/macaron/tests/sync/initial.rs) 为每台合成设备创建临时 HOME、CODEX_HOME、Local 明文库，使用动态回环端口，经官方 App Server RPC 建立合成项目和会话。指定 LA03_CODEX 为 Codex CLI 0.180.0 独立程序，RUST_TEST_THREADS=1。在 crates 目录执行以下命令，10 通过、0 失败、229 过滤，退出 0。

```sh
cargo test --locked -p macaron --test projects -- --ignored --exact initial::masked_revocation initial::masked_project_risks initial::masked_publication initial::masked_repeat initial::masked_batch initial::sensitive_input_requires_confirmation initial::query_only_then_revocation_invalidates_consent initial::unattended_access initial::unattended_plugin initial::unattended_plugin_revoked
```

独审第 1 轮指出项目分类缺失。统一[项目字段解析与风险合计](../../../crates/macaron-runtime/src/backup/preparation.rs)，将名称、标题和根路径按正式准备口径计入限制，次数仍取封存回执。整合 #177 后保留每次运行的独立标识与离线复核。另在 crates 执行 `cargo test --locked -p macaron-runtime --lib project_mask_scope`，最初测试变量与通配导入重名导致 E0659，未执行。更名后 1 通过、36 过滤，退出 0。标题、对象数组根路径、字符串数组根路径单独命中时均触发遮盖，Password 各 1 次。

[PR #178 授权复验补证](https://github.com/thundax-lyp/macaron/pull/178#discussion_r5122268303) 使用 masked_revocation。单独执行上述命令仅选 initial::masked_revocation 时 1 通过、238 过滤。使用 CLI 建立真实原文共同记录和成功时间，经官方 RPC 追加合成风险文本。复用组额外先成功发布一次并核对首次告警。四组使用独立临时目录，经 [Runtime 非交互同步](../../../crates/macaron-runtime/src/sync/execution.rs) 的连接回调分别在第 2 次连接（计划采集后，正式发布前）和第 3 次连接（独立读回中，重新采集现场前）将 Local 目录从 0700 改为 0500。记录注入前设备引用指向的已验封目录及最新版本、全库文件字节，再恢复权限独立比对。四组均到达注入点。Runtime 无结果由[进程内入口](../../../crates/macaron-app-server/src/in_process/sources.rs)映射为错误，有结果时要求 success=false 且无告警抑制字段。注入层不推断 CLI 退出码。

初次对比整个身份目录时两例失败。改用 common_rows 读取 Macaron 共同版本引用、对象与代次，区分其他登记。批次样本已通过 Backup 保存原文，首次误期望再次确认，实际直接复用，修正初态断言后通过。手动风险确认、仅查询接收、写权限及两项隔离插件回归均通过。根目录 `ENT_HOST="$LA03_CODEX" node scripts/tests/plugin.mjs` 通过 TEST-01 和 TEST-38。

根目录 `pnpm check:repo`、`pnpm run check:rust`、`pnpm run build:rust` 和 `RUST_TEST_THREADS=1 pnpm run test:rust` 最终均退出 0。默认 Rust 回归 362 通过、0 失败、252 忽略，另有提交前搜索专项 1 通过。macaron 主程序、macaron_web_server 单测和六个 Doc-tests 为零。初版 93e15a0 验证期间与另一轮重叠运行时，archive 的 damage::corrupt_index_and_segment 未收到 Backup 的仅供查询提示，退出 101，原因未确定。未改产品或断言，单独重跑全套通过。未改 TS，未跑 TS 或远端 CI。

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
