# SYN-01 首次同步开发证据

[需求](../../10-requirements/REQUIREMENTS.md#req-syn-01) · [验收分册](../READINESS-SYNC.md#old-syn-01-01) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

| 场景编号 | 适用条件 | 验收状态 | 判定依据 | 缺口 |
|---|---|---|---|---|
| [SYN-01-05](../READINESS-SYNC.md#syn-01-05) | macOS Local 明文 | 受阻 | [TEST-17 首次汇合](#union-local)开发验证，双方各四条，含[原图回流](#union-images) | 双机与跨平台验收待执行 |
| <a id="sample-syn-01-01"></a>SYN-01-01 | macOS Local 明文 | 受阻 | [正式同步来源范围](#result-sources)。[PR 返修](#pr92-scope)。[整合复验](#qry-integration)。[同版原文与独立接收对照](#same-version)。[首轮](#join-probe)验证加入前置条件，[第二轮](#first-local)覆盖五种组合及[接收重试](#receive-retry) | 仅开发层，待正式验收 |
| [SYN-01-02](../../10-requirements/REQ-SYNC.md#syn-01-02) | macOS Local | 受阻 | [授权图片与断源重开](#receive-images) | 双机与真实模型待验 |
| <a id="sample-syn-01-03"></a>SYN-01-03 | macOS Local 明文 | 受阻 | [同版原文与独立接收对照](#same-version)。[删除后引入](#first-local)，两端核对 | 待跨平台正式验收 |
| <a id="sample-rel-02-01"></a><a id="sample-sec-02-04"></a><a id="sample-sec-03-01"></a>REL-02-01、SEC-02-04、SEC-03-01 | macOS Local | 受阻 | [同版原文与独立接收对照](#same-version)。[回执与敏感信息](#first-local)、[未决停写](#receive-retry) | 仅本次同步路径，关联需求整体未验收 |

<a id="join-probe"></a>
## 2. 2026-12-29 首次发布路径对照

在 f4141f2ea2501ac15821fb49730060a971bc574e 上加入设备引用及目录归属复用和[诊断用例](../../../crates/macaron-cli/tests/sync/initial.rs)。对照构建的 crates 差异 SHA-256 为 c28ea3598fd5b67a4e382138c46165fd2296abdc69ff91dacf8ac9d7a872c92d，debug/macaron 为 b33f50803a1222cb2e0dd3fafb97eadb32b21048817bc351ed022105ef19e931。macOS 26.5.1 arm64，官方 Codex 0.180.0 stdio RPC。每次在 crates 使用临时 CODEX_HOME，LA03_CODEX 指向官方原生程序。夹具单独建临时宿主、项目、Local 库和合成会话，用后清理。

- 先运行 `cargo test --locked -p macaron-cli --test projects sel03::single_device -- --ignored`，1 通过，0 失败，87 过滤。单设备空库、首次发布计划、Backup 后无变化和续写预演符合原断言。
- 加入对照后运行 `cargo test --locked -p macaron-cli --test projects sel03::syn01_join_publication_probe -- --ignored --nocapture`，1 通过，0 失败，88 过滤。两组 A、B 各有一条独立历史。A 用原文策略分别按单项目和全范围批次首次发布。B 加入、绑定并授权 A，独立预演两组均读到 A 的一条会话。B 对自身项目请求原文 Backup 确认，两组退出 1，前者有确认项，后者无确认项。逐文件比较请求前后仓库均未变。只核对确认资格，未执行 B 发布。
- 对照符合[原有加入边界](RST-04-VERIFICATION.md#18-2026-12-28-已发布设备批次复验)。批次首次封存目录根，现有 joined::select 要求首版单项目目录封口。该结果不能推导正式同步通过。未测加密、接收、删除争议、回执恢复或业务 RPC。

<a id="first-local"></a>
## 3. 2026-12-29 Local 首次同步开发验证

### 版本和条件

基线 f4141f2ea2501ac15821fb49730060a971bc574e，候选 Rust 差异摘要见本轮检查记录。macOS 26.5.1 arm64，pnpm 12.15.0，Cargo 1.99.1，官方 Codex 0.180.0 stdio。仅开发层。每个测试用临时 HOME、CODEX_HOME、合成项目、回环模型、独立 Macaron 配置和测试库。明文走真实 CLI，加密用现有 CLI dispatch 驱动，凭证输入与系统存储由测试夹具代替。业务 RPC 用独立环回连接。官方命令 `codex app-server generate-ts` 在隔离临时目录确认 thread/delete 参数。用例结束清理临时样本。未访问原生内部文件。

在 crates 设置隔离 CODEX_HOME 和指向原生可执行文件的 LA03_CODEX。运行 `cargo test --locked -p macaron-cli --test projects -- --ignored sel03:: syn01_risk joined_first_original project_plan --test-threads=4`。入口见[合成样本](../../../crates/macaron-cli/tests/sync/initial.rs)、[加密驱动](../../../crates/macaron-cli/tests/backup/representations.rs)、[既有加入和项目恢复](../../../crates/macaron-cli/tests/restore/restart.rs)。两平台使用相同断言，本轮只执行 macOS。

### 对照、写入和独立读回

| 场景 | 样本和预期 | 实测及限制 |
|---|---|---|
| [SYN-01-01](../READINESS-SYNC.md#old-syn-01-01) / TEST-15 | syn01_roundtrip 双空、仅本机、仅来源、已有自身分支 | 未先 Backup。双空退出 0，逐文件核对无发布。首次确认原文后读到本机版本。空 B 确认接收后仍退出 1，原库不变，再确认原文才发布自身分支。按逻辑 ID 核对不同原生目标。重复同步不推进，固定本机项目二次预演 unchanged=1、changed=0 |
| SYN-01-01 | syn01_missing_and_restore 双方有数据，syn01_lost_receipt 仅自身续写，syn01_rpc 独立权限 | B 本机 d 与 A 的 a、b、c 合计四项。A 单设备续写后新快照与旧版不同，二次预演 changed=0。Sync 专用连接确认后返回共同版本，SyncPreview 连接不能调用 Sync |
| [SYN-01-03](../READINESS-SYNC.md#old-syn-01-03) / TEST-21 | A 原文备份三项后经 thread/delete 删除 a。B 通过首次 Sync 引入三项并随 d 发布。A 对照项目 Restore 与首次 Sync | A 的 Restore 计划将 a 标为 localMissing。Sync 只准备 d，复跑仍暂停 a，不推进基线。再执行 Restore 保留 a 缺项。重开 A 读 b、c 各一轮及 d 的零轮准备目标，普通和归档列表均无原 a。B 按 ID 重读三个准备目标和 d 的原生轮次。仓库逐文件不变。零轮只证明准备目标，不代表原生历史重建 |
| [REL-02-01](../READINESS-RELIABILITY.md#old-rel-02-01) / TEST-34 | syn01_lost_receipt 移除测试发布日志末条完成回执，重放原确认 | 复用原批次核实，快照 ID 不变，changed=false、baselineAdvanced=false，日志逐字节恢复、仓库不变 |
| [SEC-02-04](../READINESS-SECURITY.md#old-sec-02-04) / TEST-07 | syn01_masked_and_revoked 遮盖版、两来源及撤权 | 备份读回 queryOnly，B 首次同步拒绝，双列表为空，仓库和本机记录不变。多个来源暂停，指定来源后撤权，旧确认不写。其他查询和独立包证据见 [SEC-02](SEC-02-VERIFICATION.md) |
| [SEC-03-01](../READINESS-SECURITY.md#old-sec-03-01) / TEST-02、TEST-07 | syn01_risk 明文和加密命中合成风险 | 两组均取消，重放旧确认仍未发布。新确认选择 original 才返回原文核验与共同版本。CLI 问题不含合成敏感值 |
| SYN-01-01、REL-02-01 | syn01_join_publication_probe 新旧首版封口对照 | 单项目和完整批次均可经已有单项目原文路径取得确认。暂存记录损坏、丢失、完成标记损坏、目录损坏、未知对象均拒绝，仓库和 B 状态不变。修复样本后确认发布，重放同一确认不再写库，A 的文件原样保留 |

### 复用边界

- 同次预演由目录验证返回归属和不完整标志，旧版无 batches 仍取归属。读取错误不能当作 Missing。正式发布保留全版本及 marker 核验。只读观察摘要只用于比较。确认绑定策略、来源版本、宿主、项目及调用渠道。接收、发布、逐项共同版本写入各有独立核验。
- 首次同步从已授权默认库按版本核对原文、登记、交接和唯一附件，复用回执检查、原生读回和 OriginTurn。投影只在本轮内存中使用。原 Backup 的 extend 需要单独阅读许可并会访问登记的副本，首次同步不调用这一路径。未续写目标才能映射。外部副本、续写分叉和删除裁决不自动处理。
- 首版封口按目录历史区分。已提交批次的目录、项目版本前缀、暂存项目清单、意图槽及完成标记均核验。批次 UUID 规范化了版本和变体位，按原有命名核对唯一暂存对象。新设备没有旧设备的私有比较密钥，不能独立重算外来暂存 MAC，不能凭它授权或继承意图。重试残留、未知对象或无法核实的首版均停写。没有开放批次入口首次加入。
- 范围限一个普通项目和一个有效来源，跨设备自动提议只覆盖唯一来源项目与单根映射。未覆盖复杂映射、跨平台、远端后端、真实系统凭证及正式验收。SYN-01-02 交 M8。

### 失败与修正

初版风险测试从 data 读取 encrypted 得到 null，改查 results 逐项字段。日志辅助函数最初因私有作用域编译失败，改为同父模块共享。初版四项专项 3 通过、1 失败，随后六项、七项分别全通过。早期以移出项目模拟缺失，后改为实际删除并独立复跑 1 项通过。扩大到 28 项时与另一次 debug 构建重叠，24 通过、4 失败、67 过滤。service_boundaries、pack_registry、revoke_with_broken_ref、single_device 均在启动 CLI 时返回 Malformed Mach-o file，未达到产品断言。后续与构建错开重跑。

### 候选检查记录

- 基线至暂存候选的 `git diff --cached -- crates | shasum -a 256` 为 70a0c318c9b4f4a5df14eaa4f20c4103122f3d28b4bfb387b32912c1fce011dd。28 项专项重跑全部通过、0 失败、67 过滤，专项 debug/macaron SHA-256 为 780d7f6df84a4553c655b7f59fd3a514539c365273a10c915b89ffb3deeb41e1。syn01_roundtrip 通过 Local 适配器重开双方设备引用和本机基线，核对目录对象摘要、首版 generation、逻辑 ID、各自不同的快照引用、B 的来源和目标配对、A 无对端。复跑后两端引用与基线不变。
- 根目录隔离 CODEX_HOME 下运行 `pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust` 均退出 0。修正核验字段及加强独立读回前后各一轮，默认 Rust 均为 265 通过、0 失败、109 忽略。零测试目标为 app-server 库、CLI main 和三个 crate 的 Doc-tests。定向补跑按上表，未运行全量 extended、跨平台及正式验收。文档与链接用 `pnpm check:repo` 检查。
- Rust 新增生产 948、测试 434，共 1382 行，删除生产 102、测试 1，净增 1279。相对 710 + 640 估算，新增生产多 238、测试少 206，合计多 32。偏差主要来自已核准的批次首版封口兼容、逻辑身份与零轮目标核实、复用前的来源限制。未改仓库格式。主分支保护读回要求 check，审批人数 0。本轮仅本地检查，未建 PR。

<a id="receive-retry"></a>
## 4. 2026-12-29 接收前核实与部分重试

首次静态自审覆盖 f4141f2ea2501ac15821fb49730060a971bc574e 到 7f525fa8b97105d94837398677187798a0afc148 的全部 24 个文件。发现两个 P1，结束审查后回到开发验证。沿用[第 3 节的环境和命令](#first-local)，测试入口为 [initial.rs](../../../crates/macaron-cli/tests/sync/initial.rs)。本轮 `git diff origin/main -- crates | shasum -a 256` 为 a4da5f60314f265e809c8dffb7c6f0c733eb9d5adbe89e0aaf984be3e5911ec8。

| 场景、问题 | 修正与预期 | 实测和独立对照 |
|---|---|---|
| REL-02-01 / TEST-34，已有分支时接收可能绕过未决批次 | 保留本机目录，接收前在锁内验证已有版本、完成标记并复用 Journal::reconcile。无引用但日志残留或结果未知时停写 | syn01_unknown_before_receive 先建立自身版本，再授权另一有数据设备并取得恢复问题。用产品 Journal::run 注入未决发布。重新请求和带旧确认均退出 1，verifyCurrentBatch、无问题。分别重读普通与归档列表、含登记和基线的整个 Macaron 目录及仓库全文件，均不变 |
| SYN-01-01 / TEST-15，部分接收后重试 | 用本次映射核实同库同版已交接项，交由项目恢复原有 verifyExisting 流程复核。独立项仍检查附件和登记 | syn01_partial_retry 对两条合成会话临时提高容量预留，短项成功、长项失败。身份库和仓库逐文件未变。还原预算重试，短项目标 ID 相同且 reused=true，长项成功。逐项核对唯一创建记录、交接摘要、原生附件及 owner。原文发布前两库仍不变，发布后两条均有共同版本 |

首次定向补测 1 项失败、95 过滤。断言误用单项回执的 operationId，项目结果没有该字段。改为从 Macaron 自有创建记录按目标 ID 唯一匹配，沿用交接验证。修正后完整定向组 30 通过、0 失败、67 过滤，包含 9 项 SYN-01 新用例。两项 P1 的回归均通过。未扩大验收结论。

相对派发基线，Rust 新增生产 982 行、测试 571 行，共 1553 行。删除生产 102 行、测试 1 行，净增 1450 行。相对 1350 行估算，新增多 203 行，含首版封口、最小身份映射及两项自审返修和故障取证。

返修后 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0。常规 Rust 测试 265 通过、0 失败、111 忽略。5 个零测试目标为 macaron_app_server 库、CLI main 和三个 crate 的文档测试。专项结果单列，未执行完整扩展套件。

<a id="same-version"></a>
## 5. 2026-12-29 独审首轮返修及独立接收对照

本轮成功路径缺少发布后双方完整读回，后续见[补证](#both-readbacks)。

独审在 200ac68e559df86bb6f7cf275f81480b52a64500 静态指出同版原文后发布遮盖表示时，Sync 固定按目录末项选取和核实的 P1。未在旧构建动态复现。沿用[第 3 节](#first-local)的 macOS Local、隔离 CODEX_HOME、合成会话、官方 App Server 和专项命令。相对 f4141f2ea2501ac15821fb49730060a971bc574e 的 `git diff origin/main -- crates | shasum -a 256` 为 d468cfa0912d7c6e7eb375fbcfb3edf86b3064f7fd63094639ecc8355dc7d238。

从项目 Restore 提取默认表示选择，保留指定快照语义。先验当前目录前缀和完成标记，仅相邻、完整、项目与成员业务摘要匹配的原文可替代遮盖表示。Sync 确认同时绑定来源目录末版和选定版本，写前再核。发布后读回、共同版本和预演按选定原文核对。未改存储格式。

| 场景及入口 | 预期和实测 |
|---|---|
| SYN-01-01、SEC-02-04、SEC-03-01，syn01_pairs | 对无风险历史分别发布原文再遮盖、遮盖再原文。本机 Sync 未改仓库。另一设备从授权来源引入，确认原文后发布。独立打开设备引用和清单并验封，来源引用代次 2、接收端 1。两份清单策略不同、业务摘要一致，原文含完整记录。双方基线代次 1，来源基线指向实际原文，接收端记录自身版本、来源原文和目标 ID。当轮 A 在 B 发布前重复执行，B 在发布后重复执行，均未推进。B 二次预演 unchanged=1、changed=0，仓库未变 |
| REL-02-01，syn01_pairs、syn01_lost_receipt | 原文后遮盖组截去末次发布日志最后 129 字节。Sync 后日志逐字节恢复，引用仍为第二代，仅建立原文基线。保留首次同步自身丢回执的原确认重放对照，verified 且不重复发布或推进 |
| SEC-02-04、SEC-03-01，syn01_masked_and_revoked、syn01_risk | 仅风险遮盖版、较旧原文后新增风险轮次再遮盖两组均 queryOnly。同版风险原文后遮盖组选择原文快照，Restore 风险决定 risk 暂停。三组原生列表空，仓库和本机状态未变。明文和加密发布确认及取消保护仍通过 |
| SYN-01-03，syn01_missing_and_restore | 分别新建两套等价初态。A 发布 a/b/c 后删除 a，B 有 d 并引入 a/b/c 后发布。第一套仅 Restore 实际接收，第二套仅 Sync 实际接收。两套均仅 d prepared，独立核对仅一份创建记录。A 列表无 a，thread/read 读回 b/c 各一轮和 d 的零轮目标。B 四项逐条读回，d 一轮、其余为零轮目标。接收后 Sync 仍暂停 a，仓库全文件及双方 identity 逐文件一致 |

首次定向 1 通过、2 失败、95 过滤。风险原文触发 risk，不能用作无风险接收样本，单项诊断两次各 1 失败、97 过滤。保留风险暂停断言并另用无风险样本核实双表示。零轮交接目标不能按普通列表总数断言，改用创建记录和原生 ID 逐条读回。两项复跑通过、96 过滤。补齐清单和日志读回后完整专项 31 通过、0 失败、67 过滤。

相对派发基线 Rust 新增生产 1051 行、测试 676 行，共 1727 行，超过估算 377 行。删除 149 行，净增 1578 行。本轮含原有 Restore 核验迁移、两种顺序、风险及独立初态补证。仅开发层，未运行完整扩展套件，SYN-01-02 仍交 M8。

pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0。常规 Rust 测试 265 通过、0 失败、112 忽略，5 个零测试目标同第 4 节。

<a id="qry-integration"></a>
## 6. 2026-12-29 整合 #91 后复验

5089397 静态复审指出成功路径读回缺口，后续见[补证](#both-readbacks)。

在 078ea28dc0bec1f45a7f0217deb6140ae6164dbf 整合 03d22424b25f079721818876dee939b483d28547。相对该 main 的 `git diff origin/main -- crates | shasum -a 256` 为 beeeb75d6e7ba20050dbeef358ec991518cfd47ca8f790ecc4018c080de6c814。Rust 新增生产 1056 行、测试 676 行，合计 1732 行，超过估算 382 行。删除 154 行，净增 1578 行。

目录核验按成员登记归属并拒绝重复，保留预演未完整标记和无 batches 旧目录处理。成员按引用遍历，继续把已核实快照交给 #91 的读取回调。离线查询、同步与发布统一调用 backup 中的设备引用名函数。保留[查询侧既有证据](QRY-03-VERIFICATION.md)及第 5 节全部断言。

沿用第 3 节隔离环境和合成样本。在 crates/ 运行 `cargo test --locked -p macaron-cli --test projects -- --ignored qry03:: sel03:: syn01_risk joined_first_original project_plan --test-threads=4`。在原 31 项上增加 qry03 的两设备、断源隔离、归档授权、长页及超长授权请求 5 项。

- 首次 34 通过、2 失败、67 过滤。service_boundaries 取消撤权未读到 cancelled，syn01_rpc 原文确认后未读到共同版本 threadId，两者断言实际均为 Null。未据此判断是否写入。
- 同入口改用 `--ignored service_boundaries syn01_rpc data_rpc::independent --test-threads=1`，3 通过、0 失败、100 过滤，含固定版本检索 CLI 与 RPC 对照。
- 同一构建完整组合改为单线程 36 通过、0 失败、67 过滤。随后原 4 线程命令 36 通过、0 失败、67 过滤。两次均维持第 5 节的引用、基线、双方历史和重复执行断言。未修改测试或放宽断言。首次失败原因未定位，保留为间歇性风险。重复运行不累计计数。

仅 macOS Local 开发验证，未执行全量扩展测试、正式验收或 SYN-01-02。

根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0。常规 Rust 269 通过、0 失败、117 忽略。5 个零测试目标同第 4 节。

<a id="both-readbacks"></a>
## 7. 2026-12-29 SYN-01-01 双方独立读回

本节 A 未反向授权时暂停为旧版本观察，已按[第 8 节](#pr92-scope)修正。

结束 5089397 静态复审后仅改测试与文档。环境与命令同第 6 节。相对 03d22424b25f079721818876dee939b483d28547 的 `git diff origin/main -- crates | shasum -a 256` 为 d0d2c231e6e7fa1452d94f593c940671f9863f55d69a74413330745e0bc34b6a。新增生产 1056 行、测试 711 行，共 1767 行，超估算 417 行，删除 154 行，净增 1613 行。

syn01_roundtrip、syn01_pairs、syn01_partial_retry 首次定向 1 通过、2 失败、100 过滤。误期望 B 发布后 A 已授权 B，实际未反向授权。保留原始授权方向，明确要求 A 暂停。随后第 6 节四线程组合 36 通过、0 失败、67 过滤。pnpm check:rust 通过。生产代码与 5089397 一致，常规构建和测试沿用第 6 节，本轮只复跑受影响专项。

单原文、先原文后遮盖、先遮盖后原文三组在 B 发布后，重复操作前后各经官方 thread/read 核对 A、B 原生 ID 和项目。A 的一轮含合成输入，B 为不同 ID 的零轮交接目标。按目标 ID 核对唯一创建记录并复用 verify_handoff 复核关联。两端分别预演 unchanged=1、changed=0。A 重复 Sync 退出 1，authorizationRequired 且未发布。B 退出 0。双方 baselineAdvanced=false，独立重读设备引用和双方基线记录一致，仓库逐文件未变。第 6 节首次并行失败原因仍未定位。

<a id="pr92-scope"></a>
## 8. 2026-12-29 PR #92 首轮审阅返修

SYN-01-01，基于 aa9180af8694b4513d8098f36ef1df679b1d2a53。相对 03d22424b25f079721818876dee939b483d28547 的 `git diff origin/main -- crates | shasum -a 256` 为 ce17863fbe3d16c3393ba77fe9a94e8123269c16bcdd22ed81068448129b34ef。沿用第 6 节环境与隔离命令。新增生产 1061 行、测试 801 行，合计 1862 行，超估算 512 行。删除 154 行，净增 1708 行。新增断言覆盖两项审阅意见及旧确认重放。

- [未授权来源](https://github.com/thundax-lyp/macaron/pull/92#discussion_r5081520980)。第 7 节记录的阻断不符合默认跳过未授权来源的要求。syn01_independent 显式指定未授权设备仍退出 1 且仓库不变，默认只发布本机项。排除该设备后本机新增一轮，确认后快照变化，只有本机一条原生会话。两次均列出待授权设备，原有仓库文件逐一未变。syn01_roundtrip 和 syn01_pairs 在 B 发布后，A 未反向授权，独立重复 Sync 现退出 0，列出 B 待授权，双方未推进基线。其余双方预演、原生历史、关联、引用和基线断言同第 7 节。
- [准备目标改名](https://github.com/thundax-lyp/macaron/pull/92#discussion_r5081520990)。在零轮投影前检查原生名称和标题。syn01_rename 分别在接收后发布前及建立基线后经 thread/name/set 修改目标名称。两组均以新请求和旧确认执行，退出 1、dependencyReview、未推进基线。原生 thread/read 读回本机名称和零轮，仓库与 identity 全文件不变。已发布组二次预演退出 1，明确 observationFailed，不再报告一致。
- 初次定向 syn01_independent、syn01_rename、syn01_roundtrip 共 3 通过、102 过滤。追加已发布组后运行第 6 节四线程组合，38 通过、0 失败、67 过滤。第 6 节首次并行失败原因仍未定位。仅 macOS Local 开发层，未执行全量扩展测试和正式验收。

根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0。常规 Rust 269 通过、0 失败、119 忽略，5 个零测试目标同第 4 节。

<a id="result-sources"></a>
## 9. 2026-12-29 第三轮独审返修，正式同步来源范围

SYN-01-01，基于 a038d8bf7ae88f0030c510a78a7b5e7362395141。相对 03d22424b25f079721818876dee939b483d28547 的 `git diff origin/main -- crates | shasum -a 256` 为 647ce3c9d2f8590b93c20f84e902cec9524460ed9812394c6394cfb8c7fef095。复用预演的选择、排除、待授权和原因字段。授权计算、显式来源拒绝、确认绑定及存储格式不变。范围核实前的选项目提示及无效请求不声明来源集合。

沿用第 6 节 macOS Local 隔离环境和四线程专项命令。先用 syn01_independent、syn01_rename、syn01_roundtrip 过滤，3 通过、0 失败、102 过滤。完整组合 38 通过、0 失败、67 过滤。以下断言均通过。

- syn01_independent 核对未授权、未授权且排除、已授权且排除三种状态。实际选择均为空。授权后仍排除，待授权清空，sourceReason 为 allExcluded。重复请求前后仓库和本机 identity 逐文件一致，只有本机原生会话。
- syn01_roundtrip 双空时三列表为空，原因为 noOtherDevices，仓库未变。B 同时有 A 参与、C 已授权且排除、D 待授权。恢复问题、接收、原文确认问题和发布分别返回 A、C、D 对应集合。双端重复执行与各自预演逐字段对照，包含 sourceReason。保留双方原生历史、唯一目标、交接证明、设备引用、基线记录和仓库全文件读回。syn01_pairs 两种表示顺序同样核实范围。
- syn01_rename 接收后及已发布后改名，两组新请求与旧确认均按预期暂停，返回选定来源及空排除、空待授权集合。目标保留新名称和零轮，仓库及 identity 不变。

Rust 新增生产 1101 行、测试 865 行，共 1966 行，超过估算 616 行。删除 173 行，净增 1793 行。含抽取预演范围字段及组合断言。第 6 节间歇性失败原因仍未定位，未运行全量扩展测试、跨平台及正式验收。

根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0。常规 Rust 269 通过、0 失败、119 忽略，5 个零测试目标同第 4 节。

<a id="receive-images"></a>
## 10. 2026-12-30 SYN-01-02 空白设备首次接收授权图片

### 版本与验证条件

基线 `d2e0a107539c023d99d674d8a7a0d9f15e5ab22f`，`git diff -- crates` SHA-256 为 `d6a5aa3b943440f219e03e16cfa9540ee9535fdbe19861a51ec39b68bd30b5b4`，Debug macaron 为 `c9955f5deb11adccbd790538a6713288f9bc93e511f7648dbfe7f3d0186594cb`。生产新增 92 行、删除 4 行，测试新增 250 行。macOS 26.5.1 arm64，pnpm 12.15.0，官方 Codex 0.180.0 原生程序，stdio App Server。临时 CODEX_HOME，A、B 各有隔离身份、项目、宿主及配置，共享测试 Local。回环 Responses 只提供合成对话和观测请求，未调用真实模型。

### 执行与复跑

在 crates 设置 LA03_CODEX 为上述原生程序绝对路径。运行 `cargo test --locked -p macaron-cli --test projects initial_images -- --ignored`，1 通过、0 失败、107 过滤。每次运行[用例](../../../crates/macaron-cli/tests/sync/initial.rs)重建临时样本，结束由 Temp 清理。A 首轮纯文本，第二轮带 1 张已授权本地 PNG，原文发布后移除原文件。空白 B 加入并授权 A，分别确认恢复与本机原文发布。

### 逐项实测与独立读回

| 场景 | 预期 | 实测 |
|---|---|---|
| [TEST-15](../READINESS-SYNC.md#test-15) 损坏和撤权 | 拒绝旧确认，不引入目标 | 破坏图片对象、修复后撤销设备授权，两次 sync 均退出 1，列表无新增，恢复对象后仓库与原始快照一致 |
| [TEST-15](../READINESS-SYNC.md#test-15) 准备与恢复 | 先核实目标及资源，再推进共同记录 | 重新授权并确认后，重启 thread/read 核对项目和原生零轮，attachment/list 及反向归属核对同一交接。此时无基线。确认发布前再次损坏图片，退出 1，仍无基线，修复后成功 |
| [TEST-15](../READINESS-SYNC.md#test-15) 发布版本 | 双端原文与 A 实际轮次一致 | 独立打开两端设备引用，版本均为 1，重算目录对象摘要。CLI backup --thread --snapshot --output 分别授权导出 A、B 指定版本，独立 inspect/query 对照 A 重启后 thread/read 的轮次、消息 ID 和文本。各 4 条记录，唯一资源在零起算记录 2、槽 0，非缺失，摘要与完整 data URL 匹配预置 PNG |
| [TEST-15](../READINESS-SYNC.md#test-15) 共同记录与重试 | 关联双方版本及真实目标，不重复建目标 | 独立读取 B identity 中唯一基线，核对逻辑线程、B 版本及 A 版本与目标 ID。无变化重试后 B 引用版本仍为 1，基线对象不变、版本 1，创建记录仅 1 份，按 ID 读回同一零轮目标 |
| [TEST-16](../READINESS-SYNC.md#test-16) 接收端宿主 | 脱离归档仍能从目标读取两轮继承内容 | 移走共享仓库，重启 B 官方服务，thread/resume 核对 ID、工作目录与原生零轮。用不含原文的合成输入触发 turn/start，独立捕获宿主发出的请求。两轮用户和助手文本逐项匹配 A，第二轮原图字节相同且仅出现一次，末尾为新输入 |

普通离线查询不开放原文版本，精确导出仅证明发布内容。断源请求独立证明目标继承上下文。未证明原生界面显示旧轮次、真实模型理解、两台 PC 共享挂载往返、其他平台或正式验收。

### 失败与复验

初次及重试使用 Node 启动器各 1 失败，隔离 PATH 下 RPC 返回 TimedOut，切至官方原生程序。首次原文 thread turns 读取 1 失败，查明 project_readable 排除原文，改为授权导出后 1 通过。三线程并行 4 项中 1 通过、3 项 setup 返回“需要确认。”，未判定根因。另一次 1 失败因零轮目标未列出，改核创建记录、附件正反向归属、按 ID 重开及列表无其他目标。

最终串行复验使用临时目录中同摘要的 macaron（ENT_BIN）与 projects 测试程序（SHA-256 `8884dcafa0c59ae1e01af696931ab85b0f5126bbe8cae4aa675f6eda551c0234`），运行 `projects --ignored --test-threads=1 initial::initial_images initial::initial_masked_and_revoked initial::initial_partial_retry initial::initial_roundtrip`，4 通过、0 失败、104 过滤。含遮盖与撤权、部分恢复重试、纯文本往返对照。

### 固定构建并发对照（2026-12-30 CST）

沿用上列最终源码、projects 及 CLI 摘要，LA03_CODEX 固定为原生 0.180.0（SHA-256 `80203a1d83c9e8ec14ae4089f33adc3cd0d9df1007498cb129f14b2fe811316c`）。两窗口各按上列四项命令先 --test-threads=3 再 1，每组新建临时 CODEX_HOME，进程重新启动，单例另有隔离目录。未改变超时。每组启动前与返回后记录 top，uptime 取启动前一分钟负载。下列时间包括抽样等待，耗时列为测试程序报告。

| 时段 | 线程 | 通过/执行 | 耗时 | 负载 | CPU 空闲 % 起→止 | 压缩内存 MiB 起→止 | 其他负载 |
|---|---|---|---|---|---|---|---|
| 13:34:27–13:34:40 | 3 | 4/4 | 11.64 s | 4.55 | 71.84→62.22 | 4683→4732 | 单线窗口 |
| 13:34:40–13:35:01 | 1 | 4/4 | 19.96 s | 4.20 | 68.54→69.89 | 4732→4714 | 单线窗口 |
| 13:42:02–13:42:19 | 3 | 4/4 | 15.03 s | 6.96 | 56.65→61.19 | 5364→5298 | 13:42:03、05、07、09 采到 C 的 archive 进程 |
| 13:42:20–13:42:41 | 1 | 4/4 | 19.86 s | 6.31 | 61.13→72.58 | 5297→5211 | 未观测到 C 同跑 |

各组退出 0、失败 0、过滤 104，物理内存已用约 15 GiB。约 2 秒按进程名及父子关系抽样，首组采样表达式有误，13:34:34 起纠正，早段无数据。第二窗口采到的 B 子 CLI 与 Codex 进程已运行 0–1 秒，非完整寿命。首启和重启 RPC 均在对应组总时长内成功，未分解单次 RPC，不能据此推断其延迟分布。首组前同一产物已运行，未清缓存，三线程固定先跑，无法隔离冷暖影响。C 仅观测到部分重叠。此前三线程 setup 失败在较早测试构建，固定最终构建未复现，不能排除共享资源、调度延迟或确认状态变化。

### 仓库检查记录

pnpm check:rust、pnpm build:rust 通过。pnpm test:rust 首轮至 archive 累计 22 通过、16 失败（含 notice.contains("仅供查询")），二线程至 synthetic_local 累计 71 通过、1 失败（publication.rs:171 缺少确认 ID），单线程至 integration 累计 263 通过、1 失败（provider.rs:60 TimedOut），再次单线程至 archive 累计 37 通过、1 失败（damage::corrupt_index_and_segment）。各轮 CLI main 零测试，均未进入提交前专项。未更改测试超时或失败断言。

pnpm check:repo 初次报告旧目录 packages/macaron-app 未登记，核对仅含已忽略 dist 与 node_modules，临时移至 local-env 后检查并原样移回。曾报告 TEST-15 重复，改为引用既有场景锚点后通过。保留旧目录时仍可能触发登记检查。

13:44:30.175–13:44:50.316 CST 补跑同摘要单线程 4 项，测试程序 20.02 s，4 通过、0 失败、104 过滤。外部时间戳包围进程，含计时命令开销。启动前负载 2.55，CPU 空闲 70.50%→71.42%，已用 15 GiB，压缩 5668→5851 MiB。约 0.5 秒采到 B 的 projects 与 macaron，未采到 C 原构建目录下的 archive，不能仅以计划同时启动认定重叠。

对照后 13:46 CST 在根目录恢复默认并发运行 pnpm test:rust，退出 0，工作区 274 通过、0 失败、122 忽略，CLI main、Web Server lib 及四个 Doc-tests 零测试。提交前专项 access::search_crosses_100_once_per_page_and_rechecks_grant 另 1 通过。未复现前述失败，未确定根因。未运行全量扩展或 GitHub CI。

<a id="receive-pre-resume"></a>
## 11. 2026-12-30 SYN-01-02 自审补证

基线及环境同[第 10 轮](#receive-images)，对 `1a7f3bf9beecb83190176d0c5098acc2f9921be7` 静态自审提出两个 P2 读回缺口。仅修改[定向测试](../../../crates/macaron-cli/tests/sync/initial.rs)与记录，生产未变。相对派发基线累计生产新增 92 行、测试新增 284 行。`git diff d2e0a107539c023d99d674d8a7a0d9f15e5ab22f -- crates` SHA-256 为 `4eafd2473284ebb0c3e8fd9b534a053fe972ce9d14cb1a44c9d4b990f835632b`，projects 测试程序为 `dd264342303899f56869f79cbfa0e97b8d5d370d9c1eec38664cbf5569c6d317`。

在 crates 执行 `cargo test --locked -p macaron-cli --test projects initial_images -- --ignored --nocapture`，1 通过、0 失败、107 过滤，包含第 10 轮正反例及断源首轮请求。另核对以下两项。

- [TEST-15](../READINESS-SYNC.md#test-15) 破坏图片、撤销来源后分别重查。每次预期并实测列表无新增，Macaron 配置内无 restore 意图、创建记录、ready 或 handed 回执，identity 下无共同引用。失败时无交接键可供反查。成功后确认唯一创建记录、附件及其反向归属，避免只凭列表判断。
- [TEST-16](../READINESS-SYNC.md#test-16) 移走共享仓库后，先重启官方服务检查列表与 thread/read(includeTurns=true)，核对项目、目标 ID、cwd、零轮和交接归属，再执行 thread/resume。实测 `offline listed before=0 after=0`，前后按 ID 均可读，归属、目录和原生零轮一致。随后才发合成输入并捕获继承请求。断开的是 Local 存储，RPC 与回环请求继续可用。未证明旧轮次在原生列表可见或模型实际回复。

本轮 pnpm check:rust、pnpm build:rust、默认并发 pnpm test:rust 通过，工作区 274 通过、0 失败、122 忽略，零测试目标同第 10 轮，提交前专项另 1 通过。沿用第 10 轮旧目录隔离方式执行 pnpm check:repo。

### <a id="union-local"></a>2026-12-30 SYN-01-05 双方已有独立会话

[TEST-17](../READINESS-SYNC.md#test-17) 本轮仅覆盖[首次汇合](../../10-requirements/REQ-SYNC.md#syn-01-05)。macOS 26.5.1 arm64，Codex CLI 0.180.0，Local 明文，独立临时 CODEX_HOME、设备目录、合成项目与会话。CLI 通过官方 App Server RPC 操作。基线 `9bdbe691a907fdce2e0868de07d7e32bf638cf2f`，候选 `git diff origin/main -- crates | shasum -a 256` 为 `cc1c5abe555dcbdf788af13ec8c99897b5cf58b440f35014f2d65a1cfcf123e2`。新增生产 138 行，测试 156 行。

#### 复现与修复

在 crates/ 设置 LA03_CODEX 指向原生程序，运行 `cargo test --locked -p macaron-cli --test projects initial_union -- --ignored`。见 [initial_union](../../../crates/macaron-cli/tests/sync/initial.rs)。基线探针六次各执行 1 项、失败 1 项。前四次依次纠正原生零轮与继承历史、事件整对象比较、本机会话无目标 ID、列表漏列零轮目标的读回假设。后两次定位 A 回程无法取得发布确认，B 已发布四条，A 将自己的两条判为未覆盖，随后报 noCommonVersion。

中间实现三次各 1 项失败。匹配回流后两次停在接收后的 dependencyReview，查到映射未保存。将核实的本机成员计为 unchanged 后，在重试发现发布版本推进使原生交接依据失配。现逐轮核对继承来源、发布目录中的原版、当前发布与本机内容。对已有交接只在同版成员可核实且无新增接收或缺失时复用原依据。首次双端重试通过 1 项，加入续写拒绝后再通过 1 项。

#### 独立读回

- 预期 A 的 T1、T3 和 B 的 T2、T4 全部保留。A 先发布，B 绑定同一项目，双方依次授权对方、接收、发布。另有未授权 C 发布一条。实测双方各自的来源只有对方，C 留在待授权，四个逻辑 ID 均可解析到各自项目的四个不同原生 ID。两端分别从自己的发布版本逐 ID 导出并重新打开独立包，各 4 条，每条两轮四项，按顺序与源 RPC 的轮次 ID、项目内事件 ID、类型、用户内容和回复文本核对。
- 各端本机两条由 thread/read 核对全部轮次，接收两条另核对创建与交接回执。原生列表可能缺少零轮目标，合并列表与创建回执后逐 ID 核对。各自重试成员不变，双方完成后再按 B、A 重试，基线未推进，共享库逐文件相同。
- A 对同 ID 新增本机轮次后同步退出 1，noCommonVersion，身份目录和共享库逐文件不变，RPC 重读第三轮仍在。未覆盖严格续写合并、媒体回流、多项目、真实模型续聊或双机正式验收。

#### 回归

在 crates/ 运行 `cargo test --locked -p macaron-cli --test projects initial:: -- --ignored --test-threads=3`。首次 12 通过、2 失败，构建并行期间 initial_missing_and_restore、initial_masked_and_revoked 启动 CLI 报 Malformed Mach-o file。分开执行后 14 通过、0 失败，含 initial_images、部分重试及授权撤销，95 项被过滤。

初始基线上的候选 pnpm check:rust、pnpm build:rust 通过。pnpm test:rust 首次 71 通过、1 失败、113 忽略，publication::synthetic_local 在 publication.rs:171 缺确认 ID。后五轮在 archive 中止，依次为默认并发未设 LA03_CODEX 29 通过 9 失败、单线程 31 通过 7 失败、四线程短临时路径 23 通过 15 失败、默认并发 30 通过 8 失败、双线程 32 通过 6 失败。各轮 2 忽略，含 archive.rs:107 的提示断言失败。六轮均有 1 个零测试目标，未到提交前专项。单跑 saving::clean_backup 通过 1 项。克隆内 git archive 解出原基线，crates/ 运行 cargo test --locked -p macaron-cli --test archive，27 通过，未复现失败，根因未定。

#### 整合 #121

任务分支快进到 `0e0e66eda467151554d2f0bb197a128548630587` 后复核，生产和测试差异摘要不变。保留 QRY-04-04 及原图证据。归档查询改动后重跑同一 initial:: 命令 14 通过、0 失败、95 过滤。正式读回沿用 CLI backup --thread 按 ID、快照、原文确认导出，再通过 single::inspect 和 query 核对完整记录，不依赖分页显示。未执行 GitHub CI。

整合后 pnpm check:rust、pnpm build:rust 通过。pnpm test:rust 默认并发 31 通过 8 失败 2 忽略，archive 提示断言失败。改用克隆内新的 CARGO_TARGET_DIR 后 73 通过 1 失败 113 忽略，synthetic_local 再次缺确认 ID，单独复跑与 reopen 子进程各 1 通过。两轮各 1 个零测试目标。

同一新构建目录，RUST_TEST_THREADS=1 pnpm test:rust，CST 15:07:27–15:08:24 共 57 秒，38 通过 1 失败 2 忽略，1 个零测试目标，damage::degraded_index 缺提示。15:08:28–15:09:42 共 74 秒，276 通过 0 失败 123 忽略，6 个零测试目标，提交前专项 access::search_crosses_100_once_per_page_and_rechecks_grant 另 1 通过。单线程从首次到通过含等待 135 秒。两轮输出均无显式 TimedOut。未观测宿主首启、复跑首帧时间、超时数及启动总数。较早并发轮次无同口径起止时间，不推断因果。

pnpm check:repo 初次发现遗留的 Git 忽略目录 packages/macaron-app，只有 dist 和 node_modules。检查时临时移至 local-env，结束后原样恢复。未改仓库检查、超时和断言。

#### 2026-12-30 静态自审后补证

首次静态自审覆盖 0e0e66e 至 5cc6737 全部七个文件。P1 要求独立证明目标原生会话实际继承内容，P2 要求双方全部完成后核对重试成员。原轮次只核对发布归档与交接，B 的本机成员检查早于 A 回程。新增测试断言后相对 0e0e66e 的 crates 差异 SHA-256 为 `a75e40f45ebe7211fd51aaf994d5415dc74d193ec4548f18045b278849e59292`，生产仍新增 138 行，测试共新增 238 行。沿用同一构建目录与隔离方式，单线程执行上述 initial_union 命令，15:11:52–15:12:29 CST，含构建 37 秒，测试程序 24.44 秒，1 通过、0 失败、108 过滤。

- 双方完成后 B、A 再次同步，各端分别复核 4 个原生 ID、2 份创建记录、对应逻辑 ID 的交接凭据及逐文件不变的身份存储。逐 ID 重新 thread/read，接收目标在 resume 前仍为零轮。
- 移走共享库，分别为 A 接收的 T2、T4 和 B 接收的 T1、T3 重启官方宿主。按目标 ID 执行 thread/resume，核对返回 ID 和本机项目，追加探针。四次独立读取发往隔离回环端点的请求，源首轮标记起均为用户、助手、用户、助手、探针五条消息，逐轮角色及文本与源端读回一致，第二轮各自的唯一标记匹配。仅验证宿主请求，未用模拟回答证明真实模型交付。未观测宿主启动总数、首帧耗时及超时率。

补证后 pnpm check:rust、pnpm build:rust 通过。RUST_TEST_THREADS=1 pnpm test:rust 在 15:13:16–15:14:52 CST 一次通过，96 秒，276 通过、0 失败、123 忽略、6 个零测试目标，提交前专项另 1 通过。

#### <a id="union-images"></a>2026-12-30 原图回流与保护

静态复审 9eaa4e1 确认首次自审两项已补，另发现带图成员因无普通摘要而无法回流。按 [SYN-01-05](../../10-requirements/REQ-SYNC.md#syn-01-05) 和 [TEST-17](../READINESS-SYNC.md#test-17) 续验。基线 0e0e66eda467151554d2f0bb197a128548630587，git diff 0e0e66e -- crates 的 SHA-256 为 `6230d1fd75faf2299ce183bf24c8c4f1908c54f2ccd4eedb3993b9c4d360ab0a`。生产新增 260 行，测试新增 357 行，合计 617 行。获准增加的 37 行测试覆盖原图和拒绝条件。沿用前述 macOS Local、独立构建目录、原生程序与临时 CODEX_HOME。全程 RUST_TEST_THREADS=1。

A 用 backup --allow-image 只授权 T1 第二轮的一张合成 PNG，发布后移除本机文件。回流核验原发布版本、当前版本、原生历史、对端逐轮继承来源、图片所在位置和实际字节。原有会话不重新接收。发布并集时仅按核实的位置、原定位串和内容摘要取既有对象，未给本机路径增加读取权限。普通备份不带同步校验上下文。

在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects initial_union_images -- --ignored`。每轮 1 项，CST 15:26:47–15:28:11 三次失败，前两次修正导出资源与文本分开读回以及撤权更新身份状态的测试假设，第三次未取得确认。15:28:52–15:31:15 三次失败，前两次定位单项目发布仍报“同步需要完整原文。”，接入单项目后纠正 A 的导出资源比较。15:31:25–15:31:50 加 --nocapture 首次通过，发现对象失败仅返回通用错误。15:32:59–15:33:41 增加错误定位及发布前损坏断言后 1 通过、0 失败、109 过滤。跨版本从首次探针至首次通过含开发时间 303 秒，最终版本单次含构建 42 秒，测试程序 22.20 秒。无逐次宿主首帧和超时率数据。

- 实测两端各自四条，逐 ID 核对两轮内容。两份 T1 导出各一张图，摘要和数据 URL 均与原 PNG 一致。双方重试成员、身份记录和共享库不变。断源重开四个接收目标，只有 T1 的宿主请求包含该图，位于第二轮且仅一次。
- 确认接收前分别损坏、移除图片对象，均退出 1，mediaReview 指向 T1，拒绝后对象集合和身份记录未变。修复后撤销 B 的授权，旧确认被拒绝，无新增目标回执。重新授权接收后在发布确认前破坏对象，再次退出 1，mediaReview，未推进身份或修改存储。修复后重新确认成功。A 本机 T1 新增一轮后退出 1，原文第三轮仍可读，未覆盖双方版本。未测真实模型、跨机验收与其他资源类型。

pnpm check:rust、pnpm build:rust 通过。pnpm test:rust 在 15:34:02–15:35:18 有 38 通过、1 失败、2 忽略、1 个零测试目标，offline::navigate_offline_by_lists_only 缺“仅供查询”提示。15:35:24–15:37:02 复跑 276 通过、0 失败、124 忽略、6 个零测试目标，提交前专项另 1 通过。含首次失败与等待共 180 秒。15:37:23–15:38:27 运行 `cargo test --locked -p macaron-cli --test projects -- --ignored initial::initial_union initial::initial_images initial::initial_pairs initial::initial_masked_and_revoked initial::initial_partial_retry`，6 通过、0 失败、104 过滤，含构建 64 秒。未见显式 TimedOut，无法观测宿主启动总数及首帧分布。

拟合并基线 c0e6830e8fafa9456ee4d0dbc6d355dee93075cf 新增查询比较入口，published.rs 新增 common_history，未改变本轮单条导出、同步和原生接收路径。保留 QRY-04-05 记录。上述结果来自任务分支，未在拟合并树重复运行。

#### 2026-12-30 多图故障定位复验

73edd0d 静态复审确认原图回流、授权和断源补证，另提资源级定位及逐图读放大两项 P2。本轮改用同一轮中两个不同 PNG，按会话内图片出现顺序从 0 编号，错误不含本机路径。接收和投影边界按摘要和长度去重核验，单次图片读取只检查当前授权、定位和该对象内容。未测性能增益。相对 0e0e66e 的 crates 差异 SHA-256 为 `20a72f7e85d43247421ace9e1916ecf2fac00bd95d0e35babc3cd088585c107c`，生产新增 291 行、测试新增 387 行，合计 678 行，比原估多 98 行，包括经协调追加的原图保护和定位。

同环境、同命令，单线程，以下时段均为 CST。15:40:56–15:42:20 带图样本一次通过 1 项，109 过滤。接收前损坏和移除第二个对象均只报 T1 位置 1，发布前破坏第一个对象只报 T1 位置 0。拒绝后共享库与故障现场一致，身份记录不变。修复后双方逐 ID 导出 T1 各两张，分别核对对象摘要与 URL。断源后仅 T1 目标请求出现两张对应原图，各一次，位置和顺序正确。15:47:54–15:48:58 复跑上一轮同组 6 项全部通过、104 过滤。

pnpm check:rust、pnpm build:rust 通过。pnpm test:rust 在 15:42:41–15:44:49 有 35 通过 4 失败，15:45:04–15:47:45 有 33 通过 6 失败，均为 archive 组中止，含 archive.rs:107 提示断言，各 2 忽略、1 个零测试目标。15:49:08–15:50:29 复跑 276 通过、0 失败、124 忽略、6 个零测试目标，提交前专项另 1 通过。从首次到通过共 468 秒，含等待与中间专项。未观测到明确超时信息，宿主启动总数和首帧耗时仍不可得。

#### <a id="union-pair"></a>2026-12-30 项目名遮盖后的双端首次汇合

[PR #123 的 P2](https://github.com/thundax-lyp/macaron/pull/123#discussion_r5095690075) 对应 SYN-01-05、TEST-17。上一轮 e706e68 静态自审及独审通过，GitHub CI 五项通过，GitHub 审阅发现 A 目录末版为遮盖版时遗漏配对原文。修复后相对 0e0e66e 的 crates 差异 SHA-256 为 `3a3698315fe6972481d9c52b7037bd70288f860b7338427f7203e6df23c75b19`，生产新增 295 行，测试新增 424 行，累计比原估多 139 行。沿用上述 macOS、隔离目录及单线程环境。

- 在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects initial_union_masked_project -- --ignored`。A 的项目名含合成风险标记，正文正常，先发布原文再发布遮盖版，独立核对遮盖快照的两个成员均无 original。16:04:16–16:05:29 CST 在 e706e68 加测试，1 失败，回程实际返回 noCommonVersion，未取得原文发布确认。
- 目录末版继续用于缺失检查，回流与重试改用已核验的同业务版本配对原文和对应版本引用。16:05:41–16:07:05 同命令 1 通过，110 过滤。从复现开始含修改、等待及复跑共 169 秒。两端按 ID 导出四条完整历史，重试后成员、交接和身份记录未变，断源逐目标核对两轮问答。C 未混入，同 ID 本机新增轮次仍拒绝覆盖。
- 16:07:10–16:08:45 复用原图回流轮的组合命令，initial::initial_union 过滤同时选中新样本，7 通过、0 失败、104 过滤，含原图保护、双版本和遮盖撤权。未观测宿主启动总数、首帧耗时和超时率。
- pnpm check:rust、pnpm build:rust 通过。16:08:59–16:10:57 CST 单线程 pnpm test:rust 一次通过，118 秒，276 通过、0 失败、125 忽略、6 个零测试目标，提交前专项另 1 通过。
