# SEC-03 原文与遮盖表示开发验证

[需求](../../10-requirements/REQUIREMENTS.md#req-sec-03) · [验收矩阵](../ACCEPTANCE-MATRIX.md#sec-03) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

[首次同步开发验证](SYN-01-VERIFICATION.md#first-local) 补充 SEC-03-01 明文及加密目标原文确认，仅 macOS Local。 见[同版原文与独立接收对照](SYN-01-VERIFICATION.md#same-version)。

[Mac 开发断言](#2-2026-12-27-mac-开发验证)、[同版及断源补证](#3-2026-12-27-同版及断源补证)及 [Mac → Linux 单向专项](#4-2026-12-27-mac-到-linux-加密包)通过，正式验收受阻。覆盖 Local Backup、单会话导出和用于交叉核验的读取、恢复。SEC-03-01、Sync、Skill、真实凭证库和跨实机不在本轮。沿用 [SEL-02 第 4～5 轮](SEL-02-VERIFICATION.md#4-2026-12-27-跨入口去重)的旧包及恢复边界、[CFG-03](CFG-03-VERIFICATION.md)的加密 Local 前提。

| 场景 | 环境 | 验收 | 判定依据 | 剩余缺口 |
|---|---|---|---|---|
| SEC-01-01、SEC-01-02 | Mac Core、CLI | 受阻 | 字节、提示、取消与范围失效 | 三端及 Skill 输出 |
| SEC-02-01～04 | Mac Local | 受阻 | 两种存储读回、压缩分支偏移和真实继承遮盖包拒写 | 跨端继承历史、Sync |
| SEC-03-02～04 | Mac CLI | 受阻 | 两种顺序及独立目标确认 | Sync、Skill 和三端正式验收 |
| SEC-03-05 | Mac CLI | 受阻 | 两种顺序均恢复标题命中而正文安全的同版原文。正文命中仍阻断模型 | 三端正式验收和 Sync |
| CFG-03-02 | Mac 隔离目标及 Docker Linux | 受阻 | 包密码和恢复密钥分别离线打开、断源续聊及损坏拒写 | 物理跨机、三端正式验收及独立安全评审 |

## 2. 2026-12-27 Mac 开发验证

### 版本与验证条件

- TEST-02、TEST-07、TEST-09。基线 6dffcd75707b8abfbc1a3e4cd20c71b40631d4ea。相对基线的 git diff --binary -- crates scripts/tests/credential.mjs 摘要 SHA-256 为 ed1d5437609f1fd80ccfebfcc42a0508874c8bfcaa4e0085696770f7fc8f6d2d，debug macaron SHA-256 为 9e76f57406ad896e268fe9d9fbbf6b49e59aa6d4b7b71274a7658eec4fff4695。生产新增 393 行，测试新增 424 行。
- macOS 26.5.1 arm64，Rust 1.99.1、Node 24.19.0、pnpm 12.15.0。官方 Codex 0.180.0 stdio App Server，回环合成应答。每组重建临时 HOME、CODEX_HOME、绑定项目与仓库。明文走实际 CLI，加密走同一 CLI dispatch 的测试子进程，替换桌面输入和系统凭证库。Chromium 用独立用户目录和模拟钥匙串。未访问个人会话。
- 三端业务预期一致。仅在 Mac 实测浏览器。Linux、Windows 和正式跨端组合待验。未把同一 Mac 的两套宿主算作异机。

### 执行与复跑

根目录执行以下命令。项目测试自动清理隔离根。仅保留计数及脱敏断言。

~~~sh
export LA03_CODEX=/Volumes/storage/utm-data/setup/macaron-ci/bin/codex
export PATH="$(dirname "$LA03_CODEX"):$PATH"
export MACARON_HEADLESS_SHELL="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
export CODEX_HOME="$(mktemp -d)"
pnpm check:repo
pnpm run ci
export LA12_CLI="$PWD/crates/target/debug/macaron"
cd crates
cargo test --locked -p macaron-cli --test projects -- representation_ single_pack encrypted_restart encrypted_project_plan offline::restore::project_plan --include-ignored --test-threads=1
cargo test --locked -p macaron-cli --test credential_handoff encrypted_page -- --ignored
~~~

四条检查均退出 0。CI Rust 汇总 259 通过（含 publication::reopen 子进程 1），32 忽略，0 失败。App Server lib、CLI main 和三包 doc-tests 各 0 测试。TS 启动器 6、App 9、Web 17 通过，0 失败。专项 projects 8 通过、19 过滤，encrypted_page 1 通过、9 过滤。加密 driver 仅按操作作为子进程核对状态与 JSON。专项与 CI 不累加。

开发初测各有 1 项失败。字节测试的临时根不是规范路径，Local 返回 Denied，规范化后单跑 1 通过。独立包注入后立即列表为 0，原断言要求 1，改为按 ID 重连、续聊、重启后查列表，单跑 1 通过。早期 CI 外层 zsh 赋值只读变量报错，专项过滤参数位置错误曾未启动测试，以上最终命令重新取证。

### 逐项实测

| 场景 | 操作与预期 | 实测与定位 |
|---|---|---|
| SEC-01-01、SEC-02-01、SEC-02-02 | 问答、命令和工具结果共 4 条，解码后只替换命中区间 | [representation_wire_offsets](../../../crates/macaron-core/src/vault_tests.rs) 两种 Local 分别读取原文和遮盖，命中 0 和 5。ASCII、中文、转义各替换 3、6、6 字节，段长、序号 0～3、逐字节对照及消息来源摘要相符，降级 0。原文可进入候选检查，遮盖不可进入 |
| SEC-01-02 | 未知依赖隔离，修改内容后确认失效 | [Core 复核](../../../crates/macaron-core/tests/backup.rs) 命中密码类 6、令牌类 1，未知项 1 跳过，独立项 1 保留。[有效历史](../../../crates/macaron-core/tests/backup/effective.rs) 校验继承前缀、损坏与原始片段。CLI 增加一轮后旧确认退出 1，仓库文件不变 |
| SEC-02-03、SEC-02-04 | 遮盖版可查但不得注入 | [single_pack_mask](../../../crates/macaron-cli/tests/projects/single.rs) 本机追加前后拒写，空白目标保持空，配置及回执对照未变。加密包仅查询，风险串缺失，遮盖数 1，恢复无确认 |
| SEC-03-02、SEC-03-04 | 无授权、取消、变更输出路径均不发布 | [representation_orders 与 representation_sealed](../../../crates/macaron-cli/tests/projects/encrypted.rs) 取消及重放后文件逐字节一致。解锁只得到预览，原值未出现在确认中。更换目标后两条路径均无文件，原路径重新按已确认内容导出，仓库不变 |
| SEC-03-03 | 两种顺序各交替两轮，不往返移动引用 | 明文每组 2 个不同 snapshotId，之后共 8 次复用均返回请求的原 ID，published=false，逐次比对整个仓库一致。加密库补齐原文后再请求 mask，取回先前同版 ID，文件不变 |
| SEC-03-05 | 默认、指定遮盖和追加后仅有遮盖分别判断 | 两组默认均选原文且 decision=risk，指定遮盖均为 queryOnly，新版只有遮盖时选新版且 queryOnly。目标列表与恢复意图均为空。没有用阅读许可推断模型权限 |
| CFG-03-02 | 包独立于源库，损坏和错误凭证拒绝 | 三个加密包逐个核对落盘摘要和密文无合成标记。仓库恢复密钥均不能解包，包恢复密钥可验证，包密码可读。末字节翻转后 verify 和 restore 拒绝。独立 [Chromium](../../../crates/macaron-cli/tests/credential_handoff.rs) 复核创建提示、另存确认、输入与取消，原仓库创建和记住流程通过 |

### 写入与恢复读回

移走源仓库和源宿主，独立目标按包读取干净原文、遮盖和风险原文。损坏包、遮盖包及确认后的风险原文均未产生目标线程。干净包显式恢复后以返回 ID 经 thread/resume 续聊，回环请求中原前缀 1 次、风险串 0 次。重启列表包含该活动 ID。旧明文包的图片、版本顺序和跨入口回执由 single_pack_versions 复验。未重建原生旧轮。

同版识别限同一 Local 目录末尾相邻的完整项目快照，首次补齐另一表示仍产生一代。项目级部分覆盖、遮盖媒体包、加密包跨实机媒体、其他发布后端及同步回源均未作通过结论。独立包不接受无法确认完整依赖的原文，风险解除与模型授权不在本次交付范围。

## 3. 2026-12-27 同版及断源补证

### 版本与验证条件

第 2 节对应提交 8ecf488929e3a37ca16204cf9a37a1fd08e7d4d1。首次静态自审覆盖 6dffcd75707b8abfbc1a3e4cd20c71b40631d4ea 至该提交，未发现确定性实现问题，因同版实际恢复、继承分支、压缩偏移及异机条件缺证未通过。结束自审后补充测试。按开发范围，CFG-03-02 用同机独立客户端验证，物理跨机留最终验收。未修改生产代码、权限或宿主。

相对第 2 节原基线的同范围 git diff --binary SHA-256 为 136925c3bcec5dc0443d1366b10a4b17819e774697c1da0ff976df30554c9104，debug macaron 摘要与第 2 节一致。合计生产新增 393 行、测试新增 717 行。沿用第 2 节环境、隔离要求、三端预期和执行命令，按 TEST-02、TEST-07、TEST-09 复验。pnpm check:repo 和 pnpm run ci 退出 0。Rust 260 通过（含 publication::reopen 子进程 1），34 忽略，0 失败，零测试目标仍为第 2 节所列 5 个。TS 分别 6、9、17 通过。projects 10 通过、19 过滤，encrypted_page 1 通过、9 过滤，专项均退出 0。补测初跑标题、继承及加密包、压缩分支分别 1、2、1 通过，不重复累计。

### 冻结版失败与修正范围

按 A 线经 MASTER 回报的 SEC-03-05 专项结果，冻结版 4a3c87110976e3384fca648884cd69d4704d6907 在 macOS、Linux 合计 14/16。两端各失败 1 项，均为先发原文、后发遮盖时默认项目恢复选中末次遮盖，返回 queryOnly。反向顺序、显式指定和新版不回退通过。14/16 是该专项断言数，不是 M1 组合数。B 未复跑冻结版。

修正版本 8ecf488929e3a37ca16204cf9a37a1fd08e7d4d1 基于 #71，修改 [Local 项目选版](../../../crates/macaron-core/src/backup/restore/project.rs) 以核验相邻同版的完整原文，保留指定版本及模型资格检查。下列证据仅为 B 的 Mac 开发验证。M1 仍受阻，待 A 独立复验。多项目目录及批次发布需在后续整合版本分别核对选版、复用和引用，不计入此次结果。

### 逐项实测与写入读回

- SEC-03-05。[标题对照](../../../crates/macaron-cli/tests/projects/single.rs) 使用 thread/name/set 只在标题放合成风险值。按 original → mask 和 mask → original 各建一组来源与空白目标。独立解析两份清单，业务摘要相等，原文证明只在 original，mask 实际遮盖 1 处、15 字节。指定 mask 均为 queryOnly，无确认、无目标、无恢复意图。默认两次均选对应 original 的 snapshotId，decision 为 prepare。显式确认后两组均 prepared 且 association 为 verified。核对操作回执、创建和交接文件、唯一原生关联与 owner。重启按 ID 续聊，回环模型请求各含安全正文 1 次、原始标题及星号串 0 次。再开宿主各读出 1 个有新增轮次的目标和 1 个关联。来源追加后仅发 mask，两组均选新版、无确认，目标轮次、关联、回执和基线保持不变。[正文风险对照](../../../crates/macaron-cli/tests/projects/encrypted.rs)两序仍为 risk，禁止写模型。补足 [RST-04 第 7 轮](RST-04-VERIFICATION.md#7-2026-12-26-m1-正式验收) 的 Mac 开发正例，不追改该轮正式结论。
- SEC-02-01、SEC-02-02。[压缩分支](../../../crates/macaron-core/tests/backup/effective.rs) 按原始合成 JSONL 生成 gzip，解压后送入模拟 RPC，非宿主内部压缩格式。发布 5 条前缀、再加分支 1 条，重开两版。前 5 段索引完全相同。按压缩前原文构造预期，逐条比较完整原始 JSON，重复命中、中文及转义分别按 3、6、6 字节替换，未命中区不变。核对 ordinal、first、消息来源及对象摘要、用户和分支消息索引，降级 0。第 2 节未知依赖隔离和两种存储检查在 CI 中重跑。
- SEC-02-03、SEC-02-04。[继承包](../../../crates/macaron-cli/tests/projects/single.rs) 通过官方 thread/fork 建立继承，父子分别续写。移走源库后读取默认遮盖包，4 条记录含前缀和分支，两个命中各 8 星，无原值和父线程后续。空白目标及新增 1 条本机历史后各拒绝一次，无确认。拒绝前后分别比较活动和归档线程集合、项目轮次和关联、Macaron 状态及恢复意图，全部不变，基线仍缺失。原有同机续写重试也通过。
- CFG-03-02。[独立包](../../../crates/macaron-cli/tests/projects/encrypted.rs) 移走来源 HOME、仓库及宿主，在独立传输目录复制 3 包，逐包核对摘要一致并删除原文件。目标另建 HOME、项目、配置、仓库和宿主，凭证库每次重新创建。包密码和包恢复密钥不能解源仓库，仓库两种凭证均不能解包。包恢复密钥通过 verify，包密码可读取三份内容。错误密码、损坏密文、遮盖包及正文风险原文均无新增目标。干净原文确认后按 ID 读取目标和项目归属，重连续聊正文仅 1 次，重启后列出该 ID。真实物理传输、跨端与系统凭证库不计通过。

## 4. 2026-12-27 Mac 到 Linux 加密包

### 版本与验证条件

[CFG-03-02](../ACCEPTANCE-MATRIX.md#cfg-03-02)，TEST-02。第 3 节补证版 1835450a3ed61970f18f15ec0990ee1ce1932d37 相对 8ecf488 的只读自审通过。首次独审未发现实现问题，要求补充跨系统隔离读回。结束审查后仅执行 Mac → Docker Linux 一组专项。本轮只更新文证，生产代码仍为 8ecf488，源码和测试摘要同第 3 节。

| 项目 | Mac 来源 | Linux 目标 |
|---|---|---|
| 环境 | macOS 26.5.1 arm64，指定 Codex 0.180.0 | Docker Ubuntu 24.04.5 aarch64，非特权 ubuntu 用户，Codex 0.180.0，不设 MACARON_HEADLESS_SHELL |
| 独立构建 | Rust 1.99.1，debug macaron 摘要同第 2 节 | Rust 1.99.1，debug macaron SHA-256 为 21d99595962578364ce0e118539de1d7c5fc1dd0b40058d36d0df392210a6cd4 |
| projects 测试可执行文件 SHA-256 | 0db925e2af2266b7ebdd7f710a34f0a7f3192dc22e45f66cea0a629a24d90e6e | ab6ec7f48a70805be0117c24877891d256c3b40444302d9a48eaa9fdeed77955 |
| 传输前后文件 | 私有权限 0600，6822 字节 | 私有权限 0600，6822 字节 |

两端包 SHA-256 均为 f00cac80632d3609d4262277eda688efaf8aa54a2fbd322d3fbdc33c7f942cee。来源用正式加密 Local、单个合成线程和一次问答，选择已确认的干净原文。目标无来源挂载，未传仓库、HOME、宿主、授权记录或凭证库。Linux 从源码独立构建，使用相同的合成凭证输入别名，每个命令均新建空内存凭证库。只传加密包、非秘密映射参数和验证指令。运行时所有 HOME、CODEX_HOME、项目、存储均为本轮新建，官方宿主仅经 stdio RPC 访问。

### 执行与复跑

1. Mac 工作区确认无差异，从根目录以 git archive HEAD 输出源码到 Linux 独立临时目录，归档 SHA-256 为 e82486a36109b94cf7039b3a85489fcb750dcc9eff5077fcc9cb2a0c5bb2484d。两端分别进入 crates 运行 `cargo test --locked -p macaron-cli --test projects --no-run`，Mac 加 --offline。Linux 初次离线缺 quick-xml，切换到隔离 CARGO_HOME 和独立 target，按锁文件取依赖后成功。编译不计用例。
2. Mac 按第 2 节环境设置独占 TMPDIR，运行 `cargo test --locked --offline -p macaron-cli --test projects representation_sealed -- --ignored`。在 [来源用例](../../../crates/macaron-cli/tests/projects/encrypted.rs) 清理前将 transfer/first 另存为私有包，用 cmp 比对。初次取件用了 zsh 特殊变量 path，cp 未执行，该次不计。换新临时目录复跑 1 通过、28 过滤。确认来源根已移除，再经 docker exec -i 传入密文，复核两端摘要及目标不存在来源路径。
3. Linux 临时 Node 24.19.0 ES 模块按下表驱动实际入口。调用 projects 的 `--ignored --exact offline::restore::encrypted::driver --nocapture`，按 Machine::vault 传 VAULT_ARGS、FIXTURE_KIND、EXPECTED_STATUS，逐个核对 JSON 与退出码。包密码用 package，包恢复密钥用 rescue，仓库两项用 password、recovery，错误项用 wrong。解包、读取及反向恢复均在命令前加 `strace -qq -f -e trace=connect -e inject=connect:error=ENETUNREACH -o /dev/null`，阻断这些进程的 connect，不落跟踪日志。另用实际 Linux CLI 初始化目标 Local 并绑定全新项目。仅续聊使用本机回环合成模型。未改容器网络或其他任务环境。
4. 目标专项 1 组通过，13 次 driver 分派和 4 次实际配置、绑定 CLI 调用均符合预期。独立验证模块只输出计数、摘要与判定，退出 0。验证使用临时编排，复跑需按本节操作重建目标，重新导出的密文随机，比较同一次传输的两端摘要。

### 逐项实测与写入读回

| 方向 | 操作及独立预期 | 读回 |
|---|---|---|
| 正向 | 尚无本机配置时，两种包凭证分别执行 verify --source 和 thread read --source，均追加 --unlock | 各自验证 1 个线程、2 条记录、0 个资源。检查 original、encrypted、queryOnly 和密文摘要。逐条比对合成问答与来源预置值，完整读取 JSON 摘要相同 |
| 反向 | 错误密码、仓库密码、仓库恢复密钥、末字节翻转后用包恢复密钥验证 | 4 次均退出 1，无目标配置生成 |
| 反向 | 目标建好后分别用错误密码、仓库恢复密钥和损坏包尝试映射恢复 | 3 次拒绝，均无确认。每次 RPC 重查活动与归档列表均为 0/0，目标 .macaron 及 Local 全部文件相对路径和内容摘要不变 |
| 正向 | 对完好包用包密码预览，明确确认映射恢复，重启 App Server 按 ID 读取、续聊，再重启 | prepared 为真，association 为 verified。目标项目匹配，原生关联 1 条。模型仅收 1 次请求，原问题、原回答、新问题各出现 1 次。完成后活动及归档为 1/0，ID 一致，新回合 1 条且包含新增问答，关联仍为 1 条 |

Mac 根目录 pnpm check:repo 和 pnpm run ci 均退出 0。Rust 260 通过（含 publication::reopen 子进程 1），34 忽略，0 失败，第 2 节列出的 5 个目标各 0 测试。TS 分别 6、9、17 通过。Linux 仅本专项，不运行其他平台组合或 Chromium。

结论仅覆盖该单向、纯文本、隔离凭证库的开发专项。容器与来源共用物理 Mac，不计物理异机、M1 正式通过或全量平台组合。未验证真实系统凭证库、跨端媒体、Windows、同步回源或独立安全评审。
