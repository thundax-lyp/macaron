# SYN-03 恢复前汇总多来源候选并排除越权版本

[需求](../../10-requirements/REQ-SYNC.md#req-syn-03) · [分册](../READINESS-SYNC.md#syn-03) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-syn-03-01"></a>

## SYN-03-01 合并同版候选

<a id="unique-receive"></a>

### TEST-20 空白目标接收同版候选 2026-12-31

[需求](../../10-requirements/REQ-SYNC.md#syn-03-01) · [分册](../READINESS-SYNC.md#syn-03-01) · [测试](../../../crates/macaron/tests/sync/candidates.rs) · [聚合与复核](../../../crates/macaron-runtime/src/sync/sources/candidates.rs)

#### 版本与验证条件

- 基线 `d4d8e2f4314806e6162ecb5d3e3d23f1fecf2f28`，首轮被测差异 `git diff d4d8e2f4 HEAD -- crates | git hash-object --stdin` 为 `09c0f6f78202fd01350d0a15736ed2d082872919`。macOS 26.5.1 arm64，pnpm 12.15.0，官方 Codex 0.180.0 原生程序设置为 LA03_CODEX。临时 CODEX_HOME，每例单独的合成宿主、配置和 Local 库。
- 通过 project/create 绑定空项目。使用不同设备和比较键发布相同逻辑会话的两份 B1 和一份 A1，原文各含一轮用户和助手消息。另为非代表设备生成可独立核实的 A1 引用。复用预览判同依据，逐成员核实原文、媒体、项目业务字段、会话信息及记录引用，检查每个来源都覆盖同一组成员。只在判同之后选取稳定位置执行原有恢复确认。
- PR 返修后生产新增 233/290 行，测试新增 320/320 行，合计 553/610 行。限单项目 Local 首次接收，未实现分叉人工选主。未做正式验收、跨平台、远端存储或双机发布验证。

#### 断言与独立读回

| 场景 | 预期与实测 |
| --- | --- |
| Restore 与 Sync 各自接收 B1、B1 | CLI 对唯一版本只给出一次恢复确认。Restore 确认退出 0，再确认 verifyExisting 后复用原目标。Sync 确认退出 1 提示尚未发布，重试复核原目标且 changed=0，未推进共同版本。 |
| 重试后仅一个主项 | 两次重开唯一 created 回执，分别启动官方 App Server，通过 thread/read 核对同一目标及项目。注入内容不生成原生历史轮次，此时 turns 为空。通过 thread/resume 和 turn/start 续聊后，独立回环模型请求中 B1 恰好一次且无 A1。再次启动宿主，thread/list 无下一页，仅该目标，thread/read 含续聊消息。 |
| A1、B1、B1 | Restore 候选预览与 Sync 执行分别按正反序传入来源。Restore 写入口使用默认授权集合。三者均列两支，执行退出 1。thread/list 为空，未产生 created 回执。 |
| 确认失效 | 发出确认提示后仅替换非代表设备引用为 A1，另测新增授权 A1、撤销非代表设备授权。两条路径提交旧确认均退出 1，独立列表和创建回执均为空。 |

#### 执行与复跑

初次用 Node 包装入口导致初始化超时，改用原生程序。初版合成单条消息不满足恢复条件，补全助手回复。初次以原生列表和历史轮次直接检查注入内容失败，改为上述重启、续聊及模型请求对照。Sync 重试初次仅得通用错误，现由已验证的交接关联逐项返回原目标。

- 在 crates 运行 `cargo test -p macaron --test projects -- --ignored --test-threads=1 candidates:: initial_roundtrip project_plan`。10 项中 8 通过，含两个新增用例和 project_hundred。project_plan_replay 与 missing_companion 在 fixtures/machine.rs:71 启动 CLI 时分别报 No such file or directory 和 Malformed Mach-o file。当时另有同目录构建，可能与产物替换有关，未确认原因。直接运行同一测试程序加 `--ignored --exact candidates::missing_companion batch_recovery::project_plan_replay --test-threads=1`，2 项通过。原 Cargo 命令追加 `--skip project_hundred` 复跑 9 通过、0 失败、151 过滤。无零测试专项。
- 根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust、pnpm check:repo 通过。Workspace 按结果行统计 298 通过、0 失败、175 忽略，另有提交前搜索专项 1 通过。零测试目标为 macaron 主程序、macaron_web_server 库及六个文档测试目标。分支保护要求 check，审批数 0。未运行 GitHub CI。

#### 自审返修与最终复验

- 首轮静态自审范围为上述基线到 `1d1bb0d82f228094d30ce266ee36306e3e3ebba6` 全部差异。发现 P1，获准设备仅持有其他项目时会阻断单项目 Restore。现仍固定全部参与设备的引用版本与目录摘要，仅将实际持有目标项目的设备计入覆盖数。缺失或无法核实的设备引用仍停止。
- 建 PR 前被测差异按同一命令计算为 `4e533837c5d1cd06fb646d23cdb27e4cc4e0fdc0`。同一环境运行 `cargo test -p macaron --test projects -- --ignored --test-threads=1 candidates:: initial_roundtrip project_plan --skip project_hundred`，9 通过、0 失败、151 过滤。复验上表全部断言，Restore 正例增加一台仅持有其他项目的获准设备，目标预览仍为两处来源且无第三台标识，首次引入、重试及续聊均只读回同一个目标。百会话单来源仅计首轮结果。
- pnpm check:rust、pnpm build:rust、pnpm test:rust 复跑均通过，298 通过、0 失败、175 忽略、8 个零测试目标及提交前专项 1 通过。未执行正式验收。

#### PR 147 单来源回归复验

- [P2 意见](https://github.com/thundax-lyp/macaron/pull/147#discussion_r5106887739) 对应 9f82e473。目标项目仅有一个来源时，其他获准设备不应触发空白目标限制。现按核实后的项目来源数进入聚合，单来源沿用原有发现和恢复流程。
- 同一基线与环境，第一轮 PR 返修 Rust 差异摘要 `d412bb2789a50e48f7b5e659fa75e762f15551cb`。复跑上节跳过 project_hundred 的定向命令，10 通过、0 失败、151 过滤。新增 single_source_with_unrelated_project，绑定目标已有独立会话，授权设备分别只持有 P、Q。默认 Restore P 确认退出 0，重启官方宿主后 thread/read 分别读回原会话与新目标，ID 不同且项目一致，原会话有历史轮次，新目标处于零轮交接状态。前述多来源正反例均通过。
- pnpm check:rust、pnpm build:rust、pnpm test:rust 通过，298 通过、0 失败、176 忽略、8 个零测试目标，另有提交前专项 1 通过。正式验收仍未执行。

#### PR 147 本机来源回归复验

- [第二轮 P2](https://github.com/thundax-lyp/macaron/pull/147#discussion_r5106937358) 对应 8ed56cf6。只有本机持有目标项目时，对端匹配数为零，原先会误报来源歧义。现在不足两个匹配对端时沿用原发现流程，仍须唯一选中目录。
- 同一基线、环境及摘要命令，Rust 差异 `16c52fc10a332b9144076f3516012484dbff6a0a`。在 crates 执行 `cargo test -p macaron --test projects -- --ignored --test-threads=1 candidates:: initial_roundtrip project_plan --skip project_hundred same_device_default`，13 通过、0 失败、148 过滤，含上轮全部 10 项。[本机 Default 项目恢复](../../../crates/macaron/tests/project/scope.rs) 增加两台获准且只备份无关项目的设备。项目恢复及按快照重试均复用唯一创建回执的目标。官方 thread/read 核对源仍未分配、目标绑定和目录正确，续聊后 thread/list 仅一条活动目标，归档列表为空，测试库字节不变。
- pnpm check:rust、pnpm build:rust、pnpm test:rust 通过，298 通过、0 失败、176 忽略、8 个零测试目标，另有提交前专项 1 通过。未扩大正式验收范围。

<a id="开发验证"></a>
### 开发验证 2026-12-29

#### 版本与验证条件

- 基线 `03d22424b25f079721818876dee939b483d28547`，被测 Rust 差异 `git diff 03d22424 HEAD -- crates | git hash-object --stdin` 为 `fc1a2010a6942c3c04322ab219743ccbfc1d41e9`。macOS 26.5.1 arm64，Cargo 1.99.1，pnpm 12.15.0。
- TEST-17、TEST-20 的候选预览子集。[专项用例](../../../crates/macaron/tests/sync/candidates.rs)用临时 HOME、CODEX_HOME 与 Local 存储。官方 Codex 0.180.0 stdio 初始化后通过 project/create、thread/start、turn/start 和本机回环模型创建合成样本。版本对照另用 Core 合成发布与完成记录，未读取原生持久化数据。
- 三个独立的同数据集空库分别发布 A 和 Default、Default 和 C、D，再合并测试库发布对象和设备引用。空白接收端授权三台。此样本不验证已有批次的首次加入。

#### 执行与复跑

在 crates 目录设置临时 CODEX_HOME，LA03_CODEX 指向上述原生可执行文件。执行 `cargo test -p macaron-cli --test projects syn03 -- --ignored`。每轮重建样本，结束后移除临时测试目录。CLI 使用 `restore --candidates --dry-run --json`，RPC 使用本机 DataServer 的 Initialize 和 RestoreCandidates。

| 断言 | 预期与实测 | 结果 |
|---|---|---|
| 三来源汇总 | 逐个比对 5 个原生会话 ID，4 个项目均出现，共享项目 2 条。限定该项目及第二、第一、第二台只得 2 条。首批固定为第一台的 2 个项目 | 符合 |
| 判同与选择 | 两条合成会话各有 A、B、D、B 四处发布，比较键各异。逆序并重复来源后输出一致。逐版比对来源 UUID、项目与快照，位置数分别为 1、2、1，各有一个 choiceRequired，无确认项 | 符合 |
| 来源变化 | 未授权同版无设备和快照泄露。授权后并入 B，排除后同一 RPC 连接返回初始集合。排除时显式设备拒绝，固定已授权快照仅 1 处，撤权后 CLI 退出 1，原连接固定读取也拒绝 | 符合 |
| RPC 边界 | Read、Both、Publish、Sources、SyncPreview 旧令牌均无法调用，新令牌无法调用 RestorePreview。跨项目、空数组、null、混入未知 UUID、混用快照与来源及确认参数均拒绝。270 成员 CLI 结果超过 65536 字节，RPC 返回错误，无截断结果 | 符合 |
| 不完整 | 移除已选设备引用，默认 CLI 退出 1，无数据，显式其余范围保持不变。另移除一个成员回执，CLI 退出 1，只保留可核实的另一成员，complete=false，RPC 数据相同 | 符合 |

#### 写入与恢复读回

每次 CLI 预览前后递归比较 .macaron 文件摘要及测试库逐文件字节。RPC 正向和非法参数组也做前后对照，均相同。来源配置操作另由后续独立 CLI 或原 RPC 连接重读。无恢复写入、选主、发布或基线推进，未执行重启恢复。

#### 限制与复验

初轮低层发布缺少完成记录，Restore 拒绝。补齐合成完成记录后 versions 单测通过。多项目初轮及诊断重跑在已有批次库加入发布时失败，改用同数据集独立空库后 projects 单测通过。最终专项 2 通过、0 失败、93 过滤。另跑 sel03::single_device 基线对照 1 通过。未进行正式验收、跨平台验证、真实数据或远端存储测试。

根目录 pnpm check:rust、pnpm build:rust、pnpm check:repo 通过。pnpm test:rust 首轮汇总外壳使用 zsh 只读变量 status 退出 1，测试日志完整。修正汇总变量后以独立临时 CODEX_HOME 复跑，退出 0，两轮均 269 通过、0 失败、109 忽略。零测试目标为 App Server 库单元、CLI 主程序单元和三个 crate 的文档测试。按新增行统计，生产 312/460，测试 406/490，总计 718/950，不含文档。

<a id="部分批次"></a>

<a id="evidence-syn-03-02"></a>

## SYN-03-02 首次选主

<a id="primary-choice"></a>

### TEST-20 空白目标首次选主 2026-12-31

[需求断言](../../10-requirements/REQ-SYNC.md#syn-03-02) · [分册状态](../READINESS-SYNC.md#syn-03-02) · [CLI 样本](../../../crates/macaron/tests/sync/candidates.rs) · [分叉核对](../../../crates/macaron-runtime/src/sync/sources/candidates/choice.rs) · [提交与读回](../../../crates/macaron-runtime/src/restore/project.rs)

#### 被测版本和入口

基线 a6a88c3d6162b057398e7e3fccfd55b4772ff23c。以 `git diff a6a88c3d HEAD -- crates | git hash-object --stdin` 定位 Rust 差异，摘要 930f01092e3af7c98390d0f72b4b23af2fb57037。生产新增 266 行，测试新增 151 行。macOS 26.5.1 arm64，pnpm 12.15.0，LA03_CODEX 指向官方 Codex 0.180.0 原生程序。临时 CODEX_HOME，每例独立宿主、配置和 Local 库。以项目绑定和相同逻辑会话构造四台设备的 A1、B1、D1、B1，使用不同设备密钥和快照。通过项目 Restore 加逐根映射、项目 Sync 的正式 CLI JSON 入口分别执行 primary_restore 和 primary_sync。

| 断言 | 预期与独立读回 |
| --- | --- |
| 仅元数据不同、严格前缀、证据不足 | 逐一加入改项目名称的 B1、追加完整轮次的 B1、轮次中断的 Z1。两入口均暂停，无确认项，无目标创建回执，thread/list 无活动目标。 |
| 选项身份与暂缓 | 每次待选响应恰有一个 primary，提供三版和 defer。通过两台 B 设备的 locations 识别 B1。暂缓前后递归核对配置与存储对象未变。序号 1 无效。 |
| 复核 | 仅替换一份 B1 的设备引用为另一有效版本，或撤销 D1 授权，原 B1 决定均退出 1，无目标创建回执，thread/list 为空。撤权后的提交未改配置。 |
| 采用与重试 | 重新授权后以新确认 ID 和固定选项值选择 B1。Restore 退出 0，Sync 已接收但未发布共同版本，退出 1。重启 CLI 后未再出现 primary，重放旧决定退出 1。Restore 经 verifyExisting 复核同一目标且 reused=true。Sync 逆序指定四台来源，目标 ID 相同且 changed=0。 |
| 内容与数量 | 单个 primary 记录、单个 created 回执。thread/read 核实目标项目和续聊前空原生轮次。thread/resume 后追加 CONTINUE，通过合成模型请求读回 B1 恰好一次，无 A1 或 D1。thread/list 仅一条活动目标，thread/read 读回新增轮次。 |

#### 开发过程与限制

首轮 2 项中 Sync 通过，Restore 错拒重试复核。修正已采用目标与 created 回执比对，保留 verifyExisting。新增配置对照时误用只读平面目录的辅助函数，2 项均报 IsADirectory，改用递归 macaron_state 后 2 项通过。该轮仅验证 Local 单项目、单逻辑会话。多会话分别选主见[独审返修](#independent-primary)。侧支发布、跨平台与正式验收未验证。

在 crates 执行 `cargo test --locked -p macaron --test projects -- --ignored --test-threads=1 candidates:: initial_roundtrip project_plan --skip project_hundred same_device_default`。首次 13 通过、2 失败，same_version_sync 与 single_source_with_unrelated_project 在 fixtures/machine.rs:71 启动 CLI 时遇到 Malformed Mach-o file。同目录仍有构建，未确认因果。构建结束后未改代码，原命令单独复跑退出 0，15 通过、0 失败、148 过滤，含本机及单来源回归。

根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust、pnpm check:repo 通过。默认回归 298 通过、0 失败、178 忽略，提交前搜索专项 1 通过。零测试目标为 macaron 主程序、macaron_web_server 库和六个文档测试目标。未运行 GitHub CI。

#### 首次静态自审返修

自审范围 a6a88c3d 至 ca27763343daa121b62e8d1446d478f823266f4b，首次未通过。三个问题分别为旧前缀阻断独立分叉、确认受默认源根影响、原生就绪后缺少采用回执不能恢复。按同一基线及摘要命令，返修后 Rust 差异 b2952c20c933e613008a01a9533525c50389661a，生产新增 367 行，测试新增 239 行。

沿用上文隔离环境和命令，最终专项退出 0，17 通过、0 失败、148 过滤。pnpm check:rust、pnpm build:rust、pnpm test:rust、pnpm check:repo 均通过。默认回归 298 通过、0 失败、180 忽略，零测试目标同上，提交前搜索专项 1 通过。新增 interrupted_primary_restore 与 interrupted_primary_sync，使用同一逻辑会话，故障限合成配置目录。

| 断言 | 预期与独立读回 |
| --- | --- |
| 严格前缀与独立分叉共存 | 在 A1、D1 和两份 B1 上加入 B1 的完整后继。选项只含三条末端历史及暂缓，两个 B1 来源均不在可选位置。仅业务内容相同且共同部分轮次与记录一致才允许排除旧前缀。 |
| 非默认版本的源根 | A 和 D 使用各自不同的源根，按设备 ID 排序避开首台，依据来源与根目录选择 A 或 D。Restore 使用原命令的绑定目标，Sync 反序列出五台来源。thread/read 读回同一目标项目，续聊请求仅包含所选分叉一次，另外两支均为零。 |
| 原生就绪与采用回执之间中断 | CLI 保存选择意图后，在最终采用文件位置创建目录阻断写入，退出 1。移走空目录，确认 ready 存在。篡改合成 created 目标 ID 后拒绝恢复，无确认及采用记录。还原后启动新进程，未再询问 primary。Restore 复核既有目标，Sync 返回 changed=0。补记的 target 与唯一 created 一致。再次重启仍无选主询问，撤销后继来源授权后旧选择不得复用。thread/list 和续聊内容读回保持唯一。 |

选择意图只含版本引用及来源范围和目标绑定摘要。缺少原生 ready 的不确定写入仍按原生恢复规则暂停。本次故障注入覆盖最终记录不可写，未在原生注入中途终止宿主。

#### 跨入口重试与回执发布

第二轮静态自审覆盖 a6a88c3d 至 bf1ec2c972c5c25963096b79d9c9fb980abd0ab9，原三项已补证，发现跨入口范围不一致和最终文件可能半写，未通过。返修采用实际同步项目 ID 核对来源版本，选主确认仍区分入口。选择意图与采用回执均在配置锁内先写同目录临时文件，完整同步并确认目标不存在后，使用现有 publish_record 发布并读回。

同一基线和摘要命令，Rust 差异 cac89a22a8c8ebe1c7eb4c51989117bc3a96cb50。累计生产新增 377 行、测试新增 273 行。pnpm check:rust、pnpm build:rust、pnpm test:rust、pnpm check:repo 均通过，默认回归 298 通过、0 失败、180 忽略，零测试目标同上，另有提交前搜索专项 1 通过。沿用上文环境及专项命令，退出 0，17 通过、0 失败、148 过滤。

- 四个选主用例分别在同入口重试后切换入口。Restore 转 Sync 读回 changed=0，Sync 转 Restore 确认 verifyExisting 后读回 reused=true。两向都没有 primary 询问，目标 ID 和采用记录不变，created 仍只有一份。最后续聊仅带入原选内容一次。
- 两个中断用例在阻断发布后读回完整临时记录，核实目标与 created 相同，再截断临时记录模拟中途停止。重新执行忽略未发布记录，依据原意图及原生就绪证据完成补记。模拟只改测试配置，不操作原生会话文件。

#### 确认前目标变化

第三轮静态自审覆盖 a6a88c3d 至 b601649d7fd12da8de4d5ccabde4812871892dd6，跨入口和回执发布已补证，尚缺提示后目标新增会话的实测。仅补测试和文档。沿用同一基线、摘要命令、环境和专项命令。Rust 差异 6b0473f1f445143b7820072522adfd23b3c94296，累计生产新增 377 行、测试新增 337 行。

changed_target_restore 与 changed_target_sync 在收到 primary 后，通过官方 thread/start 和合成轮次占用原空项目，原 B1 答复均退出 1、success=false，无确认项。前后分别通过 thread/list 核实活动列表仅原目标、归档列表为空且均无下一页。thread/read 读回 SCOPE_TEST，完整轮次逐项相同。逐文件对照配置和 Local 库不变，未出现 intent、created、ready 或采用记录。

专项 19 通过、0 失败、148 过滤。pnpm check:rust、pnpm build:rust、pnpm test:rust、pnpm check:repo 均通过。默认回归 298 通过、0 失败、182 忽略，零测试目标同上，提交前搜索专项另 1 通过。正式验收状态不变。

<a id="independent-primary"></a>

#### TEST-20 同项目多会话独立决定 2026-12-31

首审版本 7b3d8523207bbab167d8d95b5f4d1345a85103d2 已通过单会话补证静态复审。独审指出项目级单成员限制会阻断其他会话，原「已实现」缺多会话依据。返修后以逻辑会话 ID 关联候选、确认和接收动作，写前逐项复核。分册按以下两入口实测登记，正式验收未判定。

仍以 a6a88c3d 为共同祖先，沿用本节环境、Rust 差异摘要命令和专项命令。差异 fb60528309ffcf57ee21d4e75e2f3e6bf40c3aad。原估算生产 540 行、测试 450 行，实际新增 586 和 537 行，分别多 46 和 87 行，合计 1123 行，偏差 133 行。偏差来自分项计划、逐项复核、跨会话误答保护和独立读回。

| 样本及入口 | 预期与实测 |
| --- | --- |
| independent_restore、independent_sync | 两来源同项目，T1 含 A1 与 B1，T2 均为 COMMON。按 threadId 识别一项选主和一项普通恢复。仅暂缓 T1 后配置不变。同时暂缓 T1 并确认 T2 后只产生一个 created，T1 无目标。再为 T1 选择非默认来源，目标与 T2 不同，created 增至两份。 |
| two_choices_restore、two_choices_sync | 两会话各有两条分叉。将第一项选项值用于第二项，整组拒绝，配置与回执不变。分别对 T2、T1 提交不同来源的决定，得到两个独立目标。 |
| 重启与内容 | 四例重启 CLI 后无 primary。Sync 直接读回两目标，Restore 分别确认复核，两个 ID 均与首次接收相同，仍只有两份创建回执。分别通过 thread/read 核对项目、thread/resume 续聊，合成请求中各自选中内容仅一次，其他三种内容均未带入。thread/list 返回两条活动会话，无下一页。 |

专项退出 0，23 通过、0 失败、148 过滤。pnpm check:rust、pnpm build:rust、pnpm test:rust、pnpm check:repo 均通过。默认回归 298 通过、0 失败、186 忽略，零测试目标同上，提交前搜索专项另 1 通过。

#### 同批根映射与终端结果复验

静态复审 7b3d8523 至 c6e60222f6d147c5de299546f407593614cc2f31，独审提出的分项接收和状态依据已有补证。复审发现同批首项保存映射后，后一项的确认可能过期，另有 Sync 终端遗漏逐项结果。返修在分项确认中对照完整映射记录。已绑定同一目标、相同根对应关系和相同映射标识时无需批准重复写入。不同的旧映射仍参与确认。Sync 人读输出增加逐项结果。

沿用本节环境、命令及共同祖先 a6a88c3d，Rust 差异 ac37c06a48b16b16c1f8502145223f08835d6658。该轮生产新增 618 行、测试新增 596 行，分别比原估算多 78 和 146 行，合计 1214 行，偏差 224 行。

- together_restore、together_sync 各用两个空项目，分别固定分叉项排序在同版项之前或之后。同批选择默认代表来源分叉和确认同版项，两项使用相同的来源映射。两种顺序均读回两个目标，重试未再询问选主，逐条续聊仅带入各自原文，活动会话两条。
- independent_sync 通过非 JSON 命令同时暂缓分叉项并确认同版项，退出 1。stdout 中按逻辑 ID 读回两行，分别为 deferred 和 prepared=true 且含目标 ID，随后通过重启和原生读回核对。独立执行包含上述两项和两项 independent 用例的专项，4 通过、0 失败、169 过滤。

完整专项退出 0，25 通过、0 失败、148 过滤。pnpm check:rust、pnpm build:rust、pnpm test:rust、pnpm check:repo 均通过。默认回归 298 通过、0 失败、188 忽略，零测试目标同上，提交前搜索专项另 1 通过。

静态复审 c6e60222 至 1eae707895ae899fba10a7d29a6810a6e7b0f95b，发现单根简写映射仅在分叉项补全来源根，同批同版项仍可能确认失效。返修后逐项根据唯一源根补全简写，显式映射仍检查来源。沿用本节环境、命令和基线，Rust 差异 4dd707405879796cd0e1e8aeb026677ad25674fb。新增 together_shorthand_restore 使用 --map 项目ID=目标目录，在两种排序下均接收两项并重试读回相同目标，续聊内容与列表检查同上。专项 26 通过、0 失败、148 过滤。pnpm check:rust、pnpm build:rust、pnpm test:rust、pnpm check:repo 均通过。默认回归 298 通过、0 失败、189 忽略，零测试目标同上，提交前搜索专项另 1 通过。

#### 整合 main 后复验

分支 6b03e8906e039e03c7b94a3b12c8e6f76860cf00 整合 main c5138113ce1acb02dd9a37d1a7534f20754fea95。解决 Sync 来源观察冲突时保留实际选中的设备和最新快照，先按完整清单统计，再按逻辑会话限定接收。等待选主时不记录默认代表。按 `git diff c5138113 HEAD -- crates | git hash-object --stdin` 定位整合后的 Rust 差异，摘要 e7e308781537c2fd66eb007e54cc0231b84cda1d。生产新增 630 行、测试新增 607 行，分别比派单估算多 90 和 157 行，总计 1237 行，偏差 247 行。新增覆盖多会话独立决定、映射顺序、终端读回和基线统计整合。

沿用隔离环境，在 crates 执行 `cargo test --locked -p macaron --test projects -- --ignored --test-threads=1 candidates:: initial_roundtrip project_plan --skip project_hundred same_device_default initial::status_mixed_coordination initial::initial_masked_and_revoked initial::initial_pairs initial::offline_status`，30 通过、0 失败、148 过滤。前述 26 项均复验，另含单来源混合状态、遮盖和撤权、相邻版本及离线状态。100 会话样本读回 80 已同步、20 仅查询，补原文后 80 已同步、20 待核实，未推进基线。该状态对照不代表多来源已经发布共同版本。

pnpm check:rust、pnpm build:rust、pnpm test:rust、pnpm check:repo 均通过。默认回归 300 通过、0 失败、193 忽略，零测试目标同上，提交前搜索专项另 1 通过。

#### 项目预览和多来源状态读回

静态复审 c5138113 至 d7fd3815cbb871900cdc28c28408f33571978346，简写映射已有补证，项目预览字段丢失且缺多来源状态读回。修复后同基线差异 aa0d9f7dd0abfd1f48d5ec56298bfee69d8e4e3e。首次编译因 paused 可见性不足报 E0616，未执行测试。修正后 independent 两例通过，过滤 176 项。沿用整合复验命令去掉 initial::status_mixed_coordination，29 通过、0 失败、149 过滤。pnpm check:rust、pnpm build:rust、pnpm test:rust、pnpm check:repo 均通过。默认回归 300 通过、0 失败、193 忽略，零测试目标同上，提交前搜索专项另 1 通过。

- Restore 缺映射时 dry-run 返回 mappingRequired=true。补齐后核实 preview=true、一个项目、两条会话、来源设备及快照、映射及目标根。仅有一个可执行动作，另一项明确列出两个候选和 choiceRequired，无确认项且配置不变。
- Sync 预览及仅暂缓后 status --offline 无来源范围和版本。T2 接收后读回默认代表设备及其快照，T1 选择另一来源后读回实际设备及快照，重启重试后保持。每次观察总数均为 2、待核实 2、已同步未知。独立读回共同版本记录始终为空。

#### 来源分页整合后复验

d90f18e836cff911a517013c1504270164d1a68e 整合 main 39ef7fdccd1829172fba3f36b3bd58df395e4a8f，保留完整来源清单数量和成员分页。以 `git diff 39ef7fdc HEAD -- crates | git hash-object --stdin` 定位差异 cf3458b3a7e3a75557d07461e817a9cc02695a45。生产新增 676 行、测试新增 661 行，分别比原估算多 136 和 211 行，总计 1337 行，偏差 347 行，含两轮主线整合、预览和统计补证。

同一环境在 crates 执行 `cargo test --locked -p macaron --test projects -- --ignored --test-threads=2 candidates:: initial_roundtrip project_plan --skip project_hundred same_device_default initial::initial_masked_and_revoked initial::initial_pairs initial::offline_status`。首轮 28 通过、1 失败，interrupted_primary_sync 补记采用回执后来源状态仍为 unknown。补记成功后更新对应来源观察，原命令复跑 29 通过、0 失败、149 过滤。T2 独立接收、T1 改选另一设备及重试后，status --offline --limit 17 逐页读回两个逻辑 ID，均为 unverified，逐字段复算与汇总一致。中断恢复后同样按单成员清单读回，来源状态为 stale。未复跑单来源百会话样本。

pnpm check:rust、pnpm build:rust、pnpm test:rust、pnpm check:repo 均通过。默认回归 300 通过、0 失败、193 忽略，零测试目标同上，提交前搜索专项另 1 通过。

#### 逐会话重试与创建边界

dd08a0d2 自审指出项目级快照换版会阻断已采用项，登记前中断也无法继续。沿用上节 macOS CLI 隔离环境、构建和 projects 命令。相对 39ef7fdc 的 crates 差异摘要为 71a31d81dcd6e3d30b1b8016042a3384f24b3887。仅记录版本、证明摘要和绑定，不持久化原始内容。

- independent_restore 与 independent_sync 在选中来源连续发布两版。只改 T2 后，Restore 确认复核、Sync 重启复核均读回 T1 原目标。再改 T1 时不返回原目标或该项确认。created 保持两条，RPC 分别续聊核对内容，thread/list 仅两项。提交前仍绑定完整预览。
- interrupted_primary_restore 与 interrupted_primary_sync 在选择意图后阻断私有范围记录，独立读回未创建。移除障碍后仅确认恢复。原生创建后暂移 ready，再启动无确认且未补记采用，放回后继续核对错误目标、就绪后恢复、唯一目标与续聊内容。未模拟原生服务在创建调用内崩溃。
- 增补故障注入前定向 4 通过。直接预置 restore 范围记录的三轮各 2 失败，已有登记保护使选择无法提交。改为登记前私有暂存。重写 ready 后复核两项失败，改为原文件移出再放回以保留权限。最终中断专项 2 通过、0 失败、176 过滤。首轮 cargo check 的字段可见性错误已修正。

最终按上节原命令专项 29 通过、0 失败、149 过滤。pnpm check:rust、build:rust、test:rust、check:repo 通过，默认 300 通过、0 失败、193 忽略，预提交专项 1 通过，零测试仍为 macaron 主程序、macaron_web_server 库及六组文档测试。累计生产新增 749 行、测试新增 794 行，对照 540 和 450 的估算分别增加 209 和 344 行，总计 1543 行，增加 553 行。偏差来自按会话独立决定、恢复链路、主线整合及正反例。

40c375b 整合 main cd9c3abf214dfdc81aace67a9d8ecbe8d67a5f85 后，以 `git diff cd9c3abf HEAD -- crates | git hash-object --stdin` 核对差异仍为 71a31d81dcd6e3d30b1b8016042a3384f24b3887。相同命令复验专项 29 通过、0 失败、150 过滤，默认 301 通过、0 失败、194 忽略，零测试目标同上，预提交专项 1 通过，check:rust、build:rust、test:rust、check:repo 通过。

#### 登记前换版与截断恢复

ffa85d0 静态自审后整合 main e3d75f5467a0527c10c8e8493f4cafe63f2a1130。`git diff e3d75f54 HEAD -- crates | git hash-object --stdin` 为 fccc32b7314eb332139456ded58a500691ea644b。累计生产新增 773 行、测试新增 827 行，较估算分别多 233 和 377 行，共 1600 行，偏差 610 行。本轮增量限登记前意图与私有范围的原子发布、双入口反例。

沿用上节环境，在 crates 执行 `cargo test --locked -p macaron --test projects -- --ignored --test-threads=1 candidates::interrupted_primary`。两入口均先阻断私有范围记录，保留意图。替换非代表来源为有效异版，原恢复确认与原选主确认均不能创建，RPC 列表为空。重新预览要求选主，显式重选后在登记前保留截断的私有范围记录。重启仅需确认恢复。缺 ready 时不再次创建，恢复后核对唯一 created、原生目标、续聊内容及跨入口重放。首轮误读范围暂存文件，0 通过、2 失败。按采用回执路径定位暂存文件并提前检查私有路径后，2 通过、0 失败、179 过滤。未开放对登记损坏或原生创建结果未知的自动重试。

按上节同一组回归命令复验，专项 29 通过、0 失败、152 过滤。pnpm check:rust、build:rust、test:rust、check:repo 通过，默认 302 通过、0 失败、195 忽略，预提交专项 1 通过，零测试仍为 macaron 主程序、macaron_web_server 库及六组文档测试。

#### 多项 Sync 校验后补记

独审复审指出 c986a8c 的分项计划可能提前写入。以 main e3d75f5467a0527c10c8e8493f4cafe63f2a1130 为基线，`git diff e3d75f54 HEAD -- crates | git hash-object --stdin` 为 310708afbf98017943fec74810b10dd59fa9f7ea。累计生产新增 793 行、测试新增 928 行，合计 1721 行，比原估算多 731 行，本轮增加分项只读隔离及组合场景读回。

沿用本节 macOS CLI 隔离环境，crates 下执行 `cargo test --locked -p macaron --test projects -- --ignored --test-threads=1 candidates::pending_adoption_sync`。T1 已有 ready，移走采用回执，T2 待选。将 T2 答复分别与未知 ID、已消费的 T1 答复合并提交。两次均退出 1，未补记。前后递归比对配置文件摘要及测试存储文件字节，离线状态除查询时间 checkedAt 外一致，含来源观察时间、版本及范围。逐次核对唯一 created、RPC thread/read 的目标 ID 对应零轮内容。无参数 Sync 重试两次，只补记一次，采用回执字节和修改时间稳定，T1 返回 unchangedVerified 且仅 T2 待定。确认 T2 后逐项复核，分别续聊核对 A1 与 COMMON，thread/list 读回两项。

前两轮各 1 失败。零轮目标未出现在 thread/list，改用创建回执与直接 RPC 读回并保留续聊后枚举。第二轮离线查询时间自然变化，排除该字段后 1 通过、0 失败、181 过滤。

上节原命令并发 2 回归首轮 29 通过、1 失败、152 过滤。interrupted_primary_sync 中换版样本和 A1 合并，随机设备顺序导致固定来源不一定为首个位置。中断样本的换版内容改用独立 ALT，续聊增加排除 ALT 的断言。原并发复跑 30 通过、0 失败、152 过滤。pnpm check:rust、build:rust、test:rust、check:repo 通过，默认 302 通过、0 失败、196 忽略，预提交专项 1 通过，零测试目标同上。

16e3c0cb 整合 main 122e4e90ecfb910a384a86881b1fbe0f20f36fb5，按 `git diff 122e4e90 HEAD -- crates | git hash-object --stdin` 核实摘要仍为 310708afbf98017943fec74810b10dd59fa9f7ea。沿用上述命令及隔离环境，专项 30 通过、0 失败、152 过滤，默认 302 通过、0 失败、196 忽略，零测试目标同上，预提交专项 1 通过，check:rust、build:rust、test:rust、check:repo 通过。

当前覆盖已授权来源均含这组逻辑会话的单项目 Local。来源项目并集、侧支发布及正式验收未计入本项结果。

历史预览样本仅检查 choiceRequired，见[多来源预览、反序与拒读，不含选主执行](#开发验证)。

<a id="evidence-syn-03-03"></a>

## SYN-03-03 多来源集合

### 固定部分批次复验 2026-12-29

首轮静态自审覆盖基线 03d22424 至 19542ca5 全部 12 个文件。P2 指出固定批次只看已覆盖项目，遗漏批次自身的 partial。修复后同基线 Rust 差异摘要为 `7d70d73b5bf5c63ece862ed65c82058426d7626c`。沿用「开发验证」环境、隔离和复跑命令，重建全部样本。

范围限制 新增 partial_batch。在临时目录通过官方 RPC 创建并绑定第二项目，调用 project/delete 移除它。CLI 确认原文备份退出 1，published=true，gaps 包含被移除项目。另起 CLI 进程固定返回的批次 ID，退出 1，complete=false，仅含第一项目，首条会话与预置 ID 一致。独立签发的 RestoreCandidates 返回 success=false，data 与 CLI 相同。改用第一项目快照 ID 后退出 0，complete=true。CLI 和 RPC 预览前后本机配置树摘要及测试库字节一致。未执行恢复写入。

专项 3 通过、0 失败、93 过滤。验收缺口同「开发验证」。
根目录 pnpm check:rust、pnpm build:rust 和 pnpm test:rust 均退出 0。工作区 269 通过、0 失败、110 忽略，5 个零测试目标同「开发验证」。

<a id="混合快照"></a>
### 部分采集与遮盖版复验 2026-12-29

静态复审 03d22424 至 a1a28b1 确认批次修复，另发现两项 P2，部分采集时整版跳过、遮盖版缺少跳过原因。改为共用逐成员原文证明，历史检索继续要求项目采集完整。按「开发验证」同基线和命令核对 Rust 差异摘要 `175459a82af47528fc6bb83b45b0eafe0e052101`。

沿用「开发验证」环境及专项命令重建样本，3 通过、0 失败、93 过滤。范围限制/03 的 versions 用例增加两个独立设备。混合快照含 a 的 B 版原文、b 的遮盖版，第三个成员元数据无效。另一设备两项均遮盖。CLI 与同一连接的 RestoreCandidates 逐项对照如下。

- 混合来源与完整来源的 A、B 版共同预览。CLI 退出 1，complete=false，不显示未发布成员。a 有两版，choiceRequired=true，其中 B 版保留两处设备和快照引用。跳过清单仅有混合快照的 b，原因为 maskedOnly。
- 只选两项均遮盖的设备，CLI 退出 1，候选线程为空，跳过两项均为 maskedOnly。另移除成员回执时原因为 unreadable。两类 RPC 数据与 CLI 一致。本机配置树摘要及测试库存储字节不变。
- 将同一混合快照交给 #91 的 search_snapshots，success=false，命中版本 equivalence=unknown。未因 Restore 支持逐项判同而扩大历史检索判同范围。

同环境在 crates 执行 `cargo test -p macaron-cli --test projects qry03 -- --ignored --test-threads=1`，5 通过、0 失败、91 过滤。根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0，269 通过、0 失败、110 忽略，5 个零测试目标同「开发验证」。未执行选主、恢复写入及正式验收。

<a id="相邻记录缺失"></a>
### 相邻原文完成记录缺失复验 2026-12-29

静态复审核对 03d22424 至 87af50b 全部 13 个文件，确认「部分采集与遮盖版」两项修复。另发现 P2，相邻历史完成记录缺失会阻断已核实的当前快照。修正后同基线 Rust 差异摘要为 `4b99fde9c7d2195eb6c4b2fc6a7499b90389e7af`，生产新增 362 行、测试 571 行，较原分项少 98 行、多 81 行，总计 933/950。

范围限制 使用「开发验证」环境及命令。新增 missing_companion，用一条合成会话先后发布原文和默认遮盖表示。两个快照 ID 不同，正常默认预览引用前一版原文。仅移除其发布完成记录，CLI 默认预览退出 0，返回最新快照 ID 和原会话 ID，RPC 结果相同。显式固定旧版时 CLI 退出 1 且无数据，RPC 拒绝。两入口预览前后配置树摘要和存储字节相同。首次运行 3 通过、1 失败，测试误读单项目回执为批次数组，改读 data.snapshotId 后 4 通过、0 失败、93 过滤。

本轮仅改 Restore 相邻版本选择，未改逐成员证明及历史检索，沿用「部分采集与遮盖版」 #91 专项证据。正式验收缺口不变。
根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 通过，269 通过、0 失败、111 忽略，5 个零测试目标同「开发验证」。

<a id="相邻回执缺失"></a>
### 相邻原文逐成员读回复验 2026-12-29

静态复审核对 03d22424 至 31c76f9 全部 13 个文件，确认完成记录缺失时的回退，指出仍须验证相邻原文成员回执。改为仅采用实际读回通过的相邻同版原文，其余逐成员核对当前版本。合并样本库复制和批量发布的重复准备代码。同基线 Rust 差异摘要 `c246d415cfb36010b37cbd38937ef00c14b30f2e`，生产新增 384 行，测试新增 566 行，较原分项少 76 行、多 76 行，合计 950/950。

范围限制 沿用「开发验证」环境和命令，专项 4 通过、0 失败、93 过滤。missing_companion 分别移除原文成员回执、发布完成记录，每次恢复原文件后再测下一种。两次默认 CLI 均退出 0、complete=true，快照引用为当前版，线程为原合成 ID，RPC 数据一致。固定旧版均退出 1。仅缺回执时 complete=false，跳过原因为 unreadable，RPC 数据一致。缺完成记录时 CLI 无候选数据，RPC 拒绝。每次预览前后配置树摘要和测试库存储字节相同。#91 检索代码与「部分采集与遮盖版」一致，沿用其回归证据，正式验收缺口不变。
根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0，269 通过、0 失败、111 忽略，5 个零测试目标同「开发验证」。

<a id="双成员回退"></a>
### 双成员相邻版本回退 2026-12-29

静态复审 31c76f9 至 18cb0aa 的 6 个文件，未发现新增实现缺陷，指出「相邻原文逐成员读回」单成员样本不能区分逐项和整版回退。本轮只调整测试及证据，合并重复参数构造，生产代码与「相邻原文逐成员读回」相同。「开发验证」同基线 Rust 差异摘要为 `0208cc71809b0ef9d5d4b19c32358325eba70bcb`，新增生产 384 行、测试 560 行，较原分项少 76 行、多 70 行，合计 944/950。

沿用「开发验证」环境及命令，专项 4 通过、0 失败、93 过滤。范围限制 的 missing_companion 在同项目创建两条合成会话，分别发布原文和默认遮盖表示。先检查默认取相邻原文，再依次注入以下故障，轮间恢复原文件。每轮按原生 ID 排序，逐行核对完整候选对象。

| 故障 | 默认 CLI 和 RestoreCandidates 实测 | 固定相邻旧版 |
|---|---|---|
| 仅移除第一成员旧版回执 | snapshots 两处，第一成员引用当前版，第二成员仍引用相邻原文 | CLI 退出 1，complete=false，跳过原因为 unreadable，RPC 数据一致 |
| 移除旧版完成记录 | snapshots 一处，两成员均引用当前版 | CLI 退出 1，无数据，RPC 拒绝 |

默认 CLI 均退出 0，complete=true，skipped 为空。两个成员各一个版本且仅一处 location，均无选择标记。RPC 的 data 与 CLI 完全相同。各次 CLI 以及每组 RPC 前后配置树摘要和测试库存储字节相同。沿用「部分采集与遮盖版」 #91 证据，未执行正式验收。
根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0，269 通过、0 失败、111 忽略，5 个零测试目标同「开发验证」。

<a id="首次同步整合"></a>
### 首次同步整合复验 2026-12-29

「双成员相邻版本回退」静态复审及独审通过的 54d5c4f 在 PR #93 合并前遇到 #92 合入。整合基线 `cc914d2541eb0e2bc6dfb6b9d5edaadbec6cda54`。按 `git diff cc914d25 HEAD -- crates | git hash-object --stdin` 核对被测差异 `2bf046172356cb7eb1e3a76bab4142cd4ae21ad7`。

保留 Sync 正式操作、预演和来源策略，候选复用 #92 的 representation，固定版本禁用相邻选择。默认选中相邻原文时另保留当前版本做逐成员回退。Sync 令牌加入候选越权拒绝对照。保留双方 CLI 参数、独立业务 RPC、测试注册、接口、Readiness 和历史证据。

沿用「开发验证」 macOS 隔离条件，在 crates 运行 `cargo test --locked -p macaron-cli --test projects -- --ignored qry03:: sel03:: syn01_risk joined_first_original project_plan --test-threads=4`。首轮 41 通过、1 失败、67 过滤。project_plan 在 restore.rs 第 1657 行受限来源预览返回 None。未改代码，改用 `cargo test -p macaron-cli --test projects -- --ignored --exact offline::restore::project_plan --test-threads=1`，1 通过、108 过滤。重新执行原组合，42 通过、0 失败、67 过滤。首次失败原因未确认，保留为复现风险。

四项候选预览均通过，含新 Sync 令牌拒绝、双成员逐项来源与固定旧版读回、混合快照、部分批次及配置和存储不变对照。组合同时覆盖 #91 检索、#92 首次同步及原有项目恢复。根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 通过，269 通过、0 失败、123 忽略，5 个零测试目标同「开发验证」。未验证候选选主和执行，正式验收状态不变。

<a id="拒绝读回"></a>
### 非法来源拒绝读回 2026-12-29

静态复审 cc914d2 至 cfd91e7 的 13 个文件，未发现新增实现缺陷，指出 CLI 仅断言退出 1 无法区分拒绝与部分预览。本轮仅加强断言并更新证据。沿用「首次同步整合」基线和摘要命令，Rust 差异摘要 `2d9f00f544b4951919916564dee8ccd19791a7ed`，生产 388 行、测试 562 行，较原分项少 72 行、多 72 行，总计 950/950。

范围限制、非法来源 同「开发验证」环境及专项命令，4 通过、0 失败、105 过滤。versions 中混入未授权设备、固定未授权快照、显式指定已排除设备、撤权后固定旧快照，四项均退出 1 且 data 为空，无候选、来源引用或默认范围回退。原有逐文件只读对照均通过。生产代码未变，沿用「首次同步整合」跨模块组合证据。

根目录 pnpm check:rust 和 pnpm build:rust 通过。pnpm test:rust 首次执行到 web.rs 第 48 行出现 AddrInUse，累计 18 通过、1 失败、2 忽略、1 个零测试目标，退出 101。隔离环境下在 crates 执行 `cargo test --locked -p macaron-app-server --test web independent_lifetimes_and_rebind`，1 通过、4 过滤。未改代码重跑 pnpm test:rust，退出 0，269 通过、0 失败、123 忽略、5 个零测试目标同「开发验证」。正式验收缺口不变。

<a id="拒绝响应校验"></a>
### 拒绝响应校验 2026-12-29

静态复审 cfd91e7 至 8cebd24 指出，测试辅助函数在 stdout 无法解析时也返回 Null，「非法来源拒绝读回」仅断言空 data 可能误判。沿用「首次同步整合」基线和摘要命令，Rust 差异摘要 `ce511ee8add2f00004f11372639e7516878b97f9`，生产 388 行、测试 562 行，合计 950/950。该样本未改生产实现。

范围限制、非法来源 重新执行「开发验证」专项命令，4 通过、0 失败、105 过滤。先确认 stdout 可解析为 JSON 对象并检查 schemaVersion、响应类型和 success，再取 data。混入未授权设备、固定未授权快照、显式指定排除设备、撤权后固定旧快照，四次均得到 schemaVersion=1、success=false、error 为字符串、data 为空的响应，退出 1，无确认、无候选和来源引用。合法的部分预览也退出 1，但 data 为对象。前后配置及存储读回一致。

pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0，269 通过、0 失败、123 忽略，5 个零测试目标同「开发验证」。整合回归沿用「首次同步整合」，正式验收状态不变。

<a id="evidence-syn-03-04"></a>

## SYN-03-04 候选来源追溯

逐版核对 UUID、项目和快照，三版位置数为 1、2、1。见[多来源预览、反序与拒读，不含选主执行](#开发验证)。

<a id="evidence-syn-03-05"></a>

## SYN-03-05 防止顺序代选

逆序并重复来源后输出一致，仍需选择，未生成确认项。见[多来源预览、反序与拒读，不含选主执行](#开发验证)。
