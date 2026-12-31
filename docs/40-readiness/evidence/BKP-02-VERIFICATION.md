# BKP-02 备份完整性结论验证证据

[需求](../../10-requirements/REQ-BACKUP.md#req-bkp-02) · [分册](../READINESS-BACKUP.md#bkp-02) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-bkp-02-01"></a>

## BKP-02-01 保存工作顺序

### LA08 双平台复验 2026-12-25

完整性检查，6b22799，macOS 与 Linux 指定 CLI 子集通过。Linux 官方宿主、物理断网、跨设备迁移和原生续聊未验，正式验收受阻。

预期依赖损坏停止。两端截去必需段首字节后退出 1，无确认项，损坏后的目标字节不变，首发封闭后损坏亦拒绝。Linux damage_blocks_progress 八组故障涵盖缺段、短段、逆序、媒体缺失、长度及摘要异常，复查 device、baseline、unselected 仍为版本 1 和原对象、原内容。独立副本移除必需图片后读回失败。

[双平台输入、命令、计数与独立读回](REL-02-VERIFICATION.md#la08-双平台复验-2026-12-25)。

### 正式配置断源读回 2026-12-25

完整性检查 / TEST-35。相同内容替换目标目录，列表和正文均被拒绝。保存必需段并替换为截短副本，两入口均拒绝，无部分数据。还原后可读，目标文件和引用逐字节一致。 本轮限 macOS 明文 Local 单项目 CLI，整项仍受阻。补其他存储后端、资源复用与恢复。

沿用[正式配置断源读回](QRY-01-VERIFICATION.md#正式配置断源读回-2026-12-25)。不重复计数。

### 联合确认与断源复验 2026-12-25

完整性检查。配置冲突和必需段损坏拒绝复验通过。[复验版本、命令、样本和计数](QRY-01-VERIFICATION.md#联合确认与断源复验-2026-12-25)与 QRY-01 共用，上一轮其余适用范围和缺口不变。

### LV01 macOS 2026-12-25

完整性检查 保留原段，用截短一字节的副本替换，列表与读取拒绝，恢复原段后成功。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。

### 有效历史 2026-12-26

#### 版本与验证条件

开发断言限 macOS 26.5.1 arm64、Local 明文、默认 mask。基线 `d858d52cd8c74834e0f3687a81af74b3b9de9132` 加本轮 crates 差异，debug macaron SHA-256 `086ad2ff2201007f42c28ef34bbf402823b87da306425c1c84000cae7002dde4`。Rust 1.99.1、Node 24.19.0、pnpm 12.15.0、Chrome 159.0.8154.113。指定 codex-cli 0.180.0，经 stdio initialize 协商 experimentalApi。仅使用临时 HOME、CODEX_HOME、独立项目和存储，模型由回环 Responses 合成服务提供。Core 样本与[断言](../../../crates/macaron-runtime/tests/backup/effective.rs)同版。源码新增 273 行、Rust 测试新增 339 行，另启用 serde_json raw_value，无锁文件变化。

#### 执行与独立读回

1. 根目录 `pnpm install --frozen-lockfile`。指定宿主执行 `codex app-server generate-json-schema --experimental --out "$OUT"`。核对 v2 ThreadItemsListResponse、ThreadTurnsListResponse 和 ThreadRevertParams。ThreadItem 的 contextCompaction 只声明类型和 ID，分页实测还带 startedAtMs、completedAtMs。functionCallOutput.output 可为字符串或内容数组，纯文本数组元素为 input_text。未观察到可解压的二进制来源，不推断其格式。
2. 隔离 RPC 先 project/create、thread/start（paginated），两次 turn/start，分别等 turn/completed。thread/fork 后，原线程 thread/revert 指向第二轮 beforeTurnId。按 thread/turns/list、thread/items/list 正序核对，原线程 2 轮变 1 轮，第二轮标记消失，Fork 保留 2 轮。再执行 thread/compact/start 等完成，原线程增加一轮，唯一条目为 contextCompaction。关闭宿主并重新启动独立 App Server 核对条目类型和归属。
3. 首次探针源目录权限不符合绑定要求，改用 0700。随后备份因 Fork 的列表父字段为 null、读回有值而误判变化。限定兼容分页列表这一差异并识别时间字段后复跑，非空冲突仍由 [capture 回归](../../../crates/macaron-runtime/tests/domain/provider/capture.rs)拒绝。正式 CLI setup --storage local --path TARGET --encrypted false、project bind、backup --project 分别预览再确认 save、bind、mask 和 grant。预览退出 1，确认均退出 0，发布 2 条、跳过 0。移走隔离源目录并将 PATH 设为无宿主目录，按发布快照调用 thread turns 和 thread items 共 6 次均退出 0。原线程逆序为压缩标记、保留问答，未读到已撤销内容。Fork 仍为两轮问答。
4. 在 crates 执行 `cargo test -p macaron-core --test backup --test capture`，26 + 12 通过。下表列新增 5 项测试覆盖的开发断言。正式宿主与 Core 合成记录分开判定。

| 场景 | 对照与实测 | 限制 |
|---|---|---|
| 版本复用 | 首版、改名、追加分别为 5、5、6 段。复制到独立目录后按三版索引对照，前五个 Part 完全一致 | 未测大规模历史 |
| 完整性检查 | 按回执分别读索引和段，核对长度、摘要、序号。截短首段、换入次段、交换索引项分别拒读，逐次还原后恢复可读 | 未执行原生恢复 |
| 采集与关联 | 合成条目逐字节对照，保留扩展字段。命令一对、两个无调用依据的输出、一个压缩标记按序读回，工具和标记均无问答行。正式宿主结果见上 | functionCallOutput 仅核对 schema 与合成样本。压缩正文、来源解压摘要和媒体联验受阻 |
| 风险提示 | 预览统计 4 处风险，提示无合成赋值，取消后零文件 | 未验加密和 Skill |
| 依赖不明 | 相同解析值改变原始转义后旧确认失效。跨片段风险线程跳过，独立线程发布，部分成功退出 1。重复键、混合或不透明输出、未知标记载荷均未发布 | 采集层无法确认时项目停止 |
| 遮盖副本 | 独立扫描复制目标未见风险赋值和信封标记，源解析值不变，读回标为仅查询 | 未验导出和原文续聊 |
| 序列化区间 | ABC、密码、字面转义 `\u0041` 分别为 3、6、6 个星号。按预置字符串独立构造整行核对，区间外字节和总长不变，JSON 可解析 | 仅未压缩 RPC 条目 |

#### 检查与缺口

根目录 `pnpm run ci` 含 check:repo、check:rust、build:rust、test:rust，退出 0。按 Rust 结果行含子进程合计 221 通过、0 失败、8 忽略，5 个零测试目标。初跑未指定浏览器跳过 1 项，设置 MACARON_HEADLESS_SHELL 后复跑 Web 17、App 9、启动器 6 全通过。LA03_CODEX 指定上述二进制，首次直接运行 projects 全部 ignored，5 通过，独立执行子进程 publication::reopen 因缺 LA08_SAMPLE 失败。由 bind_local 传参启动该子进程成功。在 crates 运行 `cargo test --locked -p macaron-cli --test projects -- --ignored --skip publication::reopen --test-threads=1`，5 通过，另有读回子进程 1 通过。LA12_CLI 指向本轮 debug 构建，`cargo test --locked -p macaron-app-server --test local -- --ignored` 1 通过。未单独启动生命周期子进程。Linux、Windows 预期同 [Local 组合用例](../../../crates/macaron-runtime/tests/backup/effective.rs)的历史复用、消息定位、完整性与遮盖对照，该样本未运行。

### 压缩归档样本 2026-12-26

[TEST-12 第 1 步](../READINESS-RESTORE.md#test-12)的独立归档样本，限 采集与关联 和 完整性检查 的 Core 开发断言。「有效历史」未做压缩归档对照。本轮以 `575a6b2fb68af65cb329ead33afa0fe66423eb05` 加 [effective.rs](../../../crates/macaron-runtime/tests/backup/effective.rs) 新用例及测试依赖复验，测试文件 SHA-256 `62a19dafade86f662ec0f3bac1511ea875c769a95f30071e5462fb1068f78dab`。环境、隔离和 CLI 构建摘要同「有效历史」。仅增加 flate2 开发依赖，沿用锁定的 1.1.11，无生产代码变化。

#### 样本与边界

用 Node.js 24.19.0 的 zlib.gzipSync 压缩固定 UTF-8 JSONL 原文 SOURCE，含末尾换行。三条合成记录含未知嵌套字段、转义、非规范数值写法、命令输出和两个重复引用。用 Node crypto 独立计算摘要。gzip 为 269 字节，SHA-256 `fd50792c6bc9a8222a499aa4e08744f21de9c5dc6f1607516a2668a554c0f571`。原文为 460 字节，SHA-256 `215ac80d1e6660efb5c00978fc918966c3568bbc4298eaa94c20d4b08e505f35`。

测试端解压固定样本并核对原文，按已有合成 Transport 提供条目。测试预置继承前缀和新增一轮，未从父线程取回历史。生产路径从 Client 采集开始，经 Local 默认 mask 发布，样本无风险命中。复制快照到独立目录，释放源存储与输入，再从版本、回执和索引读取段。此处 [segments::read](../../../crates/macaron-core/src/snapshot/segments.rs) 只解析未压缩 JSONL，[redaction](../../../crates/macaron-runtime/src/protection/redaction.rs) 没有压缩来源解码入口。未增加 RPC 字段或生产编解码器。此样本验证解压后内容的保存和重建，不能证明产品能直接导入压缩包、识别损坏的 gzip 容器或取回官方压缩正文。

#### 断言与结果

| 场景 | 独立对照 | 实测 |
|---|---|---|
| 采集与关联 | 按索引读取并逐段计算长度和 SHA-256，独立提取 event 片段，不用产品序列化器生成预期值 | 4 段序号 0 至 3，前三条重建前缀 460 字节，与 SOURCE 逐字节一致，SHA-256 同上。第 4 条与追加记录 NEXT 一致。产品读回同序，命令与结果配对在序号 1 |
| 采集与关联 | 预置相同 PNG 的两个引用，独立核对位置、字节和摘要 | 前缀序号 0、2 的 u1、u2 分别指向 /content/0/path、/content/1/path，归档仅一份同内容图片 |
| 完整性检查 | 在独立副本中依次以 gzip 替换首段、以第 3 段覆盖第 2 段、截短共享图片 | 三次产品读取均拒绝。每次还原后重读成功，最终文件集合和字节与损坏前一致 |

在 crates 执行 `cargo test --offline -p macaron-core --test backup gzip_fixture`，1 通过，26 过滤。按「有效历史」另用 0.180.0 真实宿主复跑 Fork、Revert、compact 和 CLI 发布，原线程回退后由 2 轮降至 1 轮，压缩后新增标记轮，Fork 保留 2 轮。发布跳过 0 条，断源后 6 次逐轮查询均退出 0。这组实测与 gzip 样本独立。

根目录 `pnpm run ci` 退出 0，Rust 按结果行计 222 通过、0 失败、8 忽略、5 个零测试目标。Web 17、App 9、启动器 6 全通过，含 Chromium。按「有效历史」正确入口复跑 projects 5 通过及其读回子进程 1 通过、App Server local 1 通过。本轮新增 Rust 测试 128 行，累计生产 273、测试 467 行。Linux、Windows、原生恢复及真实媒体联验仍未执行。

### 存储配置整合 2026-12-26

版本复用、完整性检查、采集与关联、风险提示、遮盖副本 的 macOS Local 回归。PR #60 后以主线 `2af560e57edd0b2dd946b7ae7d7c75efc37df124` 和候选 `f7350d493c682f7434431b613b92947dfdbc5c8f` 组成测试树 `e8350210eb54d8d17af52f3666b10dbdc1a5a4bc`，与本轮合并暂存树一致（补证文档写入前）。根目录 debug macaron SHA-256 `c454542be9c5d9dc6ec954d469984c51732533a2d2f35611966d872670c6b50c`。环境和隔离条件同「有效历史」。

- 新基线按配置选择版本比较、发布日志和离线许可路径。未改配置任务逻辑。
- 在仓内隔离导出的拟合并树和根目录整合树分别执行 `pnpm run ci`，各退出 0，Rust 各 228 通过、0 失败、9 忽略、5 个零测试目标，TypeScript 各 32 通过含 Chromium。第 30、31 轮 Core 合成断言均复跑通过。分别按「有效历史」的 projects、local 宿主命令补测，CLI 各 5 通过及读回子进程各 1 通过，App Server 各 1 通过。
- 整合树另验配置切换。首次指定 `--test setup`，Cargo 无此目标，退出 101、零用例。改在 crates 执行 `cargo test --locked -p macaron-cli --test storage_config -- --ignored --test-threads=1`，1 通过。两个目标独立发布，切回时分别读回对应快照，首目标字节与原日志保持不变。
- 按「有效历史」真实宿主流程重建分页 Fork、Revert 和压缩标记样本，联合确认发布 2 条，跳过 0 条。断源后两次 turns、四次 items 均退出 0。原线程只有保留问答及标记轮，Fork 仍有两轮问答。「压缩归档样本」压缩包接入边界、真实媒体、原生恢复及 Linux、Windows 缺口不变。

<a id="evidence-bkp-02-02"></a>

## BKP-02-02 保留操作配对

合成命令与结果在序号 1 配对。多调用交错未验。见[合成命令一对与孤立输出，未覆盖多调用](#有效历史-2026-12-26)。

<a id="evidence-bkp-02-03"></a>

## BKP-02-03 保留来源时间

[Debug 条件](ENGINEERING-VERIFICATION.md#local-1231)下，[search::snapshot_search_timeline](../../../crates/macaron/tests/archive/search.rs)移除宿主和来源后从合成备份依次查询搜索结果、命中位置与轮次，读回来源时间 2026-12-19T23:59:58+00:00 和次日消息时间 2026-12-20T00:00:00Z。尚未在不同保存日重复备份同一来源。

<a id="evidence-bkp-02-04"></a>

## BKP-02-04 保留原始身份

[Debug 条件](ENGINEERING-VERIFICATION.md#local-1231)下，[effective_history_and_wire_scope](../../../crates/macaron-runtime/tests/domain/provider/capture.rs)连续两次采集名称均为 same name 的会话，按项目和线程 ID 核对 p 的 after-revert、second、zero 与 q 的 fork，未按名称合并。未核对最终归档的跨项目身份。

<a id="evidence-bkp-02-05"></a>

## BKP-02-05 会话覆盖

[Debug 条件](ENGINEERING-VERIFICATION.md#local-1231)下，[effective_history_and_wire_scope](../../../crates/macaron-runtime/tests/domain/provider/capture.rs)对照合成宿主清单，逐项核对 p 的活动项 after-revert、second、预授权状态不明项 zero 和 q 的归档项 fork，两次集合一致。未模拟宿主稳定漏项，未比对完整发布清单。

<a id="evidence-bkp-02-06"></a>

## BKP-02-06 轮次覆盖

### B01 采集复核 2026-12-24

#### 版本与验证条件

- 采集与关联（TEST-09、TEST-12、TEST-38）仅验证 Core 采集前置层。基线 `5391184`，被测提交 `eabe263c90677f535a8969ed6416ae8de9babe2a`，提交前相同[源码](../../../crates/macaron-adapters/src/provider/capture.rs)、[合成样本及断言](../../../crates/macaron-runtime/tests/domain/provider/capture.rs)与锁文件。F03 引用层结论沿用「F03 空附件」。
- Darwin arm64，rustc 1.99.1，Node.js 22.23.2，pnpm 12.15.0。独立临时 CODEX_HOME，Scripted 传输与 Memory，无真实项目或会话。
- 本机默认 codex-cli 0.161.0 低于 Provider 最低 0.179.0。以应用附带 codex-cli 0.180.0-alpha.5.1 的 `codex app-server generate-json-schema --experimental --out "$OUT"` 为依据，核对 v2 下 ProjectList、ThreadList、ThreadRead、ThreadTurnsList、ThreadItemsList 的 Params 和 Response。确认 projectId、10 个来源枚举、historyMode、itemsView 和带 turnId、item 的 ThreadListEntry。schema 只说明协议形状。
- 另以空临时目录同时设置 HOME 和 CODEX_HOME，清空其余环境，经该版本 app-server stdio 发送 initialize（experimentalApi 为 true）、initialized 和 project/list（limit 50）。响应 ID 0、1 无错误，项目 0 条，存在 nextCursor 字段。仅验证隔离空项目列表，未用真实线程验证采集或覆盖范围。Provider 自启仅适用于 Unix。

#### 执行与复跑

1. 根目录 `export CODEX_HOME="$(mktemp -d)"`，运行 `(cd crates && cargo test --locked -p macaron-core --test capture)`。开发中一次闭包参数推导失败 E0282，显式注明 bool 后通过。最终源码两次各 3 通过、0 失败。断言使用 Rust 测试框架，失败返回非零。
2. 根目录 `pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust`、`pnpm check:repo` 均退出 0。工作区 36 通过、0 失败（含专项），7 个目标各 0 项，owned_service 1 项忽略，由 TypeScript 生命周期用例另行启动。仓库检查 12 通过。
3. 每例重新构造内存响应及故障，进程退出释放。移除本轮临时目录和生成的 schema 后可从空目录复跑。

#### 逐项实测

| 场景 | 预期与独立对照 | 实测 |
|---|---|---|
| 采集与关联 正向 | 按 sample 的两页项目，p 活动两页、归档空，q 活动空、归档一条。另按已授权 ID 复核未列出的 zero。逐帧回读请求参数、游标及只读方法 | p 顺序为 after-revert、second、zero，轮数 1、0、0。zero 归档状态未知。q 为 fork，保留来源 ID 和 kept、branch 两轮。每个有效轮两页各一项，顺序 z、a，共 6 项，保留未知字段和同一合成图片引用 |
| 采集与关联 交叉核对 | 仅按 RPC 返回的有效轮次验证 Revert 与 Fork 样本，legacy 另取 includeTurns 全文，paginated 反向翻页还原顺序，重读项目和线程 | 两遍一致才返回。授权项目缺失或条目页提前结束、legacy 缺轮或内容变化、paginated 单向缺轮、项目或线程版本变化均返回缺口 |
| 采集与关联 反向 | 注入重复游标、重复线程、跨项目、错轮、延迟输出、未知来源、运行中状态和断连。禁用实验能力或分别令五种方法返回 -32601 | 均拒绝返回拼接结果。回读故障请求序列未向 protected 读线程或发送写请求。故障夹具独立读取 Memory 基线仍为 previous，采集接口无存储写入入口 |

#### 适用范围与缺口

项目清单按授权 ID 筛选，来源记录请求范围。未授权项目不展开。双向分页没有独立总数或事务快照，不能排除两遍一致漏项、未登记的零轮、宿主静默过滤来源或同版本并发变化。缺少实验项目列表时停止，不能据此判断删除。每种分页最多 10000 页，超限返回缺口。未验证真实 Revert、Fork、分页和媒体内容，未执行媒体复用、解压字节比对、继承位置、发布恢复或非 Unix 自启。产品验收仍受阻。

### B01 主线复验 2026-12-24

采集与关联 Core 采集前置层，合入主线 `a985530` 后被测提交 `26c06958ecf1ce2cc4ddece5ee7be9a946d4f264`。主线增加本机 Web 服务及锁文件依赖，采集源码和样本无变化。[B01 采集复核](#b01-采集复核-2026-12-24)的平台、工具链、样本、预期和限制沿用，原生空列表探测未重跑。

重新创建临时 CODEX_HOME，按「B01 采集复核」命令执行。专项两轮各 3 通过，活动与归档分类、已知零轮、3 轮 6 项原序及未知字段一致，故障均返回缺口，回读请求未展开受保护项目，Memory 基线仍为 previous。`pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust` 均退出 0，41 通过、0 失败、1 忽略，7 个零测试目标。`pnpm check:repo` 12 通过。仅合成前置层通过，真实历史、媒体复用、解压与继承位置仍受阻。

### B03 2026-12-24

#### 版本与验证条件

完整性检查，TEST-35，Core 主测。延续[空附件复验](#f03-空附件复验-2026-12-24)的格式 1 引用层结论，另测 `53cf05ad511872aec97620758a41376aa3e942cf` 的格式 2、编码 1。Darwin arm64，rustc 1.99.1，pnpm 12.15.0。每例新建 Memory，合成来源 t/r/s，无原生 RPC。以 [固定向量](../../../crates/macaron-core/src/snapshot/segments.rs) 和输入 Record 为独立预期。

#### 执行与复跑

导出空临时 CODEX_HOME，在 crates 依次运行 `cargo test --locked -p macaron-core --test segments` 和 `cargo test --locked -p macaron-core --test versions_a`，分别 4、1 项通过。根目录 `pnpm test:rust` 再跑，23 个目标合计 54 项通过，7 个零测试，0 失败，命令均退出 0。另过 `pnpm check:rust`。进程释放内存，rmdir 移除空目录。重跑使用新目录。

#### 逐项实测与独立读回

[segments 测试](../../../crates/macaron-core/tests/domain/snapshot/segments.rs)按以下预期断言，失败使测试非零退出。

| 完整性检查 对照 | 预期与实测一致 | 本层判定 |
|---|---|---|
| 256 字节目标、三条记录 | 三段，长文本独段。反向存入后直接按索引 get 并解析 JSON，序号 0～2、未知字段、数组、空值与缺失、媒体位置和引用均与输入相同。重复编码索引逐字节相同 | 通过 |
| 空历史、合段与换行边界 | 零段、一段，恰满一段时预算减一字节即两段。重复媒体位置 Asset(2,1) | 通过 |
| 16 组对照中的必需对象异常 | 截断和缺段 Segment(1)，交换和漏条目 Range(0/1)，替换段引用 Record(0)，丢 LF 为 Segment(0)，缺媒体 Asset(1,0) | 通过 |
| 索引异常 | 缺失、改字节、来源不符、未知父版和自引用均 Index，错误格式或编码 Version。全量模式拒绝任何基版字段 | 通过 |
| 查询对象有无 | 空查询对象存在时无降级，移除后报告段 0、1、2，完整记录相同 | 通过 |

每例复读保护对象字节、对象计数及存在的索引原字节，均未改变。只验证查询对象可取且摘要相符。尚未验证投影语义、真实媒体抽取、合法增量继承、发布、持久化基线和恢复目标，正式验收受阻。

### B03 投影复验 2026-12-24

完整性检查，TEST-35。开发审核发现[上一轮](#b03-2026-12-24)查询对象由测试补入，编码器没有随段生成问答索引，不能证明正常封存。改测 `7cd94b791e9640d705a864be6c1dfa0a39a93a5a`，沿用该轮平台、隔离、命令与清理方式。segments 5 项、versions_a 1 项通过，Rust 工作区复跑 55 项通过，23 个目标中 7 个零测试。check:rust 通过，check:repo 12 项通过，均退出 0。

[visible_messages](../../../crates/macaron-core/tests/domain/snapshot/segments.rs) 使用 750 字节目标，5 条合成记录分两段，逐组新建 Memory。对照结果如下。

| 断言 | 实测与预期 | 判定 |
|---|---|---|
| 可见顺序与时间 | 从对象键独立 get 并逐行解析，首段 3 行，用户文本不含图片，推理跳过，位置 2 的回复早于位置 0，重复回复仍存在。前 3 条投影时间界限分别为 20Z 与 20.100Z（同一分钟），纳入未知时间后两界均空 | 通过 |
| 工具与完整性 | 第二段纯工具，零字节对象存在，正常读回无降级。未识别事件的投影标为不完整 | 通过 |
| 降级隔离 | 分别漏存、同键改字节、改来源、改规则版本、换成空对象引用，均只降级段 0，5 条完整记录逐项一致 | 通过 |

保留原 16 组故障对照，查询有无改用明确的工具类型。仅覆盖单个 item 和采集条目封套，时间接受 UTC Z 字符串，其他表示为未知。真实历史的可见性、完整发布与恢复仍待验证，正式验收受阻。

### B03 主线复验 2026-12-24

完整性检查，TEST-35。整合主线 `7a690bc` 后核对 Core 注册保留 capture、local、risk、segments 与 versions_a，依赖锁不变。被测提交 `4b7ca78463454c0320ca54ea95e5d1740e84958f`。按[B03](#b03-2026-12-24)重跑[B03 投影复验](#b03-投影复验-2026-12-24)，Darwin arm64，Memory，临时空目录已移除。

segments 5 项、versions_a 1 项通过。pnpm test:rust 共 25 个目标、66 项通过，7 个零测试，0 失败。pnpm check:rust 与 pnpm check:repo 通过，仓库脚本 12 项，均退出 0。独立读回三段完整记录与三行问答，纯工具索引零字节，五种查询故障只降级段 0。16 组完整性对照仍按预期返回，保护对象和计数未变。主线新增风险扫描未接入分段路径，真实资源、业务发布与原生恢复仍受阻。

### LA06 内嵌媒体预览 2026-12-25

采集与关联 在 Linux x86_64、合成 M1 History 与 Memory 上补验。构建摘要、环境、四项用例、命令与 syscall 对照见[同轮记录](MED-01-VERIFICATION.md#la06-内嵌媒体预览-2026-12-25)。

正向按样本独立计算 SHA-256，预期 8 处引用对应 3 份内容。实测 5 处 PNG、2 处相同附件及 1 处空附件，长度和摘要均相符。反向改摘要首字节得到 DigestMismatch，外置依赖未触发路径读取、网络请求或落盘。本层通过。未验证真实采集串联、正式快照复用、未知字段及压缩来源还原、继承位置与服务预览，正式验收受阻。

<a id="evidence-bkp-02-07"></a>

## BKP-02-07 工具调用内容

调用条目与合成输入逐字节相符，扩展字段保留。见[合成命令一对与孤立输出，未覆盖多调用](#有效历史-2026-12-26)。

<a id="evidence-bkp-02-08"></a>

## BKP-02-08 工具执行结果

一对命令和结果、两条孤立输出按序读回，未生成问答行。见[合成命令一对与孤立输出，未覆盖多调用](#有效历史-2026-12-26)。

<a id="evidence-bkp-02-09"></a>

## BKP-02-09 原始关联

见[Fork 分页与来源复核](#有效历史-2026-12-26)。

<a id="evidence-bkp-02-10"></a>

## BKP-02-10 独立校验

[需求断言](../../10-requirements/REQ-BACKUP.md#bkp-02-10) · [TEST-35](../READINESS-BACKUP.md#test-35)

### 仓库选版开发验证 2026-12-31

根目录 pnpm 12.15.0 执行 check:rust、build:rust、test:rust 和 check:repo 均退出 0。Rust 默认汇总 299 通过、0 失败、176 忽略，8 组零测试。另有提交前搜索授权专项 1 通过。消息索引缺失或损坏时，[降级阅读对照](../../../crates/macaron/tests/archive.rs)要求 Verify 退出 1。

#### 版本与验证条件

- macOS arm64，Local，Codex 0.180.0。基线 d4d8e2f4314806e6162ecb5d3e3d23f1fecf2f28，十二个 Rust 文件的 git diff d4d8e2f4314806e6162ecb5d3e3d23f1fecf2f28 HEAD -- crates 输出 SHA-256 为 603262185eba56ef392a4529333acdc2c1404b9db53cb8a67fcf6216682641a4。生产新增 218 行，删除 11 行，测试新增 383 行，删除 7 行。
- 临时 CODEX_HOME、合成会话与独立存储。于 crates/ 运行以下 cargo test -p macaron 参数，后七条将 LA03_CODEX 指向官方原生程序。各 1 通过，0 失败，0 忽略。
  - --test archive verify_pinned_snapshot_without_restore
  - --test projects offline::two_versions -- --ignored --exact
  - --test projects single::single_pack_versions -- --ignored --exact
  - --test projects scope::selection::verify_ignores_unrelated_broken_manifest -- --ignored --exact
  - --test projects cross_project::both_devices -- --ignored --exact
  - --test projects cross_project::device_access::verify_device_batch -- --ignored --exact
  - --test projects scope::selection::verify_with_adjacent_reuse -- --ignored --exact
  - --test projects scope::archive::empty_archive -- --ignored --exact

#### 验证结果

| 场景与断言 | 主测层 | 预期 | 实测与独立读回 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| 旧版完整 | CLI | 不恢复即可验证选版 | 发布新版前留存旧版完好段。移除合成宿主，独立解析 3 条记录并核对序号、原段字节、阅读顺序。verify --snapshot 返回旧版 ID，重建记录数组的 JSON 字节数与 SHA-256 均吻合。项目和单线程限定成功，错选失败 | 通过 | [固定版本对照](../../../crates/macaron/tests/archive/offline.rs) |
| 单项损坏 | CLI | 旧版失败且新版仍完整 | 分别同长改字节、截尾、交换首末行、删除旧段，旧版退出 1 并返回指定 ID 和 complete=false，新版退出 0。补回后原回执一致。每次 Verify 前后隔离目录内文件路径及字节相同，覆盖仓库和合成线程 | 通过 | [故障注入](../../../crates/macaron/tests/archive/offline.rs) |
| 共享资源与清单 | CLI | 仅依赖损坏对象的版本失败 | 破坏共享图片，两版均带各自 ID 返回 complete=false，无图第三版通过。单独破坏旧清单，无法确认成员授权，退出 1 且不返回 data，新版仍通过。各次前后文件不变，分别补回后原回执一致 | 通过 | [逐项破坏](../../../crates/macaron/tests/archive/offline.rs) |
| 跨项目清单隔离 | CLI | 另一项目最新清单损坏不阻断目标旧版 | 正式配置发布 A 的旧版，再批量发布 A、B。授权 A 后仅损坏 B 最新清单。255319f 两次退出 1，回溯定位到注入后首次 Verify。修复后带或不带项目参数均退出 0，完整回执与故障前相同，含旧版 ID、线程、64 位十六进制摘要及 complete=true。错选 B 与普通 thread read 仍退出 1。故障态及补回后分别比对仓库路径和字节，均不变 | 通过 | [跨项目反例](../../../crates/macaron/tests/project/selection.rs) |
| 设备目录隔离与唯一归属 | CLI | 无关设备坏目录不阻断唯一可验证版本，拒绝无归属或多归属版本 | macOS 隔离设备身份 A、B 均授权，保留 B 引用并破坏目录对象。0e5ccd6 两次在校验 A 时退出 1。修复后 A 的 ID、摘要与完整回执均与注入前一致，B 退出 1 且无 data。普通固定阅读 A 成功，全源检索拒绝。补回后 B 回执一致，撤权后 B 拒绝、A 仍通过。授权 C 发布与 A 同 ID 的版本，Verify 拒绝且无 data。故障、补回、冲突三处均比对仓库文件字节不变 | 通过 | [设备隔离](../../../crates/macaron/tests/query/cross_project/device_access.rs) |
| 批次对象隔离 | CLI | 保留所选版本的发布证明校验 | 7b900c2 下仅损坏本机批次对象，另一授权设备的版本退出 1，同机早于该批次的旧版也在独立反例中退出 1。修复后两个对照均返回与故障前相同的完整回执，本批次发布的目标退出 1 且无 data。补回后原回执一致，故障前后及补回后分别核实仓库字节不变 | 通过 | [跨设备](../../../crates/macaron/tests/query/cross_project/device_access.rs) · [同设备](../../../crates/macaron/tests/project/selection.rs) |
| 相邻表示复用 | CLI | 无关历史清单损坏不影响目标旧版，目标归属不明拒绝 | 先发布 mask 再发布 original，仅更新具名项目，下一批复用 Default 的 mask。2102ba1 下损坏 Default 旧清单使具名项目旧版退出 1。修复后返回与完好时相同的完整回执。单独损坏具名项目最新清单则退出 1 且无 data。两次普通阅读均拒绝，分别补回后复验成功，各次仓库路径和字节不变 | 通过 | [相邻表示对照](../../../crates/macaron/tests/project/selection.rs) |
| 后续批次复用所选版本 | CLI | 已过时的相邻原文版不影响旧遮盖版，缺最新归属证据则拒绝 | 在前述复用后再更新 Default，生成新遮盖版 N。11195c9 下仅损坏 Default 旧原文清单 O，校验其旧遮盖版 M 退出 1。修复后返回 M 原完整回执。仅损坏 N 则拒绝且无 data。两种情况下普通阅读仍拒绝，每次核对仓库字节不变，分别补回后回执一致 | 通过 | [复用与最新归属](../../../crates/macaron/tests/project/selection.rs) |
| 已发布的零成员版本 | CLI | 已授权且无跳过项的空快照可核实，指定不存在的线程仍拒绝 | [PR #148 P2](https://github.com/thundax-lyp/macaron/pull/148#discussion_r5107154950) 在 e29a002 复现，迁出最后一个成员后 Verify 预期 0 实得 1。修复后具名项目的迁出、归档、取消归档三个版本逐次返回所选 ID、complete=true、results=[]，指定已迁出线程均退出 1。仓库路径与文件字节不变。Verify 不调用恢复，原用例另有恢复预演对照 | 通过 | [空快照](../../../crates/macaron/tests/project/archive.rs) |
| 授权和分派 | CLI | 只读且撤权后拒绝，独立包行为不变 | 正式配置依次选旧、新、旧，版本和线程吻合，仓库不变。撤权后退出 1 且无结果。verify --source 通过完好包并拒绝损坏包 | 通过 | [授权](../../../crates/macaron/tests/projects/offline.rs) · [独立包](../../../crates/macaron/tests/backup/package.rs) |

首轮静态自审 fdd6ce6 指出通用错误无法表达已授权版本的失败结论，缺共享图片和清单证据。本轮已补回执和断言并复验。独立包用例复验时在 sync --thread 预期 2 实得 126，单独原命令复跑 1 通过，原因未定位。跨项目和跨设备修复后分别重跑通过。批次反例初版两端重复配置后无法取得备份确认，未进入故障断言，改用正式 CLI 批次与独立合成设备发布的对照版本。Verify 继续校验目录内所有批次记录、发布指定版本的外部批次对象、可读清单间的归属冲突、目标项目最新清单与指定版本，未放宽普通查询。

初次直接比较阅读输出与归档字节失败。阅读会隐藏命令路径，改用完好段作为完整字节对照，阅读仅核对顺序。限当前授权视图，未执行本项正式验收，不据此判定恢复资格、其他平台或相邻损坏定位需求。

以下 F03 限 Core 对照，保留历史证据。

### F03 2026-12-24

#### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | 完整性检查，TEST-35，Core 引用层，验收矩阵基线 cc572aa3 |
| 被测交付物 | 473cd32ed02475ea3d5e758a9e905975a14e25b8，提交前相同源码与锁文件，[实现](../../../crates/macaron-core/src/snapshot/objects.rs)与[测试](../../../crates/macaron-core/tests/domain/snapshot/objects.rs) |
| 环境 | Darwin arm64，rustc 1.99.1，sha2 0.10.9，Node.js 22.23.2，pnpm 12.15.0 |
| 隔离与样本 | 临时独立 CODEX_HOME，无原生接入。每例新建 Memory。数据集 d、设备 a、快照 s、项目 p、会话 t、修订 r，记录 0 和 1 各一段，各有一份 Message Index，记录 0 引用一份合成媒体 |
| 独立对照 | 以 Node.js crypto 从叶到根独立重建紧凑 JSON 字节，根 SHA-256 为 13c4af6c152b1cd2a3957b67b2197e21d194763ee1500755dacd86dea1665c79。旧快照 previous 引用空项目 q |

#### 执行与复跑

1. 在仓库根目录以 mktemp -d 创建临时目录并导出为 CODEX_HOME。运行 `cd crates && cargo test --locked -p macaron-core --test objects`，回到根目录。首次校准预期摘要占位值 PIN 时 2 通过、1 失败，退出 101。独立核对后固定摘要，3 项两轮通过。增加跨项目对照后最终版本两轮均为 4 通过、0 失败，退出 0。
2. 根目录运行 `pnpm check:repo`（12 通过）、`pnpm check:rust`、`pnpm build:rust` 和 `pnpm test:rust`（27 通过，5 个测试目标各 0 项），均退出 0。专项已计入工作区总数。
3. 进程退出即释放内存对象，移除空临时目录。复跑重新创建临时目录并执行上述命令。

#### 逐项实测

| 完整性检查 断言 | 预期 | 实测与用例 |
|---|---|---|
| 固定版本 | 引用及编码稳定 | fixed_vector_round_trip 根摘要一致，解码再编码逐字节相同，重复报告相同且无异常。错绑快照被阻止，翻转根摘要末字节定位 Manifest 缺失 |
| 缺段、截断、同长篡改 | 定位损坏段及原因 | damage_blocks_progress 分别报告 Segment(1) 的 Missing、Length、Digest |
| 调序 | 重算父摘要仍阻止 | 反转两段后重新封存索引及清单，首个异常为 Segment(0) Structure |
| 删除媒体、篡改 History Index | 定位依赖 | 分别为记录 0 资源槽 0 Missing、History Digest |
| 仅缺查询索引 | 原文引用仍完整 | query_loss_only_degrades_search 仅报告 Messages(1) Missing |
| 多项目同时异常 | 保留各自异常 | independent_project_failure_does_not_hide_query_warning 同时报告 broken 项目清单解码失败与 p 查询索引缺失，整体阻止推进 |

#### 写入与恢复读回

六种损坏各自重复校验，报告一致并定位 p、t、r。测试仅在引用完整时尝试条件更新。逐例经 read_ref 独立核对 device、baseline、unselected，三者版本均保持 1，键不变，再经 get 读回旧清单字节与预存对照一致。模拟发布和基线更新均为 0。baseline 是内存替身，未执行真实基线持久化、后端写入、资源采集或原生恢复。该结果仅证明合成引用层的行为。

### F03 集成复验 2026-12-24

完整性检查（TEST-35）在 `1db40dbd275044f277bf83e35d431ebc094080d7` 对应的合并树上复跑。整合 main `c6a8803` 时 Cargo.lock 冲突，以主线锁文件离线补入摘要依赖，保留 CLI 的 chrono。Core 源码和用例与[F03](#f03-2026-12-24)相同，沿用其环境、隔离、样本、独立对照与命令。

| 断言 | 实测 |
|---|---|
| 固定向量与重复校验 | 专项连续两轮各 4 项通过，0 失败。根摘要和编码稳定，版本错绑与摘要变化均被识别 |
| 六类损坏和保护状态 | 对象、原因及影响范围与首轮相同。测试调用方根据 references_intact 控制模拟发布和基线更新，均为 0 次。逐例独立读回三个引用及旧清单，全部未变 |
| 查询降级与项目隔离 | 单缺 Message Index 仅告警。独立项目清单异常与查询告警均保留 |
| 回归 | pnpm check:repo、check:rust、build:rust、test:rust 均退出 0。Rust 30 项通过、0 失败，7 个目标各 0 项 |

格式 1 仅描述合成全量快照。版本、清单、History Index 和段使用 serde_json 紧凑 JSON，媒体与消息索引按实际字节检查，未验证正式 JSONL 语义、基版继承、覆盖范围、设备名称、真实资源接入或正式发布与恢复入口。Core 校验只读，未证明生产调用方已拦截写入。正式验收仍受阻。

### F03 主线复验 2026-12-24

完整性检查（TEST-35）被测提交 `85f722e601752041ee7cecbea16f045ff8f315ac` 已整合主线 `9bcc646`。App 生命周期变更未修改 Core、样本及 Cargo.lock。沿用[F03](#f03-2026-12-24)环境、独立摘要及隔离清理步骤，适用[集成复验](#f03-集成复验-2026-12-24)的格式限制。

在 crates 下连续两次运行 `cargo test --locked -p macaron-core --test objects`，各 4 通过、0 失败。固定版本往返及重复报告一致，错绑和外部摘要变化被识别。缺段、截断、反序、缺媒体、索引篡改、同长段损坏逐项定位到首轮预期对象。测试调用方根据报告控制模拟发布和基线更新，两者均 0 次。逐例读回三个引用均为版本 1，旧清单字节未变。仅缺查询索引时给出单项告警，另有独立项目损坏时同时报告并阻止推进。

回根目录运行 `pnpm check:repo`（12/12）、`pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust`（32 通过、0 失败、7 个零测试目标、辅助入口 1 项忽略），均退出 0。仅合成 JSON 全量引用层通过，真实资源、发布入口与恢复写入尚未接入，正式验收受阻。

### F03 空附件复验 2026-12-24

完整性检查（TEST-35）追加[审阅意见](https://github.com/thundax-lyp/macaron/pull/12#discussion_r5041633259)中的零字节附件。沿用[主线复验](#f03-主线复验-2026-12-24)的隔离环境、命令、原始对照和范围限制。旧版 `3187d21` 加新用例后，专项 3 通过、2 失败。合法空附件和缺失空附件均误报 Structure。修复版本 `7e66f0dcae04eb45a22d1fc671f57697ea98deec` 保留位置检查，统一读取并核对长度与摘要，锁文件未变。

| 样本与预期 | 实测 |
|---|---|
| present_empty_attachment_is_intact 存入空字节，引用应有效 | 报告 0 项异常 |
| damage_blocks_progress 保留空对象引用，分别不写对象或在对应键存入一个字节，应阻止推进 | 记录 0 资源槽 0 分别报告 Storage(Missing)、Length。连同原六组共八组，逐例重复报告一致，模拟发布和基线更新均 0 次，三个引用版本均为 1，旧清单读回一致 |

专项两轮各 5/5，固定向量、跨项目异常及查询降级结果不变。仓库检查 12/12，Rust 检查和构建成功，工作区测试 33 通过、0 失败、7 个零测试目标、1 项忽略。仅 Core 合成引用层通过，未测正式发布与恢复。

<a id="evidence-bkp-02-11"></a>

## BKP-02-11 拒绝损坏历史

见[独立包版本、依赖和拒绝样本](SEL-02-VERIFICATION.md#逐项实测)。

<a id="evidence-bkp-02-12"></a>

## BKP-02-12 枚举不全

### LA09 配置整合 2026-12-25

完整性检查，沿用第 12、13 轮样本。索引缺失或截断时仍读回 first 并提示降级，再损坏必需段则拒读。missing_or_truncated_segment_with_intact_index 合并两个测试入口，分别重建独立快照、先正常读回，再单独删除或截断必需段。两次索引字节不变，拒读与未知版本响应一致，读取未改文件。共享附件损坏时目录、正文、附件与旧游标均拒绝。Linux 本层通过，原生完整性与恢复仍待验证。本轮共用[构建、隔离、命令和计数](QRY-04-VERIFICATION.md#la09-配置隔离-2026-12-25)。

### LA05 2026-12-25

采集与关联，基线 e60abf8，代码与测试树 743879b0616dda431d9d24bf508c3d0a79657e25。macOS 26.5.1 arm64，pnpm 12.15.0。官方 0.180.0-alpha.5.1 stdio 实验接口。独立临时 HOME、CODEX_HOME、Local 目标与两个同名合成项目，回环服务提供合成模型回答。

从 crates/ 运行 `LA03_CODEX=<应用内绝对路径> cargo test -p macaron-cli --test projects bind_local -- --ignored`，1 通过。每次创建新目录，setup 确认后从 project list 选择 A，project bind 确认并重读 setup，thread/start、thread/inject_items、turn/start 后执行 backup --project <sync-id> --dry-run --json。对照目标目录快照未变，未生成旧配置。成功后清理样本。`cargo test -p macaron-core --test capture` 8 通过。

实机独立 thread/read 各一轮，A 预览 1 问、1 答、2 条目，归档后仍一轮。受控 Provider 保留未来轮次字段、工具条目和分页包装字段。列表、轮次和条目五处缺游标均拒绝，提前终止条目页返回 MissingHistory。未验证真实工具执行。 稳定漏枚举、附件、写前复核与发布未覆盖。本层断言通过，正式验收受阻。工程结果及探索失败见下文。

探索时未设 LA03_CODEX，两个实机测试均在启动前失败，设定后基线两项通过。初版两次因无搜索词使用 includeAttachedThreads 导致 thread/list 返回 -32600。去掉该参数后仅注入的两线程按 ID 可读但轮次均为 0，选中项目活动及归档共返回 0，预览未宣称完整。改用回环模型完成真实轮次后才验证非空路径。未核实附属线程及稳定遗漏，报告固定 enumeration=unknown、complete=false。逐页复核无法消除两次 RPC 之间的竞态。

根目录 pnpm check:rust、pnpm build:rust、pnpm check:repo 通过，pnpm run test:rust 172 通过、0 失败、3 忽略、6 个零测试目标。单独实机测试不计入该总数。

### LA05 分页复验 2026-12-25

采集与关联，沿用上轮 macOS 与隔离样本。f11efa1 加入 invalid_first_page_is_the_last_request，运行失败 1 项。保留首个异常页的有效后续游标，期望请求止于本页。修复后代码与测试树 fa10a5aa744a3a6c1c5dc55586e46bfc65b0bf81，在 crates/ 执行 `cargo test -p macaron-core --test capture` 9 通过。核对受控请求方法和总帧数，轮次非完整视图停于首个 thread/turns/list，含握手 15 帧降至 12 帧。异轮、条目不符和延迟输出均停于首个 thread/items/list，分别从 18 帧降至 15 帧，未再请求下一页。按上轮命令复跑官方 bind_local 1 通过，A 活动和归档各一轮，目标快照不变。正式验收仍受阻，原缺口保留。

根目录 pnpm check:rust、pnpm build:rust、pnpm check:repo 通过，pnpm run test:rust 173 通过、0 失败、3 忽略、6 个零测试目标。

### LA08 Linux 列表整合 2026-12-25

完整性检查，E 回传 eced720 实测。截去必需段首字节后退出 1，无确认项，存储逐字节不变。 本轮指定断言通过，Linux 官方宿主未验证，不能覆盖后续返修，正式验收受阻。

[历史轮次环境、命令、样本、计数和读回摘要](BKP-01-VERIFICATION.md#la08-linux-列表整合-2026-12-25)。

<a id="evidence-bkp-02-13"></a>

## BKP-02-13 单项读取失败

[部分发布读回](BKP-01-VERIFICATION.md#local-rpc-v1-2026-12-25)中一项缺少本地图片读取许可，独立项仍发布，Batch 读回同一版本及 skipped=1。未覆盖所有正文读取故障。

<a id="evidence-bkp-02-14"></a>

## BKP-02-14 缺失字段

无调用依据的两个输出按原序保留，未覆盖全部缺字段组合。见[合成命令一对与孤立输出，未覆盖多调用](#有效历史-2026-12-26)。

<a id="evidence-bkp-02-15"></a>

## BKP-02-15 定位损坏

[需求断言](../../10-requirements/REQ-BACKUP.md#bkp-02-15) · [分册状态](../READINESS-BACKUP.md#bkp-02-15) · [TEST-35](../READINESS-BACKUP.md#test-35)

### 仓库损坏定位开发验证 2026-12-31

#### 验证条件

- macOS arm64，Local，pnpm 12.15.0，Rust 1.99.1。基线 39ef7fdccd1829172fba3f36b3bd58df395e4a8f，`git diff 39ef7fdccd1829172fba3f36b3bd58df395e4a8f HEAD -- crates | shasum -a 256` 为 e4a098686c86cf810dd6aec35912c869bc534a357097057dd177f26d3f3f27ef。生产 +186/-40，测试 +319/-3。测试比估算多 9 行，覆盖纯文本无图片许可和同源版本区分。
- 临时 CODEX_HOME、独立目录及合成 RPC 会话。先发布 a、b、c，移除宿主，从格式 2 索引按摘要读取段并解析首条记录，独立确认 a、b 引用同一图片，c 无附件。以 `macaron verify --snapshot <id> --json` 检查。每次调用前后对照目录内文件路径与字节。
- 在 crates/ 运行 `cargo test --locked -p macaron --test archive damage::`，5 项通过。按[仓库选版命令](#evidence-bkp-02-10)逐条加 `--locked` 复跑 8 项，LA03_CODEX 指向 Codex 0.180.0 原生程序。8 项通过，两组均 0 失败、0 忽略。早期两次构建重叠时 4 项在启动 CLI 时报 `Malformed Mach-o file`，后续串行复跑通过。
- 同目录执行 `cargo test --locked -p macaron-core --test domain snapshot::segments::fixed_vector_and_independent_read -- --exact` 和 `cargo test --locked -p macaron --test projects media::verify_repaired_media_then_restore -- --ignored --exact`，各 1 通过，0 失败、0 忽略。初次尝试在遮盖备份使用仅原文支持的 --allow-image，media_roundtrip 启动备份时退出 2。保留原用例，另用两个携带相同内嵌 PNG 的合成会话验证。来源与目标使用独立临时主目录、Codex 0.180.0 和回环 Responses 服务。
- 根目录 pnpm check:rust、build:rust、test:rust、check:repo 均退出 0。Rust 工作区 301 通过、0 失败、181 忽略，8 组零测试。另有提交前搜索授权专项 1 项通过。

#### 验证结果

| 场景与断言 | 主测层 | 预期 | 实测与独立读回 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| 删除共享图片 | CLI | 只列可信引用 | 退出 1，data.impact.issues 两条 dependency，摘要和 a、b 与预置表逐项一致，unknown=false。限定 b 只报 b，限定 c 退出 0。补回图片后完整回执与故障前相同 | 通过 | [引用对照](../../../crates/macaron/tests/archive/damage.rs) |
| 正文、历史索引与回执 | CLI | 只报受损分支，子引用未知 | 分别破坏 a 的段、历史索引、回执，依次只报 a 的 body、historyIndex、receipt 和对应摘要，unknown=true。共享图片缺失时再损坏 a 段，仍报告 b 的依赖，未推断 a 的依赖。逐项还原后重验与对应初态一致 | 通过 | [组合与单损](../../../crates/macaron/tests/archive/damage.rs) |
| 消息索引 | CLI | 不误报正文丢失 | 单损仅报 a 的 messageIndex，unknown=false，补回后重验一致。另测删除和截短，降级阅读仍可读回原答复 | 通过 | [单损与补回](../../../crates/macaron/tests/archive/damage.rs)及[降级对照](../../../crates/macaron/tests/archive.rs) |
| 纯文本会话无图片许可 | CLI | 保留可信定位，未授权图片不外泄 | 仅 a、b 有图片许可。分别破坏 c 的正文、历史索引和回执，均仅列 c 和对应摘要，未知子引用单列。逐次补回后同版回执一致。c 正文与共享图同时受损时列三项，补回正文后仅报 a、b。撤去图片许可后，无论图片完好或缺失，整版响应均与错选项目相同且无 data | 通过 | [许可对照](../../../crates/macaron/tests/archive/damage.rs) |
| 坏清单和授权拒绝 | CLI | 不泄露成员或存在性 | 破坏清单后整版及指定 a 均退出 1，仅提示影响范围未知，无 data，响应与错选项目、会话授权不全、缺图许可一致。还原后回执一致 | 通过 | [拒绝对照](../../../crates/macaron/tests/archive/damage.rs) |
| 完好索引与不完整投影 | Core | 保留降级且不误诊对象损坏 | 含未知事件的三段写齐消息对象后仍降级，三个问题均为 IncompleteProjection。输出层将其单列为 incompleteProjection，不附损坏摘要 | 通过 | [固定向量](../../../crates/macaron-core/tests/domain/snapshot/segments.rs)及[诊断映射](../../../crates/macaron-runtime/src/repository/verification.rs) |
| 补回共享图片后独立恢复 | CLI 与官方 RPC | Verify 保持只读，恢复后正文和图片一致 | 同一对源会话分别发布获准离线读取的遮盖版与可恢复原文版。破坏 PNG 后 Verify 在遮盖版仅报两个源会话的 dependency，补回后重验回执一致，两次仓库路径及字节均不变。断开源宿主，另在目标执行 restore --snapshot 指定原文版，逐会话确认并得到两个不同目标。重启后经 thread/resume 和 turn/start 续聊，回环请求依次含本会话原提问、原回答和新提问，图片 data URL 与源 PNG 一致，无对方提问 | 通过 | [恢复与目标读回](../../../crates/macaron/tests/restore/media.rs) |
| 选版回归 | CLI | 只读并保留隔离 | 旧版、合法零成员、跨项目、设备归属和批次对照均保持原断言 | 通过 | [八项对照](#evidence-bkp-02-10) |

版本边界见[选版授权](../../../crates/macaron-runtime/src/query/offline/mod.rs)和[原文恢复条件](../../../crates/macaron-runtime/src/restore/content.rs)。单损样本逐类补回后对原 snapshotId 重跑 Verify。隔离恢复对照中，Verify 返回的 snapshotId 等于 mask 发布 ID，restore 使用同源 original 发布 ID，测试断言两者不同。遮盖版不能原生恢复，未对遮盖版执行恢复，也未逐类注入原文版故障。仅判定 macOS Local 仓库选版开发验证。未做跨平台、其他存储或正式验收。格式 1 的记录和槽位校验见[共用对照](#evidence-bkp-02-10)。

### LA09 必需段独立故障 2026-12-25

#### 版本与验证条件

完整性检查 / TEST-35，Linux x86_64，Rust 1.99.1，pnpm 12.15.0。原 [LA09 组合故障](QRY-01-VERIFICATION.md#la09-完整性检查)先损坏消息索引。本轮在 31e7893 合入 875bec1 后的 f94f075 上仅修改 [CLI 测试](../../../crates/macaron/tests/archive.rs)，最终 crates Git 树为 `54602a6aa8565221461ab29a708574150c40595a`。沿用[合成样本与预置许可](QRY-01-VERIFICATION.md#la09-linux-离线读取-2026-12-25)，每例独立临时 HOME、CODEX_HOME、设备和明文 Local，默认遮盖。

#### 执行与复跑

根目录设置临时 CODEX_HOME、CARGO_NET_OFFLINE=true、CARGO_BUILD_JOBS=2、RUST_TEST_THREADS=2。整合后及最终版各执行 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust`，均退出 0，分别 146、148 项通过，0 失败。各忽略 owned_service 1 项，由 TypeScript 生命周期用例驱动。App Server 库、CLI 库与二进制单元目标、Linux 下 setup 及三包文档测试共 7 个零测试目标。新增两例后和加强拒绝输出检查后分别运行 `unshare -Urn pnpm run test:rust --test archive --test backup`，各 CLI 10、Core 16 项通过，0 失败，已计入最终工作区用例范围。

#### 逐项实测与独立读回

两例各执行一次 `backup --project sync --json`，退出 0。移走来源目录、删除合成程序，按封存引用定位第 0 段与消息索引。另启进程执行 `thread read a --snapshot <id> --json`，并在注入前取得未知版本错误对照。

| 完整性检查 方向与样本 | 预期 | 实测与判定 |
|---|---|---|
| 正向，两份独立快照 | 正文可读且无降级 | 各退出 0，回答 first，degradedMessageIndexParts=[]，通过 |
| 反向，missing_segment_with_intact_index | 仅删除必需段即拒读 | 删除后索引字节相同，退出 1，完整 JSON 等于未知版本，无 data、标题或回答，stderr 为空，通过 |
| 反向，truncated_segment_with_intact_index | 仅截去必需段末字节即拒读 | 截断后索引字节相同，退出 1，错误和输出保护同上，通过 |
| 正反对照，degraded_index、corrupt_index_and_segment | 仅消息索引故障降级，追加段故障拒绝 | 删除或改坏索引后终端提示降级，JSON 返回 [0] 和 first，再破坏段后退出 1，通过 |

每次独立段故障注入后、拒读前后递归比较隔离目录的文件路径和字节，发布引用、身份和索引均不变，未补写段。用例结束回收目录。仅补证 CLI 读取，未验证真实来源、正式配置、恢复及基线推进，正式验收仍受阻。

### LA09 读取整合复验 2026-12-25

完整性检查 / TEST-35，共用[构建、命令和计数](QRY-04-VERIFICATION.md#la09-独立撤销线程授权-2026-12-25)。合入 3534608 后按[LA09 必需段独立故障](#la09-必需段独立故障-2026-12-25)复跑。四个独立 CLI 用例共用对象定位，损坏统一截去末字节。消息索引缺失或截断均提示降级至 [0]，仍读回 first。索引完好或已降级时，必需段缺失或截断均退出 1，与未知版本一致，读前后文件不变。Core 改坏共享图片后目录、正文、附件、续页均拒绝。Linux 读取子集通过，真实资源和恢复仍待验证。

<a id="evidence-bkp-02-16"></a>

## BKP-02-16 校验只读

[Release 条件](ENGINEERING-VERIFICATION.md#local-1231)下，[single::single_pack_versions](../../../crates/macaron/tests/backup/package.rs)以两种顺序校验早晚两版。每次报告只覆盖预期 ID 和一个资源，摘要与独立计算一致。包字节、原生列表、读回内容与附件、目标状态和存储均未改变。仅覆盖独立包。

仓库选版的只读证据见 [BKP-02-10 TEST-35](#evidence-bkp-02-10)。2026-12-31 在 `6756434ccbc1fa74b97cc9c8f0726750af65943a` 上沿用该节 macOS Local 隔离条件，从 `crates/` 复跑 `cargo test -p macaron --test archive offline::verify_pinned_snapshot_without_restore -- --exact`，退出 0，1 通过、0 失败、0 忽略、29 过滤。完好与损坏场景每次 Verify 前后，仓库对象、分支引用及合成线程所在隔离目录的文件路径与字节均一致。仓库入口尚未逐次通过官方 RPC 对照原生线程集合，BKP-02-16 保留部分实现、已有实测，正式验收未判定。
