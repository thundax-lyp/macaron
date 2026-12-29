# SYN-03 恢复前汇总多来源候选并排除越权版本

[需求](../../10-requirements/REQUIREMENTS.md#req-syn-03) · [验收分册](../READINESS-SYNC.md#syn-03) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

仅验证 macOS 明文 Local 开发预览。[首轮记录](#开发验证)及[最新复验](#拒绝响应校验)不改变正式验收状态。

| 场景编号 | 适用条件 | 验收状态 | 判定依据 | 剩余缺口 |
|---|---|---|---|---|
| <a id="sample-syn-03-01"></a>[SYN-03-01](../READINESS-SYNC.md#old-syn-03-01) | 空白目标 | 受阻 | 三来源四项目、共享项目两个会话 | Restore 执行与 Sync 发布 |
| <a id="sample-syn-03-02"></a>[SYN-03-02](../READINESS-SYNC.md#old-syn-03-02) | 固定或默认范围 | 受阻 | 项目、设备、快照和批次限定，见[部分批次](#部分批次) | 执行读回 |
| <a id="sample-syn-03-03"></a>[SYN-03-03](../READINESS-SYNC.md#old-syn-03-03) | 同一会话分叉 | 受阻 | 每会话三版，一处待选择标记 | 选主次数、跨设备独立决定 |
| <a id="sample-sel-03-02"></a><a id="sample-sel-03-03"></a>[SEL-03-02](../READINESS-SELECTION.md#old-sel-03-02)、[SEL-03-03](../READINESS-SELECTION.md#old-sel-03-03) | 来源策略复用 | 受阻 | 临时来源去重与越权拒绝 | 正式 Sync，含本机与重名对照 |

<a id="开发验证"></a>
## 2. 2026-12-29 开发验证

### 版本与验证条件

- 基线 `03d22424b25f079721818876dee939b483d28547`，被测 Rust 差异 `git diff 03d22424 HEAD -- crates | git hash-object --stdin` 为 `fc1a2010a6942c3c04322ab219743ccbfc1d41e9`。macOS 26.5.1 arm64，Cargo 1.99.1，pnpm 12.15.0。
- TEST-17、TEST-20 的候选预览子集。[专项用例](../../../crates/macaron-cli/tests/sync/candidates.rs)用临时 HOME、CODEX_HOME 与 Local 存储。官方 Codex 0.180.0 stdio 初始化后通过 project/create、thread/start、turn/start 和本机回环模型创建合成样本。版本对照另用 Core 合成发布与完成记录，未读取原生持久化数据。
- 三个独立的同数据集空库分别发布 A 和 Default、Default 和 C、D，再合并测试库发布对象和设备引用。空白接收端授权三台。此样本不验证已有批次的首次加入。

### 执行与复跑

在 crates 目录设置临时 CODEX_HOME，LA03_CODEX 指向上述原生可执行文件。执行 `cargo test -p macaron-cli --test projects syn03 -- --ignored`。每轮重建样本，结束后移除临时测试目录。CLI 使用 `restore --candidates --dry-run --json`，RPC 使用本机 DataServer 的 Initialize 和 RestoreCandidates。

| 断言 | 预期与实测 | 结果 |
|---|---|---|
| 三来源汇总 | 逐个比对 5 个原生会话 ID，4 个项目均出现，共享项目 2 条。限定该项目及第二、第一、第二台只得 2 条。首批固定为第一台的 2 个项目 | 符合 |
| 判同与选择 | 两条合成会话各有 A、B、D、B 四处发布，比较键各异。逆序并重复来源后输出一致。逐版比对来源 UUID、项目与快照，位置数分别为 1、2、1，各有一个 choiceRequired，无确认项 | 符合 |
| 来源变化 | 未授权同版无设备和快照泄露。授权后并入 B，排除后同一 RPC 连接返回初始集合。排除时显式设备拒绝，固定已授权快照仅 1 处，撤权后 CLI 退出 1，原连接固定读取也拒绝 | 符合 |
| RPC 边界 | Read、Both、Publish、Sources、SyncPreview 旧令牌均无法调用，新令牌无法调用 RestorePreview。跨项目、空数组、null、混入未知 UUID、混用快照与来源及确认参数均拒绝。270 成员 CLI 结果超过 65536 字节，RPC 返回错误，无截断结果 | 符合 |
| 不完整 | 移除已选设备引用，默认 CLI 退出 1，无数据，显式其余范围保持不变。另移除一个成员回执，CLI 退出 1，只保留可核实的另一成员，complete=false，RPC 数据相同 | 符合 |

### 写入与恢复读回

每次 CLI 预览前后递归比较 .macaron 文件摘要及测试库逐文件字节。RPC 正向和非法参数组也做前后对照，均相同。来源配置操作另由后续独立 CLI 或原 RPC 连接重读。无恢复写入、选主、发布或基线推进，未执行重启恢复。

### 限制与复验

初轮低层发布缺少完成记录，Restore 拒绝。补齐合成完成记录后 versions 单测通过。多项目初轮及诊断重跑在已有批次库加入发布时失败，改用同数据集独立空库后 projects 单测通过。最终专项 2 通过、0 失败、93 过滤。另跑 sel03::single_device 基线对照 1 通过。未进行正式验收、跨平台验证、真实数据或远端存储测试。

根目录 pnpm check:rust、pnpm build:rust、pnpm check:repo 通过。pnpm test:rust 首轮汇总外壳使用 zsh 只读变量 status 退出 1，测试日志完整。修正汇总变量后以独立临时 CODEX_HOME 复跑，退出 0，两轮均 269 通过、0 失败、109 忽略。零测试目标为 App Server 库单元、CLI 主程序单元和三个 crate 的文档测试。按新增行统计，生产 312/460，测试 406/490，总计 718/950，不含文档。未运行 TypeScript、全量 CI 或 GitHub 审阅。

<a id="部分批次"></a>
## 3. 2026-12-29 固定部分批次复验

首轮静态自审覆盖基线 03d22424 至 19542ca5 全部 12 个文件。P2 指出固定批次只看已覆盖项目，遗漏批次自身的 partial。修复后同基线 Rust 差异摘要为 `7d70d73b5bf5c63ece862ed65c82058426d7626c`。沿用第 2 轮环境、隔离和复跑命令，重建全部样本。生产新增 313 行，测试新增 456 行，合计 769 行。

SYN-03-02 新增 partial_batch。在临时目录通过官方 RPC 创建并绑定第二项目，调用 project/delete 移除它。CLI 确认原文备份退出 1，published=true，gaps 包含被移除项目。另起 CLI 进程固定返回的批次 ID，退出 1，complete=false，仅含第一项目，首条会话与预置 ID 一致。独立签发的 RestoreCandidates 返回 success=false，data 与 CLI 相同。改用第一项目快照 ID 后退出 0，complete=true。CLI 和 RPC 预览前后本机配置树摘要及测试库字节一致。未执行恢复写入。

专项 3 通过、0 失败、93 过滤。验收缺口同第 2 轮。
根目录 pnpm check:rust、pnpm build:rust 和 pnpm test:rust 均退出 0。工作区 269 通过、0 失败、110 忽略，5 个零测试目标同第 2 轮。

<a id="混合快照"></a>
## 4. 2026-12-29 部分采集与遮盖版复验

静态复审 03d22424 至 a1a28b1 确认批次修复，另发现两项 P2，部分采集时整版跳过、遮盖版缺少跳过原因。改为共用逐成员原文证明，历史检索继续要求项目采集完整。按第 2 轮同基线和命令核对 Rust 差异摘要 `175459a82af47528fc6bb83b45b0eafe0e052101`。新增生产 360 行，测试 539 行，较原分项分别少 100 行、多 49 行，合计 899/950。

沿用第 2 轮环境及专项命令重建样本，3 通过、0 失败、93 过滤。SYN-03-02/03 的 versions 用例增加两个独立设备。混合快照含 a 的 B 版原文、b 的遮盖版，第三个成员元数据无效。另一设备两项均遮盖。CLI 与同一连接的 RestoreCandidates 逐项对照如下。

- 混合来源与完整来源的 A、B 版共同预览。CLI 退出 1，complete=false，不显示未发布成员。a 有两版，choiceRequired=true，其中 B 版保留两处设备和快照引用。跳过清单仅有混合快照的 b，原因为 maskedOnly。
- 只选两项均遮盖的设备，CLI 退出 1，候选线程为空，跳过两项均为 maskedOnly。另移除成员回执时原因为 unreadable。两类 RPC 数据与 CLI 一致。本机配置树摘要及测试库存储字节不变。
- 将同一混合快照交给 #91 的 search_snapshots，success=false，命中版本 equivalence=unknown。未因 Restore 支持逐项判同而扩大历史检索判同范围。

同环境在 crates 执行 `cargo test -p macaron-cli --test projects qry03 -- --ignored --test-threads=1`，5 通过、0 失败、91 过滤。根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0，269 通过、0 失败、110 忽略，5 个零测试目标同第 2 轮。未执行选主、恢复写入及正式验收。

<a id="相邻记录缺失"></a>
## 5. 2026-12-29 相邻原文完成记录缺失复验

静态复审核对 03d22424 至 87af50b 全部 13 个文件，确认第 4 轮两项修复。另发现 P2，相邻历史完成记录缺失会阻断已核实的当前快照。修正后同基线 Rust 差异摘要为 `4b99fde9c7d2195eb6c4b2fc6a7499b90389e7af`，生产新增 362 行、测试 571 行，较原分项少 98 行、多 81 行，总计 933/950。

SYN-03-02 使用第 2 轮环境及命令。新增 missing_companion，用一条合成会话先后发布原文和默认遮盖表示。两个快照 ID 不同，正常默认预览引用前一版原文。仅移除其发布完成记录，CLI 默认预览退出 0，返回最新快照 ID 和原会话 ID，RPC 结果相同。显式固定旧版时 CLI 退出 1 且无数据，RPC 拒绝。两入口预览前后配置树摘要和存储字节相同。首次运行 3 通过、1 失败，测试误读单项目回执为批次数组，改读 data.snapshotId 后 4 通过、0 失败、93 过滤。

本轮仅改 Restore 相邻版本选择，未改逐成员证明及历史检索，沿用第 4 轮 #91 专项证据。正式验收缺口不变。
根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 通过，269 通过、0 失败、111 忽略，5 个零测试目标同第 2 轮。

<a id="相邻回执缺失"></a>
## 6. 2026-12-29 相邻原文逐成员读回复验

静态复审核对 03d22424 至 31c76f9 全部 13 个文件，确认完成记录缺失时的回退，指出仍须验证相邻原文成员回执。改为仅采用实际读回通过的相邻同版原文，其余逐成员核对当前版本。合并样本库复制和批量发布的重复准备代码。同基线 Rust 差异摘要 `c246d415cfb36010b37cbd38937ef00c14b30f2e`，生产新增 384 行，测试新增 566 行，较原分项少 76 行、多 76 行，合计 950/950。

SYN-03-02 沿用第 2 轮环境和命令，专项 4 通过、0 失败、93 过滤。missing_companion 分别移除原文成员回执、发布完成记录，每次恢复原文件后再测下一种。两次默认 CLI 均退出 0、complete=true，快照引用为当前版，线程为原合成 ID，RPC 数据一致。固定旧版均退出 1。仅缺回执时 complete=false，跳过原因为 unreadable，RPC 数据一致。缺完成记录时 CLI 无候选数据，RPC 拒绝。每次预览前后配置树摘要和测试库存储字节相同。#91 检索代码与第 4 轮一致，沿用其回归证据，正式验收缺口不变。
根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0，269 通过、0 失败、111 忽略，5 个零测试目标同第 2 轮。

<a id="双成员回退"></a>
## 7. 2026-12-29 双成员相邻版本回退

静态复审 31c76f9 至 18cb0aa 的 6 个文件，未发现新增实现缺陷，指出第 6 轮单成员样本不能区分逐项和整版回退。本轮只调整测试及证据，合并重复参数构造，生产代码与第 6 轮相同。第 2 轮同基线 Rust 差异摘要为 `0208cc71809b0ef9d5d4b19c32358325eba70bcb`，新增生产 384 行、测试 560 行，较原分项少 76 行、多 70 行，合计 944/950。

沿用第 2 轮环境及命令，专项 4 通过、0 失败、93 过滤。SYN-03-02 的 missing_companion 在同项目创建两条合成会话，分别发布原文和默认遮盖表示。先检查默认取相邻原文，再依次注入以下故障，轮间恢复原文件。每轮按原生 ID 排序，逐行核对完整候选对象。

| 故障 | 默认 CLI 和 RestoreCandidates 实测 | 固定相邻旧版 |
|---|---|---|
| 仅移除第一成员旧版回执 | snapshots 两处，第一成员引用当前版，第二成员仍引用相邻原文 | CLI 退出 1，complete=false，跳过原因为 unreadable，RPC 数据一致 |
| 移除旧版完成记录 | snapshots 一处，两成员均引用当前版 | CLI 退出 1，无数据，RPC 拒绝 |

默认 CLI 均退出 0，complete=true，skipped 为空。两个成员各一个版本且仅一处 location，均无选择标记。RPC 的 data 与 CLI 完全相同。各次 CLI 以及每组 RPC 前后配置树摘要和测试库存储字节相同。沿用第 4 轮 #91 证据，未执行正式验收。
根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0，269 通过、0 失败、111 忽略，5 个零测试目标同第 2 轮。

<a id="首次同步整合"></a>
## 8. 2026-12-29 首次同步整合复验

第 7 轮静态复审及独审通过的 54d5c4f 在 PR #93 合并前遇到 #92 合入。整合基线 `cc914d2541eb0e2bc6dfb6b9d5edaadbec6cda54`。按 `git diff cc914d25 HEAD -- crates | git hash-object --stdin` 核对被测差异 `2bf046172356cb7eb1e3a76bab4142cd4ae21ad7`。生产新增 388 行、测试 561 行，比原分项少 72 行、多 71 行，合计 949/950。

保留 Sync 正式操作、预演和来源策略，候选复用 #92 的 representation，固定版本禁用相邻选择。默认选中相邻原文时另保留当前版本做逐成员回退。Sync 令牌加入候选越权拒绝对照。保留双方 CLI 参数、独立业务 RPC、测试注册、接口、Readiness 和历史证据。

沿用第 2 轮 macOS 隔离条件，在 crates 运行 `cargo test --locked -p macaron-cli --test projects -- --ignored qry03:: sel03:: syn01_risk joined_first_original project_plan --test-threads=4`。首轮 41 通过、1 失败、67 过滤。project_plan 在 restore.rs 第 1657 行受限来源预览返回 None。未改代码，改用 `cargo test -p macaron-cli --test projects -- --ignored --exact offline::restore::project_plan --test-threads=1`，1 通过、108 过滤。重新执行原组合，42 通过、0 失败、67 过滤。首次失败原因未确认，保留为复现风险。

四项候选预览均通过，含新 Sync 令牌拒绝、双成员逐项来源与固定旧版读回、混合快照、部分批次及配置和存储不变对照。组合同时覆盖 #91 检索、#92 首次同步及原有项目恢复。根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 通过，269 通过、0 失败、123 忽略，5 个零测试目标同第 2 轮。未验证候选选主和执行，正式验收状态不变。

<a id="拒绝读回"></a>
## 9. 2026-12-29 非法来源拒绝读回

静态复审 cc914d2 至 cfd91e7 的 13 个文件，未发现新增实现缺陷，指出 CLI 仅断言退出 1 无法区分拒绝与部分预览。本轮仅加强断言并更新证据。沿用第 8 轮基线和摘要命令，Rust 差异摘要 `2d9f00f544b4951919916564dee8ccd19791a7ed`，生产 388 行、测试 562 行，较原分项少 72 行、多 72 行，总计 950/950。

SYN-03-02、SEL-03-03 同第 2 轮环境及专项命令，4 通过、0 失败、105 过滤。versions 中混入未授权设备、固定未授权快照、显式指定已排除设备、撤权后固定旧快照，四项均退出 1 且 data 为空，无候选、来源引用或默认范围回退。原有逐文件只读对照均通过。生产代码未变，沿用第 8 轮跨模块组合证据。

根目录 pnpm check:rust 和 pnpm build:rust 通过。pnpm test:rust 首次执行到 web.rs 第 48 行出现 AddrInUse，累计 18 通过、1 失败、2 忽略、1 个零测试目标，退出 101。隔离环境下在 crates 执行 `cargo test --locked -p macaron-app-server --test web independent_lifetimes_and_rebind`，1 通过、4 过滤。未改代码重跑 pnpm test:rust，退出 0，269 通过、0 失败、123 忽略、5 个零测试目标同第 2 轮。正式验收缺口不变。

<a id="拒绝响应校验"></a>
## 10. 2026-12-29 拒绝响应校验

静态复审 cfd91e7 至 8cebd24 指出，测试辅助函数在 stdout 无法解析时也返回 Null，第 9 轮仅断言空 data 可能误判。沿用第 8 轮基线和摘要命令，Rust 差异摘要 `ce511ee8add2f00004f11372639e7516878b97f9`，生产 388 行、测试 562 行，合计 950/950。本轮未改生产实现。

SYN-03-02、SEL-03-03 重新执行第 2 轮专项命令，4 通过、0 失败、105 过滤。先确认 stdout 可解析为 JSON 对象并检查 schemaVersion、响应类型和 success，再取 data。混入未授权设备、固定未授权快照、显式指定排除设备、撤权后固定旧快照，四次均得到 schemaVersion=1、success=false、error 为字符串、data 为空的响应，退出 1，无确认、无候选和来源引用。合法的部分预览也退出 1，但 data 为对象。前后配置及存储读回一致。

pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0，269 通过、0 失败、123 忽略，5 个零测试目标同第 2 轮。整合回归沿用第 8 轮，正式验收状态不变。
