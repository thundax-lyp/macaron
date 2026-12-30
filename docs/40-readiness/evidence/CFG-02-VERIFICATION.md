# CFG-02 本机凭证交付结果验收证据

[需求](../../10-requirements/REQUIREMENTS.md#7-业务需求与验收) · [验收分册](../READINESS-CONFIGURATION.md#cfg-02) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| <a id="sample-cfg-02-01"></a>CFG-02-01 | macOS 环回 HTTP | 受阻 | [K06 复验](#3-2026-12-24-k06-主线复验) 一次性授权与合成交付通过。[CLI 开发验证](#4-2026-12-26-cli-与临时页) | 补真实后端与系统库 |
| <a id="sample-cfg-02-02"></a>CFG-02-02 | 同进程独立 Web | 受阻 | [K06 复验](#3-2026-12-24-k06-主线复验) 四种结束路径通过。[默认绑定独立读回](#6-2026-12-26-默认绑定独立读回) | 补桌面与独立 App 联测 |
| <a id="sample-cfg-02-03"></a>CFG-02-03 | 服务启动前置条件 | 受阻 | [K06 复验](#3-2026-12-24-k06-主线复验) 非交互拒绝。[CLI 开发验证](#4-2026-12-26-cli-与临时页) | 补实际后端无人值守任务 |
| <a id="sample-cfg-02-04"></a>CFG-02-04 | 地址与可信交接接口 | 受阻 | [K06 复验](#3-2026-12-24-k06-主线复验) 地址无秘密，交接失败停止。[CLI 开发验证](#4-2026-12-26-cli-与临时页) | 补原生桌面开页失败和手动回退 |

## 2. 2026-12-24 K06 服务层

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | 基线 e44ec1c，CFG-02-01～04，TEST-01、02、37、38 的服务层补证，未执行完整 RPC 主测 |
| 被测交付物 | 4aaa0a851e70049881893bd1e964073034f02a7f 的 [CredentialPage](../../../crates/macaron-web-server/src/credential.rs) 和[集成用例](../../../crates/macaron-web-server/tests/credential.rs) |
| 环境 | macOS 26.5.1 arm64，rustc 1.99.1，pnpm 12.15.0，锁定依赖 |
| 隔离与样本 | 临时 CODEX_HOME，IPv4 环回动态端口，单个合成输入、目标 A 和反例 B。可信交接由内存闭包模拟，无外部存储或原生会话 |
| 独立对照 | 测试端持有原绑定标记和调用计数，起始为原值和 0。独立 Web 通过另一端口读取首页 |

### 执行与复跑

1. 根目录设置 `export CODEX_HOME=$(mktemp -d)`。在 crates 下依次运行 `cargo test --locked -p macaron-app-server --test credential` 和 `cargo test --locked -p macaron-app-server`。专项 5 项通过，包内重复覆盖，合计 18 项通过、0 失败，parent 中由 TS 驱动的 1 项忽略，库单测和文档测试各 0 项。
2. 根目录运行 `pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust`、`pnpm check:repo`，最终均退出 0。工作区 Rust 复跑 50 项通过、0 失败、1 项忽略、7 个零测试目标。仓库脚本测试 12 项通过。开发中修正 Rust 字符串定界和测试导入语法后重新执行。
3. 每次用例新建实例，结束等待线程退出或释放句柄，重新连接确认拒绝。移除空临时目录，复跑重新分配端口和授权。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| CFG-02-01 授权及交付 | 正向 | 同一授权和提交各仅成功一次 | 两组并发各 1 次 HTTP 200，目标及输入匹配，CredentialsReady | 本层通过 | one_exchange_one_delivery_no_business_routes |
| CFG-02-01 隔离 | 反向 | 拒绝越权 | 伪 Host、重复 Host、伪 Origin、跨实例授权、跨目标、重放、历史、同步、预览、保存均 403，合法提交前计数 0 | 本层通过 | manual_url_is_public_but_cannot_authorize 及上述并发用例 |
| CFG-02-01 失败 | 反向 | 失败不重交 | 回调返回否，403，Failed，端口关闭 | 本层通过 | failure_consumes_the_session |
| CFG-02-02 半包等待中结束 | 反向 | 仅关闭当前页 | 500 ms 到期、页面取消、调用方取消、句柄释放后，独立 Web 四次均 200 | 本层通过 | termination_revokes_only_this_listener |
| CFG-02-03 启动 | 反向 | 不发授权 | 非交互、外部绑定、含认证信息的地址均在交接前失败 | 本层通过 | unsafe_launch_stops_before_delivery |
| CFG-02-04 交接 | 双向 | 地址可公开，授权独立 | 两实例随机值不同，URL 仅含环回地址、端口和根路径，交接返回否时启动失败 | 本层通过 | 两个启动及地址用例 |

### 写入与恢复读回

| 操作 | 请求结果 | 退出后测试端读回 | 重试与副作用 |
|---|---|---|---|
| 合成提交成功或回调拒绝 | 200 或 403 | 各 1 次，原绑定标记不变 | 端口不可重连 |
| 取消、到期、释放 | 无完成交付 | 各 0 次，原绑定标记不变 | 半包未触发交付 |

### 限制与复验

原绑定仅为内存对照，服务无配置写入接口。响应检查覆盖合成输入、页面及授权响应，页面禁止缓存，脚本检查未见持久存储和控制台调用。源码核对服务未启动命令或记录秘密。未采集真实浏览器、模型、CLI 参数或宿主日志。配置会话采用最长 15 分钟固定期限，调用方须提供可信本机交接和有界同步回调。正式入口接入后补测进程退出、真实凭证存储、恢复密钥、解锁和改密。

## 3. 2026-12-24 K06 主线复验

### 版本与验证条件

被测提交 `da85db0c63a9d6d36994534a4e2bdd6089f6014e` 整合 #18 主线 `0893a2d`。主线增加本地存储与风险扫描，凭证页未接入这两条路径。沿用[首轮](#2-2026-12-24-k06-服务层)的 macOS arm64 环境、场景、命令、隔离方法与对照，重新生成授权、端口和内存样本。

### 执行与复跑

按首轮顺序重跑。专项 5 项通过，服务包 18 项通过、1 项忽略，库与文档测试各 0 项。Rust 检查和构建通过，工作区 60 项通过、1 项忽略、7 个零测试目标。忽略项仍为 TS 驱动的父进程夹具。仓库检查 12 项通过，命令均退出 0。

### 逐项实测与写入读回

| 场景 | 预期及实际结果 | 判定 |
|---|---|---|
| CFG-02-01 | 并发授权与提交各 1 次成功。伪来源、重放、跨目标和业务路由均拒绝。成功和失败两例分别读回回调 1 次、原绑定标记不变，端口关闭 | 服务层通过 |
| CFG-02-02 | 到期、两种取消及释放时存在不完整请求，四次均读回 0 次交付、原标记不变、临时端口关闭，独立 Web 四次返回 200 | 服务层通过 |
| CFG-02-03 | 非交互和外部绑定未调用授权交接 | 服务层通过 |
| CFG-02-04 | 地址无秘密，跨实例授权被拒，可信交接不可用时启动失败 | 服务层通过 |

### 限制与复验

沿用首轮限制。合成回调未写入本地存储，未证明真实绑定及凭证在重启后保持不变。完整流程仍受阻。

## 4. 2026-12-26 CLI 与临时页

Mac 开发补证，关联 CFG-01-01、CFG-02-01～04 和 TEST-01、TEST-02、TEST-37、TEST-38。基线 2af560e57edd0b2dd946b7ae7d7c75efc37df124，限 crates 和 scripts/tests/credential.mjs 的 git diff --binary 摘要 SHA-256 为 5b87e3b84a660abdd344a0e806b7563befad2f08c8f7c2482869e56446bd2fd7。生产新增 335 行含清单，测试新增 455 行，另计自动生成锁文件。macOS 26.5.1 arm64，Rust 1.99.1、Node 24.19.0、pnpm 12.15.0、Chrome 159.0.8154.113。临时 HOME、CODEX_HOME、配置对照文件、动态端口、浏览器目录与进程内测试库均隔离，合成输入经匿名管道交接。未向系统凭证库写入测试条目。

| 场景 | 预期与实测 | 开发结论 |
|---|---|---|
| CFG-01-01、CFG-02-01 | CLI 解析合成 Git 目标，Chromium 授权后重放返回 403。分别确认更新、复用、撤销，独立读取内存库得到新值、新值、空。验证时端口已关闭。错误输入保留旧值，另一分支和 S3 无条目，锁库操作返回错误。浏览器未见控制台调用，输入清空，Cookie、localStorage、sessionStorage 为空，子进程输出为空 | 隔离验证通过。正式版本无验证器，仅支持明确目标撤销 |
| CFG-02-02 | Chromium 取消后仍为旧值。100 ms 期限到达或杀死运行 CLI 交接函数的测试进程后原端口不可连接，杀进程时独立监听仍可连接。对照文件未变。服务既有用例另测独立 Web | 通过，未杀真实桌面进程 |
| CFG-02-03 | 正式 macaron 二进制传非交互 Git setup 退出 1，重复加凭证页参数退出 2。JSON 失败、标准错误为空，回环目标无连接，目录无新增 | 通过，限配置入口 |
| CFG-02-04 | 注入无安全交接返回失败并关端口。浏览器以手动地址访问仍须授权。首轮及诊断复跑均卡在导航，3 通过 1 失败。改用 mock keychain、禁代理并调整隔离启动选项后通过，未单独归因 | 交接接口通过，系统提示和真实自动开页失败待验 |

根目录 pnpm run ci 通过，Rust 结果行共 228 通过、0 失败、10 忽略、5 个零测试目标，TypeScript 32/32。此前页面脚本的 Rust 字符串分隔符冲突已修复。指定 PATH 首项及 LA03_CODEX 使用 /Volumes/storage/utm-data/setup/macaron-ci/bin/codex 0.180.0，MACARON_HEADLESS_SHELL 指向 Google Chrome，LA12_CLI 指向本轮 target/debug/macaron。由 crates 执行下列补测，官方宿主用合成会话与 stdio RPC。结果单列，不与 CI 相加。

- `cargo test --locked -p macaron-cli --test credential_handoff -- --include-ignored --test-threads=1` 7/7，含 [Chromium 驱动](../../../scripts/tests/credential.mjs)。
- `cargo test --locked -p macaron-cli --test storage_config -- --include-ignored --test-threads=1` 25/25，含 Local 加入、切换及确认。
- `cargo test --locked -p macaron-cli --test projects -- --ignored --skip publication::reopen --test-threads=1` 5/5，另有独立读回子进程 1/1。
- `cargo test --locked -p macaron-app-server --test local -- --ignored --exact official` 1/1。

[新增用例](../../../crates/macaron-cli/tests/credential_handoff.rs)中 6 项非浏览器用例三端预期相同，Linux、Windows 未执行。Chromium 仅 Mac 适用。三端仍需隔离真实系统库与原生桌面、无浏览器宿主及异常退出实测。CFG-03 补加密、解锁、恢复密钥与改密，Git、S3 分别补真实数据集校验、授权更新和重新打开复用、拒绝及上传边界。未完成 Skill、RPC 主测及三端正式验收，状态仍受阻。

## 5. 2026-12-26 整合主线复验

第 4 轮提交 98a808106a3c9095939e1eca66c363529ded1c5f 整合主线 010e1658ddb275d03e0d641a57e8e1eacb417a56。相对该主线按第 4 轮范围计算的差异摘要为 6b7f05ffd4fe56b8729f8859f0a2ea6283609ade52eb59ae8862b64ded88d077。保留 Core 的 serde_json/raw_value、flate2 测试依赖与分平台凭证适配。cargo check --locked 通过。环境、隔离样本、命令、场景及判断条件沿用第 4 轮。

CFG-01-01、CFG-02-01～04 按上轮命令复验。credential_handoff 7/7，storage_config 25/25，projects 5/5 及独立读回 1/1，App Server official 1/1，均退出 0。临时页面关闭、合成授权读回、无上传与拒绝断言保持通过，Local 切换后两个目标可独立发布。未增加正式验收覆盖。

根目录 pnpm check:repo、pnpm run ci 通过。Rust 结果行共 234 通过、0 失败、10 忽略、5 个零测试目标。TypeScript 32/32，含 Chromium 面板。

## 6. 2026-12-26 默认绑定独立读回

CFG-02-02，关联 CFG-01-01、TEST-01。第 4、5 轮的 binding 对照文件只能说明该文件未变，不能证明默认配置保持原样。本轮删除该对照，补测正式 Local 配置与设备身份。基于 42ffb70e3d4c53c4bb39ce02d0bd9d897e0f36a8，限定 crates 的 git diff --binary 摘要 SHA-256 为 52b280b58a8e609248204633b1385b02ea50f8a47048ddce5cef8d85d2fb54d0。本轮仅调整[凭证测试](../../../crates/macaron-cli/tests/credential_handoff.rs)与文档，测试相对主线共 582 行，生产代码未变。

沿用第 4 轮环境和命令。3 个独立样本各用私有 HOME、CODEX_HOME 和空 Local 目录，以正式二进制执行 `setup --json --storage local --encrypted false --path <目标>`，退出 1 后取本次确认 ID，追加 `--confirm <ID>=save`，退出 0。另起进程读 `setup --json`，完整结果与保存结果一致。凭证操作在继承同组 HOME 和 CODEX_HOME 的独立测试进程执行，启动时核对两个目录。浏览器只接收合成数据，凭证仍使用内存库。

每次操作前后均启动新的 CLI 进程读配置。预期已配置的 Local 数据集及设备身份保持不变。另读 setup.json 的 dataset 与 CLI 的 repository 比对，通过 Device::open 打开 identity 并核对 CLI 的 device。比较 .macaron 全目录相对同一根的路径与文件字节，读回本身也不得改变目录内容。

| 样本 | 操作及实测 |
|---|---|
| A · chromium | Chromium 更新、取消、复用、撤销各自前后完整结果一致，4/4 数据集和设备 ID 相符，目录内容不变。取消后内存库仍为更新后的值 |
| B · no_channel_and_expiry | 交接拒绝、100 ms 期限届满分别读回，2/2 配置、身份及目录内容一致，原授权未变，监听关闭 |
| C · abrupt_exit | 父进程确认页面端口可连接后强制终止交接进程并等待退出，独立读回 1/1 配置和身份一致，目录内容未变。原端口不可连接，独立监听仍可连接 |

以上 7 组为 3 个用例内的操作断言，不另计测试数。配置建立、确认和状态读回使用正式 CLI，运行交接函数的进程注入测试库和交接通道。未验证真实桌面及系统库。三端业务预期相同，Chromium 仅 Mac 适用。Linux、Windows 本轮未执行，其余缺口沿用第 4 轮。

根目录 pnpm check:repo、pnpm run ci 均通过。Rust 结果行共 234 通过、0 失败、10 忽略、5 个零测试目标，TypeScript 32/32。补测 credential_handoff 7/7、storage_config 25/25、projects 5/5、独立读回子进程 1/1、App Server official 1/1，各命令退出 0。
