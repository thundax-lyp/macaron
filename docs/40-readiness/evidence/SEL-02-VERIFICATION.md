# SEL-02 单会话可移植副本验收证据

[需求](../../10-requirements/REQUIREMENTS.md#req-sel-02) · [验收分册](../READINESS-SELECTION.md#sel-02) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

[第 5 节整合复验](#5-2026-12-27-s3-主线整合)覆盖明文 Local 已发布版本到 CLI 明文包的 Mac 开发子集。三端正式验收受阻。

| 场景编号 | 实测范围 | 验收状态 | 待补 |
|---|---|---|---|
| <a id="sample-sel-02-01"></a>SEL-02-01 | 单成员和共享图片、断源核验与[跨入口去重](#4-2026-12-27-跨入口去重) | 受阻 | 三端，工具混合历史及更大包 |
| <a id="sample-sel-02-02"></a>SEL-02-02 | [部分项目恢复后拒绝 Sync](#3-2026-12-27-部分快照补证)，核对所有成员 | 受阻 | 三端正式验收 |
| <a id="sample-bkp-01-02"></a>BKP-01-02 | 改名、追加、两版导出与两种顺序 | 受阻 | 三端，安全追加未实现 |
| <a id="sample-sec-02-03"></a>SEC-02-03 | 同机遮盖版和续写后重试 | 受阻 | 三端，其他入口 |
| <a id="sample-sec-02-04"></a>SEC-02-04 | 空白目标查询，恢复和单会话 Sync 拒绝 | 受阻 | 三端及项目级 Sync |

## 2. 2026-12-27 Mac 开发验证

### 版本与验证条件

- 基线 31d1c61286d0b36642879589d1f104a4099a3f93，暂存 crates 树 c18685282964da9acbf74488d0b42e98e06e11f9。新增生产 628 行、测试 590 行。macOS 26.5.1 arm64，Rust 1.99.1，Node 24.19.0，pnpm 12.15.0。官方 Codex CLI 0.180.0，App Server stdio，合成会话、回环 Responses，不访问真实账户。
- [TEST-09](../READINESS-SELECTION.md#test-09)、TEST-07、TEST-08。主测 [Core 单会话依赖隔离](../../../crates/macaron-core/src/backup/restore/single_tests.rs)，[CLI 专项](../../../crates/macaron-cli/tests/backup/package.rs)使用调试二进制及独立临时 HOME、CODEX_HOME、项目根和仓库。A 为发布者，B、C 各预置一条本机历史，遮盖反例另建空白目标。按 [MED-01 第 15 轮](MED-01-VERIFICATION.md#15-2026-12-27-git-发布整合)核对图片位置与授权。沿用 [RST-04 第 3～6 轮](RST-04-VERIFICATION.md#3-2026-12-26-阅读权限复验)的隔离驱动，未把 Local 撤权证据算作包内许可。

### 执行与复跑

根目录设 MACARON_HEADLESS_SHELL 为本机 Google Chrome 可执行文件、CODEX_HOME 为隔离临时目录、LA03_CODEX 为 /Volumes/storage/utm-data/setup/macaron-ci/bin/codex，LA12_CLI 为 crates/target/debug/macaron 的绝对路径。进入 crates 执行以下命令。

```sh
cargo test --locked -p macaron-core --lib single_pack
cargo test --locked -p macaron-cli --test projects single_pack -- --include-ignored --test-threads=1
cargo test --locked -p macaron-cli --test projects offline::restore::restart -- --ignored --exact
cargo test --locked -p macaron-cli --test projects offline::restore::media_roundtrip -- --ignored --exact
```

四次分别 2、3、1、1 通过，0 失败，过滤 22、20、22、22。后两项为 [Local 回归](../../../crates/macaron-cli/tests/projects/restore.rs)，包括原文拒写、重启、旧包及媒体位置和缺图处理。专项与全量重叠，不累加。

根目录两轮 `pnpm check:repo` 和 `pnpm run ci` 均退出 0，末轮覆盖帮助修改。Rust 按 test result 汇总 257 通过、0 失败、25 忽略。App Server lib、CLI main 和三个 crate 的 doc-tests 共 5 组零测试。TypeScript App 9、Web 17、启动器 6 通过，0 失败。调试 macaron SHA-256 为 6fea8d9ca0faca4e64f53834026b2312a4a21e3858554b4bdee6b4f66e29ba16。

开发初测中 fork 后额外 resume 返回 -32600，改为在同一宿主继续已加载分支。导出目录误判重叠，改查文件本身。新线程首次注入前读取失败，改用创建响应核对项目与空历史，注入后读回。首次续写前列表只有原成员，增加按 ID 重连及续写后分页核对。遮盖测试读取多级目录遇 IsADirectory，改用递归状态摘要。中间编译的转义和借用错误已修正。以上均重跑。

### 逐项实测

| 场景 | 预期与实际读回 | 本轮判定 |
|---|---|---|
| SEL-02-01 | T 继承父线程一轮，与父线程共用一张 PNG。父线程另有尾部，U 有独立标记。逐包遍历全部对象，解码并独立比对 SHA-256，图片恰 1 份。正文含前缀，无父尾、U 标记或两者 ID。移走原库、宿主和图片后 verify 退出 0，coverage 仅 T。thread read 还原相同图片，早晚各 2、6 条记录 | Mac 子集通过 |
| SEL-02-01 反例 | 缺原图授权报告 Denied。确认前破坏库中图片、错用导出确认均退出 1，无输出文件。破坏包、错版恢复答复均退出 1，成员及本地状态未变。Core 重算外层摘要后逐个移除依赖、夹带尾部、改来源、改原文证明或版本均拒绝。旧纯文本包校验及预览成功，映射、错误查询及附加字节拒绝 | Mac 子集通过 |
| BKP-01-02 | 改名产生新快照，记录段集合相同。追加两轮保留原段并增加 4 段。原库文件导出前后相同。两版分别在新目标首次恢复，回环请求的晚版新增内容仅出现在晚版目标 | Mac 子集通过 |
| SEL-02-02 | 两个目标原有线程的轮次和关联逐项相同，存储文件未变。单会话 Sync 退出 2。遮盖路径另核对基线仍缺失 | Mac 子集通过 |
| SEC-02-03 | 默认 mask 捕获含合成风险值的会话，强选 original 退出 1。遮盖包在来源机续写前后恢复均退出 1，queryOnly=true，无确认项。列表逐项核对轮次分别为 1 和 2，关联与配置未变 | Mac 子集通过 |
| SEC-02-04 | 移走源库，空目标查询仅见遮盖文本，无原值和后续新增。恢复和伪造确认退出 1，Sync 指定来源或线程退出 2。再次分页核对仍为空，配置、关联和基线未变 | Mac 子集通过 |

### 写入与恢复读回

- B 先晚后早。确认创建后重启核验同一目标和唯一关联，重试 reused=true。旧版前缀只补版本回执，最终两份回执。C 先早后晚。早版恢复和重试成功，晚版因无法安全追加退出 1，仅一份回执。**晚版未补入，不计成功。**
- 暂移成功回执时两端均因未决暂停，状态未变。还原测试回执后经独立 App Server 重连、续写一轮，回环请求含原图和恰一次前缀，无父尾。thread/list 分页及 thread/read、thread/attachment/list 核对各目标从 1 到 2 个成员，新增线程只有一份关联。续写后重试退出 1，无状态和列表变化。
- 仅本机开发，未测 Linux、Windows、真实模型、Desktop、跨机、原生旧轮重建、同步回源或远端后续删除。包依赖用户独立核对来源和摘要，未验证非可信发布者。覆盖已完成问答及受支持图片，4 MiB 以内。不推断加密、Git 或 S3 路径通过。

## 3. 2026-12-27 部分快照补证

### 版本与验证条件

基线 31d1c61286d0b36642879589d1f104a4099a3f93 到 2b99b34e5863b4ecc1aa962dba9d0e59ea6682ae 的首次静态自审核对 16 个文件，未发现代码问题。SEL-02-02 缺少先恢复部分项目快照再拒绝 Sync 的组合，首轮自审未通过。结束审查后补充 [single_pack_versions](../../../crates/macaron-cli/tests/backup/package.rs) 和 [partial_project](../../../crates/macaron-cli/tests/restore/import.rs)。本轮 crates 树 46b308e9242e6d0bcd75a781d4530e4517f532e4，测试增加 78 行，累计生产 628 行、测试 668 行。Core 和 CLI 生产树与第 2 节完全一致，沿用其环境及 Local 既有两项回归。

### 执行与读回

按第 2 节设置环境，进入 crates，先运行 `cargo test --locked -p macaron-cli --test projects single_pack_versions -- --ignored --test-threads=1`，1 通过、22 过滤。补入独立包恢复后再拒绝 Sync 的读回后，执行第 2 节前两条命令，Core 2 通过、22 过滤，CLI 3 通过、20 过滤，均 0 失败。

| SEL-02-02 操作 | 预期和实际结果 |
|---|---|
| A 三个成员，不提供图片授权，backup --project S --redaction original，核对后追加原文确认 | 两个共享图片的成员跳过，只有无图的 U 被发布。退出 1，published=true，skipped=2 |
| 隔离目标 D 预置一条本地线程，加入测试库并绑定。分页记录原成员的轮次和关联，读取设备基线与仓库文件 | 恢复前 1 个成员，基线缺失。固定上述版本执行 restore --snapshot V --map S OLD NEW 并确认，因部分覆盖退出 1。skipped=2，baselineAdvanced=false，唯一结果为 U，prepared=true，association=verified |
| 独立宿主按目标 ID 读回 thread/read 和 thread/attachment/list，分页遍历项目 | 目标归属 D，关联 1 份。原有成员轮次和关联不变，列表无其他成员。未续写的目标可仅按 ID 发现。配置、身份状态摘要未变，基线仍缺失，存在恢复回执 |
| 随即 sync --thread U，重复上述读回 | 参数预检退出 2。分页成员、已覆盖线程的轮次和关联、未覆盖成员、恢复回执及仓库文件与请求前一致，基线仍缺失。B、C 在独立包恢复和续写后同样拒绝单会话 Sync，再次核对状态及全部列出成员未变 |

结论为 SEL-02-02 Mac 开发断言通过。未验证 Linux、Windows 或完整项目级 Sync，三端正式验收仍受阻。

本轮根目录 pnpm check:repo、pnpm run ci 均退出 0。Rust 257 通过、0 失败、25 忽略，5 组零测试同第 2 节。TypeScript 9、17、6 通过，0 失败。调试 CLI SHA-256 与第 2 节一致。

## 4. 2026-12-27 跨入口去重

首轮独审 P1 成立。73c904e0c9f270a6338be2f2da47cc261804b790 的正式与独立包回执键不同，切换入口时可能重复创建。返修后 crates 树 8453181c9fe1fa5f32d336121bf75a9c150190e4。相对 31d1c612 生产 768 行、测试 777 行，合计 1545。保持第 2 节隔离环境、版本及验收边界。SEL-02-01、TEST-09 新增[双向样本 both](../../../crates/macaron-cli/tests/restore/import.rs)。

- 首次交叉测试在续写 resume 收到 -32600，重复一次仍失败。补齐隔离目标的回环模型配置后通过。先单跑第 3 节的 single_pack_versions，再按第 2 节四条命令和 `cargo test --locked -p macaron-cli --test projects offline::restore::project_plan -- --ignored --exact` 复验。最终五条命令分别 2、3、1、1、1 通过，0 失败，过滤 22、20、22、22、22。
- 同一发布者、同一早版共享图线程。两组目标分别预置一条无关会话。正式路径为 restore --thread T --snapshot V --replica A，包路径为 restore --source FILE，均映射 S OLD NEW。CLI 各次请求确认退出 1。将 CLI 确认交给相同 Core 执行入口，通过包装官方 stdio Transport 计数，不保存帧内容。确认阶段核对 Core 结果，未用进程退出码替代 RPC 计数。

| 顺序 | 确认前与确认后 | 重连、续写及拒写 |
|---|---|---|
| 正式后独立包 | newThread 从 true 到 false。第二次 success、reused 为真，目标 ID 相同，association=verified。累计 start 1、inject_items 1 | 重启续写请求仅一份前缀和预期图片，无父尾及晚版新增。再次导入 success=false，累计仍各 1 |
| 独立包后正式 | 同一组两次返回同一目标 ID，首次新建，后次复用且唯一关联已核实。累计 start 1、inject_items 1 | 重启后核对同样的上下文，正式恢复重试 success=false，累计仍各 1 |

两组交叉成功前后、续写后拒写前后分别比较项目分页成员、线程轮次、原生关联、配置和两类回执。续写后各有原成员和新增目标各 1，原成员未变，目标关联各 1，设备基线始终缺失。仅证明同版可核实目标的双向去重；缺少联合摘要的既有回执不跨入口猜测复用，仍需保留原目标。三端正式验收未执行。

本轮调试 CLI SHA-256 为 a838327835728081ee667bb50529d6a82bbaafda823623d3a8790bb079e1521a。pnpm check:repo 与 pnpm run ci 退出 0。Rust 257 通过、25 忽略、5 组零测试同第 2 节，TypeScript 9、17、6 通过，均 0 失败。

## 5. 2026-12-27 S3 主线整合

第 4 节返修提交 b19101553512b75c853a43a0498e3fcf5d71be1e 整合 #70 主线 264f35e924b8c99921f61a95d032384b60c09ec9。保留两套测试注册、BKP-01 的双方证据及缺口。复核参数表、帮助、远端存储分派和恢复路径。正式恢复经 remote::Store 选择 Git 或 S3，固定版本导出仍限明文 Local。相对新 main 的新增量为生产 768、测试 777，共 1545 行。

被测 crates 树 823b94db35454326376804c099959cbff12a0b7e，调试 macaron SHA-256 为 76b3c480e34fa8eeac01b3b9e22b8da5d5a61884fb68c0a28eb570f6f28a157e。沿用第 2 节 Mac 环境。专项 PATH 首项为指定 0.180.0 所在目录，另设临时 CODEX_HOME。MACARON_RUSTFS 指向独立下载并校验的 RustFS 1.0.7，程序 SHA-256 为 05646b53bc37cc8d0c418158859cfd42a12cfbc2f2bf0588edc1612c506094ef，与 [S3 隔离服务](CFG-01-VERIFICATION.md#s3-隔离服务-2026-12-27)一致。仅本机动态回环服务、临时桶和合成凭证。

根目录 pnpm check:repo、pnpm run ci 退出 0。Rust 258 通过、30 忽略、0 失败，5 组零测试同第 2 节。TypeScript 9、17、6 通过，0 失败。在 crates 执行以下补测。

```sh
cargo test --locked -p macaron-core --lib single_pack
cargo test --locked -p macaron-core --lib s3:: -- --include-ignored --test-threads=1
cargo test --locked -p macaron-cli --test projects -- --include-ignored --skip publication::reopen --skip ::driver --skip project_hundred --test-threads=1
```

分别 2、3、21 通过，0 失败，过滤 25、24、4。reopen 子进程另两次各 1 通过，driver 由父用例驱动；未跑百线程容量。复验 SEL-02-01～02、BKP-01-02、SEC-02-03～04，逐项预期与读回同第 2～4 节。两个跨入口顺序仍各创建及注入一次，续写后拒绝再次引入，成员、回执和基线对照一致。S3 条件发布、命名空间、故障样本与 [s3_restore](../../../crates/macaron-cli/tests/projects/s3.rs) 通过，另覆盖 Local、加密、Git 与媒体回归。未测真实云服务或三端正式验收。
