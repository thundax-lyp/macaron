# SEC-02 仅供查询的遮盖副本验证证据

[需求](../../10-requirements/REQ-SECURITY.md#req-sec-02) · [分册](../READINESS-SECURITY.md#sec-02) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-sec-02-01"></a>

## SEC-02-01 生成查询副本

相关对照见[标题遮盖与指定版本拒绝恢复](SEC-03-VERIFICATION.md#同版及断源补证-2026-12-27)。

### B06 2026-12-24

#### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | 遮盖副本、仅供查询，等字节遮盖，TEST-07 的 Core 局部验证。验收矩阵基线 `6d2b337` |
| 被测交付物 | `864dc670f4a04c2b455bb8a4bd31aa5ec0cc2819` 的代码与测试，提交前运行，未混入其他变更 |
| 环境 | Darwin arm64，rustc 1.99.1，pnpm 12.15.0，Memory |
| 原生接入 | 未连接 Codex，使用数组及回调计数模拟目标 |
| 隔离与样本 | 空临时 CODEX_HOME，测试内合成数据。A 为三段三条记录和两条可见消息，B 为同段两条记录。源、暂存与读回存储独立 |
| 独立对照 | A 用预写星号文本构造预期归档，逐字节比对全部段、消息及索引。B 对比换行位置、长度与第二条记录的消息定位。保留原件和未选项读回 |

#### 执行与复跑

1. 仓库根目录设置空临时 CODEX_HOME。运行 `(cd crates && cargo test --locked -p macaron-core --test redaction --test risk --test segments)`，分别通过 4、6、5 项。
2. 根目录运行 `pnpm test:rust`，71 项通过，App Server 库、CLI 库和二进制单测及三个包的文档测试均为零项。运行 `pnpm check:repo`，结构、链接、格式及 12 项检查通过。均退出 0。
3. [取证场景](../../../crates/macaron-runtime/tests/domain/protection/redaction.rs)分别注入残缺私钥块、缺失预期消息对象，另保留独立项和未选项。[定位器单测](../../../crates/macaron-runtime/src/protection/redaction.rs)随工作区运行。进程结束释放 Memory，用 rmdir 清理空临时目录，复跑重新创建。

#### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| 遮盖副本 默认策略 | 正向 | 两种操作、交互与加密标记任意组合均告知不可逆、仅查询并遮盖 | A 每次 9 处，三种区间分别 3、6、4 字节，非命中同文、原件、区间外字节不变，消息和摘要符合预期 | 局部通过 | defaults_preserve_every_other_byte_and_rebuild_projection |
| 遮盖副本 段内偏移 | 正向 | 完整块与结构化字段均转换 | B 共 2 处，段长和首个换行位置不变，消息记录序号 1。定位器对单个 Unicode 转义和代理对合计写入 18 个星号，拒绝孤立代理项 | 局部通过 | packed_records_cover_structured_and_complete_block_values、complete_escapes |
| 遮盖副本 失败隔离 | 反向 | 排除不可定位或无法验证的项，不回退 | 3 项中 UnsafeRange、Unsupported 各 1 项，独立项 0 命中且索引摘要不变，批次返回码 1，未选项仅在源中 | 局部通过 | unsafe_and_corrupt_skip_only_selected_dependencies |
| 仅供查询 恢复与续写后重试 | 反向 | 仅查询，禁止注入 | 两次 QueryOnly，写入 0 次，缺少用途凭据时拒绝打开 | 模拟通过 | reopen_and_retry_never_inject |

#### 写入与恢复读回

| 操作与目标别名 | 请求结果与完成通知 | 退出或中断位置 | 重启前读回 | 重启后独立读回 | 重试与副作用 |
|---|---|---|---|---|---|
| 合成副本写入独立 Memory | 对象 put 成功，无异步通知 | 释放批次，未重启进程 | 暂存区按凭据摘要复验 JSONL、段引用和问答投影 | 同进程按固定凭据摘要重开两次，读到遮盖文本 | 模拟历史先保留 1 轮，追加后保留 2 轮，均未覆盖 |

#### 限制与复验

调用方须确认输入为可信原件，并在可信上层绑定副本凭据摘要。无命中只通过本层候选检查。带附件或查询降级的来源整项跳过。格式 2 仅接受规范编码，代理对转义仅验证定位器。未执行压缩来源、跨版本继承、业务发布、CLI 退出状态、真实加密、原生续写和跨进程重启。需在这些入口接入后补证。

### B06 发布日志整合复验 2026-12-24

#### 版本与验证条件

主线 `89e30c4` 加入发布日志模块，被测提交 `4460b8a76b77209321f9a097154b09918a8dae05`。沿用下列 Core 条件。Darwin arm64、Memory、空临时 CODEX_HOME，源、暂存与读回存储独立。以三段三记录和同段两记录对照跨片及重叠越界。

#### 执行与复跑

按[B06](#b06-2026-12-24)命令复跑。指定测试 6 + 6 + 5 项、Rust 工作区 97 项、仓库检查 12 项通过。均退出 0，零测试目标同首轮，临时目录已清理。

#### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| 遮盖副本 | 正反向 | 原件保护与失败隔离不变 | 8 组各两次，A 每次 9 处，B 共 2 处。跨片与重叠越界均跳过，批次码 1，独立项成功 | 局部通过 | [副本测试](../../../crates/macaron-runtime/tests/domain/protection/redaction.rs) |
| 仅供查询 | 反向 | 遮盖历史仅查询 | 缺段阻断，缺索引报告 3 段降级，模拟恢复两次均拒绝 | 模拟通过 | reopen_and_retry_never_inject |

#### 写入与恢复读回

独立 Memory 投影与 6 星号样本一致，按凭据摘要重开仍为遮盖文本。模拟写入 0 次，保留新增后的 2 轮。

#### 限制与复验

发布日志模块未接入 B06，带附件历史仍跳过。未验证真实原生接入。

### LA07 组合复验 2026-12-25

Linux 单项目明文 Local，遮盖副本、序列化区间 正文、索引、工具输出及转义字节对照通过。构建、样本、命令、独立读回和限制见[组合复验](SEC-01-VERIFICATION.md#la07-组合复验-2026-12-25)。正式验收仍受阻。

### LA08 macOS 2026-12-25

仅供查询，本机单项目明文 Local，默认遮盖。输入合成口令模式。首发逐项 queryOnly=true，独立读回两版均标记 masked。两版记录和目标文件均不含合成口令值。旧确认不能批准变化后的历史。 预期与实测一致，本层通过。未执行恢复、续写和原文分支，Linux 待同提交复验，正式验收受阻。

[同轮构建、输入、命令、实机与合成样本、测试数和独立读回摘要](BKP-01-VERIFICATION.md#la08-macos-2026-12-25)，各场景共用同一组进程，不重复计数。

### LA08 Linux 2026-12-25

仅供查询，据 E 回传的 4f5bed2 脱敏实测记录。合成口令标记应被遮盖。首发 queryOnly=true，新进程三次选读均为 masked=true。CLI 标准输出、两版目标文件和读回记录均未检出合成敏感标记。未执行原生恢复或续聊。 与[macOS 同版用例](#la08-双平台复验-2026-12-25)核对，指定断言在各自来源条件下通过。Linux 官方宿主未验证，正式验收受阻。

[Linux 同轮环境、样本、命令、测试数、权限与锁、独立读回摘要](BKP-01-VERIFICATION.md#la08-linux-2026-12-25)。各场景共用同组测试，计数不累加。

### LA08 Linux 列表整合 2026-12-25

仅供查询，E 回传 eced720 实测。首版 queryOnly=true，两版 masked=true。CLI 标准输出、保存对象和读回记录未发现合成敏感值。 本轮指定断言通过，Linux 官方宿主未验证，不能覆盖后续返修，正式验收受阻。

[历史轮次环境、命令、样本、计数和读回摘要](BKP-01-VERIFICATION.md#la08-linux-列表整合-2026-12-25)。

### LA08 双平台复验 2026-12-25

仅供查询，6b22799，macOS 与 Linux 指定 CLI 子集通过。Linux 官方宿主、物理断网、跨设备迁移和原生续聊未验，正式验收受阻。

预期遮盖仅供查询。两端 JSON 离线摘要不含 results，终端明确遮盖不可恢复、普通会话资格待核验、部分会话未保存。仅遮盖、混合、部分完成三组（退出码、queryOnly、restorePending、skipped）为（0、1、0、0）、（0、1、1、0）、（1、1、0、1）。混合样本使用合成来源。合成敏感标记未见于输出及保存对象。Linux reopen_and_retry_never_inject 两次 Skip::QueryOnly，模拟新增轮次保留，原生写入计数 0。

Linux 混合快照 c9b7a28c-a7f3-4f50-9a2d-7afed8cc4207，清单 1758 字节，SHA-256 为 960ba6d361a37c9e2ecb7e8e6de381b48542812498df84f2b6b42f8891b5aa5a。独立核对对象 SHA-256 如下。

| 线程 | 回执 | 索引 | 段 |
|---|---|---|---|
| a 遮盖 | 83a5fa3cc38f4ca36eaa3471db0e9bff0c840fc65bb70c92b46fd967e2b60beb | 1e282bd272f55d8332d3a9766c20a85ffc5ede94eab8502addd5dd82c58c02f1 | a245115954e0c6336d53ba8172c4c15bb4e89747f519b06bd741de8f8033b007 |
| b 普通 | f09a21a2a988ce496d71ddcf76ce673001b319b936dc31ec55e61fa4614bc266 | c59365e4d022eba3adc86cbf4b519934915b6d4987c048a393d57d4405dd00ef | 997f1fded4dfc807449e75b35df20c579cf12a69c36ec8dce4c7be14f1e1ce5c |

[双平台输入、命令、计数与独立读回](REL-02-VERIFICATION.md#la08-双平台复验-2026-12-25)。

### LV01 macOS 2026-12-25

遮盖副本 合成敏感标记未出现在受检响应与 CLI 输出，正常问题和回答保留。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。

<a id="evidence-sec-02-02"></a>

## SEC-02-02 未实际遮盖

[原生恢复与重试对照](RST-04-VERIFICATION.md#local-restore-isolation)核实零命中可恢复，实际命中仅可查询。

<a id="evidence-sec-02-03"></a>

## SEC-02-03 禁止遮盖恢复

见[独立包版本、依赖和拒绝样本](SEL-02-VERIFICATION.md#逐项实测)。

<a id="evidence-sec-02-04"></a>

## SEC-02-04 禁止遮盖建基线

仅供查询的版本在首次接收时被拒绝，仓库与本机记录均未变化。见[表示与接收](SYN-01-VERIFICATION.md#same-version)。

<a id="evidence-sec-02-05"></a>

## SEC-02-05 遮盖失败

见[跨片段风险跳过、独立发布与部分退出](BKP-02-VERIFICATION.md#有效历史-2026-12-26)。
