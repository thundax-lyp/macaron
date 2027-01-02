# SYN-04 主会话与侧边历史验证证据

[需求](../../10-requirements/REQ-SYNC.md#req-syn-04) · [分册](../READINESS-SYNC.md#syn-04) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-syn-04-01"></a>

## SYN-04-01 侧边查阅

相关对照见[排除、撤权与侧支读回](SEL-03-VERIFICATION.md#sel-03-08-b1)。

### 侧边归档开发验证 2026-12-28

#### 版本与验证条件

基线 `712a608443dff5f49220431baf7145ec274a385f`，未提交工作区 `git diff -- crates | shasum -a 256` 为 `f8dfcccfdb472716b97384bbe2b42af9b537633a30c4fdc123069c2cc79ae5fc`。macOS arm64，Cargo 1.99.1，pnpm 12.15.0。使用临时 CODEX_HOME 和独立临时 Local 明文目录。合成共同祖先、A1、B1、B2 与异常版本。仅调用 [Core 测试](../../../crates/macaron-runtime/src/restore/single_tests.rs)，直接提供已打开的样本和模拟阅读有效性，未调用原生服务。

#### 执行与复跑

在 crates 目录设置隔离的临时 CODEX_HOME，执行 `cargo test -p macaron-core --locked --lib backup::restore::single::tests`。首轮过滤 syn04 的 2 项通过，增加保存失败回归后两轮均 6 通过、0 失败、0 忽略、33 过滤，退出 0。含新增 3 项和原有 3 项，不累计轮次。每次重建样本，删除来源目录后重开接收存储。根目录 `pnpm run check:rust` 首轮报告多余单元表达式，修正后格式和编译通过，Clippy 退出 101，剩余 4 条 dead_code，涉及 comparable、Fork、proof、preserve 和 read_side。等待 SEL-03 后接入生产路径。

#### 逐项实测

| 场景与断言 | 预期和独立读回 | 结果与定位 |
|---|---|---|
| 独立新增、双方分叉 分叉输入 | B1、B2 正反顺序和重复保存，反向保存 A1。移除来源后按版本重开，A 侧 2 条、B 侧 1 条，逐版核对首尾和轮数，主线程引用各自保留，逻辑引用一致 | 符合，exchange_and_reopen_without_source |
| 分歧判断 证据不足 | 同长改写祖先、遮盖相同、缺失继承信息均拒绝，未创建接收登记 | 符合，insufficient_evidence_and_failed_save |
| 侧支增长、05 保存失败 | 改写 B1 前缀或在计划后阻断接收目录，恢复目录后登记不变，B1 可读、B2 不可读。移除登记后再次查找失败 | 符合，prior_side_remains_after_changed_prefix_or_store_failure |

#### 限制

尚未从真实授权范围定位主线和祖先。未验证 CLI、业务 RPC、官方 RPC 重启续聊、回退续写 回退再换机、跨端媒体转换、正式 Sync 协调记录或产品验收。当前遇到侧边登记时冻结原生写入。不得据此判定业务场景通过。

更新 Readiness 和索引后，根目录 `pnpm check:repo` 退出 0，检查 3542 个本地链接，格式检查通过。`git diff --check` 退出 0。

独立部分提交前补跑同一源码，临时 CODEX_HOME 下根目录 `pnpm build:rust`、`pnpm test:rust` 均退出 0。合计 268 通过、0 失败、84 忽略，5 组零测试。未运行扩展专项。上述 Clippy 缺口仍在。

### 来源授权基线整合 2026-12-28

合并前独立提交 `90a440458bcdacbada9bd8cfd09e58327c6e3ff6`，整合 main `f4141f2ea2501ac15821fb49730060a971bc574e`。相对 main 的 crates 暂存差异 SHA-256 为 `82800c0c0b4cda80b7072e1b1d4c36e73ee3b1ec1b525abd5a0bba8324e433f7`。保留 received_header 校验及完整版本读回。环境、隔离和 双方分叉、05 合成样本同「侧边归档开发验证」。

根目录临时 CODEX_HOME 下依次执行 pnpm check:repo、check:rust、build:rust、test:rust，退出码依次为 0、101、0、0。Rust 测试 268 通过、0 失败、102 忽略、5 组零测试，未执行扩展专项。Clippy 仍有「侧边归档开发验证」所列 4 条 dead_code。此轮仅验证基线整合，未接入生产入口。SEL-03 的依赖检查要求原生回执，侧边登记没有原生目标，需兼容后再验证。正式验收仍受阻。

### Local 双端分叉 2026-12-28

#### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | 双方分叉、05，独立新增 分叉输入和 回退续写 回退再换机。开发层以官方 RPC 及真实 CLI 为主，业务 RPC 对照只读预演，Core 注入异常 |
| 被测交付物 | main `f4141f2ea2501ac15821fb49730060a971bc574e`，工作区 `git diff origin/main -- crates \| shasum -a 256` 得 `33a58607178c93faf7ba0b52210e4c6e2da416ee9f92d8ee843242c831db1a41`。生产 609 行，测试 498 行，按差异新增非空行计 |
| 环境 | macOS arm64，pnpm 12.15.0，Cargo 1.99.1，Local 明文。LA03_CODEX 使用官方 0.180.0 原生可执行文件，stdio initialize 启用 experimentalApi。临时 HOME、CODEX_HOME、绑定项目、外部副本及本机接收归档分离，模型使用回环 Responses |
| 独立对照 | A 的原生线程及 B 的新目标分别在分叉前取 ID，预先指定两端互斥的消息标记。对照本机配置目录文件摘要、仓库对象字节和基线引用。测试清理各自临时样本 |

#### 执行与复跑

1. 仓库根目录使用隔离的临时 CODEX_HOME。用 `pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust` 检查并构建当前版本。专项使用下列命令。
2. [syn04_exchange](../../../crates/macaron/tests/sync/divergence.rs) 通过 project/create、thread/start、turn/start 生成祖先。A 备份，B 加入同一数据集并绑定，按设备授权后用 restore --snapshot 和 --thread 选中原文，分别确认恢复及阅读。B 用 thread/resume 续写并回备，A 独立续写并备份。用单版 grant 授予本机主线及祖先的读取权限。跨端输入使用独立副本，先核验未授权暂停，再授权并交换。
3. 逐次重开宿主，以固定版本恢复 B1、A1、B2，再恢复 B2。删除外部副本后，按原 --replica 路径、--snapshot 和线程 ID 调用 thread read，撤销 B1 的阅读许可后再次查询。重启宿主后按原 ID 续写，另起服务通过 thread/read 独立核对。
4. [Core 对照](../../../crates/macaron-runtime/src/restore/single_tests.rs) 使用独立临时存储逆序投递，并在计划后阻断 received 目录。每次重新运行都重建初态。

```sh
pnpm test:extended offline::restore::syn04_exchange offline::restore::restore_chain offline::restore::sel03::service_boundaries offline::restore::sel03::imported_dependency offline::restore::sel03::pack_registry offline::restore::joined_first_original offline::restore::single::single_pack_versions offline::restore::single::representation_inherited_mask offline::restore::retry_pinned_version_after_publication
```

#### 逐项实测

| 场景与断言 | 预期 | 实测及定位 |
|---|---|---|
| 独立新增、双方分叉 | 分叉双方保留本机主线，逻辑 ID 一致，未授权不写 | syn04_exchange 未授权时无确认且目录摘要一致。授权后两端 targetThreadId 各自不变，logicalThreadId 均为 A 原 ID。重启后两端分别新增 1 轮，读回各自标记，均无对方分叉标记 |
| 侧支增长 | B2 增长不覆盖 B1，不重复收纳 | 两次恢复 B2 均返回 2 条侧边引用。exchange_and_reopen_without_source 正逆序均在 A 读回 2 版、B 读回 1 版。prior_side_remains_after_changed_prefix_or_store_failure 保存失败后恢复目录，登记与先前相同，仅 B1 可读 |
| 侧支保留 | 断源逐版读取，Restore 不推进协调基线 | 删除外部副本后逐版命中 B1、B2、A1，B1 不含 B2，双方均不混入本机分叉，断源撤权后 B1 拒读。双方 baseline 引用均缺失，预演 changed 为 0。正式 Sync 留给 SYN-02 |
| 分歧判断 | 无依据不判同版 | insufficient_evidence_and_failed_save 覆盖同长前缀改写、相同遮盖、缺继承来源，均未创建侧边登记。既有领域测试另覆盖不同原值遮盖碰撞 |
| SEL-03 兼容 | 合法侧边无原生目标仍为依赖，普通回执缺失及未知或损坏侧边暂停 | CLI 与 SyncPreview 对照为 dependencyReview，配置与仓库保持原样。损坏侧边分别填 null、未知字符串、空对象，均 observationFailed，复原后恢复依赖判定。imported_dependency 检查普通登记及原生回执缺失 |
| 回退续写 | 撤销轮不进入下一端上下文，保留图片、工具结果及 B 新轮 | restore_chain 在 A 执行 thread/revert 后续写，B 续写再交 C。核对回环模型输入的轮次顺序、原图、缺图占位、工具调用与结果 ID，撤销标记缺失，重启后读回原生新增轮 |

#### 失败与限制

首次使用 Node 启动器时隔离环境 initialize 返回 Kind(TimedOut)，改用同版本原生程序。接入分流前真实交换出现新目标 ID。初次使用项目授权时原文预览暂停，按接口改用单版本阅读许可后复测。前两轮静态检查缺口见第 5、6 轮。

本轮限同一数据集的 Local 单线程、可重开直接祖先及已发布且可核对的本机主线。缺少逐版本授权、原生内容已变化或跨多层来源不能核实时暂停。离线测试删除外部副本，保留已绑定的本机仓库和配置。普通项目授权及业务 RPC 不开放显式原文。未验证项目批量收纳、正式 Sync、跨平台或用户验收。

「Local 双端分叉」仓库根目录 check:rust、build:rust、test:rust 均退出 0，默认 268 通过、0 失败、103 忽略，5 组零测试。定向扩展 8 通过、1 失败，退出 1。single_pack_versions 在 single.rs:987 的严格追加预览未返回 newThread。将分叉授权检查移至核实存在本机回备后，未回备目标沿用既有独占与未续写校验。修正差异 SHA-256 为 `72a873feacc40309485eb1159efeecb6ff484594281b32af45829a24bb0bf77c`，在 crates 运行 `cargo test --locked -p macaron-cli --test projects single_pack_versions -- --ignored --nocapture`，1 通过、0 失败、88 过滤。后续完整复验见「侧边授权与旧版兼容」。

### 侧边授权与旧版兼容 2026-12-28

#### 版本与验证条件

沿用「Local 双端分叉」 main、平台、版本、样本与隔离条件。相对 main 的 crates 差异 SHA-256 为 `8be78f78be874a689b12b06578b3c170f4469aa60fe411dbd9dec561a35d0829`。合计 1190 行，另计文档。复用了已有的换机、旧版连续恢复、授权与损坏回执回归。

#### 执行与复跑

复跑「Local 双端分叉」命令及逐项断言。[真实交换用例](../../../crates/macaron/tests/sync/divergence.rs)另在 crates 下用 `cargo test --locked -p macaron-cli --test projects syn04_exchange -- --ignored --nocapture` 定向运行，1 通过、0 失败、88 过滤。只记录合成标记的命中与否。以下对照均以独立 CLI 进程重开配置，读取前后比对配置文件摘要。

#### 逐项实测与读回

| 场景 | 独立改变的条件 | 预期和实测 |
|---|---|---|
| 侧支增长、03 | 已保存 B1 和 B2，单独撤销 B1 阅读许可，再恢复 B2 | B1 读取退出 1，无 B1 正文。列表仅剩 B2，重新授予 B1 许可后列表恢复两条，未重复登记 |
| 侧支保留、SEL-03 | 仅排除 B 的协调资格 | B1 固定版本读取退出 0，恢复固定 B2 仍列两版 |
| 侧支保留、SEL-03 | 保留单版阅读许可，撤销设备授权 | 在线 B1 退出 1，旧快照恢复不返回侧边引用或恢复确认。再授权并移除外部副本后，读取、撤权后拒读、再授权读取依次退出 0、1、0。断源单独撤销阅读后退出 1 |
| 独立新增、分歧判断 | 同一组历史分别检查同设备追加顺序、跨设备分叉及本机当前轮次 | 复用顺序分组，原始摘要保留所有字段。跨设备仅在原文封印验证后规范化线程 ID 和继承定位字段，逐轮另验 OriginTurn 和祖先。原生读回只对照本机轮次，继承轮次由归档核对 |

#### 复核范围

[接收登记](../../../crates/macaron-runtime/src/restore/succession.rs)和[依赖检查](../../../crates/macaron-runtime/src/restore/dependencies.rs)共用侧边类型校验、接收键和已重开的 manifest 摘要。严格追加与分叉复用 [lineage](../../../crates/macaron-core/src/sync/lineage.rs) 的判定，同设备仍需世代方向一致及严格前缀。断源阅读逐版核验登记、来源策略和阅读许可，不依赖仍可连接到原副本。「Local 双端分叉」限制继续适用。

「侧边授权与旧版兼容」根目录 pnpm check:rust、build:rust、test:rust 和「Local 双端分叉」列出的定向 test:extended 均退出 0。默认 268 通过、0 失败、103 忽略，5 组零测试。定向扩展 9 通过、0 失败，含旧版 single_pack_versions、回退换机 restore_chain 和新增 syn04_exchange。未执行完整扩展清单。

### 外部祖先副本 2026-12-29

基线 `f4141f2ea2501ac15821fb49730060a971bc574e` 至 `a1ec447dbbaf132ccedba36f81dcd7a8d685d372` 的全量静态复审发现首次外部恢复后祖先误用默认仓库。退出审查后返修，12 月 28 日按「Local 双端分叉」环境、隔离和命令实测，29 日续办核对相对基线的 crates 差异 SHA-256 仍为 `d00b212d2533664882f7ebe32dd513619ccaef32cc5402cb4fad4b863f50e2ff`。原估算生产 680、测试 720 行，实际 701、682 行。生产多 21 行用于原交接回执、目录指纹和读前读后许可核验，不搜索其他副本。

- 双方分叉/05、独立新增。[syn04_exchange](../../../crates/macaron/tests/sync/divergence.rs) 改由 B 经 --replica 恢复外部 A0。双端续写发布后，保留默认仓库相同快照，将外部目录换成同路径同内容的新目录。预期拒绝错误祖先。实测 A1 预览退出 1 无确认，旧确认退出 1，交接文件和官方 RPC 线程集合不变。恢复原目录后交换成功，逻辑 ID 仍为 A 原线程。移除外部副本后分别读回 B1、B2、B3 和 A1，重启后两端按各自主线 ID 续聊并以 thread/read 排除混入对方内容。
- 定向初跑及定位复跑各 1 失败，A1 无确认，原因是误查原生回执中不存在的 selection。改为从单版许可取得选版并核对实际祖先，定向 1 通过、88 过滤。pnpm check:rust、build:rust、test:rust 及「Local 双端分叉」 test:extended 均退出 0。默认 268 通过、0 失败、103 忽略、5 组零测试，专项 9 项全通过，含 回退续写 回退换机。「线程回备与同历史快照」默认 A0 交换证据对应上轮构建。正式 Sync、多来源和跨平台验收仍未覆盖。

### 显式纳入归档项目 2026-12-29

基线同「外部祖先副本」。静态复审至 `7f9bcc546d7832de923d105be3adaa2294df9500` 全部差异发现分叉入口固定使用普通恢复目的。结束审查后让计划、分叉检查、确认复核与接收共用归档选择，不改变来源与阅读许可。返修 crates 差异 SHA-256 为 `1bbc1752d727c0c9949a68142abda3a927eaba0b1d0519f623ee96900b9e3086`。

- 双方分叉 入口兼容。沿用「Local 双端分叉」隔离环境及命令。[syn04_exchange](../../../crates/macaron/tests/sync/divergence.rs) 初跑与定位复跑各 1 失败，已有交换项目无法取得归档确认，未到恢复断言。改用独立合成来源发布并归档，同数据集另一设备获来源授权后首次恢复。默认退出 1 且无确认，显式纳入后取得恢复和阅读两份确认，去掉 --include-archived 提交原答复退出 1。两次均独立比较接收端配置目录摘要、RPC 线程集合及仓库文件，未发生写入。保留该选项提交相同答复成功，关联 verified，官方 thread/read 核对 ID、目标项目及空原生轮次。
- 定向 1 通过、88 过滤。pnpm check:rust、build:rust、test:rust 退出 0，默认 268 通过、0 失败、103 忽略、5 组零测试。pnpm test:extended 在「Local 双端分叉」 9 项后追加 offline::restore::scope::archive_preserves_replica_grant，10 项全部通过，含外部 A0 和断源复验。未验证已交换项目的归档操作，正式验收限制同「外部祖先副本」。

### 归档前回备的分叉 2026-12-29

基线同「外部祖先副本」。静态复审至 `ad112158268796eaf57b532c28556001523ebd27` 发现「显式纳入归档项目」只覆盖首次恢复。退出复审后补齐同一数据集、来源设备和线程的直接祖先核验。返修 crates 差异 SHA-256 为 `b4243885a75d039073486525bb26e0cc909eb46526da785830580ac5e93f5450`。生产 720、测试 833 行，比原估算 680/720 多 40/113 行。本轮增加 4 行生产和 98 行测试用于限制同来源及验证完整交换。

- 双方分叉/05。[syn04_exchange](../../../crates/macaron/tests/sync/divergence.rs) 中 E 先恢复 A 的初版，独立续写并回备、取得本机单版许可。A 再续写发布并归档。E 从外部副本默认恢复退出 1，无确认。显式纳入后去掉选项提交答复仍退出 1，两次操作前后接收端文件摘要、RPC 线程集合、默认仓库和外部副本文件一致。保留选项提交后，目标仍为 E 原线程、逻辑 ID 仍为 A 原线程。删除外部副本后 CLI 读回 A 的续写，RPC 重开 E 读回本机续写，两边均无对方新增轮次。
- 环境、隔离与命令同「显式纳入归档项目」。定向 1 通过、88 过滤。pnpm check:rust、build:rust、test:rust、test:extended 均退出 0，默认 268 通过、0 失败、103 忽略、5 组零测试，10 项专项全部通过。git diff --exit-code origin/main 核对 backup.rs 和 restore/chain.rs 无变化。Backup 仍用普通恢复目的核验继承，未向其传递 Restore 选择。源项目归档后再回备的能力未扩展、未验证，正式验收限制同「外部祖先副本」。

### 残留登记撤权 2026-12-29

「组合页预算与授权」基线不变。静态复审 `7470f70..3713790` 发现仅剩 scope 的登记撤权误报正常。结束复审后补核残留文件，返修 crates 差异 SHA-256 为 `25085b22319ab4843f27175457a3732d7d24f7518507b0150a32436558ce25cb`。生产 751、测试 925 行，较原估算 680/720 多 71/205 行，本轮增加 3/13 行。

- 侧支保留/05。[syn04_exchange](../../../crates/macaron/tests/sync/divergence.rs) 分别破坏 side 内容、移除登记主体并保留 scope。两次在线撤权均返回 readGranted=false 和 frozen=true，断言读取退出 1、再恢复预览冻结且配置文件摘要不变，恢复登记原件后仍拒读。「组合页预算与授权」正常在线、断源撤权和映射复用同步复验。
- 首次定向 1 失败，重建登记原件后未恢复私有权限，后续仅出现撤权选项。恢复 0600 后定向 1 通过、88 过滤。环境、隔离和命令同「显式纳入归档项目」，pnpm check:rust、build:rust、test:rust、test:extended 均退出 0，默认 268 通过、0 失败、103 忽略、5 组零测试，10 项专项全部通过。限制同「归档前回备的分叉」。

### 整合共享读取路径 2026-12-29

首轮独审返修静态复审覆盖 `7470f70..866500f`，第 14～15 轮两项修复通过。随后在原分支整合 #91，基线更新为 `03d22424b25f079721818876dee939b483d28547`。相对此 main 的 crates 差异 SHA-256 为 `7f00ebff83fb6899175542da5c28b8f292fd365887e712d48ed436d1e571c8b8`，生产 751、测试 925 行，偏差同「残留登记撤权」。核对 [QRY-03 证据](QRY-03-VERIFICATION.md) 与新 main 一致，Readiness 与证据索引仅 SYN-04 行有差异。

- 独立新增、双方分叉/05、回退续写。沿用「显式纳入归档项目」环境、隔离和命令，pnpm test:extended 在原 10 项后追加 offline::restore::qry03::archived_sources、offline::restore::qry03::fixed_without_unrelated_source、offline::restore::qry03::both_devices。pnpm check:rust、build:rust、test:rust 及上述专项均退出 0。默认 272 通过、0 失败、108 忽略、5 组零测试，专项 13 通过、0 失败。
- 整合后复跑第 14～15 轮映射文件读回、无映射参数重复恢复、拒写与撤权状态对照，保留第 7～13 轮双向交换、断源逐版读回和重启续聊断言。共享读取路径补验归档来源、固定版本与双设备读取。未跑其余专项、全量 CI、正式 Sync、跨平台验收或归档后回备。

### 断源且登记主体缺失 2026-12-29

「整合共享读取路径」基线不变，静态复审至 `055b106d715c344c8e59d163949729dbb365f5a3` 后补验两种异常叠加。返修 crates 差异 SHA-256 为 `151f043112202911e4dc8330e3af0eedddfa5e0122f102326d46aeae0dafa3c4`。生产 755、测试 932 行，较原估算 680/720 多 75/212 行，本轮增加 4/7 行。

- 侧支保留/05。[syn04_exchange](../../../crates/macaron/tests/sync/divergence.rs) 删除 B1 登记主体、保留 scope，并移走外部副本。仅在撤权入口核对原许可路径和 scope 的版本、线程。实测撤权成功，readGranted=false、frozen=true。放回副本后读取退出 1，恢复预览冻结且文件摘要不变。再还原私有登记原件仍拒读。正常在线与断源撤权、映射保存及省略映射重放同步复验。
- 环境、隔离、命令及限制同「整合共享读取路径」。初版定向 1 通过、93 过滤。进一步限定仅登记主体缺失时启用该判断后，pnpm check:rust、build:rust、test:rust、test:extended 退出 0，默认 272 通过、0 失败、108 忽略、5 组零测试，13 项专项全部通过。

### 断源且登记截断 2026-12-29

「整合共享读取路径」基线不变，静态复审至 `6eeeb739408d2b078754f181345c144c4698383d` 后补验登记主体存在但不可解析的情况。返修 crates 差异 SHA-256 为 `82fa7a7c1c312b76b0a1f01bf8f4114754db60861fd68b8a33d11e06af77048e`。生产 754、测试 934 行，较原估算 680/720 多 74/214 行。

- 侧支保留/05。仅撤权时，原副本缺失且原许可路径和 scope 绑定版本、线程均吻合，不再要求登记主体也缺失。[syn04_exchange](../../../crates/macaron/tests/sync/divergence.rs) 将登记截断至一个左花括号并移走副本，撤权返回 readGranted=false、frozen=true。还原副本后读被拒，预览冻结且配置摘要不变，再还原登记原件仍拒读。同步复验第 14～17 轮映射和撤权对照。
- 环境、隔离、命令及限制同「整合共享读取路径」。pnpm check:rust、build:rust、test:rust、test:extended 退出 0，默认 272 通过、0 失败、108 忽略、5 组零测试，13 项专项全部通过。

### 独立撤销原许可 2026-12-29

「整合共享读取路径」基线不变，静态复审至 `3d8876a4347fb6648314a1db0612b526d3d5ae99` 后将撤权身份与交接状态分开核验。返修 crates 差异 SHA-256 为 `069e15cf73798b6b4aaba89e69d33ed5eca698478a700ba51aeaf19ea098a103`。生产 768、测试 961 行，较原估算 680/720 多 88/241 行。本轮增加 14/27 行，覆盖接收清单旁证和仅授权对照。

- 侧支保留/05。仅撤权按本机原许可路径、完整选版证明（含数据集、设备和版本）、线程及当前撤权绑定核对。确认摘要绑定整份许可与操作世代。未更改读取或恢复授权。主体缺失时，残留交接文件或连续接收槽中同一证明和线程的清单可证明结果待核。没有证据不能推断曾交接，所有旁证同时丢失无法识别。
- [syn04_exchange](../../../crates/macaron/tests/sync/divergence.rs) 移走外部副本并删除 B1 主体与 scope，保留接收内容。撤权返回 readGranted=false、frozen=true。放回副本后读取退出 1，恢复预览冻结且文件摘要不变，再还原登记与 scope 仍拒读。仅授权未交接的 A1 撤权返回 readGranted=false、frozen=false。正常侧边在线及断源、主体损坏、截断和残留 scope 均同步复验。
- 环境、隔离、命令及限制同「整合共享读取路径」。补仅授权对照前定向 1 通过、93 过滤。最终 pnpm check:rust、build:rust、test:rust、test:extended 退出 0，默认 272 通过、0 失败、108 忽略、5 组零测试，13 项专项全部通过。正式 Sync、多来源、跨平台验收和归档后回备未验证。

### 接收槽缺口与原生回执 2026-12-29

「整合共享读取路径」基线不变，静态复审至 `8e92f4312b98b4362e02e18e22d7c35945a88dc1` 后复用原生 receipt 校验，按文件名摘要格式和内容一致的同系列登记数限定槽核对次数。跳过缺口，只有完整证明与线程匹配才算交接旁证。系列登记本身缺失可能使范围不足，不能据此认定后续版本不存在。crates 差异 SHA-256 为 `5482df962c2c1144d583194f513f9ab544bd8c04466b5ecdd760503bb1386b31`。生产 802、测试 1032 行，较原估算多 122/312 行，本轮增加 34/71 行。

- 侧支保留/05。[syn04_exchange](../../../crates/macaron/tests/sync/divergence.rs) 断源后分别删除 B1 接收清单及 B2 主体和 scope、删除 B 端 A0 的 handed。撤销 B2 和 A0 均返回 frozen=true、readGranted=false。放回副本后 B2 预览冻结，A0 预览 newThread=false 且未补 handed，配置摘要均不变。还原全部原件后两项独立读取仍退出 1。
- 初版定向 1 通过。加强读回后两次各失败 1 项，先未在第二组前重新断源，再误将原生未完成交接预览等同侧边冻结。保留原生确认机制，改查撤权冻结、预览不建目标和无写入。最终定向 1 通过、93 过滤。环境、隔离、命令和限制同「整合共享读取路径」，pnpm check:rust、build:rust、test:rust、test:extended 退出 0，默认 272 通过、0 失败、108 忽略、5 组零测试，13 项专项全部通过。

### 整合首次同步 2026-12-29

原分支整合 #92，基线 `cc914d2541eb0e2bc6dfb6b9d5edaadbec6cda54`。相对新 main 的 crates 差异 SHA-256 为 `da9ecfd9ee13fd56ac9067a5b088441b048f1e9a9a015ef6ebafdf4a263671fa`，生产 802、测试 1032 行，较 680/720 多 122/312 行。保留 [SYN-01 证据](SYN-01-VERIFICATION.md) 与索引。指定快照仍按原版核验，不替换为其他快照。

- 独立新增、双方分叉/05、回退续写。环境、隔离及命令同「整合共享读取路径」，pnpm test:extended 在 13 项后追加 offline::restore::sel03::syn01_pairs、offline::restore::sel03::syn01_rpc、offline::restore::sel03::syn01_missing_and_restore、offline::restore::sel03::syn01_masked_and_revoked。pnpm check:rust、build:rust、test:rust 与上述专项均退出 0，默认 272 通过、0 失败、120 忽略、5 组零测试，17 项专项通过、0 失败。
- 复验同版原文、业务 RPC、来源缺失与撤权，重跑双端主线重启续聊、断源逐版读回、回退换机和第 14～20 轮映射、回执及撤权断言。系列登记缺失限制同「接收槽缺口与原生回执」。未覆盖分叉主线最新仅有遮盖时另选原文、归档后回备、正式 Sync、多来源及跨平台验收。

### 整合多来源候选 2026-12-29

复核通过的 `ef8a4fabda9467597da95d18c1951784a32b0131` 整合 #93，基线更新至 `d4fa7ecc7839022f207f75ab19a60706284f7a8c`。Readiness 相邻行冲突分别保留双方最新记录，[SYN-03 证据](SYN-03-VERIFICATION.md) 与 main 一致。相对新 main 的 crates 差异 SHA-256 仍为 `da9ecfd9ee13fd56ac9067a5b088441b048f1e9a9a015ef6ebafdf4a263671fa`。生产 802、测试 1032 行，偏差同「整合首次同步」。

- 独立新增、双方分叉/05、回退续写。隔离环境和命令同「整合首次同步」，在 pnpm test:extended 的 17 项后追加 offline::restore::sel03::syn03::versions、offline::restore::sel03::syn03::projects、offline::restore::sel03::syn03::partial_batch 和 offline::restore::sel03::syn03::missing_companion。pnpm check:rust、build:rust、test:rust 与上述专项均退出 0，默认 272 通过、0 失败、124 忽略、5 组零测试，21 项专项全部通过。
- 来源解析与发布成员核验变化后，复验候选版本、项目、部分批次和配对缺失，重跑来源撤权、同版原文、RPC、双端分叉、重启续聊、断源逐版读取、映射和损坏登记对照。仅验证候选预览及已有 Restore 路径，未覆盖多来源选主执行、正式 Sync、归档后回备或跨平台验收。系列登记缺失限制同「接收槽缺口与原生回执」。

<a id="evidence-syn-04-02"></a>

## SYN-04-02 侧边更新

### S05 历史关系与续写资格

基线 `59d8235` 的 S05 工作区，Darwin arm64，合成记录和隔离的本地副本。TEST-07、TEST-18、TEST-19 补证。根目录 `pnpm run check:rust` 和 `pnpm run test:rust:fast` 通过，332 项通过，217 项忽略，8 组零测试。

- [历史比较](../../../crates/macaron-core/tests/domain/sync/lineage.rs)直接调用生产 compare、extension、CandidateHistory 和 VerifiedHistory。核对共同起点、同续写、双向严格前缀、分叉及追加位置。改写、交换、截断和改写后增长不能作为续写。两端内容相同仍不能代替基版。已知共同位置前的资源引用冲突、缺失媒体表示、记录数不符或清单替换均不能据以继续。
- [遮盖与回执](../../../crates/macaron-runtime/tests/domain/protection/redaction.rs)在内存存储中独立重开两份不同原文产生的相同遮盖结果。两者仅可查询，换会话重开失败。核对实际索引与原文绑定另见[媒体证明](../../../crates/macaron-runtime/src/backup/media_tests.rs)。
- 在 crates 下执行 `cargo test --locked -p macaron --test projects -- --ignored divergence:: --test-threads=1`，使用 LA03_CODEX 指向 Codex 0.180.0。[双端分叉](../../../crates/macaron/tests/sync/divergence.rs) 1 项通过，202 项过滤。该结果限同机隔离副本。
- 同一 projects 目标按 `--ignored media:: chain:: initial_images initial_union initial_lost_receipt initial_masked_and_revoked init_missing_history init_corruption sync_increment candidates:: --test-threads=3` 运行，52 项通过，1 项失败。[initial_union_images](../../../crates/macaron/tests/sync/initial/union.rs) 在[临时目录清理](../../../crates/macaron/tests/fixtures/offline.rs)时出现 DirectoryNotEmpty。改用 `--ignored initial::initial_union_images --exact --test-threads=1` 连续三轮各通过 1 项。并发清理失败原因未确认。

旧 B13 的三份分段历史判定器曾在 `ce6e684` 以公开 Rust 模块运行 7 项。其专用 Pin、Basis、Receipt 和 Pause 已移除。旧测试中的转换回执、同修订冲突及协调引用不变断言只适用于旧版本。当前对照覆盖上述实际入口，不证明任意转换链、跨机器重启续聊或完整 TEST-07 验收。

### 祖先缺失和副本重放 2026-12-28

#### 版本与复验

首次自审基线 `f4141f2ea2501ac15821fb49730060a971bc574e`，HEAD `3c504c8b92cf4edd1b39be93bcc29b42561917e4`。静态审查后返回开发验证阶段。相对该 main 的返修 crates 差异 SHA-256 为 `2bed1c187d66cbef7d6331b4e8f6b5cc3cb2584c6dfed56728ba33518c48db20`。环境、隔离、准备与命令同第 7～8 轮。

#### 逐项实测

- 分歧判断。「侧边归档开发验证」直接构造 Fork 的缺失继承字段对照不能证明入口行为。本轮 [syn04_exchange](../../../crates/macaron/tests/sync/divergence.rs) 在授权后、B1 首次收纳前分别拿走 A0 的单版本许可和发布完成定位记录，执行真实 restore。两次均退出 1，无确认，Macaron 文件摘要与官方 RPC 线程集合不变，baseline 仍缺失。逐次恢复原文件后双向收纳成功。已知存在本机继承记录但首轮无法定位时暂停。完全无继承标记且无任何交接记录时不能从内容反推身份。
- 侧支增长。撤销外部副本的 B1 阅读许可后，改用默认仓库相同快照。预览退出 1，无确认或配置变化。回到原副本重新授权仍可读。A1 已收纳后重放 A0，预览 newThread=false，确认时因 B 目标已有续写退出 1。通过交接文件和官方 RPC 核实无新增或改写，保留原有主线保护。
- 同一版本定向 syn04_exchange 1 通过、88 过滤。根目录 pnpm check:rust、build:rust、test:rust、定向 test:extended 均退出 0。默认 268 通过、0 失败、103 忽略，5 组零测试。「Local 双端分叉」所列 9 项专项全部通过，覆盖回退换机、严格追加、业务 RPC 和双向分叉。其余限制同「Local 双端分叉」。

### 线程回备与同历史快照 2026-12-28

对 `8923f93f1c336fec5270f6b028f804ed87daf5c4` 的静态复审结束后返回开发验证。相对「祖先缺失和副本重放」同一 main 的 crates 差异 SHA-256 为 `ff8751e5410081f113d2ed2cedbd2c5c6fdb6de96407409e3b86d27aee9822c4`。环境、隔离、准备、命令及验收限制同第 7～9 轮。

- 独立新增、分歧判断。在 [syn04_exchange](../../../crates/macaron/tests/sync/divergence.rs) 中，C 已回备同项目其他线程，恢复 A0 后未续写目标。预期并实测 A1 仍可严格追加，确认后新旧目标不同，官方 thread/read 分别核实两个目标和无关线程。B 已发布目标，拿走 B1 完成记录后，新预览无确认，旧确认退出 1，交接文件与 RPC 列表不变，恢复记录后成功。为排除目标曾发布后移出，按设备目录核对历史清单，未测大型仓库耗时。
- 双方分叉。B 仅新增另一会话得到 B3，目标历史与 B2 一致。两次恢复 B3 均保留 A 主线 ID 和原生线程集合，列表保持三个快照，断源后 B2、B3 分别读到 SIDE_B2，B1 不含该轮。内容复用沿用按内容寻址的接收存储，未计量磁盘空间。CLI 只保留 restore 操作确认及 offlineRead 授予或撤销，确认文案无分叉选择。恢复操作仍须明确确认，避免在预览撤权时写入。
- 定向测试前两次各 1 失败，先误用 thread/list 断言空目标可见，再误判已有许可时没有撤销选项。改为按 ID 读回和核对确认主题后 1 通过、88 过滤。pnpm check:rust、build:rust、test:rust 和「Local 双端分叉」定向 test:extended 均退出 0，默认 268 通过、0 失败、103 忽略、5 组零测试，9 项专项全部通过。

<a id="evidence-syn-04-03"></a>

## SYN-04-03 侧支复用

见[Restore 侧支增长、复用和断源读回](#local-双端分叉-2026-12-28)。

<a id="evidence-syn-04-04"></a>

## SYN-04-04 自身分支保留侧支

[需求断言](../../10-requirements/REQ-SYNC.md#syn-04-04) · [分册状态](../READINESS-SYNC.md#syn-04-04) · [TEST-19](../READINESS-SYNC.md#test-19)

### 验证条件

2027-01-02，macOS 26.5.1 arm64，Local，Node 24.19.0、pnpm 12.15.0、Rust 1.99.1。基线 `34e6122de8efa11b8c41f417b26b1ec345df716f` 加工作区，`git diff 34e6122 -- crates` 的 SHA-256 为 `64cfb137a1bcf9ff2154de8963ab79753d3fd0e70534c8f0154b1138988d722d`。生产 533、测试 436 非空新增或修改行，合计 969 行。分别超出估算 113 和 116 行，已协调增加风险汇总、完整性与附件授权检查及计数回归。无 TS 变更。

静态自审指出 c454788 的侧支附件检查晚于读取。修复后在 crates 执行 `cargo test --locked -p macaron-runtime --lib side_asset_scope`，1 通过、0 失败、34 过滤。用两套临时设备身份、合成图片、正式归档组件和内存对象存储组装主侧清单，分别固定完整清单与移除媒体索引后重封的清单，按图片对象键统计 get 调用。

[CLI 专项](../../../crates/macaron/tests/sync/divergence.rs)使用隔离 HOME、CODEX_HOME、临时存储、随机回环端口与合成应答。LA03_CODEX 指定官方 Codex 0.180.0，原生会话只经 App Server RPC。两套设备身份用正式配置、绑定和 Backup 从 A0 建立 A1 与 B1 分叉，外部 Local 副本经 Restore 确认保留 B1。仅 B1 经 thread/name/set 设置合成密码赋值标题。正式 Init 后执行单项目 Sync，先取消，再提交已失效的原确认，重新核对后授权 original。再单独授予本机新发布版本阅读权，B 续写到 B2，重复 Restore 和 Sync。

在 crates 执行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron --test projects -- --ignored divergence::publish_sides divergence::exchange_preserves_local_main ownership_choice_`，退出 0，6 通过、0 失败、0 忽略、211 过滤。合入 #167 及 AUT-02-02 后，普通 Sync 保留侧支核验，跨项目归属确认不携带侧支。两项分叉用例和四项归属选择回归均通过，后者覆盖双方归属与确认失效。扩展 B2 样本时首轮未给新主版本阅读许可，Restore 预览暂停。补齐正式授权后复跑通过。按首轮静态自审（`7af28d4..5ffda7b`）的 P3 意见，第三端恢复、主版本撤权和接收故障注入只在原回归中执行，专项聚焦正式发布与独立读回。

根目录 `pnpm check:repo`、`pnpm run check:rust`、`pnpm run build:rust`、`RUST_TEST_THREADS=1 pnpm run test:rust` 均退出 0。默认 Rust 357 通过、0 失败、231 忽略。macaron 与 macaron-web-server 单元目标、六个库文档目标共 8 组零测试。提交前 101 会话搜索专项 1 通过。文档初检发现缺证据锚点与重复场景编号，补齐章节并统一引用后通过。

第 1 轮独审指出 `723c25a` 的风险摘要未包含侧支。按 [SEC-01-01](../../10-requirements/REQ-SECURITY.md#sec-01-01) 和 [SEC-03-01](../../10-requirements/REQ-SECURITY.md#sec-03-01) 复核。初次将合成值置于消息正文时，Restore 为保护模型上下文拒绝恢复，退出 1。保留该限制，改用侧支独有标题完成正式路径，并以[归档扫描回归](../../../crates/macaron-runtime/tests/integration/protection/risk.rs)另测正文和命令输出。

### 验证结果

| 场景与断言 | 主测或补证层、环境 | 预期 | 实测与独立读回 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| 侧支独有风险 | Local CLI | 摘要分支归属明确，取消后不发布 | 主支零命中，B1、项目和批次均为 Password 1，B1 未检查项为空，确认输出无合成原值。取消和旧确认重放均退出 1，仓库文件与字节不变。重新授权后断源读取 B1 标题与合成值一致，主支元数据与正文均不含该值 | 符合 | publish_sides |
| 归档扫描范围 | Runtime 回归 | 覆盖问答、工具和元数据，报告图片未检查 | 合成项目标题、问答和命令输出共 Password 4，图片 NonText 1 | 符合 | archived_risk_counts_portable_fields_and_tool_output_once |
| 撤权和损坏 | Local CLI | 旧确认不得发布 | 改坏登记中的清单长度、撤销 B1 阅读许可后分别提交原确认，均退出 1，仓库文件集合和字节不变 | 符合 | publish_sides |
| 正式发布、续写与重试 | Local CLI | 保留 A1，分开保存 B1、B2 | 两次发布分别核验 1、2 版。再次 Sync 退出 0，核验 2 版，仓库逐文件不变 | 符合 | publish_sides |
| 断源 | 独立 Snapshot Reader | 仅凭自身版本及授权分别读回 | 删除外部副本、本机 received 和 B 设备引用，重新打开 Local。A 末版与回执一致，清单 1 主、2 侧。B 线程不能按主成员打开，拒绝侧支授权时不可读。A1 不含 B1，B1 不含 A1 或 B2，B2 包含 B1、B2 且无 A1 | 符合 | publish_sides |
| 附件授权 | [Runtime 计数回归](../../../crates/macaron-runtime/src/backup/media_tests.rs) | 无权不得探测附件，缺索引不得绕过 | 仅授权线程时，整版 Verify 与 read_side 在两种清单下均拒绝且各自附件读取 0 次。另授侧支图片权限后，完整清单两入口均读取并成功，读回图片对象键与样本一致。去除索引后有权读取但两入口均拒绝不完整版本 | 符合 | side_asset_scope |
| 发布版本校验 | Published::verify、CLI | 关联侧支未能核验时不得报告完整 | 7c659da 移除 B1 回执后仍报告成功，专项断言失败。修复后双线程授权下整版和指定主线程均在完好时通过，移除回执后均返回 success=false、complete=false，sideDependency 仅标主线程。仅主线程授权时报告不完整和 unknown，不泄露 B 线程号。核验前后仓库字节不变。CLI 项目离线阅读授权不含原文，损坏前后 verify --snapshot 均拒绝，退出 1 | 符合 | publish_sides |
| 缺失依赖 | 独立 Snapshot Reader | 受损分支拒读，其他分支可读 | 按清单摘要移除 B1 回执，B1 拒读，主支与 B2 仍可读 | 符合 | publish_sides |
| 正式发布后原生续写 | CLI、RPC | 发布和断源后原线程仍可独立续写 | A 正式发布 B1、B2 并重试，移除外部副本、接收归档和 B 引用，重开 A 发布清单后重启双方 App Server。各自用原 ID 执行 thread/resume 并新增一轮，再以新 App Server 执行 thread/read。返回 ID 均与原 ID 相同。A 保留 A1，末轮含 A_RESTART，无 B1、B2 或 B_RESTART。B 保留 B1，末轮含 B_RESTART，无 A1 或 A_RESTART | 符合 | publish_sides |
| Restore 主支回归 | CLI、RPC | 保留原恢复路径的独立续写验证 | 仅 Restore 的对照组也通过原线程 ID、末轮与对方分叉排除断言 | 符合 | exchange_preserves_local_main |

### 限制与未覆盖范围

开发验证限 macOS 单机双身份、已收纳侧支、单一选中来源、文本样本。断源保留共享存储中的内容寻址对象，读取端显式提供独立授权。附件另有 Runtime 计数验证，未验证含附件侧支的端到端 Sync、跨机挂载、Linux 及完整三端多源交叉样本。Linux 预期相同。未执行正式验收。

<a id="evidence-syn-04-05"></a>

## SYN-04-05 保住本机主线

见[排除、撤权与侧支读回](SEL-03-VERIFICATION.md#sel-03-08-b1)。

<a id="evidence-syn-04-06"></a>

## SYN-04-06 侧支保存失败

见[保存失败后原登记保留，限 Restore](#local-双端分叉-2026-12-28)。
