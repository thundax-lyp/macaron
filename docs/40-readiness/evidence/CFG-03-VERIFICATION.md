# Local 双版本恢复与交接实测

[恢复分册](../READINESS-RESTORE.md) · [备份分册](../READINESS-BACKUP.md)

文件名沿用旧引用。以下只核对各版本实测的恢复、拒写与交接结果，不覆盖共享挂载同步。

## 4. 2026-12-26 整合新版回执

关联 [RST-03 来源推进](RST-03-VERIFICATION.md#3-2026-12-26-来源推进复验)。候选 bada208771d9da2c425eb364afb725d351fc7e88 整合 #64 的 ec381ec5370b0df642fb8fcb91847e4c7cbf7f90 后，在隔离环境核对交接回执。

- 独立解析本机 v2 意图、created、ready、handed。created 与返回的目标 ID 一致，ready 包含同一意图及目标，handed 等于 ready 规范字节的 SHA-256。通过新启官方宿主 thread/attachment/list 和 thread/attachmentOwner/list 各读回一条，类型 macaron.restore.v2，键及载荷与本机回执相符，唯一归属为未归档的原目标。

## 2026-12-28 Local 明文恢复

### 候选与边界

M 为 macOS 26.5.1 ARM64，L 为 Ubuntu 24.04.5 x86_64 容器。Node 24.24.0、pnpm 12.15.0、Rust 1.99.1、Codex 0.180.0。隔离 HOME、CODEX_HOME 与 Local 目录，官方 App Server RPC 和回环合成模型。只传合成仓库、映射或独立包，核对传输摘要，不传 HOME。未使用个人钥匙串。

- 双端快照 SHA-256 为 `0c2d236568da35ae5cb72a62c21649eebd90377f5519b16cc5b3925ef6c3b6f3`。与 f44083b3a64c4a78dbfeb9d3c7bce478fa7d24bd 对比，仅 CURRENT-READINESS.md 和 scripts/tests/extended.mjs 不同。后者增加 Git/S3 驱动关联。双端默认清单各自前后相同，Local 产品及 Rust 用例相同。
- release CLI 的 SHA-256 为 M `d65ad497c138d9089af32bbb526f6d94416e263e69ee83482aa821a7eed37f94`、L `fadaa6c157ce4d88a9fc5e4132cbfb532ffdae305ef82ae05fe2ba515ae78bb3`。
- 逐格实测使用 [encrypted.rs](../../../crates/macaron-cli/tests/projects/encrypted.rs) 与 [restore.rs](../../../crates/macaron-cli/tests/projects/restore.rs) 的隔离测试副本，在 crates 下用 rustc --edition=2021 --test 链接本端 release 依赖。扩展夹具和原始日志未随文档提交。以下为实测摘要，仓库默认套件不能单独复现跨端矩阵。重建时每格单独发布，销毁来源临时环境，每次读回另建目标。命令形如 `CELL=<绝对目录> MODE=plain ROLE=publish ./lane --exact offline::restore::encrypted::lane --nocapture`，目标改为 ROLE=read。

### 逐格核对

| 来源 → 目标 | 保护 | 双版发布 | 指定旧版 | 默认新版 | 遮盖先发 | 原文先发 | 迟到 | 正文风险 | 错误凭证与损坏 | 同库再发布 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| M → M | 明文 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 未执行 | 通过 |
| M → L | 明文 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 未执行 | 通过 |
| L → M | 明文 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 未执行 | 通过 |
| L → L | 明文 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 通过 | 未执行 | 通过 |

- 两次发布的快照 ID 不同。按指定旧版与默认新版分别核对预览 ID、来源线程、verified、v2 交接和唯一所有者，重试复用目标。重开核对项目，续聊请求只有一次首轮，新版另有一次第二轮。再重开用 thread/read 读回项目及唯一新增轮，仓库文件不变。L 同端两格初次误把导入历史计入原生 turns，预期 2 实得 1。按 restore_chain 同类断言分开检查请求历史与新增轮，用原样本和新目标重跑通过。
- SCENARIO=mask、original 分别先发遮盖或原文，交替重试两轮不新增发布。指定遮盖版拒写，默认选完整原文，恢复、重试及重开续聊通过。late 验证变更后旧授权失效，最新仅遮盖时不回退。risk 验证正文风险拒写。拒绝均核对预览与实际选择、无确认、目标线程及意图为空、仓库未变。

- rejoin 另用各格原文先发样本。第二客户端续聊后不能继承阅读许可，单独 grant 后确认并发布，旧文件字节保持。第三个隔离客户端按新快照恢复，续聊请求中来源、第二客户端及本次新增标记各一次。第三客户端位于目标机器。

### 样本与取证索引

本轮外部根目录为 M 克隆内 `local/macaron-lane/b.6zKraM/` 和 L 专用容器工作账户下 `macaron-b.Lm5C6z/`。两端均使用本节所列源码快照与对应平台 CLI。M 的 `evidence-11.ndjson` 按 M.ndjson、L.ndjson 顺序拼接，共 32 + 33 条，SHA-256 为 `42f8770a2cf2458d0b548f64e6986add37f302dc77f6b6ed63472894e385d051`。清单只索引最终通过的执行，首次失败另见上下文。以平台和样本名 N 查找，跨端同名样本的 `N/meta` 摘要一致。清单记录来源及版本 ID 的 UTF-8 SHA-256、元数据和 `N.角色.log` 文件摘要、单测通过数与可用的脱敏断言。下表取摘要前 12 位。清单和夹具留在本线，仓库内不含原始日志或会话。

| N | 来源 / 旧版 / 新版 | publish | read | 拒写 read（mask / original / late / risk） | damage | 第三端 join |
| --- | --- | --- | --- | --- | --- | --- |
| MM-plain | e2dc4410fa74 / 6423ce6753d2 / a6b325a968df | 241d9b81e15d | da387aced917 | 6f53cc59ff2a / 66f56d9b7f6b / 81e9721acb11 / b9417a3074b9 | — | 8ccec6348c9b |
| ML-plain | 2ae34da4eb3c / fe79a9ef1609 / 82e91acde4da | 16d04f4e86a1 | aeaa98bae116 | 677ddc4bcd17 / 7b29353f2458 / 3db40098f986 / bcceaf92b0d6 | — | 803725b665d4 |
| LM-plain | 260cc42dd361 / 771d2c22d928 / 70b011a6d344 | cdac9bbdcbee | 39e755efd68b | e827f0cc7e73 / 4368f953b298 / a35b704a7feb / b7bff00027de | — | 25df34761225 |
| LL-plain | 1a20377ce11b / 15f83691dc9a / 75887baed679 | ba092f8bec20 | afa3545219fb | 08a44a72a9e9 / 8a517f75f931 / 9a99073ddb92 / 7abba0cd7fc8 | — | 0f3fa660412b |

每行目标别名为 `N/read/0`（指定旧版）和 `N/read/1`（默认新版），对应夹具临时目录序号。两次 reuse=ok 分别核对各自的重试 ID。临时环境已销毁，未保存目标 UUID。四个拒写样本分别在 N 后加连字符和列内后缀，另有独立来源与版本。第三端读回使用 `N-original/join/third`，对应同一次 join 的第二端目录 0 和第三端目录 third，逐格核对 denial、grant、source_preserved 和 third_resume。

### 检查与失败保留

双端根目录 pnpm check:repo、pnpm test:extended --list 通过。快照 pnpm run ci 退出 0，按 Rust 结果行统计含子进程，M 258 通过、81 忽略，L 256 通过、82 忽略，均 0 失败、5 个零测试目标。TypeScript 每端 31 通过、0 失败、1 跳过（AUT-01 Chromium）。L 初遇 noexec、进程资源不足和缺纽约时区，改用独立可执行目录、回收本轮孤立进程、bwrap 只读映射时区数据后通过。

| 默认 pnpm test:extended | 通过 | 失败 | 受阻 | 不适用 |
| --- | ---: | ---: | ---: | ---: |
| L 快照首跑 | 14 | 46 | 0 | 1 |
| L 快照复跑 | 60 | 0 | 0 | 1 |
| M 快照 | 58 | 1 | 1 | 1 |
| M f44083b3 | 59 | 1 | 0 | 1 |

各轮含派生 driver，不单独累加。L 首跑期间进程占用曾达 463/512，未逐例归因。

两轮 M 的 offline::restore::restore_chain 均在 restore.rs:3512 原生配置字节不变断言失败，后续断言未执行。C 端在第 3240 行写入返回后已新增 projects 下的 trust_level，早于显式 resume。L 用同一 projects 二进制执行 `--ignored --exact offline::restore::restore_chain`，普通目录通过，换到可识别 Git 工作区复现同一失败。直接调用 Codex 0.180.0 的 [thread/start](https://github.com/openai/codex/blob/rust-v0.180.0/codex-rs/app-server/src/request_processors/thread_processor.rs#L1664-L1734)，显式 cwd、未设信任且可写时两端均新增 Git 根信任，只读对照未新增。恢复可能激活项目配置。保留失败与风险，本轮没有修改产品或放宽断言。

## 历史跨端验证

以下保留原始执行范围和失败记录。已取消的加密能力不进入当前验收。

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
