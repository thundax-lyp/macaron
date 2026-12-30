# QRY-01 离线归档项目验收证据

[需求](../../10-requirements/REQUIREMENTS.md#qry-归档与历史查询) · [验收分册](../READINESS-QUERY.md#qry-01) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

[LV01 本轮实测](#lv01-macos-2026-12-25)，双平台验收受阻。[Linux ARM64 开发复验](#linux-arm64-2026-12-26)已打通正式入口，未重冻候选。

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| <a id="sample-qry-01-02"></a>QRY-01-02 | macOS 正式 Local 数据 RPC v1 子集 | 通过 | [续页范围复验](#38-2026-12-25-续页范围复验)、[许可隔离复验](#37-2026-12-25-rpc-许可隔离)、[独立客户端](#36-2026-12-25-local-rpc-v1) 断源列出两版，每版仅含授权会话，正文和图片摘要与样本一致。 | 加密解锁、默认跳过和显式恢复 |
| QRY-01-02 | macOS 正式 Local CLI 同机子集 | 通过 | [联合确认与断源复验](#35-2026-12-25-联合确认与断源复验) 独立观测宿主启动和请求增量均为 0。[正式配置断源读回](#34-2026-12-25-正式配置断源读回) | 补加密解锁、默认跳过和显式恢复 |
| <a id="sample-qry-01-01"></a>QRY-01-01 | 项目归档 | 受阻 | 未执行 | 对照默认跳过与显式恢复 |
| QRY-01-02 | macOS Local | 受阻 | [B09 身份复验](#3-2026-12-24-b09-身份复验)通过 | 补 RPC 与终端断网、真实授权解锁和运行环境对照 |
| QRY-01-02 | Darwin arm64，Local，CLI | 受阻 | [B16 返修复验](#5-2026-12-24-b16-返修复验)派生索引缺失时提示降级，必需段缺失和越权均拒绝。[B16 本地命令](#4-2026-12-24-b16-本地命令)本层通过，断源重开独立终端和 JSON 选读两版对话、操作与附件引用 | 缺真实授权解锁、无 Codex 环境断网 RPC 验证 |
| QRY-01-02 | Linux 单项目 Local | 受阻 | [终端状态与年份边界](#20-2026-12-25-la10-终端状态与年份边界)终端显示设备、遮盖状态和完整性未知。[时间过滤与分页](#19-2026-12-25-la10-时间过滤与分页)越界快照仅查目录和清单。[整合与排序](#18-2026-12-25-la10-整合与排序)断源后仅用列表逐项打开两版，旧清单可读，未改内容复用原版。 [LA09](#6-2026-12-25-la09-linux-离线读取) 断网断源两版读取及[终端回答复验](#7-2026-12-25-la09-终端回答复验)本层通过，[目录复验](#8-2026-12-25-la09-目录读取复验)每次列举只读一次完整目录。[终端字段复验](#9-2026-12-25-la09-终端字段复验)独立核对轮次、配对、操作结果与附件。[主线复验通过](#10-2026-12-25-la09-主线复验)。[入口整合后两版读回通过](#11-2026-12-25-la09-入口整合复验)。[旧配置断源读回两版通过](#12-2026-12-25-la09-配置整合)。[LA11](#33-2026-12-25-la11-引号转义复验)断源读回四类命令操作、问答和图片引用，路径元数据不展示，说明文字可读，不透明媒体和参数含空白的载荷拒读，覆盖引号内转义空白 | 补正式配置、RPC 与解锁 |

## 2. 2026-12-24 B09 离线读取

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | QRY-01-02、TEST-26，主测 RPC，本轮仅 Core |
| 被测交付物 | 主线 3b0622a 合入 d232eba 所在分支后的 2073b10，[reader](../../../crates/macaron-core/src/query/reader.rs) |
| 环境 | macOS 26.5.1 arm64，rustc 1.99.1，pnpm 12.15.0，Local |
| 原生接入 | 无宿主、RPC 或网络调用，未关闭系统网络 |
| 隔离与样本 | 临时 CODEX_HOME 与独立随机目录，合成 old、new 各 9 条，另有缺段、缺索引和遮盖样本 |
| 独立对照 | 预设事件逐条比对，按原位置核对附件摘要所指字节，检查命令标记不存在 |

### 执行与复跑

从根目录设置临时空 CODEX_HOME 和 CARGO_NET_OFFLINE=true。在 crates/ 连跑两次 `cargo test --locked -p macaron-core --test reader`，各 3 通过、0 失败。回根目录依次执行 `pnpm check:rust`（含全工作区 Clippy、拒绝警告）、`pnpm build:rust`、`pnpm test:rust`，均退出 0，104 通过、0 失败、6 组零测试。整合前 d232eba 的同组检查为 100 通过、6 组零测试。提交范围检查首次使用引用名被拒，改用完整 SHA 通过。文档检查 `pnpm check:repo` 通过，12 项通过、0 失败。

### 逐项实测

下表均为 QRY-01-02。[独立用例](../../../crates/macaron-core/tests/integration/query/reader.rs)中位置从 0 开始。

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

| QRY-01-02 断言 | 方向 | 预期 | 实测 | 判定 | [用例](../../../crates/macaron-core/tests/integration/query/reader.rs) |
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

## 6. 2026-12-25 LA09 Linux 离线读取

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | [QRY-01-02](../READINESS-QUERY.md#old-qry-01-02) TEST-26、[QRY-04-01](../READINESS-QUERY.md#old-qry-04-01) TEST-27、TEST-28 的 Core 与 CLI 补证，[BKP-02-01](../READINESS-BACKUP.md#old-bkp-02-01) TEST-35 的 Core 与 CLI 读取子集 |
| 构建 | 基线 e647eaf，含本轮变更的 crates Git 树 b30c95ef89a6599b8ce76f589e560de86ea1ac1d，Linux x86_64，Rust 1.99.1，pnpm 12.15.0，锁定依赖 |
| 样本 | [CLI 用例](../../../crates/macaron-cli/tests/archive.rs)独立临时 HOME、来源、设备与单项目明文 Local。合成 stdio RPC 两遍采集，预置线程 a 和内嵌图许可，默认遮盖。无真实宿主。[Core 用例](../../../crates/macaron-core/tests/backup.rs)独立设备与 Local，合成两轮和同一 PNG |
| 对照 | 预置答案 first、second，操作位置 1，CLI 图片 68 字节，Core 以输入 PNG 独立计算引用。比较访问前后文件名和字节，包含发布引用与身份 |

### 执行与复跑

根目录设独立临时 CODEX_HOME，编译和测试并行度各 2。用例自动建样和释放。初版 `unshare -Urn pnpm run test:rust --test archive --test backup` 在独立无外网网络命名空间通过 22 项。分开保留删除和内容损坏两类故障后执行 `pnpm check:rust`、`pnpm build:rust`、上述断网命令和 `pnpm run test:rust`，均退出 0。断网 CLI 8、Core 15 项通过。工作区 141 项通过，含专项，不重复计数。失败 0。App Server 库、CLI 库和二进制单元目标及三包文档测试各 0 项。

### LA09 QRY-01-02

| 方向 | 预期 | 实测与定位 | 判定 |
|---|---|---|---|
| 正向 | 断源后按指定版本读标题、问答、轮次、工具和附件 | offline_versions 删除合成程序、来源和比较密钥。独立 JSON 与终端读回两版，标题分别含 first、second，遮盖输入、对应回答、completed 轮次 t、工具配对 [1,1]、结果 sample 和 68 字节引用相符。相同 revision 结果一致 | 本层通过 |
| 反向 | 离线不创建身份、不调用来源、不混版 | offline_denials_are_indistinguishable 移走来源并放置启动标记探针，正常读退出 0，空身份目录退出 1，未创建来源、标记或身份文件。offline_versions 不同 revision 退出 1，文件不变 | 本层通过 |

### LA09 QRY-04-01

| 方向 | 预期 | 实测与定位 | 判定 |
|---|---|---|---|
| 正向 | 目录和续页绑定授权版本 | published_handles_recheck_policy_and_shared_assets 按发布顺序列出两版。打开第二版后旧版单记录续页仍为 first，附件按记录及槽位核对成功 | 本层通过 |
| 反向 | 跨项目、猜测 ID、旧授权无标题、计数或正文 | 同例切换数据集、设备、项目或取消图片许可，目录与读取拒绝。撤权后目录、打开、旧句柄、附件和续页均拒绝。published_rechecks_during_read_and_on_resume 在读取中撤权拒绝。offline_denials_are_indistinguishable 更改两个项目标识之一、撤销线程或图片时均退出 1，与未知版本错误完全一致，无 data | 本层通过 |

### LA09 BKP-02-01

| 方向 | 预期 | 实测与定位 | 判定 |
|---|---|---|---|
| 正向 | 派生索引损坏可降级 | degraded_index、corrupt_index_and_segment 分别删除和改坏消息索引，终端提示降级，JSON 段号 [0] 和 first，均退出 0 | 本层通过 |
| 反向 | 必需段或附件损坏拒读，不修复 | 同例再删除或改坏必需段，退出 1，结果与未知版本相同。published_rechecks_during_read_and_on_resume 改坏首页附件后，目录、正文、附件和下一页均拒绝。各故障读前后文件一致 | 本层通过 |

### 写入与独立读回

| 操作 | 回执 | 独立读回 | 副作用 |
|---|---|---|---|
| 两次合成 `backup --project sync --json` | 均退出 0，不同 snapshotId，各遮盖 1 处 | 来源移除后另启进程执行 `thread read a --snapshot <id>` 及 JSON 形式，结果见上 | 每版立即重复备份均 changed=false，文件相同。断源读取前后文件相同 |
| Core 两次 publish | 分别取得版本引用 | 重开 Local，目录与两个回执逐一一致 | 撤权测试前后设备与归档文件相同 |

### 限制与复验

仅验证预置许可、协作锁和合成样本。正式配置与快照接入后需复验。未覆盖 RPC 主测、真实宿主、用户与模型独立授权、加密解锁、完整性恢复与基线推进，三项正式验收仍受阻。

## 7. 2026-12-25 LA09 终端回答复验

[QRY-01-02](../READINESS-QUERY.md#old-qry-01-02) / TEST-26，Linux x86_64 CLI 补证。基于 26a4d7abcfd5cff862e9c52b75313990a7dec433，仅改 [archive.rs](../../../crates/macaron-cli/tests/archive.rs) 测试，最终 Git blob 为 ed5dc273a27b6c2cb6ea93812f2def4c262d5e5e。沿用[第 6 轮](#6-2026-12-25-la09-linux-离线读取)的工具链、临时 CODEX_HOME、合成来源、Local 隔离和并行度 2。第 6 轮标题包含答案，单凭旧断言无法确认终端回答正文，改以本轮为准。

| 方向 | 预期 | 实测 | 判定 |
|---|---|---|---|
| 反向 | 漏打回答必须使 offline_versions 失败 | 临时从终端 stdout 断言输入中过滤含 agentMessage 的行，保留 JSON 入口。根目录两次运行 `unshare -Urn pnpm run test:rust --test archive offline_versions`。旧版 1 项误通过。新样本和断言下 1 项预期失败，退出 101，实际 []，预期 ["first"] | 复现并检出漏答，已撤除过滤 |
| 正向 | 两版标题独立，终端各有且仅有一条对应回答 | 预置 history-blue 和 history-gold，逐行解析终端事件，筛选 item.type 为 agentMessage 的 item.text，分别得到 ["first"] 和 ["second"]。标题行和 JSON 入口分别核对通过 | 本层通过 |

两次合成备份各退出 0、遮盖 1 处，版本 ID 不同，各自重试 changed=false。删除合成程序、来源目录和比较密钥，另启进程按 ID 执行 `thread read a --snapshot <id>` 及 JSON 形式，读回如上，轮次、工具、附件和遮盖对照同第 6 轮，读取前后文件名和字节一致。

撤除注入后，根目录 `pnpm check:rust`、`pnpm build:rust`、`unshare -Urn pnpm run test:rust --test archive --test backup` 和 `pnpm run test:rust` 均退出 0。断网 CLI 8、Core 15 项通过，工作区共 141 项通过，含专项，失败 0。App Server 库、CLI 库与二进制单元目标和三包文档测试各 0 项。其余 CLI 样本标题改为 history-default，拒绝响应不含该标题。[QRY-04-01](#la09-qry-04-01) 和 [BKP-02-01](#la09-bkp-02-01) 正反断言复跑通过。仍缺正式配置、真实宿主、解锁和 RPC 主测，正式验收受阻。

## 8. 2026-12-25 LA09 目录读取复验

基于 3aaa9be，最终 crates Git 树 `696b5bff793c2accf0438ceb46687cd848bc7997`。沿用[第 6 轮](#6-2026-12-25-la09-linux-离线读取)的 Linux x86_64、工具链、隔离和并行度 2，CLI 样本沿用[第 7 轮](#7-2026-12-25-la09-终端回答复验)。新增 [published_list_reads_catalog_once_and_rechecks_head](../../../crates/macaron-core/tests/backup.rs)，在 Local 适配器外记录 get 的键和 read_ref 的结果，按发布引用所指的键统计完整目录读取次数。

| 场景 | 预期 | 实测与判定 |
|---|---|---|
| QRY-01-02 正向 | 每次列举读取一次完整目录，发布顺序不变 | 合成 reply-0 至 reply-4 逐版发布。每次用独立 Local 读回，1 至 5 版均按回执顺序返回，完整目录各读 1 次，发布引用各读 2 次且前后一致。断源终端及 JSON 两版对照同第 7 轮，通过 |
| QRY-04-01 反向 | 授权或发布引用变化时不返回部分目录 | 读取目录及首个清单后撤权，返回 Denied，对象读取止于 2 次。另一次列举中发布 next，返回 Denied，重开独立读回共 6 版。跨项目与旧句柄拒绝同[第 6 轮](#la09-qry-04-01)，通过 |
| BKP-02-01 正反 | 保留降级和拒读 | [索引、段与附件断言](#la09-bkp-02-01)复跑通过，损坏附件时列举仍拒绝。原故障样本与 CLI 离线读取前后文件对照一致 |

根目录执行 `unshare -Urn pnpm run test:rust --test backup published_list`，旧实现首版实际 4 次，预期 1 次，1 项失败，退出 101。修复后同命令 1 项通过。补入列举中撤权断言后执行 `pnpm check:rust`、`pnpm build:rust`、`unshare -Urn pnpm run test:rust --test archive --test backup`、`pnpm run test:rust` 均退出 0。断网 CLI 8、Core 16 项通过，工作区共 142 项通过，含专项，失败 0，零测试目标同第 6 轮共 6 个。只测目录读取次数，正文和附件仍逐版校验。正式配置、RPC、真实宿主、解锁和恢复缺口不变，正式验收仍受阻。

## 9. 2026-12-25 LA09 终端字段复验

[QRY-01-02](../READINESS-QUERY.md#old-qry-01-02) / TEST-26，Linux x86_64 CLI 补证。基于 ce355bc4e2112fc34b69e03e87533317188507a8，仅调整 [offline_versions](../../../crates/macaron-cli/tests/archive.rs)，最终测试文件 Git blob 为 `2085cdf2f476bb1cc569c28fa66f77e8b4e51110`。沿用[第 6 轮](#6-2026-12-25-la09-linux-离线读取)隔离与工具链、[第 7 轮](#7-2026-12-25-la09-终端回答复验)两版标题和回答。第 6 至 8 轮终端仅检查轮次、配对和附件标签，这些字段与操作结果的终端值以本轮为准。

| 方向 | 预期 | 实测与判定 |
|---|---|---|
| 正向 | 终端和 JSON 分别与合成输入一致 | 两次备份各退出 0、遮盖 1 处，版本不同，重试 changed=false。移除合成程序、来源和比较密钥后，分别启动独立进程按 ID 读回，两种格式均退出 0。逐行解析终端标签后的 JSON 和三条事件，两版各有一轮 t，状态 completed，配对 [1,1]，位置 1 的 commandExecution 输出 sample。遮盖问题、标题和回答符合第 7 轮，文件名与内容读前读后相同。本层通过 |
| 正向 | 每版仅一条终端附件引用，指向预置 PNG | 两版均为线程 a、轮次 t、条目 u、路径 /content/1/url、Inline、source_key 为空。长度 68 字节，SHA-256 与样本经 `base64 -d \| sha256sum` 独立计算的 `431ced6916a2a21a156e38701afe55bbd7f88969fbbfc56d7fe099d47f265460` 一致。本层通过 |
| 反向 | JSON 正确时仍能检出终端错误 | 仅在测试解析前逐次替换终端 stdout，将 completed 改为 wrong、[1,1] 改为 [0,1]、sample 改为 wrong、68 改为 69。四次各在对应断言失败 1 项，退出 101。全部撤除后文件摘要与注入前一致 |

根目录设独立临时 CODEX_HOME、CARGO_NET_OFFLINE=true、CARGO_BUILD_JOBS=2、RUST_TEST_THREADS=2。专项 `unshare -Urn pnpm run test:rust --test archive offline_versions` 初查用空数组对照已有附件，1 项预期失败，补全样本后两次各 1 项通过。以上四次注入使用同一命令。最终 `pnpm check:rust`、`pnpm build:rust`、`unshare -Urn pnpm run test:rust --test archive --test backup`、`pnpm run test:rust` 均通过。断网 CLI 8、Core 16 项通过。工作区含专项共 142 项通过、0 失败，owned_service 留给 TypeScript 生命周期测试，忽略 1 项，零测试目标同第 6 轮共 6 个。用例自动回收合成目录。生产代码未改，[第 8 轮](#8-2026-12-25-la09-目录读取复验)目录、授权与损坏断言复跑通过。未验证正式配置、真实宿主、RPC 主测和加密解锁，正式验收仍受阻。

## 10. 2026-12-25 LA09 主线复验

QRY-01-02 / TEST-26，沿用[第 9 轮](#9-2026-12-25-la09-终端字段复验)的 offline_versions。合入 875bec1 后断网、断源，独立进程读回两版标题、问答、轮次、工具结果和附件摘要均相符，错误 revision 拒绝，文件不变。Linux 本层通过。[构建与执行记录](BKP-02-VERIFICATION.md#12-2026-12-25-la09-必需段独立故障)共用同一轮。正式配置、真实宿主、RPC 和解锁仍待验证。

## 11. 2026-12-25 LA09 入口整合复验

QRY-01-02 / TEST-26，共用[构建、命令和计数](QRY-04-VERIFICATION.md#4-2026-12-25-la09-独立撤销线程授权)。合入 3534608 后按[第 9 轮](#9-2026-12-25-la09-终端字段复验)断网断源读回两版，终端和 JSON 的标题、问答、轮次、工具配对、结果和 PNG 引用与独立样本一致。错误 revision 拒读，文件不变。Linux 本层通过。原 CLI 线程撤权样本同时撤销图片许可，独立结论见本轮共用记录。仍缺正式配置、真实宿主、RPC 和解锁验证。

## 12. 2026-12-25 LA09 配置整合

QRY-01-02 / TEST-26，按第 9 轮合成样本备份并移除来源、合成程序及比较密钥。独立进程断网按两版 ID 读回，终端与 JSON 的标题、问答、轮次、工具配对和结果、PNG 引用均符合预期。相同 revision 成功，错误 revision 拒读。读前后文件一致。Linux 本层通过，正式配置、解锁、真实宿主和 RPC 仍待验证。本轮共用[构建、隔离、命令和计数](QRY-04-VERIFICATION.md#5-2026-12-25-la09-配置隔离)。

## 13. 2026-12-25 LA10

### 版本与验证条件

QRY-01-02 / TEST-26，Linux x86_64 CLI 补证。基线 481e836ce48a87ce1667caf85dd866e38cb9011b，被测 crates 树 f8492cd7c9e31dea981b5df89429cc9978db236d。rustc 1.99.1、pnpm 12.15.0。生产 280、测试 221 行非空新增或修改。复用[归档样本](../../../crates/macaron-cli/tests/archive.rs)，每例重建并回收私有 HOME、隔离 CODEX_HOME 和真实明文 Local，单项目 sync。合成 stdio App Server 两轮扫描，默认遮盖、授权内嵌 PNG。回执 ID 和预置回答组成独立对照表，查询只用列表返回值。

### 执行与复跑

根目录设临时 CODEX_HOME、CARGO_BUILD_JOBS=2、RUST_TEST_THREADS=2。初版在 crates 执行 `cargo test --locked -p macaron-cli --test archive list`，2 通过、2 失败，退出 101。用例把 JSON 引号带入参数，正文取值漏掉 item 层。修正用例并让终端直接打印可传入的 ID，复跑 4 通过。补测混合目录及仅更新时间变化后，根目录 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust` 均退出 0。158 通过、0 失败，忽略 owned_service、official_projects。App Server 库、CLI 库与二进制、setup 和三组文档测试零用例，projects 仅有忽略项。设 CARGO_NET_OFFLINE=true 再执行 `unshare -Urn pnpm run test:rust --test archive --test backup`，archive 14、backup 20 全通过，含新增 5 项，不重复累计。

### 逐项实测与独立读回

| 断言与用例 | 预期及实测 | 判定 |
|---|---|---|
| QRY-01-02 navigate_offline_by_lists_only | first、second 各备份及重试退出 0，重试 ID 和文件字节不变。删除合成程序与来源目录，独立进程按重复项目参数列出 second、first 两版各一次。按标题子串列会话，核对终端导航与 JSON，逐项按返回引用打开，标题、遮盖和回答符合预置，查询前后文件一致 | 本层通过 |
| QRY-01-02 legacy_list_and_unchanged_retry | 在一次性样本移除两个时间字段后另封清单与目录，切换测试引用。无变化重试 changed=false、ID 不变，列表时间为 null，终端显示未知，旧版可打开，文件名及字节不变。发布 second 后带时间筛选只返回新版，旧版列入缺口 | 本层通过 |
| QRY-01-02 source_time_alone_does_not_publish | 仅把 RPC updatedAt 从 7 改为 8，再备份保留原 ID 和文件字节 | 本层通过 |

仅验证新程序读旧结构，未验证旧程序读新清单。未连接真实宿主、正式配置、加密解锁或查询 RPC，产品验收受阻。

## 14. 2026-12-25 LA10 列表复验

QRY-01-02 / TEST-26。基于 9b272c0，被测 crates 树 ea828726f0a0842d0e15f55896d452e7871a8061。Linux x86_64、rustc 1.99.1、pnpm 12.15.0。沿用[第 13 轮](#13-2026-12-25-la10)隔离、样本和预期，在 Core 执行筛选和分页，使用[分线程回答](../../../crates/macaron-cli/tests/archive/listing.rs)核对引用。相对 481e836 非空生产 359 行、测试 241 行，测试多 6 行用于区分回答及核对部分结果，合计 600 行。

根目录设临时 CODEX_HOME、CARGO_NET_OFFLINE=true、构建和测试并行度 2。依次执行 pnpm check:rust、pnpm build:rust、pnpm run test:rust、unshare -Urn pnpm run test:rust --test archive --test backup，均退出 0。工作区 158 通过、0 失败，忽略项和零测试目标同第 13 轮。断网复跑 archive 14、backup 20 全通过，不重复累计。

断源后独立进程从列表依次打开 second、first 各一次，回答与预置一致，查询前后文件不变。旧结构时间未知，仍可打开，混合时间条件只返回已知命中并报告缺口。仅来源时间变化时 ID 和文件不变。仅 Linux 明文 CLI 补证通过，正式配置、真实宿主、解锁、RPC 与旧程序读新结构未验。

## 15. 2026-12-25 LA10 主线整合

QRY-01-02 / TEST-26。5c3a76d 整合 e60abf80b2bcd2eb028f166b3923bc203c707b42，被测 crates 树 8bbb459fff8840373cab939bf839b0467c48b995。沿用[第 14 轮](#14-2026-12-25-la10-列表复验)环境、隔离样本、预期和四条命令，均退出 0。158 通过，0 失败，忽略 owned_service 和 official_projects。App Server 库、CLI 库和二进制、setup 和三组文档测试零用例，projects 仅忽略。断网复跑 archive 14、backup 20 全通过。断源后只用列表引用逐一打开 second、first，无重复，文件不变。旧版可读，时间未知时带条件报告缺口，未改内容重试复用原版。Linux CLI 子集符合预期，正式验收缺口不变。

## 16. 2026-12-25 LA10 导航与时间范围

QRY-01-02 / TEST-26。基于 6562826b3655439c40d720cccc8f379db21628f2，被测 crates 树 77b7168995ea08b852d864a006b503fbcdc12a99。Linux x86_64，rustc 和 Cargo 1.99.1，Node.js 22.23.2，pnpm 12.15.0。沿用[第 15 轮](#15-2026-12-25-la10-主线整合)单项目明文 Local、默认遮盖、临时 HOME 与合成 RPC 来源，新增三个易与选项混淆的 ID。每次复跑重建样本和存储。

根目录设置独立临时 CODEX_HOME、CARGO_BUILD_JOBS=2、RUST_TEST_THREADS=2，依次运行 pnpm check:rust、pnpm build:rust、pnpm run test:rust，均退出 0。工作区 160 通过、0 失败，parent 和 projects 各忽略 1 项，projects 无实跑。App Server 库、CLI 库和二进制、setup、三组文档测试零用例。另设 CARGO_NET_OFFLINE=true，执行 `unshare -Urn pnpm run test:rust --test archive --test backup --test args`，退出 0，分别 15、20、4 项通过，无失败或忽略，不重复累计。

| 断言 | 预期与实测 | 判定 |
|---|---|---|
| [navigate_offline_by_lists_only](../../../crates/macaron-cli/tests/archive.rs) | 发布两版后移除合成来源，独立进程只用列表引用按 second、first 各读一次，回答一致，查询前后文件不变 | 本层通过 |
| [open_dash_prefixed_ids](../../../crates/macaron-cli/tests/archive/listing.rs) | 备份退出 0，断源后按预置顺序列出 `--`、`--json`、`-a`。逐条执行终端给出的读取命令，显示对应会话。用 JSON 三个标识另起进程读取，ID 及 reply- 加原 ID 的回答全部匹配 | 本层通过 |
| [thread_read_separator](../../../crates/macaron-cli/tests/args.rs) | 分隔符后单个 ID 可用，缺 ID、多余参数、缺选项值等六种非法形式均拒绝 | 本层通过 |

旧版未知时间与未变内容复用回归通过。仅 Linux CLI 补证，正式配置、真实宿主、授权解锁、RPC 主测及旧程序读新清单未验。

相对 e60abf80b2bcd2eb028f166b3923bc203c707b42，按 Git 差异中 Rust 非空新增行统计，生产 384/365（超 19），测试 302/235（超 67），合计 686/600（超 86）。本轮补充特殊 ID 的解析和导航、按时间限定不可读缺口及对应断源读回与反向用例。

## 17. 2026-12-25 LA10 会话时间复验

QRY-01-02 / TEST-26，Linux x86_64 CLI 补证。基线 `e60abf80b2bcd2eb028f166b3923bc203c707b42`，被测提交 `f1f9088f9ea5ec54c3279d73819b1cdd3ba11f17`。rustc 1.99.1、pnpm 12.15.0。沿用[第 16 轮](#16-2026-12-25-la10-导航与时间范围)隔离样本与独立预期，增加[会话时间和图片许可对照](ENT-02-VERIFICATION.md#17-2026-12-25-la10-会话时间复验)。每例重建单项目明文 Local 及合成 stdio RPC 来源，默认遮盖。

根目录设置临时 CODEX_HOME、CARGO_BUILD_JOBS=2、RUST_TEST_THREADS=2。依次执行 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust`，均退出 0。160 通过、0 失败、2 忽略。8 个目标零执行，忽略项与零执行目标同第 16 轮。另用独立临时 CODEX_HOME、相同并行度及 CARGO_NET_OFFLINE=true 执行 `unshare -Urn pnpm run test:rust --test archive --test backup --test args`，退出 0。archive 15、backup 20、args 4 全通过，不重复累计。

| 断言 | 预期与独立读回 | 判定 |
|---|---|---|
| QRY-01-02 列表导航 | [两版样本](../../../crates/macaron-cli/tests/archive.rs)发布和重试成功，删除来源和合成程序后，仅用列表返回值按 second、first 各打开一次，回答与预置相符，查询前后文件字节一致。短横线开头的三个 ID 按第 16 轮逐条通过终端和 JSON 读回 | 本层通过 |
| QRY-01-02 兼容及复用 | 旧清单时间为 null，仍能打开。带时间条件时仅返回已知命中并报告 unknownTime。旧版未改内容重试及仅来源更新时间由 7 改为 8 均复用原 ID，文件不变 | 本层通过 |

未验旧程序读新清单、真实宿主、正式配置、授权解锁及查询 RPC，产品验收受阻。相对上述基线，按 Git 差异的 Rust 非空新增行统计，生产 394/365、测试 313/235，合计 707/600，超 107 行。较第 16 轮增加生产 10 行、测试 11 行，用于会话时间范围判断和反例。

## 18. 2026-12-25 LA10 整合与排序

QRY-01-02 / TEST-26，Linux x86_64 CLI 补证。将主线 `866f4078bf0621524e9f5d0e888a57cbf1452a6d` 合入 `e16a73e8438a5a5255cfc5468d682bec793abdca`，补不同更新时间样本，被测 crates 树 `ccc4c0999fbd8afaabad51c904df90af956393c6`。rustc 1.99.1、pnpm 12.15.0。每例按[第 17 轮](#17-2026-12-25-la10-会话时间复验)重建单项目明文 Local、预置授权和合成 stdio RPC 来源，默认遮盖。各组独立临时 CODEX_HOME，CARGO_BUILD_JOBS=2、RUST_TEST_THREADS=2。

- crates/ 下 `cargo test --locked -p macaron-cli --test archive listing::threads_sort_by_update_before_id_across_pages -- --exact` 通过 1 项。
- 根目录依次执行 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust`，均退出 0。167 通过、0 失败，忽略 owned_service 和 official_projects。9 个目标零执行，包括仅有忽略项的 projects、App Server 库及其 macOS local、CLI 库和二进制、setup、三组文档测试。
- 根目录增设 CARGO_NET_OFFLINE=true，执行 `unshare -Urn pnpm run test:rust --test archive --test backup --test args --test capture --test projects`，退出 0。archive 18、backup 20、args 4、capture 9 全通过，projects 仅忽略 1 项。复跑不重复累计。

| 断言 | 独立预期与实测 | 判定 |
|---|---|---|
| QRY-01-02 离线导航 | [合成两版](../../../crates/macaron-cli/tests/archive.rs)发布后移除来源和程序，仅用列表引用分别打开 second、first，回答及顺序与预置一致，文件字节不变。以短横线开头的三个 ID 均可从终端及 JSON 打开 | 本层通过 |
| QRY-01-02 兼容和复用 | 旧清单时间为 null，按时间筛选报告 unknownTime，原版仍可打开。旧版未改内容或仅来源时间 7 变 8 时重试，快照 ID 与文件均不变 | 本层通过 |

[分页排序和授权复核](QRY-03-VERIFICATION.md#7-2026-12-25-la10-整合与排序)、[空仓库与损坏对照](ENT-02-VERIFICATION.md#18-2026-12-25-la10-整合与排序)共用本轮构建。未验 macOS 预览、真实宿主、旧程序读取新清单、正式授权解锁和查询 RPC，产品验收仍受阻。

相对 866f407，Git 差异中 Rust 非空新增行生产 416/365、测试 407/235，合计 823/600，超 223 行。较第 17 轮增加生产 22 行，用于区分未发布空仓库与损坏引用、核验目录后跳过无关项目历史。增加测试 94 行，其中 43 行覆盖空仓库、无关清单和缺失引用，51 行构造不同更新时间并跨页逐项读回。

## 19. 2026-12-25 LA10 时间过滤与分页

QRY-01-02 / TEST-26，Linux x86_64，rustc 1.99.1、pnpm 12.15.0。基于 `b0190e8525877f09f88fd26a398a8bee9c3debb6`，被测 crates 树 `d1d306d4f323248081b01d1ed9aecca91cf5d379`。沿用[第 18 轮](#18-2026-12-25-la10-整合与排序)合成 RPC、单项目明文 Local、预置授权与默认遮盖。临时 CODEX_HOME，各例独立存储，CARGO_BUILD_JOBS=2、RUST_TEST_THREADS=2、CARGO_NET_OFFLINE=true。

- crates/ 执行 `cargo test --locked --no-fail-fast --test backup --test archive -- legacy_list_and_unchanged_retry excluded_snapshots_read_only_catalog_and_manifests`。旧实现 2 项失败，每页限 1 仍返回 a、b 两个缺口，越界查询在两份清单间另读成员对象。修复后 2 项通过。随后补目录键断言、复用边界判断，以下为最终构建结果。
- 根目录 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust` 均退出 0。168 通过、0 失败，忽略 owned_service 和 official_projects。9 个目标零执行，包括 App Server 库与 macOS local、CLI 库与二进制、projects、setup 和三组文档测试。
- 根目录 `unshare -Urn pnpm run test:rust --test archive --test backup --test args --test capture --test projects` 退出 0。archive 18、backup 21、args 4、capture 9 通过，projects 仅忽略 1 项，不重复累计。

| 断言 | 预期与实测 | 判定 |
|---|---|---|
| [越界快照读取](../../../crates/macaron-core/tests/backup.rs) | 两次发布，按回执预取两份清单键作对照。下界为 9999-01-01 UTC，空页无续页。存储记录两次读取发布引用，get 依次仅为目录和两份清单，正文读取 0 次 | Core 通过 |
| [断源导航与兼容](../../../crates/macaron-cli/tests/archive.rs) | 删除来源和程序后按列表引用逐项打开 second、first，回答与预置一致。旧清单 a、b 去掉创建和更新时间，时间显示未知，重试复用原 ID，单读 a 成功，文件字节不变。仅来源时间变化也复用原版 | CLI 补证通过 |

共用[固定页与缺口](QRY-03-VERIFICATION.md#8-2026-12-25-la10-时间过滤与分页)和[退出状态](ENT-02-VERIFICATION.md#19-2026-12-25-la10-时间过滤与分页)。未验真实宿主、正式授权解锁、旧程序读新清单与查询 RPC，产品验收仍受阻。相对 `866f4078`，Git 差异 Rust 非空新增行生产 431/365、测试 472/235，合计 903/600，超 303 行。本轮净增生产 15 行、测试 65 行，覆盖时间缺口续页与对象读取对照。

## 20. 2026-12-25 LA10 终端状态与年份边界

QRY-01-02 / TEST-26。基于 `4b524c03ba9508f7ccfcaddf20e519aeaaf00564`，被测 crates 树 `37671bc3bceb170b743830e9b78bd57c823a2b52`。沿用[第 19 轮](#19-2026-12-25-la10-时间过滤与分页)的 Linux x86_64、合成 stdio RPC、默认遮盖、预置单项目明文 Local 和双并行隔离配置。rustc、Cargo 1.99.1，Node.js 22.23.2，pnpm 12.15.0。每例重建临时 HOME、CODEX_HOME 和存储。

- 在 crates/ 执行 `cargo test --locked --test archive`，旧实现加展示与来源时间断言，15 通过、3 失败。clean_backup 和 navigate_offline_by_lists_only 缺状态，threads_sort_by_update_before_id_across_pages 首项为越界的 a，预期为 e。
- 修复后根目录 `pnpm run check:rust`、`pnpm run build:rust`、`pnpm run test:rust` 均退出 0。补充创建时间毫秒边界后再次执行，结果一致。最终工作区 168 通过、0 失败，忽略 owned_service 和 official_projects，零执行目标 9 个，同第 19 轮。
- 两次均以 `unshare -Urn pnpm run test:rust --test archive --test backup --test args --test capture --test projects` 断网复跑，退出 0。archive 18、backup 21、args 4、capture 9 通过，projects 忽略 1 项、零执行。合计 52 通过、0 失败，不重复计数。

[CLI 独立读回](../../../crates/macaron-cli/tests/archive.rs)符合预期。按发布回执逆序核对，断源后从列表打开 second、first，终端设备与 JSON device、版本 sources 一致，两版均为已遮盖、完整性未知，complete 为 null，干净样本显示未遮盖。逐版回答一致，查询前后文件字节不变。旧清单缺时间、创建时间为 -62167219200001 或 253402300800000 毫秒三组均显示时间未知，重试复用原 ID，固定读取成功。仅来源更新时间变化仍复用原版。

共用[分页](QRY-03-VERIFICATION.md#9-2026-12-25-la10-终端状态与年份边界)和[退出状态](ENT-02-VERIFICATION.md#20-2026-12-25-la10-终端状态与年份边界)。仅调整读侧，未变更清单格式、比较输入和 LA09 逐次授权。未验真实宿主、旧程序读取新清单、正式授权解锁和查询 RPC，产品验收受阻。相对 `866f4078`，Git 差异 Rust 非空新增行生产 444/365、测试 510/235，合计 954/600，超 354 行。比第 19 轮净增生产 13 行、测试 38 行。

## 21. 2026-12-25 LA11

QRY-01-02 / TEST-26，沿用第 12 轮的两版对照。预置 Local 备份后移除合成来源，独立终端和 JSON 读回问答、工具及图片引用，未输出样本图片原文。撤销图片许可后续读拒绝，文件不变。仍缺正式配置、真实授权解锁、宿主与 RPC。共用[构建、复跑命令、计数与断言](QRY-03-VERIFICATION.md#逐项实测)。

## 22. 2026-12-25 LA11 整合复验

QRY-01-02 / TEST-26，断网断源后逐轮读回，命令分段拼接与不含工作目录的独立预期一致。附件仅见引用，撤权后拒读。本层通过，正式配置和 RPC 待接入。见[构建与命令](QRY-03-VERIFICATION.md#11-2026-12-25-la11-整合复验)及[独立读回](QRY-03-VERIFICATION.md#整合断言与独立读回)。

## 23. 2026-12-25 LA11 导航复验

QRY-01-02 / TEST-26，断网断源后读回两版。普通标记文本可读，工具附件仅显示引用，残留数据 URL 和撤权续页均拒绝。Linux 预置 Local 本层通过，正式配置和 RPC 待接入。见[构建与命令](QRY-03-VERIFICATION.md#12-2026-12-25-la11-导航复验)及[独立读回](QRY-03-VERIFICATION.md#导航断言与独立读回)。

## 24. 2026-12-25 LA11 主线返修复验

QRY-01-02 / TEST-26，Linux 预置 Local 断网断源后两版问答、工具及图片引用读回通过。拼接消息和元数据六组残留载荷均拒读，撤权后旧页拒读，文件不变。正式配置、解锁、宿主与 RPC 仍待验证。见[构建与计数](QRY-03-VERIFICATION.md#13-2026-12-25-la11-主线返修复验)和[独立读回](QRY-03-VERIFICATION.md#返修断言与独立读回)。

## 25. 2026-12-25 LA11 投影返修复验

QRY-01-02 / TEST-26，前版两例错误放行，返修后 14 组残留载荷在三个入口均拒读。 见[第 14 轮构建、命令和断言](QRY-03-VERIFICATION.md#14-2026-12-25-la11-投影返修复验)。仅 Linux 预置 Local 本层通过，正式验收受阻。

## 26. 2026-12-25 LA11 文本边界复验

QRY-01-02 / TEST-26，普通说明在整版、轮次和条目中可读，18 组残留载荷样本（含重复字段）均拒读，断源后两版问答、工具和图片引用读回通过。 仅 Linux 预置 Local 合成样本通过，正式联调仍受阻。见[第 15 轮构建及计数](QRY-03-VERIFICATION.md#15-2026-12-25-la11-文本边界复验)和[独立读回](QRY-03-VERIFICATION.md#文本边界断言与独立读回)。

## 27. 2026-12-25 LA11 跨块复验

QRY-01-02 / TEST-26，Linux 预置明文 Local 合成样本断网断源读回两版问答、工具和图片引用。三个入口保留分离说明，拒绝含跨块无媒体类型载荷在内的 24 组残留样本。正式 RPC 和真实宿主仍受阻。见[第 16 轮被测树与计数](QRY-03-VERIFICATION.md#16-2026-12-25-la11-跨块复验)及[独立读回](QRY-03-VERIFICATION.md#跨块断言与独立读回)。

## 28. 2026-12-25 LA11 协议解析复验

QRY-01-02 / TEST-26，Linux 预置明文 Local 断源断网读回两版问答、工具与图片引用。三个 CLI 子命令保留普通 MIME 说明，拒读引号内含分号的载荷。共享投影与分页拒绝 33 组合成样本，文件未变。正式 RPC 和真实宿主仍受阻。见[第 17 轮被测树与计数](QRY-03-VERIFICATION.md#17-2026-12-25-la11-协议解析复验)及[独立读回](QRY-03-VERIFICATION.md#协议解析断言与独立读回)。

## 29. 2026-12-25 LA11 列表与阅读复验

QRY-01-02 / TEST-26，Linux 预置单项目明文 Local 断源断网，独立 CLI 读回问答、工具与图片引用。未配对引号后转义协议及仅子类型分散的载荷由错误放行改为三入口拒读，普通 MIME 说明保留。共用[第 18 轮版本、失败与复跑](QRY-03-VERIFICATION.md#18-2026-12-25-la11-列表与阅读复验)和[独立读回](QRY-03-VERIFICATION.md#列表与阅读断言及独立读回)。仅 CLI 补证通过，正式配置、解锁、宿主及 RPC 待验。

## 30. 2026-12-25 LA11 命令与媒体复验

QRY-01-02 / TEST-26，Linux 预置单项目明文 Local 默认遮盖，实测 crates 树 `73c85a5b29abf8979f925eebb87642c7249dfb7c`。断源读回四类命令操作、问答和图片引用，路径元数据不展示，组合空白载荷拒读。CLI 子集通过，正式验收仍受阻。环境、失败与复跑、独立读回及限制见[第 19 轮对应断言](QRY-03-VERIFICATION.md#命令投影与组合边界)。

## 31. 2026-12-25 LA11 媒体边界复验

QRY-01-02 / TEST-26，Linux 单项目明文 Local 默认遮盖，实测 crates 树 `f1ed969efe0a7621e0cc0d37d42e8cde00716366`。断源后三入口均可读回大小写和多词说明，拒绝含前导空格及分散名称的残留载荷。问答、命令和图片引用读回通过，存储不变。CLI 子集通过，正式验收受阻。环境、失败对照、复跑与限制见[第 20 轮断言](QRY-03-VERIFICATION.md#说明文字与残留载荷)。

## 32. 2026-12-25 LA11 参数空白复验

QRY-01-02 / TEST-26，Linux 预置单项目明文 Local 默认遮盖，实测 crates 树 `948902576ce7dfdfbe16d5edeca799be66116633`。断源后三入口对含 U+3000 的同一未加引号参数，空尾可读，带载荷拒读。两版问答、四类命令和图片引用读回通过，文件不变。CLI 子集通过，正式验收受阻。环境、复现、命令和限制见[第 21 轮](QRY-03-VERIFICATION.md#21-2026-12-25-la11-参数空白复验)。

## 33. 2026-12-25 LA11 引号转义复验

QRY-01-02 / TEST-26，Linux 预置单项目明文 Local 默认遮盖，实测 crates 树 `452db5c244ef4ef58e7987c1abb9e431343cedd6`。断源后 read、turns、items 对双引号参数末尾转义的 TAB、CR、LF 均拒绝带载荷样本，空尾按 JSON 转义显示。两版问答、命令和图片引用读回通过，文件不变。CLI 子集通过，正式验收受阻。环境、失败对照和复跑见[第 22 轮](QRY-03-VERIFICATION.md#22-2026-12-25-la11-引号转义复验)。

## 34. 2026-12-25 正式配置断源读回

QRY-01-02 / TEST-26。终端与 JSON 按列表返回值断源读回旧版、新版、旧版。两版分别 1、2 轮，核对回答次数、问句标记、工具配对与结果、附件摘要和遮盖。 本轮限 macOS 明文 Local 单项目 CLI，整项仍受阻。补历史 RPC、加密解锁、默认跳过和显式恢复。

### 构建与独立对照

被测提交 `fde35c49e17b6b74d4bc5f15c303c3475e7a5d3c`，契约 1162b6f。macOS 26.5.1 arm64、Rust 1.99.1、pnpm 12.15.0、官方 Codex CLI 0.180.0 原生程序。使用实验接口和 stdio。测试使用独立临时 HOME、CODEX_HOME、两个项目根和明文目标。官方宿主负责建立与采集会话，模型响应由本机回环服务模拟，无真实用户会话或外部模型请求。

1. 从根目录导出 `CARGO_TARGET_DIR="$PWD/crates/target/qry01"` 和指向官方原生程序的 LA03_CODEX，在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- bind_local offline::two_versions --ignored --nocapture --test-threads=1`。两项通过，失败 0，另有独立 Core 读回子测试 1 项通过。复跑见[正式双版本用例](../../../crates/macaron-cli/tests/projects/offline.rs)和[仅备份及重放](../../../crates/macaron-cli/tests/projects/publication.rs)。
2. project/create、thread/start、turn/start 创建同名项目与不同内容。预定两个问题标记、固定回答、无副作用命令、内嵌 PNG 和合成敏感字段。备份前用 thread/read 取得命令与结果对照，独立解码 PNG 计算长度和 SHA-256。setup、project bind 后通过 backup 的两个问题分别确认。第一次发布后用 snapshot list、thread list、thread turns 和 thread items 取首段，追加第二轮后再发布。
3. 关闭宿主，移走来源和 A 根目录，清空子进程 PATH，以 sandbox-exec 禁网、禁读来源和禁写目标。逐个新进程续页和整读。快照共 2 个，每版 1 条会话，工具配对位置和输出、附件引用摘要相符。无 B 标记、原始图片或合成敏感值。来源目录未重建，目标全量文件名、字节及发布引用与断源前一致。来源不可达且无可用宿主命令，未单独捕获系统调用计数。
4. 仅操作隔离样本。设备负例修改配置中的设备标识，过期负例仅回拨未授权待答复时间并重算校验摘要。冲突文件复制自正式配置，不预置读取权。还原目录及必需段后新进程读回成功。测试退出删除临时样本。其余断言与限制见[QRY-03-01](QRY-03-VERIFICATION.md#23-2026-12-25-正式配置断源读回)、[QRY-04-01](QRY-04-VERIFICATION.md#8-2026-12-25-正式配置断源读回)、[BKP-01-01](BKP-01-VERIFICATION.md#29-2026-12-25-正式配置断源读回)、[BKP-02-01](BKP-02-VERIFICATION.md#28-2026-12-25-正式配置断源读回)、[ENT-02-03](ENT-02-VERIFICATION.md#34-2026-12-25-正式配置断源读回)、[ENT-03-01](ENT-03-VERIFICATION.md#18-2026-12-25-正式配置断源读回)。

### 失败与复验

默认缓存筛选 synthetic_local 首次运行 0 项。换新构建目录后修正缺失导入、旧测试调用参数和空线程范围导致的目录拒绝。官方宿主首轮整读拒绝，限定处理数值时间字段后通过。工具样本首次未产生命令记录，切换宿主支持的 exec_command 后核实原生操作和结果。上述失败不计入通过数。

根目录 `pnpm run ci` 通过，涵盖仓库、Rust 与 TypeScript 检查、构建和测试。Rust 按测试进程汇总 208 通过、0 失败、6 忽略，6 个零测试结果不作业务证明。TypeScript 31 通过、0 失败、1 跳过（Chromium）。默认忽略的实机用例另行执行，未以编译成功替代。无跨机、加密、模型转交、Sync App Server 历史 RPC 或其他入口的验收结论。

## 35. 2026-12-25 联合确认与断源复验

QRY-01-02。独立观测宿主启动和请求增量均为 0。沿用[上轮环境、样本与命令](#34-2026-12-25-正式配置断源读回)。被测构建为 e9e7da15c4f7c1929ddf976282759f1e73b01fa2 加 formal.rs（Git blob 1f63ac1fe27fe9797940518ba898c6b6380d4303）与 tests/projects/offline.rs（14ce2507220fd3f6180fa3866cb6d376bef8b406）。

首轮自审发现终端先提示 grant 时按顺序提交被拒，原用例仅测 mask 在前。现支持两个顺序。按终端解析出的答复顺序重放到首次确认，发布并取得阅读许可。原先的历史文本和来源缺失检查不足以单独证明未执行、未调用。复验在隔离目录正向执行独立一行的绝对路径 touch 探针，确认文件生成后删除，再将指令作为问题保存。断源阅读结束后文件未重建。

保留空 PATH 禁网读回，再增加禁网观测轮。真实来源保持移走，临时命令只记录启动与首帧计数，不存请求。project list 对照退出 1，计数各 1。快照列表、会话列表、三次正文、轮次和条目共 7 次读取均退出 0，计数仍各 1。读前后目标文件及发布引用相同。复跑官方宿主两项及独立子测试均通过。pnpm run ci 通过，Rust 208 通过、6 忽略、6 个零测试结果，TypeScript 沿用同轮脚本，未改 TypeScript。范围与缺口不变。

## 36. 2026-12-25 Local RPC v1

QRY-01-02 / TEST-26。断源列出两版，每版仅含授权会话，正文和图片摘要与样本一致。 [同轮构建、复跑、失败与独立读回](BKP-01-VERIFICATION.md#31-2026-12-25-local-rpc-v1)，见[逐项断言](BKP-01-VERIFICATION.md#rpc-逐项断言)中的 QRY-01-02。仅限 macOS 明文单项目，整项仍缺加密解锁、默认跳过和显式恢复。

## 37. 2026-12-25 RPC 许可隔离

QRY-01-02。按[许可隔离复验](BKP-01-VERIFICATION.md#32-2026-12-25-rpc-许可隔离)重跑本机数据会话，覆盖[本场景原断言](BKP-01-VERIFICATION.md#rpc-逐项断言)。macOS 正式 Local 子集通过，沿用前轮范围限制。

## 38. 2026-12-25 续页范围复验

QRY-01-02。[续页范围复验](QRY-03-VERIFICATION.md#27-2026-12-25-续页范围复验)同轮重跑本场景，含[原断言](BKP-01-VERIFICATION.md#rpc-逐项断言)及[许可隔离](BKP-01-VERIFICATION.md#32-2026-12-25-rpc-许可隔离)。同机子集通过，整项范围与缺口不变。

## LV01 macOS 2026-12-25

QRY-01-02，冻结提交 `3fd05e59595016537ce5b7090a44e6a397356085`。本机明文 Local 子集实测，双平台判定受阻，[Linux 同版正式入口不可用](#lv01-linux-2026-12-25)。各次运行独立建样，未把不同运行的 ID 当作同一批次。

### 候选与操作

macOS 26.5.1 arm64，pnpm 12.15.0，rustc 1.99.1。用 shasum -a 256 核对 macaron-0.1.0-dev-darwin-arm64.tar.gz 为 `b9e204b4c01d877da5e1cbc9acfccafe23fc01ddfcacdda75c0c2a9917d0accb`。tar xzf 独立解出 version.json 和 Mach-O arm64 macaron，版本 0.1.0-dev，后者摘要 `b4f658da43aa9f684193eec557a9aafcc2b5e18695b11aee9178307434cb8f85`。ENT_BIN、LA12_CLI 均指向解包程序，LA03_CODEX 指向官方 0.180.0 原生程序，摘要 `80203a1d83c9e8ec14ae4089f33adc3cd0d9df1007498cb129f14b2fe811316c`。业务服务由同提交 Rust 测试链接，非包内独立 server 命令。

手动探测中 /tmp 及其规范路径下的目标拒绝初始化。改用用户目录下独立 0700 空目标，setup --storage local --path <目标> --encrypted false 首次退出 1，追加 --confirm <确认号>=save 后成功，另起 setup --json 的设备、仓库相同，绑定为空。npm 包装入口下 project list 受限，PATH 指向原生程序后空列表成功。仅判定原生入口。

在 crates/ 设置隔离 CODEX_HOME，执行以下专项，均退出 0。产品使用单独的临时 HOME、CODEX_HOME、根目录和 Local。来源由官方 stdio project/create、thread/start、turn/start 创建，模型使用回环合成响应。两同名项目不同根，预设两轮问题标记、固定答复、工具输出、风险字段和内嵌 PNG。发布前以 thread/read 对照工具和答案，独立解码图片核摘要。

- `cargo test --locked -p macaron-cli --test projects -- data_rpc::independent --ignored --nocapture --test-threads=1`，1 通过，6 过滤。[独立 TCP 客户端](../../../crates/macaron-cli/tests/projects/data_rpc.rs) 发出 86 帧，含拒绝和丢回执，不含 CLI 与宿主流量。旧版 155799ea-9048-4d5f-851b-e4a510318ef4，新版 385555bc-437e-4252-8e97-57525908f22e。
- `cargo test --locked -p macaron-cli --test projects -- offline:: official_projects --ignored --nocapture --test-threads=1`，3 通过，4 过滤。[断源验证](../../../crates/macaron-cli/tests/projects/offline.rs)和[项目入口](../../../crates/macaron-cli/tests/projects.rs)。
- `cargo test --locked -p macaron-app-server --test local -- official --ignored`，1 通过，1 过滤。[配置 RPC 与 CLI 读回](../../../crates/macaron-app-server/tests/local.rs)。
- `cargo test --locked -p macaron-core --test capture --test versions_a`，11 加 1 通过，均为 Core 补证。
- 仓库外 LV01 临时 Rust 用例 tests/projects/offline.rs，摘要 `21e21b7f1ab451666cc2f556d95cbade0e0c33bd5b8ad0f2b4784c25aa6131fe`。沿用上述断源用例，把首次联合确认改为仅提交 mask，断言 published=true、拒读，再用独立 --offline-read grant 预览并确认，继续原两版全程。执行 `cargo test --offline --manifest-path <临时目录>/Cargo.toml --test check -- offline::two_versions --ignored`，1 通过、1 过滤。

第二轮仓库外 tests/projects/data_rpc.rs 摘要 e8e6d02c325bce1c75f860854c000bea9f2ecc10f6aa5263a24d5a93444ddcfa。在原独立客户端查批次取得新版后增加一次 Backup 和上述无变化三项断言。临时工程链接冻结提交的 macaron-app-server 与 Core，执行 `cargo test --offline --manifest-path <临时目录>/Cargo.toml --test check -- data_rpc::independent --ignored --nocapture`，1 通过、2 过滤，87 帧。旧版 a0b447a5-5684-459d-b077-96a1c6c5fe55，新版 6c7640f0-8d39-4896-811b-a34567bb8247。

### LV01 断言

- ENT-01-03 独立解包后在清空环境的子进程运行帮助和业务命令。
- ENT-02-03 机器结果从 stdout 解析，终端待确认写 stderr，非法参数退出 2。
- ENT-02-04 无人值守未代答，退出 1，未发布，目标字节不变。
- CFG-01-02 空目标经确认初始化，配置 RPC 错误目标拒绝，CLI 重读无变化。
- DEV-01-03 新进程和绑定前后设备与仓库标识一致。
- ENT-03-01 仅保存时拒读，单独授权后跨进程可读，撤权后旧游标失效。回拨未授权待答时间模拟过期，答复失败。CLI 授权未开放 RPC。
- BND-01-03 同名项目依根与原生 ID 区分，只有所选根写入绑定。
- PRJ-01-01 两版各一条 A 会话，第二轮只在新版。
- PRJ-02-01 Core local_scope_before_body 对同路径空归属及错误归属拒绝，未推入 Default。
- PRJ-03-02 Core 移动或撤权停止后续正文请求，断源移走根后两版仍在。未模拟真实跨项目迁移后的删除传播。
- SEL-01-02 只绑定 A，B 未进入结果，跨项目提交被拒。
- REL-03-01 Core versions_a 旧格式只读，未知格式拒绝，哨兵不变。未做真实旧客户端迁移。
- BKP-02-01 保留原段，用截短一字节的副本替换，列表与读取拒绝，恢复原段后成功。
- MED-01-01 A 条目图片引用匹配独立 PNG 摘要，未输出内嵌原图。
- SEC-01-01 核对明文和遮盖提示，取消或延后未发布，目标不变。
- SEC-02-01 合成敏感标记未出现在受检响应与 CLI 输出，正常问题和回答保留。
- BKP-01-01 RPC 首发后无变化重试引用不变，再追加发布新版。第二轮在查批次取得新版后也重试，changed=false、新版 ID 和目标字节不变。
- REL-01-01 RPC 取消未发布，部分跳过 1 项的批次与回执一致，全跳过 2 项无快照。两版逐项核对 CLI。
- REL-02-01 第二次提交丢弃响应，重连先查 Batch 得新版，未知批次拒绝，断源重查一致。
- QRY-01-02 停止来源并移走目录，按 snapshot list、thread list、read、turns、items 读旧、新、旧，问答、工具、图片一致。RPC 分页与 CLI 对照。
- QRY-03-01 每页 1 条，续页字节连续，跨版或改页长拒绝，原游标仍指旧版。
- QRY-04-01 配置连接、错误令牌、跨项目和撤权旧游标拒绝，检查断连或统一错误无 result，未见 B 标记或越权发布。

### LV01 macOS 反例与未测范围

2026-12-25 补证。上文的正向结果限原生 CLI 和同提交的本机服务。主路径只绑定 A。独立的 other_project_cancel 用例另绑定 B 后取消或暂缓，不与主路径共用目标。下表按[验收分册](../INDEX.md)列出各场景的反例与边界。除下文追加的发布锁测试外，均复核上轮已执行的断言，不重复计数。

| 场景 | 反例与实际观察 | 本轮未测及原因 |
|---|---|---|
| ENT-01-03 | npm 包装的 Codex 入口下项目列表受限，换官方原生程序后成功。这里只比较来源入口。 | 候选为独立原生包，未验 Macaron npm 启动器、App、Web 或插件分发。 |
| ENT-02-03 | 不支持的项目加会话参数组合退出 2。待确认终端输出不占用 stdout。 | 仅复演保存和查询所用命令，未穷举整棵命令树。 |
| ENT-02-04 | 非交互缺确认退出 1，未发布、未获阅读权。 | 明文 Local 无凭证交互，未测 Skill 凭证页面。 |
| CFG-01-02 | RPC 服务指向其他目标时预览与绑定失败，原配置和目标不变，其他目录仍空。 | 只给定空 Local，未测试加入加密仓库、恢复密钥与其他后端的条件发布能力。 |
| DEV-01-03 | 变更配置设备 ID 后，原许可不能列版或读正文，见下文。 | 同一构建、同机重开，未做升级、设备改名、身份丢失及同名重装。替换 ID 不证明重新生成或重装隔离。 |
| ENT-03-01 | 取消、暂缓、过期待答和撤权后重用旧游标均未获访问。另行授权成功也未使旧游标复活。 | 只覆盖本机 CLI 与数据 RPC，未比较四入口裁决。过期通过回拨待答时间模拟。 |
| BND-01-03 | 两同名项目只写入选定根，重连使用旧绑定确认被拒。 | 样本是两个独立根，未构造同 Remote 三克隆、跨设备不同路径或改名同步。 |
| PRJ-01-01 | A 新增第二轮后，旧版续读未混入新轮，B 未出现。 | 主路径只有 A 的发布引用，不能核验多项目局部推进、其他项目引用不变或单会话发布。 |
| PRJ-02-01 | 同路径空归属和错误归属在 Core 被拒，未按路径兜底。 | 合成来源只验证排除条件，未验证确认无归属后的 Default 正向归类。 |
| PRJ-03-02 | Core 在移动或撤权后停止后续正文请求。移走根目录后历史未消失。 | 移走根仅模拟断源，未发生实际跨项目迁移，不能判定迁移后的删除传播。 |
| SEL-01-02 | B 的跨项目请求被拒，独立样本取消或暂缓 B 后目标及许可文件不变。 | 固定两个本机项目，只选 A，未新增或重选 C，未执行有效的单会话操作或 Desktop SSH 候选对照。 |
| REL-03-01 | Core 对未知格式和错误编码拒绝，旧段与哨兵不变。 | 版本组合为合成输入，未安装旧客户端或执行真实迁移。 |
| BKP-02-01 | 必需段副本少一字节即拒绝列版与读正文，恢复原段后读回成功。 | 本轮故障注入只改一段，未交换段顺序、删除媒体、篡改索引或执行恢复，未验证损坏定位和恢复基线。 |
| MED-01-01 | 未见原图数据外泄。RPC 另以 localImage 触发部分和全部跳过，只验证发布结果。 | 仅核获准内嵌 PNG 引用摘要。外置及混合成功采集、重复引用归属、生成图片未测。CLI 只展示引用，未实际离线查看图片。 |
| SEC-01-01 | 取消和暂缓均未发布，目标不变。 | 只检查本机提示及取消效果，未逐类清点风险数，未测加密与 Skill 输出。 |
| SEC-02-01 | 受检响应和 CLI 输出未见合成风险标记，保留正常回答。 | 单个明文归档样本，未对导出、继承历史、分支、加密及全部字节区间逐一核验。 |
| BKP-01-01 | 无变化重试未产生新引用，持锁确认退出 1，见下文。 | 只验证同机 Local 发布，未构造跨设备并发写入。 |
| REL-01-01 | 部分跳过未报全成功，全跳过无版本，取消不发布。 | 只走 Backup 和归档查询，未执行恢复、同步、删除。 |
| REL-02-01 | 丢回执后先查批次，未知批次拒绝，重复确认未改目标。 | 故障是丢弃响应，未杀进程或模拟 Sync 发布中断。 |
| QRY-01-02 | CLI 禁网且来源移走后仍能读两版，独立启动探针无请求，目标文件不变。 | TCP 客户端保留回环连接，未对服务进程实施系统断网。明文仓库没有解锁环节。 |
| QRY-03-01 | 续页改变快照或页长被拒，合法旧游标仍读旧版。先执行绝对路径 touch 命令确认标记可创建，删除标记后将同一命令写入历史问题。断源读回后标记仍不存在。 | 问题文本含 4500 个重复字符，工具只返回短标记 QRY_TOOL_OK，未测超长工具结果的分页。 |
| QRY-04-01 | 跨项目、错误令牌、撤权旧游标和下述配置异常均拒绝。 | 仅单机单项目，未构造异设备、跨项目共享附件或原始附件下载。 |

### LV01 macOS 许可与发布锁

- 原轮 [offline::two_versions](../../../crates/macaron-cli/tests/projects/offline.rs) 在授权后单独把 offline.json 放宽到 0644，snapshot list 退出 1，未检查该状态下的正文。恢复 0600 后，分别把 setup.json 的 device 换为另一 UUID、还原后将正式配置复制为并存的 local.json、清除冲突后用同路径同内容的新目录替换目标。三种情况下 snapshot list 与 thread read 均退出 1，无 data 或 results。恢复原目录后正文读取成功，最终目标文件名和字节与断源前一致。仅此负例复制配置制造冲突，未据此建立身份或阅读权。
- 原轮 macOS CLI 断源专项未持锁发布。CI 中 [setup 测试](../../../crates/macaron-cli/tests/setup.rs) 的锁覆盖初始化。下方 Linux 锁结果仅限其预置样本。
- 本次追加 macOS CLI 发布锁实测。复核 ENT_BIN 摘要与原包解出程序一致，原临时 offline.rs 摘要仍为上文的 21e21b7f 开头值，冻结提交到归档 HEAD 的 crates 无差异。沿用仅备份后另行授权用例，在首次提交 mask 前分别打开配置目录和 Local 目标目录并调用 File::try_lock。每次持锁用同一确认执行 backup --project <A> --confirm <发布答复>，均退出 1，published 不为 true，目标文件集合和字节仍等于初始值。逐次释放锁后列版均被拒，退出 1 且无 data 或 results。两次释放后原答复发布成功，仍无阅读权，独立授权后新进程继续完成两版断源读回。未测试两把锁同时占用、服务 RPC 锁竞争或系统崩溃。
- 仓库外 tests/locks.rs 引用 tests/projects/locks.rs，后者 SHA256 为 da82ac9d086112aaf7aaabc42687f804086e315783964c158098b184cd2cb387。沿用本轮隔离变量，在 crates/ 执行 `cargo test --locked --offline --manifest-path <临时目录>/Cargo.toml --test locks -- offline::two_versions --ignored --nocapture`，退出 0，1 通过、0 失败、2 过滤。该结果只补 macOS，Linux 业务 RPC 仍为 0 帧，LV01 受阻。

CLI 断源用 sandbox-exec 禁网、禁读来源和禁写目标，PATH 清空，另以启动探针核对零请求。RPC 断源时移走来源，保留测试进程与回环 TCP，未对该进程实施系统断网或完整调用跟踪。拒绝检查限已受检帧、标记和文件集合。未验证加密、跨设备或全量恢复。

根目录 `pnpm run ci` 退出 0。Rust 209 通过、0 失败、8 忽略、5 个目标零执行。忽略项为 projects 的 official_projects、bind_local、publication::reopen、offline 两项、data_rpc::independent，以及 local::official、parent::owned_service。上列专项补跑其中 5 项，未独立执行 bind_local、依赖父样本的 reopen 和 owned_service。TypeScript 复核 `pnpm run test:ts`，Web 16、App 9、插件 6 通过，0 失败，跳过 1 项 AUT-01 隔离 Chromium。各次专项及复核不累计进 CI。

## LV01 Linux 2026-12-25

**正式验收受阻。** 同提交 Linux CLI 缺少从空环境初始化与绑定的路径，业务 RPC 主测 0 帧。以下为 Linux 执行方第二轮交接，本机核验 SHA256SUMS 摘要 `486e0691447366aba7d397c6bbfbefb404abad2e1d0360f8e074fe8396d9e11d`，清单 11 项全部匹配。未在 macOS 重演 Linux，未纳入原始脚本与机器标识。

Ubuntu 24.04.5 x86_64，Node 24.14.1，Rust 1.99.1。执行 `git archive 3fd05e59595016537ce5b7090a44e6a397356085 >src.tar`，两端 SHA256 为 a948be685d9ec15a36352278ccc38dcd65513cb0f69e7464b0f9176a3eb757b8。解包后在 crates/ 执行 `cargo build --locked --offline`。debug/macaron 摘要 b8eab1467da677d1adcb7b1f60581e18f98b4d2fe18e3ff15804ec0429b3269d，libmacaron_app_server.rlib 为 ea9487d55819f53e01cfcb57cb1f9de7a4aa7efddfb36b7535513e89469de5fb，libmacaron_core.rlib 为 3c71400f14145087924d82734223191dbb1cc6651e068e8f11f211a2b8ecc789。

空 HOME、CODEX_HOME 与私有目标下运行 macaron setup、setup --storage local --path <目标> --encrypted false、project bind p <目标>（各加 --json），均退出 1，Command unavailable in this build. Check for updates. 目标仍空。复核[命令分派](../../../crates/macaron-cli/src/main.rs)、[服务模块](../../../crates/macaron-app-server/src/lib.rs)与[配置模块](../../../crates/macaron-core/src/lib.rs)。用以下命令复现探针，probe.rs 仅导入 macaron_app_server::local::{Server,data::DataServer} 与 macaron_core::setup，main 为空。实测退出 1，E0433 一处、E0432 两处。

```sh
rustc --edition=2021 -L dependency=target/debug/deps \
  --extern macaron_app_server=target/debug/libmacaron_app_server.rlib \
  --extern macaron_core=target/debug/libmacaron_core.rlib ../probe.rs
```

交接材料复跑入口为隔离目录中 `bash build.sh && bash run.sh`，需要同清单的外部样本和离线工具链。初试缺 createdAt 导致列表失败，修正合成来源后第一轮正常确认，第二轮丢弃第二次确认输出。沿用 [publication 样本](../../../crates/macaron-cli/tests/projects/publication.rs)预置合成身份、仓库和绑定，未授阅读。第二轮 45 次常规 CLI 加 1 次丢回执，合成 stdio 启动 11 次、373 请求、11 initialized 通知。未跑 Linux Cargo 测试，未测官方宿主、系统断网、加密或图片读回。

- BKP-01-01 两次发布分别为 57199549-bd37-41a7-8c65-72a2ab99ef4d 和 e6c0b5d0-78df-4217-9f6e-36e69a93dc41。各自无变化重试均 changed=false，版本、manifest 和受检状态不变。
- REL-01-01、REL-02-01 取消及图片全跳过均退出 1，无快照，状态不变。丢输出后新进程先以原确认 ID 调 Core Binding::batch，published=true、skipped=0，来源请求增量 0。未模拟进程中断或 RPC 断线。
- QRY-01-02、QRY-03-01 移走来源与项目后，启动探针计数 0。limit=1 列两版，各仅会话 a、轮 t。每版 7 页按 UTF-8 偏移重组，对照 read、独立回答和工具预期。回答条目摘要依次为 b48d2962739ce129563cee6525253ec9b5306a69964f5402b15c001ffb0e4aec、ec8f605ee5872972cd9be8b91faf6d3c0b675bde6eb4983dcb19a18d640398dd。
- QRY-04-01 配置或目标锁冲突拒发，配置 0644 拒读，恢复 0600 重开成功。异项目和撤权旧游标等五次拒绝无 data/results，响应摘要相同。最终存储、身份与已有发布日志摘要 c83b049f0bd9a01a3ed6debc631a47e9482491bd69e0ce77b2b30f5d3dbf4827 与第二版相同。

上述 CLI 与 Core 补证无法证明业务 RPC 配置权限、错误令牌、条件发布、批次查询和断源跨入口一致性。待 Linux 正式入口可用后重新冻结候选并复验两端。

## Linux ARM64 2026-12-26

开发复验通过，保留 LV01 原判定。基线 `27ea938` 加工作区改动，Ubuntu 24.04.5 ARM64 Docker、OverlayFS、Rust 1.99.1、Codex CLI 0.180.0。原生 debug CLI SHA256 `327dadd12d3cde141063e4dc902fafb5d2a93c312f37994c80432f2c32d00b11`。独立临时 HOME、CODEX_HOME、0700 目标，官方 stdio 宿主经 RPC 建合成项目和会话，模型响应由本地样本提供。

- CFG-01-02、BND-01-03。空环境 setup 未配置，确认后重新打开同一仓库，两个同名项目只绑定所选根。并发确认只提交一次，锁冲突、错误权限、已有配置、异常中断均拒绝破坏性重建。覆盖测试验证目标和待提交文件原文不变。另在确认保存时用 strace 分别注入 renameat2 的 ENOSYS、EOPNOTSUPP，各命中一次，退出 1，保留 pending，无 setup.json。
- QRY-01-02、QRY-03-01。[独立客户端](../../../crates/macaron-cli/tests/projects/data_rpc.rs)与本机数据服务交互 86 帧，授权发布两版，无变化重试不增版，丢弃确认响应后按批次查询。拒绝错误令牌、跨项目请求与撤权旧游标，核对取消、部分跳过与全跳过。移走来源后按页与原生 CLI 交叉读回。[断源测试](../../../crates/macaron-cli/tests/projects/offline.rs)在 bwrap 独立网络命名空间中只读挂载目标，核对旧、新、旧版本和来源启动探针。RPC 服务保留回环连接。
- 根目录运行 `pnpm run ci`。进入 crates，设置 LA03_CODEX 为官方 codex 绝对路径，LA12_CLI 为 target/debug/macaron 绝对路径，PATH 提供 bwrap。执行 `cargo build --workspace --locked --offline` 和 `cargo test --locked --offline --test local --test projects -- --ignored --skip publication::reopen --test-threads=1`，配置服务 1 项及项目组 5 项通过。reopen 由父测试携样本启动。仅覆盖同机明文 Local，未复验 Linux x86_64 和同一冻结版本的 macOS。

### 解包运行与回归范围

- [原生包校验](ENT-01-VERIFICATION.md#arm64-原生包-2026-12-26)后，把 ENT_BIN 与 LA12_CLI 都设为 Linux 解包程序绝对路径，重复上面的宿主测试。配置服务 1 项、项目组 5 项通过，数据 RPC 86 帧。服务为 Rust 集成测试内启动的真实 Server 和 DataServer，未验证独立服务安装、桌面或插件入口。
- Docker 全量 CI 通过。Rust 208 通过、8 忽略、5 个零测试目标。TypeScript 31 通过，隔离 Chromium 1 项跳过。额外宿主测试单列，不叠加计数。macOS 全目标 cargo check 与 setup 16 项通过，未在该端重跑全部 RPC。

## 三端集成复验 2026-12-26

CFG-01、BND-01、BKP-01、QRY-01 与 AUT-01 的限定复验。基于 27ea938cb4e945e705fcd2f14fcdeee6d64c3499 含工作区变更的 270 文件快照，三端源码包 SHA-256 均为 `b14a19bc2f43b59026b2367a81410e24821894a913f7bc95a2290cd100fc927d`。本节在运行后补记。Node.js 24.19.0，pnpm 12.15.0，ARM64，执行 `pnpm run ci`。

| 环境 | 退出码 | Rust 通过 / 忽略 | TypeScript 通过 / 跳过 |
| --- | --- | --- | --- |
| macOS 26.5.1 | 0 | 211 / 8 | 32 / 0 |
| Docker Ubuntu 24.04 | 0 | 209 / 9 | 31 / 1 |
| UTM Windows 11 SYSTEM | 0 | 212 / 3 | 31 / 1 |

Rust 按测试结果行汇总，含子进程，每端另有 5 个零测试目标。macOS 多 2 个文件标志用例，Windows 多 3 个锁用例。仅 Mac 指定 MACARON_HEADLESS_SHELL，以本机 Google Chrome 159 无头执行 AUT-01 编译面板，另两端按分工跳过。

三端另测 Codex CLI 0.180.0 官方 App Server，使用隔离 CODEX_HOME、合成会话和本地模拟模型响应。创建并绑定同名不同路径项目，确认授权前拒绝，发布两版脱敏备份。停止宿主、移走源和原项目、清空 PATH 后，新 CLI 按旧版、新版、旧版查询快照、列表、详情、轮次及条目。核对项目隔离、脱敏、撤权后拒绝和仓库摘要不变，三端通过。macOS 和 Linux 另通过系统沙箱断网只读测试，Windows 未验证系统级断网。未调用线上模型。

Windows 普通 Users 账号为中完整性，无管理员权限。私有目录可用，宽松 ACL 在写入前被拒绝，上述闭环和独立 official 测试通过。普通账号全量 CI 在 protection 退出 101。另跑 cargo test --locked --workspace --no-fail-fast，193 通过、4 失败、3 忽略，setup 测试程序在启动前报 os error 740。逐字节相同的副本改名为 config_cases.exe 后 13 通过、2 失败。合计 6 项在创建符号链接时遇到 Windows error 1314，涉及 protection、escape、two_versions、windows_lock_is_reserved_and_never_follows_links、rejects_aliases_and_overlap 和 replaced_root_or_source_invalidates_saved_selection。独立 test:ts 31 通过、1 跳过。未提升权限，未将诊断复跑计作全量通过。

## 三端逐例复验 2026-12-26

同一源码包，基线 27ea938cb4e945e705fcd2f14fcdeee6d64c3499 含工作区改动。272 个文件，SHA-256 `a1ace1ed36291bbf7689a46e065b36beac1ae80c84e598505537202c73ad47ba`，正文及索引在运行后补记。三端 ARM64，Node 24.19.0、pnpm 12.15.0、Rust 1.99.1、Codex CLI 0.180.0。先按冻结锁文件安装，再从根目录执行 `pnpm run ci`。分开记录默认和补测结果。

| 环境 | CI 退出码 | Rust 通过 / 忽略 | TS 通过 / 跳过 | 256 个用例名合并补测后，通过 / 失败 / 不适用 |
| --- | --- | --- | --- | --- |
| macOS 26.5.1 | 0 | 212 / 8 | 32 / 0 | 251 / 0 / 5 |
| Docker Ubuntu 24.04.5 | 0 | 210 / 9 | 31 / 1 | 249 / 0 / 7 |
| UTM Windows 11 10.0.26300.9457 普通 Users 账号 | 0 | 212 / 8 | 31 / 1 | 247 / 3 / 6 |

每端有 5 个零测试目标。按包、测试目标和用例名去重，跨进程 publication::reopen 已实际执行，不重复计数。信号转发与 Windows 强制终止回收按不同名称配对。macOS 文件标志及 ACL、Linux 只读挂载、Windows 文件共享与专用锁文件的限定范围见逐项表。AUT-01 编译面板使用 Mac 本机 Chrome 159，另两端按分工不适用。Web 其余用例三端实测。

CFG-01-02、ENT-02、BND-01 限定复验。普通用户为中完整性，无管理员组。storage_config 目标可直接启动。protection、escape、two_versions、windows_lock_is_reserved_and_never_follows_links、rejects_aliases_and_overlap、replaced_root_or_source_invalidates_saved_selection 全部通过。另补 isolated_binary 的 Windows 别名拒绝断言。遇到 1314 时实际创建 NTFS 目录联接并核对目标，保留重解析点拒绝和原值保护断言。普通用户未实测真正的文件符号链接。暂存项仅在确认重解析点占位时跳到下一名称。

以隔离 CODEX_HOME、合成会话和回环模型响应复验。进入 crates，用 `cargo test --locked -p macaron-cli --test projects -- --ignored --skip publication::reopen --test-threads=1` 运行五个宿主用例，reopen 由发布测试带入样本调用。另跑 macaron-app-server 的 local 目标 official 和 K10_SERVER 指向 parent 测试程序的 lifecycle.test.ts。Linux 另跑 storage_config 只读挂载用例。三端 official、official_projects、bind_local、owned_service 均通过。

QRY-01 与 BKP-01 补测仍有缺口。Windows 的 data_rpc::independent、offline::other_project_cancel、offline::two_versions 在官方宿主只读沙箱内读取合成文件时，commandExecution 状态 failed，退出 -1073741502（0xC0000142），未取得预期工具输出，后续断言未完成。未确认系统级根因。macOS 与 Linux 通过。Windows 未验证系统级断网，不以之前的简化离线闭环代替。

### 九组备份读回与恢复

BKP-01-01 与 RST-01-01 限定复验。三个来源各用 publication::synthetic_local 生成两版合成脱敏仓库，以 MACARON_SYNTHETIC_EXPORT 指定新目录，仅转移对象、引用和测试索引。目标端在独立目录核对传输摘要，用本机 publication::reopen 核对版本、清单、线程、两版正文差异和遮盖。每格分别列 Core 读回与实际恢复。

| 来源 ＼ 目标 | macOS | Linux | Windows 普通用户 |
| --- | --- | --- | --- |
| macOS | 通过 / 受阻 | 通过 / 受阻 | 通过 / 受阻 |
| Linux | 通过 / 受阻 | 通过 / 受阻 | 通过 / 受阻 |
| Windows 普通用户 | 通过 / 受阻 | 通过 / 受阻 | 通过 / 受阻 |

每格分别调用 `restore --source <合成夹具文件> --json`、同命令加 `--dry-run`、`restore --snapshot <版本> --json`。全部退出 1，返回 Command unavailable in this build。CLI 注册参数但未分派恢复实现。夹具仅用于传输合成测试仓库，不能证明正式导出格式兼容，脱敏内容只读。未写入原生宿主，未验证可恢复的未遮盖样本。整体验收受阻。

仓库外轮次 ci.AcXDsXx8。逐项 cases.csv SHA-256 `4c3cb88ef805c7dde68e013a1afb6ea44f5e978f59227ef6650e9f08e7a6eebd`。组合 restore.csv SHA-256 `4216aceefa03856bc86cb792565e36a6040b3ed6f3df385e61c52a1835b16d21`。同轮 evidence.zip 含各端 CI、补测和组合日志。

## 第七批普通用户复验 2026-12-26

ENT-02、CFG-01、BND-01、BKP-01-01、QRY-01 与 RST-01-01。基线 27ea938cb4e945e705fcd2f14fcdeee6d64c3499 加工作区变更。三端核对同一份 272 文件快照，SHA-256 `11bbc2c4dc0939de0882c1e50a8d4c73a563f6e28769b5e67c28449e7cb1e38d`。本节及索引在运行后补记。环境、隔离样本与命令沿用[三端逐例复验](#三端逐例复验-2026-12-26)，Windows 启动差异如下。

Windows 11 ARM64，Codex 0.180.0。Mac 通过 utmctl exec 直接调度 Guest Agent，未启动自主 Worker。普通用户在服务会话 0 直接运行 PowerShell 读取合成文件成功，同用户经官方 command/exec 只读沙箱返回 -1073741502。另由已登录控制台的限权一次性任务通过 CreateProcessWithLogonW 启动独立普通账号进程，直接执行与沙箱执行均返回 0，内容核对一致。账号为 Users、中完整性，无管理员组。执行无人值守，依赖 VM 已有登录会话，未解决纯服务会话 0 的宿主初始化限制。

第一次宿主补测中两项 offline 用例已通过，data_rpc::independent 在 Items 返回中缺少预期的截断标志。将 DataServer 历史查询和 Batch 改用 Windows 原生 NTFS 配置目录锁，Unix 保留原有共享读锁和独占锁。补验独占写锁期间 Snapshots 和 Batch 都拒绝且仓库不变，释放后同一连接恢复查询。修复后重新同步三端运行。

| 平台 | pnpm run ci | Rust 通过 / 忽略 | TS 通过 / 跳过 | 并集补测后通过 / 失败 / 不适用 |
| --- | --- | --- | --- | --- |
| macOS | 0 | 212 / 8 | 32 / 0 | 251 / 0 / 5 |
| Linux Docker | 0 | 210 / 9 | 31 / 1 | 249 / 0 / 7 |
| Windows UTM 普通用户 | 0 | 212 / 8 | 31 / 1 | 250 / 0 / 6 |

三端各 5 个零测试目标。256 个用例名逐项与上轮一致，唯一结果变化是 Windows 的 data_rpc::independent、offline::other_project_cancel、offline::two_versions 全部由失败转为通过。检查真实宿主合成工具调用的完成状态和实际文件内容，未放宽只读沙箱或审批。覆盖范围仍受平台限制，Chromium 仅 Mac 实测，普通用户目录联接不证明真实文件符号链接，Windows 冷读不证明系统级断网。

按[九组备份读回与恢复](#九组备份读回与恢复)重复执行。三端来源与三端目标 9 个组合全部验证传输摘要并独立读回两版合成脱敏数据。每组外部来源、试运行和按快照恢复均退出 1，Command unavailable in this build。未执行原生写回，恢复验收仍受阻。

本机证据轮次 ci.vzwOgB27。cases.csv SHA-256 `379476bcfc3716b6e5840b03a36178a0b0abd496ffb1cce51fc7713d7884a6dd`，restore.csv SHA-256 `bd23465e13638c8e01fd2c2849237af54348afc012c750f4ba2c1773d42516a3`。evidence.zip 包含对照、CI、补测和组合日志。

## 第八批独立包续聊复验 2026-12-26

关联 [RST-01-03](../READINESS-RESTORE.md#old-rst-01-03) 的独立包分支。基于工作区源码包 SHA-256 `56f544f0a256cec9bda1d6aab55cbcd6c7510e44e6ef22d028aaaeb37a8fd2cf`，三端 pnpm run ci 退出 0。以下数字合并宿主、真实服务与只读挂载补测，子进程 reopen 按样本独立核验。

| 环境 | 用例并集 | 适用通过 | 不适用 | 失败或缺证 |
| --- | ---: | ---: | ---: | ---: |
| macOS | 258 | 253 | 5 | 0 |
| Docker Linux | 258 | 251 | 7 | 0 |
| UTM Windows 11 ARM 普通用户 | 258 | 252 | 6 | 0 |

上轮 256 行逐项一致，新增上下文顺序与损坏检查、拒绝不完整回合与工具项两例三端通过。各端仍有 5 个零测试目标。Chromium 仅 Mac 实测。平台权限与信号差异沿用第七批，逐项见 cases.csv。

| 来源 → 目标 | macOS | Linux | Windows |
| --- | --- | --- | --- |
| macOS | 通过 | 通过 | 通过 |
| Linux | 通过 | 通过 | 通过 |
| Windows | 通过 | 通过 | 通过 |

表中每格均检查两条路径。原两版脱敏样本摘要一致且断源 reopen 成功。另用 Codex CLI 0.180.0 官方 App Server 和回环模型生成两轮合成文本，独立明文包经确认导出，校验摘要并拒绝损坏包。目标通过 thread/start、thread/inject_items 写新线程，重新连接 thread/read，重复确认复用同一 ID。另起宿主 thread/resume 后由测试显式 turn/start，检查回环请求中原四条消息角色、内容、顺序和次数，再以 thread/read 核对新回合完成及回复。首次在 resume 更换模型提供方被拒，正式测试先在隔离目标用 config/batchWrite 配置回环提供方。没有真实模型调用。

每格旧原生回合均为 0，新回合 1。续聊上下文通过，界面历史未重建。脱敏查询样本不能导入，按 snapshot 恢复仍不可用。工具、附件、多项目、版本增量、真实模型与 Desktop 界面不在通过范围，不上调完整需求状态。

本机证据 ci.WOKh3fkc/evidence.zip。cases.csv SHA-256 `71339eee1f5c9f142ab27283e53540b94c3882e34c4370a70fa640037d5f4d92`，restore.csv SHA-256 `2efd4d473156b5dbcf87c1b500ac3a4ed41dd92bc8a57f7178d7cd14a702f0ef`。
