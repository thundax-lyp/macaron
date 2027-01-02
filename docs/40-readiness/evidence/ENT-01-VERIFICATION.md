# ENT-01 可用的产品入口验证证据

[需求](../../10-requirements/REQ-ENTRY.md#req-ent-01) · [分册](../READINESS-ENTRY.md#ent-01) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-ent-01-01"></a>

## ENT-01-01 调用产品

<a id="entry-host"></a>

### 已装程序调用 2027-01-02

[TEST-01](../READINESS-ENTRY.md#test-01) 与 [TEST-38](../READINESS-RELIABILITY.md#test-38) 共用条件。macOS arm64、Node 24.19.0、pnpm 12.15.0、Rust 1.99.1、Codex CLI 0.180.0。基线 `84228eaa6db5248fafcefc5544004bbf1bd214fd` 加本轮插件和测试，文档前 Git 树 `5c11fa674de220af979889f813b923c71f57be70`，Debug macaron SHA-256 `15cef67cefc1523bd08f8419d66a0bed4320d4a6da232a2ff1a8c38adbd34309`。独立 HOME、CODEX_HOME、临时项目、随机回环端口，不启动 App、Web 或独立 Sync App Server。

根目录执行 `pnpm run check:rust`、`pnpm run build:rust`、`RUST_TEST_THREADS=1 pnpm run test:rust` 和 `pnpm check:repo`。均退出 0。Rust 默认 358 通过、0 失败、242 忽略，publication::reopen 子进程不重复计数。macaron 与 macaron_web_server 单元目标及六个文档目标零测试。提交前自动补跑 access::search_crosses_100_once_per_page_and_rechecks_grant，1 通过。其余忽略项未补跑。未改动 TypeScript。

- [宿主专项](../../../scripts/tests/plugin.mjs) 在根目录运行 `ENT_HOST=<官方原生绝对路径> node scripts/tests/plugin.mjs`。本地市场安装插件，显式调用 `$session-sync:session-sync`，首个模型输入含完整调用块。预期与实测一致，中文含空格目录的同一跟踪入口依次收到 `--version --json` 和 `setup --json`，转发到上述原生产物，版本 0.1.0-dev，退出 0、success=true、configured=false。两个场景均通过，退出 0。首次验证短名称未加载 Skill，HOME 在沙箱写入范围外，修正为限定名称和项目内私有 HOME 后重跑通过。
- [默认回归](../../../crates/macaron/tests/archive/plugin.rs) 在 crates 执行 `cargo test --locked -p macaron --test archive plugin::`。占位版无执行块，先失败 1 项，接入后 1 通过、0 失败。PATH 和明确指定兼容路径均实际调用 doctor，按契约返回 schemaVersion 1、success=false、退出 1，未掩盖静态检查的未知项。
- 两项开发验证通过，正式验收未判定。回环模型按固定命令驱动，不证明真实模型选参、登录或历史授权链。未补装 CLI，未验远端市场、无 jq 适配、Linux 或 Windows。Linux 预期同 macOS，需系统 jq 与隔离原生宿主。

### 程序身份复核 2027-01-02

TEST-01 和 [TEST-38 换版](#entry-replaced) 沿用[本轮条件与命令](#entry-host)。在 `0ed287ddf54339aef1f75b8f22fa550c10122240` 上增加 Skill 身份复核和 Rust 用例，更新文档前 Git 树 `175e79324eaaffb6881b61bec2920f529232749f`，原生程序摘要不变。回环宿主复跑 2/2，稳定程序仍依次探测、调用 setup，返回 0.1.0-dev、退出 0、未配置。固定解析目标，在探测前、探测后和业务执行前核对路径、文件身份及 SHA-256。要求安装目录可信且稳定，发现正在更新时暂停。最后一次检查与按路径执行不具备原子性，无法排除这两步间的并发替换。

仓库检查、Rust 检查、构建及串行回归均退出 0。默认 358 通过、0 失败、242 忽略，零测试目标仍为上述 8 个，提交前搜索边界专项 1 通过。其余忽略项未补跑。

### K10 补录 2026-12-24

#### 版本与验证条件

原生入口（TEST-01）客户端补证。被测代码与矩阵版本 `702736ef5553881e2fd924780ef764ce83401c03`，对比原提交，整个 macaron-web 无差异。[客户端](../../../packages/macaron-web/src/client.ts) 使用注入传输，Node 22.23.2、pnpm 12.15.0，无原生 RPC。临时 CODEX_HOME 下每例新建内存调用表和两项 v1 记录。

#### 复跑

根目录运行 `pnpm --dir packages/macaron-web run test -- tests/client.test.ts`，退出 0，6 通过、0 失败。按[用例](../../../packages/macaron-web/tests/client.test.ts)替换授权与响应，独立检查调用表和数据表。进程退出即释放样本，复跑使用新的临时目录。

#### 逐项实测

| 原生入口 断言 | 方向 | 预期 | 实测及定位 | 本层判定 |
|---|---|---|---|---|
| 路由和选择 | 正向 | 每请求发送一次，仅改选中项 | 首例六路由七次请求，ID 1 至 7，方法和参数逐次相符。两次决定后 selected 均为 v2，protected 均为 v1 | 通过 |
| 最小授权 | 反向 | 非法请求不发送 | 第 2、3 例未知路由、操作错配和无权创建目录调用 0 次。临时配置仅保存 1 次 | 通过 |
| 错误和断连 | 反向 | 隐去错误正文，丢失回复不重发 | 末三例返回 rpcError、invalidResponse 或 disconnected。重复绑定仅传输 1 次，保留上次结果，迟到与悬挂回复未覆盖状态 | 通过 |

#### 限制与复验

读回限进程内，未做持久写入或重启。缺 程序入口 至 版本隔离 的真实 Skill、安装、无 Plugin 独立运行、启动器透传及升级复检。接入正式适配器后重测。

### K10 集成复验 2026-12-24

被测代码 `ea61566dbcec0556498668d7d790eef40e7266ad` 合入主线 `c6a8803` 的 CLI、Core 和 Cargo.lock 变化。按[补录轮次](#k10-补录-2026-12-24)的环境、样本和命令复跑，6/6，七次派发后仅选中项变为 v2，拒绝路径零传输，断连不重发。本层通过，正式验收缺口不变。

### K13 本机服务 2026-12-24

原生入口（TEST-01）服务层补证。Darwin arm64，Rust 1.99.1，pnpm 12.15.0，httparse 1.10.1、getrandom 0.4.4。被测提交 `b7ab7db` 已合入 #12 的 Core 依赖，`6594a26afa8ed8c212985e3eba86833050e665d0` 再合入 #13，Rust 树不变。两次均在临时 CODEX_HOME 下运行[服务样本](../../../crates/macaron-web-server/tests/web.rs)，仅使用进程内计数器、动态端口、匿名管道与测试子进程，无真实会话和存储。

两次均在 crates 运行 `cargo test --locked -p macaron-app-server --test web`，各 5 通过、0 失败。根目录 `pnpm check:repo` 各 12/12，`pnpm check:rust` 和 `pnpm build:rust` 成功，`pnpm test:rust` 各 38 通过、0 失败、1 忽略（K10 宿主专用样本），7 个单元或文档目标为零测试。

| 样本与方向 | 预期 | 实测与独立读回 |
|---|---|---|
| local_only 反向 | 拒绝非环回 | IPv4、IPv6 通配和外部地址均返回 PermissionDenied |
| static_and_authorized_routes 正向 | 双环回提供声明资源，按授权分派 | IPv4、IPv6 分别绑定非零动态端口，首页 200，脚本含片段清理逻辑，预览 200 后各读回 1 次 |
| 同样本反向 | 拒绝越权且无副作用 | 伪 Host、错误或缺失 Origin、错误令牌、重复头、传输编码、正文、未授权保存、越界路径、未知资源与命令参数均 403。合法调用前计数 0，拒绝响应不含令牌 |
| independent_lifetimes_and_rebind 双向 | 断连不退出，关闭仅影响自身 | 断连后首页 200，原端口可重绑，重复停止后入口清空。替换实例和另一个独立实例各拒旧令牌、各接受自身令牌，合计读回 2 次 |
| eof_drains_admitted_write 双向 | EOF 停接并等待写入 | 管道关闭后新连接失败，停止线程仍等待，计数 0。放行后响应 200，退出后读回 1 |
| foreground_ownership 双向 | 仅自启实例受 stdin EOF 管理 | 两个真实子进程均能返回首页。自启实例 EOF 后正常退出，独立调用方读到原字节及 EOF 后预览 200、收到回调并显式关闭，两端口均拒绝重连 |

本层通过。HTTP 操作仅分派合成处理器，未冻结 RPC 名称。未接 CLI、正式页面和 Core 业务，未验证真实浏览器、Electron、跨平台安装及四入口独立业务。ENT-01 正式验收仍受阻。

### B16 本地命令 2026-12-24

程序入口 为 CLI 补证。原生 CLI 独立备份与查阅，核对成功、部分完成和用法错误。版本、配置、复跑、保护对象和写入后读回见[同轮完整记录](QRY-01-VERIFICATION.md#b16-本地命令-2026-12-24)及[逐项断言](QRY-01-VERIFICATION.md#b16-逐项实测)。本层通过，缺真实 Skill、恢复与同步，正式验收受阻。

### B16 本地命令与退出状态 2026-12-24

程序入口 在 Darwin arm64 复跑上一轮 CLI 样本，伪终端取消明确未发布，退出 1。本层通过，详见[同轮条件、断言和写入对照](QRY-01-VERIFICATION.md#b16-本地命令与退出状态-2026-12-24)。正式验收缺口沿用上一轮。

### 原生候选包 2026-12-25

原生入口 / TEST-01。macOS 26.5.1 arm64，原生 Codex 0.180.0，Rust 1.99.1，Node 22.23.2 和 pnpm 12.15.0 用于构建。基线 d9bd8218ec36eb610647957f4c1fe3e55216ec23 加 archive.rs、args.rs、native.mjs，Git blob 分别为 42b3ac6d8f0e75593b7a78084ce1a74f0866baeb、706ab2f245eceb0439bcc7b0a6814d1b8304dff9、29deed22290b4a3dcd99c6302d2f58f963341fb7。

根目录 `pnpm build:native "$OUT"`，输出 candidate-Xwguky/macaron-0.1.0-dev-darwin-arm64.tar.gz，SHA-256 为 `8756627299063c7292a3c5cdd7a3633eff2c6119945ba0f1ddcc5d58b9656ab7`。执行 `shasum -a 256 -c *.sha256` 原包成功，副本追加一字节后退出 1。独立空目录 `tar -xzf "$ARCHIVE"` 后仅有 macaron 和 version.json，空环境指定临时 HOME、空 PATH，`./macaron --version --json | diff - version.json` 一致，0.1.0-dev。

在 crates/ 执行 `LA03_CODEX="$HOST" ENT_BIN="$EXTRACT/macaron" cargo test --locked -p macaron-cli --test projects -- --ignored --skip publication::reopen --test-threads=1`。HOST 指向官方原生二进制。四项通过，失败 0，bind_local 另起 publication::reopen 1/1。首轮待确认提示放错分支，独立启动 reopen 缺父进程样本，3 过 2 败。修正分支和筛选后 4/4。增加终端配置后两次 2 过 2 败，绑定答复提取混入中文逗号及后文，按标点分隔后通过。

沿用[断源对照](QRY-01-VERIFICATION.md#联合确认与断源复验-2026-12-25)。每组新 HOME、CODEX_HOME、私有空 Local。只经官方 RPC 创建同名不同根项目 A/B 和非空合成会话。CLI 在线 PATH 只含原生宿主目录。顶层、setup、backup、thread 帮助无配置写入。按提示取 save 与 bind，核对项目 ID 和根，取同步 ID。仅确认 mask 后拒读，单独 grant 可读，revoke 后拒读。另一组从终端提取 mask 和 grant 联合确认，新增轮次再发布。移走来源和根目录，禁网、禁止写目标，独立进程按列表旧新旧读回 1、2、1 轮。核对遮盖、工具与内嵌图引用，其他项目及秘密标记未出现。空 PATH 读回成功，另以探针核对七次读取宿主启动和请求增量均 0，目标不变。自动化验证，未做人类可用性研究。仅同机明文单项目，最终候选另建，未发布。

本地 `pnpm run ci` 首次因测试命令多余借用被 Clippy 拒绝，修正后两轮通过。最终 Rust 208 通过、0 失败、7 忽略，6 个零测试结果。TypeScript 启动器 6、App 9、Web 16 通过，0 失败。另执行 `pnpm check:repo` 通过。以上不替代远端 CI 或整项验收。

### 许可提示复验 2026-12-25

原生入口。439383b 自审 P2 指出备份后可能误读为已获许可。修正文案与测试，archive.rs Git blob 14a27a10eeb903a82bb84ff19d7b326e11f0eb2b，其他生产代码同上。按[原生候选包](#原生候选包-2026-12-25)重建 candidate-jlfdXZ/macaron-0.1.0-dev-darwin-arm64.tar.gz，SHA-256 为 9f11eb65d25d972a5f57153fd6764eca4ea3747ce276d3141112729049382aee。原包校验通过，损坏副本退出 1，空 PATH 版本对照一致。解包程序四项正式宿主测试及独立子进程 1 项通过，包含仅备份拒读、单独授权与撤销、联合确认及断源选版。范围和缺口同上。

本地 `pnpm run ci` 通过，Rust 209 通过、0 失败、7 忽略、5 个零测试结果。TypeScript 31 通过、0 失败。

### LV01 macOS 2026-12-25

原生入口 独立解包后在清空环境的子进程运行帮助和业务命令。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。

### ARM64 原生包 2026-12-26

原生入口 开发复验。基线 27ea938 加工作区修复，按[构建清单](../../../deploy/native/artifact.json)执行 `CARGO_NET_OFFLINE=true pnpm build:native "$OUT"`。两个平台分别用 sha256sum 或 shasum -a 256 检查摘要，解包后 `macaron --version --json` 与 version.json 字节一致。

| 产物 | SHA-256 |
|---|---|
| macaron-0.1.0-dev-linux-arm64.tar.gz | `eae09af9404ae5da450dd0776e38051001346b73bbaf48d84eea23208294e3f4` |
| macaron-0.1.0-dev-darwin-arm64.tar.gz | `c16841b4b4b910904f1d28bbf1d3e9b06e8affca334551a0103c03686bfbaa3f` |

Ubuntu 24.04.5 解包程序为动态链接的 AArch64 ELF，SHA-256 `bc1da1599af393c0aa798a5aad850ad0317b9895606168e7f79b42094697f780`。[运行时复验](QRY-01-VERIFICATION.md#解包运行与回归范围)覆盖 CLI 和独立 RPC 客户端。不据此判定其他发行版、x86_64、插件或双端正式验收通过。

<a id="evidence-ent-01-02"></a>

## ENT-01-02 补装程序

<a id="entry-install"></a>

### 宿主补装与复检 2027-01-02

[TEST-01](../READINESS-ENTRY.md#test-01) 开发验证。基线 `c0252edc30840f27ea4d9bde3ad095d7324a9538`，文档前 Git 树 `eb4a5486d00daea133425f54ac6ee8fc76a51534`。macOS arm64、Node 24.19.0、pnpm 12.15.0、Rust 1.99.1，Debug macaron SHA-256 `84beda606dae973040fe4353e93af5a4111784f62c6ff6ae8585a2ff7ea7315b`。独立 HOME、CODEX_HOME、项目、临时市场和随机回环端口。

设置 ENT_HOST 为官方独立程序绝对路径，在根目录运行 [node scripts/tests/plugin.mjs](../../../scripts/tests/plugin.mjs)，再分别追加 `--install npm`、`--install native`、`--install wrong`。Codex CLI 0.149.1（低于支持下限）和 0.180.0-alpha.5.1 各 5/5，含原有已装与不兼容两例。初次构造 Skill 时替换串误展开，模拟下载参数位置也曾错判，修正后两端均退出 0。

| 断言 | 预期与独立读回 | 开发判定 |
|---|---|---|
| 缺可信发布信息 | 仓库原版计划退出 78。仅临时插件副本绑定版本、平台、包名与归档 SHA-256 | 通过 |
| 自定义 Registry | 真实 npm pack 按隔离 .npmrc 访问回环 Registry，归档下载 1 次。安装入口与样本逐字节一致，配置不变 | 通过 |
| 无 npm | PATH 无 npm，模拟 gh 校验 GitHub Releases 仓库、版本及平台文件名，复制归档 1 次，安装入口逐字节一致，配置不变 | 通过 |
| 原会话复用 | 上述两例各在一次 Codex exec 内两次独立调用，跟踪入口依次记录两组 --version --json 和 setup --json，均为 0.1.0-dev、未配置 | 通过 |
| 复检拒绝 | 同协议错误版本 9.9.9 退出 78，记录仅有下载和探测，setup 0 次 | 通过 |

回环模型固定驱动已加载的 [Skill](../../../plugins/macaron-session-sync/skills/session-sync/SKILL.md)。安装样本用跟踪入口转发真实 CLI。未验证真实模型决策、跨轮恢复、公开包及原生发布、两个公开市场、稳定支持版宿主、Linux 或 Windows。正式验收未判定。

根目录 `pnpm run check:rust`、`pnpm run build:rust`、`RUST_TEST_THREADS=1 pnpm run test:rust` 均退出 0。默认 361 通过、254 忽略、0 失败，排除 publication::reopen 子进程重复计数。macaron、macaron_web_server 单元及六个文档目标零测试。提交前搜索边界专项 1 通过。整理 Skill 后在 crates 单跑 `cargo test --locked -p macaron --test archive plugin::` 1 通过。未改 TS，未补跑其余忽略项。初版 Skill 含外部 URL，仓库检查拒绝。改用指定仓库的 gh release download 后，pnpm check:repo 退出 0，5299 个本地链接及格式通过。全量 Rust 在安装块调整前执行，最终版复跑受影响的插件专项。

### 授权源复验 2027-01-02

首轮静态自审发现旧计划未绑定有效 Registry。以 `08e188341a40f1b126cd008de34e6486bdfd37bb` 加返修，文档前 Git 树 `cf9b521cbded41b07274807a0eb236be00b4ef14`，沿用[宿主补装命令、环境及 CLI 摘要](#entry-install)。授权绑定非作用域包名和有效 Registry 的 SHA-256，查询和下载保持同一目录。原生路径绑定仓库。两版宿主各 5/5，固定源、无 npm、复检拒绝和两次调用的结果同上。npm 样本中测试端将配置切到第二个回环源后提交原计划，预期与实测均为退出 78，第二个源请求 0 次，未生成安装目录或调用记录，配置仍为测试端指定值。恢复原源并重新授权后仅下载 1 次。按上节命令复跑 Rust 检查、构建、串行回归和 pnpm check:repo 均退出 0，361 通过、254 忽略、0 失败，零测试目标同上，提交前专项 1 通过，5301 个链接及格式通过。仍未验证真实发布。

<a id="entry-bundle"></a>

### 正式打包候选复验 2027-01-02

首轮独审 P1 指出此前的临时改写不能证明交付入口可用。本轮在 `8b2fbeadc6cbb3834d2db5388531af95e3ee384f` 上增加[正式打包入口](../../../scripts/build/plugin.mjs)，文档前 Git 树 `ec016a116651005a76b65fef8f09fd9b1bc86309`。环境、CLI 摘要、隔离方式和四条宿主命令沿用[宿主补装](#entry-install)。[宿主专项](../../../scripts/tests/plugin.mjs)只提供合成材料和预期摘要，执行 `pnpm run build:plugin RELEASE_JSON TRUSTED_SHA256 NEW_DIRECTORY`，独立读回五项绑定值，直接安装输出目录，检查宿主已加载生成的安装块。源码无材料时仍退出 78。单独运行打包入口，错误摘要与已匹配摘要的空对象分别退出 1，均未创建输出目录。

两版宿主各 5/5，含已装与不兼容各 1 例。下表按 0.149.1、0.180.0-alpha.5.1 顺序记录生成 Skill 的 SHA-256 前 16 位及 TEST-01 读回。

| 样本 | 候选摘要 | 预期和结果 |
|---|---|---|
| 自定义 Registry | `21a2b1900a51a20e`、`c728d62b2cf92787` | 切源后旧计划退出 78，新源零请求，恢复并重新授权后归档下载 1 次。同一会话两次探测均为 0.1.0-dev，setup 两次返回未配置 |
| 无 npm | `818a0c06a9a17b1a`、`f93394d5ff0946d2` | 模拟 gh 核对仓库、标签和平台文件名，下载 1 次，同会话两次探测和 setup 同上 |
| 错误版本 | `ecb4a5c5f755a7ea`、`5f2a8bb8caf7b056` | 9.9.9 复检退出 78，业务 0 次 |

三组安装入口与样本逐字节一致，源配置未被安装改写。按上节命令执行 Rust 检查、构建、串行回归及 pnpm check:repo，均退出 0。361 通过、254 忽略、0 失败，排除重复子进程，零测试目标同上，提交前专项 1 通过。未改 TS。ENT-01-02 开发验证通过。发布方须独立核实材料和摘要，本轮未真实发布，正式验收及其他限制沿用上文。

<a id="entry-linux-arch"></a>

### Linux 架构选择复验 2027-01-02

[PR 180 平台选择意见](https://github.com/thundax-lyp/macaron/pull/180#discussion_r5122400255) 对应 TEST-01。基线 c4e1e3ade3c1eb83d7793a014597184e8342368c，文档前 Git 树 74f8b6be8520ae86f5e82e713bc6c5720acf52ee。沿用[打包候选环境和命令](#entry-bundle)，在 macOS 上直接调用 Skill 的 select_asset 函数，三组合成输入均符合预期。Linux aarch64 与 Linux-arm64 匹配，归档名为 macaron-0.1.0-dev-linux-arm64.tar.gz。x86_64 保持 linux-x86_64，aarch64 配 x86_64 计划退出 78。未在 Linux 宿主执行安装。

两版 macOS 宿主各 5/5，原生、npm、错误版候选 Skill SHA-256 前 12 位分别为 630ba108ec4f、410775d4e012、29e47136325e 和 eff031a5bba2、c16f97d62139、ffecad2a6ae4。原会话调用两次各下载一次、切源后新源零请求、错误版零业务，结果同上。按上述命令重跑 Rust 检查、构建、串行回归和 pnpm check:repo 均退出 0，去重后 361 通过、254 忽略、0 失败，零测试目标同上，提交前专项 1 通过。5312 个链接与格式通过。正式验收未判定。

### K11 安装与启动器 2026-12-24

#### 版本与验证条件

- 安装与复用、原生入口 / TEST-01，开发验证。被测提交 `83860289ac2ec3608942306ef963e7e0ee04ffa2` 含主线 `9bcc646`。Darwin arm64，Node 22.23.2、pnpm 12.15.0，两个包均保留 @types/node 22.20.8。
- [本机构建](../../../scripts/build/install.mjs)按[原生清单](../../../deploy/native/artifact.json)在 crates/ 执行离线 locked release 构建。独立程序 SHA-256 为 `f6b5a072b2ed1d1b0b261d2e725788d0049784f9c4eb4831217482b306f1afc5`。pnpm pack 生成 macaron-0.1.0-dev.tgz，包内含 package.json、dist/index.js、dist/launcher.js 和 native/0.1.0-dev/darwin-arm64/macaron。插件依据[内部清单](../../../deploy/plugin/bundle.json)接受 schemaVersion 1。
- 新建临时 CODEX_HOME，合成宿主分目录，隔离 PATH、HOME、配置和模拟安装位置。无真实会话、RPC、外部存储或下载。业务计数指放行后进入测试回调次数，回调仅执行版本探测。

#### 执行与复跑

1. 仓库根目录执行 `pnpm install --offline --frozen-lockfile`，再执行 `pnpm --dir packages/macaron run test -- tests/launcher.test.ts`。[进程用例](../../../packages/macaron/tests/launcher.test.ts)初跑 2/5，命名空间导入导致 process.on is not a function，结束残留的合成等待进程，改用默认导入后 5/5。
2. 执行 `node scripts/tests/install_check.mjs`。[安装样本](../../../scripts/tests/install_check.mjs)构建并运行原生和 npm 入口，先验证宿主禁止执行时直接拒绝，再执行两组各七种条件，14/14，退出 0。每轮使用新目录，finally 清理，断言异常非零。合入 #9 前后各跑一轮，结果一致。
3. `pnpm check:ts`、`pnpm build:ts`、`pnpm run test:ts`、`pnpm check:repo` 通过。合入前 TS 14/14，合入后启动器包 6、App 9、Web 7，共 22/22。仓库脚本 12/12，无失败、跳过或零测试包。
4. 本地 `pnpm run ci` 通过，Rust 28 项通过、7 组零测试、1 项忽略（parent.rs 中供 K10_SERVER 调用的辅助入口），其余检查计数同上。

#### 逐项实测与独立读回

| 场景与方向 | 预期 | 实测及定位 | 本层判定 |
|---|---|---|---|
| 安装与复用 正向复用 | 协议兼容直接调用 | reuseCompatible 两种环境分别复用 0.2.0 两次，程序内容不变，npm 探测标记不存在，无授权或安装调用 | 通过 |
| 安装与复用 正向安装 | 缺失或协议 2 时授权后选源，重复不重装 | exercise 的 missing、incompatible 各渠道均为授权 1、安装 1、回调 2。有模拟 npm 时沿用 NPM_CONFIG_USERCONFIG 并解包本地 tgz，无 npm 时复制独立程序。重新执行目标返回协议 1、版本 0.1.0-dev | 通过 |
| 安装与复用 反向保护 | 拒绝、安装失败、宿主仍命中旧程序均停止 | 两渠道 deny 安装 0，fail、throw、shadow 各尝试 1，均回调 0。前三种目标不存在，shadow 新目标可执行但宿主仍命中协议 2。逐次读回旧程序协议 2、[安装样本](../../../scripts/tests/install_check.mjs)中的 registry 配置、配置 configured、其他程序 keep 均不变 | 通过 |
| 原生入口 正向实包 | 无 Plugin 独立启动，原生无需 Node | PATH 为空时原生 --version --json 返回 success=true、协议 1、版本 0.1.0-dev。独立程序与暂存内嵌程序逐字节相等。bin 和原生 --help 退出 0，--version --bad --json 退出 2，标准流一致 | 通过 |
| 原生入口 正向透传 | 参数、标准流、信号、退出状态保持 | 7 个参数含空串、空格、中文与 shell 特殊字符，逐项相同，未创建 injected。标准输入 stdin 回显，标准错误 diagnostic，退出 23。SIGINT 触发子进程退出 31，SIGTERM 由父进程同信号退出 | 通过 |
| 原生入口 反向保护 | 无同版可执行程序不调用 Setup | 缺失、异版、success=false、协议 2、null、非法 JSON、探测退出 2、无执行权限八种均退出 1，业务标记不存在 | 通过 |

#### 限制与复验

测试宿主提供发现、授权和安装适配器，未验证 Marketplace 与 GitHub 插件实装、真实 Registry 或 Releases、Skill 首次配置和数据操作。未验证非 Unix 自启、信号语义及跨平台产物，Windows 仅测路径选择。正式验收受阻，待接入真实宿主、两插件渠道和业务入口后复验。不涉及持久会话写入或主机重启。

### K11 主线复验 2026-12-24

被测提交 `b1120951ab7ab48f0497420b0a1a0bd2cd700b85` 整合主线 `5391184`。Core 和 Cargo.lock 已变更，在[K11 安装与启动器](#k11-安装与启动器-2026-12-24)同一环境按相同命令和隔离方法重建两个入口，重跑全部样本。原生 release SHA-256 为 `446e3546edb51d5bd352bef9fa3e017efad7f90e5380bc2c11a913fcc756ffc5`，包内程序逐字节相同。

- 安装与复用 两渠道 14/14。兼容版各复用两次，缺失与不兼容均只授权和安装一次。拒绝、失败、异常、旧版遮挡四种情况均零业务回调。独立读回目标协议 1、旧程序协议 2，源、有效配置及其他程序保持原值。
- 原生入口 定向 5/5。无 Node 搜索路径时原生运行成功，npm 实包与原生均返回 0.1.0-dev，帮助与错误退出 0 和 2。七个参数、标准流、退出 23、SIGINT 转为 31、SIGTERM 同信号退出及八种拒绝结果与第五轮一致。
- 冻结安装、TS 检查和构建、TS 22/22、仓库检查 12/12 及本地全量 CI 通过。Rust 33 项通过，7 组零测试，1 项忽略同第五轮。本层通过，真实渠道、非 Unix 自启及业务验收缺口不变。

<a id="evidence-ent-01-03"></a>

## ENT-01-03 拒绝安装

[架构选择返修版](#entry-linux-arch)沿用下述取消与重试条件，两版各 3/3，源和程序读回不变。

[正式打包候选](#entry-bundle)复验 ENT-01-03，两个宿主各 3 例共 6/6。拒绝退出 78，前后程序清单、安装目录、源配置全文和下载与调用记录均相同。再次请求计划并匹配批准后才下载。开发验证通过，正式验收未判定。

### 宿主取消与重新授权 2027-01-02

沿用[宿主补装条件与命令](#entry-install)。两版宿主各 3 例，TEST-01 共 6/6。计划后拒绝和过期计划各退出 78。独立比较前后 PATH 样本目录清单、安装目录清单、.npmrc 全文、调用记录与下载次数，均未变，程序未落盘。重新请求计划后显式匹配授权才下载。回环模型用固定参数模拟决定，未核验真实用户对话及公开发布，正式验收未判定。

返修版沿用[授权源复验](#授权源复验-2027-01-02)的版本与运行条件。两版宿主各 3 例取消前后读回一致，切源拒绝另行读回，恢复后重取计划。

见[模拟安装与复检](#k11-主线复验-2026-12-24)。

<a id="evidence-ent-01-04"></a>

## ENT-01-04 隔离不兼容入口

<a id="entry-replaced"></a>

### 探测期间替换程序 2027-01-02

TEST-38 在[程序身份复核版本](#程序身份复核-2027-01-02)重跑 [installed_cli_is_entry_local](../../../crates/macaron/tests/archive/plugin.rs)。受控程序在返回有效协议 1 之前，以重命名分别替换符号链接本身或其解析目标。旧版首例失败，替换程序收到 doctor --json。修复后 1 项通过、0 失败，两种替换均已发生，跟踪文件各仅记录一次 --version --json，当前入口退出 78，替换程序收到业务参数 0 次。两次均用另一原生 CLI 按原快照重开 a，完整结果与换版前相同。本层通过，未改变正式验收结论及平台缺口。

<a id="entry-isolation"></a>

### 入口独立选版 2027-01-02

TEST-38 使用[同版宿主及默认回归](#entry-host)。将同一路径切换为 schemaVersion 2，预期只探测一次。实际跟踪仅有 `--version --json`，退出 78，没有 setup。另用默认回归构造 Local 合成会话 a，备份后移除合成来源，原生 CLI 按回执快照执行 `thread read a --snapshot ID --json` 留作对照。PATH 首项依次返回协议 2、无效 JSON，后方保留兼容程序。两次均退出 78，仅一次探测，无后续命令。每次拒绝后独立启动兼容原生 CLI 读回同一记录，完整 JSON 与初读相等。显式改选兼容路径后探测及诊断恢复，不再调用错误程序。历史未传给模型。本层通过，正式验收及限制同上。

见[程序复用与不兼容隔离样本](#k11-主线复验-2026-12-24)。
