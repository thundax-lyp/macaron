# MNT-02 同步状态与差异验收证据

[需求](../../10-requirements/REQ-MAINTENANCE.md#req-mnt-02) · [验收分册](../READINESS-MAINTENANCE.md#mnt-02) · [当前状态](../CURRENT-READINESS.md#mnt-状态检查与维护)

<a id="evidence-mnt-02-04"></a>

## MNT-02-04 同步差异

| 现行需求号 | 旧样本号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|---|
| [MNT-02-04](../../10-requirements/REQ-MAINTENANCE.md#mnt-02-04) | — | macOS Local | 受阻 | [TEST-30 四项清单和断连](#diff-local) | 完成开发验证，正式验收另行执行 |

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
