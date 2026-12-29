# RST-03 正式 Local 单项中断续办

[场景矩阵](../INDEX.md) · [当前状态](../CURRENT-READINESS.md#逐项需求状态) · [前置回归](RST-04-VERIFICATION.md#6-2026-12-26-pr-62-返修复验)

## 1. 当前结论

[第 2 轮](#2-2026-12-26-mac-开发验证)及[来源推进复验](#3-2026-12-26-来源推进复验)为 macOS CLI 开发证据。[第 4 轮](#4-2026-12-28-较新会话版本与旧目标)补测独立包与 Local 的新旧版本接收、重试和旧线程保留。[第 5 轮](#5-2026-12-28-回执缺失与会话隔离)补齐晚版回执整组缺失、损坏隔离及加密包降级拒绝。[第 6 轮](#6-2026-12-28-可解析的错误归属)补齐归属身份错置的隔离验证。[第 7 轮](#7-2026-12-28-中间版本回执缺失)覆盖中间版本交接文件整组缺失，保护以独立登记仍在为前提。[第 8 轮](#8-2026-12-28-双重丢失与接收清单)补验交接与登记同时丢失、接收清单仍在时拒绝推进。[第 9 轮](#9-2026-12-28-配置内-local-连续登记)补齐同库无需复制时的连续登记。正式验收受阻。三端预期相同，Linux、Windows 和正式九组合本轮未执行。

| 场景 | 已验证子集 | 缺口 |
|---|---|---|
| <a id="sample-rst-03-01"></a><a id="sample-rst-03-03"></a>RST-03-01、RST-03-03 | 锁竞争、跨实例占用、用户新增、补关联、资源损坏和丢响应 | 真实 Desktop 并发及其他平台 |
| <a id="sample-rst-03-02"></a>RST-03-02 | 共享图片、追加两轮、独立目标、反序复用及回退拒绝 | 复杂分叉和跨平台 |
| <a id="sample-rst-04-02"></a><a id="sample-rst-04-04"></a>RST-04-02、RST-04-04 | 列表缺失、重复归属、分阶段断连 | 其他宿主、跨平台 |
| <a id="sample-rel-02-02"></a><a id="sample-rel-02-03"></a>REL-02-02、REL-02-03 | 重启后单项复核、已完成跳过、保留续写 | M1 项目混合中断联验 |

## 2. 2026-12-26 Mac 开发验证

### 版本与环境

基于 b36b5ef2d42afa3c660af4570a442672781f5a4c 的本轮工作区，debug macaron SHA-256 为 d223196b277e2e7cf702eabba12199bac2e5584948191a21d88e5fa81c714143。macOS 26.5.1 arm64，Codex 0.180.0，官方 App Server stdio experimentalApi。测试独立 HOME、CODEX_HOME、项目和 Local 仓库，合成两轮原文、回环模型、断源副本。仅经 RPC 检查原生状态。按 Git 增行计生产 282 行、测试 245 行（含 Core 内联 49 行）。

### 命令与读回

在 crates 目录运行以下命令。与 CI 的交集不重复汇总。

```sh
export LA03_CODEX=/Volumes/storage/utm-data/setup/macaron-ci/bin/codex
export LA12_CLI="$PWD/target/debug/macaron"
cargo test -p macaron-cli --test projects -- --include-ignored --skip publication::reopen --test-threads=1
cargo test -p macaron-app-server --test local official -- --ignored
cargo test -p macaron-cli --test storage_config -- --include-ignored --test-threads=1
```

projects 7 通过，另两次 reopen 子进程各 1 通过。local official 1 通过，storage_config 25 通过，均无失败。[真实入口测试](../../../crates/macaron-cli/tests/projects/restore.rs)的 restart 为一个用例，以下为内部断言，按 TEST-10～13、TEST-34 复核。

- 创建、注入、关联分别在发送前阻断及实际成功后丢响应，共六个隔离目标。创建和注入四组均冻结，重试工厂禁止重连，撤权后阅读失败，意图文件集合和字节不变。嵌套同项请求均未取得锁。断点是传输故障模拟，未模拟磁盘掉电。
- 两组关联中断独立查询分别为零条和一条，目标均无可见轮。另一实例 resume 持有写权时观察端显示 notLoaded，补关联被拒，文件与空关联不变。释放后补齐并阻断交接后重连，下一次 CLI 复用原 ID。丢成功响应组保留原关联 ID，两个样本均只增交接记录，反查唯一非归档 owner，列表未列出但按 ID 可读。再次执行文件及关联不变。另一线程添加同键后读回两个 owner，重试冻结。
- 复用已准备目标，重启续聊首轮回环请求中两轮历史各一份。用户新增后在线及重启重试均暂停，独立读回用户轮次一致。副本文件逐字节对照。按 #62 结构构造旧回执，匹配时复用且文件不变，错配时冻结。未运行旧版二进制升级。
- [Core 判定](../../../crates/macaron-core/src/backup/restore/recovery.rs)补充跨页多归属、载荷冲突、重复游标、活动与 interrupted 状态。独占仅按本轮官方宿主竞争结果判断，未证明任意外部进程的全局空闲。

### 工程检查

根目录设置 MACARON_HEADLESS_SHELL 指向本机 Google Chrome，运行 pnpm run ci 通过。Rust 按结果行含子进程 240 通过、0 失败、11 默认忽略。App Server 库、CLI 主程序和三个文档测试目标共 5 个零测试。TypeScript App 9、Web 17、启动器 6 通过，含隔离 Chromium。未单跑系统凭证 Chromium 用例。文证更新后另跑 pnpm check:repo。

## 3. 2026-12-26 来源推进复验

RST-03-03、RST-04-04、REL-02-02～03，TEST-13、TEST-34。环境、隔离、命令与第 2 轮一致。首轮只读自审未发现问题，独审指出持久化意图误含当前目录头。基于 8bf8f62308bc458b781f8e8906e16a201bceb41c 返修，debug macaron SHA-256 为 2cb8869a10f9b37db712ffb0e43712801831928152677db5d2e31ec904ef3dc1。跨次身份保留选定版本及完成证明、来源目录身份、目标绑定、宿主、工作目录和映射。本次确认与执行另核对实时目录头。

在 crates 目录沿用 LA03_CODEX，执行 `cargo test -p macaron-cli --test projects retry_pinned_version -- --ignored`。[新用例](../../../crates/macaron-cli/tests/projects/restore.rs)初次复现 1 失败，V2 发布后 V1 无确认项。修复后负例准备阶段两次和一次诊断均遇正式备份拒绝发布缺失成员，改用下述独立夹具，最终 1 通过。

- 两个独立宿主及 Local 库，来源正式发布 V1，目标注入成功并在发送关联前断开。来源增加一轮并发布 V2，旧确认退出 1，回执不变，按 ID 查关联为空。重新确认 V1 后仍为原 ID，只增交接记录。独立读取关联一条、唯一非归档 owner、来源库字节不变。重试传输层禁止创建和注入。
- 再追加用户轮发布 V3。已交接的 V1 在禁止接管和写关联的连接上复用，CLI 重试返回同一 ID，回执与关联未变。
- V4 正式加入第二条线程，随后通过官方 RPC 将第一条移出项目。CLI 拒绝据此推断删除，原确认不变。通过隔离 Local 适配器追加只含第二成员的合成目录版本，条件发布后独立读回清单及跳过数。旧确认和重新取确认均无法执行，目标零轮，关联及回执不变。该反例仅验证后续清单资格。项目归档且成员仍在由 Core 可见性测试覆盖，未做真实归档发布。

按第 2 轮命令补跑 projects 8 通过（另两次 reopen 各 1 通过）、local official 1 通过、storage_config 25 通过。根目录 pnpm run ci 通过，Rust 240 通过、0 失败、12 默认忽略、同上 5 个零测试目标，TypeScript 32 通过含 Chromium。文证更新后 pnpm check:repo 通过。相对主线共新增生产 289 行、测试 492 行。第 2 轮的三端、Desktop、混合中断和增量缺口保持。未迁移未发布的首轮候选 v2 试验回执，摘要不匹配时仍停写。#62 旧回执只读复核不变。

## 4. 2026-12-28 较新会话版本与旧目标

### 版本与验证条件

在 main `34406468c0d8b576b6e52933c318bf438200a451` 的隔离开发分支上验证。被测 crates 树为 `78b335fd10accd9b41eb269261de0f9a09899da4`，可用 `git rev-parse HEAD:crates` 核对。macOS 26.5.1 arm64、Rust 1.99.1、Node 24.24.0、pnpm 12.15.0。LA03_CODEX 指向官方 Codex 0.180.0 原生程序。临时 HOME、CODEX_HOME、项目和 Local 库逐机隔离，App Server 走 stdio，模型使用回环 Responses。仅合成样本。按非空新增行计生产 482、测试 419。

[接收和独占核验](../../../crates/macaron-core/src/backup/restore/succession.rs)比较数据集、来源设备、项目、原生线程、目标绑定和目录身份。按发布代次核对整轮有序前缀，摘要包含轮次元数据、记录和资源引用。用户仍需核对独立包来源。导出摘要只能校验内容完整性。外部 Local 单会话与明文包确认后在本机私有 received 归档按内容复用段与资源，读回索引、资源和版本清单。接收不推进设备引用、同步基线或阅读许可。新原生目标单独注入完整上下文，旧线程不注入。已交接同版只读核验。项目和业务 RestorePreview 复用 Core，业务 RPC 无新增写入口。

### 按场景读回

[单会话命令与官方宿主断言](../../../crates/macaron-cli/tests/projects/single.rs)以 single_pack_versions 为主。使用 backup --project、backup --thread --snapshot --output、verify --source、thread read、restore --source 或 restore --thread --snapshot --replica。映射同一源根至各机私有根。预览与确认分次运行，未确认退出 1，正常确认退出 0。指定故障和竞争点由同版 CLI 取得确认，Core 包装官方传输核对写入，不记录帧。

| 场景 | 样本与预期 | 观察和独立对照 |
|---|---|---|
| [BKP-01-02](../READINESS-BACKUP.md#old-bkp-01-02) · TEST-08 | 早版含一轮和共享图，仅改名，再追加两轮 | 改名后快照改变，段集合不变。晚版保留旧段并新增 4 个记录段。两包分别有 2、6 条记录和 1 张图片，不含父线程后续及其他线程正文 |
| [SEL-02-01](../READINESS-SELECTION.md#old-sel-02-01) · TEST-09 | 包先晚后早、先早后晚，另测 Local 到包、包到 Local 和 Local 到 Local | 反序复用晚版，原生目标只增 1 个。正序产生两个不同 ID。三组交叉及 Local 对照中，接收目录原文件字节不变，仅新增 4 个记录段，图像只有 1 份。两入口重试返回相同晚版 ID，回执、接收库和宿主配置字节不变 |
| [SEL-02-02](../READINESS-SELECTION.md#old-sel-02-02) · TEST-09 | 未授权共享图片导致 2 个成员跳过，剩余项独立恢复 | 部分快照仅处理覆盖项。sync --thread 退出 2，原目标轮次和关联、接收回执、存储与基线对照无变化 |
| [RST-03-01](../READINESS-RESTORE.md#old-rst-03-01) · TEST-11 | 缺源图、接收图损坏、预览后增加未信任 Git 标记、另一实例占用或新增轮次 | 拒绝应用。移除临时标记或释放占用后重新核验。另在新目标 start、inject_items 和 attachment/add 发出前，各用另一官方实例尝试 resume 旧 ID，三次均返回错误。独占连接跨新目标重连保留 |
| [RST-03-02](../READINESS-RESTORE.md#old-rst-03-02) · TEST-12 | 改名、严格续写、伪装成后续发布的回退包 | 仅改名无新目标。将早版发布代次调高并重算外层摘要，verify 成功，restore 无确认项，旧目标及接收状态不变。断开源库及源宿主、移除原图后，分别重启服务按 ID 读取。两目标初始 turns 均为空，各 1 条独立关联。分别续聊后各有 1 个原生轮次，关联未变。两次模型输入均含图片及一次前缀，仅新目标含两条追加消息各一次 |
| [RST-03-03](../READINESS-RESTORE.md#old-rst-03-03) · TEST-13、TEST-34 | 晚版注入已成功但丢弃响应，另测可信注入后未交接 | 前者 frozen，两个入口重试均无确认项，旧 ID 的轮次、关联及本机回执未变。后者沿用第 3 轮的 retry_pinned_version_after_publication，核对 #87 信任保护及补关联重试 |

### 命令、限制与缺口

初次 debug 试跑省略 restore 模块名，精确过滤得到 0 项，未计为通过。改用 `cd crates && cargo test --locked -p macaron-cli --test projects -- --ignored single_pack_versions`。开发中逐轮扩展断言，单项通过。另一次同命令追加 retry_pinned_version_after_publication 和 native_trust，3 项通过。接收归档复核后与 data_rpc::independent、offline::restore::project_plan、offline::restore::restart 合跑，4 项通过。三处竞争探针和回退包加入后 debug 定向 1 项通过。以下最终候选另含预览后用户续写和 [Core 分叉对照](../../../crates/macaron-core/src/backup/restore/single_tests.rs)。

根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 最终重跑均退出 0，260 通过、0 失败、84 默认忽略。零测试目标为 macaron_app_server 库、macaron 二进制和三个 Doc-tests。Core 分叉对照覆盖前缀缩短、相等、独立改写、乱序、代次冲突、设备与宿主身份变化及缺回执。前次默认测试执行至 provider 时 only_owned_process_is_reaped 在 provider.rs:192 的一秒等待发生 Timeout，累计 231 通过、1 失败、84 忽略，退出 101。未修改该测试，原因未定。早期采集退出码的外层命令使用 zsh 只读变量 status 报错，测试日志与外层状态分开，已改用其他变量重新取证。

release macaron SHA-256 为 55accebea69f656b189e43d7b1928f9a404fdf2a68171bf0069bf91ce08b49fc，projects 为 20dd19e28c866ef3c2e1d43d49e36feffee3afd227d8a1fec30c515bbdcd43c0。根目录执行下列命令。

```sh
pnpm test:extended data_rpc::independent offline::restore::single::single_pack_versions offline::restore::retry_pinned_version_after_publication offline::restore::native_trust offline::restore::project_plan offline::restore::restart offline::restore::trusted_git_restore_chain offline::restore::restore_chain offline::restore::media_project offline::restore::scope::batch_and_single_package_share_target offline::restore::encrypted::encrypted_project_plan
```

release 定向 11 项通过，0 失败、0 阻塞，重跑退出 0。首次采集日志同为 11 通过，不重复累计。含独立业务 RPC 只读与 CLI 对照、部分项目、加密项目、媒体、批次同版去重、重启、重试和普通目录及已信任 Git 目录连续换机。新旧版样本在预览后由用户续写原线程，重新执行原确认退出 1，用户轮次、关联、接收归档和回执保留。文证与相对链接由 pnpm check:repo 检查。

仅 macOS Local 开发层。独占结论限本轮官方多实例竞争，没有验证 Desktop、真实模型、跨平台、Git/S3 跨版本接收或全局外部写入者。未提供独立接收归档浏览入口，旧轮仅作为续聊上下文。旧回执缺少完整轮次证据时不跨版本推进。未解决分叉选主、删除传播和回传同步，正式验收仍受阻。

## 5. 2026-12-28 回执缺失与会话隔离

第 4 轮提交 `778762697b8ba225e22d94c77ee6661a078f85bf` 相对 `34406468c0d8b576b6e52933c318bf438200a451` 的全部变更经静态自审，发现晚版包关联漏查、无关会话被损坏记录阻断及加密晚版拒绝过晚。结束审查后修复并补测。沿用第 4 轮平台、隔离、样本、场景和命令。此次 crates 树为 `5662853c5da82df93ad57a7215cc1753a372eec1`，相对基线非空新增生产 549 行、测试 544 行。

| 场景 | 对照与核验 |
|---|---|
| RST-03-03、SEL-02-01 | Local 早版接晚版包及反方向各一组。移走晚版入口整组本机文件，保留原生关联。两个入口分别重新请求确认并执行。新建前核对初版包键、当前快照派生包键及可重算的 Local 关联键，关联已存在则冻结。分别读回普通和归档列表、两目标 ID、轮次、附件和本机文件。列表可能不含零轮线程，另核对原 ID、唯一关联及没有新建意图 |
| RST-03-01、RST-03-02 | 破坏晚版意图、移走意图后保留旁证、单独破坏归属文件。以可重算文件名的归属记录或意图识别会话。受影响项暂停，同项目独立会话可恢复且重试复用同一 ID。原会话新旧目标读回未变 |
| RST-03-01、BKP-01-02 | 明文配置已接收早版，输入加密晚版。隔离 CLI 分派走合成凭证夹具，另以禁止建立连接的 Core 入口核对无答复和过期答复。预览前拒绝降级，无确认项，不重开宿主，不改变接收库、旧目标及配置 |

开发中在 crates 下执行 `cargo test --locked -p macaron-cli --test projects -- --ignored single_pack_versions offline::restore::restart offline::restore::retry_pinned_version_after_publication`，debug 3 通过。追加归属文件本身损坏的对照后，在根目录运行 pnpm check:rust、pnpm build:rust、pnpm test:rust，均退出 0。260 通过、0 失败、84 默认忽略、5 个零测试目标同第 4 轮。未修改超时阈值。

在第 4 轮 pnpm test:extended 命令末尾追加 offline::restore::encrypted::encrypted_restart 和 offline::restore::encrypted::representation_sealed。13 个直接用例中 11 通过、2 失败，另有父用例启动的 encrypted::driver 通过。release projects SHA-256 为 fcc3398089d7ed602b4b2ff97b594916fac1c8453411262a95a240b223cdea8b。直接以该测试程序 --ignored --exact offline::restore::media_project offline::restore::project_plan 复现 2 失败，退出 101。restore.rs:2492、1623 原预期 4 份文件，实际为 5。新增的 scope 归属记录使原数量断言失效。

仅调整 [项目恢复断言](../../../crates/macaron-cli/tests/projects/restore.rs)，分别核对原意图、创建 ID、成功回执、交接摘要和归属文件中的版本及线程。最终 crates 树为 4779c45a6c2ac51e488479829e51bfdcafa4c899，生产 549 行、测试 568 行。重跑上述三项 Rust 基础检查均退出 0，260 通过、0 失败、84 忽略，零测试目标同前。根目录执行 `pnpm test:extended offline::restore::media_project offline::restore::project_plan offline::restore::single::single_pack_versions`，3 通过、0 失败。两次 release CLI SHA-256 均为 fb41bff89196025c31514be164942c86055c986936a3c78538ecda07d8253c05，最终 projects 为 8141cd286d78a4ad8258eaead992ce3dc4f18b3d82d7d5facdd0f9b56b648271。其余直接用例沿用本轮同一生产构建的结果。第 4 轮业务断言及本轮表内对照均通过，移走整组回执后两入口执行均退出 1，列表和旧目标读回不变，未新增意图。加密晚版包对照未触发宿主连接。

限制沿用第 4 轮。归属和意图同时不可辨或旧格式无法证明归属时仍保守暂停。新建 Local 目标采用按版本可重算的关联键，历史随机键仍靠原回执复核。未证明历史随机键和本机全部旁证同时丢失时的恢复能力。

## 6. 2026-12-28 可解析的错误归属

[第 5 轮](#5-2026-12-28-回执缺失与会话隔离)返修提交 `483873fec1460c45d6f1f5b64aca54c52cce1c6f` 相对 `778762697b8ba225e22d94c77ee6661a078f85bf` 的静态复审确认整组回执缺失和加密降级拒绝已修复。归属文件能解析但无法重算文件名时仍影响其他会话，结束审查后修复。沿用第 4 轮平台、隔离和合成样本。被测 crates 树为 `7d74c53f0d306f5306b6df6d3a3b970b57a6062c`。相对派发基线非空新增生产 552 行、测试 592 行。

RST-03-01、RST-03-02，TEST-11、TEST-12。在[两版交叉恢复样本](../../../crates/macaron-cli/tests/projects/single.rs)中，先导入早版包和晚版 Local。把晚版归属文件里的线程 ID 换成同快照的另一成员。保留原意图。确认受损项在 Local 和包入口均无确认项，独立成员能首次恢复，按 ID 读回 1 条附件。将独立成员真实生成的归属文件与错放的内容逐字节核对，二者相同。再次确认独立成员时 reused=true 且 ID 未变。还原归属文件后再用官方 RPC 比较原会话新旧 ID、轮次和附件，均与变更前相同。仍覆盖意图损坏、意图缺失和归属文件无法解析三组对照。无法从任一记录证明归属时仍暂停。

在 crates 下执行 `cargo test --locked -p macaron-cli --test projects -- --ignored single_pack_versions`，debug 1 通过、0 失败。根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0，260 通过、0 失败、84 忽略，零测试目标同第 4 轮。仅变更本机回执身份核验及相关测试，其余平台和产品验收缺口同第 4、5 轮。

根目录 `pnpm test:extended offline::restore::single::single_pack_versions offline::restore::media_project offline::restore::project_plan offline::restore::scope::batch_and_single_package_share_target data_rpc::independent` 退出 0，release 5 通过、0 失败、0 阻塞。macaron SHA-256 为 a30b3fb1ff02421fd2a9257f655dec81de99b5c7c3995caf28e9c3b0ee1e1802，projects 为 34008cdada69ad7ddaba9cf2e584224920e60f101169659242000795dac71a3a。

## 7. 2026-12-28 中间版本回执缺失

### 版本、故障及修复

首轮独审基线 `34406468c0d8b576b6e52933c318bf438200a451`，已审 HEAD `6190c145c69c9421a948c1b131805db4a9415aa5`。第 5、6 轮对丢失回执的同版重试有保护。继续导入第三个版本时，仅凭现存交接文件无法枚举已接收的中间版本，可能漏查其中的占用和用户续写。前两轮同版结果不能外推到第三版。本轮被测 crates 树为 `d8ec2decbdb8e9a560993ca4fcaedcf234fb10d3`，累计非空新增生产 582 行、测试 672 行。环境与第 4 轮相同，限 macOS Local 开发验证。

[Core 版本核对](../../../crates/macaron-core/src/backup/restore/succession.rs)在创建原生目标前为每个新增交接单独持久化意图摘要，以数据集与线程标识分组。登记独立于 restore-* 和 single-* 文件，内容不含会话正文。Local 和包共用的计划逐项核对登记与意图集合，任一侧缺失、摘要不符或内容不可读时暂停该会话。原先的版本前缀、原生关联唯一性、独占和 #87 信任检查保留。只读预览不补写登记。

### 三版本对照

[单会话样本](../../../crates/macaron-cli/tests/projects/single.rs)在第 4 轮共享图 V1、仅改名对照和追加两轮 V2 后再追加一轮，发布 V3 并单独导出原文包。V1 包接 V2 Local 和 V1 Local 接 V2 包各有占用、续写两组独立目标。先取得两入口 V3 确认，再移走 V2 入口的整组交接文件，保留原生关联、接收库及独立登记。

| 场景 | 操作与读回 |
|---|---|
| RST-03-01、RST-03-03 | 另一官方实例 resume 并持有 V2，或先在 V2 完成一轮用户续写。两入口重新预览及带此前确认的 V3 请求均退出 1，预览无确认项。同版 V2 重试亦无确认项。比较归档和普通列表、完整 Macaron 状态、接收库文件、同步基线、按 ID 读回的 V1、V2 轮次和附件。V1 零轮，V2 分别为零轮、一轮，各保留原关联 |
| RST-03-02、SEL-02-01 | 恢复交接文件并释放占用，两个方向分别用另一入口接收 V3。第三个 ID 与前两个不同，重连读回零原生轮、一个附件。分别从包和 Local 重试，reused=true、第三个 ID 不变，三目标轮次、附件和接收库不变 |
| RST-03-01、SEL-02-02 | V2 已续写的两组在回执缺失时另选同项目其他会话，可恢复并重试复用。还原 V2 交接文件后两个入口仍拒绝 V3，保留用户新增、附件及全部接收状态 |

### 命令与边界

在 crates 下执行 `cargo test --locked -p macaron-cli --test projects -- --ignored single_pack_versions`，上述对照 debug 1 通过。再加禁止连接宿主的 Core 断言时，局部闭包遮住测试助手 answer，pnpm check:rust 编译报 E0057、E0308，退出 101。改名后根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0，260 通过、0 失败、84 默认忽略，5 个零测试目标同第 4 轮。

保护适用于带独立登记的交接。未迁移此前无此登记的试验回执，未证明独立登记和整组交接证据同时丢失时能找回中间版本。未覆盖真实模型、Desktop、跨平台、远端存储或正式验收。

第 4 轮同一条 pnpm test:extended 命令在 d8ec2de 的 release 构建上 10 通过、1 失败。single_pack_versions 三版本对照通过，Local 和包 Core 均带故障前确认重试，禁止连接宿主的回调未触发，故无 start、inject_items、attachment/add。restart 在 restore.rs:229 期望 0 实得 1，直接运行该 release projects --ignored --exact offline::restore::restart 复现 1 失败，报告 frozen。原夹具将当前意图改为 #62 格式但仍留下新登记。首次 projects SHA-256 为 375130b9eed18eae2faef357e970ff3e99b871939136c1d1a4d8803eeb8736fa。

只改[旧版对照](../../../crates/macaron-cli/tests/projects/restore.rs)，先确认意图与登记不匹配时冻结，再移除 #62 不具备的登记和归属文件，保留原 legacyReadOnly、同 ID、回执不变和损坏后拒绝的断言。最终 crates 树为 `77ad67a3abaee709fb9e25efad7af34b2bb5307f`，累计生产 582 行、测试 687 行。重新执行上述三项 Rust 基础检查，均退出 0，260 通过、84 忽略、0 失败、5 个零测试目标同前。根目录 `pnpm test:extended offline::restore::restart offline::restore::single::single_pack_versions` 退出 0，2 通过、0 失败。两次 release CLI SHA-256 均为 a9a5571d91cd48b9922eff27783acaf09bf78fc1f5b4ff8739ce5c5bf93511b8，最终 projects 为 6eff4c8f1fad87f2bbe1df86ca455c22314cccbbe9729ec8d109c34290d87369。其余 9 项沿用同轮相同生产构建。

## 8. 2026-12-28 双重丢失与接收清单

### 整合与范围

在第 7 轮候选 `5d1712785205474f7add8960870e54ec7c8f9fdb` 整合 #88 主线 `a7c8cb5a0145a7b80991de0b3d8cc891ecb1818c`，保留 [QRY-02 证据](QRY-02-VERIFICATION.md)和索引。被测 crates 树为 `7b65856186688599c8bc09cab055687e2e83f0e9`。相对该主线按非空新增及修改行统计，原估算生产 610、测试 690，返修预计 660、760，实计 611、719，比原估算分别多 1、29，合计 1330。增加会话级清单核对及双重丢失对照。

第 7 轮登记和交接同时消失时，独立包没有之前的快照 ID，原先按快照寻址的接收清单不能证明已覆盖全部已接收版本。[版本路由](../../../crates/macaron-core/src/backup/restore/succession.rs)改用来源数据集、会话和连续接收序号定位同一份不可变清单。在原生创建前写入并读回。按代次复核各清单、内容与轮次摘要，并要求下一位置明确不存在。缺项、错位、多出清单或读取异常均暂停。无需枚举其他会话的内容。

### 样本与独立读回

沿用第 4 轮 macOS、隔离 CODEX_HOME、临时 Local、官方 Codex 0.180.0 RPC 和回环模型。[三版样本](../../../crates/macaron-cli/tests/projects/single.rs)分别用 Local 和独立包接收 V2，另一入口接收 V1。故障前取得两入口的 V3 确认。先移走 V2 整组交接，再按 V1 前后登记集合差异仅移走 V2 的独立登记，断言登记集合回到 V1、received 文件与接收 V2 后逐字节相同。

| 场景 | 预期和 debug 实测 |
|---|---|
| RST-03-01、RST-03-03、SEL-02-01 | V2 由另一实例持续占用或已有一轮用户续写。两种故障下，两入口 V3 预览均无确认，使用故障前确认退出 1，V2 重试也无确认。Core 拒绝且禁止连接宿主的回调未触发，无新建、注入和新增关联。独立读回普通和归档列表、按 ID 读取 V1、V2 轮次及附件，并比较接收库、基线和本机状态，均与各故障发生后请求前相同 |
| RST-03-02、SEL-02-02 | 双重丢失且 V2 有用户新增时，独立会话仍能接收并重试复用。还原登记和交接后仍拒绝覆盖用户续写。无新增的两组释放占用并还原证据后，成功接收第三个不同 ID，两入口重试复用，原有 ID、轮次和附件保持 |
| BKP-01-02、SEL-02-01/02 | 改名无新增轮次时拒绝推进，追加两轮保留早版文件，仅增加四个记录段，共享图片一份。反向重试不降级，单会话 Sync 拒绝，断源重连核对内容及附件 |

### 命令与限制

在 crates 运行 `cargo test --locked -p macaron-cli --test projects -- --ignored single_pack_versions`，1 通过、69 过滤。根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0，265 通过、0 失败、84 默认忽略，App Server 库、CLI 二进制和三个文档目标各 0 测试。首次沿用第 4 轮 pnpm test:extended 命令追加 encrypted::encrypted_restart，因缺少模块前缀报未知用例，退出 1，执行 0 项。

改为在第 4 轮同一命令追加 `offline::restore::encrypted::encrypted_restart`，release 退出 0，12 个指定用例通过、0 失败，另报告 1 个随父项执行的加密 driver 通过。上述三版断言在 release 再次通过，包含 #88 涉及的 data_rpc::independent 和加密重开回归。

本轮验证以新格式清单仍在为前提。未迁移此前开发分支按快照寻址的试验清单。若交接、独立登记和对应接收清单全部丢失，或多个连续位置同时被删除，未证明仅凭散落的段、媒体或未知快照的原生关联能找回中间版本。未覆盖真实数据、Desktop、真实模型、远端存储、跨平台和正式验收。

## 9. 2026-12-28 配置内 Local 连续登记

[PR #89 的 P1](https://github.com/thundax-lyp/macaron/pull/89#discussion_r5071614263) 指出第 8 轮的双重丢失验证只覆盖复制归档的路径。同库恢复没有 received 副本，可能漏过丢失交接与独立登记的 V2。本轮沿用第 8 轮基线、环境及隔离条件，在 `30fe4b611bb2876e7ecd5ab2d8ce66a97e8c49c3` 上返修，被测 crates 树为 `69c236ad4e20201fb012f3d93d421dbb35fbf878`。累计生产 643、测试 763 行，较原估算分别增加 33、73，较返修预计 660、760 分别少 17、多 3。

[版本路由](../../../crates/macaron-core/src/backup/restore/succession.rs)对无需复制的交接，在创建原生线程前按来源会话和连续序号另存意图摘要并读回。每次按代次核对全部序号和摘要，错位或缺失即暂停。仍需复制时沿用第 8 轮的接收清单。未修改原生信任、业务 RPC 权限或主归档。

| 场景 | 预期与独立读回 |
|---|---|
| RST-03-01/03、SEL-02-01 | [三版样本](../../../crates/macaron-cli/tests/projects/single.rs)增加两组 B 配置 A 的 Local 仓库、绑定目标项目、不传 --replica 接收 V1、V2。确认主库逐文件相同且没有 received 副本。分别保持 V2 官方实例占用或完成一轮续写。仅移走 V2 整组 restore 文件，再移走 V2 的 confirmation-series 登记。两阶段同库与包的 V3 预览均无确认、旧确认退出 1，Core 的禁止连接回调均未触发。V2 重试同样拒绝。官方列表及按 ID 读回的 V1、V2 轮次、附件不变，核对本机文件、基线和主库，无新建、注入和关联 |
| RST-03-02、SEL-02-02 | 用户续写组仍可恢复独立成员，补回证据后继续拒绝 V3。占用组释放并补回证据后同库接收 V3，第三个 ID 独立，包和同库重试复用。断源后重开新旧目标读回图片与原消息。外部副本和独立包对照仍通过 |
| RST-03-03 | [旧版布局对照](../../../crates/macaron-cli/tests/projects/restore.rs)移走新登记及 scope 后仍有连续摘要，拒绝误认旧版。再移走 #62 不具备的摘要，原只读重开、同 ID、损坏拒绝断言通过 |

根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0，265 通过、0 失败、84 默认忽略，5 个零测试目标同第 8 轮。第 8 轮同一 debug 命令首次与 debug 构建重叠，启动 CLI 报 Malformed Mach-o file，1 失败，退出 101。构建结束后同一代码重跑 1 通过、69 过滤。第 8 轮修正后的 pnpm test:extended 命令退出 0，12 个直接用例通过、0 失败，另有 1 个加密 driver 通过。未验证同时删除连续摘要、独立登记和交接后找回目标。其余开发及正式验收限制同第 8 轮。
