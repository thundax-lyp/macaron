# QRY-03 固定版本的历史页验收证据

[需求](../../10-requirements/REQUIREMENTS.md#req-qry-03) · [验收分册](../READINESS-QUERY.md#qry-03) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

[同请求权限与最新快照复用](#38-2026-12-29-同请求权限与最新快照复用)及[受限视图发布头复核](#39-2026-12-29-受限视图发布头复核)为最新开发复验。前轮结果见下文，仍缺大库每页全扫性能评估。

[双来源聚合与缺失引用](#33-2026-12-28-双来源聚合与缺失引用)补齐 macOS Local 开发层双端检索和撤权对照。

[请求内复用与完整分页](#32-2026-12-28-请求内复用与完整分页)复验授权、同版证明与长 ID 跨页读回。

[授权共存与来源失联](#31-2026-12-28-授权共存与来源失联)复核 CLI 和 RPC 先后授权，以及无关来源失联时的固定版本读回。

[双项目断源与撤权](#30-2026-12-28-双项目断源与撤权)在[整合基线](#29-2026-12-28-来源策略整合复验)上增加了明确授予的多项目阅读与只读检索。仅开发验证，未完成正式验收。

[跨项目检索开发验证](#28-2026-12-28-跨项目检索开发验证)仅作分层补证，不变更验收结论。

[LV01 本轮实测](#lv01-macos-2026-12-25)，双平台验收受阻。

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| <a id="sample-qry-03-01"></a>QRY-03-01 | macOS 正式 Local 数据 RPC v1 子集 | 通过 | [续页范围复验](#27-2026-12-25-续页范围复验)、[许可隔离复验](#26-2026-12-25-rpc-许可隔离)、[独立客户端](#25-2026-12-25-local-rpc-v1) 发布新版后原游标仍定位旧版，断源逐页对照 CLI，未执行历史命令。 | 跨来源聚合、超长工具结果和选主前后对照 |
| QRY-03-01 | macOS 正式 Local CLI 同机子集 | 通过 | [联合确认与断源复验](#24-2026-12-25-联合确认与断源复验) 绝对路径命令探针已做阳性对照，拼页与整读均未执行。[正式配置断源读回](#23-2026-12-25-正式配置断源读回) | 补跨来源聚合和选主前后对照 |
| QRY-03-01 | Linux 单项目 Local | 受阻 | [终端状态与年份边界](#9-2026-12-25-la10-终端状态与年份边界)越界时间排在有效时间之后，筛选时列为缺口。[时间过滤与分页](#8-2026-12-25-la10-时间过滤与分页)命中与时间缺口共用页额度，续页固定发布边界。[整合与排序](#7-2026-12-25-la10-整合与排序)会话按更新时间倒序，同时间按 ID 升序，发布新版后原页顺序不变，逐项读回固定版本，换版或收窄许可后拒绝续页。[引号转义复验](#22-2026-12-25-la11-引号转义复验)正文分页与指令隔离本层通过。 | 补正式 RPC 和真实宿主 |
| QRY-03-01 | macOS Local 双项目 | 受阻 | [第 30 轮](#30-2026-12-28-双项目断源与撤权)开发层复核追加版本、工具长输出与游标 | 补正式候选验收 |
| <a id="sample-qry-03-02"></a>QRY-03-02 | 多来源 | 受阻 | [第 28 轮](#28-2026-12-28-跨项目检索开发验证) Core 判同与分叉，[第 30 轮](#30-2026-12-28-双项目断源与撤权)按版核对两张图片，[第 33 轮](#33-2026-12-28-双来源聚合与缺失引用)开发层双来源同版与分叉读回 | 补正式候选和选主对照 |

## 2. 2026-12-25 LA10

QRY-03-01 / TEST-27、TEST-28 列表子集，CLI 补证。共用[构建、隔离、失败与复跑计数](QRY-01-VERIFICATION.md#13-2026-12-25-la10)。[list_pages_keep_original_versions](../../../crates/macaron-cli/tests/archive.rs) 预置 a、b、c，更新时间均为 7，按发布回执和预置回答独立对照。每次命令启动新进程。

| 方向 | 预期 | 实测与读回 | 判定 |
|---|---|---|---|
| 正向 | 首查后发布新版不改变原顺序 | 发布 one、two，快照与 two 的会话均取 1 条。再发布 three，重查首页为 three，原快照页依次 two、one。原会话页依次 a、b、c，各自引用 two，逐项打开回答均为 two，末页游标为 null | 本层通过 |
| 反向 | 改条件、换版或缩小授权不得沿用游标 | 加时间、标题或换至新版均退出 1。授权缩至 a 后旧快照游标退出 1，重查只计 1 个会话 | 本层通过 |

仅覆盖预置单项目列表及打开固定版本。未验证正文分页和多来源行为。

## 3. 2026-12-25 LA10 列表复验

QRY-03-01 / TEST-27、TEST-28。共用[环境、命令和计数](QRY-01-VERIFICATION.md#14-2026-12-25-la10-列表复验)。[替换用例](../../../crates/macaron-cli/tests/archive/listing.rs)按预置顺序和发布回执独立核对。首查后发布第三版并断源，重查首页为第三版，原快照页仍为第二、第一版。第二版逐页恰好一条，按 a、b、c 使用返回的三个标识独立打开，依次读到 reply-a、reply-b、reply-c，末页无游标。改变时间、标题、版本或权限均拒绝续页。只允许 b 的图片时第二版只列 b，单读 a 失败。均符合预期。CLI 补证通过，正文分页、多来源与 RPC 缺口不变。

## 4. 2026-12-25 LA10 主线整合

QRY-03-01 / TEST-27、TEST-28。沿用[第 3 轮](#3-2026-12-25-la10-列表复验)预期。发布新版后原页仍只列第二、第一版，逐项打开第二版 a、b、c 的回答分别为 reply-a、reply-b、reply-c。换版、改条件或撤权后续页退出 1。[构建、隔离和复跑计数](QRY-01-VERIFICATION.md#15-2026-12-25-la10-主线整合)。Linux CLI 子集符合预期，正式验收缺口不变。

## 5. 2026-12-25 LA10 导航与时间范围

QRY-03-01 / TEST-27、TEST-28。[构建、隔离、命令与计数](QRY-01-VERIFICATION.md#16-2026-12-25-la10-导航与时间范围)。按[第 4 轮](#4-2026-12-25-la10-主线整合)预期复跑 [list_pages_keep_original_versions](../../../crates/macaron-cli/tests/archive/listing.rs)。以三次发布回执为独立对照，每页一项。发布第三版后断源，新首页为第三版，旧页依次第二、第一版。第二版会话依次 a、b、c，无重复，末页游标为空。按列表引用独立打开，回答分别为 reply-a、reply-b、reply-c。改标题、时间、版本或收窄权限后旧游标均退出 1。仅允许 b 的图片时只列 b，单读 a 退出 1。列表子集符合预期，RPC、正文分页、截断续读、指令隔离和多来源待验。

## 6. 2026-12-25 LA10 会话时间复验

QRY-03-01 / TEST-27、TEST-28 列表子集。共用[第 17 轮构建、隔离、命令与计数](QRY-01-VERIFICATION.md#17-2026-12-25-la10-会话时间复验)。按[第 5 轮](#5-2026-12-25-la10-导航与时间范围)复跑 [list_pages_keep_original_versions](../../../crates/macaron-cli/tests/archive/listing.rs)。独立对照三次发布回执和预置回答，页大小为 1。首查后发布第三版并断源，新首页为第三版，原快照页仍依次为第二、第一版。第二版会话依次为 a、b、c，各一次，末页游标为空。逐项按列表引用另起进程打开，版本均为第二版，回答依次为 reply-a、reply-b、reply-c。

更换时间、标题、版本或收窄许可后旧游标均退出 1。仅 b 有图片许可时，从第 7 秒起只列 b，单读 a 退出 1。[时间范围反例及返修](ENT-02-VERIFICATION.md#17-2026-12-25-la10-会话时间复验)通过。仅 CLI 列表补证通过，RPC、正文分页、截断续读、指令隔离与多来源待验。

## 7. 2026-12-25 LA10 整合与排序

QRY-03-01 / TEST-27、TEST-28。共用[第 18 轮构建、隔离、命令和计数](QRY-01-VERIFICATION.md#18-2026-12-25-la10-整合与排序)。[分页用例](../../../crates/macaron-cli/tests/archive/listing.rs)在工作区和断网环境均通过。

| 断言 | 独立预期与实测 | 判定 |
|---|---|---|
| 不同更新时间 | threads_sort_by_update_before_id_across_pages 按 a、b、c 输入，时间分别为 Unix 第 7、9、8 秒。发布后移除来源及合成程序，每页 1 项，实测 b 9、c 8、a 7，末页游标为空。每项快照与版本 ID 均等于发布回执，按列表引用另起进程打开，回答依次为 reply-b、reply-c、reply-a | 本层通过 |
| 同时间与固定版本 | 按[第 6 轮](#6-2026-12-25-la10-会话时间复验)对照三次发布回执。新首页为第三版，旧页仍为第二、第一版。第二版会话均为第 7 秒，依次 a、b、c 各一次，逐项打开均为第二版对应回答 | 本层通过 |
| 失效保护 | 换时间、标题、版本或收窄许可，旧游标均退出 1。仅 b 保留图片许可时单读 a 退出 1 | 本层通过 |

仅覆盖 CLI 列表。RPC、正文分页、截断续读、指令隔离及多来源仍待验。

## 8. 2026-12-25 LA10 时间过滤与分页

QRY-03-01 / TEST-27、TEST-28。共用[第 19 轮构建、失败对照与复验](QRY-01-VERIFICATION.md#19-2026-12-25-la10-时间过滤与分页)。[旧清单用例](../../../crates/macaron-cli/tests/archive.rs)按预置 ID 和发布回执核对，工作区和断网复跑一致。

| 断言 | 预期与实测 | 判定 |
|---|---|---|
| 全部时间未知 | 指定旧快照，until 为 2000-01-01，每页限 1。两页 items 均空，unknownTime 依次仅 a、仅 b，末页游标为空 | 本层通过 |
| 已知和未知混排 | since 为 1970-01-01，默认页包含第二版和第一版缺口。限 1 后首页仅第二版，发布第三版再续页，仅见第一版缺口，游标为空 | 本层通过 |
| [排序和授权](../../../crates/macaron-cli/tests/archive/listing.rs) | 复跑[第 7 轮](#7-2026-12-25-la10-整合与排序)，不同时间 b、c、a，同时间 a、b、c 各一次，逐项打开原版回答。换时间、标题、版本或收窄许可后拒绝续页 | 本层通过 |

未做千版负载测试。范围内与时间未知成员仍逐次验证可读性。RPC、正文长页、截断续读与指令隔离待验。

## 9. 2026-12-25 LA10 终端状态与年份边界

QRY-03-01 / TEST-27、TEST-28。共用[第 20 轮构建、失败对照和命令](QRY-01-VERIFICATION.md#20-2026-12-25-la10-终端状态与年份边界)。Linux 断源 Local [五会话对照](../../../crates/macaron-cli/tests/archive/listing.rs)每页限 1，预期和实测均为 e、c、d、a、b，各一次。前三项分别为 UTC 9999 年末秒、Unix 秒 8、0000 年首秒。a 比上界晚一秒，b 比下界早一秒，均返回 null。逐项按列表 ID 打开，时间与列表一致，回答均为对应的 reply-ID。

将两个有效端点用作 since 和 until，仅返回 c、d，缺口依次为 a、b。复跑[第 8 轮](#8-2026-12-25-la10-时间过滤与分页)的发布中续页、同时间排序、许可收窄和换版拒绝。缺失和越界创建时间均在发布第三版后仅续出第一版缺口。工作区和断网专项本层通过。RPC、长正文分页、截断续读及指令隔离仍待验。

## 10. 2026-12-25 LA11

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

## 11. 2026-12-25 LA11 整合复验

被测版本为 `875ba7f38d857ede84d7bd4c5c4a5a0cc92cebca` 整合 `e60abf80b2bcd2eb028f166b3923bc203c707b42`，crates 树 `055afb681237756de19e84bf03badcca1971c57d`。沿用[第 10 轮](#10-2026-12-25-la11)的场景、环境、临时目录隔离和复跑配置。合成轮次改为 `-t`，为归档命令添加合成工作目录，独立预期仍省略该字段。

根目录依次运行 `pnpm run check:rust`、`pnpm run build:rust`、`pnpm run test:rust`，均退出 0。158 项通过，0 失败，忽略 2 项（需外部启动的 owned_service 和需官方二进制的 official_projects），8 个零测试目标同第 10 轮。`unshare -Urn pnpm run test:rust --test archive --test history` 断网复跑 10 + 4 项全部通过，计入上述 158 项。
在根目录执行 `pnpm check:repo`，1820 个本地链接与格式检查通过。`pnpm check:commit --title` 校验本轮整合标题通过。

### 整合断言与独立读回

| 场景 | 正向预期与实测 | 反向预期与实测 | 本层判定 |
|---|---|---|---|
| QRY-03-01 / TEST-27、TEST-28 | fixed_snapshot 按终端提示用 `--` 展开 `-t`，插入第二版后按旧游标读空轮并拼回第一版 u、x、v。UTF-8 起止、截断提示、末页与独立预期相符 | 字节对照排除 cwd 和新版回答。错版、错命令、时间范围变化及撤权拒读。控制符未直出，历史命令未产生标记，身份及存储文件不变 | 通过 |
| QRY-01-02 / TEST-26 | offline_versions 和 offline_pages 在备份后移除合成来源，独立进程重开 Local，核对两版问答、工具和图片引用 | 撤权续页退出 1，文件不变。tool_attachments 拒绝引用错位与未知载荷，未输出附件原文 | 通过 |
| ENT-02-03 / TEST-01 | option_like_turn 将分隔符后的 `--json` 解析为轮次，未开启 JSON 选项 | invalid_arguments 九组退出 2 且未分派。offline_pages 独立进程复核其中三组，退出 2 且仅返回一个失败 JSON | 通过 |

沿用第 10 轮限制，未覆盖正式配置、真实宿主、解锁及 RPC 主测，三项正式验收仍受阻。

### 变更规模

相对 e60abf8，按 Git 差异新增侧非空行逐行计入新增与修改，排除文档。生产 389 行（archive 21、args 18、history 344、lib 2、main 4），比估算多 9 行。测试 363 行（archive 72、history 291），多 108 行。合计 752 行，比 635 行多 117 行。偏差主要来自断源独立进程与文件对照、附件投影拒绝路径、撤权续页及特殊轮次参数回归。

## 12. 2026-12-25 LA11 导航复验

被测提交 `92dda37273d863e5a0f38688c5796f1bb543b31d` 加 CLI 源码和测试各一份 history.rs 修改，crates 树 `dbb46b05486605d27b9ace33213b373665e87e1f`。沿用[第 11 轮](#11-2026-12-25-la11-整合复验)的 Linux x86_64、单项目明文 Local、合成来源、默认遮盖及独立对照。rustc 1.99.1、Node.js 22.23.2、pnpm 12.15.0。新增两种相近轮次 ID、普通标记文本和残留数据 URL。

根目录使用独立临时 CODEX_HOME、CARGO_BUILD_JOBS=2、RUST_TEST_THREADS=2。依次执行 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust`，均退出 0。158 项通过，0 失败，忽略 2 项及 8 个零测试目标同第 11 轮。另起临时 CODEX_HOME，增加 CARGO_NET_OFFLINE=true，运行 `unshare -Urn pnpm run test:rust --test archive --test history`，退出 0，10 + 4 项通过，已计入工作区总数。

根目录 `pnpm check:repo` 通过，检查 1825 个本地链接及格式。`pnpm check:commit --title` 校验本轮候选标题通过。

### 导航断言与独立读回

| 场景 | 正向预期与实测 | 反向预期与实测 | 本层判定 |
|---|---|---|---|
| QRY-03-01 / TEST-27、TEST-28 | fixed_snapshot 用清空环境的 sh 解析展开提示，以 NUL 分隔核对参数。含前导连字符、单引号、空格和 U+202E 的 ID 原样还原。发布第二版后旧游标仍读到含字面反斜杠的空轮。逐页拼接第一版 u、x、v，截断、UTF-8 字节范围、内容与末页均符合独立预期 | 提示未直出方向控制符。换版、换命令、改变时间范围或撤权拒读。历史命令未生成标记，身份和存储文件逐字节不变 | 通过 |
| QRY-01-02 / TEST-26 | offline_versions、offline_pages 备份后移除合成来源，以独立进程读回两版问答、工具和图片引用。fixed_snapshot 保留问题和工具输出中大小写不同的普通 `;base64,` 文本 | tool_attachments 仅拼出两处引用，无样本载荷，混合大小写且带参数的残留数据 URL、错位引用和未知载荷均拒绝。撤权续页退出 1，文件不变 | 通过 |
| ENT-02-03 / TEST-01 | option_like_turn 将分隔符后的 `--json` 保留为轮次。fixed_snapshot 的导航参数指向原快照和原轮次 | invalid_arguments 九组退出 2 且未分派。offline_pages 独立进程复核三组，均退出 2 并返回单个失败 JSON | 通过 |

本轮仍限预置配置和合成来源。正式配置、解锁、真实宿主、跨来源与 Sync App Server RPC 未覆盖，三项正式验收仍受阻。

### 手写变更复核

相对共同祖先 `e60abf80b2bcd2eb028f166b3923bc203c707b42`，按 Git 差异新增侧手写非空行统计，修改计一次，排除文档。生产 404 行（archive 21、args 18、history 359、lib 2、main 4），比 380 多 24 行。测试 384 行（archive 72、history 312），比 255 多 129 行。合计 788 行，比 635 多 153 行。除第 11 轮的附件保护、断源进程、撤权和文件对照外，本轮增加数据 URL 判别、特殊 ID 参数还原及实际 shell 解析回归，分别增加生产 15 行、测试 21 行。

## 13. 2026-12-25 LA11 主线返修复验

被测构建为 `cef40a51a670bc68ae66bcaf1cab5588335632e2` 合入 `866f4078bf0621524e9f5d0e888a57cbf1452a6d` 后的 crates 树 `10a4e2153ae6db251acf1f8c49b9b4bf0f262b9a`。共享入口保留 macOS 备份预览分派。沿用[第 12 轮](#12-2026-12-25-la11-导航复验)的 Linux x86_64、rustc 1.99.1、Node.js 22.23.2、pnpm 12.15.0、预置单项目明文 Local、默认遮盖和合成来源。新增前导连字符会话、跨文本块及元数据残留载荷样本。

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

## 14. 2026-12-25 LA11 投影返修复验

基线 `866f4078bf0621524e9f5d0e888a57cbf1452a6d`，在 `9fec9245b7b08236d7d145c6a9238244bc148e03` 上返修，被测 crates 树 `d950cc4812f7201a20161567bc072dc46d3bf04f`。沿用[第 13 轮](#13-2026-12-25-la11-主线返修复验)的 Linux x86_64、rustc 1.99.1、Node.js 22.23.2、pnpm 12.15.0、临时独立 CODEX_HOME、合成会话和单项目明文 Local 默认遮盖。构建和测试并行度均为 2，设置 CARGO_NET_OFFLINE=true。

修复前运行 `pnpm run test:rust --test history url` 退出 101，2 通过、2 失败。residual_urls 和 null_key_url 分别复现分号后空格和嵌套空值字段名使轮次页放行。修复后根目录 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust` 均退出 0，166 通过、0 失败。owned_service 和 official_projects 仍缺启动器和指定官方二进制，忽略 2 项。与上轮相同的 9 个目标实际运行 0 项。更换临时 CODEX_HOME 后执行 `unshare -Urn pnpm run test:rust --test archive --test history`，断网通过 10 + 8 项，未重复计数。候选标题通过 `pnpm check:commit --title`。

| 场景 | 预期与独立读回 | 本层判定 |
|---|---|---|
| QRY-01-02 / TEST-26 | 7 组工具输出覆盖空白、大小写、参数、百分号编码载荷、片段及 JSON 转义键和值，另有 1 组嵌套空值键。连同 2 组拼接消息和 4 组元数据，14 组合成快照发布后均可由 Published 打开，整版投影、轮次页和条目页均拒读，存储逐字节不变。offline_versions、offline_pages 移除来源后仍读回两版问答、工具和图片引用，撤权拒读 | 通过 |
| QRY-03-01 / TEST-27、TEST-28 | fixed_snapshot 在换版后按旧游标拼回原条目，顺序、字节范围、截断及原文对照一致。独立标记、引号内空载荷、仅片段和不同编码名称正常展示。历史命令未生成文件，身份及存储不变 | 通过 |
| ENT-02-03 / TEST-01 | 合法导航仍可读，invalid_arguments 十二组均退出 2 且未分派，offline_pages 独立进程三组非法参数退出 2 | 通过 |

检查范围为投影后的字段名、值、拼接消息和展示元数据。附件位置按已校验标识与固定指针重新序列化，去除来源键。对含转义的完整 JSON 文本额外解码一层，未验证任意多重编码。正式 RPC、真实宿主、正式配置与解锁、跨来源仍未覆盖，正式验收受阻。

相对 866f407 沿用新增侧手写非空行口径，生产 457、测试 453，分别超 77、198，合计 910，超预算 275 行。较上轮新增生产 30、测试 29 行，用于规范化检测、序列化文本及三入口拒读对照。

## 15. 2026-12-25 LA11 文本边界复验

基线 `866f4078bf0621524e9f5d0e888a57cbf1452a6d`，在 `3b18800474592ef469360c4dd6df515567c9234f` 上返修，被测 crates 树 `c1edd2e7079ae2a6d68c916a1f651eabda5f3f7a`。沿用[第 14 轮投影复验及前版失败记录](#14-2026-12-25-la11-投影返修复验)的 Linux x86_64、rustc 1.99.1、Node.js 22.23.2、pnpm 12.15.0、临时 CODEX_HOME、合成来源和隔离单项目明文 Local 默认遮盖。设置 CARGO_NET_OFFLINE=true、CARGO_BUILD_JOBS=2、RUST_TEST_THREADS=2。

新增样本后在旧实现运行 `pnpm run test:rust --test history`，Cargo 退出 101，6 通过、2 失败。fixed_snapshot 的普通说明导致整版拒读，residual_urls 的转义载荷被重复字段覆盖后轮次页错误放行。返修后 history 8 项通过，补入换行边界后执行根目录 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust` 均退出 0，166 通过、0 失败。owned_service 和 official_projects 缺专用启动器和指定官方二进制，忽略 2 项。服务库、服务 local、CLI 库、主程序、projects、setup 和三包文档测试共 9 个目标实际运行 0 项。更换临时 CODEX_HOME 后 `unshare -Urn pnpm run test:rust --test archive --test history` 断网复跑 10 + 8 项通过，不重复计数。

### 文本边界断言与独立读回

| 场景 | 正向预期与实测 | 反向预期与实测 | 本层判定 |
|---|---|---|---|
| [QRY-01-02](QRY-01-VERIFICATION.md#26-2026-12-25-la11-文本边界复验) / TEST-26 | fixed_snapshot 在整版投影对照工具输出、轮次摘要对照回答前缀、条目拼页对照两者全文，metadata 和 MY_DATA 说明均保留。offline_versions 和 offline_pages 断源后独立进程读回两版问答、工具和图片引用 | 11 组工具输出含重复键遮蔽的转义值、嵌套转义键、换行后协议和普通说明后的独立协议，另有空值键 1 组、拼接 2 组和元数据 4 组。18 组均经 Published 打开，整版投影、轮次和条目页均拒读，存储字节不变。撤权续读拒绝 | 通过 |
| QRY-03-01 / TEST-27、TEST-28 | 发布新版后旧快照续读，特殊 ID 导航、空轮、问答与工具顺序、UTF-8 分段字节、截断提示和末页与预期一致 | 换版或改变查询条件拒读。历史命令未生成标记，身份和存储文件不变 | 通过 |
| [ENT-02-03](ENT-02-VERIFICATION.md#26-2026-12-25-la11-文本边界复验) / TEST-01 | 合法分页退出 0，分隔符后保留原参数 | invalid_arguments 十二组退出 2 且未分派，offline_pages 独立进程三组退出 2，各返回单个失败 JSON | 通过 |

JSON 文本逐个检查一层字符串，保留显示字节。为防跨块拼接泄露，紧贴前缀且带显式媒体类型的载荷仍保守拒读。未验证任意多重编码、正式配置和解锁、真实宿主、Sync App Server RPC 或跨来源聚合，正式验收仍受阻。

相对 866f407 按新增侧手写非空行统计，修改计一次，排除文档。生产 476、测试 467，分别超 96、212，合计 943，超预算 308 行。较第 14 轮净增生产 19、测试 14 行，用于协议边界、逐字符串解码及三入口对照。

根目录 `pnpm check:repo` 通过，检查 1900 个本地链接及格式。三项仍为部分实现、正式验收受阻，统计不变。`pnpm check:commit --title` 校验候选标题通过。

## 16. 2026-12-25 LA11 跨块复验

基线 `866f4078bf0621524e9f5d0e888a57cbf1452a6d`，返修起点 `a183d0f0b25a1c1177d7d04f25e8c310539d5f2e`，被测 crates 树 `b8743aac12ea922447ebc8fe61756280c46abff5`。沿用[第 15 轮](#15-2026-12-25-la11-文本边界复验)的 Linux x86_64、rustc 1.99.1、Node.js 22.23.2、pnpm 12.15.0、临时 CODEX_HOME、合成来源和隔离单项目明文 Local 默认遮盖。CARGO_NET_OFFLINE=true，CARGO_BUILD_JOBS 和 RUST_TEST_THREADS 均为 2。

根目录 `pnpm run test:rust --test history` 在旧实现上 6 通过、2 失败，退出 101。fixed_snapshot 拒读分离说明，split_url 放行紧贴前缀的跨块无媒体类型载荷。初修后 8 项通过。初次 `pnpm check:rust` 因新增断言格式退出 1，格式化后通过。扩展参数内含协议的反例后，初修版 residual_urls 失败，7 通过、1 失败，退出 101。改为从标记回查连续参数并保留块起点后，`pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust` 均退出 0，166 通过、0 失败。owned_service 和 official_projects 缺专用启动器和指定官方二进制，忽略 2 项。服务库、服务 local、CLI 库、主程序、projects、setup 和三包文档测试共 9 个目标实际运行 0 项。更换临时 CODEX_HOME 后 `unshare -Urn pnpm run test:rust --test archive --test history` 断网复跑 10 + 8 项均通过，不重复计数。

### 跨块断言与独立读回

| 场景 | 正向预期与实测 | 反向预期与实测 | 本层判定 |
|---|---|---|---|
| [QRY-01-02](QRY-01-VERIFICATION.md#27-2026-12-25-la11-跨块复验) / TEST-26 | fixed_snapshot 对照整版工具输出、轮次回答前缀及条目拼页全文，带引号或空格分离的说明、MY_DATA 均保留。offline_versions 和 offline_pages 移除合成来源后由独立进程读回两版问答、工具和图片引用 | 14 组工具输出、5 组跨块消息、4 组元数据和 1 组空值键均经 Published 打开，整版投影、轮次和条目页全部拒读，存储字节不变。覆盖多字节及逗号前缀、跨块协议与标记、参数内协议和说明后真实载荷 | 通过 |
| QRY-03-01 / TEST-27、TEST-28 | 新版发布后原快照续读，空轮、特殊 ID 导航、问答与工具顺序、UTF-8 分段字节和截断位置符合预期 | 换版、换查询或撤权续读均拒绝。历史指令未创建标记，身份与存储文件未变 | 通过 |
| [ENT-02-03](ENT-02-VERIFICATION.md#27-2026-12-25-la11-跨块复验) / TEST-01 | 合法翻页退出 0，分隔符后位置参数保真 | invalid_arguments 十二组退出 2 且未分派，offline_pages 独立进程三组各退出 2 并返回单个失败 JSON | 通过 |

仅验证上述明文及一层 JSON 字符串样本。显式媒体类型紧贴前缀仍保守拒读。未覆盖任意多重编码、正式配置与解锁、真实宿主、Sync App Server RPC 或跨来源聚合。三项仍为部分实现、正式验收受阻，统计不变。

相对 866f407 按新增侧手写非空行计，生产 507、测试 480，分别超 127、225，合计 987，超预算 352 行。较第 15 轮净增生产 31、测试 13 行，用于记录块起点、限定参数范围和三入口正反对照。

## 17. 2026-12-25 LA11 协议解析复验

基线 `866f4078bf0621524e9f5d0e888a57cbf1452a6d`，返修起点 `f2c1060c71d48a2aa49c09caff1a6cf242886a2e`，被测 crates 树 `c17fbbc9a1aabecb27feb9bcc28c1e0330a03dcd`。沿用[第 16 轮](#16-2026-12-25-la11-跨块复验)隔离条件。Linux x86_64，rustc 1.99.1，Node.js 22.23.2，pnpm 12.15.0，临时 CODEX_HOME，合成来源、单项目明文 Local 和默认遮盖。CARGO_NET_OFFLINE=true，CARGO_BUILD_JOBS 和 RUST_TEST_THREADS 均为 2。

1. 旧实现加入两个原始样本，根目录 `pnpm run test:rust --test history` 退出 101，6 通过、2 失败。residual_urls 放行引号内有分号的载荷，fixed_snapshot 拒读含 image/png 的 metadata 说明。改为从协议起点并行推进有限状态，初测 7 通过、1 失败，补回分散空格媒体名的保护后 8 项通过。
2. `pnpm run test:rust --test history --test archive` 扩展后退出 101，18 通过、2 失败。双层 JSON 漏检，扩展的说明超出预览剩余字节。改为迭代检查转义字符串并缩短预览前的问题，保留截断对照，history 9 项通过。
3. 最终树执行 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust` 均退出 0，168 通过、0 失败。owned_service 和 official_projects 缺专用启动器和指定官方二进制，忽略 2 项。服务库、服务 local、CLI 库、主程序、projects、setup 和三包文档测试共 9 个目标实际运行 0 项。新建临时 CODEX_HOME 后 `unshare -Urn pnpm run test:rust --test archive --test history` 断网复跑 11 + 9 项通过，不重复计数。

### 协议解析断言与独立读回

| 场景 | 正向预期与实测 | 反向预期与实测 | 本层判定 |
|---|---|---|---|
| [QRY-01-02](QRY-01-VERIFICATION.md#28-2026-12-25-la11-协议解析复验) / TEST-26 | [offline_media_boundaries](../../../crates/macaron-cli/tests/archive.rs) 移除合成来源后，read、turns、items 独立进程均保留普通 MIME 说明，退出 0。offline_versions 和 offline_pages 读回两版问答、命令和图片引用 | 三命令对带分号文件名的载荷均退出 1，失败 JSON 无载荷。另有 17 组工具输出、5 组引号与嵌套输入、6 组跨块、4 组元数据、1 组空值键，共 33 组均可经 Published 打开，整版投影、轮次和条目均拒读，存储字节不变。覆盖逗号、分号、转义引号与反斜线、中文、双层 JSON、参数内协议和 4096 次重复片段 | 通过 |
| QRY-03-01 / TEST-27、TEST-28 | [fixed_snapshot](../../../crates/macaron-cli/tests/history.rs) 对照整版工具输出、轮次回答前缀和条目拼页全文。发布新版后原快照续读，特殊 ID、空轮、条目顺序、UTF-8 字节范围、截断和末页符合预期 | 换版、换查询或撤权后续读拒绝。历史指令未创建标记，身份与存储文件不变 | 通过 |
| [ENT-02-03](ENT-02-VERIFICATION.md#28-2026-12-25-la11-协议解析复验) / TEST-01 | 合法分页退出 0，分隔符后参数保真 | invalid_arguments 十二组退出 2 且未分派，offline_pages 独立进程三组退出 2，各返回单个失败 JSON | 通过 |

仅验证上述明文与 JSON 样本。紧贴前缀且带连续显式媒体类型的载荷仍保守拒读。未验证任意编码、正式配置与解锁、真实宿主、Sync App Server RPC 或跨来源聚合。三项仍为部分实现、正式验收受阻，统计不变。

相对 866f407 按新增侧手写非空行计，生产 555、测试 531，分别超 175、276，合计 1086，超预算 451 行。较第 16 轮净增生产 48、测试 51 行，用于正向解析、嵌套转义检查与三入口对照。

根目录 `pnpm check:repo` 通过，检查 1916 个本地链接及格式。`pnpm check:commit --title` 校验候选标题通过。

## 18. 2026-12-25 LA11 列表与阅读复验

### 版本与验证条件

返修起点 `30635529555365983a86c9ec3f422400f1ace238`，整合基线 `7caed97a049bdded26c405f8a2176e4c750e1d38`，实测 crates 树 `7a4cf7f1de70c66ce90d8cf7f2188fab859fb1f7`。Linux x86_64，rustc 1.99.1、Node.js 22.23.2、pnpm 12.15.0。沿用[第 17 轮](#17-2026-12-25-la11-协议解析复验)独立临时 CODEX_HOME、合成来源和私有单项目明文 Local 默认遮盖。CARGO_NET_OFFLINE=true，CARGO_BUILD_JOBS 与 RUST_TEST_THREADS 均为 2。保留 LA10 原轮次，LA11 旧记录顺延八轮。

### 执行与复跑

1. 在整合入口及新增反例后，保留旧扫描实现，从根目录运行 `pnpm run test:rust --test history --test archive`，退出 101，28 通过、2 失败。unmatched_quote 和 residual_urls 均在轮次页错误放行。改为检查相邻引号间的字符串并单独处理子类型空格，`pnpm run test:rust --test history` 10 项通过。
2. 扩充异常转义与空分隔符样本后运行 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust` 均退出 0。180 通过、0 失败。owned_service 和 official_projects 分别缺专用启动器和指定官方程序，忽略 2 项。服务库、服务 local、CLI 库、主程序、projects、setup 和三个包的文档测试共 9 个目标零执行。
3. `unshare -Urn pnpm run test:rust --test archive --test history` 退出 0，断网复跑 20 + 10 项通过，不重复计数。

### 列表与阅读断言及独立读回

| 场景 | 正向预期与实测 | 反向预期与实测 | 判定 |
|---|---|---|---|
| [QRY-01-02](QRY-01-VERIFICATION.md#29-2026-12-25-la11-列表与阅读复验) / TEST-26 | [断源进程](../../../crates/macaron-cli/tests/archive.rs)独立读回两版对话、工具与图片引用，普通 MIME 说明可读。整版与拼页核对命令输出，附件只保留引用 | [投影样本](../../../crates/macaron-cli/tests/history.rs)保留原反例，新增未配对引号后含 Unicode 转义的协议、仅子类型分散、未配对引号后嵌套参数、8192 个转义引号后非法转义再接载荷。四组均可经 Published 打开，整版、轮次及条目投影均拒读，文件字节未变 | CLI 补证通过 |
| QRY-03-01 / TEST-27、TEST-28 | [列表](../../../crates/macaron-cli/tests/archive/listing.rs)在第三版发布后按原游标读取第二、第一版。fixed_snapshot 在新版发布后续读原轮次，逐段比对 UTF-8 字节区间、顺序、截断与拼接全文，末页无游标 | 换版、改条件、撤权均拒绝续页。历史指令未创建标记，身份与存储文件不变 | CLI 补证通过 |
| [ENT-02-03](ENT-02-VERIFICATION.md#29-2026-12-25-la11-列表与阅读复验) / TEST-01 | open_dash_prefixed_ids 从列表取得 `--`、`--json`、`-a`，read、turns、items 终端和 JSON 按原 ID 打开，退出 0 | invalid_arguments 十五组退出 2 且未分派，含三个命令的尾随空分隔符。offline_pages 另起进程核对三组退出 2 和单文档失败 JSON | 入口子集通过 |

### 复杂度与限制

单次 check_text 以 n 个输入字节、k 个块起点计。每层相邻候选只共享边界引号，解析失败也不回扫。解码累计上限 32n 字节，超限保守拒读，极深的无害嵌套也可能被拒。协议状态数受固定标记长度限制，块起点只向前消费，总时间 O(n+k)，额外空间 O(n)。该上界只针对文本检查，每页仍重新授权并验证完整版本。

相对 7caed97 按 Git 新增侧手写非空行统计，生产 579、测试 548，共 1127 行，分别超预算 199、293，合计超 492 行。比第 17 轮统计多 24、17 行，含基线变化、解析保护和组合验证。未验证任意编码、真实宿主、正式配置与解锁、Sync App Server RPC 和多来源聚合。三项仍为部分实现、正式验收受阻。

根目录执行 `pnpm check:repo` 通过，检查 2014 个本地链接及格式。复核需求表共 53 项，29 项待实现、24 项部分实现，53 项正式验收受阻。候选提交标题经 `pnpm check:commit --title` 校验通过。

## 19. 2026-12-25 LA11 命令与媒体复验

### 命令投影与组合边界

基线 `7caed97a049bdded26c405f8a2176e4c750e1d38`，返修起点 `c4be069e086cce200414c87f9af917d62f3f51a1`，实测 crates 树 `73c85a5b29abf8979f925eebb87642c7249dfb7c`。Linux x86_64、rustc 1.99.1、Node.js 22.23.2、pnpm 12.15.0。临时 CODEX_HOME、合成 RPC 来源、单项目私有明文 Local 默认遮盖，构建和测试并行度均为 2。

在隔离目录运行 Codex CLI 0.180.0 的 `codex app-server generate-json-schema --out "$CODEX_HOME/schema"`，退出 0，另有 PATH 别名只读警告。核对 v2/ThreadReadResponse.json。原样本省略 commandActions。四类均要求 type 和 command，read 另要求字符串 name、path，listFiles 可含 path，search 可含 path 和 query，可选字段允许 null，unknown 无额外字段。命令可含 pluginId 和 scriptPath。只检查协议定义，未访问宿主会话。

1. 加入原生字段和组合反例后，旧实现运行 `pnpm run test:rust --test history --test archive`，archive 6 通过、14 失败，退出 101。单跑 `pnpm run test:rust --test history` 10 通过、2 失败，错误接受未知动作和前导空格叠加类型内空格的载荷。初修合跑 31 通过、1 失败，fixed_snapshot 拒绝普通 MIME 说明。保留独立连接词边界后合跑 32 项通过。扩充测试时 cargo fmt 检出样本引号未闭合，修正后重新格式化。
2. 最终树设置 CARGO_NET_OFFLINE=true，根目录 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust` 全部退出 0。182 通过、0 失败，owned_service 缺专用启动器、official_projects 未指定 LA03_CODEX，忽略 2 项。服务库、服务 local、CLI 库和主程序、projects、setup、三包文档测试共 9 个目标零执行。断网 `unshare -Urn pnpm run test:rust --test archive --test history` 退出 0，20 + 12 项通过，不重复计数。

| 场景 | 正向预期与实测 | 反向预期与实测 | 判定 |
|---|---|---|---|
| [QRY-01-02](QRY-01-VERIFICATION.md#30-2026-12-25-la11-命令与媒体复验) / TEST-26 | [offline_pages、offline_versions](../../../crates/macaron-cli/tests/archive.rs) 删除来源后另起进程读回两版问答和引用。read 与 items 的命令一致，四类动作顺序、命令、文件名和查询符合独立预期，终端及 JSON 未展示样本路径。旧样本无动作数组仍可读 | command_metadata 十组非法或残留载荷动作经 Published 可打开，三入口投影拒读，存储不变。offline_media_boundaries 中三个命令对分散子类型后空格和多位置组合均退出 1，无载荷，普通说明退出 0 | CLI 补证通过 |
| QRY-03-01 / TEST-27、TEST-28 | [fixed_snapshot、media_whitespace_matrix](../../../crates/macaron-cli/tests/history.rs) 在新版发布后按原快照逐段核对顺序、字节区间、截断、全文和末页。十处空白有无交叉共 1024 组，每组另测空尾、片段标记和右尖括号，共 3072 次无载荷投影可读 | 每组逐字符起点切成两块并附前缀，共 41984 次载荷投影拒读。另测 4095、4096、4097 字节前缀与参数、标记空白。换版、撤权和跨条件续读失败，标记文件未创建，身份与存储字节不变 | CLI 补证通过 |
| [ENT-02-03](ENT-02-VERIFICATION.md#30-2026-12-25-la11-命令与媒体复验) / TEST-01 | 三命令正常退出 0，特殊 ID 保真 | invalid_arguments 十五组退出 2 未分派，offline_pages 三组独立进程退出 2。错误 revision 及未接通的 asset 退出 1 | 入口子集通过 |

相对基线按 Git 新增侧手写非空行计，生产 628、测试 661，分别超 248、406，共 1289 行，超 654 行。较第 18 轮增加 49、113 行。未验证任意编码、真实宿主、正式配置与解锁、Sync App Server RPC 和多来源聚合。三项仍部分实现、正式验收受阻。核对共 53 项，待实现 29、部分实现 24、受阻 53。

根目录 `pnpm check:repo` 通过，核对 2021 个本地链接及格式。候选标题通过 `pnpm check:commit --title`。

## 20. 2026-12-25 LA11 媒体边界复验

### 说明文字与残留载荷

基线 `7caed97a049bdded26c405f8a2176e4c750e1d38`，返修起点 `6f3bcbe403bc988b9acf7779402dc58819b2f2c9`，实测 crates 树 `f1ed969efe0a7621e0cc0d37d42e8cde00716366`。Linux x86_64、rustc 1.99.1、Node.js 22.23.2、pnpm 12.15.0。临时 CODEX_HOME、隔离身份和存储、合成 RPC 来源、预置单项目明文 Local 默认遮盖。构建与测试并行度 2，CARGO_NET_OFFLINE=true。

1. 旧实现运行 `pnpm run test:rust --test history` 退出 101，9 通过、3 失败。fixed_snapshot 拒绝说明，residual_urls 和 media_whitespace_matrix 放行前导空白载荷。初修后合跑 archive 和 history，31 通过、1 失败，新增说明超出预览剩余字节。缩短合成问题，保留截断和全文断言。另一次编译因 trim_start_ascii 报 E0599，改用 trim_ascii_start 后合跑 32 项通过。
2. 最终树在根目录依次执行 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust` 均退出 0。182 通过、0 失败。owned_service 缺专用启动器、official_projects 未设 LA03_CODEX，忽略 2 项。服务库、服务 local、CLI 库及主程序、projects、setup 和三包文档测试共 9 个目标零执行。`unshare -Urn pnpm run test:rust --test archive --test history` 断网复跑 20 + 12 项通过，不重复计数。

| 场景 | 正向预期与实测 | 反向预期与实测 | 判定 |
|---|---|---|---|
| [QRY-01-02](QRY-01-VERIFICATION.md#31-2026-12-25-la11-媒体边界复验) / TEST-26 | [offline_media_boundaries](../../../crates/macaron-cli/tests/archive.rs) 备份后移除合成来源与可执行文件，独立进程调用 read、turns、items。三组说明在终端原样可读，JSON 含预期文本标记。offline_pages 和 offline_versions 对照问答、四类命令动作和图片引用 | 五组载荷含冒号后空格、分散不透明名称及额外参数，三入口失败响应均无载荷，文件逐字节不变。command_metadata 拒绝 search 查询中的同类载荷 | CLI 补证通过 |
| QRY-03-01 / TEST-27、TEST-28 | [fixed_snapshot](../../../crates/macaron-cli/tests/history.rs) 在新版发布后按旧版核对顺序、截断、字节范围、拼接全文及末页。工具和回答保留大小写与多词说明 | 换版、撤权与跨条件续读失败，指令标记未创建。media_whitespace_matrix 对两种名称各枚举 1024 组空白，逐字符切块拒绝 80896 次，三种无载荷结尾可读 6144 次。另测 Unicode 空白、转义、说明后再接载荷和分散子类型 | CLI 补证通过 |
| [ENT-02-03](ENT-02-VERIFICATION.md#31-2026-12-25-la11-媒体边界复验) / TEST-01 | 三入口说明退出 0 | 残留载荷和版本不符退出 1，invalid_arguments 十五组退出 2 未分派，offline_pages 另起进程核对三组退出 2 与单文档 JSON | 入口子集通过 |

复核三个命令均经 Published 逐次授权和整版投影，再输出或分页。说明边界只适用于完整的受支持图片类型和独立单词。旧样本中单独的 or 与不透明名称同形，改为拒读，带引号的说明保留。未知类型或分散片段即使出现在说明里也可能拒读。未验证任意编码、真实宿主、正式配置与解锁、Sync App Server RPC 或多来源聚合。

相对基线按 Git 新增侧手写非空行计，生产 638、测试 686，分别超 258、431，合计 1324 行，超 689 行。本轮净增 10、25 行。三项仍部分实现、正式验收受阻。复核 53 项中待实现 29、部分实现 24、受阻 53。

根目录 `pnpm check:repo` 通过，检查 2029 个本地链接及格式。候选提交标题通过 `pnpm check:commit --title`。

## 21. 2026-12-25 LA11 参数空白复验

基线 `7caed97a049bdded26c405f8a2176e4c750e1d38`，返修起点 `08d5096120255e00c706a4641507ad7737c87ef1`，实测 crates 树 `948902576ce7dfdfbe16d5edeca799be66116633`。Linux x86_64、rustc 1.99.1、Node.js 22.23.2、pnpm 12.15.0。使用临时 CODEX_HOME、隔离身份与存储、合成 RPC 来源和预置单项目明文 Local 默认遮盖。构建与测试并行度 2，CARGO_NET_OFFLINE=true。

1. 旧实现加回归用例后，根目录 `pnpm run test:rust --test history` 退出 101，9 通过、3 失败。media_whitespace_matrix 在首个切点放行含 U+3000 的载荷，residual_urls 和 command_metadata 分别在工具输出和搜索查询复现。未加引号的参数值遇空白时误入引号闭合状态，现保留在参数值内。
2. 修复后根目录 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust` 退出 0，182 通过、0 失败。owned_service 缺专用启动器、official_projects 未指定 LA03_CODEX，忽略 2 项。服务库、服务 local、CLI 库与主程序、projects、setup 和三包文档测试共 9 个目标零执行。`unshare -Urn pnpm run test:rust --test archive --test history` 退出 0，断网复跑 20 + 12 项通过，不重复计数。

| 场景 | 正向预期与实测 | 反向预期与实测 | 判定 |
|---|---|---|---|
| [QRY-01-02](QRY-01-VERIFICATION.md#32-2026-12-25-la11-参数空白复验) / TEST-26 | [offline_media_boundaries](../../../crates/macaron-cli/tests/archive.rs) 备份后移除合成来源及可执行文件，另起进程读回。三入口均可读含 U+3000 的空尾样本和三组说明，终端保留文本。offline_pages、offline_versions 核对两版问答、命令和图片引用 | 六组带载荷样本均拒读，错误 JSON 无载荷，文件逐字节不变。另测普通空格、混合空白、JSON 转义的 U+00A0 和查询中的 U+2003 | CLI 补证通过 |
| QRY-03-01 / TEST-27、TEST-28 | [fixed_snapshot、media_whitespace_matrix](../../../crates/macaron-cli/tests/history.rs) 发布新版后按旧版核对顺序、字节区间、截断、拼接全文及末页。新增参数矩阵枚举 1024 组空白，空尾、片段和右尖括号共 3072 次无载荷投影可读 | 新增矩阵逐字符起点切分消息，共 51200 次带载荷投影拒读。撤权、换版和跨条件续读失败，指令标记未创建 | CLI 补证通过 |
| [ENT-02-03](ENT-02-VERIFICATION.md#32-2026-12-25-la11-参数空白复验) / TEST-01 | read、turns、items 合法读回退出 0 | 残留载荷及版本不符退出 1，invalid_arguments 十五组退出 2 未分派，offline_pages 三组独立进程退出 2 | 入口子集通过 |

复核三个入口均在 Published 逐次授权后检查整版，投影通过才展示或分页。带引号参数仍按引号和转义规则解析。未验证任意编码、真实宿主、正式配置与解锁、Sync App Server RPC 和多来源聚合。三项仍部分实现、正式验收受阻。共 53 项，待实现 29、部分实现 24、受阻 53。

相对基线按 Git 新增侧手写非空行计，生产 639、测试 707，分别超 259、452，合计 1346 行，超 711 行。较上轮增加 1、21 行。

根目录 `pnpm check:repo` 通过，核对 2036 个本地链接与格式。候选标题通过 `pnpm check:commit --title`。

## 22. 2026-12-25 LA11 引号转义复验

基线 `7caed97a049bdded26c405f8a2176e4c750e1d38`，返修起点 `901e3395ed72a5ba01746007820f9ccd3b397f54`，实测 crates 树 `452db5c244ef4ef58e7987c1abb9e431343cedd6`。Linux x86_64、rustc 1.99.1、Node.js 22.23.2、pnpm 12.15.0。临时 CODEX_HOME、隔离身份和存储、合成 RPC 来源、预置单项目明文 Local 默认遮盖。构建和测试并行度 2，CARGO_NET_OFFLINE=true。

1. 合成来源改用 printf 原样传递 JSON。旧实现加回归用例后，根目录 `pnpm run test:rust --test history --test archive --no-fail-fast` 退出 101，两个目标均失败。history 12 通过、1 失败，quoted_whitespace 放行反斜杠加实际 TAB 后闭合的带载荷参数。单跑 `pnpm run test:rust --test archive offline_media_boundaries` 0 通过、1 失败，read 返回历史内容。修复后两目标合跑 33 项通过，再补逐字符插入和跨块切分。
2. 最终树根目录 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust` 均退出 0。183 通过、0 失败。owned_service 缺专用启动器、official_projects 未指定 LA03_CODEX，忽略 2 项。服务库、服务 local、CLI 库与主程序、projects、setup 和三包文档测试共 9 个目标零执行。`unshare -Urn pnpm run test:rust --test archive --test history` 退出 0，断网复跑 20 + 13 项通过，不重复计数。

| 场景 | 正向预期与实测 | 反向预期与实测 | 判定 |
|---|---|---|---|
| [QRY-01-02](QRY-01-VERIFICATION.md#33-2026-12-25-la11-引号转义复验) / TEST-26 | [offline_media_boundaries](../../../crates/macaron-cli/tests/archive.rs) 备份后移除来源和可执行文件，独立进程读回。TAB、CR、LF 三组空尾在三入口均按 JSON 转义显示。offline_pages、offline_versions 对照两版问答、四类命令和图片引用 | 三组带载荷对照在三入口全部拒读，错误 JSON 不含载荷。读前读后文件逐字节一致 | CLI 补证通过 |
| QRY-03-01 / TEST-27、TEST-28 | [fixed_snapshot、quoted_whitespace](../../../crates/macaron-cli/tests/history.rs) 发布新版后仍按原版拼页，顺序、字节范围、截断和末页一致。七种空白组合前后各放 0 至 3 个反斜杠，三种尾部与原串、JSON 包装共 672 次投影，空尾和引号内文本可读 | 闭合引号后的载荷拒读。TAB、CR、LF、CRLF 和混合序列逐位置插入并逐字符切分用户消息，另测反斜杠与空白跨块，均拒读。换版、撤权及跨条件续读失败，指令标记未创建 | CLI 补证通过 |
| [ENT-02-03](ENT-02-VERIFICATION.md#33-2026-12-25-la11-引号转义复验) / TEST-01 | read、turns、items 合法读回退出 0 | 残留载荷或版本不符退出 1，invalid_arguments 十五组退出 2 未分派，offline_pages 三组独立进程退出 2 | 入口子集通过 |

逐入口核对参数、版本和游标处理。三入口均经 Published 逐次授权并检查整版后输出，转义状态先消费一个字符，其他状态继续忽略 TAB、CR 和 LF。未验证任意编码、正式配置与解锁、真实宿主、Sync App Server RPC 或多来源聚合。三项仍部分实现、正式验收受阻。共 53 项，待实现 29、部分实现 24、受阻 53。

相对基线按 Git 新增侧手写非空行计，生产 639、测试 756，分别超 259、501，合计 1395 行，超 760 行。较上轮生产不变、测试增加 49 行。

根目录 `pnpm check:repo` 通过，核对 2043 个本地链接与格式。候选标题通过 `pnpm check:commit --title`。

## 23. 2026-12-25 正式配置断源读回

QRY-03-01 / TEST-27、TEST-28。旧版首条超过 4096 字节，首段标记截断。页间发布第二版，再用原游标续读，拼接结果等于旧版整读的逐项 JSON，无新版标记。历史命令标记未生成文件。 本轮限 macOS 明文 Local 单项目 CLI，整项仍受阻。补正式 RPC、跨来源聚合和选主前后对照。

沿用[本轮构建、隔离样本、命令、独立对照、失败及复验计数](QRY-01-VERIFICATION.md#34-2026-12-25-正式配置断源读回)。不重复计数。

## 24. 2026-12-25 联合确认与断源复验

QRY-03-01。绝对路径命令探针已做阳性对照，拼页与整读均未执行。[复验版本、命令、样本和计数](QRY-01-VERIFICATION.md#35-2026-12-25-联合确认与断源复验)与 QRY-01 共用，上一轮其余适用范围和缺口不变。

## 25. 2026-12-25 Local RPC v1

QRY-03-01 / TEST-27、TEST-28。发布新版后原游标仍定位旧版，断源逐页对照 CLI，未执行历史命令。 [同轮构建、复跑、失败与独立读回](BKP-01-VERIFICATION.md#31-2026-12-25-local-rpc-v1)，见[逐项断言](BKP-01-VERIFICATION.md#rpc-逐项断言)中的 QRY-03-01。仅限 macOS 明文单项目，整项仍缺跨来源聚合、超长工具结果和选主前后对照。

## 26. 2026-12-25 RPC 许可隔离

QRY-03-01。按[许可隔离复验](BKP-01-VERIFICATION.md#32-2026-12-25-rpc-许可隔离)重跑本机数据会话，覆盖[本场景原断言](BKP-01-VERIFICATION.md#rpc-逐项断言)。macOS 正式 Local 子集通过，沿用前轮范围限制。

## 27. 2026-12-25 续页范围复验

QRY-03-01。在 1570482 后的 crates 树 `e2b09a04e6c791cc2128cdc9daeb5fc4d7ceac95` 按[原环境与命令](BKP-01-VERIFICATION.md#31-2026-12-25-local-rpc-v1)重跑[五项断言](BKP-01-VERIFICATION.md#rpc-逐项断言)与[许可隔离](BKP-01-VERIFICATION.md#32-2026-12-25-rpc-许可隔离)。独立客户端发送 86 帧（含配置连接 2 帧），快照 `b1a24544-b488-4df4-bf26-a5a221090015` 和 `7692a3c1-cfc8-4b2e-9ce1-df92463dbb3d`。前轮游标未校验页大小。本轮两版断源后，Items 旧版跨发布游标及 Turns 新版游标各从 limit=1 改为 100，均返回固定错误且无 result；恢复 1 后原游标仍可读，与 CLI 对照一致。升级前未绑定页大小的游标需从首页重取。官方宿主 5 项、配置 RPC 1 项均通过。仍限 macOS 明文单项目。

pnpm run ci 退出 0，Rust 209 通过、8 忽略、5 个零测试目标，TypeScript 31 通过、1 跳过，无失败。相对 e10a67c 的 crates 差异 +1700/-597。按第 31 轮方法核对，原样迁移 557 行，生产 492、测试 619 个手写非空行，分别比估算少 108、81 行。

## LV01 macOS 2026-12-25

QRY-03-01 每页 1 条，续页字节连续，跨版或改页长拒绝，原游标仍指旧版。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。

## 28. 2026-12-28 跨项目检索开发验证

### 版本与验证条件

QRY-03 跨授权项目检索并区分同一会话的多个版本，TEST-27、TEST-28 开发层。macOS 26.5.1 arm64、Rust 1.99.1、pnpm 12.15.0、明文 Local。基线 712a608443dff5f49220431baf7145ec274a385f 加未提交代码。按 Git 差异（仅 crates）后接新增 aggregate.rs、search_groups.rs 文件原文的顺序，SHA256 为 7fb550529619e9741b803891dbcb57d988cc56be1bfe9e5fd3beba5a1489161c。

### 执行与复跑

隔离临时 CODEX_HOME。进入 crates 执行 `cargo test --locked -p macaron-core --test backup search_groups`，初测 2 通过，29 过滤。补充数据集和许可代次反例后执行同命令去掉 search_groups，31 通过、0 失败、0 忽略，含前两项。根目录 `pnpm check:rust` 退出 0。每次运行新建合成设备及存储，不复用上轮数据。

### 逐项实测与读回

[Core 用例](../../../crates/macaron-core/tests/backup/search_groups.rs)直接发布合成历史并重新打开 Local。下列结果只针对调用方提供的固定视图。

| 场景 | 预期与实测 | 边界 |
|---|---|---|
| QRY-02-01 | alpha 和 beta 各一条，limit 1，依次返回 alpha、beta。限定 alpha 后不含 beta，无续页 | 未经过双项目 CLI 授权 |
| QRY-03-01 | 第一页后向 beta 发布新版，旧输入续页仍为 needle old，替换快照拒读。查询前后两库文件逐字节相同 | 调用方仍需跨请求固定来源集合 |
| QRY-03-02 | 两设备同一会话的已验证原文返回 1 版、2 来源，逐项核对来源与快照。分叉返回 2 版，按快照核对 needle fork 和 needle shared。去掉原文证明后相同片段分列 2 版，均为 unknown | 未选主，未验证跨设备附件 |
| QRY-04-01 | 缩减范围、更换代次、混入其他数据集或回调拒读均无结果对象，未返回计数 | 仅 Core 反例，未验证 SEL-03 实际撤权 |

### 单来源入口与失败复跑

根目录执行 `pnpm test:extended data_rpc::independent`。首次在新增模块尚未写完时构建失败，0 项执行。模块补齐后第二次构建成功，缺少 LA03_CODEX，0 项执行。第三次指定本机官方 darwin-arm64 原生 codex 0.180.0 绝对路径为 LA03_CODEX，退出 0，1 项通过、0 失败，11341 ms。使用[独立客户端](../../../crates/macaron-cli/tests/projects/data_rpc.rs)、隔离 HOME 和 CODEX_HOME、官方 App Server RPC、合成回答与图片、临时 Local 和本机业务 RPC。

QRY-03-01 单项目旧版首条截断，发布新版、重开服务、移走源目录后续读旧页，起点等于上一条终点，换快照拒读。CLI 与 thread/search 的 data 相同，旧版 QRY_ONE 命中 1 条、QRY_TWO 为 0，新版 QRY_TWO 命中 1 条，逐版核对 snapshotId、versionId 和片段。按旧、新、旧顺序拼页，三次均找到预置图片摘要与工具结果，仅新版含追加内容。两版复用同一张图片，未证明不同图片跨来源分离。

### 限制与复验

待 SEL-03 通知后接入 CLI 和业务 RPC 的多来源选择与续页，补两个已归档项目断源、各版独立附件、实际撤权无计数泄露。按 SYN-03 合入顺序补选主对照。未执行全量 CI 或正式验收。

独立部分提交前在根目录以临时 CODEX_HOME 运行 pnpm check:rust、pnpm build:rust、pnpm test:rust，均退出 0。工作区 267 通过、0 失败、84 忽略，含上述 Core 子集。零执行 5 个目标为 app-server 库、CLI 主程序及三个 Doc-tests。忽略项仅定向补跑上述独立客户端，未覆盖全部宿主与后端。

## 29. 2026-12-28 来源策略整合复验

沿用[第 28 轮](#28-2026-12-28-跨项目检索开发验证)环境、隔离、样本及断言，独立提交 097fd540920dec7086e3fa2b1c84c200f6751804 合入 main f4141f2ea2501ac15821fb49730060a971bc574e 后，补录本轮文档前 Git 树为 085178c56d43a90fcb38244079aceb92c094e2de。仅证据索引冲突，保留双方条目。

根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0，267 通过、0 失败、102 忽略，5 个零执行目标同上轮。指定同一 LA03_CODEX 执行 pnpm test:extended data_rpc::independent，1 通过、0 失败，12576 ms。旧页续读、两版片段及图片摘要和业务 RPC 对照仍通过。未补跑 SEL-03 专项。

QRY-02-01、QRY-03-01/02、QRY-04-01 仍受阻。[来源策略](../../../crates/macaron-core/src/backup/sources.rs)区分读取和协调。[离线许可](../../../crates/macaron-core/src/backup/offline.rs)确认范围固定本机来源、单个绑定项目，已有许可时拒绝切换项目。[数据服务](../../../crates/macaron-app-server/src/local/data.rs)签发时固定单个项目。未将设备授权推定为离线项目或 RPC 许可。双项目断源、跨来源附件及实际撤权尚未接通，选主对照尚未运行。

## 30. 2026-12-28 双项目断源与撤权

### 版本与验证条件

QRY-03 跨授权项目检索并区分同一会话的多个版本。QRY-02-01、QRY-03-01/02、QRY-04-01，TEST-27、TEST-28。开发验证沿用[第 29 轮](#29-2026-12-28-来源策略整合复验)的 macOS 26.5.1 arm64、Rust 1.99.1、pnpm 12.15.0、官方 Codex 0.180.0。基线 f4141f2ea2501ac15821fb49730060a971bc574e，代码及测试暂存后、更新文档前 Git 树 39d5b78abb3e202ea4f49481d44d9f8c36df88c1。明文 Local，单机两套临时 HOME、CODEX_HOME 和独立设备身份。原生采集用官方 App Server stdio RPC 和回环合成回答，业务调用用独立环回 TCP 客户端。

[双项目用例](../../../crates/macaron-cli/tests/query/cross_project.rs)在 A 创建两个项目和两个会话，分别含 CROSS_ONE、CROSS_TWO。B 加入同一数据集，用 Settings::confirm 准备两个显式绑定，未经 Restore，未操作真实项目。绑定准备不是对 CLI 新机映射流程的验证。CLI、RPC 对同一组已授予的项目和设备过滤后再检索。以 A 发布回执、原生轮次 ID、两种 PNG 输入的 ObjectRef 和预设命令输出为对照。每次复跑新建并清理临时目录。

### 逐项实测与独立读回

| 场景 | 预期及读回方法 | 实测与判定 |
|---|---|---|
| QRY-02-01 | A 批量备份后分别归档，B 在两个源目录均移走后按设备、默认范围和显式项目重查 | 两项目查询各返回合计 2 个会话，单选第二项目只返回 1 个，按第二个归档 ID 读取原会话。B 源目录未重建，查询前后仓库文件逐字节相同 |
| QRY-03-01 | CLI、业务 RPC 首查 limit 1。A 取消第一项目归档、追加 CROSS_NEW 和第二张图片，重新备份归档。B 保留旧游标 | 两端第二页与发布前整查第二项相等，旧 coverage 未增加快照，末页无游标。新查询包含新归档 ID。按旧、新两版逐项拼接均读回完整 5208 字节工具输出和历史指令，观察到 truncated，未生成命令探针文件 |
| QRY-03-02 | 以两个归档 ID 分别搜索新增文字，对照两版轮次和逐轮附件 | 旧版新增文字 0 命中，拒读新轮，第一张图片摘要匹配。新版 1 命中且片段含新增文字，两轮图片各自匹配。跨设备同版、分叉与未知对照见[Core 用例](../../../crates/macaron-core/tests/backup/search_groups.rs)，未将单来源 CLI 结果当作跨来源判同证明 |
| QRY-04-01 | 先授权第一项目，再授权第二项目。限制签发范围、撤销设备、重授、撤销第二项目 | 原单项目许可未自动取得新来源。只授第一项目时无第二项目 ID、片段、快照和线程标识。窄令牌只见 1 项，越界请求和检索令牌读取 Snapshots 均拒绝。撤权时 CLI 退出 1 且无 data，RPC 返回 -32000 且无 result。重授后原游标仍拒读。第一项待答时撤销第二项，旧游标失效，新查仅 1 项，第二项整读拒绝 |

### 失败与复跑

首次编译遇到 read_project 变量遮蔽，改用已核对的 sync。首次双项目用例及定位复跑在第二版备份没有取得确认项，均为 1 失败。换用重新生成且校验块完整的合成 PNG 后通过，未将失败轮计入通过。一次 check:rust 因临时定位语句未格式化退出 1，移除定位语句并执行 cargo fmt --all 后复验。开发期定向运行的单项目兼容和双项目用例与下方最终复验重复，不累加。

### 最终命令与范围

根目录使用临时 CODEX_HOME，依次运行 pnpm check:rust、pnpm build:rust、pnpm test:rust，均退出 0。Rust 工作区 267 通过、0 失败、103 忽略。5 个零执行目标与第 29 轮一致。显式配置 LA03_CODEX 为官方 darwin-arm64 原生二进制，复跑以下 release 专项，退出 0。

```sh
pnpm test:extended offline::restore::qry03::archived_sources data_rpc::independent offline::two_versions offline::other_project_cancel offline::restore::scope::multi_root_and_default offline::restore::sel03::policy_and_preview offline::restore::sel03::service_boundaries offline::restore::encrypted::encrypted_restart
```

8 项通过、0 失败。双项目 4776 ms，单项目数据服务 12622 ms。encrypted::driver 随父项记录一次，不另计。未执行其余忽略用例、全量 CI、跨平台和正式验收。加密重启只作旧路径回归。SYN-03 尚未合入，选主前后对照待选主 PR 补验。

按相对基线 Git 差异计手写非空新增或修改行，忽略纯空白变动，生产 769 行，测试 463 行，合计 1232 行。原估算生产 580、测试 620、合计 1200。含纯缩进变化为 833、463、1296。新增生产代码主要用于项目许可共存、限定检索令牌和逐页版本复核，沿用现有测试宿主与确认流程。

## 31. 2026-12-28 授权共存与来源失联

### 版本与条件

QRY-02-01、QRY-03-01/02、QRY-04-01，TEST-27、TEST-28 开发复验。沿用[第 30 轮](#30-2026-12-28-双项目断源与撤权)的 macOS、明文 Local、官方宿主、隔离和独立读回方式。93b2b644bc48505ecb41f74297807db7fb4d87cd 上修正来源集合覆盖与固定读取依赖，更新文档前 Git 树 3c5a31cf21a5ca3678cc62f64a918a8d0b180ff9。

### 逐项实测与写入读回

- [archived_sources](../../../crates/macaron-cli/tests/query/cross_project.rs) 先确认项目一的 CLI 远端阅读，再经单项目 RPC 只确认本机。关闭连接后独立 CLI 读回旧快照线程 ID，检索返回一项，新签发的检索 RPC 请求远端仍拒绝。项目二先明确授予 RPC 来源再确认 CLI，跨项目 RPC 的第一页和续页仍与 CLI 两项命中一致。设备撤权后两端旧游标失效，重授后仍拒读。重新取得有效游标后撤销项目二，旧页拒绝，新页仅一项。保留第 30 轮的断源、附件与输出拼接对照。
- [fixed_without_unrelated_source](../../../crates/macaron-cli/tests/query/cross_project.rs) 使用两台合成设备在同一测试仓库发布独立项目。A 明确确认 B 的 UUID。记录 A 的固定快照整读、轮次、条目与逐次命中结果，移走 B 的发布引用，四个命令的独立 JSON 读回与故障前完全相同。全范围检索退出 1，无 data。故障期间查询前后仓库文件字节不变。再移走 A 的目标引用，固定整读同样拒绝。故障注入仅操作临时 Macaron 测试仓库，每次重建后复跑。
- 首次定向运行 1 通过、1 失败。B 加入非空库后默认遮盖发布未取得确认项。改用既有 SEL-03 用例的显式 original 发布准备无关设备引用，单项复跑通过。B 的原文不用于检索，A 的被读版本始终为默认遮盖。

### 最终复验

根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 退出 0。267 通过、0 失败、104 忽略，5 个零执行目标同第 30 轮。第 30 轮的 pnpm test:extended 命令追加 offline::restore::qry03::fixed_without_unrelated_source，9 项通过、0 失败，encrypted::driver 关联记录不另计。双项目 5274 ms，失联 1545 ms。未跑其余专项、全量 CI 和正式验收。按同一基线忽略纯空白后生产 784、测试 579，合计 1363 行，含纯缩进共 1427 行。差额增加主要来自两种授权顺序和独立失联读回。

## 32. 2026-12-28 请求内复用与完整分页

macOS Local 开发验证。1508aa4 加本轮代码，补文档前 Git 树 f9b8504b3900251c2197945d8a02f797ad283853。隔离 CODEX_HOME、临时测试库、合成样本，原生会话仍只经官方 App Server。沿用第 31 轮环境。

### 复用与授权核对

- QRY-02-01、QRY-04-01。[单项目入口](../../../crates/macaron-core/src/backup/offline.rs)和[选版入口](../../../crates/macaron-core/src/backup/offline/query.rs)共用 branch、Readable::open 和 view。先取 SEL-03 Policy、逐项目许可、RPC 签发范围和请求交集，再构造可读快照与线程范围。[search_members](../../../crates/macaron-core/src/backup/published.rs)直接消费这次加载的快照。保留目录自身的完整性验证、发布引用检查和返回前策略与许可复核。未跨请求缓存。单项目列表沿用原有读页逻辑，固定目标允许跳过失联的无关来源，全范围查询不能漏掉应查来源。
- QRY-03-01/02。[检索](../../../crates/macaron-core/src/backup/history/search.rs)与[聚合](../../../crates/macaron-core/src/backup/history/aggregate.rs)共用校验和 Results::finish。聚合先按会话分组，续页绑定成员与快照，按完整序列化结果回退整组并重算游标。单快照逐次命中保留独立定位预算。

### 样本及断言

- [Core 对照](../../../crates/macaron-core/tests/backup/search_groups.rs)同数据集同会话，跨设备 roots、cwd 不同但项目业务信息、会话元数据和可验证原文与媒体一致时合并位置。缺证明或不同原文遮盖成相同片段时分列 unknown。相同图片合并，换图后按摘要分列。带附件且无媒体索引时不凭记录摘要判同。
- [long_page](../../../crates/macaron-cli/tests/query/cross_project.rs)通过 Core 发布构造 16 快照边界样本，RPC 确认后另起连接及 CLI 查询。limit=2，首页复制同尺寸命中，带完整游标达到或超过 65000 字节，去掉快照后缀则低于阈值。预期首页缩至一项，逐页 CLI 与 RPC 命中相同，完整结果均低于阈值，RPC 每页 coverage 长度 16，三个长 ID 顺序完整且无重复。单个超长定位返回 locatorTooLarge，CLI 退出 1，RPC 失败，未回显超长 ID。该边界样本不验证原生采集。

### 复验结果

首次 cargo check 报 E0659、E0505，未执行测试。明确 Result 类型并在移动目录前提取许可代次。定向 Core search_ 4 项、CLI long_page 1 项通过。补强旧媒体索引缺失保护后，根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0。268 通过、0 失败、105 忽略，5 个零执行目标同第 30 轮。

第 31 轮 pnpm test:extended 追加 offline::restore::qry03::long_page，10 项通过、0 失败，关联 driver 不重复计数。以上断言与预期一致。双项目断源、追加、附件与撤权读回 4751 ms，无关来源失联 1499 ms，长 ID 1765 ms。未跑其余专项、全量 CI 或正式验收。SYN-03 选主前后对照待后合入方复验。

相对 f4141f2，crates 新增非空行忽略纯空白变更后生产 834、测试 814，分别超估算 254、194，共 1648 行。含缩进变更为 929、814，共 1743 行。差额来自多项目许可共存、来源复核、响应预算以及授权顺序、失联、长页和媒体对照。

## 33. 2026-12-28 双来源聚合与缺失引用

macOS Local 开发验证，沿用第 32 轮隔离环境。f2cbb18 加本轮代码，文档前 Git 树 8363721fc1ccdf4fcd9a7ccb195d52839c78e2e7。原生准备只经官方 App Server。为精确控制相同逻辑会话 ID、原文和图片，[both_devices](../../../crates/macaron-cli/tests/query/cross_project.rs) 用 Core publish 分别构造两个合成设备的测试发布，放入同一临时 Local 库，使用不同本机路径、项目原生 ID 和比较密钥。CLI 和业务 RPC 分别确认阅读许可，RPC 另起检索连接。合成样本未模拟真实设备同步、Restore 或选主。

- QRY-02-01、QRY-03-01。[选版入口](../../../crates/macaron-core/src/backup/offline/query.rs)无从区分从未发布与已丢失引用，二者均拒绝包含该来源的聚合查询。先仅发布远端，再发布本机、移走本机引用。两种情况下，默认全范围与显式双来源均返回范围不完整错误，CLI 退出 1，无 data，RPC 仅有 success=false 和相同错误。显式仅查远端时两端首页一致且首条有两版，CLI 固定快照仍读回会话 a。还原引用后 CLI 首页与故障前完全相同。原双项目断源及翻页追加仍按第 30 轮复跑。
- QRY-03-02。两设备各发布相同图文版本，远端再发布另一图文版本。limit=1，CLI 与 RPC 首页 items 一致，同版精确对应两个来源位置，分叉只对应远端新快照。按三个位置分别执行 CLI thread items，对照片段、预期 PNG 摘要与另一图片摘要缺席。多项目检索令牌仅用于检索，未扩展为附件读取令牌。
- QRY-04-01。撤销远端后 CLI 和 RPC 原游标均拒绝，无结果。新页仅一个 coverage 条目和本机一个位置，两端响应均不含远端设备、两个快照 ID 或分叉片段。原远端分叉的固定附件读回拒绝。

### 失败与复验

定向 both_devices 1 项通过。首次 pnpm check:rust 因测试文件开头空行未通过格式检查，重新格式化后通过。第 32 轮 pnpm test:extended 增加 offline::restore::qry03::both_devices。前两次各 10 通过、1 失败，均在 archived_sources。读端未发布，旧断言依次在受限 RPC 与断源 CLI 默认全范围查询时仍期待成功。两处改为断言范围不完整且无 data，再显式选健康远端核对单项目令牌隔离和双项目命中。完整双来源成功路径另由 both_devices 验证。

相对 f4141f2，crates 新增非空行忽略纯空白变更后生产 833、测试 1012，分别超估算 253、392，合计 1845 行。含缩进变更为 928、1012，合计 1940 行。本轮增加双来源对照和故障读回，未增加存储、许可或版本机制。

最终 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0，268 通过、0 失败、106 忽略，5 个零执行目标同第 30 轮。上述 pnpm test:extended 最终 11 通过、0 失败，关联 driver 不重复计数。双项目 4814 ms，双来源 1377 ms，无关来源失联 1426 ms，长页 1664 ms，以上断言均符合预期。未跑其余专项、全量 CI 或正式验收。SYN-03 仍待后合入方复验。

## 34. 2026-12-28 续页帧与受限读取

macOS 明文 Local，沿用第 33 轮隔离环境和样本。bde1dd1 加本轮代码，补文档前树 80a0732bb11ce70dd2a7f609d9f59edea66ad267。仅开发层。

### 复用与保留的复核

- [选版](../../../crates/macaron-core/src/backup/offline/query.rs)直接把已校验的版本与快照对交给单快照视图。聚合 search_members 的 find 仅在这一对上核对 ID，不再逐快照从整张版本表查找。单项目接口按外部传入的 ID 找一次版本，需保留授权范围内的匹配。
- [Published](../../../crates/macaron-core/src/backup/published.rs) 的受限 scan 直接遍历此次读取的可读快照，open 将匹配的不可变快照借给 Handle::read。句柄不保留授权结果，按线程重取成员及正文，复核发布引用、授权与内容。目录读取本身仍验证最新快照，不能省掉目录完整性检查。独立 Published::new 没有已校验的快照集合，current 回调也不保证绑定发布头，故独立句柄仍需 resolve 和 locate 重新核对版本、成员与引用。不同请求间不复用快照。
- [Core 回归](../../../crates/macaron-core/tests/backup.rs)核对独立列表每次读取一次目录、前后发布头一致、句柄授权变化与共享附件。受限路径通过 CLI 与 RPC 功能读回和静态调用点核对，未计量物理 I/O。每页仍全扫所选成员并重建分组，未测大库延迟，未加索引或跨请求缓存。

### 场景与读回

- QRY-03-01。[long_page](../../../crates/macaron-cli/tests/query/cross_project.rs)沿用第 32 轮 16 快照和三个长 ID。以重复的同一获准项目 ID 填充 projectIds，按单个编码宽度取 64800 和 63700 两档预算。前者首帧可达，追加完整游标将越界，[RPC](../../../crates/macaron-app-server/src/local/data.rs)返回缩小范围提示且无 data。后者在同连接逐页读完三个 ID，顺序一致、不漏不重，末页无游标。响应页仍对照 CLI。帧预算含换行和最长 u64 请求 ID。
- QRY-02-01、QRY-03-02、QRY-04-01。复跑第 30～33 轮的双项目断源、翻页追加、无关来源失联、双来源异目录同版、不同图片逐版摘要和撤权。both_devices 增加普通 CLI，无本机发布及移走引用两种情况下，默认与显式双来源均退出 1，stdout 为空，stderr 含不完整提示，JSON 与 RPC 仍无 data。Core 同遮盖不同原文和媒体对照详见第 32 轮。

### 规模及限制

相对 f4141f2，crates 新增非空行忽略纯空白后生产 906、测试 1041，共 1947，分别超估算 326、421。含缩进变更为 1004、1041，共 2045。生产偏差包括逐项目许可共存、RPC 签发范围和帧预算、受限快照复用与复核。测试偏差主要是隔离双端、双设备、多轮撤权、故障与长页对照。未新增授权系统、存储结构或版本证明。

首次定向 cargo test 使用两个位置过滤参数，命令被拒，执行 0 项。改用 offline::restore::qry03:: 前缀，4 项通过。句柄借用和帧预留调整后的最终代码执行 pnpm check:rust、pnpm build:rust、pnpm test:rust，均退出 0。268 通过、0 失败、106 忽略，5 个零执行目标同第 30 轮。第 33 轮 pnpm test:extended 原命令 11 通过、0 失败，关联 driver 不另计。双项目 4885 ms、双来源 1343 ms、失联 1436 ms、长页 1730 ms，以上断言均通过。未跑其余专项、全量 CI 或正式验收，SYN-03 选主对照待后合入方复验。

## 35. 2026-12-28 不可拆分结果超限

macOS Local，沿用第 34 轮隔离环境、合成样本与命令。3006ae8 加本轮代码，文档前树 e5f9678ec7d3d9c74e7b58dd7e7d2fea6e11abb6。

QRY-03-01/02。[long_page](../../../crates/macaron-cli/tests/query/cross_project.rs) 新增同一 39998 字节会话 ID 的 16 版记录，以不同尾部和需 JSON 转义的片段形成不可拆分组。先核实授权与固定范围，再由[聚合](../../../crates/macaron-core/src/backup/history/aggregate.rs)和[完整响应预算](../../../crates/macaron-core/src/backup/history/search.rs)共用超限提示。CLI 退出 1，提示缩小范围且不带 data，RPC 仅返回 success=false 与相同错误。与可缩页的三个长 ID、定位标识本身过长的缺口、续页请求帧过大的失败分开核对。定向 long_page 1 项通过。

相对 f4141f2，crates 新增非空行忽略纯空白后生产 912、测试 1051，合计 1963，分别超估算 332、431。含缩进变更为 1010、1051，共 2061。本轮变更仅为明确错误及对应回归，其余偏差和每页全扫限制见第 34 轮。

pnpm check:rust、pnpm build:rust、pnpm test:rust 退出 0，268 通过、0 失败、106 忽略，5 个零执行目标同第 30 轮。Core 异目录、判同、媒体和游标对照均通过。第 33 轮 pnpm test:extended 原命令 11 通过、0 失败，关联 driver 不另计。双项目 5000 ms、双来源 1506 ms、失联 1624 ms、长页 2907 ms。第 34 轮 QRY-02-01 断源、QRY-03-01/02 逐版与附件、QRY-04-01 撤权读回均保持通过。未跑其余专项、全量 CI 或正式验收，SYN-03 对照待后合入方复验。

## 36. 2026-12-29 多来源确认帧

QRY-04-01 开发层。基线 f4141f2，098c091 静态自审发现多来源 Consent 可能先写入无法送达的待答。被测代码为 098c091 加本轮修改，补文档前树 bb4c5aa418586b3f5dee1b93793c901a6c66c1d5。macOS Local，临时 CODEX_HOME、合成测试库与官方 App Server，未访问真实会话。

[oversized_consent](../../../crates/macaron-cli/tests/query/cross_project.rs) 用 Local 对象接口准备 1800 条合成设备引用，通过 SEL-03 manage 确认来源许可。首连接取得本机待答，另一连接以 1800 个无连字符 UUID 发起 Consent。请求数组 63001 字节，问题内标准化设备集合本身为 68400 字节。[RPC](../../../crates/macaron-app-server/src/local/data.rs) 按实际 id、完整结果和换行核算帧，[Core](../../../crates/macaron-core/src/backup/offline.rs) 在保存前检查。实测第二连接收到缩小来源范围错误且无确认 ID，第一连接原 ID 答复 grant 后读回 granted，第二连接改为一个来源后取得确认 ID。此次仅验证来源授权与响应边界，未将合成引用当作可阅读历史。

相对 main 忽略纯空白变动的 crates 新增非空行生产 927、测试 1106，合计 2033，分别超估算 347、486。含缩进变动为 1025、1106，共 2131。较第 35 轮多 15 行生产、55 行测试，保护响应和持久待答一致。其余偏差、独立句柄重读与每页全扫限制见[第 34 轮](#34-2026-12-28-续页帧与受限读取)。本轮未改变检索，聚合逐版本只匹配已配对的单快照，单项目接口仍需按外部 ID 选择授权版本，独立句柄仍复核实时引用。

在 crates/ 执行 cargo test --locked -p macaron-cli --test projects offline::restore::qry03::oversized_consent -- --ignored，1 通过。根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 退出 0，268 通过、0 失败、107 忽略，5 个零执行目标同第 30 轮。第 35 轮 pnpm test:extended 追加 offline::restore::qry03::oversized_consent，12 通过、0 失败，关联 driver 不重复计数。新用例 18347 ms。QRY-02-01 断源、QRY-03-01/02 双设备异目录同版、媒体隔离、长 ID 与完整游标、QRY-04-01 撤权均按第 35 轮保持通过。未跑其余专项、全量 CI 或正式验收。SYN-03 选主对照待后合入方。

## 37. 2026-12-29 按来源复核发布头

QRY-03-01/02、QRY-04-01 开发层。6a3fb3a 静态复审核实第 36 轮待答保护，另发现逐成员检查重复读取无关发布头。基线 f4141f2，补文档前 Git 树 682829a1857789fe92d3d0a43141fc87e5769a4a。沿用第 36 轮隔离环境和命令。

[head_checks 与计数回归](../../../crates/macaron-core/src/backup/offline/query.rs)按来源绑定检查函数，视图内仅检查所属发布头，交付前仍遍历全部所选发布头并核对 Policy 和阅读许可。每来源调用一次再统一复核一次，2 和 8 个来源的旧循环按代码推算分别需 6、72 次。新回调计数预期 4、16 次。改变第一来源版本后，第二来源单独检查仍成功，最终统一检查失败。计数仅针对注入的引用读取函数，不代表完整 CLI 物理 I/O。独立句柄重读、单项目按 ID 匹配、每页全扫缺口同第 34 轮。

按第 36 轮口径，相对 main 忽略纯空白后 src 新增非空行 965，tests 1106。将 src 内本轮 31 行单元测试归入测试后生产 934、测试 1137，共 2071，分别超估算 354、517。含缩进变动为 1032、1137，共 2169。新增职责仅为消除逐成员跨来源重复读取及验证，其他偏差见第 34～36 轮。

首次 pnpm check:rust 因 Copy 与已有结构体重名报 E0404，未执行测试。显式使用 std::marker::Copy 后 pnpm check:rust、pnpm build:rust、pnpm test:rust 退出 0，269 通过、0 失败、107 忽略，5 个零执行目标同第 30 轮。计数实测 4、16，版本变化断言通过。第 36 轮 pnpm test:extended 原命令 12 通过、0 失败，关联 driver 不另计。双项目断源、异目录同版、附件隔离、长 ID 与完整游标、撤权和 Consent 待答读回均通过。未跑其余专项、全量 CI 或正式验收。SYN-03 对照仍待后合入方。

## 38. 2026-12-29 同请求权限与最新快照复用

QRY-02-01、QRY-03-01/02、QRY-04-01。204ba508 静态复审发现逐项目重复扫描权限与重新加载已验清单。macOS Local，沿用第 36 轮隔离环境。文档前树 f1af4fe049789cdd5d194a831a9ea071003754d5。

### 计数读回

在 204ba508 与修改后代码分别临时加入三处只输出固定标签的计数，在 crates/ 执行 cargo test --locked -p macaron-cli --test projects offline::restore::qry03::archived_sources -- --ignored --nocapture。各 1 通过。仅统计 [archived_sources](../../../crates/macaron-cli/tests/query/cross_project.rs) 在两项目都授权、追加前，额外执行一次同条件 CLI thread search CROSS_ --from 合成来源 --json 的 stderr 标签次数。该次退出 0，原测试的独立查询仍命中两个项目。下表列出两次计数。

| 调用点 | 修改前 | 修改后 | 保留依据 |
|---|---:|---:|---|
| [权限扫描](../../../crates/macaron-core/src/backup/offline.rs) ensure_files | 12 | 4 | 进入和交付前各检查仓库与身份目录，不能沿用进入时的权限代替最终核验 |
| [批次目录](../../../crates/macaron-core/src/backup/directory.rs) 最新清单 load | 2 | 2 | 每项目最新快照参与成员归属验证 |
| [可读版本](../../../crates/macaron-core/src/backup/offline/query.rs) 额外 load | 4 | 2 | 两个旧版本仍需独立加载，两个最新快照直接使用目录验证结果 |

计数针对调用点，不是系统调用或吞吐量。计数标签和额外查询已移除。检索每个阶段共享同一环境和绑定集合，仍逐项核对 roots、阅读许可、SEL-03 Policy 与签发范围。RPC 会话入口还须核验启动方主绑定，独立签发及其他请求不复用本次结果。旧格式无已验最新快照时仍加载。发布头复核、独立句柄、逐版本单快照匹配及每页全扫限制见第 34、37 轮。

相对 f4141f2 忽略纯空白后 src 1036、tests 1106，按第 37 轮把 31 行内联测试归回测试，生产 1005、测试 1137，共 2142，分别超估算 425、517。含缩进变动为 1112、1137，共 2249。本轮新增职责是透传已验快照、复用同条件权限检查及交付前重新核验全部相关绑定。未新增存储、索引或跨请求缓存。

最终交付代码 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0，269 通过、0 失败、107 忽略，5 个零执行目标同第 30 轮。第 36 轮 pnpm test:extended 原命令 12 通过、0 失败，关联 driver 不另计。双项目断源、异目录同版、附件隔离、长 ID 与完整游标、撤权、Consent 超限待答保护均保持通过。未跑其余专项、全量 CI 或正式验收，SYN-03 对照待后合入方。

## 39. 2026-12-29 受限视图发布头复核

QRY-03-01/02、QRY-04-01。42d4a05 静态复审指出受限视图入口与结束已有固定引用检查，额外的直接读取重复。文档前树 92ca21fd8f52f373125fb3b2744ae996cd00b249。沿用第 38 轮 macOS Local 合成环境和 archived_sources 计数命令。

按第 38 轮同一双项目四快照查询，临时在 [search_members](../../../crates/macaron-core/src/backup/published.rs) 前后直接读取发布头和 [head_checks](../../../crates/macaron-core/src/backup/offline/query.rs) 读取回调分别输出固定计数标签。修改前后各 1 项通过。直接读取从 8 次降至 0，回调从 29 次降至 25。每个快照移除两次直接读取，结束时两次夹住直接读取的回调合为一次。计数不含初次打开目录。临时标签与额外查询已移除。

受限列表和检索共用 finish_check，保留入口、成员读取、结束和交付前固定引用检查。独立视图缺少固定发布头保证，仍须前后直接比对并复核权限。读正文和附件时的授权回调、交付前全来源和全部相关许可复核均保留。每页全扫仍未测大库性能。

相对 f4141f2 忽略纯空白后 src 新增非空行 1058，tests 1106，按第 37 轮把内联测试归回测试后生产 1027、测试 1137，共 2164，分别超估算 447、517。含缩进变动为 1147、1137，共 2284。本轮只调整发布头复核，额外职责与此前偏差见第 34～38 轮。

最终代码 pnpm check:rust、pnpm build:rust 退出 0。首次 pnpm test:rust 与扩展检查并行，provider.rs:176 的 only_owned_process_is_reaped 接收超时，240 通过、1 失败、107 忽略，2 个零执行目标，后续目标未执行。未改代码，单独重跑 pnpm test:rust 退出 0，含该项共 269 通过、0 失败、107 忽略，5 个零执行目标同第 30 轮。未确定首次超时根因。独立列表和句柄复核、来源变化拒绝均通过。第 36 轮 pnpm test:extended 原命令 12 通过、0 失败，关联 driver 不另计。双项目断源、双设备异目录同版、逐版媒体、长 ID 和完整游标、撤权及超限待答保护保持通过。未跑其余专项、全量 CI 或正式验收，SYN-03 对照待后合入方。
