# RST-01 正式 Local 项目恢复

[需求](../../10-requirements/REQUIREMENTS.md#req-rst-01) · [验收分册](../READINESS-RESTORE.md#rst-01) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

仅限[第 2 轮](#2-2026-12-26-mac-开发轮次)、[第 3 轮](#3-2026-12-26-来源授权和目标状态复验)、[第 4 轮](#4-2026-12-26-项目与新版回执整合复验)与[第 5 轮](#5-2026-12-26-加密-local-整合复验)的 macOS CLI 开发断言。明文预览见[第 6 轮](#6-2026-12-28-local-恢复预览)，以[第 7 轮](#7-2026-12-28-分页与来源隔离复验)复验为准，加密整合沿用第 5 轮。M1 无法据此验收实际删除保护。M4 尚须接入正式删除发布与证据读取，覆盖有效删除、损坏、保护期结束和再次同步。三端预期相同，Linux、Windows 和正式九组恢复尚未执行。

| 场景 | 层次 | 状态 | 判据与剩余缺口 |
|---|---|---|---|
| <a id="sample-rst-01-01"></a><a id="sample-rst-01-02"></a><a id="sample-rst-01-03"></a>RST-01-01、RST-01-02、RST-01-03 | CLI 宿主 | 受阻 | A。第 6 轮补单项目 RPC 预览，未验完整 RPC 恢复、远端、独立包组合及多根 |
| <a id="sample-sec-03-05"></a><a id="sample-rst-05-04"></a><a id="sample-rst-05-05"></a>SEC-03-05、RST-05-04、RST-05-05 | CLI 宿主 | 受阻 | B 及第 3 轮受控来源限制。未验正式成员权限配置、同版双表示顺序、目标持续活动写入及完整媒体 |
| <a id="sample-rst-05-01"></a>RST-05-01 | Core 受控 | 受阻 | C。仅计划规则，真实入口无删除证据 |
| <a id="sample-rst-02-01"></a><a id="sample-rst-02-02"></a><a id="sample-rst-02-04"></a>RST-02-01、RST-02-02、RST-02-04 | CLI 宿主 | 受阻 | D 及第 3 轮目标端独立读回。自动收纳分叉、单方增量及后续 Sync 未验 |

## 2. 2026-12-26 Mac 开发轮次

### 版本与验证条件

- 基线 b36b5ef2d42afa3c660af4570a442672781f5a4c 加本轮工作区差异。macOS 26.5.1 arm64，Rust 1.99.1，Node 24.19.0，pnpm 12.15.0。正式 Local 明文，临时 HOME、CODEX_HOME、双设备身份、独立项目，合成消息与回环模型。仅官方 Codex 0.180.0 App Server stdio RPC，不接触真实用户会话。前置见 [RST-04](RST-04-VERIFICATION.md#3-2026-12-26-阅读权限复验)第 3～6 节。
- [宿主用例](../../../crates/macaron-cli/tests/restore/restart.rs) 对应 TEST-07、TEST-10～12、TEST-37，删除规则对应 TEST-22。crates 目录设置 LA03_CODEX=/Volumes/storage/utm-data/setup/macaron-ci/bin/codex，LA12_CLI 指向本次 target/debug/macaron。MACARON_HEADLESS_SHELL 指向本机 Google Chrome。release macaron SHA-256 为 596514e36b97e04339815b4042ed23b3cc0e593f386b8acbc56787736e63602c。

### 场景与独立读回

| 标识 | 输入与预期 | 实际观察 |
|---|---|---|
| A | project_plan 先跨库选择副本，再加入同库并绑定。比较默认、显式同源、单设备及历史版本，缺映射提示，错误范围拒绝 | 跨库、错误来源设备、冲突项目均退出 1。缺映射返回来源根。三份最新预览一致，指定旧版只含当时 1 条，退出 0。取消和新增本机成员后原确认失效 |
| B | 最新版含遮盖祖先与干净后缀、移除必要回执的成员、独立原文。确认不得回退、拼接、补取或整批报成功 | 分别 queryOnly、missingOrUnverifiedSource、prepare。仅独立项 prepared，首次 reused=false，重试复用同 ID，部分完成退出 1。重连按 ID 读回新目标和本机新增的项目归属。放回夹具后比对仓库字节一致 |
| C | [计划层](../../../crates/macaron-core/src/backup/restore/project.rs) 混合有效删除、删除证据无法核实和无删除三种受控输入 | verified_deletion_and_uncertainty_stop_only_the_affected_member 通过。前两项停为 deleted 和 deletionUnknown，独立项可继续核验。缺项不判删除，本机来源缺失和未知关系暂停。未向真实仓库写入删除证据 |
| D | project_hundred 固定 100 条旧版，后版有 101 条。暂缺子目录先准备 99 条，再恢复目录。在一条目标续写，另增 21 条，补缺后重复 | 旧版计划仅 100 条。后版新增未入选。按 thread/list 分页及 thread/read 对比 21 条新增和 1 条分歧的全部原生轮次，均保持。仅缺项目标首次创建，按 ID 重连核对目标项目。重跑全部 reused，列表及轮次未变。恢复前后比较仓库全部文件名及字节，含设备引用和目录，均未变化。未执行 Sync，未验证自动收纳来源分叉 |

### 调试及限制

初次检查移除对单项 Plan 不存在字段的访问，修正新增测试片段位置后 Clippy 通过。百条样本早期 debug 轮在准备完目标后才设置回环提供方，续写返回 failed。改在准备前配置。早期 release 轮补缺后列表仍为 22 条，预期 23 条失败。零轮目标未列出，改用已知 ID 独立读回并另验原列表，不能凭列表数量认定恢复失败、成功或删除。初轮两次各 1 失败，不计为通过。

### 复跑命令与结果

在 crates 执行下列宿主补测，debug macaron SHA-256 为 66b4b4b6e2b307f20f12bfaaa8bab469c5f81b48ba55d4211308dd76457d75b8。与 CI 重叠的用例分别计数。

- `cargo test -p macaron-cli --test projects -- --include-ignored --skip publication::reopen --skip offline::restore:: --test-threads=1` 6 通过，reopen 两个子进程各 1 通过。
- `cargo test -p macaron-app-server --test local official -- --ignored` 1 通过。
- `cargo test -p macaron-cli --test storage_config -- --include-ignored --test-threads=1` 25 通过。
- `cargo test -p macaron-cli --test credential_handoff chromium -- --ignored` 1 通过。
- 根目录 `pnpm run ci` 退出 0。Rust 按结果行含子进程 239 通过、0 失败、13 默认忽略、5 个零测试目标（App Server 库、CLI 主程序、三个 doc-tests）。TypeScript App 9、Web 17、启动器 6 通过，含 Chromium，0 失败、0 跳过。owned_service 由生命周期测试驱动。默认忽略与补测分列，不累加。
- CARGO_TARGET_DIR=target/rst01 下执行 `cargo test --release -p macaron-cli --test projects offline::restore:: -- --ignored --test-threads=1`，project_hundred、project_plan、restart 共 3 通过，0 失败，耗时 332.65 秒。项目批量准备逐项重验并重连，大样本耗时未作性能验收。根目录 `pnpm check:repo` 通过，核对 10 个场景及 53 项状态计数。

## 3. 2026-12-26 来源授权和目标状态复验

### 条件与边界

以 f8dcbcc1f6ca6fb44c5e52ace1f80506b87020ac 加本轮返修为准，沿用第 2 节隔离环境。debug macaron SHA-256 为 c68710e4d3f13dc98e42e8dc2aabb72787f201417b437b39c8ed1d9e9e019b92，release 为 979f92bc32fa60ce3faf61bfebbfc1c3feb319bc4a8ba3704ac9e400da430495。复跑 [project_plan 和 project_hundred](../../../crates/macaron-cli/tests/restore/project_plan.rs)，三端预期相同，本轮只在 Mac 执行。

**RST-05-04，TEST-12。** 第 2 节错误来源只能证明选择层拒绝。复验在同一完整快照、同一绑定目标上先确认一条完整原文可准备，再用受信调用方的 [Scope](../../../crates/macaron-core/src/backup.rs) 限制可读成员。旧确认拒绝，无恢复意图。新计划该成员单独返回 sourceDenied，无预览详情，执行后仍未准备。遮盖项为 queryOnly，独立原文成功。目标端仅有一组 3 个恢复文件，独立读取意图核对来源 ID 只属于获准原文，重连 thread/read 核对目标项目。结果经 [CLI 退出码函数](../../../crates/macaron-cli/src/archive.rs) 返回 1。受控限制由 Core 入参提供，未模拟 CLI 存在逐成员授权开关，CLI 实际进程非零仍由混合缺项样本验证。正式持久化成员权限及运行中动态撤权未验。

**RST-02-04，TEST-11、TEST-37。** [Namespace](../../../crates/macaron-core/src/identity.rs) 定义本机设备与数据集的 baseline 名称。搜索 crates 下的 .baseline() 调用仅命中测试，当前 [CLI 分派](../../../crates/macaron-cli/src/main.rs) 未实现正式 Sync。项目路径的 advance 更新确认代次，[单项恢复](../../../crates/macaron-core/src/backup/restore.rs) 写入意图、创建和就绪记录。不能以 baselineAdvanced 字段或仓库不变替代目标端检查。本轮在绑定后、部分完成 99 条后、补齐第 100 条后和重跑后，独立打开目标 identity 存储，用本机 Device 和已加入的数据集定位 namespace。四次 read_ref 均为 Error::Missing。递归比较目标 .macaron 常规文件的相对位置与内容摘要，仅排除根下 restore- 和 confirmation- 前缀文件，其余文件含配置和完整身份存储均一致。来源仓库逐字节比较也通过。未验证已有正式同步基线、首次 Sync 或后续传播。

### 执行

- 在 crates 运行 `cargo test -p macaron-cli --test projects project_plan -- --ignored`，1 通过，0 失败。
- 根目录 pnpm run ci 退出 0。Rust 按结果行含子进程 239 通过、0 失败、13 默认忽略，5 个零测试目标同第 2 轮。TypeScript App 9、Web 17、启动器 6 通过，含 Chromium，0 失败。
- 第 2 轮 release 命令串行复跑 project_hundred、project_plan、restart，3 通过，0 失败，322.30 秒。按第 2 轮 debug 命令复跑其余 projects 6 通过（另两次 reopen 子进程各 1 通过）、local official 1 通过、storage_config 25 通过、credential_handoff chromium 1 通过。与 CI 重叠不累加。
- 根目录 pnpm check:repo 通过。核对场景和索引，53 项状态仍为 18 项待实现、35 项部分实现，全部受阻。

## 4. 2026-12-26 项目与新版回执整合复验

### 版本与调整

- 第 4 轮最终 CI、debug 和 release 复跑使用合并工作区，随后提交为 d193a2a684f9e63ed8072720042870af7fcf5694。其 crates 树为 8b09b811eeca01899f2c1b2658d82c87edff2356。8b26aae01b842c23b378d959454bbf6f56be981c 与 ec381ec5370b0df642fb8fcb91847e4c7cbf7f90 分别是两个父提交。保留 [RST-03 复验](RST-03-VERIFICATION.md#3-2026-12-26-来源推进复验)的续办、关联与损坏用例。环境同第 2 节，debug macaron SHA-256 为 57e793a26d843fe37c84dcdfcbd39a9dc422600944cf7e507abfe5db36ad5bf0，release 为 11e03218fa7363184b0fdd5a727f2f7ddb21e2e3faced580ceb184bcd4c9e2f6。
- 第 2、3 轮为旧回执版本观察。新意图以 association 保存原绑定，确认绑定身份和目录头。关联交接完成后，目标端每个成功项有 4 个文件，新增 handed 标记。复核遇已续写目标时须暂停该项，保留目标历史，整批退出 1。旧轮“全部 reused”不再适用。

### 观察与复跑

- RST-01-01～03、SEC-03-05、RST-05-04～05。project_plan 在第 2、3 轮混合样本上核对受限成员、单项写入和回执。唯一获准写入项 association=verified。默认目录和显式同目录的确认 ID 不同，重新确认后复用同一目标。仅破坏测试交接标记时该项 paused、frozen=true、prepared=false，整体退出 1，损坏后的回执集合逐字节不变。RST-05-01 仍限受控计划判断。
- 根目录 pnpm run ci 退出 0。Rust 按结果行含子进程 241 通过、0 失败、14 默认忽略，零测试目标 5 个同第 2 节。TypeScript 9、17、6 通过，含 Mac Chromium。
- crates 目录执行 `cargo test -p macaron-cli --test projects -- --include-ignored --skip publication::reopen --skip project_hundred --test-threads=1`，9 通过，另两个 reopen 子进程各 1 通过。第 2 节 local official、storage_config、credential_handoff chromium 分别 1、25、1 通过。未与 CI 累加。
- 在 crates 执行 `CARGO_TARGET_DIR=target/rst01final cargo test --release -p macaron-cli --test projects offline::restore:: -- --ignored --test-threads=1`，project_hundred、project_plan、restart、retry_pinned_version_after_publication 4 通过，0 失败，449.18 秒。整合初版尚未补同目录切换和损坏断言时，使用 target/rst01 执行同组 4 通过，不累加。
- RST-02-01、RST-02-02、RST-02-04。百条样本与第 3 轮的四次目标状态核对均通过。固定旧版未引入第 101 条。补缺和重跑均仅已续写的 1 条冻结，退出 1。其余 99 条关联均验证通过，补缺时仅 1 条新建，重跑 99 条均复用。独立读取新目标归属，21 条新增与分歧历史不变，仓库及目标端其他状态不变。正式 Sync、自动收纳分叉、跨端、动态成员权限及真实删除接入缺口同前。
- 根目录 pnpm check:repo 通过。复核场景、轮次、链接及两条分支的记录，保留 RST-03、RST-04 和 REL-02 新版证据。

## 5. 2026-12-26 加密 Local 整合复验

### 版本与验证条件

第 4 轮的版本说明已更正，原记录只列父提交，实际整合提交为 d193a2a684f9e63ed8072720042870af7fcf5694。该轮初版运行仅供调试。当前结论以本轮重新执行为准。

本轮在上述提交与 main 28324626d6d974847580561ee0ed21f60745d6cb 的合并工作区执行，测试前通过 git write-tree 固定源码。根目录 CI 和下列宿主用例共用 crates 树 **610b9854ffafb8e8fcf08295d39d2eefd4d6609a**，可用 `git rev-parse HEAD:crates` 核对。除 crates 和文档外，与该 main 无差异。debug macaron SHA-256 为 fbdb50c12ae3d3c3050282051f66d1cea97cc0840ef21e8ebf80270aff51c415，release 为 3ecf747e7058dedacd01b2713bbb4ee9a3c268ebaeef03fb1294cfb9e8a7f5f2。环境及隔离同第 2 节，沿用当轮加密 Local 夹具，仅替换凭证交互和系统凭证存储。

### 加密项目与锁定

RST-01-01～03、RST-05-04。通过 [encrypted_project_plan](../../../crates/macaron-cli/tests/restore/batch_recovery.rs) 在两套隔离配置中发布、加入同一加密库并绑定项目。预期仅解锁后可发现并准备合格原文，凭证不能代替恢复确认。

- 锁定预览与锁定确认均退出 1，不返回成员结果。错误恢复凭证确认退出 1。目标无意图，独立枚举活动和归档线程均为空，仓库文件名和字节未变。
- 单次解锁后默认最新版本等于发布版本，确认退出 0。按操作 ID 核对四份交接文件，原生关联和唯一未归档归属匹配。再次锁定确认退出 1，回执不变。重新解锁后复用同一目标，按 ID 读回项目及关联，仓库字节不变。真实系统凭证库及跨端正式验收仍未覆盖。

### 执行与读回

- 根目录 `pnpm run ci` 退出 0。Rust 按结果行含子进程 244 通过、0 失败、18 默认忽略，5 个零测试目标为 App Server 库、CLI 主程序及三个 doc-tests。TypeScript App 9、Web 17、启动器 6 全部通过，含 Mac Chromium。
- crates 目录设置 LA03_CODEX、LA12_CLI 和 MACARON_HEADLESS_SHELL 同第 2 节。`cargo test --locked -p macaron-cli --test projects -- --include-ignored --skip publication::reopen --skip encrypted::driver --skip project_hundred --test-threads=1` 主进程 11 通过，reopen 子进程两次各 1 通过，driver 由加密用例启动。包含加密与明文项目、重启及来源推进后固定版本重试。受控授权仍按第 3 节核对，交接损坏和同目录复用按第 4 节核对。
- `cargo test --locked -p macaron-app-server --test local official -- --ignored` 1 通过。`cargo test --locked -p macaron-cli --test storage_config -- --include-ignored --test-threads=1` 25 通过。`cargo test --locked -p macaron-cli --test credential_handoff -- --include-ignored --test-threads=1` 8 通过，含隔离 Chromium。以上未与 CI 合并计数。
- `CARGO_TARGET_DIR=target/rst01final cargo test --release --locked -p macaron-cli --test projects offline::restore:: -- --ignored --skip encrypted::driver --test-threads=1` 6 通过，0 失败，412.35 秒。包含加密项目与加密重启、明文项目和百条补缺、重启和来源推进后续办。RST-02-01、RST-02-02、RST-02-04 的百条样本按第 4 轮判定，仍仅补 1 条，重跑复用 99 条，已续写的 1 条冻结并保留，整体退出 1。21 条新增轮次、四次本机状态读回及来源文件比较通过。
- 根目录 pnpm check:repo 通过。核对 53 项，17 项待实现、36 项部分实现，验收状态均受阻。RST-05-01 删除仍只验证受控规则，其他未验范围同第 3、4 轮。

## 6. 2026-12-28 Local 恢复预览

### 版本与验证条件

基线 27e34afeb6d9432a8720a8c2d122b2c2edb84331，提交前 `git diff -- crates | shasum -a 256` 为 7dc634fe8d45d2aa712facc81416a3a47422c2a58f032d3911adf26bde348c12。debug macaron SHA-256 为 eced2b21cb6091c5e46fc2673702edaf8700694104efb83cc48277abecc6e2da，最终专项前后一致。生产新增 138 行，测试新增 118 行。macOS 26.5.1 arm64，Cargo 1.99.1、pnpm 12.15.0。仅开发层。关联 TEST-10、TEST-12、TEST-37 和 [SEL-03](../../10-requirements/REQUIREMENTS.md#req-sel-03)。

LA03_CODEX 指向 Codex 0.180.0 原生程序。每次使用新临时 CODEX_HOME，测试自行创建独立 HOME、宿主目录、明文 Local 库及合成项目，以官方 App Server stdio RPC 建立项目、线程和轮次，模型使用回环应答。业务 RPC 用独立环回连接。用例结束释放临时样本。对照取自发布返回的两个不同版本 ID、已绑定根、预览前文件字节和恢复意图清单。

### 执行与复跑

在 crates 执行 `cargo test --locked -p macaron-cli --test projects -- data_rpc::independent offline::restore::project_plan --ignored --exact --test-threads=1`。首次 1 通过、1 失败，显式副本用普通写入未保留文件权限，改用 fs::copy 后 2 通过。增加断言后与构建重叠，1 通过、1 失败，启动报 Malformed Mach-o file。构建结束后独立串行复跑退出 0，2 通过、0 失败、65 过滤。前述轮次不累加。

根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0。常规 Rust 顶层 257 通过、0 失败、81 忽略，另有嵌套子进程 1 通过。app-server lib、CLI main、三组 doc-tests 均为零测试。仅定向补跑上述两个忽略项。未运行完整 extended、TS 和远端 CI。

### 逐项实测

| 场景与定位 | 预期 | 实测与结论 |
|---|---|---|
| [RST-01-01](../READINESS-RESTORE.md#old-rst-01-01) · [project_plan](../../../crates/macaron-cli/tests/restore/project_plan.rs) | 默认最新，缺映射暂停，旧版固定 | 无参数、仅设备、仅项目均退出 1，返回相同最新版本、3 个成员、推荐根和 mappingRequired=true。显式副本指定旧版退出 0，1 个成员、1 个动作、目标根匹配，无确认。移走副本或请求不存在版本均退出 1。开发断言通过 |
| [RST-01-02](../READINESS-RESTORE.md#old-rst-01-02)、[RST-01-03](../READINESS-RESTORE.md#old-rst-01-03) · project_plan | 来源选择独立，不串库、不更改默认配置 | 加入前异库拒绝。加入后复制同库，在默认库移除新版成员回执，默认旧版计划与此前副本旧版完全一致。最新仅映射及设备组合结果一致，分别得到 queryOnly、prepare、missingOrUnverifiedSource。预览前后 setup 字节一致，副本预览及失败前后源文件与恢复意图不变。开发断言通过 |
| RST-01-01～03、[SEL-03-06](../READINESS-SELECTION.md#old-sel-03-06)、[SEL-03-07](../READINESS-SELECTION.md#old-sel-03-07) · [independent](../../../crates/macaron-cli/tests/projects/data_rpc.rs) | 已授权遮盖版本与 CLI 一致，撤权拒绝，显式来源不改变默认配置 | 两次遮盖发布后，默认与设备计划一致，旧版按 ID 和显式映射一致。CLI 与 RPC 的版本、项目、设备、成员数、动作数、映射、目标根一致。越项目、未知设备、非法根、重复映射、副本路径、确认、混用设备和版本、原文及撤权后指定旧版均返回 -32000。Publish 连接断开。重新授予 RPC 阅读许可后旧版可预览。setup 与库文件对照不变。开发断言通过 |

### 写入与恢复读回

本次不增加原生写入。沿用 project_plan 的确认、重试与宿主读回，预览不等于实际恢复。仅覆盖本机已授权遮盖项目的业务 RPC。未验多设备排除规则、正式同步、跨平台、远端、独立包及完整产品验收，验收仍受阻。

## 7. 2026-12-28 分页与来源隔离复验

### 版本与验证条件

首轮静态自审覆盖 27e34af 至 1ee2e8700dbcf548019a3e67d63fc948a097474c，发现两个 P2。大项目响应可能超帧，第 6 轮相同内容的两库也不足以证明实际读取位置。本轮已整合 #85，基线 ba30a074ff8e6c522f39241ef9063297f651be03，沿用第 6 轮平台、官方宿主、临时目录与合成数据方案。相对基线 `git diff origin/main -- crates | shasum -a 256` 为 0bdb0593ac1ffb976b255b37fd3d06333147501a4f083a66f5cd62770d99c1ae。生产新增 190 行，测试新增 264 行，含 Core 内联测试。覆盖 TEST-10、TEST-12、TEST-37 的开发子集。

### 逐项实测

| 场景与定位 | 预期 | 实测与结论 |
|---|---|---|
| RST-01-01、RST-01-03 · [bounded_restore_pages](../../../crates/macaron-core/src/backup/restore/project.rs) | 限制整帧，不能混版、截断或漏项 | 合成 901 条决定，未分页大于 65536 字节。limit=100 拼接后逐项与原序列相同，每页按最大 u64 请求 ID 加换行不超过 65536 字节。变更授权、页长、版本或第 556 条决定均拒绝续页。两条各 40000 字节自动拆页，65536 字节单项或元数据拒绝。Core 断言通过，不代表宿主实跑 901 条 |
| RST-01-01、SEL-03-06 · [independent](../../../crates/macaron-cli/tests/projects/data_rpc.rs) | 真实 RPC 同版续页，默认版本推进后旧游标拒绝 | 追加三个合成会话，逐次发布。两成员时固定版本按 1 条分页，两页版本相同且拼接等于完整计划，末页游标为空。改为默认查询复用固定版游标返回 -32000。第三次发布后默认查询旧游标返回 -32000，重新预览为 3 条。每次读取均核对实际行长。第 6 轮权限断言同跑 |
| RST-01-02、RST-01-03、SEL-03-07 · [project_plan](../../../crates/macaron-cli/tests/restore/project_plan.rs) | 同库的两个有效来源可区分，失败不读默认库 | 首次发布留存 V1 副本，第二次留存 V2。默认库有 V2 时，旧副本默认 1 条，指定 V2 拒绝且无版本和结果。仅在测试库将变化的引用暂时还原到 V1，默认库指定 V2 无版本，显式 V2 副本返回原 V2 完整计划，3 个成员且含受限项，退出 1。前后默认计划仍为 V1，setup 字节及恢复意图不变。恢复引用后读回原 V2 计划及库文件。未改动宿主内部数据 |

### 执行与复跑

在 crates 运行 `cargo test --locked -p macaron-core --lib bounded_restore_pages`，1 通过、34 过滤。第 6 轮两项宿主命令初跑 2 通过。补强旧副本缺版时不返回计划的断言后，在根目录依次运行 pnpm check:rust、pnpm build:rust、pnpm test:rust，均退出 0。顶层 258 通过、0 失败、81 忽略，另有嵌套子进程 1 通过。app-server lib、CLI main、三组 doc-tests 均为零测试。

最后在 crates 运行 `cargo test --locked -p macaron-cli --test projects -- data_rpc::independent offline::restore::project_plan --ignored --exact --test-threads=1`，退出 0，2 通过、0 失败、65 过滤。debug macaron SHA-256 为 edc2984f8138e0bae21f7a0b191b0053f06966c1b319a6947da0b912364f52c7。未运行其余扩展用例、TS、远端 CI 和跨平台验收。仅开发层补证，保留第 6 轮其余缺口。
