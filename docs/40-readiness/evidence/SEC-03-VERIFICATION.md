# SEC-03 原文与遮盖表示开发验证

[需求](../../10-requirements/REQUIREMENTS.md#req-sec-03) · [验收分册](../READINESS-SECURITY.md#sec-03) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

[首次同步开发验证](SYN-01-VERIFICATION.md#first-local) 补充 SEC-03-01 明文及加密目标原文确认，仅 macOS Local。 见[同版原文与独立接收对照](SYN-01-VERIFICATION.md#same-version)。

[Mac 开发断言](#2-2026-12-27-mac-开发验证)、[同版及断源补证](#3-2026-12-27-同版及断源补证)通过，正式验收受阻。覆盖 Local Backup、单会话导出和用于交叉核验的读取、恢复。SEC-03-01、Sync、Skill、真实凭证库和跨实机不在本轮。沿用 [SEL-02 第 4～5 轮](SEL-02-VERIFICATION.md#4-2026-12-27-跨入口去重)的旧包及恢复边界。

| 场景 | 环境 | 验收 | 判定依据 | 剩余缺口 |
|---|---|---|---|---|
| <a id="sample-sec-01-01"></a><a id="sample-sec-01-02"></a>SEC-01-01、SEC-01-02 | Mac Core、CLI | 受阻 | 字节、提示、取消与范围失效 | 三端及 Skill 输出 |
| <a id="sample-sec-02-01"></a><a id="sample-sec-02-02"></a><a id="sample-sec-02-03"></a><a id="sample-sec-02-04"></a>SEC-02-01～04 | Mac Local | 受阻 | 两种存储读回、压缩分支偏移和真实继承遮盖包拒写 | 跨端继承历史、Sync |
| <a id="sample-sec-03-02"></a><a id="sample-sec-03-03"></a><a id="sample-sec-03-04"></a>SEC-03-02～04 | Mac CLI | 受阻 | 两种顺序及独立目标确认 | Sync、Skill 和三端正式验收 |
| <a id="sample-sec-03-05"></a>SEC-03-05 | Mac CLI | 受阻 | 两种顺序均恢复标题命中而正文安全的同版原文。正文命中仍阻断模型 | 三端正式验收和 Sync |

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
| SEC-01-01、SEC-02-01、SEC-02-02 | 问答、命令和工具结果共 4 条，解码后只替换命中区间 | [representation_wire_offsets](../../../crates/macaron-core/src/wire_tests.rs) 两种 Local 分别读取原文和遮盖，命中 0 和 5。ASCII、中文、转义各替换 3、6、6 字节，段长、序号 0～3、逐字节对照及消息来源摘要相符，降级 0。原文可进入候选检查，遮盖不可进入 |
| SEC-01-02 | 未知依赖隔离，修改内容后确认失效 | [Core 复核](../../../crates/macaron-core/tests/backup.rs) 命中密码类 6、令牌类 1，未知项 1 跳过，独立项 1 保留。[有效历史](../../../crates/macaron-core/tests/backup/effective.rs) 校验继承前缀、损坏与原始片段。CLI 增加一轮后旧确认退出 1，仓库文件不变 |
| SEC-02-03、SEC-02-04 | 遮盖版可查但不得注入 | [single_pack_mask](../../../crates/macaron-cli/tests/backup/package.rs) 本机追加前后拒写，空白目标保持空，配置及回执对照未变。加密包仅查询，风险串缺失，遮盖数 1，恢复无确认 |
| SEC-03-02、SEC-03-04 | 无授权、取消、变更输出路径均不发布 | [representation_orders 与 representation_sealed](../../../crates/macaron-cli/tests/projects/representations.rs) 取消及重放后文件逐字节一致。解锁只得到预览，原值未出现在确认中。更换目标后两条路径均无文件，原路径重新按已确认内容导出，仓库不变 |
| SEC-03-03 | 两种顺序各交替两轮，不往返移动引用 | 明文每组 2 个不同 snapshotId，之后共 8 次复用均返回请求的原 ID，published=false，逐次比对整个仓库一致。加密库补齐原文后再请求 mask，取回先前同版 ID，文件不变 |
| SEC-03-05 | 默认、指定遮盖和追加后仅有遮盖分别判断 | 两组默认均选原文且 decision=risk，指定遮盖均为 queryOnly，新版只有遮盖时选新版且 queryOnly。目标列表与恢复意图均为空。没有用阅读许可推断模型权限 |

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

- SEC-03-05。[标题对照](../../../crates/macaron-cli/tests/backup/package.rs) 使用 thread/name/set 只在标题放合成风险值。按 original → mask 和 mask → original 各建一组来源与空白目标。独立解析两份清单，业务摘要相等，原文证明只在 original，mask 实际遮盖 1 处、15 字节。指定 mask 均为 queryOnly，无确认、无目标、无恢复意图。默认两次均选对应 original 的 snapshotId，decision 为 prepare。显式确认后两组均 prepared 且 association 为 verified。核对操作回执、创建和交接文件、唯一原生关联与 owner。重启按 ID 续聊，回环模型请求各含安全正文 1 次、原始标题及星号串 0 次。再开宿主各读出 1 个有新增轮次的目标和 1 个关联。来源追加后仅发 mask，两组均选新版、无确认，目标轮次、关联、回执和基线保持不变。[正文风险对照](../../../crates/macaron-cli/tests/projects/representations.rs)两序仍为 risk，禁止写模型。补足 [RST-04 第 7 轮](RST-04-VERIFICATION.md#7-2026-12-26-m1-正式验收) 的 Mac 开发正例，不追改该轮正式结论。
- SEC-02-01、SEC-02-02。[压缩分支](../../../crates/macaron-core/tests/backup/effective.rs) 按原始合成 JSONL 生成 gzip，解压后送入模拟 RPC，非宿主内部压缩格式。发布 5 条前缀、再加分支 1 条，重开两版。前 5 段索引完全相同。按压缩前原文构造预期，逐条比较完整原始 JSON，重复命中、中文及转义分别按 3、6、6 字节替换，未命中区不变。核对 ordinal、first、消息来源及对象摘要、用户和分支消息索引，降级 0。第 2 节未知依赖隔离和两种存储检查在 CI 中重跑。
- SEC-02-03、SEC-02-04。[继承包](../../../crates/macaron-cli/tests/backup/package.rs) 通过官方 thread/fork 建立继承，父子分别续写。移走源库后读取默认遮盖包，4 条记录含前缀和分支，两个命中各 8 星，无原值和父线程后续。空白目标及新增 1 条本机历史后各拒绝一次，无确认。拒绝前后分别比较活动和归档线程集合、项目轮次和关联、Macaron 状态及恢复意图，全部不变，基线仍缺失。原有同机续写重试也通过。
- CFG-03-02。[独立包](../../../crates/macaron-cli/tests/projects/representations.rs) 移走来源 HOME、仓库及宿主，在独立传输目录复制 3 包，逐包核对摘要一致并删除原文件。目标另建 HOME、项目、配置、仓库和宿主，凭证库每次重新创建。包密码和包恢复密钥不能解源仓库，仓库两种凭证均不能解包。包恢复密钥通过 verify，包密码可读取三份内容。错误密码、损坏密文、遮盖包及正文风险原文均无新增目标。干净原文确认后按 ID 读取目标和项目归属，重连续聊正文仅 1 次，重启后列出该 ID。真实物理传输、跨端与系统凭证库不计通过。

<a id="plain-storage"></a>

## 2026-12-29 明文存储与原文授权

macOS arm64、官方宿主 0.180.0，基线 9be8300，crates 树 0918996b33c417cea34ea60563a310bc2e313365。隔离 CODEX_HOME、临时目录和合成会话。在 crates 运行 `cargo test --locked -p macaron-cli --test projects -- --ignored --test-threads=1 default_batch_replay syn01_risk representation_orders single_pack_mask offline::two_versions`。

- SEC-03-01、SEC-03-02 的 [首次同步风险确认](../../../crates/macaron-cli/tests/projects/representations.rs) 未向响应暴露合成敏感值。取消后重放旧确认被拒，仓库文件不变。重新确认原文后核对原文和共同版本证明。
- RST-05-01 的[批次双序](../../../crates/macaron-cli/tests/project/batch_retry.rs)首跑预期 relationshipUnknown，实际 queryOnly，另五项通过。恢复母版针对缺原文的断言后六项通过。核对线程身份、未准备写入、无确认、宿主线程和回执不变。另覆盖默认批次重试、两种表示顺序、独立包遮盖、离线双版本。

仅计本机开发验证，不覆盖真实远端、其他系统或跨机验收。
