# QRY-01 离线归档项目验收证据

[需求](../../10-requirements/REQUIREMENTS.md#qry-归档与历史查询) · [验收矩阵](../ACCEPTANCE-MATRIX.md#qry-01) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| QRY-01-01 | 项目归档 | 受阻 | 未执行 | 对照默认跳过与显式恢复 |
| QRY-01-02 | macOS Local | 受阻 | [B09 身份复验](#3-2026-12-24-b09-身份复验)通过 | 补 RPC 与终端断网、真实授权解锁和运行环境对照 |
| QRY-01-02 | Darwin arm64，Local，CLI | 受阻 | [B16 返修复验](#5-2026-12-24-b16-返修复验)派生索引缺失时提示降级，必需段缺失和越权均拒绝。[B16 本地命令](#4-2026-12-24-b16-本地命令)本层通过，断源重开独立终端和 JSON 选读两版对话、操作与附件引用 | 缺真实授权解锁、无 Codex 环境断网 RPC 验证 |

## 2. 2026-12-24 B09 离线读取

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | QRY-01-02、TEST-26，主测 RPC，本轮仅 Core |
| 被测交付物 | 主线 3b0622a 合入 d232eba 所在分支后的 2073b10，[reader](../../../crates/macaron-core/src/reader.rs) |
| 环境 | macOS 26.5.1 arm64，rustc 1.99.1，pnpm 12.15.0，Local |
| 原生接入 | 无宿主、RPC 或网络调用，未关闭系统网络 |
| 隔离与样本 | 临时 CODEX_HOME 与独立随机目录，合成 old、new 各 9 条，另有缺段、缺索引和遮盖样本 |
| 独立对照 | 预设事件逐条比对，按原位置核对附件摘要所指字节，检查命令标记不存在 |

### 执行与复跑

从根目录设置临时空 CODEX_HOME 和 CARGO_NET_OFFLINE=true。在 crates/ 连跑两次 `cargo test --locked -p macaron-core --test reader`，各 3 通过、0 失败。回根目录依次执行 `pnpm check:rust`（含全工作区 Clippy、拒绝警告）、`pnpm build:rust`、`pnpm test:rust`，均退出 0，104 通过、0 失败、6 组零测试。整合前 d232eba 的同组检查为 100 通过、6 组零测试。提交范围检查首次使用引用名被拒，改用完整 SHA 通过。文档检查 `pnpm check:repo` 通过，12 项通过、0 失败。

### 逐项实测

下表均为 QRY-01-02。[独立用例](../../../crates/macaron-core/tests/reader.rs)中位置从 0 开始。

| 断言 | 方向 | 预期 | 实测 | 判定 | 用例 |
|---|---|---|---|---|---|
| 版本与操作 | 正向 | 重开后对话、操作、附件与版本一致 | 两版各 9 条相同，附件位置 1，缺口位置 2，命令未执行 | 本层通过 | offline_versions |
| 工具 | 双向 | 交错按 ID 配对，跨轮隔离 | 1→4、2→3、5→5，7 缺结果、8 缺调用 | 本层通过 | offline_versions |
| 完整性 | 反向 | 必需段缺失阻断，消息索引缺失降级 | Segment(0) 不完整，降级列表 [0] 且正文可读 | 本层通过 | integrity_and_access |
| 权限 | 反向 | 不返回记录 | 锁定返回 Locked，拒绝、读取中撤权及版本不符返回 Denied，目录项数不变 | 本层通过 | integrity_and_access |
| 遮盖 | 正向 | 源移除后只读副本 | 遮盖标志为真，三字节值均为星号 | 本层通过 | query_copy |

### 写入与恢复读回

仅样本准备写入 Local，重新打开后逐条核对。遮盖副本另存后移除源目录再读。拒绝后重开仍报告原索引缺口。用例退出回收样本目录，命令结束移除临时空目录。读取接口没有原生写入入口。

### 限制与复验

可信目录回调模拟授权、撤权和锁定，采集缺口由目录提供。真实加解密、来源隔离、持久授权及终端安全展示待联调。缺失已引用的必需附件会按分段层完整性错误阻断。尚未覆盖全部原生工具形态或真实断网设备。

## 3. 2026-12-24 B09 身份复验

### 版本与验证条件

QRY-01-02、TEST-26，RPC 主测仍受阻。代码 0713c2f 整合主线 a6ed196，保留绑定和偏好模块，锁文件未改。沿用[首轮](#2-2026-12-24-b09-离线读取)平台、隔离方法、Local 和无宿主条件。两版各扩至 13 条，独立期望由原事件顺序和明确的 ID 一致性确定。

### 执行与复跑

在 crates/ 对 ab51a42 加入新样本运行 `cargo test --locked -p macaron-core --test reader offline_versions`，1 失败、2 过滤，误配 9→10 和 11→12。修复后运行 `cargo test --locked -p macaron-core --test reader` 两次，各 3 通过、0 失败。根目录 `pnpm check:rust`（含 Clippy）、`pnpm build:rust`、`pnpm test:rust` 全部通过，109 通过、0 失败、6 组零测试。`pnpm check:repo` 12 通过、0 失败。

### 逐项实测

| QRY-01-02 断言 | 方向 | 预期 | 实测 | 判定 | [用例](../../../crates/macaron-core/tests/reader.rs) |
|---|---|---|---|---|---|
| 同值别名和轮次 | 正向 | 保持交错配对 | 1→4、2→3、5→5 | 本层通过 | offline_versions |
| 别名冲突、内外轮次冲突 | 反向 | 不采信任一冲突身份 | 9、11 缺结果，10、12 缺调用，7、8 仍跨轮分离 | 本层通过 | offline_versions |
| 版本、保护与缺口 | 双向 | 原有断言保持 | 每版 13 条逐条一致，附件和缺口位置不变，命令未执行。缺段阻断、索引降级、锁定、撤权、拒绝及遮盖均符合首轮预期 | 本层通过 | 三项全跑 |

### 写入与恢复读回

重新打开两版本目录逐条核对，拒绝后目录项数不变，重开仍降级。遮盖另存并删除样本来源后读回，未创建命令标记。临时资源按首轮方式回收。

### 限制与复验

本轮仅改变工具身份校验及样本，已重测全部读取用例。真实授权、解锁、断网终端与 RPC 等首轮缺口仍在。

## 4. 2026-12-24 B16 本地命令

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | QRY-01-02 / TEST-26 终端补证，ENT-01-01 / TEST-01、TEST-31 CLI 层，BKP-01-01 / TEST-08 同机补证 |
| 被测交付物 | main `af8e747008bb314ff5abf94e696a606ede17b059` 加 B16 代码，文档更新前 Git tree `77eeccbc6aec3990c62d8c3a419b18cb473e8c6d`。CLI [处理器](../../../crates/macaron-cli/src/archive.rs) blob `ce07be38f94580502b700d326dad0e0f448cf562`，[测试](../../../crates/macaron-cli/tests/archive.rs) blob `7458eeeffe5c4c355e534e39b35ad663b8907a89` |
| 环境 | Darwin arm64，Rust 1.99.1，Node 22.23.2，pnpm 12.15.0，原生 macaron 0.1.0-dev，私有 Local |
| 原生接入 | 合成 stdio 模拟 0.180.0-alpha.5.1，initialize、initialized 后两轮 project/list、thread/list、thread/read、thread/turns/list、thread/items/list。未使用真实 Codex |
| 隔离与样本 | 每个测试新建临时 HOME，清空子进程环境，PATH 只提供合成 codex。CODEX_HOME、Local 与 .macaron 分目录。单项目 p，线程 a 或 a、b，每线程一轮三条记录，内嵌 PNG 68 字节 |
| 独立对照 | 固定回复 first 和 second、命令结果 sample、九个遮盖字节和图片长度。逐文件对照相对位置及内容，独立 CLI 重开读回 |

M1 内部预置样本位于 `$HOME/.macaron/local.json`，UTF-8 紧凑 JSON，键按字典序排列。将目标别名换为私有规范绝对路径。配置和密钥为 0600，HOME、.macaron、.macaron/identity、目标和来源目录预置为 0700。使用可信 PATH、稳定祖先、独立目标和协作式写入者，变更授权需独占 .macaron 目录锁。

```json
{"confirmMasked":true,"dataset":"set","inlineImages":["a"],"nativeProject":"p","syncId":"sync","target":"/private/example/local","threads":["a"],"version":1}
```

项目参数仅匹配已确认 Sync ID。threads 限定历史，inlineImages 限定允许保存内嵌图片的线程，不打开来源文件。confirmMasked 仅允许默认遮盖路径。首次空目标与空身份目录在通过采集后由 Device 初始化，独立 `.macaron/comparison` 排他新建，含系统随机 32 字节和绑定校验值。丢失或损坏时不再创建。离线读依赖原有本机授权、设备身份和已发布版本，不依赖比较密钥。

### 执行与复跑

1. 在 crates 下运行 `cargo test --locked -p macaron-cli --test archive`，通过 3 项。每次启动真实二进制，测试结束自动删除隔离目录。重复命令重建样本。
2. 依次运行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --locked -p macaron-core --test redaction --test backup` 和 `cargo test --workspace --locked`。格式和 Clippy 通过，专项 6 + 13 项通过，工作区 133 项通过、0 失败、6 个零测试目标，专项不重复计数。
3. 根目录执行 `pnpm check:repo` 和 `pnpm run ci`。开发中 Clippy 首次报告 cmp_owned，改用显式规范编码变量后通过。编写文档期间 CI 在跨文件锚点尚未写入时失败，补齐本节后重跑两条命令均退出 0。仓库检查 12 项通过，Rust 133 项通过，TypeScript 31 项通过、AUT-01 Chromium 1 项跳过，0 失败。

### B16 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| QRY-01-02 固定版本 | 正向 | 来源退出后重开仍可选读两版 | 删除合成程序、源目录与比较密钥后，按两个不同 snapshotId 各用 JSON 和终端读取，依次得到 first、second，操作结果 sample、附件引用和遮盖均存在 | 本层通过 | offline_versions |
| QRY-01-02 拒绝 | 反向 | 不输出受保护记录，不修复 | 错误版本、越权线程、撤销媒体、配置权限过宽、注入设备字段、目标重叠或损坏仓库退出 1，版本读取和故障对照文件内容不变 | 本层通过 | protection、offline_versions |
| ENT-01-01 入口 | 正反 | 独立进程、状态清晰 | 无图形服务，JSON schemaVersion 1，成功 0，部分完成 1，缺 snapshot 参数值 2。未授权原文或项目及来源新增未授权线程被拒，首次失败前后文件相同 | 本层通过 | protection、offline_versions |
| ENT-01-01 保存提示与结果 | 正向 | 非交互默认遮盖并报告实际数量 | stderr 提示仅供查询。无命中为 0、queryOnly=false，正文 1 处，正文与项目标题合计 2 处，终端与 JSON 返回仅查询限制。未发现合成秘密回显 | 本层通过 | clean_backup、offline_versions |
| BKP-01-01 独立版本与部分完成 | 正反 | 保留旧版，隔离不允许的媒体 | 两版重试 changed=false 且文件相同。双线程中 b 的图片未授权，报告 Denied 和 skipped=1，退出 1，a 仍可独立读回 | 本层通过 | offline_versions、protection |
| BKP-01-01 本机密钥 | 反向 | 独立保管，禁止盲重建 | 翻转首字节、移除和替换为链接均拒绝备份，缺失时未重建。目标文件未检出原密钥或合成秘密 | 本层通过 | protection |

### 写入与恢复读回

| 操作与目标别名 | 请求结果与完成通知 | 退出或中断位置 | 重启前读回 | 重启后独立读回 | 重试与副作用 |
|---|---|---|---|---|---|
| 两次 `macaron backup --project sync --json` | 各返回不同快照 ID，按固定回执核对 | 各进程退出 0 | 每版遮盖 1 处 | `macaron thread read a --snapshot <id>` 和追加 `--json` 各退出 0 | 每版立即重跑不写，断源读回后文件相同 |
| a、b 部分备份 | 一项跳过，保留快照 ID | 退出 1 | b 未发布 | 新进程按 ID 读取 a 退出 0 | 未执行恢复、注入或删除 |

### 限制与复验

沿用[第 3 轮](#3-2026-12-24-b09-身份复验)的 Core 读取边界，本轮新增真实 CLI。统计按已发布线程回执求和，公共元数据可能在多个线程回执中分别计数。未验证真实交互终端取消、正式配置引导、外部图片文件、加密解锁、真实宿主、网络隔离、第二台设备、非 Unix、恶意目录并发替换或断电。未接入正式 Skill、业务 RPC、恢复或同步。正式验收受阻。

## 5. 2026-12-24 B16 返修复验

### 版本与验证条件

基于 PR #33 `0dff395151b2716953eb21e56248c8c2dd89f36b`，替换 CLI archive.rs（Git blob `8018fcc4a7cc58dd9b51d12eaa1034825f9e43f4`）与[专项测试](../../../crates/macaron-cli/tests/archive.rs)（`ca14b2d46913bcec2260a410e4e22e80b3f9b9a8`）。沿用[第 4 轮](#4-2026-12-24-b16-本地命令)的 Darwin arm64、依赖、合成 stdio、私有配置和隔离清理方式。修正[派生索引拒绝](https://github.com/thundax-lyp/macaron/pull/33#discussion_r5043144743)、取消被误报结果不明，以及[开发版入口说明](../../20-interfaces/INTERFACE.md)。

### 执行与复跑

在 crates 运行 `cargo test --locked -p macaron-cli --test archive` 两次，每次 5 项通过。运行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings` 和 `cargo test --workspace --locked`，均通过。工作区 135 项，0 失败，6 个零测试目标。根目录 `pnpm check:repo` 和 `pnpm run ci` 均退出 0，仓库检查 12 项通过，TypeScript 31 项通过、AUT-01 Chromium 1 项跳过。前三个样本重新验证第 4 轮，另加以下两个样本。

### B16 返修逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| QRY-01-02 / TEST-26 | 正向 | 索引缺失可降级读回 | 删除合成程序和派生消息对象，独立终端提示消息索引降级，JSON 返回 degradedMessageIndexParts=[0]，回复 first，均退出 0 | 本层通过 | degraded_index |
| QRY-01-02 / TEST-26 | 反向 | 保护授权与必需段 | 降级时读取 b 退出 1。再删除必需段，读取 a 退出 1。前后文件内容相同 | 本层通过 | degraded_index |
| ENT-01-01、BKP-01-01 / TEST-01、TEST-08 | 反向 | 取消不发布且结果明确 | 首版成功后切换合成回复，伪终端输入 n，输出“已取消备份，未发布快照。”，子进程状态 1，不含“结果不明” | 本层通过 | cancel |

### 写入与恢复读回

先用独立进程发布首版，随后通过系统 script 分配伪终端执行第二次备份并取消。进程退出后重读隔离目录全部文件，文件集合和内容与取消前一致，设备引用未推进。降级和拒绝读取均未写回索引或修复段。未验证真实宿主和人工交互、加密解锁或跨设备，正式验收仍受阻。
