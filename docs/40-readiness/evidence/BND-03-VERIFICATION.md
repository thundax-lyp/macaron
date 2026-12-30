# BND-03 跨设备逐根绑定并在原相对子目录续聊

[需求](../../10-requirements/REQUIREMENTS.md#req-bnd-03) · [场景](../READINESS-BINDING.md#bnd-03) · [测试方案](../INDEX.md#历史场景) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

[已信任 Git 连续换机与版本核对](#8-2026-12-28-已信任-git-连续换机与版本核对)已覆盖 A → B → C 的原成功断言。未信任 Git 根的暂停与原失败分别记录。

[原生信任与工具落点](#5-2026-12-28-原生信任与工具落点)补充 macOS 合成模型的 Git 子目录无 cwd 重开、真实相对文件读取及未信任目标暂停。[默认目标与未完成交接](#6-2026-12-28-默认目标与未完成交接)补证拒绝后改选目录及信任变化后的冻结与复用。跨端验收仍受阻。

[两端 Local 文本补验](RST-04-VERIFICATION.md#19-2026-12-28-local-双向迁移与真实模型续聊)在重启后按 ID 核对项目与 cwd。续聊显式传入 cwd，未覆盖省略目录与根列表时的真实工具落点。

本轮为 macOS CLI 开发验证，覆盖 BND-01、BND-02 和 BND-03 的部分断言。三个需求均保留受阻。范围依据 [RST-04 第 3～6 轮和正式 Local 宿主样本](RST-04-VERIFICATION.md#3-2026-12-26-阅读权限复验)。保持同版选择、跨入口去重和独立阅读授权。目标续写后的回传仅验证再次正式备份和独立读取，不含跨设备归并。

## 2. 2026-12-27 macOS 逐根映射

### 版本与验证条件

基线 `c9506228de7feaedfd2baf183e3bc372f043141b`，本轮工作树 debug macaron SHA-256 为 `db2fa1612dff8be84cf47d6db2a87c3ccfbab325406609ab389a8d9c6ca29462`。macOS 26.5.1 arm64、pnpm 12.15.0、官方 Codex 0.180.0、stdio 实验 API。隔离 HOME、CODEX_HOME、Local 测试库与回环模型。A、B、C 代表三套独立环境，未重启操作系统。测试通过官方 RPC 创建和读取合成项目与会话，仅直接读取 Macaron 自有清单、映射及回执。

在根目录为 CODEX_HOME 指定新临时目录，LA03_CODEX 指向 `/Volumes/storage/utm-data/setup/macaron-ci/bin/codex`，其目录放在 PATH 首位。LA12_CLI 指向本轮 debug macaron，MACARON_HEADLESS_SHELL 指向本机 Google Chrome。根目录执行 `pnpm run ci` 与 `pnpm check:repo`。在 crates 下补跑以下命令。

```sh
cargo test --locked -p macaron-cli --test projects -- --ignored --test-threads=1 root_mapping restart project_plan retry_pinned bind_local single_pack representation_
cargo test --locked -p macaron-app-server --test local official -- --ignored
cargo test --locked -p macaron-cli --test projects -- --ignored --test-threads=1 official_projects other_project_cancel media_project
```

### 逐项实测与写入读回

[正式入口样本](../../../crates/macaron-cli/tests/projects/restore.rs) 中 root_mapping_clones 用同一合成 Git origin 的三个同名克隆，root_mapping 用 A 的外根和内根、B 的两个独立根和 C 的同库项目。以下为 TEST-04 开发断言。Linux、Windows 均未执行，预期与 Mac 相同，Windows 另补目录联接。

| 场景 | 预期、实际读回与本轮判断 | 未验证项 |
|---|---|---|
| BND-01-01 | 同名时仅按显式 ID 与路径授权。三个候选非交互预览均退出 1，独立 setup 读回原清单，未静默绑定 | CLI 名称推荐策略 |
| BND-01-02 | B 首次确认前移走目标根，答复退出 1，路径仍缺失，绑定清单不变。恢复目录并重新确认后成功 | 单独授权建目录和真实卸载 |
| BND-01-03 | 三份同远端克隆得到三个不同同步 ID，独立重开核对各自关系 | 改名再同步 |
| BND-02-01 | 重绑第一项的 /src，预览有旧、新路径，取消后完整映射不变，确认后只有 /src 指向备用根 | 原生项目本身换根 |
| BND-02-02 | 缺根时拒绝，清单中不存在的 ID 返回绑定失效。路径恢复后旧项目可读 | 未模拟宿主分页中断，未证明真实删除或离线浏览全部组合 |
| BND-02-03 | 交换显式根顺序后相同映射直接返回。移走一个根再无人值守备份退出 1，库逐文件不变，未补建路径 | 无人值守双向同步 |
| BND-02-04 | 三项目共用来源 /src、/web。重绑第一项后另两项重新运行 CLI，完整结果逐项相等 | 跨系统组合 |
| BND-03-01 | B 和 C 分别用显式副本单线程恢复及加入 A 库后项目恢复，重跑省略映射均复用目标 ID。重启与归档对照见下文 | 跨端多根工具落点、业务版本归并 |
| BND-03-02 | 仅外根、缺子目录、子目录为链接时均拒绝，外根下备有同名后缀也不回退。确认前移走另一个授权根退出 1，恢复后重新确认成功 | Windows 联接、真实挂载 |

A 从内根的 leaf 发出一轮并正式备份。B 反序提交两对路径，确认前核对两对及目标 cwd。重新启动 App Server，仅传 threadId 执行 thread/resume。返回完整两根及内根对应的 leaf。回环请求中出现源输入和仅存在于该 leaf 的相对文件标记，工具实际读取命中。续写一轮后重开 thread/read，核对目标 cwd 和新增输入。B 正式原文备份后再次备份直接复用相同快照。独立读取两份清单的 original.cwd，A 仍为嵌套来源路径，B 为映射后子目录。A 原生线程路径和源库逐文件内容未改。C 项目恢复再确认读回同一目标 ID 和子目录。未将两端不同线程认定为同一业务版本。

[Core 路径用例](../../../crates/macaron-core/src/backup/restore.rs) 覆盖根外、相似前缀、Unix 大小写、盘符、UNC、扩展路径、父目录、控制语义和同深度歧义。真实工具测试用相对读，尚未验证相对写文件。跨入口复用沿用 [单包对照](../../../crates/macaron-cli/tests/backup/package.rs) 的创建和注入次数及前后状态比对。

### 调试与复验

首次工具样本在目标创建后才配置回环服务，续写失败，改在创建前配置并重启后只传 ID。重复备份本来直接返回成功，修正了测试对二次确认的错误预期。首次并行扩展回归 11 通过、3 失败。一个临时目录清理报 DirectoryNotEmpty，另两项分别发现跨入口复用多写映射、完整项目确认新增映射与旧状态断言冲突。跨入口复用恢复为只读，项目测试改为逐字节验证唯一新增映射并将其纳入后续拒写对照。串行复验结果如下。

- 三条宿主命令依次 14、1、3 通过，0 失败，另有 bind_local 触发 publication::reopen 子进程 1 通过。含重启、丢回执冻结、拒写、撤权、固定版本重试、同版选择与跨入口只读复用。未复跑百条矩阵、Git 和 S3 存储专项。
- pnpm run ci 退出 0。Rust 按结果行合计 261 通过、0 失败、36 默认忽略。零测试为 macaron_app_server 库单测目标、macaron 二进制单测目标与三个 Doc-tests。TypeScript 32 通过、0 跳过，含 Chromium 面板。上述宿主补跑另计，未据此推断其余忽略项通过。
- 生产与测试变更按非空新增或修改行分别约 575、378 行，未计文档。仓库链接和标题按提交检查核对。正式三端验收与连续换机保留待办。

## 3. 2026-12-27 独立包与本机补证

### 被测版本和边界

第 2 轮源码为 `9d38ae1c8dd0498ceebc3eb0d76691aec43d9834`，crates 树 `d4c5c344775c53ffeb470f60de73edd357135d7f`。该轮自审发现独立包首次成功未保存路径对，且证据缺少源码定位。本轮修复后，实测 crates 树为 `be0c5e4d001d0b8a721fee37e93d59875a8cb88b`，可用 `git rev-parse HEAD:crates` 核对。debug macaron SHA-256 为 `2ddfab7ec02a120c1ef1dfb05be25e5761ad233ba1acef6455c86abdf2ad9b12`。环境和复跑命令同第 2 轮。新增 D 作为原文独立包接收端。

### 逐项补证与独立读回

- BND-01-01～03、BND-02-01～04。重复三克隆、非交互、部分重绑和目录移走样本。另以空 PATH 阻断 CLI 连接，退出 1 并报告无法核验，独立重开绑定不变。有效宿主清单中不存在的 ID 则报告绑定失效，未把宿主不可访问当作删除。
- BND-03-01。A 在外根、普通子目录和嵌套根的 leaf 各建一个会话。C 整项目确认后省略映射再次确认，三项均复用原目标。按三个目标 ID 分别重新启动服务并仅传 threadId 重开，cwd 依次为第一根、第一根下 ordinary、第二根下 leaf，三个响应的运行根列表均与完整两根及顺序相等。
- BND-03-01。B 恢复后只按 ID 重开，未覆盖 cwd。首次相对写未产生文件，保留产品只读默认，在合成 turn/start 单独授予 workspaceWrite 并关闭网络。回环工具以相对文件名复制标记再读取，宿主外从第二根的 leaf 读回相同标记。第一根、第二根和第一根下的同名后缀均无输出。续写后重新备份并读回 A、B 两份清单，源库逐文件不变。
- BND-03-02。B 缺少内根映射、缺少 leaf、链接替代和确认前移走另一个根时拒绝。前后直接核对本机 baseline 引用缺失、未生成恢复意图、其余本机状态相同。源侧独立授权的 thread read 仍可按快照读取原输入。
- BND-02-04、BND-03-01。D 未给路径或只给外根均无确认项。独立原文包给出两对映射后成功，省略映射另起 CLI 重试，previousMappings 等于首次确认的两对，目标 ID 相同、reused 为真，cwd 为第二根的 leaf。单根包也省略映射重试。正反两种跨入口顺序仍各只创建、注入一次，另一入口复核前后的状态、回执及宿主成员相等。

### 验收限制

本轮只判定 macOS CLI 开发断言，使用官方 App Server RPC 建样、重启及读回。产品 RPC 入口、名称推荐、授权建目录、真实挂载、克隆改名后同步、Desktop、双向同步、路径差异下跨设备版本归并及跨系统正式验收均未据此判通过。保持三个需求部分实现、受阻。

### 复跑结果

三条宿主命令依次 14、1、3 通过，0 失败；另有 publication::reopen 子进程 1 通过。pnpm run ci 退出 0，Rust 261 通过、0 失败、36 默认忽略，零测试目标仍为第 2 轮列出的 5 个。TypeScript 32 通过、0 跳过。pnpm check:repo 通过，检查本地链接 3110 个。按相对基线非空变更行核算，生产约 586 行、测试约 548 行。

## 4. 2026-12-27 单来源根与非首目标根

### 版本与验证条件

第 1 轮独审 P2，关联 BND-02-01、BND-03-01 和 TEST-04。原候选 `99c7563c319598ade8bd20a653832c3b6e7b7df9`。修复后 crates 树 `e2d91579388b8638fecdc1b77be003ea8b91a4b3`，debug macaron SHA-256 为 `1df982f3879c9c1b72449b4efbdc18f9e978f4cfa067f2668a9a78717c22ab51`。环境与第 2 轮一致，单独创建本轮临时 CODEX_HOME。新增 [root_mapping_nonfirst](../../../crates/macaron-cli/tests/projects/restore.rs)，macOS、Linux 和 Windows 预期相同，本轮仅执行 macOS。

A 的单根会话位于 src/nested。B 加入 A 的正式 Local 库，原生项目以 right、left 顺序创建，两根下都建有 nested。先确认完整本机根，再单独确认 src → right。保留源库逐文件对照。进入 crates 运行 `cargo test --locked -p macaron-cli --test projects root_mapping_nonfirst -- --ignored`。

### 失败、修复和独立读回

| 步骤 | 预期与实测 |
|---|---|
| 原候选仅加回归用例 | 退出 101，0 通过、1 失败。dry-run 的 mappings 指向 right，targetRoot 却是排序后的首根 left。断言在恢复确认前失败。 |
| 按唯一来源根查询映射后复跑 | 退出 0，1 通过、0 失败。dry-run 退出 0，待确认预览退出 1。两次均为 targetRoot = mappings[src] = right，targetRoots = [left, right]，线程预览为 right/nested。 |
| 确认与独立读取 | CLI 退出 0，prepared 为真，reused 为假。新宿主按目标 ID 执行 thread/read，cwd 为 right/nested。 |
| 省略映射重试 | 新 CLI 仅指定来源同步项目，重复上述两种预览，路径及根集合不变。再次确认退出 0，reused 为真，目标 ID 相同。 |
| 重启后重开 | 独立宿主仅传 threadId 执行 thread/resume，项目 ID 与 B 的目标相同，cwd 为 right/nested，runtimeWorkspaceRoots 为 [left, right]。源库逐文件相等。 |

修复仅改变单来源根的项目预览取值，完整根集合、实际工作目录选择、同版选择与跨入口去重保持原逻辑。正式验收限制沿用第 3 轮。

### 回归与范围

按第 2 轮三条命令重跑，分别 15、1、3 通过，0 失败。另有 publication::reopen 子进程 1 通过。第一条的 root_mapping 过滤包含新增用例，单项复跑不再计入总数。pnpm run ci 退出 0，Rust 261 通过、0 失败、37 默认忽略，其中新增的宿主用例已单独执行。零测试目标仍为第 2 轮列出的 5 个。TypeScript 32 通过、0 跳过，含 Chromium 面板。pnpm check:repo 通过，本地链接 3114 个。相对派单基线生产约 586 行、测试约 639 行。

## 5. 2026-12-28 原生信任与工具落点

### 版本与验证条件

[BND-03-01](../READINESS-BINDING.md#old-bnd-03-01) 与 [RST-04-01](../READINESS-RESTORE.md#old-rst-04-01) 开发层补证，关联 TEST-04、TEST-10。基线 `ba30a074ff8e6c522f39241ef9063297f651be03` 加本轮 Provider、restore 和测试差异。macOS 26.5.1 arm64，pnpm 12.15.0，Rust 1.99.1，Local 明文测试存储，release CLI SHA-256 `78eaaec47fe748cf6cf3b57a1c23038b85997547e09839aa1cd4570b01b23d1e`。LA03_CODEX 指向 Codex 0.180.0 原生程序，stdio App Server 实验接口，回环 Responses 合成模型。每台设备独立临时 HOME、CODEX_HOME、项目与存储。只读取合成配置做字节对照，会话经官方 RPC 读写。

### 逐项实测与独立读回

[原失败](CFG-03-VERIFICATION.md#检查与失败保留)发生在恢复后原生配置字节对照。独立合成对照中，workspace-write 下普通目录未新增信任，Git 子目录与自定义 MARK 根在直接 thread/start 时均新增根信任。强制 read-only 创建后，注入、重启省略 cwd 重开及显式 cwd 重开均保持 readOnly，不能满足原目标写策略。产品未覆盖宿主策略，也未修写信任。

[用例 native_trust](../../../crates/macaron-cli/tests/projects/restore.rs) 从一个来源项目的 nested 备份一条会话，向三个独立目标分别确认同一快照。按以下不变量核对。

| 目标 | 预期与实测 | 写入、重启与重试 |
|---|---|---|
| 未信任 Git 根 | 创建前暂停。Core 的 RetryGuard 禁止 start、inject_items、resume 和 attachment/add，实际未触发 | CLI 连续两次退出 1，prepared=false，提示核对原生项目信任。无 restore-* 意图，独立 thread/list 返回 0 项且无下一页 |
| 自定义 MARK 根 | 同上，未使用 Git。目标含未激活的项目配置，模型仍为 fixture-model | 同样两次暂停。两种拒绝场景的 config/read 项目信任映射和模型、宿主配置字节、源归档文件集合及内容均不变 |
| 已有原生会话的 Git 根 | 独立原生会话先经官方创建并完成一轮，config/read 确认根已受信任后才取基准。恢复退出 0，targetPolicy 为 workspaceWrite | 创建及注入后配置字节不变。新进程按 ID 重开，不传 cwd 和根，项目与 nested 正确，仍为 workspaceWrite。首轮请求含来源标记，相对读取命中子目录标记，未命中根目录对照。再重启 thread/read 读回同一 cwd 和 1 个新增轮次。配置、信任映射及源归档不变 |

### 失败与复验

- 首轮 pnpm test:extended 定向三项，普通临时目录的 restore_chain、root_mapping_nonfirst 通过。native_trust 读回 thread/list 返回 -32600，原二进制复跑复现。补 projectId 后仍失败。移除不适用的 includeAttachedThreads，按项目查询活动列表，debug 定向 1 项通过。增加 RetryGuard 后再跑 1 项通过。列表本身不能排除未列出的空线程。
- 另在新建的 Git 临时根设置 TMPDIR，原样运行 pnpm test:extended offline::restore::restore_chain，1 项失败。同一 release 用例直接复跑确认 restore.rs:229 期望退出 0，实际为 1，提示无法确认原生项目信任保持不变。此处早于创建，后续成功断言未执行。保留原测试和失败，不能把未信任目录计为成功恢复。
- 最终 release projects SHA-256 `d0bd0524690d3cb89a54152bda36c7f79eab8ebcd6ac3b9bce52f1393a995e7b`。在普通临时根运行 `pnpm test:extended offline::restore::native_trust offline::restore::restore_chain offline::restore::root_mapping_nonfirst offline::restore::root_mapping offline::restore::retry_pinned_version_after_publication`，5 通过、0 失败。覆盖上表、原连续换机策略和配置断言、非首根与多根映射、未完成交接重试。
- 两轮 `pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust` 均退出 0。每轮 258 通过、0 失败、82 忽略，app-server 库与 CLI main 单元目标及三个 doc-test 目标各 0 项。两轮不累加。

### 限制

仅 macOS Local 开发验证。未测跨平台、真实模型、正式同步、外部进程并发改写宿主配置或项目标记。config/read 与创建并非原子操作。对无法确认的信任根采取保守暂停，包括 .git 指针文件和未获原生信任的只读项目。未改动独立包原有只读创建策略。BND-03、RST-04 整体验收仍受阻。

## 6. 2026-12-28 默认目标与未完成交接

### 范围与自审返修

第 5 轮同一平台、宿主、隔离条件、场景和限制。首次静态自审覆盖 `ba30a074ff8e6c522f39241ef9063297f651be03..2e6b265179ac4abffa7eb60bdef86017b9714572`，未通过。两个 P2 分别指向默认目标过早固定和未完成交接时信任变化缺少读回。结束审查后在该 HEAD 上补充首次固定前检查和两组实测，未放宽原成功断言。

### 逐项实测与独立读回

- [default_trust_retry](../../../crates/macaron-cli/tests/project/default_project.rs) 使用一个未归属会话和一个具名项目会话，两个已绑定候选根。首次确认 default 指向带 .git 标记的未信任根，CLI 退出 1，单项 prepared=false 并提示核对信任。无 restore-* 记录，宿主配置字节不变。重新预览确认第二根后退出 0，重启 thread/read 返回第二项目及其根。再省略映射，目标 ID 相同，宿主配置和源归档不变。首轮 debug 只有未归属会话，空具名项目令 backup 退出 1，未进入恢复。补齐具名样本后定向 1 项通过。
- [retry_pinned_version_after_publication](../../../crates/macaron-cli/tests/projects/restore.rs) 在原有 V1 注入、关联写入前中断、V2 发布后重试的流程中，给目标根新增 .git 标记。读取宿主配置字节、config/read 信任映射及本地回执做基准。RetryGuard 拦截任何 start、inject_items、resume 或 attachment/add，实际均未触发。重试返回 frozen=true 和信任提示，原 ID 独立 thread/read 为 0 个新增轮次，关联列表空，回执、配置、信任映射及归档均未变化。移除合成标记后沿用原确认重试，复用同一 ID，独立读回关联数 1。debug 定向 1 项通过。

### 构建与复验

本轮 release CLI SHA-256 `ef809649a3a38ef593a296d1db411438a88669c797c84315ecb9586c50e6647b`，projects SHA-256 `82f7480ac6a881311b34f48acee291e376572a7c738d345fbc9acf910d2b684f`。第 5 轮普通临时根 pnpm test:extended 五项追加 `offline::restore::scope::default_trust_retry` 和 `offline::restore::scope::default_binding_and_restore_set`，7 通过、0 失败。另以 Git 临时根运行 projects --exact offline::restore::restore_chain --ignored，1 失败，仍为 restore.rs:229 创建前暂停退出 1，未执行后续成功断言。pnpm check:rust、pnpm build:rust 和 pnpm test:rust 退出 0，258 通过、0 失败、83 忽略，5 个零测试目标同上。仅开发层，不改变验收状态。

## 7. 2026-12-28 整合恢复预览

第 6 轮返修 HEAD `8288c44312586f4d1cec98d722f35be8993ac62f` 相对 ba30a074 全部 8 个文件静态复审通过，两项 P2 已解决。推送前整合 #86 的 `fdd2bed892b875b070f664ef63356fb3dd58cf0a`，被测合并树 `0dafe6df7e7f0db65a8d8ccbc17bd9ff414cfa25`。第 5～6 轮同一平台、隔离、样本、步骤和限制。共用测试文件新增 project_plan 断言，接口、Readiness 及证据索引逐项保留两侧记录。release CLI SHA-256 `6efc2ddd7db34c728141131bf361c002cfe39c4f894988d6f021e3d107d41200`，projects SHA-256 `baafd45be318327fb1622e956a1b6b00688b7f4dea2805d55b0cabc2f52159d5`。

- pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0，259 通过、0 失败、83 忽略，5 个零测试目标同第 5 轮。
- pnpm test:extended 第 6 轮七项加 offline::restore::project_plan，8 通过、0 失败。未信任根拒绝、已信任根无 cwd 工具落点、默认目录改选、交接冻结及复用的独立读回同上。另以 Git 临时根运行 projects --exact offline::restore::restore_chain --ignored，1 失败，仍在 restore.rs:229 期望 0 实得 1，原生信任检查暂停，不能判该成功路径通过。
- 业务 RPC 补证在 crates 执行 `cargo test --locked -p macaron-cli --test projects -- data_rpc::independent --ignored --exact --test-threads=1`，首次 data_rpc.rs:154 的 snapshot 子进程退出码为 None，预期 Some(0)，1 失败，原因未定位。单独原命令复跑 1 通过，另运行 `pnpm test:extended data_rpc::independent` 1 通过。未据此推断稳定性或正式验收通过。

## 8. 2026-12-28 已信任 Git 连续换机与版本核对

### 第 7 轮被测树复核

候选提交 `dbc2778fdfe41105716935d74ddca7617c0d7ce2` 的提交树为 `55e5fbb46298b7d957d3f1785dd4a66d89d1ae46`。第 7 轮被测树是提交前两父提交的自动合并结果，未单独提交，不能依赖远端按树 ID 查询。以下命令仅使用候选提交及其可达历史，在本机 Git 2.50.1 重建并对照。

```sh
candidate=dbc2778fdfe41105716935d74ddca7617c0d7ce2
tested=$(git merge-tree --write-tree "$candidate^1" "$candidate^2")
git rev-parse "$candidate^{tree}" "$tested" "$tested:crates" "$candidate:crates"
git diff --raw --no-abbrev "$tested" "$candidate"
git ls-tree "$candidate" crates/macaron-core/src/provider.rs crates/macaron-core/src/backup/restore.rs crates/macaron-cli/tests/projects/restore.rs crates/macaron-cli/tests/projects/scope.rs
```

父提交按顺序为 `8288c44312586f4d1cec98d722f35be8993ac62f` 和 `fdd2bed892b875b070f664ef63356fb3dd58cf0a`。重建结果为 `0dafe6df7e7f0db65a8d8ccbc17bd9ff414cfa25`。两树的整个 crates 子树均为 `9172865fea64340551b06469ffb24c675a09582f`。本任务的四个源文件按上述命令所列路径分别对应以下 Git blob。

| crates 下文件 | 被测与提交相同的 blob |
|---|---|
| macaron-core/src/provider.rs | c453867bfc925d1f83678bcbdc44b430153f3277 |
| macaron-core/src/backup/restore.rs | 7359db035ed09080165134ba809a0fa87407c749 |
| macaron-cli/tests/projects/restore.rs | c2f9db49496f3c1d057030c9f881acd8f0e31a1b |
| macaron-cli/tests/projects/scope.rs | b833a538cb44047e5dca22c7fb4c7d4632a9bfe9 |

验证后仅变更以下三份记录，均在 docs/40-readiness 下，文件模式未变。

| 文件 | 被测 blob | 候选 blob |
|---|---|---|
| CURRENT-READINESS.md | 5346dabaf3656290821f20e997f5b2e04e1a41ab | 9ec52dabc93be4e62f5943c9bd62abc3dd702ece |
| evidence/BND-03-VERIFICATION.md | 4ddd025501c1c4a3cbc8fd5c26d1fa52eddb2d5b | ae3d5f943b9f49d5abe690d68a48d69ae8cce331 |
| evidence/INDEX.md | 9c63a831cf680fb7bd3283e4d78dcb6918dfb148 | 1ee64708d138212d0219cf9ff268942452181169 |

### 已信任 Git 正向对照

[BND-03-01](../READINESS-BINDING.md#old-bnd-03-01)、[RST-04-01](../READINESS-RESTORE.md#old-rst-04-01) 开发层。沿用第 5 轮平台、Codex 0.180.0 stdio、回环模型和隔离条件。在 dbc2778 上仅变更测试 [restore.rs](../../../crates/macaron-cli/tests/projects/restore.rs)，被测 blob 为 `99dd3d344059795759e9eb242289207d5deefd37`，生产代码与第 7 轮相同。

原 restore_chain 和新增 trusted_git_restore_chain 共用 run_restore_chain，保留全部原断言。正向对照在包围三台合成设备的临时目录执行 git init，三个独立宿主通过 config/read 分别确认无该根信任。仅在准备样本时，各在映射项目之外的 Git 根启动独立原生会话，显式请求 workspace-write 并完成一轮。重新连接各宿主，三份 projects 均确认该根为 trusted 后记录基准。没有向配置写入信任值。正式恢复沿用各机自己的策略。

| 步骤 | 原断言及独立读回结果 |
|---|---|
| A → B | B 在确认后创建目标，重试复用同一 ID。重启后 resume 返回 B 的项目、根、fixture-model-b、never 和 readOnly。新增轮前 turns 为空，首轮请求含 A 的有效历史、工具结果与图片，回退轮未出现 |
| B → C | 断开 A 存储后从 B 的版本恢复。C 重启后读回 C 的项目、根、fixture-model-c、on-request 和 workspaceWrite，续聊请求按序包含 A 的历史、工具结果和 B 的新增轮。版本读回保留前两轮来源及第三轮 ID |
| 策略及后续行为 | 各自再重开，thread/read 的工具退出结果和 policy.txt 文件均证明 B 不可写、C 可写。模型拒绝后的交接记录不变，技能未迁移，三份原生配置和 Macaron 设置字节均不变。撤销阅读后 B 备份拒绝且存储不变。最后重新启动三台宿主读取全部 projects，与各自恢复前基准相同，再核实三份原生配置字节一致 |

### 命令与限制

- crates 下 `cargo test --locked -p macaron-cli --test projects -- --exact offline::restore::trusted_git_restore_chain --ignored`，debug 1 通过。根目录 `pnpm test:extended offline::restore::trusted_git_restore_chain offline::restore::restore_chain offline::restore::native_trust`，release 3 通过、0 失败，分别为已信任 Git 连续换机、普通目录连续换机、创建前拒绝与单次成功对照。release CLI SHA-256 与第 7 轮相同，projects SHA-256 为 `bce2f5f69cff16014c94078ab6d5aa22d30688cb00ce653c3b86afeb49ce0db5`。
- 将 TMPDIR 指向独立、未信任的 Git 临时根，复跑本轮 release projects --exact offline::restore::restore_chain --ignored，1 失败。restore.rs:229 仍预期 0 实得 1，创建前暂停，未计入成功。第 5～7 轮原失败保留。
- pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0，259 通过、0 失败、84 忽略，5 个零测试目标同第 5 轮。本次仅补证，不改生产代码。正式同步、跨平台及真实模型验收未覆盖。
