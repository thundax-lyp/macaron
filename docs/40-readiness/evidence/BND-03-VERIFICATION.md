# BND-03 跨设备逐根绑定并在原相对子目录续聊

[需求](../../10-requirements/REQUIREMENTS.md#req-bnd-03) · [场景](../ACCEPTANCE-MATRIX.md#bnd-03) · [测试方案](../INTEGRATION-TESTS.md) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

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

[Core 路径用例](../../../crates/macaron-core/src/backup/restore.rs) 覆盖根外、相似前缀、Unix 大小写、盘符、UNC、扩展路径、父目录、控制语义和同深度歧义。真实工具测试用相对读，尚未验证相对写文件。跨入口复用沿用 [单包对照](../../../crates/macaron-cli/tests/projects/single.rs) 的创建和注入次数及前后状态比对。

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
