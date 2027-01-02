# SYN-02 双方协调结果验证证据

[需求](../../10-requirements/REQ-SYNC.md#req-syn-02) · [分册](../READINESS-SYNC.md#syn-02) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-syn-02-01"></a>

## SYN-02-01 连续往返

[双向交接](#increment-handoff)中 B 追加第 2 轮，A 接收后追加第 3 轮，B 再接收。逐条读回三条用户消息，各出现一次。[原生输入对照](#increment-native-proof)另核对零轮目标。限 macOS 合成环境，未覆盖真实双机。

<a id="evidence-syn-02-02"></a>

## SYN-02-02 独立新增

见[恢复期间独立新增留待后续处理](#increment-member-repair)。

<a id="evidence-syn-02-03"></a>

## SYN-02-03 无变化重试

见[无变化重试与引用读回](SYN-01-VERIFICATION.md#receive-images)。

<a id="evidence-syn-02-04"></a>

## SYN-02-04 单方增量

<a id="increment-handoff"></a>

### 2026-12-31 TEST-16 双向严格续写与一次性交接

#### 版本与验证条件

基线 `332c8be54f1a01369e04495f2cf8f5561a98c206`，验证单方严格续写和原生交接。沿用主线 #134 的正式任务摘要与来源观察、#137 的归档检查点及指定补回。macOS 26.5.1 arm64，Rust 1.99.1、pnpm 12.15.0。LA03_CODEX 指向按发布包完整性校验的官方 Darwin arm64 0.180.0 程序。每例使用独立临时 HOME、CODEX_HOME、项目根与合成 Local 存储，两套身份在本机交替运行。仅经官方 App Server stdio 操作宿主，响应由本机临时环回端口提供。

#### 执行与复跑

- `crates` 树 `8f6c9529b77f8fb7d5439ac5a97ecfd718c3bf71`，过滤 initial::sync_increment、initial::initial_masked_and_revoked、initial::initial_unknown_before_receive、initial::offline_status、initial::initial_union，11 通过，117 过滤，100.09 秒。继续增加目标 ID 和位置的独立读回，树 `257fc838f4c552d29279c4da9968bffd4c364951` 对 sync_increment 与下列 4 个恢复、分叉专项按全名执行，5 通过，123 过滤。扩大至 initial:: 共 27 例，26 通过、1 失败，期间重建过 CLI，仅用于定位。发现 initial_archive 在解档后仍读到 true，单独复跑 1 失败。已让未更换原生目标的直接回传也核对归档检查点，拒绝把标题或名称变化当做单纯续写。

#### 逐项实测与独立读回

[正式 Sync 入口](../../../crates/macaron-runtime/src/sync/execution.rs)与[专项断言](../../../crates/macaron/tests/sync/initial.rs)使用同一 CLI 路径。存储侧独立重开 Local 最新成员，核对清单摘要、逻辑 ID、原文事件完整前缀及逐条用户消息。宿主侧重开 RPC 并核对目标，另读本机共同记录；对比重试前后存储文件、身份引用与宿主线程集合。

| TEST-16 开发样本 | 预期与读回内容 |
|---|---|
| sync_increment，B → A | 初始 1 轮。B 在接收目标追加第 2 轮，A 接收后原文逐事件等于 B，旧目标保留第 1 轮，A 的新目标与原 ID 不同。 |
| sync_increment，A → B | A 在新目标追加第 3 轮，B 接收后原文逐事件等于 A。三条用户消息按原顺序各一次。两端重试后共同记录分别指向 A、B 的新目标，已消费位置为 2、3，均保留旧目标摘要。RPC 读回前 3 个物理目标各 1 轮，B 最新目标 0 个本地轮次，交接回执可核验。 |
| sync_increment_behind、continuous | A 先行发布后 B 接收，A 再核对回流。反向连续发布两次，接收的两轮均指向实际使用的来源快照。移走 handed 和 ready 后拒绝新建，归还 ready 后只复用原 ID，重建 handed，再发布及回传。 |
| sync_increment_stale、fork | 来源变化、移走共同引用、本机另写后拒绝旧确认，存储、配置及目标集合不变。交接后双方均有新增，连续两次拒绝，不增加目标、不推进共同记录。 |
| initial_missing_and_restore、initial_union | 普通同版缺项仍走指定补回。原文可证的追加需重新确认发布，缺共同记录时不提供确认。图片路径沿用专门保护。 |
| [原文判定](../../../crates/macaron-runtime/src/sync/execution/increment.rs) | 正向追加成立，旧事件被改写、遮盖结果相同而原文不同、缺业务事件或轮次未完成均拒绝。 |

#### 本轮构建与范围

初审提交 `60ed22ef7f561cc5482fac0445cb417140e4c967` 的 `crates` 树 `11dde2fbd24d632fa596cbe520f6a6e4b964e5f1`，可用 `git rev-parse 60ed22e:crates` 对照。比原估算生产多 34、测试少 32，合计多 2。保留归档、来源观察和中断保护，未带入同批多成员恢复。

- 根目录 `pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 依次退出 0。01:24:54–01:26:19 CST，顶层 286 通过，0 失败，143 忽略，6 组零测试。publication::reopen 子进程和 precommit 分页专项各 1 通过，单列不重复累计。
- 过滤 `recent::` 2 通过，126 过滤，12.59 秒，核对重启摘要和恢复待办。普通同版恢复与归档复用主线保护。
- 01:24:53–01:30:05 CST，过滤 `initial:: divergence::exchange_preserves_local_main project_plan::project_plan restart::restart restart::retry_pinned_version_after_publication`，31 通过、0 失败、97 过滤，退出 0，用例 305.54 秒。上表断言均通过，解档后两端共同检查点为 false，重跑不变。根目录 `pnpm check:repo` 核对链接、锚点和格式，退出 0。未统计宿主启动数或首帧时间。

#### 限制与复验

限合成文本与单方严格续写。交接证据不完整或分叉时暂停，保留原有依据。发布中断与新增成员另见[共同记录恢复](#increment-member-repair)。未执行整套 Local 扩展清单、Git、S3、跨平台矩阵、双机共享挂载、第三端、工具落点与真实模型上下文验收。当前结果仅覆盖 TEST-16 的开发断言。

<a id="increment-native-proof"></a>

### 2026-12-31 TEST-16 零轮目标与实际输入补证

基线仍为 `332c8be54f1a01369e04495f2cf8f5561a98c206`。thread/list 可能不显示零轮目标。生产代码不变。补证版 `crates` 树 `f62c249e74407d1f6a5af39bd5f21456ebb48704`，生产 694 行，测试 481 行，合计 1175 行，较估算多 55 行。

- 同上环境，01:33:01–01:33:51 CST，根目录 `pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 均退出 0。顶层 286 通过，0 失败，143 忽略，6 组零测试，重开子进程及 precommit 各 1 通过。`pnpm check:repo` 通过。
- crates/ 执行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- --ignored initial::sync_increment`，5 通过、0 失败，123 过滤，46.39 秒。初审版本其余 26 项及 recent:: 2 项的源码、生产逻辑和依赖未变，沿用上轮结果。
- 每次重试、过期确认、分叉拒绝、缺 ready 拒绝与归还 ready 后复用，均独立比较宿主列表和所有 .created 路径到 UUID 的完整映射，前后相同。拒绝结果无 prepared 成功或新增目标。恢复时仅原 ID 的 handed 恢复。
- B → A 接收后在 A 发送第 3 轮，捕获本机模拟端点收到的 5 条用户与助手消息。A → B 接收并重试后断开存储，在 B 发送探针，收到 7 条。两次从首条合成消息起角色严格交替，用户消息逐位等于原始轮、B 追加、A 追加，第二次末尾仅多一个探针。未将模型回文作为交接证据。状态和未验范围沿用上轮。

<a id="increment-pr140"></a>

### 2026-12-31 TEST-16 整合 #139 与交接后先续聊

#### 版本与验证条件

PR #140 首次独审覆盖 main `9f641755b2c9695f4efa6a4ddaed46e7295db303` 与 HEAD `5fca3e7177a679e7687af36bb4151ccca42ea163`。复用[上轮环境](#increment-handoff)。按本次 main 整合，保留 #139 发布前标记检查与 MNT-04 证据。下列构建以 `git rev-parse HEAD:crates` 可核的源码树标识。所有专项在 crates/ 设置 LA03_CODEX 和 RUST_TEST_THREADS=1，命令为 `cargo test --locked -p macaron-cli --test projects -- --ignored` 加所列过滤条件。根目录基础检查为 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust`。

#### 组合验证与限制

- 自动合并的 crates 树 `90b406075689ac8cb5c1e437e03ff269890d6b7c`。Rust 检查、构建和串行回归成功，顶层 291 通过，144 忽略，6 组零测试，重开子进程及 precommit 各 1 通过。联合专项 33 通过、1 失败、95 过滤，310.15 秒，退出 101。initial_lost_receipt 仍预期冲突后已切换引用，实际仍指向旧快照。按 #139 的先标记再 CAS 顺序修正断言。分别从 Backup 与 Sync 注入冲突，独立读回旧快照、冲突内容和最近任务失败摘要，原成功时间不前进。保留原有丢回执重放断言。
- PR #140 GitHub Codex P2（评论 5101131232） 在相同生产树增加 `--exact initial::sync_increment_before_publish`，1 失败、129 过滤，首次交接后先续聊，发布返回 dependencyReview。原生投影现在仅在有严格续写计划时允许同一已交接目标继续写入。核对来源轮数之后的完整业务轮与原文，按实际接收长度记录消费位置。未增加中断后多成员恢复。
- 修复后 `--exact initial::initial_lost_receipt initial::sync_increment_before_publish initial::sync_increment_fork` 3 通过、127 过滤，20.02 秒。A 先发布第 2 轮，B 在新目标续写第 3 轮再发布，A 在新目标续写第 4 轮再发布。两次独立读取共同记录，目标 ID 对应本次交接，B 仅消费 2 轮、A 仅消费 3 轮。B 最终接收第 4 轮，重试后四轮事件与 A 逐条一致，旧前缀保留，目标和创建回执均不增加。分叉时仍拒绝新建和发布。

#### 最终复验

- `crates` 树 `d01b56f703fd78d20af9017c9897885e15c0c842`。四项基础检查退出 0，Rust 三项 01:44:08–01:45:28 CST，顶层 291 通过，0 失败，145 忽略，6 组零测试，publication::reopen 子进程和 precommit 各 1 通过。
- 两轮联合专项过滤条件相同，`initial:: recent:: scope::quota_preserves_published_batch divergence::exchange_preserves_local_main project_plan::project_plan restart::restart restart::retry_pinned_version_after_publication`。01:44:09–01:49:56 CST，35 通过、0 失败、95 过滤，346.76 秒，退出 0。覆盖原轮次双向实际输入、同版补回、零轮创建回执、分叉和中断保护，并核对限额失败保留已发布批次。未统计宿主启动数、首帧和跨机性能。
增加主线适配、发布前追加核验及独立读回。[未覆盖范围](#increment-handoff)不变。

<a id="increment-member-repair"></a>

### 2026-12-31 TEST-16 共同引用写回中断后恢复多成员并安全补回缺项

#### 版本与验证条件

基线 `8c220094bf39dfe5684b47fdb752d37fcbe11d28` 已含 PR #140。本轮 crates 树 `73aa06bc29abb716fd0c76b7ad7f82830c3f911d`。从 `63bd668` 选取恢复逻辑和样例，保留主线归档检查点、指定补回、正式任务摘要和交接后先续聊的检查。入口为 [sync --project](../../20-interfaces/INTERFACE.md)，[成员计划](../../../crates/macaron-runtime/src/sync/execution/increment.rs)核对版本、来源、继承前缀和目标，[同步写回](../../../crates/macaron-runtime/src/sync/execution.rs)区分可核实的本机成员、缺项和已交接目标。

macOS 26.5.1 arm64，Rust 1.99.1、pnpm 12.15.0。LA03_CODEX 指向独立临时目录中按发布包 SHA-512 校验的官方 Darwin arm64 0.180.0。沿用[首项隔离条件](#increment-handoff)，两套合成身份、临时 CODEX_HOME、Local 和环回响应服务。用官方 RPC 删除合成会话及改名，写回故障仅在合成 Macaron 共同引用上模拟。各命令设 `RUST_TEST_THREADS=1`。

#### 开发中间轮次

在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- --ignored` 并追加下表过滤条件。简写均加 `initial::sync_increment_` 前缀。[用例及读回](../../../crates/macaron/tests/sync/initial.rs)与生产代码同批交付。

| 过滤条件 | 通过 / 失败 / 过滤 | 观察及调整 |
|---|---|---|
| missing_echo | 0 / 1 / 138 | 同版确认后创建一次，重新发布失败。已交接替代目标不能再当作原生首次新增成员恢复，改为按本机逻辑 ID 是否仍在场区分 |
| `initial::sync_increment` | 12 / 3 / 124 | batch 提前回传被长度检查拦下，fork 错误出现确认，mixed 的旧断言读取了退役目标表。保留失败，分别修正 |
| batch、missing_echo 精确匹配 | 1 / 1 / 137 | 缺项补回通过，提前回传仍暂停 |
| batch、mixed、pending 精确匹配 | 3 / 0 / 136 | 长度不同仍须通过首次出现、原文与继承来源核验。按主线第 8 项读取消费轮数。验证完待写成员后才逐项交换引用 |
| fork | 1 / 0 / 138 | 已交接旧前缀后本机与来源分别追加，拒绝确认和写入 |

中间轮次失败用例对应 Cargo 退出 101，成功轮次退出 0。中间树四项基础检查退出 0，默认回归顶层 291 通过、0 失败、154 忽略，6 组零测试。publication::reopen 子进程及提交前专项各 1 通过。以下以末轮复验为准。

#### 首次候选树开发验证与独立读回

- 根目录 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 均退出 0。顶层 291 通过、0 失败、154 忽略、6 组零测试。另计 publication::reopen 子进程 1 通过，提交前 access::search_crosses_100_once_per_page_and_rechecks_grant 1 通过。
- crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- --ignored initial:: recent:: scope::quota_preserves_published_batch divergence::exchange_preserves_local_main project_plan::project_plan restart::restart restart::retry_pinned_version_after_publication`，44 通过、0 失败、95 过滤，372.74 秒，退出 0。包含 [#140 联合专项](#increment-pr140)的 35 项及本次 9 项。

| [TEST-16](../READINESS-SYNC.md#test-16) 断言 | 样本与实测 |
|---|---|
| X 已写回、Y 首发未写回，B 原样发布后 A 丢失 Y | missing_echo 移走 Y 引用并用 thread/delete 删除 A 的 Y。预览只列 Y，双端目标和创建回执、共同记录与 Local 文件不变。确认后读回 prepared 目标和创建记录，旧确认再用遭拒。重新发布后 X、Y 各一条引用，Y 指向新目标。两端重试后 A 仍只有一次创建，双端 X 原文均为原前缀加 A_MORE，Y 与先前原文相等 |
| 保护未决项 | source_changed 在预览后由 B 追加并发布，旧确认不能创建目标、写引用或改存储。原有多个缺项的暂缓、指定恢复和其他成员保持未决的断言同轮通过 |
| 按成员重建 | pending 逐条及同时回退两条引用，修复数为 1、1、2，引用文件恢复至中断前发布对应内容。batch 覆盖仅缺 Y、与 X 同缺及 B 已先续写 Y，先恢复引用且不创建目标，再接收一次 Y_MORE。旧 Y 曾在更早版本出现而引用缺失时两次暂停，未推进 |
| 交错追加及重试 | mixed 复核消费快照和 2 轮偏移。new_peer、new_local 在恢复后才处理新增成员，new_local_changed 改名后两次拒绝推进。恢复与重试分别比对 Local、引用或目标集合。双端重试另用 status --offline 读回 sync 成功及 lastSyncAt，重开清单及原文比对次序和次数。首项双向交接、实际输入、先续写再发布、分叉及拒绝保护通过 |

仅覆盖 macOS 本机 Local 合成文本。未执行全套 Local 扩展、媒体增量、Git、S3、Linux、Windows、双机挂载、第三端、真实模型及工具落点验收。独审、合并及标题同步依赖解除另行核对。

<a id="increment-partial-summary"></a>

### 2026-12-31 TEST-16 部分恢复摘要复验

基线同[上一轮](#increment-member-repair)。隔离环境的只读命令行自审返回 401，按授权采用只读 Codex 子代理。对 `8c220094bf39dfe5684b47fdb752d37fcbe11d28` 至 `f59f22e554d41a5bd5e086a8579edfa172d075aa` 的七文件差异、调用方和证据静态自审发现 P2。B 尚未接收 Y 时 A 丢失 Y，修复 X 后仍有缺项，原结果会误记成功并清空待办。结束自审后返回开发验证。返修 crates 树 `143eb6c5732a6125dd7596667f4385e7c0cb1748`，相对基线生产 356 行、测试 450 行，合计 806 行。

- 沿用上轮环境和命令。单项筛选 `initial::sync_increment_partial` 通过 1、失败 0、过滤 139，退出 0。X 退回上一版引用，Y 无引用且本机原生会话已删除。同步退出 1，baselineAdvanced 为真，commonVersions 指向 X，paused 只含 Y。重读仅有 X，内容与本次发布的 X 引用一致。存储和双方目标、创建回执不变。两次 status --offline 均为 sync 失败，pending 只含 Y，lastSyncAt 保持原值。
- B 随后接收并发布，A 再次预览及确认补回 Y，沿用 missing_echo 的唯一创建、拒绝重放、重新发布、双端重试、引用与原文及摘要读回断言。联合专项 45 通过、0 失败、95 过滤，347.29 秒，退出 0。
- 四项基础检查均退出 0，顶层 291 通过、0 失败、155 忽略，6 组零测试。publication::reopen 子进程及提交前专项各 1 通过。

<a id="increment-deferred-summary"></a>

### 2026-12-31 TEST-16 暂缓与未完成摘要

首次独审核对 main `080b286116847c1ee162e40c51991b51b81a47d2`、共同祖先 `8c220094bf39dfe5684b47fdb752d37fcbe11d28` 和候选 `cf395bc87a6082dc513b7ead28100219d8a6b400`。原 P1 已通过静态核对。P2 指出 new_peer 误期望退出 0，X 写回后 Y 尚未接收，摘要却清空待办并推进成功时间。前轮通过数不证明此断言。

返修整合 PR #141 移动、授权与交接，保留[移动验证轮次](PRJ-03-VERIFICATION.md#move-join)。沿用[恢复轮](#increment-member-repair)隔离环境，最终 crates 树 `519ed1b4784a1ff0b6552a412da2945eb1edfb10`。恢复仅写回已发布快照可核实的引用，独立比对快照、来源及本机投影，将缺项、新成员和仍需同步的追加列入 paused。本次刚修复的首发成员不会因被跳过接收而自动列入待办。

#### 实测与读回

- 在 crates/ 设 `RUST_TEST_THREADS=1`，使用 `cargo test --locked -p macaron-cli --test projects -- --ignored`。中间轮筛选 `initial::sync_increment`，16 通过、0 失败、129 过滤，156.34 秒。随后精简来源变化断言取值，联合轮筛选 `initial:: recent:: scope::quota_preserves_published_batch divergence::exchange_preserves_local_main project_plan::project_plan restart::restart restart::retry_pinned_version_after_publication scope::movement:: joining:: mapping:: chain::`，63 通过、0 失败、82 过滤，417.64 秒。其中移动 12 项，另含合成 Git 的 chain::trusted_git_restore_chain 1 项，单列且不计作 Local。联合轮启动后仅为 initial_missing_and_restore 增加暂缓摘要读回，最终树用 `initial::initial_missing_and_restore --exact` 单独复验 1 通过、0 失败、144 过滤，33.79 秒。各轮退出 0，重复项不累加。
- new_peer 中 A 只修复 X，退出 1，baselineAdvanced 为真。X 引用文件与原发布一致，引用仅一条，Local、目标和创建回执不变。paused 仅 Y，两次 status --offline 均为 sync 失败、pending 仅 Y，lastSyncAt 保持原值。接收并发布后引用两条，Y 指向核实目标，A 创建回执只增 1。两端重试无新增，离线摘要恢复成功，X、Y 原文与预期一致。
- pending 中 B 已消费 A 的第二轮，A 已发布第三轮。分别回退单个及两个引用，恢复结果只列未接收的 X 为待办，引用与实际消费快照对应。batch 中 Y 首发无引用且对端已追加，恢复两条引用后仅 Y 待办。new_local 中新增成员留待下一次发布。以上均核对退出 1、两次离线读回和原成功时间。没有剩余任务的单纯写回仍退出 0。partial、missing_echo、旧确认、改名及分叉保护均复验通过。
- initial_missing_and_restore 两缺项同时存在时，暂缓不创建、不发布、不推进基线，离线两次仍保留原缺项集合与成功时间，指定补回一项后另一项仍待决。移动、拒绝未授权来源、加入、映射、交接重试与批次保护按上述筛选复验。
- 根目录 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 均退出 0。顶层 291 通过、0 失败、160 忽略、6 组零测试，另计 publication::reopen 子进程与提交前专项各 1 通过。

仅 macOS 开发验证，未执行全套扩展、跨平台、双机共享挂载、真实模型及工具落点验收。标题同步依赖待独审和合并证据核对。

<a id="increment-archive-pending"></a>

### 2026-12-31 TEST-16 PR #142 恢复期间的归档待办

PR #142 GitHub Codex P2（评论 5101707685） 指出共同引用恢复时忽略仅归档变化。基线 `080b286116847c1ee162e40c51991b51b81a47d2`，沿用[上一轮环境、四项基础检查和联合专项命令](#increment-deferred-summary)。恢复时对照本机发布快照，分别比较本机投影及对端成员的轮数和归档状态，归档变化保留为待办。保留原生交接及归档确认流程，恢复引用本身不替用户执行归档。

- 生产版本 `3ef484d21e216192690f61c835d972dd6c40177d` 加测试文件 Git 对象 `7dfe69dd7b91495b42d1de007364fca37e3d4dfd`，在 crates/ 执行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron-cli --test projects -- --ignored initial::sync_increment_pending --exact`，0 通过、1 失败、144 过滤，退出 101。仅归档 Y 后回退 X 的共同引用，预期同步退出 1，实际退出 0。
- 修复后 crates 树 `febe26506e53704acc3ae3e7315f4cb0b73da276`，同命令 1 通过、0 失败、144 过滤，16.91 秒。A 已发布 X、Y 后用 thread/archive 归档 Y，模拟 X 写回中断。重试退出 1，baselineAdvanced 为真，仅 Y 位于 paused。两次 status --offline 读回 sync 失败、pending 只有 Y，lastSyncAt 保留原值。两条引用逐字节与本次发布一致，Local、两端目标及创建回执与修复前一致。通过 thread/unarchive 恢复样本后继续验证无待办写回和双向增量。对端归档比较随同修正，未单独注入镜像中断。
- 最终树四项基础检查均退出 0。Rust 顶层 291 通过、0 失败、160 忽略、6 组零测试，publication::reopen 子进程及提交前专项各 1 通过。联合专项 63 通过、0 失败、82 过滤，390.72 秒，含上轮单列的合成 Git 恢复链 1 项，退出 0。

限 macOS 开发验证，

<a id="evidence-syn-02-05"></a>

## SYN-02-05 同步标题

样本限于 macOS Local 活动文本会话。双机、Linux 和正式验收待验证。

<a id="title-local"></a>

### 2026-12-31 双向改名及续写

#### 版本与验证条件

基线 `09fe5159ecf21b0a3908a07334cc1edbf8fd0f03`，被测 crates 树 `a43e171322f933e9b64cf4441b1af594bc884982`。macOS 26.5.1 arm64，Rust 1.99.1、pnpm 12.15.0、LA03_CODEX 为官方 0.180.0。每例在独立临时目录建立 A、B 两套 HOME、CODEX_HOME、项目及测试 Local，使用合成文本和独立环回模型端口。宿主只经 App Server stdio RPC 操作。入口为 [initial.rs](../../../crates/macaron/tests/sync/initial.rs) 的 incremental，CLI sync --project 配合原文确认。故障注入直接驱动 Core Sync。

#### 开发轮次

初版在 crates 运行 `RUST_TEST_THREADS=1 cargo test -p macaron-cli --test projects -- --ignored initial::sync_title initial::initial_rename`，3 通过、3 失败、144 过滤。left_append、right、right_append 未得到 titleVerified，非空会话缺项目列表依据。补齐列表核验后 6 通过、144 过滤。改用独立连接重新投影并单独保存标题依据，补写前变化和发送失败，7 通过、144 过滤。再增加反向改名和后续交接读回，7 通过、144 过滤。最终树另核实中间确认版本的原文前缀。

#### TEST-25 写入与独立读回

| 样本 | 预期 | 实测与独立读回 |
|---|---|---|
| sync_title_left、right | A、B 交换改名，原 ID 保留 | 各 1 个原生目标。titleVerified 退出 1，titleBaselineAdvanced 为 true。重开本地共同记录，前 8 项含归档和历史偏移全部不变，标题依据改变。新宿主 thread/read 按原 ID 读到新名称，原生轮次逐项相同，未进入归档列表。接收方发布后再次改名，原发送方跳过中间确认轮仍读到第二个名称 |
| left_append、right_append | 对端多 1 轮仍接收标题 | 接收端先追加，再按原 ID 读回改名前后全部原生轮次相同，归档状态和目标集合不变。确认发布退出 0，独立重开 Local 清单和原文，初始及追加用户消息依序各 1 次，原事件为前缀。回传增量经既有交接产生后继目标，新 ID 也读到同一标题和两轮逻辑历史。重试退出 0，目标、创建回执、存储与身份引用均未增加 |
| conflict | 双方异名不代选 | 连续两次 titleConflict，双方分别重开仍各自保留名称，共同记录不变 |
| race | 失败或写前变化不得误推进 | 仅在 Transport 发送 thread/name/set 前拒绝，得到 titleReceiptUnknown，原目标仍无名称。再在写连接建立时用独立 RPC 改名，得到 titleChanged，保留并发值。两次重开历史和共同记录均未变化 |
| initial_rename | 区分首次接收与已交接 | 首次发布前改名两次 dependencyReview。已发布目标改名进入新原文确认，旧确认不能发布。两组按 ID 读回本地名称及零轮状态，存储和身份引用不变 |

#### 最终检查与限制

- 根目录 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 均退出 0。工作区顶层 291 通过、0 失败、166 忽略，6 组零测试不算业务证据。publication::reopen 子进程和提交前分页专项各 1 通过。
- crates 下 `RUST_TEST_THREADS=1 cargo test -p macaron-cli --test projects -- --ignored initial::sync_title initial::initial_rename initial::initial_archive initial::sync_increment initial::initial_lost_receipt` 共 29 通过、0 失败、122 过滤，213.46 秒。含上述 7 例和续写、归档、交接回执回归。
- 只覆盖本机两套隔离身份、活动纯文本会话和官方宿主可写的 name。标题写入 RPC 不提供条件更新，最后一次读取与写入之间的外部竞争无法原子排除。未执行整套 Local 扩展、媒体、Git、S3、跨平台、双机、真实模型或正式验收。零轮交接的历史按逻辑原文读回，未将其计为重建的原生轮次。

<a id="title-archive"></a>

### 2026-12-31 TEST-25 标题同步后连续归档、解档

同[上一轮](#title-local)基线、环境和隔离方式。为核对静态自审发现的交接投影问题，在 `698a1028a4a544f0edddd8a7a8a62c26e8a52841` 的生产代码上新增两个样本。运行 `RUST_TEST_THREADS=1 cargo test -p macaron-cli --test projects -- --ignored initial::sync_title_archive`，0 通过、2 失败、151 过滤。首次发布已有标题的 named 在归档确认前返回 dependencyReview。交接后改名的 renamed 在归档发布前返回 noCommonVersion。修复后先按发送方已同步回执的顺序复跑，2 通过、151 过滤。

最终 crates 树 `9016fe122ab04805e3194ba8fb0fe08b4ea05de6` 进一步覆盖接收端已发布同名回执、发送方尚未再次同步便归档的顺序。仅在共同记录和双方发布值可核对时按已确认名称比较旧交接，原文与内联表示仍分别验证，原生目标和名称必须匹配。

- 两组均在 A、B 互换来源后依次归档、解档，再由 A 归档、B 解档。逐次核对 archiveConfirmation、单独确认、archiveVerified、独立读回和旧许可拒绝。按原生 ID 重开，双方标题保持，A 的一轮原消息与 B 的零原生轮次不变，A 列表和 B 唯一附件所有者的归档值同步切换，项目状态不变。共同记录仅推进归档字段，标题依据与原交接保持。发布及无变化重试后复核存储与引用。
- 另测取消后复用旧许可、确认前目标再次改名。后者返回 dependencyReview，原生目标保留再次修改的名称、仍未归档，共同记录不变。
- 上轮四项基础检查均退出 0。工作区顶层 291 通过、0 失败、168 忽略，6 组零测试。publication::reopen 子进程、提交前分页专项各 1 通过。重跑上轮完整专项命令，31 通过、0 失败、122 过滤，257.42 秒。
环境和未覆盖项沿用上一轮，未扩展归档决策范围。

<a id="title-window"></a>

### 2026-12-31 TEST-25 后继目标发布前再次改名

环境与[双向改名及续写](#title-local)相同。先在 `fcdae69d661f9dc215b3352fc946b11d9706c5db` 的生产代码上执行新增样本。crates 下运行 `RUST_TEST_THREADS=1 cargo test -p macaron-cli --test projects -- --ignored initial::sync_title_window`，1 通过、1 失败、153 过滤。active 在原活动会话单方改名后返回 titleChanged，未得到 titleVerified。independent 保留后继目标独立改名。修复后在 crates 树 `d4436e95c94e9bfefa43cd4cb1ef344489077e12` 补核写入依据和回传读回，同命令 2 通过、0 失败、153 过滤。

| 样本 | 预期与操作 | CLI 和重开读回 |
|---|---|---|
| sync_title_window_active | 两端确认 T1 后，B 追加一轮并发布。A 接收后继目标，写入 T1 并核实。发布前只将 A 原活动会话改为 T2 | 首次 titleVerified 后原记录前 9 项不变，新增依据对应 B 的交接版本、A 后继原生 ID 和 T1 摘要。再次同步返回 titleVerified，依据只更新名称摘要。逐个重开 A 原目标、后继目标和 B 目标，依次读到 T2、T2、T1，均未归档，三处原生轮次与改名前一致。发布后临时依据移除，交接绑定后继 ID，共同标题仍为 T1。B 接收 T2 后发布，A 再同步，双方标题依据相等且已离开 T1。两端重开 Local 原文，初始和追加消息各一次，顺序不变，重试不增加目标或回执 |
| sync_title_window_independent | 交换方向，B 原活动会话改为 T2，后继目标另改为 T3 | 两次重试均返回 titleChanged，逐个重开 B 原目标、后继目标和 A 目标，依次保留 T2、T3、T1。均未归档，原生历史、目标集合、创建回执、共同记录与临时依据不变 |

按[归档交叉复验](#title-archive)相同命令重跑四项基础检查，均退出 0。工作区顶层 291 通过、0 失败、170 忽略，6 组零测试。publication::reopen 子进程和提交前分页专项各 1 通过。按[首轮完整专项命令](#title-local)重跑，33 通过、0 失败、122 过滤，272.75 秒。原生 RPC 最后读写间的并发窗口和前述平台范围限制仍在。

<a id="title-pending"></a>

### 2026-12-31 TEST-25 共同记录恢复期间的标题待办

按PR #143 GitHub 审阅意见（评论 5102213810）补测。沿用[本机双身份环境](#title-local)，在 `55fa485039817888c6ca2cb7015471ada302baf3` 的生产代码上加入 sync_title_pending_local、sync_title_pending_remote。在 crates 运行 `RUST_TEST_THREADS=1 cargo test -p macaron-cli --test projects -- --ignored initial::sync_title_pending`，0 通过、2 失败、155 过滤。两例均在仍有标题差异时错误退出 0。修复后 crates 树 `09c4f5bc15d6f810f0b3943e2c96bbe9e232c231` 同命令 2 通过、0 失败、155 过滤。

| 样本与预期 | 操作与独立读回 |
|---|---|
| remote，修复 X 时保留对端 Y 的待接收标题 | A 发布 X 的追加轮次，B 接收 X 并单独改名 Y 后发布。仅将 Macaron 的 X 共同引用还原至发布前模拟写回中断。A 运行 sync 退出 1，只修复 X，data.paused 仅 Y。重开两端 Y 的原生 ID，标题和历史均未改变。共同引用与先前完整记录一致，存储、目标及创建回执不变。连续两次 status --offline 均返回失败和待办 Y，lastSyncAt 未推进。下一次 sync 才返回 titleVerified，原文确认后按 ID 读到 Y 新标题，原生轮次不变 |
| local，修复 X 时保留本机 Y 的待发布标题 | A 发布 X 的追加轮次后仅在本机改名 Y。同样模拟 X 中断。相同的恢复、离线状态和拒写断言通过。下一轮确认发布，重开 Y 保留本机名称和原轮次。两例发布后重试均退出 0，引用及存储不变，重开 Local 中 X 初始与追加消息依次各 1 次 |

与[交接窗口复验](#title-window)相同的四项基础检查均退出 0。工作区顶层 291 通过、0 失败、172 忽略，6 组零测试。publication::reopen 子进程和提交前分页专项各 1 通过。[完整专项](#title-local) 35 通过、0 失败、122 过滤，285.81 秒。

<a id="evidence-syn-02-06"></a>

## SYN-02-06 同步会话归档状态

适用范围为 macOS Local CLI。Linux、两台实体设备和正式验收待验证。

<a id="archive-local"></a>

### 2026-12-31 Local 开发验证

#### 版本与验证条件

- 基线 `0e25183cfa1dfdb340cd872860f0b9752edfdf70`，本轮 Rust 差异 `git diff crates | shasum -a 256` 为 `01b3535d06bedb86c4c77a655d5c3515ad78904d46f89aedebb4bccf3b8225da`。入口为 [Sync](../../../crates/macaron-runtime/src/sync/execution.rs) 和 [CLI 样本](../../../crates/macaron/tests/sync/initial.rs)。
- macOS 26.5.1 arm64，pnpm 12.15.0，Debug CLI，LA03_CODEX 指向官方 Codex 0.180.0。每套 A、B 分开临时 HOME、CODEX_HOME、项目根和本机配置。只共享本套 Local 测试仓库。stdio 使用实验能力查询项目及交接，合成模型使用回环临时端口。无真实账户、用户会话或实际模型。
- A 创建一轮合成对话，B 接收为不同原生 ID 的零轮目标。双方互相授权。按逻辑 ID 重开 identity 引用，校验对象摘要、映射、共同版本及独立归档记录。按原生 ID 读取 thread/read、双列表和 B 的关联。对照初始轮次、内容、项目 ID、项目归档字段及 metadata。

#### 执行与复跑

在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- --ignored initial:: --test-threads=1`，单独定位时改用 initial_archive。样本结束由 Temp 回收。执行 `sync --project <本机同步ID>`，按提示分别确认接收、原文发布和原生状态写入。确认前和字段写完待发布时退出 1，整体核实后退出 0。字段应用不发布消息。对端有追加时只核对字段，历史协调另判。

| TEST-25 断言 | 预期与实际读回 | 判定 |
|---|---|---|
| 隔离宿主探查 | 先用 thread/start、thread/inject_items 和 thread/attachment/add 构造零轮关联。thread/read 未给出归档字段。普通与归档列表按 ID 查询先为 0/0，归档后 0/1，解档后 0/0。thread/attachmentOwner/list 在相同 ID 上依次读回 false、true、false。先前一轮进程未退出时收到 active writer，等待退出后重新隔离执行。 | 不用缺席推断解档 |
| initial_archive 双向切换 | 两端轮流发起归档、解档，接收端确认后重新连接读回。A 双列表命中预期状态，B 唯一 owner 与逻辑映射匹配。原生轮次始终为 1、0，消息及项目标记与初始值一致。字段写后基线前五项不变，独立布尔值随状态切换。 | 符合预期 |
| 重试及保护 | 重放确认未再次返回 archiveVerified，重复 Sync 的 baselineAdvanced=false，仓库逐文件相同，基线和原生状态不变。B 在 A 再次观察前连续接收归档又解档，A 依据中间版本核实解档。取消后旧确认被拒，改名后原确认返回 dependencyReview，基线不动。 | 符合预期 |
| 回执不明 | [Provider](../../../crates/macaron-adapters/src/provider/mod.rs) 的 archive_requires_a_bound_receipt_without_replay 分别模拟断流、解档返回其他 ID 和空值，均未确认成功。每例初始化后仅一条写请求。 | 模拟 RPC，未在真实进程注入断流 |
| initial_archive_append 同步时对端续写 | 两端交换角色。在目标收到归档问题后用本机合成模型追加一轮，旧确认返回 archiveChanged，基线不变。重新确认归档、解档各一次，宿主列表按原生 ID 命中相应状态，thread/read 仍含新增文本，字段记录更新，消息版本引用不动。 | 符合预期 |

#### 归档字段与重试

- 初版归档正向各轮为单例。首次在交接来源换版时被 dependencyReview 阻断。保留经核实的原始交接版本后，写后核对因项目 recencyAt 更新而失败。诊断复跑确认只有 recencyAt 变化，消息摘要一致。改为独立核对状态和项目其他字段。期间一次诊断插入位置错误导致编译失败，修复后双向切换和补充读取各复跑 1 项通过。加入单独写入确认、取消和旧确认失效后再跑 1 项通过。
- 首次扩大至 initial:: 为 11 通过、6 失败、99 过滤。三项 initial_union 系列在未变重试时错误新增基线，改为复用未变化的活动原文依据。复跑 14 通过、3 失败、99 过滤。另三项 initial_join_publication_probe、initial_masked_and_revoked、initial_unknown_before_receive 在 [initial.rs](../../../crates/macaron/tests/sync/initial.rs) 第 52、974、1109 行的本机目录与存储联合不变断言失败。单独在干净派发基线运行同一命令并将过滤器改为这三个名称，0 通过、3 失败、112 过滤，均在相同行失败。基线也会写最近任务摘要，联合断言未区分具体差异，根因未定。未改这些断言，不能据此判整个首次同步通过。
- 追加样本首轮 1 失败，交接目标已有轮次时按未列出的零轮目标复核，被 dependencyReview 拒绝。改为只在归档字段路径使用项目双向分页已核实的目标。归档两例复跑 2 通过、115 过滤。补解档后追加单例 1 通过、116 过滤。普通 Restore 仍要求零轮、未归档且关联唯一。
包含校验唯一 owner 与载荷、绑定明确写入确认、独立条件更新字段、追溯错过的中间状态，以及双向续写时的确认失效和消息保护。未增加消息接收或项目选择逻辑。

#### 候选结果与限制

- 根目录 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 均退出 0。默认 Rust 输出 28 组汇总（含子进程），共 286 通过、0 失败、132 忽略。零项为 CLI main、Web Server lib 和四个 crate 的文档测试。另有提交前搜索边界专项 1 项通过。
- 最终 initial:: 宿主专项退出 101，15 通过、3 失败、99 过滤。两项归档和三项首次汇合均通过。失败仍为上述基线复现的三项，未据此宣称整组通过。仅在本次开发验证范围报告，未做两台 PC、Linux、真实续聊、全量扩展清单和正式验收。当前 main 保护要求 check，审批人数 0，未运行 PR CI。

<a id="archive-siblings"></a>

### 2026-12-31 TEST-25 成员隔离复验

沿用[首轮](#archive-local)的基线、环境、命令和隔离条件。首轮提交 `abde82c1e2dba89719a493a1ac584b8f76476016` 静态核对发现两项组合缺口。返修版 `git diff 0e25183cfa1dfdb340cd872860f0b9752edfdf70 -- crates | shasum -a 256` 为 `548a1c1b7a208d118ab45c26dc84720f87204e6bc6086ec21b519f6414376b8d`。

| 场景 | 首次失败及修复 | 复验和独立读回 |
|---|---|---|
| initial_archive_new_peer_member | A 同批发布 T 归档和新增 C。B 先前丢失 T 的交接版本，返回 dependencyReview。现保留已核实的交接版本，先核对已有成员的字段，再单独走接收确认。 | B 收到 archiveConfirmation，仅确认 T。重开 B 的 T 关联，唯一 owner 已归档。B 的创建记录仍为 1，未自动接收 C。 |
| initial_archive_new_local_backup | 首轮样本在来源发布前即让另一端出现新会话，无法取得预期原文确认。改为 B 先发布 T 归档，A 在接收之前新增 C 并独立原文备份，复现 archiveUnknown。仅比较业务标签仍失败，标签含项目覆盖范围。现逐版本核验 T 的原文、历史、资源、元数据和路径。 | A 确认后在归档列表命中 T，C 仍在活动列表。两种组合均经 thread/read 核对 T 的原有一轮与交接端零轮。重开 identity 后字段为 true，基线前五项不动，Local 仓库逐文件相同。 |

两项定向首跑 0 通过、2 失败，调整本机备份样本单跑 1 失败，首次修复后 1 通过、1 失败，补齐连续性核验后 2 通过。

根目录四项命令均退出 0。Rust 汇总 28 组，286 通过、0 失败、134 忽略，6 个零项目标同首轮，提交前专项 1 通过。initial:: 最终复验 17 通过、3 失败、99 过滤，退出 101。四项归档及三项汇合均通过。三项失败与首轮及派发基线的断言位置一致。其余限制沿用首轮，未做正式验收。

<a id="archive-verified-backup"></a>

### 2026-12-31 TEST-25 已核实归档进入独立备份后解档

沿用[首轮](#archive-local)隔离环境与命令。返修起点 `d6db806da0f0fbbe2d7aa60fc21bcb77099703ee`，被测 Rust 差异 `git diff 0e25183cfa1dfdb340cd872860f0b9752edfdf70 -- crates | shasum -a 256` 为 `0b7d091c0d973fc78e89bbfb8bde298808eb30a3c2c7a5a08943734c61359526`。在 crates/ 用 `cargo test --locked -p macaron-cli --test projects -- --ignored initial_archive_verified_backup --test-threads=1` 定位。

- 正向样本中 B 先归档并确认原文发布，A 确认归档后只更新字段。A 不执行整体 Sync，改用 `backup --project <本机同步ID> --redaction original` 确认发布。独立读取 A 最新项目版本，已与共同记录不同，字段仍为 true。B 解档并确认发布，A 再确认解档。
- 首跑和加阶段标记的诊断各 1 失败。B 未识别 A 最新备份已采用 B 发布的归档状态，发布解档时退出 1。将获准且核实的当前版本一并纳入已采用状态判断后，复跑 1 失败，A 返回 archiveUnknown。连续版本比较只允许从旧值转到已核实且无待发送记录的字段值，保持历史与内嵌资源摘要、其他会话元数据及路径核验。修复后定向 1 通过、119 过滤。
- 写后两次均返回 archiveVerified，archiveBaselineAdvanced=true。按逻辑 ID 重开基线，前五项和原消息版本未变，独立字段由 true 变为 false。A 双列表、B 唯一 owner 与原生 ID 一致。两端 thread/read 的消息、项目 ID 以及 project/list 的归档字段与 metadata 和初始对照一致。A 解档后独立备份仍为原最新版本，仓库逐文件未变。
- 反向再由 B 归档发布，A 经 thread/name/set 改名并独立备份。Sync 退出 1，noCommonVersion，无确认问题。基线与仓库逐文件对照不变，A 仍活动且 thread/read 保留本机新名称及原消息。此例验证整体入口的元数据保护。

最终复跑进一步要求重放旧确认返回 archiveChanged 且基线不变。根目录四项命令均退出 0，Rust 汇总 28 组、286 通过、0 失败、135 忽略，6 个零项目标同首轮，提交前专项 1 通过。initial:: 退出 101，18 通过、3 失败、99 过滤。五项归档通过，三项失败仍是首轮派发基线复现的第 52、974、1109 行断言。整组未通过。未合入并行主线变更，未验证整合结果，未做正式验收。相对派发基线累计新增生产 524 行、测试 416 行，本轮净增 16、56 行，覆盖字段确认与独立备份顺序、改名拒绝及重试。

<a id="archive-repeated-backup"></a>

### 2026-12-31 TEST-25 连续切换与独立备份

沿用[首轮](#archive-local)的 macOS Local 隔离环境与[独立备份复验](#archive-verified-backup)的定向命令。上一轮 `5812491615b9d9e9463e24abbb24c3249ba95ec8` 只支持一次状态转换。扩展 initial_archive_verified_backup 后定向 1 失败、119 过滤，第三次归档返回 archiveUnknown。修复后定向 1 通过、119 过滤。被测版本按 `git diff 0e25183cfa1dfdb340cd872860f0b9752edfdf70 -- crates | shasum -a 256` 定位，摘要为 `bc866f5fbee4986d4f497c512cbf0c3723e681f45faed324aac2f6938a15a9dc`。

每次原生写入经新连接核实后，字段记录保留本次写前已核对的本机版本及上条记录的对象引用。后续独立备份必须逐版符合已确认值。较早版本仍逐版核对原文资格、消息、其他元数据、资源与路径。待发送记录不能用作已核实转换的依据。

| 操作与对照 | 原生读回与结果 | 字段及版本读回 |
|---|---|---|
| B 依次归档、解档、归档、解档并分别发布。A 每轮只确认字段并独立原文 Backup，不通过整体 Sync 推进消息版本 | A 每轮退出 1，archiveVerified 且 archiveBaselineAdvanced=true。重连后 A 按 ID 查双列表，B 按映射核对唯一 owner，依次为 true、false、true、false。thread/read 仍为原一轮与零轮，项目 ID、归档标记及 metadata 保持初态 | 每轮逻辑 ID 和映射不变，基线前五项不动。逐轮按引用重开上条记录，摘要和内容一致。字段写入前后 Local 仓库逐文件不变，旧确认返回 archiveChanged。四次独立备份分别生成不同的最新版本，不修改已核实字段记录 |
| A 直接经原生 RPC 归档、解档，各独立备份一次，均未通过 Sync 确认。B 再发布归档 | A 退出 1，archiveUnknown，无确认问题，仍活动。首尾状态相同没有掩盖未核实的中间变化 | 两次独立备份均推进项目版本且不改字段记录。拒绝前后仓库逐文件一致，基线不变。再改名备份仍返回 noCommonVersion，保留本机名称及原消息 |

根目录四项命令均退出 0，Rust 汇总 28 组、286 通过、0 失败、135 忽略，6 个零项目标同首轮，提交前专项 1 通过。initial:: 退出 101，18 通过、3 失败、99 过滤。五项归档通过，三项失败仍为派发基线复现的第 52、974、1109 行断言。宿主专项整体未通过。未合入并行主线变化，未验证整合结果，未做正式验收。

<a id="archive-main-135"></a>

### TEST-25 主线整合与最近任务记录

沿用[首轮](#archive-local)隔离环境及四项根目录命令。候选 7f995d2 整合 90452da 后的 bbc3f61a54f0f1217280a86ab15096d39dbdd457 和再整合 9eaf758d0fc49653438993c9c71a55b7c9c6f749 后的版本均通过四项检查。后者被测差异 `git diff 9eaf758d0fc49653438993c9c71a55b7c9c6f749 -- crates | shasum -a 256` 为 `fda418949fdb54a9ae8c19de530188f00e963bd4b7944d36d0adfa6dab988c2d`。两版 Rust 各 28 组、286 通过、0 失败、138 忽略、6 个零项目标，提交前专项各 1 通过。

两版五项归档均通过。沿用连续备份轮次的正反样本与独立读回。新增预期及实测一致，分别从两端经官方 RPC 读回切换结果，消息、项目标记及逻辑映射保持，核实后推进字段记录。离线 status 在归档询问时保留原 lastResult，实际写入后记录 sync、success=false，lastSyncAt 保持上次成功时间。重放旧确认不改该结果或字段记录。

在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- --ignored initial:: --test-threads=1`，首版 20 通过、2 失败、101 过滤，另将过滤条件换为 recent::，2 通过、121 过滤。

再整合版合并过滤条件 `--ignored initial:: recent:: --test-threads=1`，22 通过、2 失败、99 过滤。两版 initial_join_publication_probe 已通过，initial_masked_and_revoked、initial_unknown_before_receive 仍在 initial.rs 第 1193、1328 行状态不变断言失败，派发基线有同类失败，根因未定，宿主整组未通过。未覆盖 Linux、实体双机及真实进程断流。

#### 回流预演的归档值

59a1553 静态自审发现原始端回流预演漏计归档值。返修后仅字段协调排除归档，预演用已核验原始内容及对端归档状态。沿用本轮环境和 9eaf758 差异命令，摘要 `7875a6f62bb98ffdabd335afd90ff7c814eec919f2589ac0861544e037bfb7d1`。测试参数类型错误首次编译未执行，修正后单筛 initial_archive_verified_backup 通过 1、过滤 122，组合筛选 initial_archive initial_roundtrip 通过 6、过滤 117。初始活动及四轮切换各自备份后一致时，原始端 diff 与 SyncPreview 均为 unchanged，对端单改时分别为 unknown、pause。逐次核对逻辑 ID、两端最新设备和快照、仓库文件及两端基线，预演无写入。根目录四项检查通过，Rust 28 组、286 通过、138 忽略、6 个零项目标，提交前专项 1 通过。未重跑其余宿主用例，保留上轮两项失败。

#### 整合指定缺失会话恢复

13dda8a 整合 a8e68feb7de107b31fd8f88bf2d0f036990dbf03，保留恢复筛选与缺失暂停的快照标识。沿用本轮环境，`git diff a8e68feb7de107b31fd8f88bf2d0f036990dbf03 -- crates | shasum -a 256` 为 `3f5d812adc16735d88552d1b07c34a1c31f289834eb113444e9432e98ccebfa4`。四项根目录命令通过，Rust 28 组、286 通过、0 失败、138 忽略、6 个零项目标，提交前专项 1 通过。在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- --ignored initial_archive initial_roundtrip initial_missing_and_restore --test-threads=1`，7 通过、0 失败、116 过滤。五项归档、回流预演及最近任务读回与上轮一致，往返及指定缺失恢复均通过。未重跑其余宿主专项，不消除上轮两项失败。相对 a8e68fe 新增生产 569 行、测试 480 行，分别比原预算多 279、230 行，较首次整合多 21、25 行用于预演摘要、缺失快照与双端版本断言。

#### 指定恢复与待解档并存

e75c1a7 静态自审发现指定缺项 X 仍可能询问修改 Y。返修沿用上一轮环境与命令，Rust 差异摘要 `25f274880af3754fa44234777dca6b3b33e42655a00ef57b0e839805c0ca539f`。扩展 initial_archive_new_local_backup，定向 1 通过、122 过滤。A 已核实 Y 归档，B 接收 X 后解档 Y 并发布，A 原生删除 X。预期和实测均为指定恢复仅给出 X 恢复选择，快照与 B 最新版本一致，A 原生列表 Y 仍归档、Y 字段记录及仓库不变。随后普通 Sync 确认解档，返回 archiveVerified，独立读回 Y 活动且字段为 false。

四项根目录命令通过，Rust 28 组、286 通过、0 失败、138 忽略、6 个零项目标，提交前专项 1 通过。上轮七项组合复跑 7 通过、116 过滤，未重跑其余宿主专项，保留两项历史失败。三列判定及未覆盖范围不变。

<a id="evidence-syn-02-07"></a>

## SYN-02-07 保住并发发布

[Debug 条件](ENGINEERING-VERIFICATION.md#local-1231)下，[independent_publications_keep_both_device_heads](../../../crates/macaron-runtime/tests/integration/storage/local.rs)用两个 Local 句柄分别建立 a1、b1。A 观察 b1，B 提交 b2，随后 A 提交 a2。双方重开后各自读回两个第二版引用及对应字节。仅验证存储条件提交，未经过同步最后复核或协调记录。

<a id="evidence-syn-02-08"></a>

## SYN-02-08 拒绝过期写入

竞争失败返回 Conflict，限备份条件发布层。见[Core 受控发布竞争与中断](ENT-02-VERIFICATION.md#checks-release)。

<a id="evidence-syn-02-10"></a>

## SYN-02-10 前缀改写

改写或截断时 extension 拒绝追加，compare 拒绝跨过已改写的基版。仅覆盖 Core 历史判定。见[Core 历史与资源拒绝对照](ENT-02-VERIFICATION.md#checks-lineage)。

<a id="evidence-syn-02-11"></a>

## SYN-02-11 缺少共同依据

即使两端相同，缺少基版轮次或事件时 extension 仍无法确认续写。见[Core 历史与资源拒绝对照](ENT-02-VERIFICATION.md#checks-lineage)。

<a id="evidence-syn-02-12"></a>

## SYN-02-12 遮盖碰撞

见[同版对照](SYN-01-VERIFICATION.md#same-version)。

<a id="evidence-syn-02-13"></a>

## SYN-02-13 来源已变化

[Release 条件](ENGINEERING-VERIFICATION.md#local-1231)下，[initial::sync_increment_stale](../../../crates/macaron/tests/sync/initial.rs)让 B 追加 SOURCE_CHANGED 并发布，A 的原确认被拒，存储、本机状态、目标及回执不变，刷新令牌改变。同期 initial::sync_increment_source_changed 在 B 增加 B_ONE 后也拒绝原确认，基线、目标与存储不变。未覆盖删除前重算。

<a id="evidence-syn-02-14"></a>

## SYN-02-14 同字段分歧

见[后继目标独立改名时保留原值](#title-window)。

[需求断言](../../10-requirements/REQ-SYNC.md#syn-02-14) · [分册状态](../READINESS-SYNC.md#syn-02-14) · [TEST-25](../READINESS-PROJECT.md#test-25)

### 2027-01-02 TEST-25 标题选择与独立续写

基线 `57a1c2f18966706be1aa71020ff8ae204a7c63d1`，被测 crates 树 `c75d3fd63dbda2ee49054fb3ab34ab71b6239174`。macOS 26.5.1 arm64、Node 24.19.0、pnpm 12.15.0、Rust 1.99.1。LA03_CODEX 指向 C 线官方 Codex 0.180.0，临时 CODEX_HOME。每例 A、B 各用独立 HOME、项目和合成会话，共用本例 Local 存储，环回端口隔离。经官方 App Server stdio 改名和按原生 ID 重开，CLI 执行 sync --project，按原命令追加 --confirm。暂停及单次字段核实退出 1，确认发布成功退出 0。

| 断言 | 预期与独立读回 | 用例 |
| --- | --- | --- |
| 两端异名不代选 | A 发布后 B 改名，反向再做一次。连续两次 titleConflict，双方名称和本机共同记录未变。暂缓后旧确认失效，再改名也拒绝旧答复。选来源或本机后仅 title 记录变化，重放不再推进。按 ID 核对名称、未归档、工作目录、轮次、目标与创建回执。反向追加的消息发布后仍保留共同前缀 | [sync_title_conflict、sync_title_conflict_right_append](../../../crates/macaron/tests/sync/initial/incremental.rs) |
| 交接时三个标题不同 | 来源已续写。连续两次暂停，按原活动、来源和后继身份列出三项，不回显标题。暂缓后再改后继标题，旧确认拒写。分别选后继、原活动、来源，原活动和对端未改，后继为所选值。三份历史、归档、目标及创建回执不变。仅 receipt 变化，重放不再写。发布核实后 handoff 指向后继，receipt 清除，非来源选择仍待对端采纳 | [sync_title_window_independent 及 local、remote 两例](../../../crates/macaron/tests/sync/initial.rs) |
| 依据不足 | 待采纳版本无法验证时返回 TitleError::Evidence，基线逐字段相等。归档状态不明、已归档或来源非最新时返回 Unknown。本轮仅核对 Core，CLI 补证见下轮 | [title_requires_an_active_target_and_a_verified_tip_for_changes](../../../crates/macaron-core/tests/domain/sync/coordination.rs) |

在 crates/ 运行 `RUST_TEST_THREADS=1 cargo test -p macaron --test projects -- --ignored initial::sync_title_`，15 通过、0 失败、205 过滤，含以上 5 例及单方改名、交接、竞态、恢复与归档回归。根目录 `pnpm check:repo`、`pnpm run check:rust`、`pnpm run build:rust` 均通过。`RUST_TEST_THREADS=1 pnpm run test:rust` 常规 357 通过、0 失败、234 忽略，另有提交前检索专项 1 通过。macaron 主程序、macaron-web-server 库单元目标及六个库文档目标均为零测试。早期误用 macaron-cli 包未找到 projects 目标，编译时 Result 别名冲突及 Clippy 枚举大小告警均已修正并复跑。无 TS 变更。

开发验证覆盖上述本机路径。未做双机、Linux、Windows、非 Local 或全量忽略项验证。原生改名缺少条件写入，最后复核到写入间的竞态仍存在。正式验收未判定。

### 2027-01-02 TEST-25 标题待决时的双向历史交接与字段依据缺失

首轮静态自审指出，`72a93ea2de285ab37fcf9688df4af3631a41cfb1` 仅在标题已选后验证续写发布，暂缓时无法独立发布。缺采纳依据时也只暂停，不提供裁决。以下复验使用整合 main `bb3bce0f5975c64491d103d75be7651d6159b670` 后的 crates 树 `571a8321d1d3bc0430284071c5006a2fc400cb35`，同上轮 macOS 环境及隔离方式。执行入口见 [initial.rs](../../../crates/macaron/tests/sync/initial.rs) 和[断言](../../../crates/macaron/tests/sync/initial/incremental.rs)。

| 用例 | 预期 | 实测和独立读回 |
| --- | --- | --- |
| sync_title_conflict_history_left_append、right_append | 标题暂缓不授权发布，另行授权后交接严格续写，标题仍待决 | A、B 互换角色。titleHistory 后原文确认出现，存储和共同记录未变。新确认选择 original 后返回 titlePending、退出 1，paused 包含对应会话。发布引用改变，标题依据相等，重放不改变存储或基线。重开发布原文验证旧前缀与唯一新增段。对端确认 restore 后重试两次，创建回执、原生目标集合和双方共同记录不变。按 ID 重开双方原目标，名称各自保留。在后继目标续写探针，独立捕获环回模型请求，按顺序读到合成前缀、追加、探针各一次 |
| sync_title_evidence | 身份不符拒写，只有共同采纳依据缺失时允许重新裁决 | 仅对合成 Macaron 基线注入故障。先将待采纳设备换成其他 UUID，titleUnknown 无选项，基线及本机标题不变。再用真实来源设备和不存在的合成快照，titleEvidenceRequired 包含待办和会话。暂缓及旧答复均不改名或推进基线。刷新后选择来源，titleVerified，独立重开双方标题一致、本机历史不变，仅 title 记录变化 |

在 crates/ 运行 `RUST_TEST_THREADS=1 cargo test -p macaron --test projects -- --ignored initial::sync_title_`，18 通过、0 失败、208 过滤，含首轮 15 项和新增 3 项。根目录 `pnpm check:repo`、`pnpm run check:rust`、`pnpm run build:rust` 均通过。`RUST_TEST_THREADS=1 pnpm run test:rust` 常规 357 通过、0 失败、240 忽略，提交前检索专项 1 通过。零测试目标仍为主程序与 Web Server 单元目标和六个库文档目标。本任务相对整合基线新增生产 292 行、测试 267 行。未触及 TS。开发已实现，验证已有实测，正式验收未判定，平台与原生竞态限制同上轮。

### 2027-01-02 TEST-25 后继先续聊再回传

复审发现 `532f4dc5b20ff958bb47f159ced96548d9c702dc` 在第一次交接后的探针处停止取证，且尚未发布的后继目标无法在标题待决时回传新轮次。整合 main `84b3a3550d918ddbaa857b763bf3501f927f897f`，按上轮环境复验 crates 树 `64391ace620deca322802254409430b65db54750`。

扩展 [sync_title_conflict_history 两个方向](../../../crates/macaron/tests/sync/initial/incremental.rs)。接收后先在后继追加探针并改成第三个名称，再选择 titleHistory、单独确认 original。预期只推进历史并保留三方候选。实际退出 1、titlePending，交接指向后继，标题依据不变，待决记录保留原活动 ID。重复答复不改变存储或共同记录。重新询问仍有原活动和后继选项，暂缓后对端接收并重试两次，原生目标、创建回执与双方记录未变。逐个重开原活动、后继及对端，三个名称各自保留。回程目标的环回模型请求按序读到共同前缀、首次追加、后继追加和回程探针各一次。刷新确认并选原活动，titleVerified 后仅后继采用原名称，原活动及对端未改，待决 ID 清除。

在 crates/ 运行 `RUST_TEST_THREADS=1 cargo test -p macaron --test projects -- --ignored initial::sync_title_`，18 通过、0 失败、208 过滤。根目录 `pnpm check:repo`、`pnpm run check:rust`、`pnpm run build:rust` 通过。`RUST_TEST_THREADS=1 pnpm run test:rust` 常规 358 通过、0 失败、240 忽略，提交前检索专项 1 通过。零测试为 macaron 主程序、macaron-web-server 库单元目标及六个库文档目标。相对本轮 main 新增生产 349 行、测试 318 行。未触及 TS。开发已实现，验证已有实测，正式验收未判定。未执行双机、Linux、Windows、非 Local 和全部忽略项，原生改名最后复核与写入间仍有竞态。

<a id="title-pair"></a>

### 2027-01-02 TEST-25 同项目异名续写与独立改名

首轮独审 P1。沿用上轮 macOS、Local、两套隔离身份和官方 RPC。在同一项目中按逻辑 ID 排序交换 X、Y 角色，X 双方异名且本机严格续写，Y 仅对端改名。新增 [sync_title_pair_conflict_first 和 last](../../../crates/macaron/tests/sync/initial.rs)，[断言与读回](../../../crates/macaron/tests/sync/initial/incremental.rs)共用正式 CLI。

在 crates/ 运行 `RUST_TEST_THREADS=1 cargo test -p macaron --test projects -- --ignored initial::sync_title_pair_`。先对 `cf505655addff7f9aaf3a32a4f69cbdb06b752ba` 只加用例，1 通过、1 失败、226 过滤，退出 101。X 在前时预期 titleVerified，实际 titleConflict。修复后以 main `84b3a3550d918ddbaa857b763bf3501f927f897f` 上的候选 crates 树 `6f7bc6905ead3d21998eec3dc952b5cfc716cb2a` 复跑，2 通过、0 失败、226 过滤，退出 0。

两种顺序均得到以下结果。

- Y 换版后，提交 X 的旧 titleRemote 和 titleHistory 均不写。存储、创建回执、目标集合、本机两条会话基线及 Y 本机标题符合预期。无答复时先完成 Y 的独立改名，仅 Y 的 title 记录改变，X 的记录及代次不变。
- 刷新后 X 获得裁决，选择 titleHistory 仅返回原文确认，选择 original 后才发布，titlePending 退出 1。重放发布确认和旧标题答复后存储、目标集合、创建回执及基线无变化。重开发布原文，共同前缀完整，新增消息仅一次。
- 改名后和发布重试后分别按四个原生 ID 重开。X 两端各自保留名称，Y 两端均为来源名称，未归档，工作目录、项目 ID、轮次未变。两个标题依据与发布前一致，对端基线不变。

同目录运行 `RUST_TEST_THREADS=1 cargo test -p macaron --test projects -- --ignored initial::sync_title_`，20 通过、0 失败、208 过滤，含上述两例。根目录 `pnpm check:repo`、`pnpm run check:rust`、`pnpm run build:rust` 通过。`RUST_TEST_THREADS=1 pnpm run test:rust` 常规 358 通过、0 失败、242 忽略，提交前检索专项 1 通过。零测试为主程序、Web Server 库单元目标和六个库文档目标。相对 main 新增生产 358 行、测试 415 行，双会话回归使测试超过初估。无 TS 改动。开发已实现，验证已有实测，正式验收未判定。多次交接后选择先前后继、跨平台和真实双机未验，原生改名竞态仍存在。
