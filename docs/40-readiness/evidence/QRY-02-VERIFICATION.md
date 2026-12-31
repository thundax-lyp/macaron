# QRY-02 历史命中集合开发验证

[需求](../../10-requirements/REQ-QUERY.md#req-qry-02) · [分册](../READINESS-QUERY.md#qry-02) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-qry-02-01"></a>

## QRY-02-01 跨项目定位

相关对照见[双项目检索](QRY-03-VERIFICATION.md#双项目断源与撤权-2026-12-28)。

### 固定快照开发验证 2026-12-28

#### 版本与验证条件

- 基线 `fdd2bed892b875b070f664ef63356fb3dd58cf0a`，含本轮实现和测试的 Git 树 `c88a23cc9dca4a3a0e256c6d557476d5faee4d5a`（未含本轮文档）。构建后 debug macaron SHA-256 为 `741504b162c83163c78e251147bc0a55c2c59c054b42244f389e25470c822d76`。
- macOS 26.5.1 arm64，Rust/Cargo 1.99.1，Node 24.24.0，pnpm 12.15.0。关联 TEST-27～30 与 TEST-02。主测为本机业务 RPC，CLI 和加密分派补证。每例独立临时 HOME、CODEX_HOME、项目与 Local 仓库，结束后删除样本。
- A 为[归档 CLI 样本](../../../crates/macaron/tests/archive.rs)，受控 stdio 应答固定两轮、时间乱序，另有两会话无时间样本。B 为[官方宿主与数据连接](../../../crates/macaron/tests/projects/data_rpc.rs)，官方原生 Codex 0.180.0 App Server stdio，回环模型、两个项目、真实工具调用。C 为[加密重开](../../../crates/macaron/tests/backup/representations.rs)，官方宿主及隔离内存凭证后端，子进程调用 CLI dispatch。
- A 以预设原问答、时间、UTF-8 位置为基准。B 先用官方 thread/read 查原始轮次、条目、工具输出，再对照备份。停源后移走来源目录，CLI 由 sandbox-exec 禁止网络、读原来源路径与写目标。数据连接独立检查令牌、项目和阅读许可。

#### 执行与复跑

在仓库根目录设置临时空 CODEX_HOME 和指向 0.180.0 原生程序的 LA03_CODEX。按顺序运行以下命令，专项使用同一构建，两个过滤词分别对应 B、C。

```sh
pnpm check:rust
pnpm build:rust
pnpm test:rust
(cd crates && cargo test --locked -p macaron-cli --test projects -- --ignored data_rpc::independent encrypted::encrypted_restart)
pnpm check:ts
pnpm build:ts
pnpm test:ts
pnpm check:repo
```

初轮编译修正 JSON 宏表达式、迭代器生命周期及毫秒整数字面量。A 首轮两例失败，模拟宿主未按第二次扫描倒序返回，且检索词也命中了遮盖字段名。校正应答顺序和样本后分别复跑通过。B 首轮断源子进程返回 71，原因未确认，C 通过。去除路径探针中与正文重合的检索词后，B 单独复跑通过。

最终构建 Rust 检查、构建成功，常规 261 通过、0 失败、81 忽略。App Server 库和 CLI 二进制单元目标、三个文档目标各 0 测试。另选 B、C 两项专项，2 通过、0 失败、65 过滤，不折算其他忽略项。TypeScript 检查与构建成功，31 通过、0 失败、1 跳过。

#### 逐项实测

| 场景与断言 | 预期与独立对照 | 实测与开发判定 |
|---|---|---|
| 查询入口 | A 标题、工具和问答分离。B 原消息各一处命中 | A 标题筛选命中会话 a，正文不命中标题，工具仅在 items 展开。B 的 thread/search 与 CLI 同为 1 个会话，thread/searchOccurrences 首条与官方轮次、条目 ID 一致，续页为第二问，无第三页。工具输出、遮盖值及另一项目正文均为空 |
| 发生时间 | A 第一个轮次于 UTC 12 月 19 日 23:59:58 开始，消息在 20 日零点，更新在 22 日 | 20 日区间 list 为空，search 命中。按时间列轮次仅见后一轮，turnCursor 不带时间跳回 19 日原轮次 |
| 时间范围 | 20 日 08:00 +08:00 至 21 日 00:00Z，起点计入、终点排除 | A 单边截至起点无命中，终点消息仅在相邻区间命中。每页 1 项依次为 before/q、after/a、after/a，字节位置 6、4、12。换词、区间或页长拒绝且无 data。B 逆序区间返回固定错误 |
| 时间索引 | A 先出现 21 日消息，随后仍有 20 日消息。缺索引时间回查原消息 | 后续两次均可定位。仅有 startedAtMs 的消息命中。无时间样本加筛选时两命令退出 1，gaps 为 unknownTime，无筛选可读且 timestamp 为空。破坏派生索引后仍命中，messageIndexDegraded 为真 |
| 阅读范围 | B 排除原文版与未授权项目，检索后通过 CLI 撤权并重新授权 | 越界 RPC 固定错误。撤权后 CLI 搜索、逐次续页和跳转无 data，RPC 返回 -32000 且无 result。重授后旧续页和跳转仍被拒绝，新 CLI 搜索成功 |
| 阅读授权 | C 首次解锁后取得续页及跳转，重新锁库 | 解锁续页可见第二问。锁定子进程分别搜索、续页和跳转均退出 1，无 data 和样本标记 |
| 命令结果 | B 无命中属于正常结果 | CLI 退出 0、success=true、items 为空，数据 RPC 同样为空 |

#### 写入与恢复读回

A 备份后删除模拟宿主和来源，独立 CLI 读回，检索前后文件逐字节相同。B 以 Batch 重新确认发布版本，校验旧版和新版、撤权后目标文件不变、历史命令未执行。C 分别用新进程读取同一加密版本。本轮查询不触发恢复或源端写入。

[Core](../../../crates/macaron-runtime/src/query/search.rs) 在许可内重建与段验证一致的消息投影。只按问答做忽略大小写的字面子串匹配。结果覆盖本次授权快照，不证明宿主枚举完整。未实现流式直读索引，分页仍复核并扫描历史，大库性能未验证。非空新增或修改行按 Git 差异计，生产 429、测试 298，合计 727。

### 固定快照的受限检索 2026-12-28

#### 验证结果

首轮 `5cc9eaf21fbb04886d1de904451259dd39ad571c` 相对 `fdd2bed892b875b070f664ef63356fb3dd58cf0a` 的静态自审发现内部列表分页重复读取、连字符关键词不可达和加密导航遗漏解锁参数。结束审查后，改为固定清单的一次遍历，增加 CLI 分隔符支持及显式解锁提示，并补充部分发布覆盖缺口。首轮隔离测试环境无法登录自审工具，改用本机默认入口后完成审查。

本轮构建为 Git 树 `d9baafbf20747f500d2ed41b5d0b33c5672eabb4`（保留首轮文档，含返修源码与测试），debug macaron SHA-256 为 `a18e727f755b85fab402035a0f3337e22b1a55c1d7f34b77a0d77d5507fed6f3`。复用[版本与验证条件](#版本与验证条件)和[执行命令](#执行与复跑)。首轮限域与正式验收缺口不变。相对基线非空新增或修改行合计 919，生产 487、测试 432。

| 场景 | 对照与实测 |
|---|---|
| 查询入口、时间范围 | [Core 测试](../../../crates/macaron-runtime/tests/backup.rs)中 search_crosses_100_once_per_page_and_rechecks_grant 独立发布 t000～t100 并经计数存储重开，limit=100。首查依次返回 t000～t099，清单读取一次，发布引用读取两次。续页仅 t100，游标为空，两页各自读取对象总数相同。分页仍逐页核验全部授权成员 |
| 阅读范围 | 同例分别在续页读取前、对象读取中途和末次发布引用读回时撤权，三次均无结果。第一种情形对象与引用读取数均为零。B 在两次授权之间复核旧游标失效 |
| 查询入口、命令结果 | A 的 snapshot_search_unknown_and_paging 用分隔符后的 --json 作正文词，两会话均命中，未传输出选项时仍显示文本导航。protection 的部分发布覆盖一个可读、一个跳过，匹配和空集均退出 1，只报 unreadableHistory 缺口，单独查可读会话成功。完整范围仍按首轮空结果断言退出 0 |
| 阅读授权 | C 在两个新进程分别解锁，实际捕获 search 和 occurrences 的人类可读输出。下一条命令依次为 occurrences 和 turns，均保留同一快照和 --unlock，未包含合成恢复材料。另核对锁库拒读 |
| 发生时间、时间索引 | 复用 A 的跨日、乱序、缺时间与派生索引降级断言，按原始期望重跑 |

本轮上述开发断言通过。Rust 检查、构建成功，常规 262 通过、0 失败、81 忽略，首轮所列 5 个目标仍为零测试。另跑 B、C 两项专项，2 通过、0 失败、65 过滤。TypeScript 检查、构建成功，31 通过、0 失败、1 跳过。

### 搜索字符处理 2026-12-28

#### 字符与定位复验

相对初始基线的全量静态复审在 `a1fe5eef7c1aab3c5f180ba0960a47f882c3171e` 核实前三项修复，发现 查询入口 的关键词复制失真与 Unicode 漏检。结束复审后改用可逆的终端参数编码和默认 Unicode 大小写折叠，重建原文 UTF-8 位置映射。游标版本更新，旧搜索页须从首页重查。

- 被测 Git 树 `bc454b528e0532c80a2c44fd706722ef5cfcbfbc`（本轮源码和测试，沿用上轮文档），debug macaron SHA-256 为 `179f7e3be8b2db7a7575b436987cafa6dcc8824a13e65177bd22af6c23f94ba6`。环境、隔离方式、存储与未测范围同[版本与验证条件](#版本与验证条件)。
- 在 crates 运行 `cargo info caseless`，核对下载包 LICENSE、CaseFolding.txt 和依赖清单。直接依赖 caseless 0.2.2 为 MIT，折叠表 Unicode 16.0，未声明最低 Rust 版本。间接依赖 unicode-normalization 0.1.26 为 (MIT OR Apache-2.0) AND Unicode-3.0，声明 Rust 1.36。锁文件仅新增两包及 Core 依赖边，19 行新增、0 删除，复用已有 tinyvec，未升级其他依赖。使用项目 Rust 1.99.1 锁定构建。分发时须保留适用许可及版权声明。
- [A 的新增断言](../../../crates/macaron/tests/archive.rs)先以 `cargo test --locked -p macaron-cli --test archive -- folded_terms copy_search` 运行，2 通过、23 过滤。再补充单个 f 不拆分连字的反例，按[执行与复跑](#执行与复跑)复验。
- 合成回答包含表情、两次 ΟΣ、连字 ﬀ 和 Straße。按原文独立计算字节位置。ος 与 οσ 均命中 4、21，FF 命中 9，STRASSE 命中 13，片段保持原文，逐次跳转读回条目 v 所属轮次 t。
- 合成关键词分别含制表符、内部换行、方向控制符 U+202E 和末尾连续两个换行。停源删除目录后取搜索输出的逐次定位命令，限定 PATH 为本次构建目录，通过 macOS /bin/sh 执行，三次输出均与直接传入原关键词的 occurrences 一致，保留条目 v 和展开导航，无原始制表符或方向控制符。仅验证受控样本的 POSIX 命令。
- 相对派发基线的非空新增或修改行数为生产 504、测试 509，合计 1013，不计锁文件与文档。

本轮 查询入口 新增断言及首轮场景回归通过。Rust 检查和构建成功，常规 264 通过、0 失败、81 忽略，首轮所列 5 个目标仍为零测试。B、C 专项 2 通过、0 失败、65 过滤。TypeScript 检查和构建成功，31 通过、0 失败、1 跳过。

### 超长标题 2026-12-28

#### 标题分页复验

`3acd741acda9e8076ad3c74a632a7d4a1543379b` 的完整静态复审核实字符处理修复，另发现单条超长标题可能超过页预算。结束复审后将搜索结果中的标题限制为至多 512 个 UTF-8 字节，按字符边界截断并返回 titleTruncated，完整内容由 thread read 读取。

- 本轮 Git 树 `18f6762a1055ab10a8a4f6c6fd8a51420f71b702`，debug macaron SHA-256 为 `2d13acaf5fe0d4e4f25e83214693adfa55bcd2ecdc0382ccade39f84359e8c57`。沿用[版本与验证条件](#版本与验证条件)和[命令](#执行与复跑)，未扩大正式验收范围。合计 1075 行，生产 509、测试 566。
- 查询入口、时间范围 在[B 的独立数据连接](../../../crates/macaron/tests/projects/data_rpc.rs)中通过官方 thread/name/set 给两个较新的合成会话分别设置 17000 个汉字，连同较早的普通会话共同命中。先单跑 data_rpc::independent，1 通过、66 过滤，再补充独立读回并重跑。
- 在有跳过项的快照上按 page 检索，limit=2。CLI 和数据 RPC 的两页 data 分别一致，CLI 按已知缺口退出 1。首页两条不同会话的标题各显示 170 个汉字即 510 字节，titleTruncated 为真。续页返回原普通会话，标记为假，游标为空。独立 CLI thread read 核对两条原始标题均为 51000 字节。

本轮新增断言及回归通过。Rust 检查和构建成功，常规 264 通过、0 失败、81 忽略，首轮所列 5 个目标仍为零测试。B、C 专项 2 通过、0 失败、65 过滤。TypeScript 检查和构建成功，31 通过、0 失败、1 跳过。

### 原生信任基线 2026-12-28

#### 整合复验

将 `34406468c0d8b576b6e52933c318bf438200a451` 整合到 `291f56c31d65801a33b11a629e10823051181f73`。被测 Git 树 `43902887b39b089fc908623660af3d40e02013b2`，debug macaron SHA-256 为 `8e15890a0b88212415369fde6344b91144fb5ecca36bd66bf8c65b8cc64f2d5b`。核对两边相对各自基线的 crates 差异摘要相同，保留 BND-03、RST-04 和本任务记录。

在[相同环境](#版本与验证条件)按[执行与复跑](#执行与复跑)复跑。Rust 检查、构建通过，常规 264 通过、0 失败、84 忽略，首轮 5 个零测试目标不变。官方数据连接与加密重开专项 2 通过、0 失败、68 过滤。TypeScript 检查、构建通过，31 通过、0 失败、1 跳过。查询入口、阅读范围/02 和 命令结果 的上述开发断言与读回均通过，含 101 个会话、字符处理及标题分页。原生信任专项未单独复验，正式验收仍受阻。

### 逐次定位缺口 2026-12-28

#### 定位缺口复验

整合版本 `cde2deadb826998712e94926fdc37c3f67da79b9` 相对 `34406468c0d8b576b6e52933c318bf438200a451` 的完整静态复审核实标题分页修复，另发现不可截断的定位标识也可能超过单页预算。结束复审后为片段和游标预留空间。搜索会话 ID 或逐次命中的轮次与条目 ID 合计按 JSON 编码超过 40000 字节时，跳过该命中并标记 locatorTooLarge，不计入续页偏移，不对 ID 截断。搜索游标版本随之更新。

- Git 树 `df90a21ec5944ff03490643d2d3cdf7fe36b61e9`，debug macaron SHA-256 为 `3f6191e39ec3179ed2c6e47260de75a9b361e19b8c43b6b94e8ba1ab6ff8f54a`。沿用[版本与验证条件](#版本与验证条件)和[复跑命令](#执行与复跑)。总计 1188 行，生产 533、测试 655。
- 查询入口、时间范围 在 [B 的 Wide 适配器](../../../crates/macaron/tests/projects/data_rpc.rs)中仅修改合成来源的 RPC 应答副本，将问题的条目 ID 扩到 51000 字节，后续正常回答含两次同词。首次注入未同步各视图，未取得发布确认，专项 1 失败。统一模拟视图后单跑 data_rpc::independent，1 通过、69 过滤。该极值是故障注入，不表示官方宿主自然产生这类 ID。
- 使用确认后的固定版本独立调用 CLI 与数据 RPC 的 occurrences，limit=1。首查和续页均为不完整结果，CLI 退出 1，RPC success=false，data 一致，缺口只有 locatorTooLarge。两页依次返回后续有效条目的第 0、1 次命中，两次 turnCursor 通过 Turns 回到各自 turnId，末页游标为空。未单独构造超长轮次 ID，两者共用编码长度判断。

本轮全部上述开发断言通过。Rust 检查和构建成功，常规 264 通过、0 失败、84 忽略，首轮 5 个目标零测试。另跑 B、C 两项专项，2 通过、0 失败、68 过滤。TypeScript 检查和构建成功，31 通过、0 失败、1 跳过。未扩大正式验收范围。

### 组合页预算与授权 2026-12-28

#### 组合页预算复验

查询入口、时间范围 在 `3060f34f8ca36adda0d615531974940b687aa675` 上增加 [B 的组合样本](../../../crates/macaron/tests/projects/data_rpc.rs)。前两次专项分别因替换已归档 ID 后未获得确认、样本数组缺第四项失败。改用未归档的第四个合成会话后，旧 Core 专项 1 失败，RPC 首页无 success 字段，复现整页拒读。Core 现从 64999 字节扣除序列化 coverage、重复项目 ID 和 1024 字节固定开销预留，逐行计入分隔符。单条定位另预留 1600 字节，超预算报告缺口。游标升级为 search-v5。

- 沿用[环境](#版本与验证条件)与[命令](#执行与复跑)。被测 Git 树 `8f57565516122753c45ea8f377a54618cfab4c12`，debug macaron SHA-256 为 `c0627387871ec57524881e340e284f9dcca06b2855050ddd160cf97d8b1b6df4`。相对 main `34406468c0d8b576b6e52933c318bf438200a451` 生产 547 行、测试 653 行，共 1200 行。
- 在官方 RPC 合成来源应答副本中注入 32000 字节会话 ID、51000 字节问题 ID、18000 字节回答 ID。确认发布后以快照 ID 分别经真实 CLI 和业务 RPC 读回。预期 limit=2 时自动缩页，两个有效命中各出现一次。仅匹配回答的 `page!` 两页退出 0、success=true、无缺口。同时匹配问题的 `page` 两页退出 1、success=false，只有 locatorTooLarge 缺口。
- 两组实测均符合预期。逐页 data 相等，帧不超过 65536 字节，每页一条，occurrence 依次为 0、1，byteStart 为 0、6。首页游标可续读，末页游标为空。四次经 Turns 独立回查 turnCursor，首条 turnId 均与定位一致。极长 ID 仅为故障注入。
- 修复后先单跑 B 的缺口组合，1 通过、69 过滤。补成功组合后 Rust 检查、构建通过，常规 264 通过、0 失败、84 忽略，首轮 5 个零测试目标不变。B、C 专项 2 通过、0 失败、68 过滤。TypeScript 检查、构建通过，31 通过、0 失败、1 跳过。

### 自审补证 2026-12-28

#### 长标识跳转补证

自审指出第八轮长 ID 组合仅经 RPC 回查轮次。结束审查后在 `b76e75363d085e4828b3401afe2645c4e90f9f22` 上仅追加测试断言，被测树 `e77cbf7b130196528d1c0338b1b230aad5d40b93`。沿用[组合页预算复验](#组合页预算复验)构建、环境及两组样本。查询入口、时间范围 在两组首页和续页均以原会话 ID、快照及 turnCursor 执行 CLI `thread turns`，预期与实际均为四次退出 0，首条 turnId 逐次与 RPC Turns 及命中行一致。

根目录 `pnpm check:rust` 通过，在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- --ignored data_rpc::independent`，1 通过、0 失败、69 过滤。未重跑第八轮其余套件，正式验收范围和缺口未变。

整理记录时 Shell 误展开 Markdown 反引号，重复执行 Rust 检查，误从根目录调用 Cargo 未找到工作区，零测试。已补回版本和命令，专项结果取自此前 crates/ 内的隔离执行。

<a id="evidence-qry-02-02"></a>

## QRY-02-02 按发生时间筛选

按消息发生时间核对命中，限 CLI 时间线。见[CLI 消息时间与搜索边界](ENT-02-VERIFICATION.md#checks-search)。

<a id="evidence-qry-02-03"></a>

## QRY-02-03 枚举获准读取的历史项目

[需求断言](../../10-requirements/REQ-QUERY.md#qry-02-03) · [分册状态](../READINESS-QUERY.md#qry-02-03) · [TEST-27](../READINESS-QUERY.md#test-27)

### 开发验证 2026-12-31

基线 `cd9c3abf214dfdc81aace67a9d8ecbe8d67a5f85`，代码与测试树 `4d6457826aee16e2e3f7048528b5d33e3bbd7f78`，不含文档。生产新增 137 行，测试新增 47 行。macOS 26.5.1 arm64、Local、Cargo 1.99.1、Node 24.24.0、pnpm 12.15.0。根目录设置 LA03_CODEX 为官方 0.180.0 原生程序，运行 `pnpm test:extended cross_project::archived_sources official_projects`，退出 0，2 通过。每台设备独立临时 HOME 与 CODEX_HOME，官方 App Server、回环模型和合成会话。

[跨项目用例](../../../crates/macaron/tests/query/cross_project.rs)以 A 绑定回执的同步 ID 和归档快照为独立清单。B 通过 Settings::confirm 准备两个绑定并授权来源，无恢复、无本机发布。用 CLI JSON 独立读回。

| 操作 | 预期及实测 |
| --- | --- |
| A 保存并归档 fixture、Default 和另一个未授权的 Default | B 用 project list --from 指定 A，每页 1 项，两页按同步 ID 逐项匹配授权清单，名称匹配，两页 total 均为 2，末页游标为空。未授权项的同步 ID、原生 ID、根和快照均未出现 |
| 全来源与固定快照 | --source archive 总数 2，--snapshot 指定第二项返回该同步 ID，总数 1 |
| 撤销第二项离线阅读 | 旧游标失败且无 data。首页仅余第一项，total 为 1，无续页，无 Default、两项被排除的同步 ID 或快照 ID |
| 本机回归 | [official_projects](../../../crates/macaron/tests/projects.rs) 通过，默认候选仍由宿主提供 |

初次沿用旧专项名报 `未知专项用例`，0 测试。改名后 Node 启动器在隔离 PATH 下于 official.rs:7 失败 1 项，换原生程序后通过。补测全来源时 machine.rs:76 失败 1 项，修正读取设备尚未发布本机分支的处理，保留断言并复跑通过。

根目录 pnpm check:repo、pnpm check:rust、pnpm build:rust 通过。pnpm test:rust 两轮通过，每轮默认 301 通过、181 忽略、8 个目标零测试，提交前专项另 1 通过。中间一次与本克隆构建重叠，archive 23 通过、8 失败（archive.rs:89 启动 CLI 报 Malformed Mach-o file 6 次，:100 解析 JSON EOF 2 次），此前一个目标零测试。未确认因果，构建结束后原并发、原断言全量复跑通过。

首轮静态自审覆盖基线至 `4cb08db138e3777fc3c0889b8546752b27481cf9`，发现 project list 的 archive 枚举受当前目录同名路径影响。返修树 `5c6a2bacf966bc7e2ecce1029e3aa5696c4efd0c`（含首轮文档），累计生产新增 140 行、测试新增 52 行。仅对此命令按枚举解析。B 工作目录创建 archive 子目录后，全来源返回的两项与逐页读回完全相等。按上述命令复跑两个专项均通过，pnpm check:repo、pnpm check:rust、pnpm build:rust、pnpm test:rust 通过，301 通过、181 忽略、8 个目标零测试，提交前专项另 1 通过，无失败。

### 整合 #152 后复验 2026-12-31

基线 `e3d75f5467a0527c10c8e8493f4cafe63f2a1130`，被测树 `27c26e86c1f6f5ba99349de54d2d76887486b24f`（不含本段）。沿用上方环境。独审 P3 修正[接口说明](../../20-interfaces/INTERFACE.md)，明确历史核验失败不回退本机、不返回部分列表。静态自审发现固定快照未命中会成功返回空列表，现仅在指定快照时要求命中可读版本。相对该基线生产新增 143 行，测试新增 75 行。

根目录运行 `pnpm test:extended cross_project::archived_sources official_projects bind_local scope::selection::missing_target_requires_separate_consent`，退出 0，4 通过。CLI 独立读回结果如下。

- B 仅获本机许可且尚未发布时，全来源查询退出 0，items 为空，total 为 0，nextCursor 为空。授权 A 后固定快照返回对应同步 ID。
- 保留第一项许可，撤销第二项后分别指定其原快照和随机不存在的 UUID。两次均退出 1，JSON 完全相同，success 为 false，无 data，不含样本项目名称、同步 ID、撤权项目原生 ID、根路径或快照 ID。普通列表仍只返回第一项。
- 本机候选、绑定及缺失目标单独确认均通过。与 #152 的绑定实现和证据一致。分册逐行复算 226 项已有实测、38 项待补证（29 项待实现、9 项部分实现）、3 项通过、1 项受阻。

根目录 pnpm check:repo、pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0。默认 302 通过、0 失败、182 忽略、8 个目标零测试，含目录创建不覆盖回归，提交前专项另 1 通过。

仅覆盖 macOS Local 开发验证。未验证新机 CLI 建立映射、其他平台或正式验收。二级需求仍受阻，分册项目数量不变。

<a id="evidence-qry-02-04"></a>

## QRY-02-04 枚举会话

从离线列表定位指定版本的会话。见[CLI 断源导航与续读](ENT-02-VERIFICATION.md#checks-list)。

<a id="evidence-qry-02-05"></a>

## QRY-02-05 枚举轮次

打开指定会话的轮次并定位条目。见[CLI 断源导航与续读](ENT-02-VERIFICATION.md#checks-list)。

<a id="evidence-qry-02-06"></a>

## QRY-02-06 无关键词读取

经列表直接定位条目，未依赖关键词命中。见[CLI 断源导航与续读](ENT-02-VERIFICATION.md#checks-list)。

<a id="evidence-qry-02-07"></a>

## QRY-02-07 区分查询字段

标题与正文分开核对命中。见[CLI 消息时间与搜索边界](ENT-02-VERIFICATION.md#checks-search)。

<a id="evidence-qry-02-08"></a>

## QRY-02-08 时间边界

核对时区和起止边界，不外推到未测时区。见[CLI 消息时间与搜索边界](ENT-02-VERIFICATION.md#checks-search)。

<a id="evidence-qry-02-09"></a>

## QRY-02-09 提示覆盖不足

样本限于 macOS Local。Linux、发布候选与正式验收未执行。

#### 2026-12-31 漏采与补采

基线 `5d1b87459b2b4f74926e36f68b14375bb0d5224f`，含本轮实现与测试的 Git 树 `8057e55de527e466308b1df4d25d5356f14d3a69`，文档另计。macOS 26.5.1 arm64，Rust 1.99.1，pnpm 12.15.0，LA03_CODEX 指向官方 0.180.0。临时 CODEX_HOME、独立 Local 和环回端口。由 App Server 建立测试项目，通过 Core 发布合成快照，使用 CLI 及独立数据 RPC 读回。

##### 漏采与补采对照

[搜索专项](../../../crates/macaron/tests/query/cross_project.rs) 的 `cross_project::capture_gap` 在同一项目两条会话中仅给第二条放入唯一词，旧版用无效标题触发跳过，新版修正标题。另建未授权设备发布漏采快照。分别读回三份清单，成员数和 skipped 依次为旧版 1/1、未授权版 1/1、新版 2/0。预期和实测一致。

- 旧版固定及聚合 CLI 搜索退出 1，items 为空，coverage 标出 captureIncomplete，gaps 仅有 incompleteCapture。终端注明尚未采集及本次可查范围内无匹配。聚合只含本机旧版，响应不含跳过的会话 ID、未授权设备及其快照 ID。单独授予 RPC 阅读许可后，thread/search 的 data 与 CLI 一致。加时间下限时同时保留 unknownTime。
- 补采后聚合仍报旧版缺口且命中新版，指定新版退出 0 并命中第二条。重查旧版响应不变。新版查不存在的词退出 0，items 和 gaps 均空。指定未授权快照退出 1 且无 data。固定版查询前后存储逐文件一致。
- [默认回归](../../../crates/macaron/tests/archive/saving.rs) 的 `saving::protection` 对照被拒成员，命中和未命中均报采集缺口，已采会话的 occurrences 仍成功。读取失败沿用 unreadableHistory，该样本未单独注入读取失败与漏采同时发生的组合。

##### 验证过程

在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- cross_project::capture_gap --ignored`。样本调试先遇借用编译错误（零测试）和设备未初始化（1 失败），修正后在原实现复现 1 失败，实际 unreadableHistory，预期 incompleteCapture。接入新原因后 RPC 未单独授权，调试两次各 1 失败，补齐 Consent 后 1 通过。首次默认回归 41 通过、1 失败、3 忽略、1 个零测试目标，旧断言仍要求漏采返回读取错误。更新断言，限制同时存在其他缺口时不输出无匹配结论，补充时间和多版断言，最终树定向 1 通过、115 过滤。

最终 crates 子树 `0cde607915448ae2acafff16d2c5f7c8ce46aa83`。根目录 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust` 均通过。`RUST_TEST_THREADS=1 pnpm test:rust` 默认 284 通过、0 失败、131 忽略，CLI main、Web Server lib 与四个文档测试目标共 6 个零测试，提交前 101 会话分页专项另 1 通过。`pnpm test:extended cross_project::capture_gap cross_project::long_page cross_project::both_devices cross_project::archived_sources cross_project::fixed_without_unrelated_source` Release 定向 5 通过、0 失败。未执行其余扩展、其他平台或正式验收。

<a id="evidence-qry-02-10"></a>

## QRY-02-10 保留未知时间

筛选时报告 unknownTime，未筛选时记录时间为空。见[CLI 消息时间与搜索边界](ENT-02-VERIFICATION.md#checks-search)。
