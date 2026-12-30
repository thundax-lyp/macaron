# QRY-02 历史命中集合开发验证

[需求](../../10-requirements/REQUIREMENTS.md#req-qry-02) · [验收分册](../READINESS-QUERY.md#qry-02) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

[第十轮](#evidence-qry-02-09)覆盖固定和聚合搜索。此前各轮限 macOS 单项目 Local 固定快照。开发判定见[逐项实测](#逐项实测)、[返修复验](#返修复验)、[字符与定位复验](#字符与定位复验)、[标题分页复验](#标题分页复验)、[整合复验](#整合复验)、[定位缺口复验](#定位缺口复验)及[组合页预算复验](#组合页预算复验)。正式验收受阻，未覆盖 QRY-02-01 的多来源合并、Skill、模型转交、其他平台及真实用户数据。

| 场景编号 | 适用条件 | 验收状态 | 本轮证据 | 剩余缺口 |
|---|---|---|---|---|
| <a id="sample-qry-02-02"></a>[QRY-02-02](../READINESS-QUERY.md#old-qry-02-02) | CLI 与本机数据 RPC | 受阻 | [正文与定位](#逐项实测) | Skill 及跨来源覆盖 |
| <a id="sample-qry-02-03"></a>[QRY-02-03](../READINESS-QUERY.md#old-qry-02-03) | 固定时刻合成样本 | 受阻 | [跨日](#逐项实测) | 正式候选 |
| <a id="sample-qry-02-04"></a>[QRY-02-04](../READINESS-QUERY.md#old-qry-02-04) | 区间与续页 | 受阻 | [边界](#逐项实测) | 多平台日期换算 |
| <a id="sample-qry-02-05"></a>[QRY-02-05](../READINESS-QUERY.md#old-qry-02-05) | 回查及缺时间 | 受阻 | [时间缺口](#逐项实测) | 旧版真实归档兼容 |
| <a id="sample-qry-04-01"></a>[QRY-04-01](../READINESS-QUERY.md#old-qry-04-01) | 撤权和重新授权 | 受阻 | [权限](#逐项实测) | 异设备与附件 |
| [QRY-04-02](../READINESS-QUERY.md#old-qry-04-02) | 加密 Local CLI | 受阻 | [锁库](#逐项实测) | 模型入口及系统钥匙串 |
| <a id="sample-ent-02-02"></a>[ENT-02-02](../READINESS-ENTRY.md#old-ent-02-02) | 空结果 | 受阻 | [退出状态](#逐项实测) | 恢复、同步另验 |

## 2. 2026-12-28 固定快照开发验证

### 版本与验证条件

- 基线 `fdd2bed892b875b070f664ef63356fb3dd58cf0a`，含本轮实现和测试的 Git 树 `c88a23cc9dca4a3a0e256c6d557476d5faee4d5a`（未含本轮文档）。构建后 debug macaron SHA-256 为 `741504b162c83163c78e251147bc0a55c2c59c054b42244f389e25470c822d76`。
- macOS 26.5.1 arm64，Rust/Cargo 1.99.1，Node 24.24.0，pnpm 12.15.0。关联 TEST-27～30 与 TEST-02。主测为本机业务 RPC，CLI 和加密分派补证。每例独立临时 HOME、CODEX_HOME、项目与 Local 仓库，结束后删除样本。
- A 为[归档 CLI 样本](../../../crates/macaron-cli/tests/archive.rs)，受控 stdio 应答固定两轮、时间乱序，另有两会话无时间样本。B 为[官方宿主与数据连接](../../../crates/macaron-cli/tests/projects/data_rpc.rs)，官方原生 Codex 0.180.0 App Server stdio，回环模型、两个项目、真实工具调用。C 为[加密重开](../../../crates/macaron-cli/tests/backup/representations.rs)，官方宿主及隔离内存凭证后端，子进程调用 CLI dispatch。
- A 以预设原问答、时间、UTF-8 位置为基准。B 先用官方 thread/read 查原始轮次、条目、工具输出，再对照备份。停源后移走来源目录，CLI 由 sandbox-exec 禁止网络、读原来源路径与写目标。数据连接独立检查令牌、项目和阅读许可。

### 执行与复跑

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

### 逐项实测

| 场景与断言 | 预期与独立对照 | 实测与开发判定 |
|---|---|---|
| QRY-02-02 | A 标题、工具和问答分离。B 原消息各一处命中 | A 标题筛选命中会话 a，正文不命中标题，工具仅在 items 展开。B 的 thread/search 与 CLI 同为 1 个会话，thread/searchOccurrences 首条与官方轮次、条目 ID 一致，续页为第二问，无第三页。工具输出、遮盖值及另一项目正文均为空 |
| QRY-02-03 | A 第一个轮次于 UTC 12 月 19 日 23:59:58 开始，消息在 20 日零点，更新在 22 日 | 20 日区间 list 为空，search 命中。按时间列轮次仅见后一轮，turnCursor 不带时间跳回 19 日原轮次 |
| QRY-02-04 | 20 日 08:00 +08:00 至 21 日 00:00Z，起点计入、终点排除 | A 单边截至起点无命中，终点消息仅在相邻区间命中。每页 1 项依次为 before/q、after/a、after/a，字节位置 6、4、12。换词、区间或页长拒绝且无 data。B 逆序区间返回固定错误 |
| QRY-02-05 | A 先出现 21 日消息，随后仍有 20 日消息。缺索引时间回查原消息 | 后续两次均可定位。仅有 startedAtMs 的消息命中。无时间样本加筛选时两命令退出 1，gaps 为 unknownTime，无筛选可读且 timestamp 为空。破坏派生索引后仍命中，messageIndexDegraded 为真 |
| QRY-04-01 | B 排除原文版与未授权项目，检索后通过 CLI 撤权并重新授权 | 越界 RPC 固定错误。撤权后 CLI 搜索、逐次续页和跳转无 data，RPC 返回 -32000 且无 result。重授后旧续页和跳转仍被拒绝，新 CLI 搜索成功 |
| QRY-04-02 | C 首次解锁后取得续页及跳转，重新锁库 | 解锁续页可见第二问。锁定子进程分别搜索、续页和跳转均退出 1，无 data 和样本标记 |
| ENT-02-02 | B 无命中属于正常结果 | CLI 退出 0、success=true、items 为空，数据 RPC 同样为空 |

### 写入与恢复读回

A 备份后删除模拟宿主和来源，独立 CLI 读回，检索前后文件逐字节相同。B 以 Batch 重新确认发布版本，校验旧版和新版、撤权后目标文件不变、历史命令未执行。C 分别用新进程读取同一加密版本。本轮查询不触发恢复或源端写入。

[Core](../../../crates/macaron-core/src/query/search.rs) 在许可内重建与段验证一致的消息投影。只按问答做忽略大小写的字面子串匹配。结果覆盖本次授权快照，不证明宿主枚举完整。未实现流式直读索引，分页仍复核并扫描历史，大库性能未验证。非空新增或修改行按 Git 差异计，生产 429、测试 298，合计 727。

## 3. 2026-12-28 固定快照返修

### 返修复验

首轮 `5cc9eaf21fbb04886d1de904451259dd39ad571c` 相对 `fdd2bed892b875b070f664ef63356fb3dd58cf0a` 的静态自审发现内部列表分页重复读取、连字符关键词不可达和加密导航遗漏解锁参数。结束审查后，改为固定清单的一次遍历，增加 CLI 分隔符支持及显式解锁提示，并补充部分发布覆盖缺口。首轮隔离测试环境无法登录自审工具，改用本机默认入口后完成审查。

本轮构建为 Git 树 `d9baafbf20747f500d2ed41b5d0b33c5672eabb4`（保留首轮文档，含返修源码与测试），debug macaron SHA-256 为 `a18e727f755b85fab402035a0f3337e22b1a55c1d7f34b77a0d77d5507fed6f3`。复用[首轮环境](#版本与验证条件)和[执行命令](#执行与复跑)。首轮限域与正式验收缺口不变。相对基线非空新增或修改行合计 919，生产 487、测试 432。

| 场景 | 对照与实测 |
|---|---|
| QRY-02-02、QRY-02-04 | [Core 测试](../../../crates/macaron-core/tests/backup.rs)中 search_crosses_100_once_per_page_and_rechecks_grant 独立发布 t000～t100 并经计数存储重开，limit=100。首查依次返回 t000～t099，清单读取一次，发布引用读取两次。续页仅 t100，游标为空，两页各自读取对象总数相同。分页仍逐页核验全部授权成员 |
| QRY-04-01 | 同例分别在续页读取前、对象读取中途和末次发布引用读回时撤权，三次均无结果。第一种情形对象与引用读取数均为零。B 在两次授权之间复核旧游标失效 |
| QRY-02-02、ENT-02-02 | A 的 snapshot_search_unknown_and_paging 用分隔符后的 --json 作正文词，两会话均命中，未传输出选项时仍显示文本导航。protection 的部分发布覆盖一个可读、一个跳过，匹配和空集均退出 1，只报 unreadableHistory 缺口，单独查可读会话成功。完整范围仍按首轮空结果断言退出 0 |
| QRY-04-02 | C 在两个新进程分别解锁，实际捕获 search 和 occurrences 的人类可读输出。下一条命令依次为 occurrences 和 turns，均保留同一快照和 --unlock，未包含合成恢复材料。另核对锁库拒读 |
| QRY-02-03、QRY-02-05 | 复用 A 的跨日、乱序、缺时间与派生索引降级断言，按原始期望重跑 |

本轮上述开发断言通过。Rust 检查、构建成功，常规 262 通过、0 失败、81 忽略，首轮所列 5 个目标仍为零测试。另跑 B、C 两项专项，2 通过、0 失败、65 过滤。TypeScript 检查、构建成功，31 通过、0 失败、1 跳过。

## 4. 2026-12-28 搜索字符处理

### 字符与定位复验

相对初始基线的全量静态复审在 `a1fe5eef7c1aab3c5f180ba0960a47f882c3171e` 核实前三项修复，发现 QRY-02-02 的关键词复制失真与 Unicode 漏检。结束复审后改用可逆的终端参数编码和默认 Unicode 大小写折叠，重建原文 UTF-8 位置映射。游标版本更新，旧搜索页须从首页重查。

- 被测 Git 树 `bc454b528e0532c80a2c44fd706722ef5cfcbfbc`（本轮源码和测试，沿用上轮文档），debug macaron SHA-256 为 `179f7e3be8b2db7a7575b436987cafa6dcc8824a13e65177bd22af6c23f94ba6`。环境、隔离方式、存储与未测范围同[首轮](#版本与验证条件)。
- 在 crates 运行 `cargo info caseless`，核对下载包 LICENSE、CaseFolding.txt 和依赖清单。直接依赖 caseless 0.2.2 为 MIT，折叠表 Unicode 16.0，未声明最低 Rust 版本。间接依赖 unicode-normalization 0.1.26 为 (MIT OR Apache-2.0) AND Unicode-3.0，声明 Rust 1.36。锁文件仅新增两包及 Core 依赖边，19 行新增、0 删除，复用已有 tinyvec，未升级其他依赖。使用项目 Rust 1.99.1 锁定构建。分发时须保留适用许可及版权声明。
- [A 的新增断言](../../../crates/macaron-cli/tests/archive.rs)先以 `cargo test --locked -p macaron-cli --test archive -- folded_terms copy_search` 运行，2 通过、23 过滤。再补充单个 f 不拆分连字的反例，按[首轮命令](#执行与复跑)复验。
- 合成回答包含表情、两次 ΟΣ、连字 ﬀ 和 Straße。按原文独立计算字节位置。ος 与 οσ 均命中 4、21，FF 命中 9，STRASSE 命中 13，片段保持原文，逐次跳转读回条目 v 所属轮次 t。
- 合成关键词分别含制表符、内部换行、方向控制符 U+202E 和末尾连续两个换行。停源删除目录后取搜索输出的逐次定位命令，限定 PATH 为本次构建目录，通过 macOS /bin/sh 执行，三次输出均与直接传入原关键词的 occurrences 一致，保留条目 v 和展开导航，无原始制表符或方向控制符。仅验证受控样本的 POSIX 命令。
- 相对派发基线的非空新增或修改行数为生产 504、测试 509，合计 1013，不计锁文件与文档。

本轮 QRY-02-02 新增断言及首轮场景回归通过。Rust 检查和构建成功，常规 264 通过、0 失败、81 忽略，首轮所列 5 个目标仍为零测试。B、C 专项 2 通过、0 失败、65 过滤。TypeScript 检查和构建成功，31 通过、0 失败、1 跳过。

## 5. 2026-12-28 超长标题

### 标题分页复验

`3acd741acda9e8076ad3c74a632a7d4a1543379b` 的完整静态复审核实字符处理修复，另发现单条超长标题可能超过页预算。结束复审后将搜索结果中的标题限制为至多 512 个 UTF-8 字节，按字符边界截断并返回 titleTruncated，完整内容由 thread read 读取。

- 本轮 Git 树 `18f6762a1055ab10a8a4f6c6fd8a51420f71b702`，debug macaron SHA-256 为 `2d13acaf5fe0d4e4f25e83214693adfa55bcd2ecdc0382ccade39f84359e8c57`。沿用[首轮环境及隔离](#版本与验证条件)和[命令](#执行与复跑)，未扩大正式验收范围。合计 1075 行，生产 509、测试 566。
- QRY-02-02、QRY-02-04 在[B 的独立数据连接](../../../crates/macaron-cli/tests/projects/data_rpc.rs)中通过官方 thread/name/set 给两个较新的合成会话分别设置 17000 个汉字，连同较早的普通会话共同命中。先单跑 data_rpc::independent，1 通过、66 过滤，再补充独立读回并重跑。
- 在有跳过项的快照上按 page 检索，limit=2。CLI 和数据 RPC 的两页 data 分别一致，CLI 按已知缺口退出 1。首页两条不同会话的标题各显示 170 个汉字即 510 字节，titleTruncated 为真。续页返回原普通会话，标记为假，游标为空。独立 CLI thread read 核对两条原始标题均为 51000 字节。

本轮新增断言及回归通过。Rust 检查和构建成功，常规 264 通过、0 失败、81 忽略，首轮所列 5 个目标仍为零测试。B、C 专项 2 通过、0 失败、65 过滤。TypeScript 检查和构建成功，31 通过、0 失败、1 跳过。

## 6. 2026-12-28 原生信任基线

### 整合复验

将 `34406468c0d8b576b6e52933c318bf438200a451` 整合到 `291f56c31d65801a33b11a629e10823051181f73`。被测 Git 树 `43902887b39b089fc908623660af3d40e02013b2`，debug macaron SHA-256 为 `8e15890a0b88212415369fde6344b91144fb5ecca36bd66bf8c65b8cc64f2d5b`。核对两边相对各自基线的 crates 差异摘要相同，保留 BND-03、RST-04 和本任务记录。Readiness 共 53 项，13 项待实现、40 项部分实现。

在[相同环境](#版本与验证条件)按[首轮命令](#执行与复跑)复跑。Rust 检查、构建通过，常规 264 通过、0 失败、84 忽略，首轮 5 个零测试目标不变。官方数据连接与加密重开专项 2 通过、0 失败、68 过滤。TypeScript 检查、构建通过，31 通过、0 失败、1 跳过。QRY-02-02～05、QRY-04-01/02 和 ENT-02-02 的上述开发断言与读回均通过，含 101 个会话、字符处理及标题分页。原生信任专项未单独复验，正式验收仍受阻。

## 7. 2026-12-28 逐次定位缺口

### 定位缺口复验

整合版本 `cde2deadb826998712e94926fdc37c3f67da79b9` 相对 `34406468c0d8b576b6e52933c318bf438200a451` 的完整静态复审核实标题分页修复，另发现不可截断的定位标识也可能超过单页预算。结束复审后为片段和游标预留空间。搜索会话 ID 或逐次命中的轮次与条目 ID 合计按 JSON 编码超过 40000 字节时，跳过该命中并标记 locatorTooLarge，不计入续页偏移，不对 ID 截断。搜索游标版本随之更新。

- Git 树 `df90a21ec5944ff03490643d2d3cdf7fe36b61e9`，debug macaron SHA-256 为 `3f6191e39ec3179ed2c6e47260de75a9b361e19b8c43b6b94e8ba1ab6ff8f54a`。沿用[首轮环境](#版本与验证条件)和[复跑命令](#执行与复跑)。总计 1188 行，生产 533、测试 655。
- QRY-02-02、QRY-02-04 在 [B 的 Wide 适配器](../../../crates/macaron-cli/tests/projects/data_rpc.rs)中仅修改合成来源的 RPC 应答副本，将问题的条目 ID 扩到 51000 字节，后续正常回答含两次同词。首次注入未同步各视图，未取得发布确认，专项 1 失败。统一模拟视图后单跑 data_rpc::independent，1 通过、69 过滤。该极值是故障注入，不表示官方宿主自然产生这类 ID。
- 使用确认后的固定版本独立调用 CLI 与数据 RPC 的 occurrences，limit=1。首查和续页均为不完整结果，CLI 退出 1，RPC success=false，data 一致，缺口只有 locatorTooLarge。两页依次返回后续有效条目的第 0、1 次命中，两次 turnCursor 通过 Turns 回到各自 turnId，末页游标为空。未单独构造超长轮次 ID，两者共用编码长度判断。

本轮全部上述开发断言通过。Rust 检查和构建成功，常规 264 通过、0 失败、84 忽略，首轮 5 个目标零测试。另跑 B、C 两项专项，2 通过、0 失败、68 过滤。TypeScript 检查和构建成功，31 通过、0 失败、1 跳过。未扩大正式验收范围。

## 8. 2026-12-28 首轮独审返修

### 组合页预算复验

QRY-02-02、QRY-02-04 在 `3060f34f8ca36adda0d615531974940b687aa675` 上增加 [B 的组合样本](../../../crates/macaron-cli/tests/projects/data_rpc.rs)。前两次专项分别因替换已归档 ID 后未获得确认、样本数组缺第四项失败。改用未归档的第四个合成会话后，旧 Core 专项 1 失败，RPC 首页无 success 字段，复现整页拒读。Core 现从 64999 字节扣除序列化 coverage、重复项目 ID 和 1024 字节固定开销预留，逐行计入分隔符。单条定位另预留 1600 字节，超预算报告缺口。游标升级为 search-v5。

- 沿用[环境](#版本与验证条件)与[命令](#执行与复跑)。被测 Git 树 `8f57565516122753c45ea8f377a54618cfab4c12`，debug macaron SHA-256 为 `c0627387871ec57524881e340e284f9dcca06b2855050ddd160cf97d8b1b6df4`。相对 main `34406468c0d8b576b6e52933c318bf438200a451` 生产 547 行、测试 653 行，共 1200 行。
- 在官方 RPC 合成来源应答副本中注入 32000 字节会话 ID、51000 字节问题 ID、18000 字节回答 ID。确认发布后以快照 ID 分别经真实 CLI 和业务 RPC 读回。预期 limit=2 时自动缩页，两个有效命中各出现一次。仅匹配回答的 `page!` 两页退出 0、success=true、无缺口。同时匹配问题的 `page` 两页退出 1、success=false，只有 locatorTooLarge 缺口。
- 两组实测均符合预期。逐页 data 相等，帧不超过 65536 字节，每页一条，occurrence 依次为 0、1，byteStart 为 0、6。首页游标可续读，末页游标为空。四次经 Turns 独立回查 turnCursor，首条 turnId 均与定位一致。极长 ID 仅为故障注入。
- 修复后先单跑 B 的缺口组合，1 通过、69 过滤。补成功组合后 Rust 检查、构建通过，常规 264 通过、0 失败、84 忽略，首轮 5 个零测试目标不变。B、C 专项 2 通过、0 失败、68 过滤。TypeScript 检查、构建通过，31 通过、0 失败、1 跳过。开发覆盖及正式验收缺口沿用[当前结论](#1-当前结论)。

## 9. 2026-12-28 自审补证

### 长标识跳转补证

自审指出第八轮长 ID 组合仅经 RPC 回查轮次。结束审查后在 `b76e75363d085e4828b3401afe2645c4e90f9f22` 上仅追加测试断言，被测树 `e77cbf7b130196528d1c0338b1b230aad5d40b93`。生产 547 行、测试 657 行，共 1204 行。沿用[第八轮](#组合页预算复验)构建、环境及两组样本。QRY-02-02、QRY-02-04 在两组首页和续页均以原会话 ID、快照及 turnCursor 执行 CLI `thread turns`，预期与实际均为四次退出 0，首条 turnId 逐次与 RPC Turns 及命中行一致。

根目录 `pnpm check:rust` 通过，在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- --ignored data_rpc::independent`，1 通过、0 失败、69 过滤。未重跑第八轮其余套件，正式验收范围和缺口未变。

整理记录时 Shell 误展开 Markdown 反引号，重复执行 Rust 检查，误从根目录调用 Cargo 未找到工作区，零测试。已补回版本和命令，专项结果取自此前 crates/ 内的隔离执行。

<a id="evidence-qry-02-09"></a>

## 10. QRY-02-09 搜索未命中时说明已知的采集缺口

| 现行需求号 | 旧样本号 | 适用条件 | 开发状态 | 验证状态 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|---|---|---|
| [QRY-02-09](../../10-requirements/REQ-QUERY.md#qry-02-09) | — | macOS Local | 已实现 | 已有实测 | — | [TEST-27](../READINESS-QUERY.md#test-27) [固定版和聚合结果](#漏采与补采对照) | Linux、发布候选与正式验收未执行 |

### 2026-12-31 漏采与补采

基线 `5d1b87459b2b4f74926e36f68b14375bb0d5224f`，含本轮实现与测试的 Git 树 `8057e55de527e466308b1df4d25d5356f14d3a69`，文档另计。生产 37 行，测试 160 行。macOS 26.5.1 arm64，Rust 1.99.1，pnpm 12.15.0，LA03_CODEX 指向官方 0.180.0。临时 CODEX_HOME、独立 Local 和环回端口。由 App Server 建立测试项目，通过 Core 发布合成快照，使用 CLI 及独立数据 RPC 读回。

#### 漏采与补采对照

[搜索专项](../../../crates/macaron-cli/tests/query/cross_project.rs) 的 `cross_project::capture_gap` 在同一项目两条会话中仅给第二条放入唯一词，旧版用无效标题触发跳过，新版修正标题。另建未授权设备发布漏采快照。分别读回三份清单，成员数和 skipped 依次为旧版 1/1、未授权版 1/1、新版 2/0。预期和实测一致。

- 旧版固定及聚合 CLI 搜索退出 1，items 为空，coverage 标出 captureIncomplete，gaps 仅有 incompleteCapture。终端注明尚未采集及本次可查范围内无匹配。聚合只含本机旧版，响应不含跳过的会话 ID、未授权设备及其快照 ID。单独授予 RPC 阅读许可后，thread/search 的 data 与 CLI 一致。加时间下限时同时保留 unknownTime。
- 补采后聚合仍报旧版缺口且命中新版，指定新版退出 0 并命中第二条。重查旧版响应不变。新版查不存在的词退出 0，items 和 gaps 均空。指定未授权快照退出 1 且无 data。固定版查询前后存储逐文件一致。
- [默认回归](../../../crates/macaron-cli/tests/archive/saving.rs) 的 `saving::protection` 对照被拒成员，命中和未命中均报采集缺口，已采会话的 occurrences 仍成功。读取失败沿用 unreadableHistory，本轮未单独注入读取失败与漏采同时发生的组合。

#### 验证过程

在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- cross_project::capture_gap --ignored`。样本调试先遇借用编译错误（零测试）和设备未初始化（1 失败），修正后在原实现复现 1 失败，实际 unreadableHistory，预期 incompleteCapture。接入新原因后 RPC 未单独授权，调试两次各 1 失败，补齐 Consent 后 1 通过。首次默认回归 41 通过、1 失败、3 忽略、1 个零测试目标，旧断言仍要求漏采返回读取错误。更新断言，限制同时存在其他缺口时不输出无匹配结论，补充时间和多版断言，最终树定向 1 通过、115 过滤。

最终 crates 子树 `0cde607915448ae2acafff16d2c5f7c8ce46aa83`。根目录 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust` 均通过。`RUST_TEST_THREADS=1 pnpm test:rust` 默认 284 通过、0 失败、131 忽略，CLI main、Web Server lib 与四个文档测试目标共 6 个零测试，提交前 101 会话分页专项另 1 通过。`pnpm test:extended cross_project::capture_gap cross_project::long_page cross_project::both_devices cross_project::archived_sources cross_project::fixed_without_unrelated_source` Release 定向 5 通过、0 失败。未执行其余扩展、其他平台或正式验收。
