# QRY-03 固定版本的历史页验收证据

[需求](../../10-requirements/REQUIREMENTS.md#req-qry-03) · [验收矩阵](../ACCEPTANCE-MATRIX.md#qry-03) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| QRY-03-01 | Linux 单项目明文 Local | 受阻 | [固定页与断源 CLI](#9-2026-12-25-la11-协议解析复验) 本层通过 | 补正式 RPC 和真实宿主 |
| QRY-03-02 | 多来源 | 受阻 | 未执行 | 补分叉、聚合与选主前后对照 |

## 2. 2026-12-25 LA11

### 版本与验证条件

QRY-03-01（TEST-27、TEST-28）CLI 补证，共用 QRY-01-02（TEST-26）与 ENT-02-03（TEST-01）入口断言。基线 481e836ce48a87ce1667caf85dd866e38cb9011b 加本轮修改，被测 crates 树 a936980f3a914439f50c9192f3b649b41a1d560c。Linux x86_64，rustc 1.99.1，Node.js 22.23.2，pnpm 12.15.0，macaron-cli 0.1.0-dev。按 Git 新增行统计，生产 388（估算 380），测试 339（估算 255），合计 727（估算 635）。保留附件投影保护及独立进程输出、时间缺口、撤权和文件回读断言。

### 执行与复跑

根目录设置独立临时 CODEX_HOME、CARGO_NET_OFFLINE=true、CARGO_BUILD_JOBS=2、RUST_TEST_THREADS=2。用例每次新建并回收私有临时目录。[归档用例](../../../crates/macaron-cli/tests/archive.rs)用合成 stdio App Server 双扫单项目，授权内嵌图片并默认遮盖。[分页用例](../../../crates/macaron-cli/tests/history.rs)直接构造合成历史，通过 Core 发布到真实 Local，逐页经 Published 读取。

1. 初测在 crates/ 运行 cargo test --locked -p macaron-cli --test history --test archive，12 项通过。新增 offline_pages 后单跑该项通过。
2. 最终根目录 pnpm check:rust、pnpm build:rust 退出 0。运行 unshare -Urn pnpm run test:rust --test archive --test history，断网 10 + 3 项通过。pnpm run test:rust 工作区 157 项通过，0 失败，含上述 13 项。8 个零测试目标为 app-server 与 CLI 库单测、CLI 二进制单测、projects 和 setup 集成目标、三个库文档测试。
3. 根目录 pnpm check:repo 通过，检查 1765 个本地链接。pnpm check:commit --title 校验候选标题通过。

### 逐项实测

| 场景与断言 | 方向 | 预期与实测 | 判定与定位 |
|---|---|---|---|
| QRY-03-01 固定顺序 | 正向 | 按 1 条分页，先读 t，发布第二版后续读第一版空轮。问答预览显示截断，工具和图片各 1。独立构造遮盖后问题与 slot 0 引用，逐段拼接命令、含 1200 组多字节文本的输出及 1500 组回答。各段起止与拼接字节数相符，三条内容按 u、x、v 与预期一致，末页游标为空 | 通过，fixed_snapshot |
| QRY-03-01 条件与副作用 | 反向 | 换快照、换命令、换时间范围或撤权均未返回页。时间左闭右开只命中空轮。历史操作未生成标记，身份和存储文件名、字节不变。终端无原始 ESC、C1 或方向覆盖符 | 通过，fixed_snapshot |
| QRY-01-02 阅读 | 正向 | 断源进程分别运行 read、turns、items，终端能依次定位轮次、操作、附件引用，工具命令和续读提示可见。JSON 版本与来源对应 read，下一页从前页 byteEnd 开始。未知时间筛选返回空列表且提示覆盖不完整 | 通过，offline_pages、offline_versions |
| QRY-01-02 附件 | 反向 | 三命令无样本 PNG 原文或秘密标记。撤销图片权限后 turns 与 items 续页均退出 1，响应与拒绝 read 相同。另测合成工具图片与资源，拼接后只有两处引用，无图片或资源载荷，交换引用和加入未知载荷均拒绝 | 通过，offline_pages、tool_attachments |
| ENT-02-03 参数 | 反向 | limit 0、101 和缺轮次均由独立进程退出 2，stdout 可解析为单个 schemaVersion 1 失败文档。另测 asset 与 cursor 并用、read 带 cursor，共五组均未进入处理器 | 通过，offline_pages、invalid_arguments |

### 写入与独立读回

offline_versions 分别备份两版，退出 0，删除合成宿主、来源目录及比较密钥后，以独立进程按两份回执读回标题、问答、工具配对与 68 字节图片的独立摘要。offline_pages 移除合成宿主与来源目录后，成功读取和撤权拒读前后分别对照全部文件，均无变化。fixed_snapshot 在两次发布之间取首页，第二次发布后重开旧快照续读，未混入新回答。

### 限制与复验

仅覆盖旧预置配置、单项目、合成来源。断网专项包含真实 CLI，翻页间插入版本由 CLI 分页函数和 Core 联测。每页仍校验完整历史，未验证大规模性能。未接入附件原文、正式配置、解锁、跨来源或 Sync App Server 查询，未用真实会话。三项正式验收均受阻。

## 3. 2026-12-25 LA11 整合复验

被测版本为 `875ba7f38d857ede84d7bd4c5c4a5a0cc92cebca` 整合 `e60abf80b2bcd2eb028f166b3923bc203c707b42`，crates 树 `055afb681237756de19e84bf03badcca1971c57d`。沿用[第 2 轮](#2-2026-12-25-la11)的场景、环境、临时目录隔离和复跑配置。合成轮次改为 `-t`，为归档命令添加合成工作目录，独立预期仍省略该字段。

根目录依次运行 `pnpm run check:rust`、`pnpm run build:rust`、`pnpm run test:rust`，均退出 0。158 项通过，0 失败，忽略 2 项（需外部启动的 owned_service 和需官方二进制的 official_projects），8 个零测试目标同第 2 轮。`unshare -Urn pnpm run test:rust --test archive --test history` 断网复跑 10 + 4 项全部通过，计入上述 158 项。
在根目录执行 `pnpm check:repo`，1820 个本地链接与格式检查通过。`pnpm check:commit --title` 校验本轮整合标题通过。

### 整合断言与独立读回

| 场景 | 正向预期与实测 | 反向预期与实测 | 本层判定 |
|---|---|---|---|
| QRY-03-01 / TEST-27、TEST-28 | fixed_snapshot 按终端提示用 `--` 展开 `-t`，插入第二版后按旧游标读空轮并拼回第一版 u、x、v。UTF-8 起止、截断提示、末页与独立预期相符 | 字节对照排除 cwd 和新版回答。错版、错命令、时间范围变化及撤权拒读。控制符未直出，历史命令未产生标记，身份及存储文件不变 | 通过 |
| QRY-01-02 / TEST-26 | offline_versions 和 offline_pages 在备份后移除合成来源，独立进程重开 Local，核对两版问答、工具和图片引用 | 撤权续页退出 1，文件不变。tool_attachments 拒绝引用错位与未知载荷，未输出附件原文 | 通过 |
| ENT-02-03 / TEST-01 | option_like_turn 将分隔符后的 `--json` 解析为轮次，未开启 JSON 选项 | invalid_arguments 九组退出 2 且未分派。offline_pages 独立进程复核其中三组，退出 2 且仅返回一个失败 JSON | 通过 |

沿用第 2 轮限制，未覆盖正式配置、真实宿主、解锁及 RPC 主测，三项正式验收仍受阻。

### 变更规模

相对 e60abf8，按 Git 差异新增侧非空行逐行计入新增与修改，排除文档。生产 389 行（archive 21、args 18、history 344、lib 2、main 4），比估算多 9 行。测试 363 行（archive 72、history 291），多 108 行。合计 752 行，比 635 行多 117 行。偏差主要来自断源独立进程与文件对照、附件投影拒绝路径、撤权续页及特殊轮次参数回归。

## 4. 2026-12-25 LA11 导航复验

被测提交 `92dda37273d863e5a0f38688c5796f1bb543b31d` 加 CLI 源码和测试各一份 history.rs 修改，crates 树 `dbb46b05486605d27b9ace33213b373665e87e1f`。沿用[第 3 轮](#3-2026-12-25-la11-整合复验)的 Linux x86_64、单项目明文 Local、合成来源、默认遮盖及独立对照。rustc 1.99.1、Node.js 22.23.2、pnpm 12.15.0。新增两种相近轮次 ID、普通标记文本和残留数据 URL。

根目录使用独立临时 CODEX_HOME、CARGO_BUILD_JOBS=2、RUST_TEST_THREADS=2。依次执行 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust`，均退出 0。158 项通过，0 失败，忽略 2 项及 8 个零测试目标同第 3 轮。另起临时 CODEX_HOME，增加 CARGO_NET_OFFLINE=true，运行 `unshare -Urn pnpm run test:rust --test archive --test history`，退出 0，10 + 4 项通过，已计入工作区总数。

根目录 `pnpm check:repo` 通过，检查 1825 个本地链接及格式。`pnpm check:commit --title` 校验本轮候选标题通过。

### 导航断言与独立读回

| 场景 | 正向预期与实测 | 反向预期与实测 | 本层判定 |
|---|---|---|---|
| QRY-03-01 / TEST-27、TEST-28 | fixed_snapshot 用清空环境的 sh 解析展开提示，以 NUL 分隔核对参数。含前导连字符、单引号、空格和 U+202E 的 ID 原样还原。发布第二版后旧游标仍读到含字面反斜杠的空轮。逐页拼接第一版 u、x、v，截断、UTF-8 字节范围、内容与末页均符合独立预期 | 提示未直出方向控制符。换版、换命令、改变时间范围或撤权拒读。历史命令未生成标记，身份和存储文件逐字节不变 | 通过 |
| QRY-01-02 / TEST-26 | offline_versions、offline_pages 备份后移除合成来源，以独立进程读回两版问答、工具和图片引用。fixed_snapshot 保留问题和工具输出中大小写不同的普通 `;base64,` 文本 | tool_attachments 仅拼出两处引用，无样本载荷，混合大小写且带参数的残留数据 URL、错位引用和未知载荷均拒绝。撤权续页退出 1，文件不变 | 通过 |
| ENT-02-03 / TEST-01 | option_like_turn 将分隔符后的 `--json` 保留为轮次。fixed_snapshot 的导航参数指向原快照和原轮次 | invalid_arguments 九组退出 2 且未分派。offline_pages 独立进程复核三组，均退出 2 并返回单个失败 JSON | 通过 |

本轮仍限预置配置和合成来源。正式配置、解锁、真实宿主、跨来源与 Sync App Server RPC 未覆盖，三项正式验收仍受阻。

### 手写变更复核

相对共同祖先 `e60abf80b2bcd2eb028f166b3923bc203c707b42`，按 Git 差异新增侧手写非空行统计，修改计一次，排除文档。生产 404 行（archive 21、args 18、history 359、lib 2、main 4），比 380 多 24 行。测试 384 行（archive 72、history 312），比 255 多 129 行。合计 788 行，比 635 多 153 行。除第 3 轮的附件保护、断源进程、撤权和文件对照外，本轮增加数据 URL 判别、特殊 ID 参数还原及实际 shell 解析回归，分别增加生产 15 行、测试 21 行。

## 5. 2026-12-25 LA11 主线返修复验

被测构建为 `cef40a51a670bc68ae66bcaf1cab5588335632e2` 合入 `866f4078bf0621524e9f5d0e888a57cbf1452a6d` 后的 crates 树 `10a4e2153ae6db251acf1f8c49b9b4bf0f262b9a`。共享入口保留 macOS 备份预览分派。沿用[第 4 轮](#4-2026-12-25-la11-导航复验)的 Linux x86_64、rustc 1.99.1、Node.js 22.23.2、pnpm 12.15.0、预置单项目明文 Local、默认遮盖和合成来源。新增前导连字符会话、跨文本块及元数据残留载荷样本。

根目录使用独立临时 CODEX_HOME、CARGO_BUILD_JOBS=2、RUST_TEST_THREADS=2，依次运行 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust`，均退出 0。工作区 164 项通过（含 capture 9 项），0 失败。忽略 owned_service 和 official_projects，分别缺外部启动器和指定官方二进制。8 个目标未发现测试（服务库、CLI 库与主程序、服务 local、CLI setup、三包文档测试），CLI projects 仅有被忽略项，合计 9 个目标实际运行 0 项。更换临时 CODEX_HOME，设置 CARGO_NET_OFFLINE=true，执行 `unshare -Urn pnpm run test:rust --test archive --test history`，退出 0，10 + 6 项通过，不重复计数。

根目录 `pnpm check:repo` 通过，核对 1890 个本地链接及格式。`pnpm check:commit --title` 校验本轮候选标题通过。

### 返修断言与独立读回

| 场景 | 正向预期与实测 | 反向预期与实测 | 本层判定 |
|---|---|---|---|
| QRY-03-01 / TEST-27、TEST-28 | fixed_snapshot 的 turns 导航在分隔符后传入 -a，sh 解析 items 提示还原特殊轮次。发布新版后旧页续读到原空轮，按原顺序核对问题、工具和回答，UTF-8 边界、独立拼接结果、截断提示和末页一致 | 换快照、命令、时间范围或撤权均拒读。终端未直出控制字符，历史命令未生成文件，身份与存储字节不变 | 通过 |
| QRY-01-02 / TEST-26 | offline_versions、offline_pages 发布后移除合成来源，独立进程按快照读回两版及分页。问答、操作和图片引用与样本相符。tool_attachments 仅保留引用，普通标记文本可读 | split_url 在开头和 4096 字节前缀之后拼接载荷，metadata_url 分别污染 title、name、turnId、completedAt。六组均可经 Published 打开，但展示层整版和轮次页均拒读，文件不变。撤销图片权限后整版、轮次及旧续页均退出 1 | 通过 |
| ENT-02-03 / TEST-01 | 分隔符后保留 -a 和形如选项的轮次，合法分页退出 0 | invalid_arguments 十二组均退出 2，未分派。独立进程复核页长 0、101 及缺轮次，均退出 2，单个失败 JSON，文件不变 | 通过 |

仅验证 Linux CLI 与本机存储。未验证 macOS 预览及服务、正式配置、真实宿主和解锁、历史 RPC 或跨来源聚合，正式验收仍受阻。

### 返修后变更规模

相对 866f407，沿用新增侧手写非空行口径，修改计一次，排除文档。生产 427 行（archive 21、args 18、history 382、lib 2、main 4），超 47 行。测试 424 行（archive 72、history 352），超 169 行。合计 851 行，比预算 635 多 216 行。在[上轮保护与测试](#手写变更复核)基础上，生产增加 23 行、测试增加 40 行，覆盖拼接消息与元数据残留载荷拒读、特殊会话导航、参数反例和文件不变对照。

## 6. 2026-12-25 LA11 投影返修复验

基线 `866f4078bf0621524e9f5d0e888a57cbf1452a6d`，在 `9fec9245b7b08236d7d145c6a9238244bc148e03` 上返修，被测 crates 树 `d950cc4812f7201a20161567bc072dc46d3bf04f`。沿用[第 5 轮](#5-2026-12-25-la11-主线返修复验)的 Linux x86_64、rustc 1.99.1、Node.js 22.23.2、pnpm 12.15.0、临时独立 CODEX_HOME、合成会话和单项目明文 Local 默认遮盖。构建和测试并行度均为 2，设置 CARGO_NET_OFFLINE=true。

修复前运行 `pnpm run test:rust --test history url` 退出 101，2 通过、2 失败。residual_urls 和 null_key_url 分别复现分号后空格和嵌套空值字段名使轮次页放行。修复后根目录 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust` 均退出 0，166 通过、0 失败。owned_service 和 official_projects 仍缺启动器和指定官方二进制，忽略 2 项。与上轮相同的 9 个目标实际运行 0 项。更换临时 CODEX_HOME 后执行 `unshare -Urn pnpm run test:rust --test archive --test history`，断网通过 10 + 8 项，未重复计数。候选标题通过 `pnpm check:commit --title`。

| 场景 | 预期与独立读回 | 本层判定 |
|---|---|---|
| QRY-01-02 / TEST-26 | 7 组工具输出覆盖空白、大小写、参数、百分号编码载荷、片段及 JSON 转义键和值，另有 1 组嵌套空值键。连同 2 组拼接消息和 4 组元数据，14 组合成快照发布后均可由 Published 打开，整版投影、轮次页和条目页均拒读，存储逐字节不变。offline_versions、offline_pages 移除来源后仍读回两版问答、工具和图片引用，撤权拒读 | 通过 |
| QRY-03-01 / TEST-27、TEST-28 | fixed_snapshot 在换版后按旧游标拼回原条目，顺序、字节范围、截断及原文对照一致。独立标记、引号内空载荷、仅片段和不同编码名称正常展示。历史命令未生成文件，身份及存储不变 | 通过 |
| ENT-02-03 / TEST-01 | 合法导航仍可读，invalid_arguments 十二组均退出 2 且未分派，offline_pages 独立进程三组非法参数退出 2 | 通过 |

检查范围为投影后的字段名、值、拼接消息和展示元数据。附件位置按已校验标识与固定指针重新序列化，去除来源键。对含转义的完整 JSON 文本额外解码一层，未验证任意多重编码。正式 RPC、真实宿主、正式配置与解锁、跨来源仍未覆盖，正式验收受阻。

相对 866f407 沿用新增侧手写非空行口径，生产 457、测试 453，分别超 77、198，合计 910，超预算 275 行。较上轮新增生产 30、测试 29 行，用于规范化检测、序列化文本及三入口拒读对照。

## 7. 2026-12-25 LA11 文本边界复验

基线 `866f4078bf0621524e9f5d0e888a57cbf1452a6d`，在 `3b18800474592ef469360c4dd6df515567c9234f` 上返修，被测 crates 树 `c1edd2e7079ae2a6d68c916a1f651eabda5f3f7a`。沿用[第 6 轮投影复验及前版失败记录](#6-2026-12-25-la11-投影返修复验)的 Linux x86_64、rustc 1.99.1、Node.js 22.23.2、pnpm 12.15.0、临时 CODEX_HOME、合成来源和隔离单项目明文 Local 默认遮盖。设置 CARGO_NET_OFFLINE=true、CARGO_BUILD_JOBS=2、RUST_TEST_THREADS=2。

新增样本后在旧实现运行 `pnpm run test:rust --test history`，Cargo 退出 101，6 通过、2 失败。fixed_snapshot 的普通说明导致整版拒读，residual_urls 的转义载荷被重复字段覆盖后轮次页错误放行。返修后 history 8 项通过，补入换行边界后执行根目录 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust` 均退出 0，166 通过、0 失败。owned_service 和 official_projects 缺专用启动器和指定官方二进制，忽略 2 项。服务库、服务 local、CLI 库、主程序、projects、setup 和三包文档测试共 9 个目标实际运行 0 项。更换临时 CODEX_HOME 后 `unshare -Urn pnpm run test:rust --test archive --test history` 断网复跑 10 + 8 项通过，不重复计数。

### 文本边界断言与独立读回

| 场景 | 正向预期与实测 | 反向预期与实测 | 本层判定 |
|---|---|---|---|
| [QRY-01-02](QRY-01-VERIFICATION.md#18-2026-12-25-la11-文本边界复验) / TEST-26 | fixed_snapshot 在整版投影对照工具输出、轮次摘要对照回答前缀、条目拼页对照两者全文，metadata 和 MY_DATA 说明均保留。offline_versions 和 offline_pages 断源后独立进程读回两版问答、工具和图片引用 | 11 组工具输出含重复键遮蔽的转义值、嵌套转义键、换行后协议和普通说明后的独立协议，另有空值键 1 组、拼接 2 组和元数据 4 组。18 组均经 Published 打开，整版投影、轮次和条目页均拒读，存储字节不变。撤权续读拒绝 | 通过 |
| QRY-03-01 / TEST-27、TEST-28 | 发布新版后旧快照续读，特殊 ID 导航、空轮、问答与工具顺序、UTF-8 分段字节、截断提示和末页与预期一致 | 换版或改变查询条件拒读。历史命令未生成标记，身份和存储文件不变 | 通过 |
| [ENT-02-03](ENT-02-VERIFICATION.md#18-2026-12-25-la11-文本边界复验) / TEST-01 | 合法分页退出 0，分隔符后保留原参数 | invalid_arguments 十二组退出 2 且未分派，offline_pages 独立进程三组退出 2，各返回单个失败 JSON | 通过 |

JSON 文本逐个检查一层字符串，保留显示字节。为防跨块拼接泄露，紧贴前缀且带显式媒体类型的载荷仍保守拒读。未验证任意多重编码、正式配置和解锁、真实宿主、Sync App Server RPC 或跨来源聚合，正式验收仍受阻。

相对 866f407 按新增侧手写非空行统计，修改计一次，排除文档。生产 476、测试 467，分别超 96、212，合计 943，超预算 308 行。较第 6 轮净增生产 19、测试 14 行，用于协议边界、逐字符串解码及三入口对照。

根目录 `pnpm check:repo` 通过，检查 1900 个本地链接及格式。三项仍为部分实现、正式验收受阻，统计不变。`pnpm check:commit --title` 校验候选标题通过。

## 8. 2026-12-25 LA11 跨块复验

基线 `866f4078bf0621524e9f5d0e888a57cbf1452a6d`，返修起点 `a183d0f0b25a1c1177d7d04f25e8c310539d5f2e`，被测 crates 树 `b8743aac12ea922447ebc8fe61756280c46abff5`。沿用[第 7 轮](#7-2026-12-25-la11-文本边界复验)的 Linux x86_64、rustc 1.99.1、Node.js 22.23.2、pnpm 12.15.0、临时 CODEX_HOME、合成来源和隔离单项目明文 Local 默认遮盖。CARGO_NET_OFFLINE=true，CARGO_BUILD_JOBS 和 RUST_TEST_THREADS 均为 2。

根目录 `pnpm run test:rust --test history` 在旧实现上 6 通过、2 失败，退出 101。fixed_snapshot 拒读分离说明，split_url 放行紧贴前缀的跨块无媒体类型载荷。初修后 8 项通过。初次 `pnpm check:rust` 因新增断言格式退出 1，格式化后通过。扩展参数内含协议的反例后，初修版 residual_urls 失败，7 通过、1 失败，退出 101。改为从标记回查连续参数并保留块起点后，`pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust` 均退出 0，166 通过、0 失败。owned_service 和 official_projects 缺专用启动器和指定官方二进制，忽略 2 项。服务库、服务 local、CLI 库、主程序、projects、setup 和三包文档测试共 9 个目标实际运行 0 项。更换临时 CODEX_HOME 后 `unshare -Urn pnpm run test:rust --test archive --test history` 断网复跑 10 + 8 项均通过，不重复计数。

### 跨块断言与独立读回

| 场景 | 正向预期与实测 | 反向预期与实测 | 本层判定 |
|---|---|---|---|
| [QRY-01-02](QRY-01-VERIFICATION.md#19-2026-12-25-la11-跨块复验) / TEST-26 | fixed_snapshot 对照整版工具输出、轮次回答前缀及条目拼页全文，带引号或空格分离的说明、MY_DATA 均保留。offline_versions 和 offline_pages 移除合成来源后由独立进程读回两版问答、工具和图片引用 | 14 组工具输出、5 组跨块消息、4 组元数据和 1 组空值键均经 Published 打开，整版投影、轮次和条目页全部拒读，存储字节不变。覆盖多字节及逗号前缀、跨块协议与标记、参数内协议和说明后真实载荷 | 通过 |
| QRY-03-01 / TEST-27、TEST-28 | 新版发布后原快照续读，空轮、特殊 ID 导航、问答与工具顺序、UTF-8 分段字节和截断位置符合预期 | 换版、换查询或撤权续读均拒绝。历史指令未创建标记，身份与存储文件未变 | 通过 |
| [ENT-02-03](ENT-02-VERIFICATION.md#19-2026-12-25-la11-跨块复验) / TEST-01 | 合法翻页退出 0，分隔符后位置参数保真 | invalid_arguments 十二组退出 2 且未分派，offline_pages 独立进程三组各退出 2 并返回单个失败 JSON | 通过 |

仅验证上述明文及一层 JSON 字符串样本。显式媒体类型紧贴前缀仍保守拒读。未覆盖任意多重编码、正式配置与解锁、真实宿主、Sync App Server RPC 或跨来源聚合。三项仍为部分实现、正式验收受阻，统计不变。

相对 866f407 按新增侧手写非空行计，生产 507、测试 480，分别超 127、225，合计 987，超预算 352 行。较第 7 轮净增生产 31、测试 13 行，用于记录块起点、限定参数范围和三入口正反对照。

## 9. 2026-12-25 LA11 协议解析复验

基线 `866f4078bf0621524e9f5d0e888a57cbf1452a6d`，返修起点 `f2c1060c71d48a2aa49c09caff1a6cf242886a2e`，被测 crates 树 `c17fbbc9a1aabecb27feb9bcc28c1e0330a03dcd`。沿用[第 8 轮](#8-2026-12-25-la11-跨块复验)隔离条件。Linux x86_64，rustc 1.99.1，Node.js 22.23.2，pnpm 12.15.0，临时 CODEX_HOME，合成来源、单项目明文 Local 和默认遮盖。CARGO_NET_OFFLINE=true，CARGO_BUILD_JOBS 和 RUST_TEST_THREADS 均为 2。

1. 旧实现加入两个原始样本，根目录 `pnpm run test:rust --test history` 退出 101，6 通过、2 失败。residual_urls 放行引号内有分号的载荷，fixed_snapshot 拒读含 image/png 的 metadata 说明。改为从协议起点并行推进有限状态，初测 7 通过、1 失败，补回分散空格媒体名的保护后 8 项通过。
2. `pnpm run test:rust --test history --test archive` 扩展后退出 101，18 通过、2 失败。双层 JSON 漏检，扩展的说明超出预览剩余字节。改为迭代检查转义字符串并缩短预览前的问题，保留截断对照，history 9 项通过。
3. 最终树执行 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust` 均退出 0，168 通过、0 失败。owned_service 和 official_projects 缺专用启动器和指定官方二进制，忽略 2 项。服务库、服务 local、CLI 库、主程序、projects、setup 和三包文档测试共 9 个目标实际运行 0 项。新建临时 CODEX_HOME 后 `unshare -Urn pnpm run test:rust --test archive --test history` 断网复跑 11 + 9 项通过，不重复计数。

### 协议解析断言与独立读回

| 场景 | 正向预期与实测 | 反向预期与实测 | 本层判定 |
|---|---|---|---|
| [QRY-01-02](QRY-01-VERIFICATION.md#20-2026-12-25-la11-协议解析复验) / TEST-26 | [offline_media_boundaries](../../../crates/macaron-cli/tests/archive.rs) 移除合成来源后，read、turns、items 独立进程均保留普通 MIME 说明，退出 0。offline_versions 和 offline_pages 读回两版问答、命令和图片引用 | 三命令对带分号文件名的载荷均退出 1，失败 JSON 无载荷。另有 17 组工具输出、5 组引号与嵌套输入、6 组跨块、4 组元数据、1 组空值键，共 33 组均可经 Published 打开，整版投影、轮次和条目均拒读，存储字节不变。覆盖逗号、分号、转义引号与反斜线、中文、双层 JSON、参数内协议和 4096 次重复片段 | 通过 |
| QRY-03-01 / TEST-27、TEST-28 | [fixed_snapshot](../../../crates/macaron-cli/tests/history.rs) 对照整版工具输出、轮次回答前缀和条目拼页全文。发布新版后原快照续读，特殊 ID、空轮、条目顺序、UTF-8 字节范围、截断和末页符合预期 | 换版、换查询或撤权后续读拒绝。历史指令未创建标记，身份与存储文件不变 | 通过 |
| [ENT-02-03](ENT-02-VERIFICATION.md#20-2026-12-25-la11-协议解析复验) / TEST-01 | 合法分页退出 0，分隔符后参数保真 | invalid_arguments 十二组退出 2 且未分派，offline_pages 独立进程三组退出 2，各返回单个失败 JSON | 通过 |

仅验证上述明文与 JSON 样本。紧贴前缀且带连续显式媒体类型的载荷仍保守拒读。未验证任意编码、正式配置与解锁、真实宿主、Sync App Server RPC 或跨来源聚合。三项仍为部分实现、正式验收受阻，统计不变。

相对 866f407 按新增侧手写非空行计，生产 555、测试 531，分别超 175、276，合计 1086，超预算 451 行。较第 8 轮净增生产 48、测试 51 行，用于正向解析、嵌套转义检查与三入口对照。

根目录 `pnpm check:repo` 通过，检查 1916 个本地链接及格式。`pnpm check:commit --title` 校验候选标题通过。
