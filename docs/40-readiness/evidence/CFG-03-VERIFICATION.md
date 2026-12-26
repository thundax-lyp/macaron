# CFG-03 加密仓库开发验证

[需求](../../10-requirements/REQUIREMENTS.md#req-cfg-03) · [验收矩阵](../ACCEPTANCE-MATRIX.md#cfg-03) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

macOS 开发断言及 [Mac → Linux 独立加密包专项](SEC-03-VERIFICATION.md#4-2026-12-27-mac-到-linux-加密包)通过。正式验收受阻。前置范围按 [RST-04 第 3～6 轮](RST-04-VERIFICATION.md#3-2026-12-26-阅读权限复验)与 [CFG-02 第 6 轮](CFG-02-VERIFICATION.md#6-2026-12-26-默认绑定独立读回)核对。加密仓库的项目恢复逐项复用单线程回执、冻结和重试。Git、S3 条件改密和回环撤权见[93e6d2d 三种存储复验](REL-02-VERIFICATION.md#19-2026-12-27-三种存储批次复验)。

| 场景 | 环境 | 验收 | [首轮](#2-2026-12-26-mac-cli)与[独审补证](#3-2026-12-26-独审补证) | 缺口 |
|---|---|---|---|---|
| CFG-03-03 | Mac Git、S3 | 受阻 | [93e6d2d 三种存储复验](REL-02-VERIFICATION.md#19-2026-12-27-三种存储批次复验)。条件改密竞争仅一端成功，旧密码拒绝，新客户端凭新密码读回原快照。Git HTTP 撤权后抓取和重连均返回 403，分支保持。S3 代理撤权后原确认失败，独立核对 HEAD 未变 | 正式三端、真实系统凭证库及真实云未验。撤权无法收回已下载副本 |
| CFG-03-01 | Mac Local | 受阻 | 新密码与恢复密钥各自完成加入、绑定、恢复、[v2 交接复核](#4-2026-12-26-整合新版回执)、读回及重启续聊，内存库非交互读 | 三端系统库跨重启、Sync |
| CFG-03-02 | Mac Local、Docker Linux | 受阻 | 两种错误凭证和损坏密文分别拒绝，RPC 对照目标线程集合未变，仓库扫描无样本命中。[跨系统断源读回](SEC-03-VERIFICATION.md#4-2026-12-27-mac-到-linux-加密包) | 物理跨机、三端验收及安全评审 |
| CFG-03-03 | Mac Local | 受阻 | 只改头，旧密码拒绝，恢复密钥与已记住的主密钥仍有效 | 另一实机和系统凭证库，离线副本不受远端控制 |
| CFG-02-01 | Mac Chromium | 受阻 | 临时页面创建及记住密码解锁所得主密钥，实际头验证与内存凭证读回 | 原生提示及独立系统凭证库 |
| QRY-04-02 | Mac Core、CLI | 受阻 | 旧句柄、列表、附件、续页拒读，冻结仍可撤销本机许可 | 独立模型权限和多入口验收 |

## 2. 2026-12-26 Mac CLI

### 版本与隔离

- TEST-02、TEST-10。基线 b36b5ef2d42afa3c660af4570a442672781f5a4c，含 fed3a4c7450e33b5b1f483c906e8db2bca10eddb。相对基线的 git diff --binary 限 crates 和 scripts/tests/credential.mjs，SHA-256 为 6b8af22619710b2325559c09912382d05bca09d6fd4f271601175f222e1dc717。debug macaron SHA-256 为 e29821fe600bb7657365a1394c4b25e162b6f39a583a2eb86765f93983b80087。
- macOS 26.5.1 arm64，Rust 1.99.1，pnpm 12.15.0。指定 Codex 0.180.0，经官方 stdio App Server 实验 RPC。三套临时 HOME、CODEX_HOME、单根项目和独立 Local，合成应答端点。仅通过 RPC 创建、读取、恢复和续聊。测试结束销毁临时根。
- [隔离宿主](../../../crates/macaron-cli/tests/projects/encrypted.rs)以测试子进程调用正式 CLI 分派入口，替换桌面输入和系统库。明文初始化、官方宿主回归和配置状态另用实际二进制。[Chromium](../../../crates/macaron-cli/tests/credential_handoff.rs)用独立浏览器目录、模拟钥匙串及管道交接，实际启动临时页面，Core 使用真实加密验证器和内存凭证库。没有使用个人系统库。

### 执行与复跑

根目录使用下列环境，先运行 pnpm check:repo 和 pnpm run ci。补测串行运行，单列结果，不与 CI 重复相加。

```sh
export LA03_CODEX=/Volumes/storage/utm-data/setup/macaron-ci/bin/codex
export PATH="$(dirname "$LA03_CODEX"):$PATH"
export MACARON_HEADLESS_SHELL="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
export LA12_CLI="$PWD/crates/target/debug/macaron"
cd crates
cargo test --locked -p macaron-cli --test projects -- --include-ignored --skip publication::reopen --skip encrypted::driver --test-threads=1
cargo test --locked -p macaron-cli --test credential_handoff -- --include-ignored --test-threads=1
cargo test --locked -p macaron-cli --test storage_config -- --include-ignored --test-threads=1
cargo test --locked -p macaron-app-server --test local official -- --ignored
```

四条命令退出 0。projects 主进程 8 通过，reopen 两次各 1 通过，driver 仅由加密场景按操作启动并核对退出码和 JSON。credential_handoff 8 通过，storage_config 25 通过，official 1 通过。补测无失败、无零测试命令。其他平台本轮未运行。

### 逐项实测

| 场景 | 预期与独立读回 | 实测 |
|---|---|---|
| CFG-02-01、CFG-03-01 | 创建页未勾选另存不能提交，正式凭证页重复使用授权拒绝，关闭后读回 | Chromium 先拒绝再成功，页面关闭且无控制台或前端持久存储命中。CLI 读出 encrypted=true，记住后内存库一项，撤销后为空，仓库和本机配置树字节不变 |
| CFG-03-01 | 两个默认遮盖版本，后一版含内嵌 PNG。移动来源目录，分别用新密码和恢复密钥加入独立副本，绑定新项目后恢复首版 | 两端授权读回原文。重启 thread/read 和 thread/resume 核对项目和新线程，turn/start 后合成端点收到原消息和续聊消息各一次。副本逐文件不变 |
| CFG-03-02 | 未另存、错误密码加入不得改变配置及目录。确认恢复前替换密码或翻转密文字节，拒绝且无新增恢复意图 | 两端拒绝，恢复原字节后同一确认可用。独立扫描物理文件名与内容，快照、线程和同步标识、项目路径、合成正文、图片原字节与 Base64、密码和恢复密钥均未命中。仅覆盖样本，未证明访问模式隐私 |
| CFG-03-03 | 恢复密钥改密后对照仓库前后字节及新进程解锁结果 | 只有一个文件变化。旧密码失败，新密码和恢复密钥分别可读。已保存主密钥改密前后均可非交互读取。关闭后列表失败，非交互备份拒绝且仓库不变 |
| QRY-04-02 | 先成功读取图片引用并保留句柄和续页，再撤销自动解锁 | 旧句柄、同一图片槽、列表、续页全部拒绝，外层丢弃渲染结果。两台目标删除测试回执 ready 模拟冻结，锁定后只撤销阅读，重新解锁仍拒读。旧恢复确认重放仍冻结，意图文件不变 |
| CFG-03-02、CFG-02-01 | [Core 3 项](../../../crates/macaron-core/src/vault_tests.rs)验证授权范围、封装版本、密文复用及认证 | 本机目录、目标目录身份、设备和数据集独立分域。重复写不改密文，异名、异库、截断和损坏拒绝，未知版本和封装损坏拒绝 |

### 开发过程与限制

初次 thread/resume 返回 -32600，补齐隔离目标的合成提供方配置后通过。首次 Chromium 在测试 HOME 创建浏览器目录，使配置确认失效，改为独立目录后通过。格式检查、重复模块导入及新增测试借用编译错误已修复。加密选型与边界见[数据模型第 5 节](../../30-designs/DATA-MODEL-DESIGN.md#5-加密仓库与密钥封装)。未验证大仓库性能、断电、旧头回滚、真实系统凭证跨进程保持、Linux 或 Windows。远端撤权和加密独立导出留待下游。

### 最终检查

根目录 pnpm check:repo、pnpm run ci 均退出 0。Rust 按结果行含子进程统计 241 通过、0 失败、14 默认忽略，5 个零测试目标（App Server 库、CLI 主程序和三个文档测试）。TypeScript App 9、Web 17、启动器 6，共 32 通过、0 失败，含 Mac Chromium。单独执行 cargo test -p macaron-core --lib vault::tests 3 通过，CLI args 4 通过。按相对基线非空新增行统计，生产 829、测试 595，未计锁文件和文档。

## 3. 2026-12-26 独审补证

### 被测版本与差异复核

首轮基线和首轮候选固定如下。仓库根目录用 Git 2.50.1 直接输出原生补丁字节并计算 SHA-256，不拼接 GitHub compare 的逐文件文本。

```sh
base=b36b5ef2d42afa3c660af4570a442672781f5a4c
first=74a4a0bbdbfe0ff11130ed4edee6b696b6530f2a
git diff --binary "$base" "$first" -- crates scripts/tests/credential.mjs | shasum -a 256
git diff --binary --abbrev=7 --no-color --no-ext-diff --no-textconv "$base" "$first" -- crates scripts/tests/credential.mjs | shasum -a 256
```

两个结果均为 6b8af22619710b2325559c09912382d05bca09d6fd4f271601175f222e1dc717，与第 2 节被测快照一致。首轮只读自审覆盖上述双 SHA 全部 29 个文件，未报告有效问题。独审随后指出绑定混用和目标宿主缺少独立读回，首轮结论按下表限定。

本轮相对 first 只更改[加密宿主测试](../../../crates/macaron-cli/tests/projects/encrypted.rs)及文档。测试文件 Git blob 为 a0c48447cbfec91823ba21390252f18e7f226c42。将第二条 diff 的右端换成本轮候选提交，预期摘要为 25ea4777ecdd5005e2e91ac37ca299480744a4a7c4cec09076d80fcfa0389ab2。生产代码、依赖、debug macaron 二进制摘要均不变。本轮新增非空测试行 50，累计相对 base 生产 829、测试 631，排除锁文件和文档。

### 逐项实测

沿用第 2 节隔离环境、官方 Codex 0.180.0 和合成样本。仅汇报计数，不留线程 ID 或内容。

| 场景 | 首轮限制与本轮对照 | 实测 |
|---|---|---|
| CFG-03-01、CFG-02-01 | 首轮新密码端绑定使用了恢复密钥。本轮按设备固定输入类型，包括绑定预览和确认、损坏拒绝、恢复确认、授权读回、撤权后拒读与冻结重放 | 两端分别只用新密码或恢复密钥成功加入、绑定、恢复并读回。重启后各续聊一次，原消息与新消息各出现一次 |
| CFG-03-02 | 首轮只查意图和退出码。本轮错误密码或错误恢复密钥、损坏密文两类拒绝各自前后新启官方 App Server，不限定项目，分别用 thread/list 查活动和归档，包含全部测试来源和提供方。每类上限 50，若有下一页则失败 | 两端共四次拒绝，前后均为活动 0、归档 0。每次另查无恢复意图，副本逐文件字节未变。还原损坏字节后同一确认可用 |
| QRY-04-02、CFG-03-02 | 正向验证枚举确实能查到新线程，冻结撤权并重放旧确认后再次比对 | 两端续聊后均为活动 1、归档 0，唯一 ID 与恢复回执相符。冻结重放后集合和意图字节保持不变 |

该对照证明隔离宿主官方 RPC 可枚举的集合未改变，不推断接口不可见的瞬时状态。正式验收缺口同第 1 节。

### 本轮复跑

沿用第 2 节环境，先从 crates 执行 cargo test --locked -p macaron-cli --test projects encrypted_restart -- --ignored，首次补入集合断言后 1 通过。随后把恢复密钥端的错误样本也改为错误恢复密钥，按第 2 节四条补测命令串行复跑最终测试文件，全部退出 0。projects 主进程 8 通过，另有两次 reopen 各 1 通过，driver 按父用例逐次调用。credential_handoff 8、storage_config 25、官方宿主 1 均通过，无失败和零测试补测命令。

根目录 pnpm check:repo、pnpm run ci 退出 0。Rust 含子进程 241 通过、0 失败、14 默认忽略、5 个零测试目标，TypeScript 32 通过、0 失败，含 Mac Chromium。未与补测合计。三端系统凭证、加密导出和存储端撤权未补测。

## 4. 2026-12-26 整合新版回执

CFG-03-01～03、CFG-02-01、QRY-04-02，关联 [RST-03 第 3 轮](RST-03-VERIFICATION.md#3-2026-12-26-来源推进复验)。第 3 节候选 bada208771d9da2c425eb364afb725d351fc7e88 的追加自审无有效发现。此次将 #64 的 ec381ec5370b0df642fb8fcb91847e4c7cbf7f90 合入原分支，保留双方回归和历史证据。未另改生产逻辑。环境、隔离、原生接口及样本同第 2～3 节。

按第 3 节第二条原生命令，以 ec381ec5370b0df642fb8fcb91847e4c7cbf7f90 为左端、本轮候选为右端，限定 crates 和 scripts/tests/credential.mjs，差异 SHA-256 为 dc5f2f64bfc2543447f52b16e9036815ba588d775728f2191ba59f33b6db3e5d。加密测试 blob 为 ba80fbcc2c7474a9b1661b5217328b817f74e3d0，debug macaron SHA-256 为 d44c20c5ccc705b54c7b5a1de5e6429460671b403db5c46234564c8cc73608c1。相对最新基线生产 829 行、测试 697 行。

### 加密恢复与交接

在 crates 执行 cargo build --workspace --locked 和 cargo test --locked -p macaron-cli --test projects encrypted_restart -- --ignored，退出 0，专项 1 通过。[用例](../../../crates/macaron-cli/tests/projects/encrypted.rs)在两台隔离目标分别使用新密码和恢复密钥。

- 独立解析本机 v2 意图、created、ready、handed。created 与返回的目标 ID 一致，ready 包含同一意图及目标，handed 等于 ready 规范字节的 SHA-256。通过新启官方宿主 thread/attachment/list 和 thread/attachmentOwner/list 各读回一条，类型 macaron.restore.v2，键及载荷与本机回执相符，唯一归属为未归档的原目标。
- 仅删除测试目录的 handed，保留原生关联和其余回执。锁定时不能补写。解锁重新确认后复用同一操作及目标，第一次只补回缺失的交接摘要，第二次复核不改变任何回执。两次独立重查关联及归属均唯一。此样本覆盖已有关联的本机交接中断，未声称在加密路径注入了全部故障。
- 两端重启续聊后，原消息与新消息各出现一次。保留原错误凭证、损坏拒绝、锁定拒读和缺失 ready 的冻结撤权断言。重放后每台宿主仍仅有一条目标线程，回执未变。三端、真实系统库、安全评审、加密导出和远端撤权缺口保持。

### 集成复跑

沿用第 2 节四条补测命令，退出均为 0。projects 主进程 9 通过，包含加密恢复、明文恢复及 #64 来源追加版本后固定快照重试。另两次 reopen 各 1 通过，driver 仍由父场景驱动。credential_handoff 8、storage_config 25、official 1 通过，无失败和零测试补测命令。根目录 pnpm check:repo 和 pnpm run ci 通过。Rust 含子进程 243 通过、0 失败、15 默认忽略，5 个零测试目标同第 2 节。TypeScript 32 通过、0 失败，含 Mac Chromium。补测与 CI 不相加。
