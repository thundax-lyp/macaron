# QRY-04 获准返回的历史内容验证证据

[需求](../../10-requirements/REQ-QUERY.md#req-qry-04) · [分册](../READINESS-QUERY.md#qry-04) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-qry-04-01"></a>

## QRY-04-01 授予本机阅读

相关对照见[项目阅读许可](QRY-03-VERIFICATION.md#双项目断源与撤权-2026-12-28)。

### LA09 2026-12-25

[构建、隔离样本、命令与计数](QRY-01-VERIFICATION.md#la09-linux-离线读取-2026-12-25)和[QRY-04-01 正反断言](QRY-01-VERIFICATION.md#la09-阅读范围)共用同一轮。仅预置授权和合成来源。跨项目、撤权与未知版本不返回数据，旧句柄、附件和续页复查失败，未验证 RPC 和模型入口。

### LA09 主线复验 2026-12-25

阅读范围，合入 875bec1 后按[原授权对照](QRY-01-VERIFICATION.md#la09-阅读范围)复跑，授权内旧版续页保持 first，跨项目与撤权后 CLI 退出 1，无 data，stderr 为空。Core 旧句柄、附件、续页及列举中撤权均拒绝，Linux 本层通过。[构建与执行记录](BKP-02-VERIFICATION.md#la09-必需段独立故障-2026-12-25)共用同一轮。正式配置、RPC 和模型独立授权仍待验证。

### LA09 独立撤销线程授权 2026-12-25

阅读范围 / TEST-27、TEST-28，Linux x86_64 Core 与 CLI 补证。[LA09 主线复验](#la09-主线复验-2026-12-25)的 CLI 样本撤销线程时同时清空图片许可，无法单独证明线程撤权。本轮在 3a0d4d9 与主线 3534608 的整合提交 0e20834 上仅调整测试，最终 crates Git 树为 `62a06c711a237053ebef9d2ea3dc4312455b4b5e`。Rust 1.99.1、pnpm 12.15.0。沿用[合成 stdio 与预置许可](QRY-01-VERIFICATION.md#la09-linux-离线读取-2026-12-25)，每例独立临时 HOME、CODEX_HOME、设备和明文 Local，默认遮盖，退出时回收样本。

#### 逐项实测

| 方向 | 预期与操作 | 实测及判定 |
|---|---|---|
| 正向 | [offline_denials_are_indistinguishable](../../../crates/macaron/tests/archive.rs) 发布 a、b 两个无附件线程，inlineImages 始终为空。移走来源，替换合成程序为启动标记脚本。新进程按发布回执的 snapshotId 读取 a | backup 和 thread read 均退出 0，第三条事件回答 first，所有记录 assets 均为空。读前后文件名与字节相同，通过 |
| 反向 | 以授权内 a 读取 unknown 作为对照。仅将 threads 从 [a,b] 改为 [b]，再读同一版 a | 两次均退出 1，JSON 完全相同，无 data、标题、回答或计数，stderr 空。撤权后同版 b 仍退出 0。配置修改后取基准，每次读后文件均不变，无启动标记，来源未重建，通过 |
| 反向 | 恢复线程许可后置空身份目录。带图片样本在 protection 中断源并确认可读，再分别更改 nativeProject、syncId 或图片许可 | 各次拒绝与相应未知版本一致，文件不变，未新增身份，通过 |
| 反向 | [Core](../../../crates/macaron-runtime/tests/backup.rs) 重查目录、旧句柄、附件及续页 | published_handles_recheck_policy_and_shared_assets 复用两版样本，保留原 published_rechecks_during_read_and_on_resume 的读取中撤权及损坏附件断言。撤权后均拒绝，读取中第四次复查拒绝，目录并发变化仍拒绝，通过 |

#### 执行与限制

根目录设置独立临时 CODEX_HOME、CARGO_NET_OFFLINE=true、CARGO_BUILD_JOBS=2、RUST_TEST_THREADS=2。执行 `unshare -Urn pnpm run test:rust --test archive offline_denials_are_indistinguishable`。首轮配置列出 a、b，来源仅提供 a，备份提示断言失败 1 项，退出 101。来源补齐 b 后及复用配置函数后各通过 1 项。

整合提交、配置复用后、最终补充 protection 断源正向对照后三轮均执行 `pnpm check:rust`、`pnpm build:rust`、`unshare -Urn pnpm run test:rust --test archive --test backup --test projects`、`pnpm run test:rust`，均退出 0。三轮断网 archive 各 10 项通过，backup 分别 21、20、20 项通过，含 #39 五项 local_review 复核。合并上述两项 Core 用例后总数减少 1。工作区含专项分别 155、154、154 项通过，均 0 失败、2 忽略（owned_service、official_projects）。projects 仅有忽略项。App Server 库、CLI 库和二进制、macOS setup 及三个文档测试目标各 0 项。

#36 入口与 thread read 分开分派。本线未配置 LA03_CODEX，断网 `unshare -Urn codex --version` 返回 Mac VPN tunnel unavailable，退出 1，未运行真实宿主。配置复用后用本轮相同生产构建，在隔离 HOME、CODEX_HOME 和断网环境下执行 `crates/target/debug/macaron project list --json --limit 1`，PATH 前置不可执行文件，后置合成 stdio，连续两次 project/list 返回同一个项目。普通及加 --non-interactive 均退出 0，仅返回 p、same、根 /a/same 和空计数，无私有字段。加 --source archive 退出 1，无 data。仅验证 CLI 分派。正式配置、RPC 主测、真实宿主、跨用户和模型独立授权仍待验证，正式验收受阻。

### LA09 配置隔离 2026-12-25

阅读范围，Linux x86_64 单项目明文 Local。54ef57f 整合 988ea7a 后，最终 crates 树为 a4cf94b1d8d4b72640b63eabf52d9c7b3698cdb6。rustc 1.99.1、pnpm 12.15.0。根目录设独立临时 CODEX_HOME、CARGO_NET_OFFLINE=true、CARGO_BUILD_JOBS=2、RUST_TEST_THREADS=2。复跑由[归档用例](../../../crates/macaron/tests/archive.rs)新建和回收私有 HOME、合成来源和存储。

沿用「LA09 独立撤销线程授权」无附件双线程。备份退出 0，移走来源、替换合成程序，独立进程按回执读取 a 得 first。保留有效 local.json，新增权限 0600 的 setup.json，仅含 version=2 和 bound=false。预期拒绝该已知版本。仅拼接入口时运行 `unshare -Urn pnpm run test:rust --test archive offline_denials_are_indistinguishable`，标题或正文保护断言失败 1 项，退出 101。改为持锁确认 setup.json 不存在后才允许旧授权，同命令 1 项通过。最终专项中该请求退出 1，完整 JSON 与未知版本一致，无 data，stderr 为空，目录文件名和字节不变。移除新配置后只撤销 a，a 仍拒读，b 可读。空身份目录未创建身份，启动标记未出现。跨项目、图片撤权、旧句柄和续页拒绝均通过。

`pnpm check:rust`、`pnpm build:rust`、`unshare -Urn pnpm run test:rust --test archive --test backup --test setup` 均退出 0。断网 archive 9、backup 20 项通过，setup 0 项。两次 `pnpm run test:rust` 各通过 153 项（含专项），0 失败，忽略 owned_service 和 official_projects。App Server 库、CLI 库与二进制、setup 和三个文档测试目标均为零测试，projects 仅有忽略项。Linux 验证配置文件冲突时的拒读。macOS 初始化和 legacy_summary 未执行，正式授权、RPC、真实宿主和模型隔离仍待验证，验收受阻。

### LA12 2026-12-25

阅读范围 本层按预期通过。错误令牌请求列表无响应数据。握手后改令牌、Host 或 Origin 均断开，历史方法和原文参数拒绝，授权列表未返回合成元数据标记。正式验收仍缺历史内容、模型授权与撤权缓存。

[共用版本、隔离样本、命令、首轮失败及复验](CFG-01-VERIFICATION.md#la12-2026-12-25)。

### LA12 目标复验 2026-12-25

阅读范围 逐帧授权与方法拒绝复验通过。本层通过，前轮正式验收缺口保留。

[共用复现、构建、断言与计数](BND-01-VERIFICATION.md#la12-目标复验-2026-12-25)。

### 正式配置断源读回 2026-12-25

阅读范围 / TEST-27、TEST-28。跨项目 Thread、项目过滤、原始附件、设备字段不符、配置冲突及许可权限过宽均拒读。跨进程撤权后列表、正文和续页拒绝，重新授权后正文恢复，旧列表及内容游标仍拒绝。拒绝响应无 data、results。 本轮限 macOS 明文 Local 单项目 CLI，整项仍受阻。补历史 RPC、独立模型授权和模型实际输入检查。

沿用[正式配置断源读回](QRY-01-VERIFICATION.md#正式配置断源读回-2026-12-25)。不重复计数。

### 联合确认与断源复验 2026-12-25

阅读范围。撤权和旧游标拒绝复验通过。[复验版本、命令、样本和计数](QRY-01-VERIFICATION.md#联合确认与断源复验-2026-12-25)与 QRY-01 共用，上一轮其余适用范围和缺口不变。

### 双答复复验 2026-12-25

阅读范围。旧答复重放未取得许可，列表拒读。[双答复复验](ENT-03-VERIFICATION.md#双答复复验-2026-12-25)共用，其他缺口不变。

### 跨项目单答复复验 2026-12-25

阅读范围。B 单独取消和暂缓得到明确结果，A 的待答复保持不变。复用[跨项目样本、命令及结果](ENT-03-VERIFICATION.md#跨项目单答复复验-2026-12-25)。

### Local RPC v1 2026-12-25

阅读范围 / TEST-27、TEST-28。配置令牌、跨项目、撤权及重新授权后的旧游标均拒绝。 [同轮构建、复跑、失败与独立读回](BKP-01-VERIFICATION.md#local-rpc-v1-2026-12-25)，见[逐项断言](BKP-01-VERIFICATION.md#rpc-逐项断言)中的 阅读范围。仅限 macOS 明文单项目，整项仍缺异设备、共享附件、独立模型授权和模型实际输入检查。

### RPC 许可隔离 2026-12-25

阅读范围。按[许可隔离复验](BKP-01-VERIFICATION.md#rpc-许可隔离-2026-12-25)重跑本机数据会话，覆盖[本场景原断言](BKP-01-VERIFICATION.md#rpc-逐项断言)。macOS 正式 Local 子集通过，沿用前轮范围限制。

### 续页范围复验 2026-12-25

阅读范围。[续页范围复验](QRY-03-VERIFICATION.md#续页范围复验-2026-12-25)同轮重跑本场景，含[原断言](BKP-01-VERIFICATION.md#rpc-逐项断言)及[许可隔离](BKP-01-VERIFICATION.md#rpc-许可隔离-2026-12-25)。同机子集通过，整项范围与缺口不变。

### LV01 macOS 2026-12-25

阅读范围 配置连接、错误令牌、跨项目和撤权旧游标拒绝，检查断连或统一错误无 result，未见 B 标记或越权发布。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。

<a id="record-locator"></a>

<a id="model-text"></a>

## TEST-28 固定版本的模型文本交付

**验证条件**　2027-01-02，macOS arm64，Local。依据 9cb16f6614aba130346cc4135d66197ff52446b0 的 [QRY-04](../../10-requirements/REQ-QUERY.md#req-qry-04)。被测提交 d83ad2d5c554fe96e7e6bd2627c26aafe0a90784。Node 24.19.0、pnpm 12.15.0、Rust 1.99.1。独立临时 CODEX_HOME、合成来源及接收会话、临时仓库与动态回环端口，LA03_CODEX 指向本机官方 0.180.0。仅使用 App Server RPC 操作会话。

**样本与读回**　[fixed_text](../../../crates/macaron/tests/query/cross_project/model.rs) 经正式配置绑定项目、发布遮盖版本、授予本机数据阅读。合成可信宿主调用 [Local::with_model](../../../crates/macaron-app-server/src/local/model.rs)，同步发送通道把每页文本经独立接收端 turn/start 送到回环 Responses 服务。逐次截取实际 HTTP 请求，检查首包和后四包、清单外请求及额外发送次数。用本人查阅独立读回第二版。原文发布不属于普通可读版本，未放宽阅读范围。另用[投影回归](../../../crates/macaron-runtime/src/query/model.rs)直送未遮盖字段，区分发布遮盖与提交前过滤。

**正式入口**　[cli_selection](../../../crates/macaron/tests/query/cross_project/model.rs) 使用合成窗口和终端应答，经正式 dispatch_with_reader、[分析入口](../../../crates/macaron-app-server/src/in_process/analysis.rs)、新建隔离临时会话和首轮 RPC 送至回环服务。CLI 阅读许可独立于数据 RPC。两个可读成员的工具输出分片，发布后本人逐项读回仍有合成标记，拼接才构成敏感赋值。第三项分片拼接成不完整私钥头，单独读回确认片段存在。正式二进制验证重定向拒绝。

**接收端隔离**　[原生适配器](../../../crates/macaron-adapters/src/provider/capture.rs)的 analysis_requires_positive_isolation_receipt 对照缺失、否定与肯定回执。前两组不返回可用接收会话，三组仅初始化并请求空工具、空环境的隔离会话。cli_selection 将项目内清单外合成文件的读取命令放入历史摘要。回环模型在第一次提交主动请求执行同一命令。检查三次首包和首次调用的后续整包，工具列表全部为空，均不含合成文件内容或未遮盖分片。后续请求中与调用号匹配的工具结果为 `unsupported call: exec_command`，命令未执行，未通过该工具读取文件。前三次 CLI 均读回合成回答。普通会话创建及恢复链另行回归。

**压缩会话与函数工具结果**　[cli_selection](../../../crates/macaron/tests/query/cross_project/model.rs) 在两条工具正文之间插入 contextCompaction，前三次提交的页码不变。第四次选择第 4、5 页，实际请求按清单顺序交付字符串和 input_text 数组两种 functionCallOutput，角色均为 tool，未交付函数名，工具列表为空。四次首包、一次拒绝工具后的后续请求之外无额外请求。[plain_tool_outputs_are_filtered_before_paging](../../../crates/macaron-runtime/src/query/model.rs) 直接投影合成明文及跨片段敏感赋值，普通用户首页可读，两种工具输出均再次遮盖。未知类型、带正文的压缩标记、非文本数组或不完整私钥使首页也拒绝交付。

**无输出命令**　在 crates 目录执行 cargo test --locked -p macaron-runtime optional_command_output，阅读及[模型投影](../../../crates/macaron-runtime/src/query/model.rs)各 1 项通过，0 失败，另两个目标因筛选零测试。直接构造归档记录，跳过发布。缺失、null、空字符串三种输出均保持第 0 页用户问题与第 1 页回答，第 2 页不存在，命令本身未交付。数值和数组均被阅读与模型投影拒绝，不能取得首页。该断言为记录层回归，未将这五组样本另送至回环模型。

**同号替换**　[replaced_manifest](../../../crates/macaron/tests/query/cross_project/model.rs) 在两个独立合成仓库以同一设备、数据集、项目、快照 UUID 和会话发布不同正文，核实清单摘要不同。依次装入本机测试存储并切换设备引用，独立本人读取能看到对应正文。模型通道在首包前换版和已交付首页后换版两组分别收到 0、1 包，唯一收到的包来自换版前。缺少成员时不进入确认。

**执行与复跑**　根目录使用隔离环境和 RUST_TEST_THREADS=1。pnpm run check:rust、pnpm run build:rust、pnpm run test:rust 及 pnpm check:repo 退出 0。Rust 默认 367 通过、0 失败、262 忽略。macaron 与 macaron-web-server 单测及六个库的文档测试共 8 个目标零测试。提交前 101 会话检索专项另 1 通过。另执行下列八项，8 通过、0 失败、退出 0。

~~~sh
pnpm test:extended chain::trusted_origin chain::restore_chain cross_project::model::fixed_text cross_project::model::cli_selection cross_project::model::permission_timeout cross_project::model::replaced_manifest cross_project::archived_sources offline::two_versions
~~~

**限制**　[正式 CLI 拒绝测试](../../../crates/macaron/tests/archive.rs)使用产品二进制。已有本人阅读回归使用 Cargo 测试样本的合成确认，单独执行这些集成目标前在 crates 中运行 cargo build --locked --example macaron。正向覆盖 CLI 正式分派及发送，未通过真实终端完成产品二进制正向交互。Skill 不代办。未操作真实用户窗口、未调用外部模型，未核验 Linux、Windows 或正式验收。仅支持授权范围内的默认遮盖文本，不签发原文或附件许可。附件授权及中断交付范围见对应独立需求。

<a id="evidence-qry-04-02"></a>

## QRY-04-02 授权 AI 取数

[需求断言](../../10-requirements/REQ-QUERY.md#qry-04-02) · [分册状态](../READINESS-QUERY.md#qry-04-02) · [验证条件与限制](#model-text)

| 场景 | 预期 | 实测与独立读回 | 判定 |
|---|---|---|---|
| [宿主](#model-text) | 逐页与清单一致，新版不得进入本次交付 | CLI 前三次调用均使用无工具临时会话，三个首包逐项对照 alpha 第 0 页与 beta 第 1 页，最近回答与成员一致，next 分别为 1、2。宿主确认单项清单后先送第 0 页。随后发布同一会话新版，独立读取确认新标记存在且快照不同。第 1、2 页和两次重取第 0 页均无新标记，两次重取与首包一致。越界索引未送达。同号替换两组各试首页、续页、重查和重试，替换后 8 次全部拒绝，无字节、标识或计数送出。 | macOS 开发验证通过，未正式验收 |

<a id="evidence-qry-04-03"></a>

## QRY-04-03 解析交付记录

见[JSON 版本分组与记录对照](#comparison-delivery)。

<a id="evidence-qry-04-04"></a>

## QRY-04-04 定位原记录

### 来源与记录位置回查 2026-12-30

[QRY-04-04](../../10-requirements/REQ-QUERY.md#qry-04-04) · [TEST-28](../READINESS-QUERY.md#test-28) · macOS 26.5.1 arm64，明文 Local CLI 开发验证。基线 d2e0a107539c023d99d674d8a7a0d9f15e5ab22f，文档前代码树 41240f80761555c2619435e7d237d48e08c858ad，pnpm 12.15.0。隔离临时 HOME、CODEX_HOME 和存储。以下 Cargo 命令在 crates 运行。

| 样本与预期 | 实测和独立读回 |
|---|---|
| [record_locator](../../../crates/macaron/tests/archive/offline.rs) 两个隔离预置项目 alpha、beta，均为同名 same、会话 a、轮次 t，每项目两版，每版三条。合成 RPC 固定输入，答复带项目和版本。 | 发布后移除合成来源程序，另起 CLI 从 turns 取得定位，按数据集、项目、设备、会话、快照和版本分别读 read、turns、items。四版共 12 条按 recordIndex 与整版事件逐条比对轮次和 Item，答复与合成输入一致。三命令分别换错库、项目、设备、另一真实版本号或撤去会话授权，均退出 1 且无 data。 |
| [archived_sources](../../../crates/macaron/tests/query/cross_project.rs) 正式配置，官方 Codex 0.180.0 App Server stdio RPC，合成对话、双项目、异设备归档。预期断源仍能读授权旧版，指定来源不能绕过撤权。 | 独立读取另一项目，改成已授权的错误项目拒读。新旧版按来源逐轮分页，对照新增轮次、长工具结果和图片引用，来源存储前后相同。撤设备授权、恢复设备后再撤项目授权，带完整定位的 read 均无 data。 |

初次定向 record_locator 共四次在备份提示断言失败，既有 offline_versions 单跑同样失败一次。一次抽样见合成宿主停在 _dyld_start，另测空 Shell 首启 45.936 秒、再启 0.005 秒，超过 RPC 15 秒等待的原因未确定。未调整超时，原命令重跑恢复。首次 pnpm check:rust 报 unused_unit，删除冗余表达式。首轮 pnpm test:rust 默认回归 38 通过、1 失败、2 忽略、1 个零测试目标，后续未执行。offline_versions 发现记录编号前缀导致终端独立 JSON 行从 3 降到 0，改为编号单列一行，补断言。

未测真实模型交付、其他平台、远程后端、独立包或副本读取。没有执行正式验收，整体状态不变。

最终代码 pnpm check:rust、pnpm build:rust 退出 0。定向 `cargo test -p macaron-cli --test archive record_locator` 和设置 LA03_CODEX 为官方二进制后的 `cargo test -p macaron-cli --test projects cross_project::archived_sources -- --ignored --exact` 各 1 通过、0 失败。第二轮 pnpm test:rust 两项 offline 用例恢复，合计 31 通过、8 失败、2 忽略、1 个零测试目标，后续未执行。archive 的 damage 3 项和 listing 5 项在备份阶段失败，其中 7 项提示断言失败，1 项跳过数不符。未改产品代码或测试断言，降低测试并发后复跑。

首次 pnpm check:repo 报「请登记模块 packages/macaron-app」。本地遗留目录仅有 Git 忽略的 dist 和 node_modules，检查时在原父目录临时改名，退出即原样恢复。复查通过，未修改模块登记。

#### 同构建复跑与并发对照

`RUST_TEST_THREADS=2 pnpm test:rust` 的 archive 28 项全部通过，至 projects 累计 72 通过、1 失败、111 忽略、1 个零执行目标。publication::synthetic_local 在 publication.rs:171 未取得备份确认 ID。`RUST_TEST_THREADS=1 pnpm test:rust` 至 archive 累计 12 通过、27 失败、2 忽略、1 个零执行目标。24 项在 archive.rs:107 失败（含 record_locator），其余在 listing.rs:145、offline.rs:430、saving.rs:78。两轮均提前退出。单线程后段并行执行的 `pnpm test:extended --precommit` 实际 1 通过，`cargo test --workspace --locked --exclude macaron-cli --no-fail-fast` 186 通过、0 失败、11 忽略、4 个零执行目标。各轮有重叠用例，不相加。

以下对照固定上述代码树。SHA-256 分别为 archive-04d5edfc1a31b839 `961def5e928b01b34a7e6c2741b7553a943317b6074bc7e99acd26df8faa1cc5`、macaron `1fcf6d9caaa125169047f129738a5949d3117f3de138506deae05995bb37af6b`、/bin/sh `ad5c194b05f83bc5e793c1cd67b148a4b680467b5a5730ab1a31fe4e6460ee9f`。本机 Node 启动器摘要 `5bf78399aef2118ca403b7a8b0123affe2ae254de8ea80e638f5b6ea5601f35d`。四组各自新建临时 HOME、CODEX_HOME、TMPDIR，直接启动同一 Debug 测试程序，参数 `--exact --test-threads=N` 后接以下八个全名。

- damage::corrupt_index_and_segment、damage::degraded_index、damage::missing_or_truncated_segment_with_intact_index
- listing::in_process_delivery_holds_the_read_lock、listing::list_pages_keep_original_versions、listing::open_dash_prefixed_ids、listing::snapshot_list_after_skipped_first_backup、listing::snapshot_list_skips_unrelated_manifests_but_requires_catalog

每组同时启动独立空 Shell 文件两次（先首启再复用同一文件）。CPU 为 8 个逻辑核在组内的平均忙碌比例，内存取系统可用页采样范围，物理内存 16 GiB。每秒按父子关系采样 CLI 及其子进程，仅给出可见进程寿命下界。未改 15 秒接收等待，未插桩 RPC，单次 RPC 耗时无法从进程耗时反推。其他 archive 测试进程仅按同名前缀计数，不据此确认所属任务。

| CST 实际起止（12 月 30 日） | 线程 | 通过 / 失败 | 空脚本首启 / 再启 ms | CPU 忙碌 | 空闲内存 MiB | 采样次数 / 同名前缀其他进程峰值 |
|---|---:|---|---|---|---|---|
| 13:38:00.177–13:38:05.627 | 1 | 8 / 0 | 335 / 4 | 30.5% | 63–80 | 6 / 0 |
| 13:38:05.688–13:38:08.664 | 3 | 8 / 0 | 374 / 5 | 44.7% | 70–97 | 3 / 0 |
| 13:42:00.175–13:42:04.403 | 3 | 8 / 0 | 563 / 3 | 47.2% | 82–126 | 5 / 0 |
| 13:42:04.468–13:42:10.369 | 1 | 8 / 0 | 266 / 5 | 67.9% | 87–113 | 6 / 0 |

四组各过滤 20 项、退出 0，无失败位置。前两组单线窗口，后两组计划与 B 同跑。C 侧没有观测到其他同名前缀进程，无法确认实际重叠，跨线结论需对照 B 的实测时间。采样未见 cargo、rustc 占用 CPU，WindowServer、XprotectService、syspolicyd 的单进程 CPU 峰值分别为 46.9%、63.7%、43.9%。采样间隔约 1 秒，宿主均未连续命中，第三组有一个 CLI 跨样本可见约 1 秒。各组 RPC 都在整组墙钟时间（5.450、2.976、4.228、5.901 秒）以内，没有精确帧计时。空脚本仅代表另一个新文件的首启与再启，不能代替真实 RPC。每组独立目录不能清除系统缓存。四组未复现此前首启长延迟，不能据此判定线程数或其他任务是根因，仍未排除启动检查、缓存、调度及共享资源影响。

B 的进程名为 sync，C 未采集该名称，不能用 archive 计数推断 B 是否运行。收到补充指令时已错过 13:44:30，按要求未补跑。13:46:00–13:51:23 CST 原代码、默认并发 `pnpm test:rust` 退出 0，默认回归 275 通过、0 失败、121 忽略。零执行目标为 CLI main、Web Server lib 和四个 crate 的 Doc-tests。archive 28 项和 publication::synthetic_local 均恢复，另有提交前专项 1 通过。开发验证通过，不改变正式验收状态。

<a id="locator-arguments"></a>

### 来源参数复验 2026-12-30

[QRY-04-04](../READINESS-QUERY.md#qry-04-04) · [TEST-28](../READINESS-QUERY.md#test-28) · 沿用[](#record-locator)开发环境、隔离、断源读回和验收缺口。基线 d2e0a107 至 415b3742 完整静态自审发现合法数据集 -set 无法回传、重复同值项目或设备参数被去重。结束审查后修复。文档更新前树 e1ea850edb10bf39472b6ba384a3928e132aa8e8。三命令允许用等号传入数据集与项目，并在去重前拒绝重复来源参数。其他命令仍按原选择规则处理。

- `cargo test -p macaron-cli --test args fixed_read_constraints_are_single_use` 1 通过。三个入口均接受连字符开头的项目和数据集，重复同值数据集、项目、设备和空数据集均在分派前拒绝。
- 「来源与记录位置回查」 record_locator 和 archived_sources 原命令各 1 通过。beta 改用 -set，从 turns 读到该标识后用等号传回，四版 12 条位置与内容逐条比对通过，错库、错项目、错设备、错版和撤权仍拒读。正式配置保留分开传值的跨项目分页、撤权和存储不变检查。
未超过原预算。「来源与记录位置回查」并发对照只对应当时的二进制。

pnpm check:rust、pnpm build:rust、默认并发 pnpm test:rust 退出 0，276 通过、0 失败、121 忽略，零执行目标同「来源与记录位置回查」末次回归。提交前专项另 1 通过。pnpm check:repo 按「来源与记录位置回查」隔离遗留目录后复查。

<a id="locator-fragments"></a>

### 跨轮与分段回查 2026-12-30

[QRY-04-04](../READINESS-QUERY.md#qry-04-04) · [TEST-28](../READINESS-QUERY.md#test-28)。对 5c52642 的静态复审确认[](#locator-arguments)的两项修复，指出分页读回缺少跨轮位置比对。本轮仅补 [archived_sources](../../../crates/macaron/tests/query/cross_project.rs) 测试及证据，文档前树 c07692619d8cb4897e9058565ea81018be48eb05。生产代码不变，沿用「来源参数」参数和双项目逐条比对结果。

[](#record-locator)同一 macOS Local 隔离条件和官方 App Server 版本，原命令 `cargo test -p macaron-cli --test projects cross_project::archived_sources -- --ignored --exact`，1 通过、0 失败。断源后分别按完整来源调用 read 和 turns，旧版 1 轮、新版 2 轮，摘要消息的索引均指向对应轮次。每次 items 只取一段，首轮长工具内容确实发生分段。各段的 recordIndex 与独立整版数组的当前位置一致，byteStart、byteEnd 与累计 UTF-8 字节数一致。仅末段推进记录序号，切换轮次不归零。重组后的每个 Item 与原事件相同，各轮无残段，逐版最终序号均等于 records 长度。继续保留错项目及撤权拒读。模型交付、其他平台和正式验收缺口不变。

pnpm check:rust、pnpm build:rust、默认并发 pnpm test:rust 均退出 0，276 通过、0 失败、121 忽略，零执行目标同「来源与记录位置回查」末次回归，提交前专项另 1 通过。pnpm check:repo 沿用「来源与记录位置回查」遗留目录隔离。

<a id="locator-device"></a>

### 设备 UUID 大小写复验 2026-12-30

[QRY-04-04](../READINESS-QUERY.md#qry-04-04) · [TEST-28](../READINESS-QUERY.md#test-28)。复核指出 5575fae 按设备文本逐字比较。先只增加用例，按[](#record-locator)隔离条件运行 `cargo test -p macaron-cli --test archive record_locator`，0 通过、1 失败。预期授权读取退出 0，实测退出 1，未返回记录。修复后文档前树 e82e4d660caaccc190e6490bc90d7d4f8df3fb5d，只有设备按 UUID 解析比较，数据集和项目仍逐字匹配。

沿用[](#locator-fragments)跨轮分段断言和正式验收缺口。测试超原分项估算 4 行，用于比对三命令大小写响应和正式配置分页读回，按已授权预算调整保留。

修复后 record_locator 和 archived_sources 按「来源与记录位置回查」原命令各 1 通过。预置两项目四版的 read、turns、items 将设备参数转为大写后完整 JSON 与原值相同，换成其他大写 UUID 三命令均退出 1 且无 data。正式配置用大写来源跨轮、跨页按索引重组并与整版比对，撤权后仍拒读。

整合 #120 前 pnpm check:rust、pnpm build:rust 通过。三次默认 pnpm test:rust 在 archive 提前结束，各 2 忽略、1 个零执行目标，专项未执行。分别为 38 通过 1 失败（offline_media_boundaries）、23 通过 16 失败、30 通过 9 失败。除第二次 listing.rs:145 和 offline.rs:430 外均在 archive.rs:107 的备份提示断言失败。保留失败记录，按整合后代码重新验证。

#### 整合 #120 后复验

原分支返修 2e2088a 合入 main 9bdbe691a907fdce2e0868de07d7e32bf638cf2f，补记本段前树 351f67611b3028c697047e3734cc4a1dac72ad28。保留 本机移除 与 定位原记录 两方状态和证据索引。沿用本轮隔离条件及断言，pnpm check:rust、pnpm build:rust 通过，record_locator 和 archived_sources 原命令各 1 通过、0 失败。未修改超时、线程数或断言。

整合后默认 pnpm test:rust 前三次均提前退出，按测试进程汇总（含子进程，各轮不累加），各有 1 个零执行目标。第一次 34 通过、5 失败、2 忽略，均在 archive.rs:107（含 record_locator）。第二次 archive 全部恢复，累计 265 通过、1 失败、122 忽略，integration 的 provider::only_owned_process_is_reaped 在 provider.rs:60 返回 Kind(TimedOut)。第三次 15 通过、24 失败、2 忽略，22 项在 archive.rs:107，另两项在 listing.rs:145、offline.rs:430。延迟原因仍未确定。

第四次默认回归前，两份新建空脚本的启动按整秒计分别为 17 秒和不足 1 秒。该轮与第二次相同（265 通过、1 失败、122 忽略），单跑 `cargo test -p macaron-core --test integration provider::only_owned_process_is_reaped -- --exact` 也在同一位置超时，0 通过、1 失败。第五次默认回归 19 通过、20 失败、2 忽略，18 项在 archive.rs:107，另两项在 listing.rs:145、offline.rs:430。两次默认回归各 1 个零执行目标，均未到专项。

#### 合成宿主启动对照

仅限此次排障。macOS 26.5.1 arm64，12 月 30 日 CST 14:27:32–14:28:43。使用同一 Debug macaron（SHA-256 6aab642e5be94e5108e1af27b840c1d2ead8d7e9f5f1e3df15cbca63d4c10374），单并发顺序运行两轮，每轮 3 对，先新建后固定，第二轮反序。两组每例分别新建 HOME、CODEX_HOME、存储、输入帧、CLI 和合成宿主进程。每个宿主均从自己的 CODEX_HOME 读取独立数据。新建组每例新建相同内容的可执行文件，固定组只复用同一路径同一文件。脚本 SHA-256 6ebe8c36878563cd1836baacfbcc393582af6af8804240127bdd39c55e2dd130，本机启动器 8ded1f8dcfbd87d120d0aa776fb7541e651389770fb6eaa8317cb447e4d911eb。未改变产品、系统设置或 15 秒接收等待。前一次准备时配置键未按规范排序，12 次在宿主执行前拒绝，未取得首帧，修正配置后才开始有效对照。

最小样本复用 archive 的 backup --project sync --json 与独立进程 thread read，合成 RPC 校验两遍采集方法顺序。每例两条，问答标记各自独立。两组均检查退出码、遮盖计数与提示、无原始敏感标记、数据集、项目、会话、快照、记录数和本例答复。10 次成功均满足同一断言，替换本例答复标记后 records 的 SHA-256 前 16 位均为 04c41c997221d6bb。失败 2 次未产生可比记录。此对照未覆盖完整 archive 套件，不替代产品回归。

表内时间为毫秒。入口与首帧取 CLI 启动至宿主入口及写出 initialize 响应后立即落标的时间差，含 CLI 前置工作，不是客户端收帧时间。只读按本次临时路径定位 syspolicyd 的 XPScan 结果，再按对应路径摘要匹配排队、工作开始和扫描完成时间。排队与工作段按系统日志时间相减。固定脚本仅首启可关联单次扫描，后续无单独匹配记录。

| 顺序 | 新建入口 / 首帧 | 新建排队 / 工作 | 固定入口 / 首帧 | 固定排队 / 工作 |
|---|---|---|---|---|
| 1-1 | 14410 / 14411 | 13846 / 539 | 未落标，15014 退出 1 | 22345 / 188 |
| 1-2 | 7830 / 7831 | 7508 / 284 | 76 / 79 | — |
| 1-3 | 14301 / 14302 | 14104 / 182 | 12 / 12 | — |
| 2-1 | 未落标，15014 退出 1 | 16724 / 142 | 13 / 13 | — |
| 2-2 | 1936 / 1939 | 1681 / 237 | 16 / 16 | — |
| 2-3 | 290 / 294 | <1 / 271 | 14 / 17 | — |

两组各 5 成功、1 失败。两次失败均未观测到宿主入口，关联扫描工作在 CLI 退出后才开始。首次固定宿主也有长等待，随后五次首帧为 12–79 毫秒。无法排除缓存、排队期间其他负载和调度影响，不能将这两次时间关联推定为所有历史超时的原因，也不能从本样本推定固定宿主降低了失败率。

#### 最小失败样本

相同构建第六次默认 pnpm test:rust 为 18 通过、21 失败、2 忽略、1 个零执行目标，20 项在 archive.rs:107（含 record_locator），1 项在 listing.rs:145。至此六轮默认回归均失败，未判通过。未进入的 `pnpm test:extended --precommit` 单独执行一次，access::search_crosses_100_once_per_page_and_rechecks_grant 1 通过、0 失败。专项不覆盖上述失败。

同一构建新建两个隔离 HOME、CODEX_HOME 和 TMPDIR，直接启动 Debug 测试程序，按以下全名用 `--exact --test-threads=1` 各执行一次，未改产品或等待时间。按本次目录单独核对 syspolicyd。

- archive-04d5edfc1a31b839（SHA-256 1c8de7b5950a75fb9edf7ffd53fb24532fabb11269534d7d1ead76c443a036f7）的 offline::record_locator 第六轮失败在备份提示断言，早于读取。14:30:47–14:30:49 CST 单跑 1 通过、0 失败，2.38 秒。两个合成宿主路径分别匹配到约 547 和 401 毫秒的扫描工作，未观察到长排队。历史失败时没有同路径日志可供关联，不能断定均由扫描引起。
- integration-54d46ad471aca976（SHA-256 c0d5e7b926a109454f2813eb1b69c9dee4ffadc378f0a8fb5fac69d2fa5146a0）的 provider::only_owned_process_is_reaped 在 14:30:49–14:31:04 CST 单跑 0 通过、1 失败，15.01 秒。provider.rs:60 等待 wrapper.sh 输出子进程编号时返回 Kind(TimedOut)，未到退出回收断言。14:31:31 对应路径有文件不存在记录，发生于测试退出清理后，未取得可归属该路径的扫描起止，不能证明超时原因。该进程回收用例仍未验证通过。

整合后本项设备大小写、错设备、跨版逐条定位及撤权断言均在独立定向读回中通过。默认回归失败及其环境因素保留为未决项，不替代独审、CI 或验收。pnpm check:repo 按「来源与记录位置回查」临时隔离本机遗留目录并恢复。

<a id="locator-process"></a>

### 进程隔离与备份对照 2026-12-30

[QRY-04-04](../READINESS-QUERY.md#qry-04-04) · [TEST-28](../READINESS-QUERY.md#test-28)。基线 9bdbe691a907fdce2e0868de07d7e32bf638cf2f，候选 332389af455e679961a78b755974e3432eee9ee9。沿用[](#locator-device)隔离条件及 CLI 摘要，原产品和原测试未修改。macOS 26.5.1 arm64，每个定向用例独立临时 HOME、CODEX_HOME 和 TMPDIR。先核对同构建的原诊断失败记录，再用临时测试副本记录计时、退出码及脱敏响应字段。保留原断言、样本、宿主和超时。副本只在本机使用，编译后移除源码，未纳入完整对照和提交。

在 crates 运行 `cargo test --locked --no-run -p macaron-core --test qry04prov -p macaron-cli --test qry04arc`。qry04prov 复用 integration/provider.rs 的用例和进程创建锁，在生成宿主前取单调时间，收到首帧时记录差值。qry04arc 复用 archive.rs 及其子模块，在 CLI 调用前后记录时间并提取备份结果字段。测试程序 SHA-256 分别为 1cdc37e3f4be8ac4fae6fdcbcbf0954523fe992778bf0ab94cbbaac3c35b9727、fd1f0669b2660fd86390988d950cd03777c18aad81f77751a9b3f204a9ed22eb。按下列用例全名分别执行 `--nocapture --exact <用例> --test-threads=1`，4 项通过、0 失败。只按本次合成宿主完整路径和对应路径摘要读取 syspolicyd 扫描时间，均为 CST。

- [only_owned_process_is_reaped](../../../crates/macaron-runtime/tests/integration/provider.rs) 第 60 行 首次启动 14:37:04.749，首帧 432.664 毫秒。扫描排队 14:37:04.750418，工作 14:37:04.750468–14:37:05.168320。复用相同 wrapper.sh 文件启动新进程于 14:37:05.451，首帧 8.425 毫秒，未匹配第二条独立扫描。显式 close 后 drop 和仅 drop 均读到子进程号，所属宿主在 1 秒内退出，发送 4 MiB 后清理在 1 秒内完成。两次均由 kill -0 核实非所属子进程存活，try_wait 核实外部 sleep 仍在运行。前置两次关闭检查也通过。
- [offline::record_locator](../../../crates/macaron/tests/archive.rs) 第 107 行 四次 backup 均退出 0，success=true、threads=1、skipped=0，均有「仅供查询」。CLI 总耗时依次为 19406、76、548、72 毫秒。两个目录分别匹配扫描工作 14:37:26.978502–14:37:27.418965、14:37:28.029182–14:37:28.435169。首次 CLI 从 14:37:08.122 启动，首个合成宿主扫描排队为 14:37:24.692302。总耗时不能当作 RPC 等待。断源、大小写、错设备、错版和撤权原断言通过。
- [listing::snapshot_list_after_skipped_first_backup](../../../crates/macaron/tests/archive/listing.rs) 第 145 行 扫描工作 14:37:29.077015–14:37:29.295987，CLI 耗时 255 毫秒。退出 1，success=false、threads=1、skipped=1、published=false，快照列表为空，读取不存在版本失败。
- [offline::empty_lists_preserve_count_and_prior_version](../../../crates/macaron/tests/archive/offline.rs) 第 430 行 两个目录匹配扫描工作 14:37:29.378792–14:37:29.652915、14:37:29.711093–14:37:30.091240。空库及已有版本各测元数据可读和无法核实两种响应。四次 JSON 均退出 1，threads=0、published=false、enumeration=unknown、complete=false，四次终端调用均拒绝并给出对应原因。请求顺序、目录及存储前后不变，已有版本仍能读回。

第 18 轮失败时未保存的响应字段及首帧时间无法事后还原。以上为本次独立实测，不回填历史，仍不能断定此前失败均由并发或扫描造成。

14:37:35–14:40:03 CST，仅运行一次 `RUST_TEST_THREADS=1 pnpm test:rust`，退出 0。使用「设备 UUID 大小写」原始 CLI、archive、integration 二进制，三者 SHA-256 复核一致。原测试程序中上述四个用例全部通过。按进程结果汇总 276 通过（含 publication::reopen 子进程 1 项）、0 失败、122 忽略。6 个零执行目标为 CLI main、Web Server lib 和四个 crate 的 Doc-tests。提交前专项 access::search_crosses_100_once_per_page_and_rechecks_grant 另 1 通过，0 失败。「设备 UUID 大小写」默认并发六轮失败及原因未决保持原判，单线程通过仅说明本次对照已恢复。其余业务验证复用相同构建第 18 轮，未执行正式验收。本轮仅交付文档，pnpm check:repo 沿用「来源与记录位置回查」隔离遗留目录方式。

<a id="evidence-qry-04-05"></a>

## QRY-04-05 识别共同历史

<a id="shared-process"></a>

#### 2026-12-30 合成宿主启动对照

[](#locator-process)后，在 0e0e66eda467151554d2f0bb197a128548630587 的临时源码副本运行。macOS 26.5.1 arm64，未改系统安全设置。仅副本在 StdioServer 生成进程前至首次 receive 返回计时，保留 15 秒超时、默认并发、原断言、进程锁和回收逻辑。每个样本使用独立临时目录和新进程。固定组在各例目录用符号链接指向同一只读使用的脚本，codex 从各自 HOME 的上级加载本例合成应答，wrapper.sh 沿用原文，仍按本例 HOME 下链接的存续结束。

在 crates 执行 `cargo test --locked --no-run -p macaron-core --test integration -p macaron-cli --test archive`。archive 和 integration 测试程序 SHA-256 分别为 9faeeb40f96ee1896eeaf598269b0c2b5299659a29ce807abd9cbd084eb0d244、86191cf290e4703065e34e650f24d7bb2c63a4094e21c6b0c97d8959f7d9c0b5。每轮 archive 同进程用 `--exact offline::record_locator listing::snapshot_list_after_skipped_first_backup offline::empty_lists_preserve_count_and_prior_version`，随后 integration 用 `--exact provider::only_owned_process_is_reaped`。

| 顺序 | archive 14 次首帧（毫秒） | wrapper 两次首帧（毫秒） | 通过 / 失败 / 超时 |
|---|---|---|---|
| 新建首次 | 4–862 | 264、5 | 4 / 0 / 0 |
| 固定首次 | 4–528，首批三例均 528 | 13116、4 | 4 / 0 / 0 |
| 固定复跑 | 4–13，两条并发日志交错，仍可辨 4、5 | 11、13 | 4 / 0 / 0 |
| 新建复跑 | 5–995 | 272、9 | 4 / 0 / 0 |

核对本轮路径及路径摘要的 syspolicyd 日志（CST）。新建 codex 一次扫描完成于 14:49:35.010，固定 codex 于 14:49:38.017。固定 wrapper 于 14:49:39.357 排队、14:49:52.276 开扫、14:49:52.467 完成，新建复跑 wrapper 于 14:49:58.400 返回扫描结果。固定组首次接近超时，排队占 12.919 秒。四轮备份、跳过、空列表保护、定位和回收断言结果一致。未复现「独审第二轮进程与备份补证」前的超时，无法归因历史失败或保证固定脚本首启成功。探针和脚本试改不进入交付。

<a id="shared-history"></a>

#### 2026-12-30 同来源共同记录开发验证

[QRY-04-05](../../10-requirements/REQ-QUERY.md#qry-04-05) · [TEST-28](../READINESS-QUERY.md#test-28) · [BKP-02-14](../../10-requirements/REQ-BACKUP.md#bkp-02-14)。沿用第 20 轮平台及基线，文档前代码树 90d8394374f5c3f25b378f1d1efae4ac03940e21，pnpm 12.15.0。临时 HOME、CODEX_HOME 和明文 Local 存储，Cargo 从 crates 执行。每次重新生成合成会话和独立目录，用例退出回收。

基线 thread read 仅有单版定位。先运行 `cargo test --locked -p macaron-cli --test archive offline::common_history -- --exact`，1 失败，比较参数被拒，退出 2。实现后首次同命令 1 通过。新增 `thread read a --snapshot A --compare B`，可重复指定其他同来源版本，复用固定来源授权、整版原文校验和记录下标。共同范围按显示投影前完整记录的连续前缀判定，缺原文证明返回 unknown，缺访问权不返回数据。

##### 独立读回和反例

- [archive 定向用例](../../../crates/macaron/tests/archive/offline.rs)使用合成 stdio 宿主。每版独立执行 backup，断源后用新 CLI 进程以数据集、项目、设备、会话、快照和版本定位，分别查 thread read、turns 和 items。两版第 0 条为 M1，第 1 条为工具记录 M2（echo sample），第 2 条分别为 M3、M4。JSON 和终端仅标两版 [0, 2)，逐版三条内容及下标与轮次 t 对上，存储前后不变。加入首条不同、后续相同的第三版，前缀为 0。首条相同但缺 cwd 原文依据、不同密码遮盖后记录相同、三版中一版被遮盖均只报 unknown，无位置。重复基准版、缺版、错项目或撤权均无 data。
- [正式配置双版本](../../../crates/macaron/tests/projects/offline.rs)用 LA03_CODEX 指向官方 0.180.0 原生程序，执行 `cargo test --locked -p macaron-cli --test projects offline::two_versions -- --ignored --exact`，1 通过、0 失败。官方 App Server stdio RPC 及回环合成响应生成两版，备份确认后移走源目录，sandbox-exec 禁网、禁止写存储。两版均有遮盖，比较返回 unknown，不存在的版本及撤销许可后的比较均拒绝。此路径未核验未遮盖正例，未执行正式验收、跨设备比较或实际模型交付。
- 先误将两个过滤词传给 Cargo，参数解析失败，0 测试。修正为 `cargo test --locked -p macaron-cli --test archive -- --exact offline::common_history offline::record_locator`，默认并发与直接执行同一二进制加 `--test-threads=1` 分别 0 通过、2 失败。均在 archive.rs 第 107 行未见备份提示「仅供查询」，未进入共同记录断言。串行耗时 30.08 秒，15:00:32 开始、15:01:02 结束，隔离 TMPDIR 两个脚本路径在 15:00:54.182、15:01:14.689 被 syspolicyd 记录为已不存在，符合首启等待风险。原二进制无首帧探针，不能据此确认失败原因。
- 将本轮代码差异应用到第 20 轮临时副本，重编 archive（SHA-256 29e72aacc6d58f23b063532556e8cf9457cb963bf47c0f82d928b6e94679d5f9）。同两例默认并发，固定和新建各 2 通过、0 失败，各 10 次首帧均无超时。固定组首对日志交错，其余 3–6 毫秒。新建组 3–3768 毫秒，三个宿主扫描结果时间为 15:01:54.224、15:01:54.472、15:01:59.259。随后原候选 archive（SHA-256 b0c176a3c725368ac7fc5dc41f7ec16fee45c2f2e3792f970e5a49296b997e2d）默认并发原命令复跑 2 通过、0 失败，4.59 秒。保留早先失败，未证明已消除冷启动波动。

##### 回归及限制

根目录 pnpm check:rust 和 pnpm build:rust 退出 0。按[](#locator-process)运行一次 `RUST_TEST_THREADS=1 pnpm test:rust`，退出 101。中断前 38 通过、2 失败、2 忽略，CLI main 零测试。archive 的 29 项中 27 通过（含本项及 record_locator），search::copy_search_navigation_preserves_control_characters、search::snapshot_search_timeline 同在第 107 行备份提示断言失败。其余未执行目标留给 GitHub CI，未判本地全量通过。

用原 archive 二进制加 `--exact search::copy_search_navigation_preserves_control_characters search::snapshot_search_timeline` 默认并发复跑，首次 0 通过、2 失败。第 21 轮隔离探针原样执行两例，固定组 2 通过、0 失败（0.52 秒），新建组 0 通过、2 失败（15.02 秒）。两条并发日志交错，均记录首帧 Timeout 和 15005 毫秒。15:04:39.757 超时后，syspolicyd 于 15:04:42.417、15:04:42.418 分别记录两例脚本已不存在。15:04:52 原候选同参数复跑 2 通过、0 失败（2.86 秒）。该对照确认新建组有首帧超时，不能把未插桩的每次失败都归为同一原因。

`cargo test --locked -p macaron-core --test backup access::` 4 通过、1 忽略，`cargo test --locked -p macaron-cli --test args` 6 通过，根目录 `pnpm test:extended --precommit` 单独执行忽略的 100 条分页和许可复核专项，1 通过，三项均 0 失败。pnpm check:repo 首次提示「请登记模块 packages/macaron-app」，沿用「来源与记录位置回查」方式临时改名隔离仅含忽略产物的目录，退出恢复。

<a id="comparison-delivery"></a>

#### 2026-12-30 比较响应逐版交付

[QRY-04-05](../../10-requirements/REQ-QUERY.md#qry-04-05) · [TEST-28](../READINESS-QUERY.md#test-28) · [](#shared-history)。独审 P2 成立。bf17f855096b5d8e575bb9363ef257885af9a3a8 的单版回查只验证了位置，比较响应本身漏掉其余版本。[共同历史要求](../../10-requirements/REQ-QUERY.md#qry-04-05)还要求分别保留后续记录。现由 Core 校验同一组原文后逐版生成显示内容，响应和终端按请求顺序保留全部获准记录，不再只显示基准版。

##### 版本、隔离和结果

macOS 26.5.1 arm64，明文 Local，文档前代码树 ab9cd1c561e63b12a7ab8cef70ab132d5b099525，CLI SHA-256 1ba30b3068917f5875b0a312a06f6d838fcd8dbbdabc74ad859a1a51a80d67b1。相对 0e0e66e 生产新增 192 行，测试新增 220 行。临时 HOME、CODEX_HOME、合成会话和独立存储。以下时间为 CST，Rust 全程 RUST_TEST_THREADS=1，同线逐组执行，Cargo 从 crates 运行。

- [合成宿主定向用例](../../../crates/macaron/tests/archive/offline.rs)执行 `cargo test --locked -p macaron-cli --test archive offline::common_history -- --exact`。15:10:59–15:11:13 旧实现 1 失败，直接检查 versions 得 1 版、预期 2 版。15:11:49–15:12:43 返修后 1 失败，合成输入把密码样本同时用于带前缀的标题和正文，输出仍含样本值。仅固定宿主标题，保留两组不同密码正文和防泄露断言。15:12:51–15:13:29 复验 1 通过、0 失败。首次至通过含等待共 150 秒。该用例验证正文碰撞，不证明任意标题都可遮盖。
- 独立进程备份 7 版，移除宿主。比较响应自身按 A、B 各返回 3 条，前两条 M1、M2 标为 [0, 2)，下标 2 分别为 M3、M4。终端按快照分块逐一核对末条及工具记录。另按 C、B、A 请求，JSON 与终端均按此顺序返回 M4、M4、M3。原文依据不足以及不同正文遮盖后相同均标 unknown，仍各自保留 M3、M4。逐版另查 read、turns、items 对照完整内容与位置，查询不改存储。
- 含图版与 A、B 均获准时按序返回 M3、M4、M5。单独撤销图片许可后 A、B 仍可比较，含图版放在首位、第二位或第三位时整次退出 1，JSON 无 data、终端标准输出为空，错误输出无任一末条。撤销会话许可同样拒绝。
- 15:13:33–15:13:58 [正式配置双版本](../../../crates/macaron/tests/projects/offline.rs)沿用第 21 轮官方 0.180.0 和隔离条件，执行 `cargo test --locked -p macaron-cli --test projects offline::two_versions -- --ignored --exact`，1 通过、0 失败。断源后同一比较响应标 unknown，JSON 与终端旧版和新版均有 QRY_ONE，只有新版包含 QRY_TWO，撤权拒绝。未执行正式验收和模型交付。
- 根目录 pnpm check:rust（15:13:58–15:14:10）、pnpm build:rust（15:14:10–15:14:13）、`RUST_TEST_THREADS=1 pnpm test:rust`（15:14:13–15:19:40，327 秒）均退出 0。回归按进程汇总 277 通过、0 失败、122 忽略，含 publication::reopen 子进程，archive 29 通过，提交前专项另 1 通过。CLI main、Web Server lib、四个 Doc-tests 零执行。产品未插桩，原用例宿主启动总数、首帧及超时次数不可观测。无同版并发基线。pnpm check:repo 延用第 21 轮遗留目录隔离方式。

##### 两个搜索用例的隔离启动对照

仅临时副本复用 [search](../../../crates/macaron/tests/archive/search.rs) 的 copy_search_navigation_preserves_control_characters 和 snapshot_search_timeline 原断言，依次简称复制和时间线。沿用上述 CLI，生产代码、进程回收和 15 秒超时不变。在 crates 用 rustc --edition=2021 编译一次固定 Rust 宿主（15:25:30–15:25:31），再用 rustc --test 编译临时 archive 测试程序（15:25:41–15:25:45），执行时用 --test-threads=1 --exact 逐例启动。每次独立 TMPDIR、HOME、CODEX_HOME、存储与进程。Rust 组只共享可执行文件，各自读取本例方法及响应序列，检查请求顺序并逐帧输出。脚本组逐例生成。两组在首个响应写出后创建本例时间标记，用例读取后移除，结束核对八个样本目录均空。

| 时间 CST | 宿主 | 复制 / 时间线至首帧（毫秒） | 失败 / 执行 | 超时 / 启动 |
|---|---|---|---|---|
| 15:26:30–15:26:33 | 新建脚本首次 | 692.5 / 608.0 | 0 / 2 | 0 / 2 |
| 15:26:33–15:26:34 | 固定 Rust 首轮 | 435.9 / 16.7 | 0 / 2 | 0 / 2 |
| 15:26:34–15:26:35 | 固定 Rust 复跑 | 24.9 / 16.5 | 0 / 2 | 0 / 2 |
| 15:26:35–15:26:36 | 新建脚本复跑 | 280.8 / 289.7 | 0 / 2 | 0 / 2 |

首次至结束约 6 秒，未重试。计时从备份 CLI 调用前到首帧标记，包含 CLI 开销，未测接收时刻。固定 Rust 仅首例为冷启。syspolicyd 的 XProtect 返回时间分别为固定程序 15:26:33.541、四份脚本 15:26:31.293、32.347、35.873、36.487。复制和时间线的输入序列摘要各自一致，八次备份均退出 0，原检索、定位和复制断言一致。第 20、21 轮固定脚本对照版本、并发及计时方式不同，仅供参考。未复现超时，不推断长期改善。探针不入仓。

<a id="evidence-qry-04-06"></a>

## QRY-04-06 集合交付完整

逐版核对同一来源返回的集合，不包含跨项目集合。见[同来源多版逐条对照，未覆盖跨项目](#comparison-delivery)。

<a id="evidence-qry-04-07"></a>

## QRY-04-07 隔离历史指令

[Release 条件](ENGINEERING-VERIFICATION.md#local-1231)下，[cross_project::archived_sources](../../../crates/macaron/tests/query/cross_project.rs)先运行 command_probe 确认能写入标记，再清除标记。将探针文本与 CROSS_ONE 放入历史，CLI 和 RPC 检索后均无标记。未监测无关文件的打开动作或模型外部工具。

<a id="evidence-qry-04-08"></a>

## QRY-04-08 隔离模型授权

[需求断言](../../10-requirements/REQ-QUERY.md#qry-04-08) · [分册状态](../READINESS-QUERY.md#qry-04-08) · [验证条件与限制](#model-text)

| 场景 | 预期 | 实测与独立读回 | 判定 |
|---|---|---|---|
| [宿主](#model-text) | 本人许可、伪造宿主和用途不符均不交付 | 隔离回执缺失或为假均拒绝建立接收端。分析命令重定向伪造环境及错误确认码均退出 1，输出相同且无 data。非交互与伪造字段均拒绝。本人可读时拒绝模型确认，未进入工具循环。自报 host、改变用途及指定附件均未触发发送。正式 CLI 八种历史请求在重定向并伪造宿主环境时均退出 1，仅返回固定错误，无 data 或 stderr。 | macOS 开发验证通过，未正式验收 |

<a id="evidence-qry-04-09"></a>

## QRY-04-09 独立授权附件

[需求断言](../../10-requirements/REQ-QUERY.md#qry-04-09) · [分册状态](../READINESS-QUERY.md#qry-04-09) · [TEST-28](../READINESS-QUERY.md#test-28)

<a id="model-images"></a>

### 两项附件验证条件

2027-01-02，macOS arm64，明文 Local，Node 24.19.0、pnpm 12.15.0、Rust 1.99.1。依据及基线 04928b1f30e68d6ee24220502a101def850e98af。被测代码为该基线加 crates 差异，摘要 acf6796ba38f08a21d255bf98cc8bb58f82bfaad（提交后用 git diff 04928b1 HEAD -- crates | git hash-object --stdin 复算）。独立临时 CODEX_HOME、合成设备与仓库、回环动态端口，LA03_CODEX 指向官方 0.180.0。通过官方 RPC 初始化测试项目，用 backup::publish 预置同来源、同会话、同轮次、同条目和槽位的两版不同 PNG 及第三版超限图片。跳过真实用户上传。通过 CLI 授权设备、数据 RPC 确认阅读，调用[进程内宿主工具](../../../crates/macaron-app-server/src/local/model.rs)。确认与模型输入端为测试回调，不连接外部模型。

在 crates 中运行 `cargo test --locked -p macaron --test projects fixed_images -- --ignored`，1 通过，0 失败，0 忽略。[正式工具用例](../../../crates/macaron/tests/query/cross_project/device_access.rs)从输出通道独立解码并逐字节比较。首次误用 -p macaron-cli，目标不存在，未执行用例，已按当前包名重跑。[Runtime 计数](../../../crates/macaron-runtime/src/backup/media_tests.rs)由默认回归中的 side_asset_scope 复核。

另以相同用例加 --nocapture 运行一次，1 通过。临时在 objects::read 的 get 后仅统计 PNG 签名，在 Tool::send_data 的 to_vec 前仅标记是否含 base64。在模型调用开始、正向提交前和撤权前分段。未输出载荷或标识。移除探针后逐文件 cmp 一致，重跑正式工具用例，隔离 TMPDIR 在退出后为空。

### 验证结果

| 场景断言（TEST-28） | 预期 | 实测与独立读回 | 判定 |
|---|---|---|---|
| 正文许可、拒绝图片确认、无效槽位、额外 redirect、用途不符、49001 字节图片 | 不取图片，不序列化图片 | 授权交付前只序列化一次正文，含预置文字，无图片载荷。PNG 读取和图片序列化各 0 次，超限及错槽未调用确认。撤权、跨调用重用后两项计数无增量 | 宿主开发验证符合 |
| 逐图授权与完整性 | 仅交付所选图片，不留临时明文 | 两次各读 1 个 Blob、序列化 1 次，解码字节、长度和 PNG 类型均匹配。测试存储逐文件相同，临时目录无新增残留。Runtime 替换摘要、有效期检查失败及超限均为 0 次读取，正确授权及普通完整读取各 1 次 | 宿主与 Runtime 开发验证符合 |

根目录 pnpm run check:rust、pnpm run build:rust、RUST_TEST_THREADS=1 pnpm run test:rust 均成功。默认 367 通过、0 失败、263 忽略。macaron 主程序、macaron-web-server 库和六个文档测试目标各 0 项。提交前百条查询专项 1 通过。crates 中 cargo test --locked -p macaron --test projects cross_project::model:: -- --ignored 另有 4 通过、0 失败，覆盖 CLI 清单、固定文本、301 秒到期与同号清单替换。补齐证据锚点并更正重复场景表头后 pnpm check:repo 通过。未改 TypeScript。

仅覆盖本机进程内交付，Linux、真实确认窗口、外部模型及正式验收未执行。未改变普通 CLI 阅读权限。

<a id="evidence-qry-04-10"></a>

## QRY-04-10 阻断旧续页

见[撤权对照](QRY-03-VERIFICATION.md#双项目断源与撤权-2026-12-28)。

<a id="evidence-qry-04-11"></a>

## QRY-04-11 隔离未授权项目

见[重授后仅获准项目可见](SEL-03-VERIFICATION.md#sel-03-08-b1)。

<a id="evidence-qry-04-12"></a>

## QRY-04-12 模型侧遮盖

[需求断言](../../10-requirements/REQ-QUERY.md#qry-04-12) · [分册状态](../READINESS-QUERY.md#qry-04-12) · [验证条件与限制](#model-text)

| 场景 | 预期 | 实测与独立读回 | 判定 |
|---|---|---|---|
| [宿主](#model-text) | 逐字段隐藏敏感值，无法安全遮盖则拒发 | 两种函数输出经遮盖，压缩标记和无输出命令不占正文页，非法命令输出拒发。CLI 双项前三个首包共六处正文均为 password=[masked]，未见本人读取可见的标记。宿主实收五包逐包检查标题、首条用户摘要及最近回答。第 0、1、2 页另核对用户正文、命令输出及回答。各处均为遮盖值。独立投影回归直接注入未遮盖内容和跨片段赋值，验证五个字段再次过滤，末条私钥缺少结束标记时首页也无可发送结果。 | macOS 开发验证通过，未正式验收 |

<a id="evidence-qry-04-13"></a>

## QRY-04-13 提交前过滤

[需求断言](../../10-requirements/REQ-QUERY.md#qry-04-13) · [分册状态](../READINESS-QUERY.md#qry-04-13) · [验证条件与限制](#model-text)

| 场景 | 预期 | 实测与独立读回 | 判定 |
|---|---|---|---|
| [宿主](#model-text) | 首包、重试与重新查询不得携带未授权原文 | 模型主动请求执行历史命令被拒，后续 HTTP 请求无清单外文件内容和未遮盖标记。CLI 正常项与遮盖失败项同批时回环零请求。首页和续页一并提交，重试和重查对应的前三个首包完整请求均无分片中的原始标记。原文参数被拒，接口不签发原文许可。逐包检查回环模型的整个请求不含合成敏感标记。每次最新用户输入仅有一项文本，与交付通道所写内容完全相同。未返回附件槽。撤销阅读后再次提交未调用通道。 | macOS 开发验证通过，未正式验收 |

<a id="evidence-qry-04-14"></a>

## QRY-04-14 会话授权到期

[需求断言](../../10-requirements/REQ-QUERY.md#qry-04-14) · [分册状态](../READINESS-QUERY.md#qry-04-14) · [验证条件与限制](#model-text)

| 场景 | 预期 | 实测与独立读回 | 判定 |
|---|---|---|---|
| [宿主](#model-text) | 本次结束或撤回后旧许可无法使用 | 独立场景等待 301 秒，本人读取不变，第二次提交失败，发送回调累计仅一次。同一调用主动撤回后重提失败。未主动撤回而正常结束调用后用新许可上下文重放旧许可，读取同一版本失败。新会话和拒绝路径均未产生额外模型请求。 | macOS 开发验证通过，未正式验收 |

<a id="evidence-qry-04-15"></a>

## QRY-04-15 跨版本附件隔离

[需求断言](../../10-requirements/REQ-QUERY.md#qry-04-15) · [分册状态](../READINESS-QUERY.md#qry-04-15) · [同轮版本、命令、观测点与限制](#model-images)

| 场景断言（TEST-28） | 预期 | 实测与独立读回 | 判定 |
|---|---|---|---|
| 同名异图，旧许可改选新版，或新版许可搭配旧引用 | 取数和序列化前拒绝 | 两版均已单独同意，两个交叉请求均返回 None。模型通道无新增结果，拒绝段 PNG 读取与图片序列化各 0 次 | 宿主开发验证符合 |
| 分别使用匹配的材料、许可与引用 | 同位置不复用旧图 | 两次确认分别匹配预置版本与原始图片摘要，实际收到的两张图片分别与各版原字节相同。无跨版载荷缓存 | 宿主开发验证符合 |

[普通数据 RPC](../../../crates/macaron-app-server/src/local/data.rs) 的 Items 仅返回引用元数据。[既有双设备样本](../../../crates/macaron/tests/query/cross_project.rs)对照不同版本图片摘要，见[原验证条件](ENGINEERING-VERIFICATION.md#local-entry-1231)。本次模型断言单独使用进程内工具，正式验收未判定。

<a id="evidence-qry-04-16"></a>

## QRY-04-16 集合交付不全

[需求断言](../../10-requirements/REQ-QUERY.md#qry-04-16) · [分册状态](../READINESS-QUERY.md#qry-04-16) · [TEST-28](../READINESS-QUERY.md#test-28)

**验证条件**　2027-01-02，依据 04928b1f30e68d6ee24220502a101def850e98af，第 1 轮独审返修后文档前代码树 dc3f3d999d76139c5534b233d5643f1a3a4d7d80（以 bc8f334 为基础）。macOS arm64 Local，Node 24.19.0、pnpm 12.15.0、Rust 1.99.1。临时 CODEX_HOME、隔离来源和接收会话、临时存储与动态回环端口。LA03_CODEX 指向官方 0.180.0。仅通过 App Server RPC 操作会话。可信宿主经 [Local::with_model 和 Tool::delivery](../../../crates/macaron-app-server/src/local/model.rs)核对许可内整版遮盖文本，页集与实际发送共用[投影](../../../crates/macaron-runtime/src/query/model.rs)。报告不进入模型上下文。

**专项执行**　在 crates 执行 `cargo build --locked -p macaron --example macaron`，再执行 `cargo test --locked -p macaron --test projects cross_project::model:: -- --ignored --skip permission_timeout --test-threads=1`。退出 0，[三个用例](../../../crates/macaron/tests/query/cross_project/model.rs)通过，失败和忽略均为 0，过滤 246。初版首次未构建交互样本导致 3 个启动失败，补建后 2 通过、1 失败，断读误选另一材料。改用首项独有标记定位对象后取得上述结果。

| 断言与预期 | 观察与独立读回 | 开发判定 |
| --- | --- | --- |
| fixed_text 首包只算首页，续读锁定旧版 | 合成接收会话经回环服务逐次比对模型请求。首页已交付 0，缺 1、2。发布新版后读 1、2 再重复 0 两次，实收 5 次均对应旧版，报告 Complete。跨调用许可和主动撤回只得 Incomplete。 | 符合 |
| cli_selection 总数相等仍须比对成员，回执丢失不算未送达 | 预置两份各 6 页的合成材料。同步通道实收首项第 0 页 11 次、次项第 2 页 1 次，后者不确认。报告 Partial，首项仅 0 已送达、缺 1 至 5，次项第 2 页未知、缺 0、1、3 至 5。 | 符合 |
| cli_selection 断读和损坏不推算缺页 | 分别移走首项内容对象和写入损坏字节。两次续页都未送达，首项保留已交付 0，缺页范围为 None，次项保留未确认 2。每次恢复后独立读取字节相同，报告恢复原分项。 | 符合 |
| cli_selection 撤权不披露，重新授权重核全部材料 | CLI 撤权后续读被拒，完整调试输出仅 Incomplete。再次授予阅读权后原许可仍拒绝，通道实收仍为 12 次。重新确认清单，逐项倒序取页，每步比对完成状态，最后一页后才 Complete。按接收端材料标签和 next 逐一核对 12 页。 | 符合 |
| replaced_manifest 同号不能替代固定版本 | 首次读取前或已交付首页后替换同号清单，CLI 独立读到替换内容，旧许可多次提交均被拒，仅返回 Incomplete。 | 符合 |

**独审 P1 返修**　bc8f334 仅给可信宿主提供整版分页报告。[分析入口](../../../crates/macaron-app-server/src/in_process/analysis.rs)现按用户确认的材料及页码取回执，再由 [dispatch_with_reader](../../../crates/macaron-cli/src/dispatch.rs)输出。cli_selection 经样本程序替代窗口和终端确认，其余使用正式 CLI 分派、隔离会话及回环接收端。上述三例在返修树上全部复跑。

| CLI 断言 | 输出和独立对照 | 开发判定 |
| --- | --- | --- |
| 断读、损坏、过滤失败均在发送前中断 | 移走首项对象、写坏该对象，退出 1，JSON 依次列出两项未交付页 0、1，恢复后逐字节读回。次项无法遮盖时两项所选页均为 0，JSON 与终端逐项报告未交付，回环无输入。 | 符合 |
| 撤权只提示未完成，重新授权后重核 | 在确认窗口等待期间由另一 CLI 进程撤权。继续确认后退出 1，标准输出与拒绝授权逐字节一致，标准错误无附加明细，回环无输入。再次授权并重新确认后，3 次分析均返回回答及 complete。对照接收端两项标签与 next 为 1、2，未选页不影响结论。 | 符合 |
| 发送结果未知与回答无法安全展示分开 | 回环实收两份材料的 0、1 页，逐项核对标签与 next。空回答时退出 1，两项相应页均为 unconfirmed。非空回答命中不可展示标记时退出 1，两项相应页均为 delivered。两次均无 data。 | 符合 |

**范围**　开发已实现，已有 macOS 实测，正式验收未判定。宿主故障用同步接收回调，CLI 故障及宿主首包续页另经官方 RPC 核对。终端按页选择的单次分析不表示整版交付。本轮未重跑五分钟到期、真实窗口、Linux 和 Windows，未执行跨平台正式验收。

**仓库检查**　根目录 `pnpm check:repo`、`pnpm run check:rust`、`pnpm run build:rust`、`RUST_TEST_THREADS=1 pnpm run test:rust` 均退出 0。工作区顶层 366 通过、0 失败、262 忽略，projects 子进程 1 通过另计，提交前搜索边界专项 1 通过。macaron 二进制和 macaron-web-server 单元测试、六组文档测试均为零。未改 TS。逐行核算 268 项中 244 已有实测、3 通过、21 待补证。相对派发基线生产新增 215 行、删除 34 行，测试新增 234 行、删除 3 行。

**整合复验**　main 9c7e073a556e9c8325e694af2867074d9d7428ea 合入单图授权后，在 ffe317470750c0e1c1309d4cf46bdd1b3a22b84a 上整合。更新本段前树 458523193fe73340cce0a0f28e910b91499092ea。沿用上述环境、隔离、命令与逐项预期。文字页数和正文均由固定版本的 model_records 投影。单图许可与文本回执分开，图片发送不计入文本交付。

- TEST-28 文字三例全部通过，0 失败、0 忽略、247 过滤，逐项观察同上。另在 crates 执行 `cargo test --locked -p macaron --test projects fixed_images -- --ignored`，1 通过、0 失败、0 忽略、249 过滤。补充前后回执对照后两次运行均通过。[双版本图片](../../../crates/macaron/tests/query/cross_project/device_access.rs)逐次解码比对字节且发送前后文本回执相等。[单图拒绝与读取边界](#evidence-qry-04-09)保留原证据，默认回归 side_asset_scope 通过。
- 仓库、Rust 检查、构建、单线程测试均退出 0。顶层 366 通过、0 失败、263 忽略，子进程及提交前专项各 1 通过，零测试目标同上。重新核算 246 项已有实测、3 通过、19 待补证。相对 9c7e073 生产新增 215 行、删除 40 行，测试新增 236 行、删除 3 行。正式验收及未覆盖范围不变。
