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
