# CFG-03 加密仓库开发验证

[需求](../../10-requirements/REQUIREMENTS.md#req-cfg-03) · [验收矩阵](../ACCEPTANCE-MATRIX.md#cfg-03) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

[第 11 轮 Local 专项](#11-local-双版本恢复与自动解锁撤销)在已测范围通过，CFG-03 正式验收仍受阻。下表与第 2～10 轮保留当时的范围和结论，历史 Windows 结果不参与当前双平台判定。

macOS 开发断言及 [Mac → Linux 独立加密包专项](SEC-03-VERIFICATION.md#4-2026-12-27-mac-到-linux-加密包)通过。[M5 Mac 同端恢复](#6-2026-12-27-m5-mac-同端恢复)已执行六格，正式验收受阻。前置范围按 [RST-04 第 3～6 轮](RST-04-VERIFICATION.md#3-2026-12-26-阅读权限复验)与 [CFG-02 第 6 轮](CFG-02-VERIFICATION.md#6-2026-12-26-默认绑定独立读回)核对。加密仓库的项目恢复逐项复用单线程回执、冻结和重试。Git、S3 条件改密和回环撤权见[93e6d2d 三种存储复验](REL-02-VERIFICATION.md#19-2026-12-27-三种存储批次复验)。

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

## 5. 2026-12-27 M5 Mac 基线

候选 `5eb29c3e098f7bdf9d8393e25139b1f68eb7076d`，逐项确认 #60～#76 中派单列出的 16 个提交为祖先。[M1 第 15 轮](RST-04-VERIFICATION.md#15-2026-12-27-m1-多归属修复复验)与[三种存储专项](REL-02-VERIFICATION.md#19-2026-12-27-三种存储批次复验)仅作前置依据。M5 受阻。

macOS ARM64 普通用户，Node 24.19.0、pnpm 12.15.0、Rust 1.99.1、Codex 0.180.0、RustFS 1.0.7 macOS ARM64（官方压缩包 SHA-256 `4b8c7cf06c9b1c640bf48efdb92f0ab6857cac2836f591f3642c81d2d2f0813f`）。独立 TMPDIR、CODEX_HOME 和 CARGO_TARGET_DIR，构建与 Rust 测试并发各 2。LA03_CODEX、MACARON_RUSTFS、MACARON_HEADLESS_SHELL 分别指向指定宿主、隔离服务和 Chrome。CLI SHA-256 如下。

- debug `50938e7b15088f7affa8b2926eb9522c64d53df334e46e3639b910973e2616d6`
- release `65957140160444420242fba0038168017c643f96ac28691ebbf61b4eca39ce1f`

预期默认检查通过、忽略项逐名补齐。以下命令均退出 0。脱敏逐例材料暂存本轮目录 `cfg03.XZ1bcpOW`。

| 命令 | Mac 实测 | 材料 |
| --- | --- | --- |
| pnpm run ci | Rust 主项 265 通过、71 忽略，另有 1 次过滤 64 项的子进程通过，未重复计入。TS 9 + 17 + 6 通过，无跳过 | ci.txt |
| crates 下 cargo test --workspace --locked、根目录 pnpm run test:ts | 复跑同计数。零测试为首个 lib 单测目标、main 单测目标和 app_server、cli、core 三个文档测试目标 | rust.txt、ts.txt |
| crates 下 cargo test --workspace --release --locked --no-run，根目录 pnpm test:extended | 前者仅编译。专项 71 通过，与默认忽略名单双向差集为空，含父项代验。Linux 专用 readonly_mount_rejects_preview_and_confirmation_before_writes 在 Mac 不适用 | ext.txt，SHA-256 `ee1d0fdaaf634be7472cc7e1413a5b26468a1fa68d0da397c5fa9798391761fa` |

尚未完成源码提前返回核销和三端逐例并集。Linux、Windows 未移交。CFG-01、CFG-02、DEV-01、SEL-03 切换与真实系统库隔离，REL-01～03 并发、兼容和服务撤权独立读回均待正式核验。Local、Git、S3 各自明文和加密九格均未核销（0/54）。BKP-01、SEC-01～03 双版本、拒写、断源恢复、重启续聊及重试副作用，加密格 CFG-03-01～03、QRY-04-02 双路径、锁定及损坏保护均待逐格取证。专项退出状态不计作矩阵通过。

## 6. 2026-12-27 M5 Mac 同端恢复

与[第 5 轮](#5-2026-12-27-m5-mac-基线)同一候选、工具和隔离目录。Mac → Mac 六格已执行下述断言，其余 48 格未执行。系统库及场景缺口未关闭，整轮受阻。

### 源码与运行清单

- Mac 默认忽略 71 个全名与 ext.txt 中通过项双向差集为空。publication::reopen 由 synthetic_local 读回，encrypted::driver、s3::driver、physical_reader 由对应恢复或远端证明父项启动。owned_service 经生命周期用例核对。每项只计一次。Linux bwrap 不适用，Chromium 的 AUT-01 在 ts.txt 实际通过。
- Rust 集成测试 17 处显式 `return;`。setup.rs:597 与 setup/switch.rs:167 在隔离子进程通过 1 项后返回。web.rs:222、credential_handoff.rs:129/455、core 的 local.rs:163 是服务、隔离身份、异常退出及并发读回子路径。archive.rs:905 已断言分页尾项，projects.rs:560 是取消归档回调。projects.rs:647/650 和 setup/host.rs:41/44 是请求流结束。offline.rs:284、encrypted.rs:803 分别完成取消与目标续聊断言。archive.rs:1054 和 support/windows.rs:10 是 Windows 控制台与 ACL 分支，待 Windows 核对。TypeScript launcher.test.ts:73 是 Windows 探针准备，另两处 launcher.test.ts:183、lifecycle.test.ts:244 均先断言 ESRCH。
- restore.rs:2292 是可选旧版媒体对照。按[媒体证据](MED-01-VERIFICATION.md)在 crates 用 `git archive 4a3c87110976e3384fca648884cd69d4704d6907 -- .` 导出，独立目标执行 `cargo build -j 1 --manifest-path <compat>/Cargo.toml --locked -p macaron-cli`。仅 MED01_PREVIOUS_CLI 指向该对照产物（SHA-256 `d3891160a455bc046e5e852f4d6c75ce4f6df007ba2164ef43091c23e6f5a2c8`），本轮 release projects 执行 `--ignored --exact offline::restore::media_project`，1 通过、64 过滤，含当前与旧版两条路径。未启用可选合成导出 MACARON_SYNTHETIC_EXPORT。未将旧版作为矩阵候选。

### 隔离与命令

取证目录 `cfg03.XZ1bcpOW`。仓库外使用 Rust 测试框架，复用候选 projects 的 Machine、官方 RPC、合成模型和 CLI dispatch，链接第 5 轮 release 依赖。未更改产品。临时编译入口 `sh build.sh`、`sh build-risk.sh`、`sh build-copy.sh` 以取证目录中的脚本绝对路径从仓库根执行，分别构建主用例、正文拒写和完整副本用例。D 指向取证目录，沿用第 5 轮环境。每次只选 `--exact offline::restore::s3::m5`，1 通过、65 过滤。

- `ORDER=<mask|original> sh run.sh <local|git|s3> <0|1>` 共 12 次，0 明文、1 加密。每次生成全新来源、存储及独立目标。Local 对照有序文件内容，Git 在回环随机端口用 Bearer 和 git http-backend 读写独立空裸库，直接读 main 与树中 blob。S3 使用独立 RustFS 1.0.7、随机桶与 dev/a 前缀，经 curl SigV4 直读 HEAD、索引及各对象并比对内容摘要。未使用项目 origin。
- Git 首次对合成目标 setup 无确认，系统库报“系统凭证库不可用，未使用明文回退。”[Git 访问路径](../../../crates/macaron-core/src/git.rs)直接调用 System.read。后续仅在测试子进程注入匹配目标的 keyring 内存适配器。S3 用既有 Sample 适配器，密码与恢复密钥由合成输入提供。此处验证实际存储服务，不能证明系统库跨重启。试跑还修正了把宿主摘要重复计入轮次、把可执行预览预期为退出 1、远端默认选择缺少 --from 的取证错误。正式运行按 turns 计数，正常预览退出 0，远端默认选择指定来源设备，固定版本只传快照 ID。

### 逐格读回

两列分别按首版的发布顺序记录。每项依次为来源 turns 摘要、第二版引用、旧版目标 ID 摘要、最新版目标 ID 摘要，均取前 12 位。Git 引用为提交 ID，其他值为 SHA-256。完整值见同名顺序、后端和模式组成的 txt 文件。

| Mac → Mac | 遮盖后原文 | 原文后遮盖 |
| --- | --- | --- |
| Local 明文 | 696b148b0a66 / 07b3ea7b6ccb / 5e423e9c8cbf / 207db1d2521b | 6cc44b21e683 / ea90c8095d57 / 7ad544d05d88 / 833768bf2c53 |
| Local 加密 | e750653b918b / 844791b21473 / 3fd2f57eeeb3 / e478cdbc3473 | 3176c26bd636 / d66d528e6baf / d592fcf52029 / 2912696fbe3b |
| Git HTTP 明文 | 02d8bf373c76 / fba8188c3d1d / 0ff1fe9f2751 / 6f659ebca341 | 80720de49d04 / 59f0ec5be183 / 03af7b6b6b4d / 6d86e686ad7a |
| Git HTTP 加密 | 45dab0995efb / e5540e2d2bed / d72aacd08706 / 963d46dfee36 | b13763377137 / 7812e355d1ed / aaebbed75990 / 0624b0aa7844 |
| RustFS 明文 | 9c67c98f284a / 2ec67869fa4c / c305015813de / da4679c98687 | 56046744219d / 09a7357dcaf8 / 4bd803681f68 / 4732fb15ab44 |
| RustFS 加密 | f1fadbffbeb6 / 5c114abf2eef / 143998416d75 / f1899dfe795b | d1b27f6a343b / 88177814a009 / 8a5aaf48275f / c5ba59ed4652 |

- BKP-01-01、SEC-03-02～05 的备份与恢复部分。每次首版 1 轮，标题含合成风险。取消不改变引用，同版两种表示 ID 不同，交替两轮复用均未再发布。追加第二轮后发布原文，断开整个来源目录。空目标指定遮盖版得到 queryOnly，无确认、线程或意图。默认预览选第二版，固定首版恢复成功，重试复用同一目标且意图集合不变。另一空目标执行默认恢复。两目标分别重启并续聊，回环请求中首轮各出现 1 次，第二轮仅在新目标出现 1 次。重新启动 thread/read 核对项目和新增轮。每组恢复前后存储内容相同。重新接回来源变更正文，旧确认拒写，发布仅遮盖新版后再次断源，第三个空目标默认选择新版并拒写，未回退。
- SEC-01-01～02、SEC-02-03～04、SEC-03-04～05 的拒写部分。另用 `sh run-risk.sh <后端> <模式>` 独立执行 6 次。合成正文风险在取消提示和遮盖回执均未泄露样本值，取消引用不变。断源后指定原文、遮盖版分别得到 risk、queryOnly，预览与执行均退出 1，无确认、线程或意图，引用未变。Local 使用复制的独立目录。
- CFG-03-01～02。6 次加密主验使用恢复密钥加入、密码绑定，恢复密钥执行旧版，密码执行最新版本。锁定、错误密码及错误恢复密钥未返回结果集。物理文件未命中标题、两条正文及口令样本。翻转一个二进制对象末字节后执行旧确认，拒写且目标、受损引用不变。恢复原字节后独立比对全部文件再执行。另用 `ORDER=mask sh run-copy.sh local <模式>` 完成 2 次，断开来源并移走原库，将全部文件重建为独立副本，逐文件比对后分别恢复两版，重启续聊通过。
- CFG-03-03 远端撤权部分。4 次 Git HTTP 主验由服务端停止接受原授权，旧客户端再次请求无结果集，main 和已恢复线程数未变。4 次 RustFS 主验重启原数据服务并更换合成授权，旧授权独立 GET 为 403，旧客户端无结果集，新授权读 HEAD 摘要未变。没有据此推断离线副本失效。
- 以上 20 次均通过。脱敏清单 M5SUMS 的 SHA-256 为 `1da244fef3f64b7f6a5b7707500427a814e041dd6ab777fcf9c3c0f4f8f70d34`，41 项已校验。每组销毁合成会话、明文库及服务数据，临时目录仅余编译缓存。

- SEC-03-05 另用 sh build-default.sh 编译，按 ORDER=<mask|original> sh run-default.sh <后端> <模式> 补 12 次，全部通过。每次只发布同版的两种表示，断源后不传快照 ID。两种顺序均预览并实际恢复原文 ID，重试复用原目标，重启续聊只含一次来源标记，独立读回新增轮。合计 32 次。补验清单 DEFAULTSUMS 共 16 项，SHA-256 为 `cb3e98178cbf52449085820e3f58d9ad67e79a63c0be79ab36474538dcd40f39`。
- 同版分层证据。rust.txt 的 vault::tests::representation_wire_offsets、redaction::tests::complete_escapes、mask_dependencies 和 ext.txt 的 representation_inherited_mask 均通过，覆盖明文与加密记录、转义、依赖及继承遮盖。encrypted_restart 的 auto-cycle 在内存库记住、改密、取消，已打开的附件、历史、游标、列表均拒读，旧密码及锁定非交互备份失败。此为 Local 专项，不能代替每个远端的锁定证据。

### 未关闭项

Mac 同端六格只记录上述实测。仍缺真实系统库自动解锁跨重启与取消、QRY-04-02 全部缓存和附件锁定、按格核对 SEC-01～02 工具输出及字节级遮盖、授权撤销后全路径读回。CFG-01～02、DEV-01、SEL-03、REL-01～03 仍需三端逐例对齐、并发与兼容证据。Linux 与 Windows 尚未移交，未执行其余组合。Sync 排除。不得以合成凭证适配器核销系统库，也不得以同端恢复代替跨端结果。

## 7. 2026-12-27 Linux 与 Mac 双向复验

候选仍为 `5eb29c3e098f7bdf9d8393e25139b1f68eb7076d`。由 Worker B 从本克隆 `git archive HEAD` 导出，传输两端 SHA-256 同为 `d65593d33554f6b603e0a7556959a321609b9aa877f633523043eea20f37730c`。M 表示 Mac，L 表示 Ubuntu ARM64。以下材料相对第 5 轮取证目录。M 与 L 共 24 格执行了恢复主路径，跨端同库再发布失败，不能放行。

### Linux 用例核对

- L 使用 UID 1000、独立源码、TMPDIR、CODEX_HOME、CARGO_TARGET_DIR，两个 CPU，Cargo 每次 1 个构建作业，Node 老生代上限 768 MiB，MALLOC_ARENA_MAX=2。Node 24.19.0、pnpm 12.15.0、Rust 1.99.1、Codex 0.180.0。Codex 版本探针告警临时目录下无法创建 PATH 别名，测试使用绝对路径。RustFS Linux ARM64 GNU 1.0.7 官方包 SHA-256 `147ef56079be712a242c4db43866ab269a6441a14214d66bac7ed22ef5db419e`。
- 根目录 `pnpm install --frozen-lockfile` 与 `pnpm run ci` 退出 0。Rust 主项 263 通过、72 忽略，子进程 1 通过另列。5 个零测试目标同第 5 轮。TS 31 通过，Chromium 跳过 1。crates 下 `cargo build --release --locked -p macaron-cli --bin macaron` 与 `cargo test --release --workspace --locked --no-run` 成功。debug、release CLI 的 SHA-256 分别为 `ffb52eb2e7619a7b6ab0cee2ec807922e4cb3484407fb61b5b5eba3f0cf50c05`、`4d36844fef0e2bead8080da0178aaf8b04b2f7f0a317ef3025e46554776b8651`。
- 首次 `RUST_TEST_THREADS=1 pnpm test:extended` 退出 1，67 通过、3 个 Chromium 不适用，bind_local、publication::reopen 的子进程退出 0 但未匹配目标通过行。改用 RUST_TEST_THREADS=2 分别以用例全名执行同一入口，两项均通过。最终 69 通过、3 不适用，保留首次受阻记录。按第 6 轮相同前置另构建 Linux 对照，摘要 `e8393868b368fde493db5bc845527567558253580afe7fcb2c72af6df9e01078`，media_project 含旧版路径 1 通过、64 过滤。Mac 两个目录 ACL 专项仅在 Mac 编译，Linux 以只读挂载用例验证拒写，未把未编译项计入通过。
- 同端按第 6 轮命令和预期执行。RustFS 尚未下载完成时 S3 的 10 次启动在 s3_service.rs:55 失败，保留 linux/pilot。分段补齐、校验包并核对版本后重建样本，S3 10、Git 10、Local 12 共 32 次通过。Git 走独立 HTTP 裸库，S3 旧授权直读 403，重启服务后新授权读回引用一致。服务用例仍用合成凭证适配器。
- 独立系统库补测。在临时目录解包 D-Bus 1.14.10 和 GNOME Keyring 46.1，使用本轮私有总线及随机解锁输入。`bash key.sh` 运行链接候选 macaron_core 的 keys.rs，按 write、read、absent 启动三个进程。每阶段 1 通过。Local、Git、S3 三种随机目标初始均不存在，写入后另一进程读值一致并删除，第三进程均读不到。已停止私有服务并移除临时库。未证明宿主重启或 CLI 自动解锁全链路。
- 运行清单 linux/ci.txt、ext.txt、bind.txt、reopen.txt、compat.txt 及逐例记录见 linux/LSUMS，清单 SHA-256 `cf19fd43021e9af6a14902e9f9c43f9d5ed95b8b88ca0d4f0d9718b3074c78ce`。ML.tsv 按目标与全名区分同名用例，包含专项入口行，SHA-256 `bc9738165b9072a8214b275bb1ce60e05c1de383be2b9014e74474840d0dba26`。

### 断源与拒写

每次用来源端独立候选构建启动合成项目。来源进程退出并销毁宿主后才启动目标。Local 完整库按字节传输，两侧比较排序内容摘要并移走来源库。Git 与 RustFS 分别使用 Mac 独立回环服务，Linux 通过 docker exec 标准流转发到相同服务，不经过项目 origin。每次直读 Git main 或 S3 HEAD 摘要。以下 12 格分别执行 M → L、L → M 的三个后端与两种保护模式。0 表示明文，1 表示加密。

| 执行入口 | 预期及实测 |
| --- | --- |
| node matrix.mjs 来源 后端 模式 two mask | 12/12。BKP-01-01 双版本预览和恢复，指定旧版写入后重试复用，默认新版使用另一目标。两次重启续聊均只含一次首轮，新版多出第二轮，分别读回新增轮与项目。 |
| 同入口 same mask、same original | 24/24。SEC-03-02～05 两种顺序分别交替两轮，无新发布。指定遮盖版拒写，默认恢复选原文并重试、续聊和重启读回。 |
| 同入口 late mask、risk mask | 24/24。SEC-01～03 旧授权在变更后失效，最新仅遮盖不回退，正文有风险的原文拒写。预览与实际选择均拒绝，无确认、原生线程或意图，库引用不变。 |
| node damaged.mjs 来源 后端 1 damage mask，Local 用 damaged-local.mjs | 6/6。CFG-03-01～02 主路径用恢复密钥与密码，锁定和两类错误输入均未给出结果集。另对新样本的 17 个非 JSON 二进制项各翻转末字节。Local 在确认加入时拒绝，原配置未改。Git、S3 在实际请求恢复时拒绝，三者均无目标线程或意图，受损引用未变。首次 Local 取证误期望加入成功，已保留失败并改为核对加入拒绝。 |

### 同库再发布反例

`node republish.mjs 来源 后端 模式 republish mask`。空目标从同库恢复，完成一次新增轮，重启 thread/read 确认后首次执行 `backup --project <目标绑定> --redaction original`，加密时追加 --unlock。预期取得原文风险确认并能继续验证继承历史。**12/12 未取得确认，无法验证后续发布。** 退出 1，确认数与结果行数均为 0。独立对照引用无变化，thread/list 仍为 1 个目标，thread/read 新增轮内容不变。没有替换仓库。取证程序的 verified 表示反例及读回可重复，不计业务通过。

- Local 四格返回“备份未完成，请核对本机项目范围、授权、归属与历史完整性。结果不明时先核对仓库。”见 [CLI 错误分支](../../../crates/macaron-cli/src/archive.rs)。未定位更具体的拒绝条件。
- Git、S3 八格返回“无法验证续聊来源、唯一关联或阅读权限，请核对原归档及授权。”[来源核对](../../../crates/macaron-core/src/backup/restore/chain.rs)在已恢复线程且配置含 git 或 s3 时返回 None，[正式发布](../../../crates/macaron-core/src/backup/formal.rs)据此暂停。未修改产品。
- grid、corrupt、republication 分别保留来源轮次、快照 ID、引用和目标摘要及结果。跨端启动曾有两次转发器提前退出，均在来源调用前停止，改用新端口重新执行。与 Local 加入预期错误一并保留在 failures。MLSUMS 91 项，SHA-256 `4efaa275ae31498fe76845569aeaf06ca4b84ee983e0ccd35cadc7c5da05e51e`。上述结论不包含 Windows、真实模型、原生旧轮重建、Sync 及第 6 轮未关闭项。

## 8. 2026-12-27 B 线重建与凭证库

Worker B 在 Mac、macaron-linux-b、macaron-windows-b 各自新目录展开源包，沿用第 7 轮候选 `5eb29c3e098f7bdf9d8393e25139b1f68eb7076d`，包含本轮之前的文证工作区快照。源包 SHA-256 为 `1e26d29b141057d93f12aabc3c7389738e01943c15b1841b7e72f0e6f190b95d`。本轮脱敏记录根目录为 `b-ci.1NgF0qrs`，旧环境文件不计本轮。三端 ARM64，Node 24.19.0、pnpm 12.15.0、Rust 1.99.1、Codex 0.180.0，CARGO_BUILD_JOBS=2。Windows Guest Agent 正常，活动会话 1 的 macaron 以 LIMITED、中完整性、非提升令牌运行，优先使用 lane-rust，CODEX_HOME 在 TEMP 外。Windows RustFS 1.0.7 为 x86_64 仿真。

三端根目录依次执行 `pnpm install --frozen-lockfile`、`pnpm run ci`，在 crates 执行 `cargo build --release --locked -p macaron-cli --bin macaron` 和 `cargo test --release --workspace --locked --no-run`。下表为最终退出 0 的结果，Rust 另各有子进程 1 通过。每端 5 个零测试目标同第 5 轮。未执行的忽略项不计通过。

| 记录 | Rust 通过 / 忽略 | TS 通过 / 不适用 | release CLI SHA-256 |
| --- | --- | --- | --- |
| mac/ci.txt | 265 / 71 | 32 / 0 | bec0b0098f917dc97faa28d438b2b89b461198f0f6bf98aca7b4a3f432fd93b5 |
| linux/ci.txt | 263 / 72 | 31 / 1 | f7978ea8b895e0fd9fb0b0eb22c4f4f4f766ac3933c3febde8cfba7b9a22e4c7 |
| win/stage.txt | 264 / 71 | 31 / 1 | f8dd14e043fe7ee13201b5c79609fc3f6d3b7377108ee5d535d388adb7edc25b |

- Mac 初次 CI 和单跑 Web 的 AUT-01 均失败，隔离 HOME 中 Chrome 退出 2。保留浏览器独立 profile 和临时 CODEX_HOME，恢复宿主 HOME 后 Web 17 通过，完整 CI 复跑通过。另两端 Chromium 不适用。
- 三端从 #66 源码独立构建旧版 CLI，用 MED01_PREVIOUS_CLI 指向该产物，执行 projects 的 `--ignored --exact offline::restore::media_project`，每端 1 通过，覆盖指定旧版后比对并提前返回的分支，不替代未指定旧版的完整流程。
- CFG-02、CFG-03 的系统库补测使用随机标识，各建 Local、Git、S3 合成目标。以 `keys --exact system_cycle` 分进程依次查空写入、比对读回并删除、再次查空。Linux 私有 D-Bus 和 GNOME Keyring、Windows 系统凭证库各 3 次通过。Windows 临时夹具初次链接缺 windows.0.53.0.lib，补库目录后通过，另一次混用不同构建的 rlib 导致 E0308，改用同批测试依赖后编译通过。
- Mac 隔离 HOME 的 System 首次查空失败，底层 keyring 对三种独立合成目标均返回 `A default keychain could not be found.`，未写入。未切换个人钥匙串，未改用户配置。此项为环境受阻。系统库独立读回不覆盖产品切换、撤权及快照恢复，不能据此放行。

## 9. 2026-12-28 B 线恢复与撤权

本轮候选、产物、隔离目录和限制沿用第 8 轮。维护前的格子不累计。M、L、W 分别代表 Mac、Linux、Windows。按第 6、7 轮的合成样本和断源断言，以新产物和独立库重新执行。系统凭证库单列，远端会话夹具注入合成凭证，未验证真实用户配置。收到安全协调后暂停可能启动浏览器的入口，此前的浏览器结果只记录当时实测。

- `pnpm test:extended` 在 M、L 分别 71、69 通过，M 的 Linux 只读挂载 1 项不适用，L 的 Chromium 3 项不适用。两端 `bash self.sh` 各 32 通过，分别为 12 个双版本、12 个默认选择、6 个风险拒绝和 2 个 Local 全库复制。S3 轮换后各 4 次旧凭证 GET 返回 403，换回新凭证核对原 HEAD。Git 服务撤权后拒绝，直接核对 main 和目标线程。记录见 mac、linux。
- M 与 L 双向按第 7 轮命令复跑，grid 下 60 次通过，corrupt 下加密损坏拒绝 6 次通过。首次编排因隔离 HOME 未定位 Docker 套接字，在建立临时目录时停止。指定 B 容器所在 Docker 上下文的套接字后用新样本重跑。
- republication 下 12 次均复现同库首次原文再发布无确认项，确认数 0，未发布，引用和目标独立读回未变。失败仍在第 7 轮候选，不以异库替代。A 负责修复，合并后须重新冻结候选并重建。
- W 以非提升任务运行 local.mjs。加密 Local 默认选择先遮盖的一次失败位于 restore.rs:229，setup 返回“需要确认。”，新样本重跑 1 次通过，保留间歇失败。S3 临时夹具轮换时缺 Windows 环境变量，在 s3_service.rs:113 报 unavailable。仅为夹具重启补与首次启动相同的 SystemRoot 和隔离用户、临时目录，重编后两种顺序与两种模式共 4 次通过。见 win/retry.txt。
- 三端逐例并集见 `cases.tsv`，普通 Rust、TS 与扩展入口分行记录，按平台编译或注册的差异单列不适用。共 445 行，M、L、W 分别 368、363、363 通过，71、72、71 忽略，6、10、11 不适用。W 扩展入口 68 通过，Linux 只读挂载和三项 Chromium 不适用。扩展子进程按父测试断言计入扩展入口，未把默认忽略直接当作通过。
- 源码核销：setup.rs 的 replaced_root_or_source_invalidates_saved_selection 与 setup/switch.rs 的 round_trip_isolates_grants_and_invalidates_reader 在子进程有 1 项通过才允许父进程提前返回。credential_handoff.rs 的隔离分支在执行回调后返回，setup/host.rs 的两个返回结束单次连接。projects/offline.rs 的 other_project_cancel 和 two_versions 分别覆盖提前返回及后续流程。media_project 旧版分支另见第 8 轮。
- 三端均通过 switch::temporary_probe_cancel_and_failed_switch_keep_default、switch::two_switches_can_only_commit_once、switch::join_reinstall_and_rename_never_take_a_source_ref 及扩展 switch::host::independent_publications_after_switch。三端扩展 git_remote_proofs、s3_remote_proofs 和 retry_pinned_version_after_publication 均通过。仅支持对应切换、隔离、引用和重试断言，不能代替 DEV-01-04 同库再发布或系统库端到端验收。
- W 与 M、L 双向，`node wingrid.mjs 来源 后端 模式 two mask 目标` 共 24 次双版本通过，`windamage.mjs` 加密损坏 12 次通过。Windows 首次接收信号遇 EBUSY，改为等待文件写完并有限重试删除后继续。Local 和 S3 的 16 次同库再发布均无确认，Git 的一次在协调停止时中断，不作判定，其余 7 次未执行。旧候选已知问题不再重复。记录见 wgrid。
- W 同端首跑 32 项中 27 通过，另 5 项如上，独立重跑 5 通过。Git 两种模式和两种顺序共 4 次撤权后拒读，核对引用与线程未变。至收到 #80 优先复验调度时，涉及 W 的跨端 same 已记录 43 通过。M → W 先遮盖有 3 次失败，Local 明文和 Git 加密在目标 restore.rs:229，Git 明文在来源 offline.rs:32 清理临时目录时失败。余下 2 次及 late、risk 各 24 次未计入，转入新候选。旧轮 54 格均已执行双版本主路径，未逐格核销全断言。未将部分结果判为正式通过。

## 10. 2026-12-28 合入 #80 后同库优先复验

旧轮记录提交 `35e81f181f766a8f1a3e450b6c9018e25e52e5e4`，在原分支整合 #80 后为 `f3893feafd95fe281a533d0c0842168dd93572ab`。被测版本为 MASTER 指定的 `fe43f34196e13278bba5ea2d4281f61619eac64f`，两者的 crates、packages、scripts 无差异。三端独立展开 `git archive --format=tar.gz origin/main`，SHA-256 为 `cd9fd5c040573b9f1d12eb039bc31a7fd16bd64b7ab9cbde7a07f9f13770e014`。沿用第 8 轮 B 线工具版本、身份、并发和证据根目录，使用 r80 源码、target80 构建目录、独立临时样本和 CODEX_HOME。三端均未执行本版本 CI 或浏览器入口。

在 crates 执行 `cargo test --locked --release -p macaron-cli --test projects --no-run`，进入 macaron-cli 对该产物执行 `--ignored --exact offline::restore::joined_first_original`。每端 1 通过，0 失败，65 过滤。覆盖未授权拒绝、授权后首次原文发布、来源文件及 B 新引用读回、竞争和已发布设备批次，详见[场景断言](RST-04-VERIFICATION.md#18-2026-12-28-已发布设备批次复验)。

| 记录 | release CLI SHA-256 |
| --- | --- |
| mac/joined80.txt | b01d92c75990c8d42da0dbaef55ab27175b8b74a784f99a13d3a1acdde5e1b91 |
| linux/joined80.txt | b3518cb821781f01ebb691ea667e534a0d6c02327c9f3f4317806a422010051e |
| win/joined80.txt | 5e2f44273239f52ec63f46737f6f9f9e9e7e1cd1a9e3f7aac02bbffcedb94592 |

**更正第 7、9 轮的归因。** 旧夹具未在恢复后单独授予来源阅读权限，记录的零确认只证明权限未继承，不能单凭该结果判定同库发布缺陷。授权后仍失败的旧版反例见[第 16 轮](RST-04-VERIFICATION.md#16-2026-12-28-同库首次原文发布)。本次保留拒绝断言，在同一目标上用原版本和来源线程执行 restore，选择 grant 后才申请原文发布。按原授权边界未切换到异库。

- DEV-01-04、BKP-01-01、SEC-03、CFG-03。用 `node granted.mjs 来源 local 模式 republish mask` 及 `node wingrant.mjs 来源 local 模式 republish mask 目标`，M、L、W 六个不同端方向各明文、加密一次。after80/grants 下 12/12 通过。断源恢复、重启续聊并独立读回后，首次请求均无确认项，单独授权仅准阅读，再请求均有 1 个确认项。确认后每库文件由 19 增至 35，全部原文件逐字节保持不变，重试返回相同快照且未发布，文件集不变。RPC 再查目标仍唯一且轮次未变。
- Git 和 S3 各对 M → L 明文、加密执行一次相同授权对照。4 次均能完成原始恢复及续聊，另授阅读许可后仍无继承续存确认，远端引用未变。[来源复核](../../../crates/macaron-core/src/backup/restore/chain.rs)拒绝 Git、S3 继承，[正式发布](../../../crates/macaron-core/src/backup/formal.rs)明确连续换机仅支持 Local。这是当前范围限制，不计为远端再发布通过。未修改产品或放宽权限校验。
- 首批不含单独授权的对照见 after80/g80。M → L Git 加密一次在来源 offline.rs:32 清理临时目录失败，后续单独授权对照已重新生成样本。Windows 临时夹具首次链接选到缺 UI 特性的 windows-sys，改选同批含对应特性的依赖后编译通过。环境准备不计产品断言。

### 第 10 轮专项与缺口

补测记录见 after80 下 mac、linux、win。各端从 crates 使用 `cargo test --release --locked` 或其产物，未运行可打开浏览器的场景。每端 66 项通过，按最终唯一用例统计，不含 joined_first_original、系统库及矩阵。

| 记录和入口 | 每端通过 | 覆盖范围 |
| --- | ---: | --- |
| switch80.txt，storage_config 过滤 switch::，含忽略项，单线程 | 7 | 探测、取消、失败、改名及重装、切换竞争、许可隔离和独立发布 |
| switch80.txt，macaron-core 的 backup、identity、storage、versions_a | 37 | 28、5、3、1。首次发布、丢失应答、版本及设备身份保护 |
| auth80.txt，credential_handoff 精确选择 scoped_and_verified 和 blocked_store_never_falls_back | 2 | 合成适配器拒绝错误更新、分支与后端隔离、拒绝明文回退 |
| auth80.txt，macaron-core --lib 过滤 vault::tests::、git::tests::、s3::tests::，含忽略项，排除单独启动 physical_reader | 11 | 封装、命名与本机身份绑定、Git 竞争及撤权、S3 条件写和传输故障 |
| impact80.txt 和 reader80.txt，projects 的 offline::restore:: 下逐项 --ignored --exact | 9 | restore_chain、encrypted::sealed_default_batch、scope 下 archive_preserves_replica_grant、first_batch_interrupted、first_batch_uncertain，s3 下两后端 sealed_batches 及 proofs 下两后端 remote_proofs |

首跑未设置 MACARON_REL02_READER，M、L 各 2 项 remote_proofs 在 proofs.rs:295 失败。W 在 Git 第 1 项失败后中止，其后 3 项未执行。三端分别用 `-p macaron-core --lib --no-run` 取得本端同版本读取程序，指定变量后 M、L 各补跑 2 项，W 补跑 4 项，均通过。physical_reader 由证明用例调用，不另计通过。

**系统库边界。** Linux 和 Windows 使用第 10 轮产物重新执行第 8 轮系统库流程，各 3 阶段通过，见 linux/keys80.txt、win/keycheck80.txt。Windows 初次任务缺调用模块导入，写入前中止。Mac 独立 HOME 首次读取即拒绝，1 失败，见 mac/keys80.txt。只读核对 [System](../../../crates/macaron-core/src/credential.rs) 和 keyring 3.6.3 的 macos.rs，Entry::new 未设目标域，默认 User，get_keychain 经 security-framework 调用 SecKeychainCopyDomainDefault，不能传入临时库。单独用原生引用读写自选库无法核验产品路径。B 线未登记独立 Mac 测试登录会话，未变更默认库、搜索列表或权限。需独立非个人 macOS 会话及预置可无交互读写的测试默认钥匙串。缺库拒绝和适配器测试不能替代真实系统库成功路径。

### 暂停时矩阵

按第 6、7、9 轮相同断言执行新样本。当前仅交付阶段记录，未通过正式验收。

| #80 入口 | 已记录的结果 | 缺口 |
| --- | --- | --- |
| self.sh 和 local80.mjs | M、L 各 32 通过，W 30 通过。三端各 12 个双版本顺序用例通过 | W 加密 Git 默认选择原文优先中断，风险拒绝未执行 |
| grid.sh 和 w80.sh 的 two | M 与 L 双向 12 通过，涉及 W 的 23 通过 | L → W 明文 S3 来源初始化失败，restore.rs:229，未到目标 |
| 加密 damage | M 与 L 双向 6 通过，涉及 W 的 12 通过 | 只计指定损坏断言 |
| 同版顺序 same | M 与 L 双向 24 通过，涉及 W 的 21 通过 | W → L 明文 S3 遮盖优先在来源 restore.rs:229 失败，L → W 加密 Git 遮盖优先暂停，另 25 次未执行 |
| late、risk | M 与 L 双向各 12 通过 | 涉及 W 的各 24 次未执行 |

双版本主路径按来源、目标、后端、保护方式去重，同端 18 格加跨端 35 格为 53/54。不能据此推算全场景通过数。两次来源初始化失败仅定位到命令退出码断言，未证明是服务或产品故障。对应日志在 after80 的 mac、linux、grid、corrupt、wgrid 以及 win/local80.txt。未复跑失败项。浏览器交付、三端完整 CI、逐例并集及提前返回核销、本机系统库、完整撤权与场景矩阵仍需在最终候选补齐。独立 macOS 虚拟机恢复镜像在下载阶段暂停，尚未建成或验收，未使用个人钥匙串。

## 11. Local 双版本恢复与自动解锁撤销

2026-12-28，CFG-03-01～03、CFG-02-01～04、BKP-01/02、RST-04、SEC-03-05。Local 双版本与下列专项断言通过。整项验收仍缺 macOS 专用账户和系统钥匙串、真实 Desktop、物理跨机、Sync、服务端丢失设备撤权及独立安全评审。未执行 Windows、Git 或 S3 后端专项。

### 候选与边界

M 为 macOS 26.5.1 ARM64，L 为 Ubuntu 24.04.5 x86_64 容器。Node 24.24.0、pnpm 12.15.0、Rust 1.99.1、Codex 0.180.0。隔离 HOME、CODEX_HOME 与 Local 目录，官方 App Server RPC 和回环合成模型。只传合成仓库、映射或独立包，核对传输摘要，不传 HOME。未使用个人钥匙串。

- 双端快照 SHA-256 为 `0c2d236568da35ae5cb72a62c21649eebd90377f5519b16cc5b3925ef6c3b6f3`。与 f44083b3a64c4a78dbfeb9d3c7bce478fa7d24bd 对比，仅 CURRENT-READINESS.md 和 scripts/tests/extended.mjs 不同。后者增加 Git/S3 驱动关联。双端默认清单各自前后相同，Local 产品及 Rust 用例相同。
- release CLI 的 SHA-256 为 M `d65ad497c138d9089af32bbb526f6d94416e263e69ee83482aa821a7eed37f94`、L `fadaa6c157ce4d88a9fc5e4132cbfb532ffdae305ef82ae05fe2ba515ae78bb3`。
- 逐格实测使用 [encrypted.rs](../../../crates/macaron-cli/tests/projects/encrypted.rs) 与 [restore.rs](../../../crates/macaron-cli/tests/projects/restore.rs) 的隔离测试副本，在 crates 下用 rustc --edition=2021 --test 链接本端 release 依赖。扩展夹具和原始日志未随文档提交。以下为实测摘要，仓库默认套件不能单独复现跨端矩阵。重建时每格单独发布，销毁来源临时环境，每次读回另建目标。命令形如 `CELL=<绝对目录> MODE=sealed ROLE=publish ./lane --exact offline::restore::encrypted::lane --nocapture`，目标改为 ROLE=read，明文用 MODE=plain。

### 逐格核对

| 来源 → 目标 | 保护 | 双版发布 | 指定旧版 | 默认新版 | 遮盖先发 | 原文先发 | 迟到 | 正文风险 | 错误凭证与损坏 | 同库再发布 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| M → M | 明文 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 未执行 | 通过 |
| M → M | 加密 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过（21 项） | 通过 |
| M → L | 明文 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 未执行 | 通过 |
| M → L | 加密 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过（21 项） | 通过 |
| L → M | 明文 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 未执行 | 通过 |
| L → M | 加密 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过（21 项） | 通过 |
| L → L | 明文 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 未执行 | 通过 |
| L → L | 加密 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过（21 项） | 通过 |

- 两次发布的快照 ID 不同。按指定旧版与默认新版分别核对预览 ID、来源线程、verified、v2 交接和唯一所有者，重试复用目标。重开核对项目，续聊请求只有一次首轮，新版另有一次第二轮。再重开用 thread/read 读回项目及唯一新增轮，仓库文件不变。L 同端两格初次误把导入历史计入原生 turns，预期 2 实得 1。按 restore_chain 同类断言分开检查请求历史与新增轮，用原样本和新目标重跑通过。
- SCENARIO=mask、original 分别先发遮盖或原文，交替重试两轮不新增发布。指定遮盖版拒写，默认选完整原文，恢复、重试及重开续聊通过。late 验证变更后旧授权失效，最新仅遮盖时不回退。risk 验证正文风险拒写。拒绝均核对预览与实际选择、无确认、目标线程及意图为空、仓库未变。
- 加密格另设 DAMAGE=1。错误密码和错误恢复密钥均拒绝。每格对 21 个非空非 JSON 项逐个翻转末字节，正确恢复密钥也不能加入，逐次复原。核对旧配置、损坏后文件集合、目标线程及恢复意图不变。
- rejoin 另用各格原文先发样本。第二客户端续聊后不能继承阅读许可，单独 grant 后确认并发布，旧文件字节保持。第三个隔离客户端按新快照恢复，续聊请求中来源、第二客户端及本次新增标记各一次。第三客户端位于目标机器。

### 样本与取证索引

本轮外部根目录为 M 克隆内 `local/macaron-lane/b.6zKraM/` 和 L 专用容器工作账户下 `macaron-b.Lm5C6z/`。两端均使用本节所列源码快照与对应平台 CLI。M 的 `evidence-11.ndjson` 按 M.ndjson、L.ndjson 顺序拼接，共 32 + 33 条，SHA-256 为 `42f8770a2cf2458d0b548f64e6986add37f302dc77f6b6ed63472894e385d051`。清单只索引最终通过的执行，首次失败另见上下文。以平台和样本名 N 查找，跨端同名样本的 `N/meta` 摘要一致。清单记录来源及版本 ID 的 UTF-8 SHA-256、元数据和 `N.角色.log` 文件摘要、单测通过数与可用的脱敏断言。下表取摘要前 12 位。清单和夹具留在本线，仓库内不含原始日志或会话。

| N | 来源 / 旧版 / 新版 | publish | read | 拒写 read（mask / original / late / risk） | damage | 第三端 join |
| --- | --- | --- | --- | --- | --- | --- |
| MM-plain | e2dc4410fa74 / 6423ce6753d2 / a6b325a968df | 241d9b81e15d | da387aced917 | 6f53cc59ff2a / 66f56d9b7f6b / 81e9721acb11 / b9417a3074b9 | — | 8ccec6348c9b |
| MM-sealed | 951d9033ce00 / 909ca87de3af / 6fcee250d539 | 898c4aade66a | 1a8a9a75897d | b0a813327711 / 3b139117ceb5 / 0d85032f9bf6 / 2377606a987f | fbd9b1b9b245 | f1d979d85a52 |
| ML-plain | 2ae34da4eb3c / fe79a9ef1609 / 82e91acde4da | 16d04f4e86a1 | aeaa98bae116 | 677ddc4bcd17 / 7b29353f2458 / 3db40098f986 / bcceaf92b0d6 | — | 803725b665d4 |
| ML-sealed | e1bfa00e1a21 / 933a5a408e3d / 847c6691f0a7 | 5fa785e2974c | c30fea02c94d | 73a926af75f3 / 02844765f942 / 5689ee53f2b0 / 13a1e7099f2a | fdeda387ef5a | 3400e4f632b6 |
| LM-plain | 260cc42dd361 / 771d2c22d928 / 70b011a6d344 | cdac9bbdcbee | 39e755efd68b | e827f0cc7e73 / 4368f953b298 / a35b704a7feb / b7bff00027de | — | 25df34761225 |
| LM-sealed | 25055e5fee70 / 3ae4fe77fabe / 48c3894033ff | a56f049f6e41 | ba2c669b067e | 5445e1bc150e / 24ee96e8f636 / 11ac9100b245 / de479c8afe2e | 4e7f8d1c754e | 1e632b5aaf37 |
| LL-plain | 1a20377ce11b / 15f83691dc9a / 75887baed679 | ba092f8bec20 | afa3545219fb | 08a44a72a9e9 / 8a517f75f931 / 9a99073ddb92 / 7abba0cd7fc8 | — | 0f3fa660412b |
| LL-sealed | 540daf3256db / 2fba43594aa2 / aff155368ffc | 156919a83264 | 4d4b58eb8f81 | 484695c9effc / 58baad2e566e / 105c9eefab95 / fc699491f5c9 | 3ff054f6fe5d | dfed9943f5f7 |

每行目标别名为 `N/read/0`（指定旧版）和 `N/read/1`（默认新版），对应夹具临时目录序号。两次 reuse=ok 分别核对各自的重试 ID。临时环境已销毁，未保存目标 UUID。四个拒写样本分别在 N 后加连字符和列内后缀，另有独立来源与版本。损坏使用原格 N。第三端读回使用 `N-original/join/third`，对应同一次 join 的第二端目录 0 和第三端目录 third，逐格核对 denial、grant、source_preserved 和 third_resume。

两端夹具留档为 `prior-grid.rs`（lane）、`prior-pack.rs`（pack）、`aux/cli/tests/projects/encrypted.rs`（rejoin），按此顺序文件摘要前缀为 M c24267c10688、5f42bd9f989f、26b1ab3ec3d0，L 08c4a90ba4ba、de2499dcdd58、89078e75e891。留档含后续补充场景，不能视作首次编译输入。L 早期 lane 摘要前缀 1184e43c8447，修正读回断言后为 78da6b098e57。

以下命令省略隔离环境初始化及日志重定向。N 取实际样本名，MODE 对应 plain 或 sealed，ROLE 依次为来源 publish 和目标 read。四个附加样本发布时设置同名 SCENARIO 后缀。损坏另设 DAMAGE=1 和 ROLE=damage。join 的 N 取带 original 后缀的名称。

~~~sh
CELL="$PWD/$N" MODE="$MODE" ROLE="$ROLE" ./lane --exact offline::restore::encrypted::lane --nocapture
CELL="$PWD/$N" MODE="$MODE" ROLE=join ./rejoin --exact offline::restore::encrypted::lane --nocapture
NATIVE_LINUX=1 CELL="$PWD/Native" MODE=sealed ROLE=publish ./lane --exact offline::restore::encrypted::lane --nocapture
CELL="$PWD/$N" ROLE="$ROLE" ./pack --ignored --exact offline::restore::encrypted::package_lane
~~~

| N | 来源 / 版本或包 ID（按 meta 顺序） | publish | read |
| --- | --- | --- | --- |
| Native | 83509658341b / c9323329573f / 5a8d213c844c | f952bbc7cdbf | — |
| MLpack | 010e554ccaf8 / b4d7f3fe1851 / 64ccdf7c44ed / 06a5cec4df55 | 24dd5798ec69 | 470b51d800b0 |
| LMpack | b672b813d405 / 281a6bedcded / 388d2d8d72a7 / fa7b2b8d54da | 2850f293f22a | 68bb97a3babc |

L 的 Native.publish.log 对应单测退出 0。夹具以 `backup --project <合成项目> --offline-read grant` 取得确认请求（1），带 --confirm 执行（0）。随后直接调用 `vault::manage`，每次列表均另起 `macaron snapshot list --non-interactive --json` 进程。拒绝时只断言非零，未留具体退出码。

| 操作 | 管理结果 | 新进程退出与两个 ID |
| --- | --- | --- |
| 初始未记住 | — | 非零，均无 |
| remember 错误密码 | Err | 非零，均无 |
| remember 恢复密钥 | Ok | 0，均有 |
| change 改密 | Ok | 0，均有 |
| once 旧密码、新密码、恢复密钥 | Err、Ok、Ok | 此步只验管理接口 |
| forget | Ok | 非零，均无 |

pack 的 N 分别为 MLpack 和 LMpack，目标别名为 `N/read/destination`。M 端 `imports/MLpack.tar.gz`、`imports/LMpack.tar.gz` 摘要前缀分别为 e7c49f724b18、2c7bd4e06e3f。两向 publish 和最终 read 各退出 0，L 端首次拒绝见 first-MLpack.log。两向均核对错误密码返回 1、无线程和意图，损坏与遮盖包不发确认，风险包确认返回 1，干净包确认返回 0 且 prepared 为真，重开 ID 一致。

### 凭证与独立包

Linux 在隔离 D-Bus 与 GNOME Keyring 使用真实系统适配器。空库缺少绑定与离线许可，四次列表均失败，不计通过。换用已授权双版本样本，初始无人值守读取及错误密码记住均拒绝。恢复密钥 remember 后新 CLI 进程读回两个快照 ID，改密后仍可读。旧密码拒绝，新密码与恢复密钥分别可用，forget 后新进程非零且无两个 ID。专用服务已停止。仅验证进程重启，未重启系统或服务。

Mac Chrome Headless Shell 161.0.8219.4 的 encrypted_page 核对取消、配置保存、临时页面关闭和记住后删除，使用内存凭证库。双端 CI 的 no_channel_and_expiry、scoped_and_verified、abrupt_exit、blocked_store_never_falls_back 通过。encrypted_restart 核对锁定下非交互备份非零、仓库不变。未验证真实桌面手工接管、并行实例全路径或独立监测无人值守弹窗。

M → L 和 L → M 各用 representation_sealed 拆出的 package_lane 断源复制三类包。仓库密码及仓库恢复密钥均不能解包，包恢复密钥核对 ID，包密码读回正文和遮盖差别。错误密码、损坏、遮盖版及正文风险均未写入目标。干净包恢复后重开核对项目，续聊历史标记一次且无风险标记。M → L 首次父目录 0755 被拒，改为 0700 后同包通过。

### 检查与失败保留

双端根目录 pnpm check:repo、pnpm test:extended --list 通过。快照 pnpm run ci 退出 0，按 Rust 结果行统计含子进程，M 258 通过、81 忽略，L 256 通过、82 忽略，均 0 失败、5 个零测试目标。TypeScript 每端 31 通过、0 失败、1 跳过（AUT-01 Chromium）。L 初遇 noexec、进程资源不足和缺纽约时区，改用独立可执行目录、回收本轮孤立进程、bwrap 只读映射时区数据后通过。

| 默认 pnpm test:extended | 通过 | 失败 | 受阻 | 不适用 |
| --- | ---: | ---: | ---: | ---: |
| L 快照首跑 | 14 | 46 | 0 | 1 |
| L 快照复跑 | 60 | 0 | 0 | 1 |
| M 快照 | 58 | 1 | 1 | 1 |
| M f44083b3 | 59 | 1 | 0 | 1 |

各轮含派生 driver，不单独累加。L 首跑期间进程占用曾达 463/512，未逐例归因。M 快照缺浏览器路径，指定 MACARON_HEADLESS_SHELL 后 encrypted_page 通过。f44083b3 双端另指定 encrypted_restart 和 sealed_default_batch 通过。M、L 分别不适用 Linux bwrap 与 Mac Chromium。

两轮 M 的 offline::restore::restore_chain 均在 restore.rs:3512 原生配置字节不变断言失败，后续断言未执行。C 端在第 3240 行写入返回后已新增 projects 下的 trust_level，早于显式 resume。L 用同一 projects 二进制执行 `--ignored --exact offline::restore::restore_chain`，普通目录通过，换到可识别 Git 工作区复现同一失败。直接调用 Codex 0.180.0 的 [thread/start](https://github.com/openai/codex/blob/rust-v0.180.0/codex-rs/app-server/src/request_processors/thread_processor.rs#L1664-L1734)，显式 cwd、未设信任且可写时两端均新增 Git 根信任，只读对照未新增。恢复可能激活项目配置。保留失败与风险，本轮没有修改产品或放宽断言。
