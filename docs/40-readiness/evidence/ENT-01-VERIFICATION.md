# ENT-01 可用的产品入口验收证据

[需求](../../10-requirements/REQUIREMENTS.md#ent-产品入口与交互) · [验收分册](../READINESS-ENTRY.md#ent-01) · [当前状态](../CURRENT-READINESS.md#逐项需求状态) · [证据索引](INDEX.md)

## 1. 当前结论

[LV01 本轮实测](#lv01-macos-2026-12-25)，双平台验收受阻。另见 [ARM64 原生包开发复验](#arm64-原生包-2026-12-26)。

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| <a id="sample-ent-01-03"></a>ENT-01-03 | macOS 明文单项目 CLI 子集 | 通过 | [许可提示复验](#11-2026-12-25-许可提示复验)、[独立解包、正式配置及断源选版](#10-2026-12-25-原生候选包) | 其余入口、跨平台、正式分发和最终重建 |
| ENT-01-03 | Darwin arm64，客户端层 | 通过 | [6/6](#4-2026-12-24-k10-集成复验) | 仅限下列合成样本 |
| <a id="sample-ent-01-02"></a>ENT-01-02 | Darwin arm64，模拟宿主安装层 | 通过 | [两渠道各 7 组](#6-2026-12-24-k11-主线复验) | 真实插件渠道及网络安装待验 |
| ENT-01-03 | Darwin arm64，独立原生包和启动器 | 通过 | [进程测试 5 项与实包对照](#6-2026-12-24-k11-主线复验) | 缺跨平台及独立业务闭环 |
| ENT-01-03 | Darwin arm64，本机 Web 服务 | 通过 | [5/5](#7-2026-12-24-k13-本机服务) | 缺 CLI 调用、正式页面与业务联调 |
| ENT-01 全项 | 正式验收 | 受阻 | 缺完整入口 | 补齐四入口独立运行、安装和多版本兼容 |
| <a id="sample-ent-01-01"></a>ENT-01-01 | Darwin arm64，Local，CLI | 受阻 | [B16 返修复验](#9-2026-12-24-b16-返修复验)伪终端取消明确未发布，退出 1。[B16 本地命令](#8-2026-12-24-b16-本地命令)本层通过，原生 CLI 独立备份与查阅，核对成功、部分完成和用法错误 | 缺真实 Skill、恢复与同步 |

## 2. 2026-12-24 F10 原记录

[PR #6](https://github.com/thundax-lyp/macaron/pull/6) 的 `32824e464ffeb64daf8f0e901c4314f9b543d025` 记录定向 6/6、TS 9/9、仓库检查 12/12。未连接正式服务。

## 3. 2026-12-24 K10 补录

### 版本与验证条件

ENT-01-03（TEST-01）客户端补证。被测代码与矩阵版本 `702736ef5553881e2fd924780ef764ce83401c03`，对比原提交，整个 macaron-web 无差异。[客户端](../../../packages/macaron-web/src/client.ts) 使用注入传输，Node 22.23.2、pnpm 12.15.0，无原生 RPC。临时 CODEX_HOME 下每例新建内存调用表和两项 v1 记录。

### 复跑

根目录运行 `pnpm --dir packages/macaron-web run test -- tests/client.test.ts`，退出 0，6 通过、0 失败。按[用例](../../../packages/macaron-web/tests/client.test.ts)替换授权与响应，独立检查调用表和数据表。进程退出即释放样本，复跑使用新的临时目录。

### 逐项实测

| ENT-01-03 断言 | 方向 | 预期 | 实测及定位 | 本层判定 |
|---|---|---|---|---|
| 路由和选择 | 正向 | 每请求发送一次，仅改选中项 | 首例六路由七次请求，ID 1 至 7，方法和参数逐次相符。两次决定后 selected 均为 v2，protected 均为 v1 | 通过 |
| 最小授权 | 反向 | 非法请求不发送 | 第 2、3 例未知路由、操作错配和无权创建目录调用 0 次。临时配置仅保存 1 次 | 通过 |
| 错误和断连 | 反向 | 隐去错误正文，丢失回复不重发 | 末三例返回 rpcError、invalidResponse 或 disconnected。重复绑定仅传输 1 次，保留上次结果，迟到与悬挂回复未覆盖状态 | 通过 |

### 限制与复验

读回限进程内，未做持久写入或重启。缺 ENT-01-01 至 ENT-01-04 的真实 Skill、安装、无 Plugin 独立运行、启动器透传及升级复检。接入正式适配器后重测。

## 4. 2026-12-24 K10 集成复验

被测代码 `ea61566dbcec0556498668d7d790eef40e7266ad` 合入主线 `c6a8803` 的 CLI、Core 和 Cargo.lock 变化。按[补录轮次](#3-2026-12-24-k10-补录)的环境、样本和命令复跑，6/6，七次派发后仅选中项变为 v2，拒绝路径零传输，断连不重发。本层通过，正式验收缺口不变。

## 5. 2026-12-24 K11 安装与启动器

### 版本与验证条件

- ENT-01-02、ENT-01-03 / TEST-01，开发验证。被测提交 `83860289ac2ec3608942306ef963e7e0ee04ffa2` 含主线 `9bcc646`。Darwin arm64，Node 22.23.2、pnpm 12.15.0，两个包均保留 @types/node 22.20.8。
- [本机构建](../../../scripts/build/install.mjs)按[原生清单](../../../deploy/native/artifact.json)在 crates/ 执行离线 locked release 构建。独立程序 SHA-256 为 `f6b5a072b2ed1d1b0b261d2e725788d0049784f9c4eb4831217482b306f1afc5`。pnpm pack 生成 macaron-0.1.0-dev.tgz，包内含 package.json、dist/index.js、dist/launcher.js 和 native/0.1.0-dev/darwin-arm64/macaron。插件依据[内部清单](../../../deploy/plugin/bundle.json)接受 schemaVersion 1。
- 新建临时 CODEX_HOME，合成宿主分目录，隔离 PATH、HOME、配置和模拟安装位置。无真实会话、RPC、外部存储或下载。业务计数指放行后进入测试回调次数，回调仅执行版本探测。

### 执行与复跑

1. 仓库根目录执行 `pnpm install --offline --frozen-lockfile`，再执行 `pnpm --dir packages/macaron run test -- tests/launcher.test.ts`。[进程用例](../../../packages/macaron/tests/launcher.test.ts)初跑 2/5，命名空间导入导致 process.on is not a function，结束残留的合成等待进程，改用默认导入后 5/5。
2. 执行 `node scripts/tests/install_check.mjs`。[安装样本](../../../scripts/tests/install_check.mjs)构建并运行原生和 npm 入口，先验证宿主禁止执行时直接拒绝，再执行两组各七种条件，14/14，退出 0。每轮使用新目录，finally 清理，断言异常非零。合入 #9 前后各跑一轮，结果一致。
3. `pnpm check:ts`、`pnpm build:ts`、`pnpm run test:ts`、`pnpm check:repo` 通过。合入前 TS 14/14，合入后启动器包 6、App 9、Web 7，共 22/22。仓库脚本 12/12，无失败、跳过或零测试包。
4. 本地 `pnpm run ci` 通过，Rust 28 项通过、7 组零测试、1 项忽略（parent.rs 中供 K10_SERVER 调用的辅助入口），其余检查计数同上。

### 逐项实测与独立读回

| 场景与方向 | 预期 | 实测及定位 | 本层判定 |
|---|---|---|---|
| ENT-01-02 正向复用 | 协议兼容直接调用 | reuseCompatible 两种环境分别复用 0.2.0 两次，程序内容不变，npm 探测标记不存在，无授权或安装调用 | 通过 |
| ENT-01-02 正向安装 | 缺失或协议 2 时授权后选源，重复不重装 | exercise 的 missing、incompatible 各渠道均为授权 1、安装 1、回调 2。有模拟 npm 时沿用 NPM_CONFIG_USERCONFIG 并解包本地 tgz，无 npm 时复制独立程序。重新执行目标返回协议 1、版本 0.1.0-dev | 通过 |
| ENT-01-02 反向保护 | 拒绝、安装失败、宿主仍命中旧程序均停止 | 两渠道 deny 安装 0，fail、throw、shadow 各尝试 1，均回调 0。前三种目标不存在，shadow 新目标可执行但宿主仍命中协议 2。逐次读回旧程序协议 2、源 registry=https://example.invalid/、配置 configured、其他程序 keep 均不变 | 通过 |
| ENT-01-03 正向实包 | 无 Plugin 独立启动，原生无需 Node | PATH 为空时原生 --version --json 返回 success=true、协议 1、版本 0.1.0-dev。独立程序与暂存内嵌程序逐字节相等。bin 和原生 --help 退出 0，--version --bad --json 退出 2，标准流一致 | 通过 |
| ENT-01-03 正向透传 | 参数、标准流、信号、退出状态保持 | 7 个参数含空串、空格、中文与 shell 特殊字符，逐项相同，未创建 injected。标准输入 stdin 回显，标准错误 diagnostic，退出 23。SIGINT 触发子进程退出 31，SIGTERM 由父进程同信号退出 | 通过 |
| ENT-01-03 反向保护 | 无同版可执行程序不调用 Setup | 缺失、异版、success=false、协议 2、null、非法 JSON、探测退出 2、无执行权限八种均退出 1，业务标记不存在 | 通过 |

### 限制与复验

测试宿主提供发现、授权和安装适配器，未验证 Marketplace 与 GitHub 插件实装、真实 Registry 或 Releases、Skill 首次配置和数据操作。未验证非 Unix 自启、信号语义及跨平台产物，Windows 仅测路径选择。正式验收受阻，待接入真实宿主、两插件渠道和业务入口后复验。不涉及持久会话写入或主机重启。

## 6. 2026-12-24 K11 主线复验

被测提交 `b1120951ab7ab48f0497420b0a1a0bd2cd700b85` 整合主线 `5391184`。Core 和 Cargo.lock 已变更，在[第五轮](#5-2026-12-24-k11-安装与启动器)同一环境按相同命令和隔离方法重建两个入口，重跑全部样本。原生 release SHA-256 为 `446e3546edb51d5bd352bef9fa3e017efad7f90e5380bc2c11a913fcc756ffc5`，包内程序逐字节相同。

- ENT-01-02 两渠道 14/14。兼容版各复用两次，缺失与不兼容均只授权和安装一次。拒绝、失败、异常、旧版遮挡四种情况均零业务回调。独立读回目标协议 1、旧程序协议 2，源、有效配置及其他程序保持原值。
- ENT-01-03 定向 5/5。无 Node 搜索路径时原生运行成功，npm 实包与原生均返回 0.1.0-dev，帮助与错误退出 0 和 2。七个参数、标准流、退出 23、SIGINT 转为 31、SIGTERM 同信号退出及八种拒绝结果与第五轮一致。
- 冻结安装、TS 检查和构建、TS 22/22、仓库检查 12/12 及本地全量 CI 通过。Rust 33 项通过，7 组零测试，1 项忽略同第五轮。本层通过，真实渠道、非 Unix 自启及业务验收缺口不变。

## 7. 2026-12-24 K13 本机服务

ENT-01-03（TEST-01）服务层补证。Darwin arm64，Rust 1.99.1，pnpm 12.15.0，httparse 1.10.1、getrandom 0.4.4。被测提交 `b7ab7db` 已合入 #12 的 Core 依赖，`6594a26afa8ed8c212985e3eba86833050e665d0` 再合入 #13，Rust 树不变。两次均在临时 CODEX_HOME 下运行[服务样本](../../../crates/macaron-web-server/tests/web.rs)，仅使用进程内计数器、动态端口、匿名管道与测试子进程，无真实会话和存储。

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

## 8. 2026-12-24 B16 本地命令

ENT-01-01 为 CLI 补证。原生 CLI 独立备份与查阅，核对成功、部分完成和用法错误。版本、配置、复跑、保护对象和写入后读回见[同轮完整记录](QRY-01-VERIFICATION.md#4-2026-12-24-b16-本地命令)及[逐项断言](QRY-01-VERIFICATION.md#b16-逐项实测)。本层通过，缺真实 Skill、恢复与同步，正式验收受阻。

## 9. 2026-12-24 B16 返修复验

ENT-01-01 在 Darwin arm64 复跑上一轮 CLI 样本，伪终端取消明确未发布，退出 1。本层通过，详见[同轮条件、断言和写入对照](QRY-01-VERIFICATION.md#5-2026-12-24-b16-返修复验)。正式验收缺口沿用上一轮。

## 10. 2026-12-25 原生候选包

ENT-01-03 / TEST-01。macOS 26.5.1 arm64，原生 Codex 0.180.0，Rust 1.99.1，Node 22.23.2 和 pnpm 12.15.0 用于构建。基线 d9bd8218ec36eb610647957f4c1fe3e55216ec23 加 archive.rs、args.rs、native.mjs，Git blob 分别为 42b3ac6d8f0e75593b7a78084ce1a74f0866baeb、706ab2f245eceb0439bcc7b0a6814d1b8304dff9、29deed22290b4a3dcd99c6302d2f58f963341fb7。

根目录 `pnpm build:native "$OUT"`，输出 candidate-Xwguky/macaron-0.1.0-dev-darwin-arm64.tar.gz，SHA-256 为 `8756627299063c7292a3c5cdd7a3633eff2c6119945ba0f1ddcc5d58b9656ab7`。执行 `shasum -a 256 -c *.sha256` 原包成功，副本追加一字节后退出 1。独立空目录 `tar -xzf "$ARCHIVE"` 后仅有 macaron 和 version.json，空环境指定临时 HOME、空 PATH，`./macaron --version --json | diff - version.json` 一致，0.1.0-dev。

在 crates/ 执行 `LA03_CODEX="$HOST" ENT_BIN="$EXTRACT/macaron" cargo test --locked -p macaron-cli --test projects -- --ignored --skip publication::reopen --test-threads=1`。HOST 指向官方原生二进制。四项通过，失败 0，bind_local 另起 publication::reopen 1/1。首轮待确认提示放错分支，独立启动 reopen 缺父进程样本，3 过 2 败。修正分支和筛选后 4/4。增加终端配置后两次 2 过 2 败，绑定答复提取混入中文逗号及后文，按标点分隔后通过。

沿用[断源对照](QRY-01-VERIFICATION.md#35-2026-12-25-联合确认与断源复验)。每组新 HOME、CODEX_HOME、私有空 Local。只经官方 RPC 创建同名不同根项目 A/B 和非空合成会话。CLI 在线 PATH 只含原生宿主目录。顶层、setup、backup、thread 帮助无配置写入。按提示取 save 与 bind，核对项目 ID 和根，取同步 ID。仅确认 mask 后拒读，单独 grant 可读，revoke 后拒读。另一组从终端提取 mask 和 grant 联合确认，新增轮次再发布。移走来源和根目录，禁网、禁止写目标，独立进程按列表旧新旧读回 1、2、1 轮。核对遮盖、工具与内嵌图引用，其他项目及秘密标记未出现。空 PATH 读回成功，另以探针核对七次读取宿主启动和请求增量均 0，目标不变。自动化验证，未做人类可用性研究。仅同机明文单项目，最终候选另建，未发布。

本地 `pnpm run ci` 首次因测试命令多余借用被 Clippy 拒绝，修正后两轮通过。最终 Rust 208 通过、0 失败、7 忽略，6 个零测试结果。TypeScript 启动器 6、App 9、Web 16 通过，0 失败。另执行 `pnpm check:repo` 通过。以上不替代远端 CI 或整项验收。

## 11. 2026-12-25 许可提示复验

ENT-01-03。439383b 自审 P2 指出备份后可能误读为已获许可。修正文案与测试，archive.rs Git blob 14a27a10eeb903a82bb84ff19d7b326e11f0eb2b，其他生产代码同上。按[上轮环境与命令](#10-2026-12-25-原生候选包)重建 candidate-jlfdXZ/macaron-0.1.0-dev-darwin-arm64.tar.gz，SHA-256 为 9f11eb65d25d972a5f57153fd6764eca4ea3747ce276d3141112729049382aee。原包校验通过，损坏副本退出 1，空 PATH 版本对照一致。解包程序四项正式宿主测试及独立子进程 1 项通过，包含仅备份拒读、单独授权与撤销、联合确认及断源选版。范围和缺口同上。

本地 `pnpm run ci` 通过，Rust 209 通过、0 失败、7 忽略、5 个零测试结果。TypeScript 31 通过、0 失败。

## LV01 macOS 2026-12-25

ENT-01-03 独立解包后在清空环境的子进程运行帮助和业务命令。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。

## ARM64 原生包 2026-12-26

ENT-01-03 开发复验。基线 27ea938 加工作区修复，按[构建清单](../../../deploy/native/artifact.json)执行 `CARGO_NET_OFFLINE=true pnpm build:native "$OUT"`。两个平台分别用 sha256sum 或 shasum -a 256 检查摘要，解包后 `macaron --version --json` 与 version.json 字节一致。

| 产物 | SHA-256 |
|---|---|
| macaron-0.1.0-dev-linux-arm64.tar.gz | `eae09af9404ae5da450dd0776e38051001346b73bbaf48d84eea23208294e3f4` |
| macaron-0.1.0-dev-darwin-arm64.tar.gz | `c16841b4b4b910904f1d28bbf1d3e9b06e8affca334551a0103c03686bfbaa3f` |

Ubuntu 24.04.5 解包程序为动态链接的 AArch64 ELF，SHA-256 `bc1da1599af393c0aa798a5aad850ad0317b9895606168e7f79b42094697f780`。[运行时复验](QRY-01-VERIFICATION.md#解包运行与回归范围)覆盖 CLI 和独立 RPC 客户端。不据此判定其他发行版、x86_64、插件或双端正式验收通过。
