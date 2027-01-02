# Macaron Session Sync 调用边界

按[存储范围](../10-requirements/REQUIREMENTS.md#存储支持范围)，第一阶段正式交付仅覆盖 Local。下文保留 Git 和 S3 的协议与既有调用行为。命令可解析或已有实现不代表该后端已通过验收。

当前开发版支持命令帮助、参数校验和分派。已接通的 CLI 业务通过 [App Server 进程内接口](../../crates/macaron-app-server/src/in_process/mod.rs) 执行。该接口接受受信本机调用方解析后的请求，不能作为浏览器或远程 RPC 的反序列化入口。普通命令不启动 Web 监听器。显式凭证操作使用独立的临时页面。帮助列出可解析的命令和参数，并逐项标注静态检查、限定可用路径或仅支持解析。无参数、`--help` 或 `-h` 显示帮助，`--version` 或 `-V` 可配合 `--json` 查询版本。用法错误退出 2，识别到 `--json` 时返回结构化错误，否则写标准错误流。

[本机写任务](../10-requirements/REQ-AUTOMATION.md#aut-02-03)在预检前按配置、数据集和 Codex 宿主互斥。CLI 和本机数据 RPC 竞争时返回 `success=false`、`data.code=BUSY`、`data.published=false`、`data.baselineAdvanced=false`，CLI 退出 1。`project bind` 的提案、确认和取消均受同一保护。Setup 切换和使用该配置的写任务互斥。Setup 无法取得任务锁且未确认竞争时返回 `data.code=LOCK_UNAVAILABLE`，普通目标访问错误沿用配置失败响应。收到忙碌后等前一任务结束再执行原命令，重新核对当前版本与授权。已有回执不明时仍先查批次。

`macaron doctor` 无需配置存储，静态检查宿主、当前目录及 PATH 中 codex 的执行位，支持人读和 `--json` 逐项报告。默认不启动服务、不加载存储配置、不试写。握手、方法、绑定权限及存储等未探测项标为未知，存在未知或失败时退出 1，JSON 返回 `success=false`。

可选 `macaron doctor --trusted-codex <绝对路径>` 仅供本机操作人指定已核实来源的 Codex 原生程序。该选项会执行指定程序，路径本身不证明可信，禁止从项目配置、远程请求或 PATH 自动填入。使用独立临时 HOME、CODEX_HOME 和工作目录启动 app-server，发起 initialize 并在版本达标后发送 initialized。握手成功后仅依次请求 thread/list、project/list、experimentalFeature/list 的首项（limit=1），不输出内容。有效列表页确认本次连接可调用该方法，-32601 表示该连接没有此方法。其他错误或无法确认时标为未知。诊断连接不启用实验 API，不推断真实会话访问权、实验开关或项目绑定权限。报告仅保留版本数字和可识别的预发布标记，低版本仍显示版本，握手失败。握手不证明具体方法或权限可用。

本机登记与修复不要求配置存储。用 `project list` 取得原生项目 P。按下列步骤对该项目授权读取指定目标及其有效轮次，宿主活动和归档列表只用于排查关联冲突。每步均支持 `--json`。

1. 无交接凭据时首次运行 `macaron repair --project P --register --thread N --dry-run`，N 为已知原生 ID。核对 data.actions 的目标、版本摘要和风险后，移除 --dry-run，追加 `--confirm ID=register`。仅此操作分配本机逻辑 ID，保存独立凭据与映射。不能传入自选逻辑 ID。
2. `macaron inspect --project P [--thread L]` 按逻辑 ID L 复验已登记映射或已有恢复交接。已有受信 Local 或独立包交接时，L 用来源逻辑 ID，不再登记。当前不支持分页。只在映射及原生目标均可核实时返回 verified 和 targetThreadId。
3. 本机映射缺失、同目标校验失效或已有交接缺少目标 ID 文件时，运行 `macaron repair --project P [--thread L] --dry-run`。逐项核对，保留业务参数，移除 --dry-run 后追加 `--confirm ID=rebind`。可重复答复不同事项。登记、修复均可用 `--confirm ID=cancel` 暂缓。无登记、待答或未核实退出 1，成功预览、明确取消及完成退出 0。savedUnverified 表示本机映射已写入但宿主复验失败，退出 1。先 inspect 复查，不自动重试。

本机登记预览列出 archived 和 resources。只核实授权范围内能由原生 RPC 完整读回的轮次和资源，不通过文件路径补读。归档状态必须与登记时一致，修复后仍保留归档。已有恢复交接仅在独立版本和归属证据完整、原生标记归属唯一时恢复原目标 ID。正式 Local 复用有效阅读许可、原始版本和来源授权，独立包核对已接收的本机归档。目标已变、多个历史候选、缺少依赖或无法排除冲突时返回未核实。不会解档、新建、注入或重新发布。

Local 使用 `macaron setup --storage local --path <directory>`。仓库和导出包以明文存储，用户负责保密。

撤销冻结恢复的本机阅读许可无需读取正文。

开发版 Git 专用仓库使用 `setup --storage git --repository <url> [--branch <name>]`，默认分支 main。先预览，五分钟内在原命令后追加 `--confirm <id>=save`。空仓只创建数据集，已有仓须与本机记录匹配。确认绑定项目后用 `backup --project <sync-id>`，核对预览并按提示确认。成功发布和复用回执均返回 `data.storage=git`，终端显示 Git 备份，不提示 Local 离线授权。新机加入同一仓库并单独绑定目标项目，执行 `restore --snapshot <id> --thread <id> --map <来源同步ID> <来源根> <目标根>`，分别确认恢复与阅读。默认仓库直接按指定版本读取，无需传副本目录。Git 暂不提供 Local 列表和离线阅读。Git 预览、发布确认和回执重放均拒绝 `--allow-image`，不会读取外置用户图片。已有内嵌用户图片可随原文发布，含图版本只支持独立授权查阅历史，archiveOnly 为真，不输出 resources 载荷，不提供原生写入确认。纯文本单项恢复规则不变。

- HTTPS 专用私库通过本机凭证页输入 Bearer Token。凭证按完整仓库地址与分支参数隔离，省略分支与显式 main 使用不同授权条目。禁止用户信息、查询串、片段与重定向。仅允许回环 `http://127.0.0.1:<port>/...` 做本机 HTTP 联调，非交互 HTTP 配置拒绝。读取验证不保证服务端允许推送。
- 本机通道限显式 `file:///绝对路径/名称.git`，使用当前用户独占、可信、可写的 bare 仓库，禁止网络主机、UNC、转义路径和活动工作区。仓库不能有自定义钩子、外部对象库或自定义命令配置。本机文件权限独立于系统凭证库。远端多引用、未知内容、缺 Git 客户端或无法核对大对象时停止。竞争后重新预览，回执不明时再次运行同一项目的 backup，先查证原批次。已发布则复用原回执。仅能证明尚未启动推送且原分支未变，或已明确拒绝时，才可重新预览并另行确认，旧确认不能重发。可能已发出且回执不明时，即使仍见原父提交也暂停，迟到的成功可在下次查证时复用。无法核对或缺少原始依据时仍暂停。

开发版 S3 专用桶或前缀使用 `setup --storage s3 --bucket <桶> --region <区域> [--endpoint <地址>] [--prefix <前缀>]`。首次在原参数后加 `--credentials` 交接凭证，随后去掉 `--credentials` 预览。核对目标并在五分钟内追加 `--confirm <id>=save`。凭证操作和预览均不上传。服务应允许列出前缀、读写对象和删除探测对象。首次初始化或发布时必须能拒绝重复创建及过期条件写，失败时停止。首次探测响应丢失时，客户端核实并清理自己的探测对象后仍停止本次初始化。重读为空后可重新预览。若提示探测对象可能残留，先核对专用前缀，不要清空目标。若初始化中断留下未发布对象，保留现场，另选专用空前缀或核对原目标。不要手工改写发布引用。

端点为不带路径的规范 HTTPS 源，省略时使用区域 S3 端点。HTTP 仅限 127.0.0.1 回环。省略前缀表示独占整个桶，非空前缀由斜杠分隔的字母、数字、点、短横线、下划线组成，区分大小写，不允许空段、单点、双点或保留段 `.macaron-s3-v1`。存储使用路径式寻址。凭证页不接受会话令牌，禁止在命令行或 URL 中携带密钥。

绑定项目后用 `backup --project <同步ID>` 预览并确认。发布和复用回执均返回 `data.storage=s3`。回执丢失后沿用原确认查证批次，未知则停写。已有更新版本时，已核实的旧批次确认只返回原快照摘要和 `changed=false`，保留最新引用。新设备以相同参数加入并绑定目标项目，执行 `restore --snapshot <快照ID> --thread <线程ID> --map <同步ID> <来源根> <目标根>`，核对映射并按提示确认。远端不提供 Local 离线阅读授权或 `--allow-image`。本轮不支持双向同步、分片上传和原生旧轮重建。

撤销远端访问须由存储服务执行。

两种远端均可用 `restore --snapshot <快照ID> --map <同步ID> <来源根> <目标根>` 按项目恢复，选设备最新版本时将快照参数替换为 `--from <设备ID>`。多根逐一映射。确认前和逐项执行时复查来源，已续写或证据不符的目标暂停，逐项查看 results。访问失败不能回退到缓存。

三种存储共用批次日志。补回执时 data.publicationStatus 为 verified，data.batchItems 只列已核实快照内的会话和查询限制，未保存数看 skipped，不推断当前来源完整。拒绝、准备失败和无法查证分别用 rejected、failed、unknown 表示。无法查证时保留原日志与引用，禁止盲目重发。

Local 多项目和 Default 补回执保留 batchId 和 versions。versions 只列该批次新增的版本，batchItems 按原覆盖范围列出已验证的项目、快照、会话及 queryOnly，包含复用的快照。skipped 沿用首次报告的缺口条数，一个缺口可能涉及多个会话。完整批次为 0，旧版部分发布未记录数量时为 null。部分发布查证成功仍返回 success=false、published=true、changed=false。查证不重新扫描宿主，complete=false、enumeration=unknown。

开发版 Git、S3 的 `setup --credentials` 须明确指定 Git 仓库及可选分支，或 S3 桶、区域及可选端点和前缀。Git HTTP 验证器在页面关闭后检查实际目标和已绑定的数据集，仅在带凭证读取成功且匿名探测明确返回 HTTP 401 或 403 时允许保存或复用。匿名可读、服务错误、断连或无法判断状态时保留原凭证。S3 在临时页输入 `访问键ID:密钥`，只读核对完整目标、已有数据集与匿名读取拒绝后才能更新或复用。按本机提示核对地址与目标，输入一次性授权并在页面单独确认。撤销后读回为空（含原已为空）返回 `success=true`、`data.credentialsReady=false`。页面提交不代表执行成功。无安全交接、取消、超时或系统库失败退出 1。非交互与凭证页互斥，参数冲突退出 2。非交互 Git、S3 setup 缺已验证授权退出 1。以上均不替换默认绑定。

Unix 开发版的 `macaron project list` 默认枚举本机候选，不读取会话正文或更改选择。需当前用户的私有 `CODEX_HOME`（默认 `$HOME/.codex`）、Codex CLI 0.179.0 及以上版本和 App Server 实验接口 `project/list`。支持 `--limit`、`--cursor`、`--json` 和 `--non-interactive`。按原生项目 ID 和有序根路径区分同名项目。JSON 返回 `data.items` 和 `data.nextCursor`，末页游标为 `null`。每项仅含 `id`、`name`、`roots`（路径字符串数组）和 `threadCount`（未知，固定为 `null`），不返回归档、绑定或逐根可用性状态。

在 macOS Local 上，`project list --from <设备UUID>` 枚举该来源获准读取的历史项目，`--snapshot <快照ID>` 限定快照，`--source archive` 取许可覆盖的来源。三种选择互斥。无需恢复会话，仍须预先绑定并授权。按同步 ID 去重排序后分页，JSON 的 `data.total` 只计可见项目。历史项的 `id` 是同步 ID，`name`、`roots`、`archived` 和 `threadCount` 取自可读快照中创建时间最新的一版，同时间取快照 ID 较大者。续页保留来源和页大小，授权变更后从首页重查。

历史来源或阅读权限核验失败时，拒绝查询，不回退到本机候选。只有本机候选查询依赖 App Server 实验接口 `project/list`。来源核验失败、权限不足、本机缺少所需实验能力、响应结构异常、列表漂移或游标失效时均不返回部分列表。上述运行错误退出 1，JSON 返回 `success=false`。翻页须保持来源和页大小，列表变化后从首页重新查询。

macOS 和 Linux 明文 Local 完成 setup、project list、project bind 后，使用绑定返回的 syncId 执行 `backup --project <sync-id> --dry-run [--json]`，普通单项目计数仅接受默认 mask。退出 0 表示两轮已发现历史一致。data.observed 给出 active、archived、turns、users、answers、tools、other 和 items 计数。枚举可能稳定漏项，始终返回 complete=false、enumeration=unknown、published=false。授权、归属或分页复核失败退出 1，不返回部分计数。预览不提供写入授权，不推断删除。单次 RPC 之间没有原子快照，写前仍须重新复核。

Unix 开发版还支持[预置单项目 Local 配置](../40-readiness/evidence/QRY-01-VERIFICATION.md#b16-本地命令-2026-12-24)下的 `macaron backup --project <sync-id>` 和 `macaron thread read <thread-id> --snapshot <snapshot-id>`。仅接通默认遮盖与授权内嵌图片，读取固定版本无需来源服务。仅派生消息索引异常时，终端提示降级，JSON 在版本中列出从 0 起算的 `degradedMessageIndexParts`，仍可查阅已验证的正文。

恢复预览和单会话包报告的 `savedBy` 与 `sourceDevice` 均指所选版本的保存设备。快照列表的 `device`、会话版本和轮次分页的 `sources` 也只定位保存设备。`originalSource` 为有可信首轮依据的原始设备 UUID，缺证、冲突或内容不符时为 `unknown`。项目级别不能由单个会话推断其他成员。独立包自检不读取本机回执，包内字段不能认证原始来源。

正式 Local 普通绑定项目可选用以下两个 CLI 操作。常规备份、同步和恢复不发送首轮，不自动信任回执。

1. 原设备执行 `macaron thread create <sync-id> --confirm model=send --json`，用标准输入提供一行非敏感文本，以 EOF 结束，输入总计至多 4096 字节。命令检查风险、项目和根，在只读沙箱下新建会话并调用当前配置的模型，可能产生费用。无确认不创建。可加 `--model-timeout <秒>`，范围 1 至 3600，默认 600。自 turn/start 发送完成起计算首轮总等待时间，其间的通知不延长期限。普通 RPC 仍按 15 秒等待。连接中断、超过总期限或读回失败时可能已经发送，请先核对宿主，勿自动重试。妥善保存输出的 `data.receipt` 和 `data.sha256`。回执只含数据集、设备、原生逻辑会话、首轮 UUID 和首轮内容摘要，仍须保密。
2. 核实原设备身份，经独立可信渠道取得其输出的摘要。使用 `macaron thread trust-origin <sha256> --confirm origin=trust --json`，标准输入只传上述 receipt 对象。摘要校验不能认证提供者，不能把同一仓库给出的摘要当作独立依据。成功只表示回执已写入并读回本机私有目录。重复导入同一回执幂等，同一会话首轮出现两个已确认的不同回执时拒绝并保留冲突标志。
3. 在原有阅读许可下重新执行 `thread read`。先按发布或继承定位查找本机回执，再对照原数据集、设备、会话、首轮 ID 和所读版本的首轮元数据与完整事件摘要。仅归一化中转会话 ID 和继承定位。后续续聊不改变该首轮的来源。回执不改清单、授权或同步优先级。

Local 固定快照的 `thread read`、`thread turns` 和 `thread items` 均在 JSON 的 `data` 中返回 `datasetId`、`projectId` 和 `threadId`。来源设备 `sources[0]`、快照 `snapshotId` 和版本 `versionId` 在 read 的 `data.versions[0]` 中，分页命令在 `data` 中直接返回。按 `turnId` 展开，消息和条目的 `recordIndex` 从 0 起指向该版本的 `records` 数组，跨页或切换轮次不重排。分段按同一来源、版本和记录位置拼接。

回查时用 `--snapshot <snapshotId> --revision <versionId> --dataset <datasetId> --project <projectId> --from <设备UUID>` 固定来源。数据集与项目也可用等号赋值，标识以连字符开头时使用 `--dataset=-set` 或 `--project=-p`。将会话 ID 和所需轮次 ID 放在 `--` 后。数据集和项目标识逐字匹配，设备按 UUID 值比较，十六进制字母不区分大小写。三个约束各可选一次，每次调用重新核验，任何一项不符均不返回记录。它们不授予读取权限，不适用于 `--source` 或 `--replica`。

同一配置下，`thread read` 保留整版输出并提示逐轮阅读命令。三个读取命令都要求 `--snapshot`，可选的 `--revision` 必须与快照 ID 一致。每页重新核验授权和完整版本，游标仅定位。命令条目在展示和计算分段字节前移除 `cwd`、`scriptPath` 和操作的 `path`。旧归档可省略 `commandActions`。有该数组时逐项核对 read、listFiles、search、unknown 的原生字段，保留类型、命令、read 的非路径文件名和 search 的查询。历史指令只作数据，控制字符和方向控制符转义显示。终端导航命令对含这类字符的 ID 使用 POSIX shell 的 `printf` 和八进制字节转义还原参数，避免与字面转义文本混淆。普通文本中的 `;base64,` 可读，拼接消息、展示元数据或投影后的条目中残留的带载荷 Base64 数据 URL 会使读取失败。双引号参数内，反斜杠只转义紧随的一个字符，包括制表符、回车和换行。未加引号的参数值中，普通空格与 Unicode 空白均不结束参数值。独立的 `data:` 后即使省略媒体名、只有不含斜杠的名称或名称中有空白，也检查后续参数与载荷。检查混合文本中的相邻 JSON 字符串时允许共用边界引号。嵌套解码累计超过该文本 UTF-8 字节数的 32 倍时拒读。内嵌图片替换为 `assetRef`，`slot` 从 0 起指向该记录的 `assets`。不输出附件原文或来源键，不支持 `--asset`。无法安全投影的条目（含未识别的非空字段或不匹配的附件位置）使整次读取失败。撤权、版本不符、游标与查询不匹配及未接通的合法请求退出 1。

说明文字的识别限于[本地采集支持的图片类型](../../crates/macaron-adapters/src/images.rs)。连续的 `image/png`、`image/jpeg` 或 `image/webp` 前为冒号或普通空格，后跟普通空格、一个或多个单词，再接分号、可选 ASCII 空白和连续的 `base64,` 时，按说明处理。每词由至少两个 ASCII 字母组成，词间用 ASCII 空白分隔，末词与分号间可留空白。大小写不限。例如 `data:image/png followed by ;base64,QUJD` 可读。分散媒体名、单字母片段、额外参数和未知类型均不享受此例外，避免将载荷片段当成说明。`data: or ;base64,QUJD` 与不透明媒体名无法区分，拒读。此规则只用于展示检查，不增加允许采集的类型。

Local 默认遮盖路径以 Codex 0.180.0 的有效轮次为准。分页 Fork 的列表父 ID 可为空，按同一线程的稳定读回核对，非空冲突中止。回退后不从父线程或旧快照补轮次。`thread items` 展示 `contextCompaction` 标记和可验证的纯文本 `functionCallOutput`（字符串或仅含 `input_text` 的非空数组）。标记不含压缩正文。工具输出缺少配对依据时单列，不推断调用。二者均不进入问答消息索引。未识别依赖、混合媒体或无法安全遮盖时跳过相关线程。归档保留的扩展字段仍受展示检查限制，展示片段偏移仅适用于投影后的 JSON。

- `macaron thread turns <thread-id> --snapshot <snapshot-id>` 按原生轮次逆序返回问答、工具数和附件数。会话 ID 以 `-` 开头时，用 `macaron thread turns --snapshot <snapshot-id> -- <thread-id>`。每轮预览最多 20 条消息、合计 4096 个 UTF-8 字节，截断时 `truncated=true`，用 items 从轮首展开。按 startedAt 筛选时排除时间未知的轮次，并以 `timeCoverageIncomplete=true` 和终端提示说明缺口。
- `macaron thread items <thread-id> <turn-id> --snapshot <snapshot-id>` 按记录顺序展开。会话或轮次 ID 以 `-` 开头时，用 `macaron thread items --snapshot <snapshot-id> -- <thread-id> <turn-id>`。以遮盖和附件替换后的 Item 紧凑 JSON 为准，`content` 每段最多 4096 个 UTF-8 字节，区间为 `[byteStart, byteEnd)`，全长为 `totalBytes`。首段附引用表。按 `recordIndex` 拼接解码后的字符串再解析。若 `truncated=true`，下一页从本段末尾续读。
- turns 和 items 使用 `--` 时，所有选项（含 `--cursor` 和 `--json`）放在分隔符前，之后至少有一个非空白位置参数，且不能再传选项。两者支持 `--limit`（1 至 100，默认 20）和 `--cursor`。续页保持相同页大小，升级前未绑定页大小的游标须从首页重新获取。JSON 的 `data` 包含项目、会话、来源、snapshotId、versionId、items、degradedMessageIndexParts 和 nextCursor。翻页保持定位与时间范围，末页 nextCursor 为 null。

同一预置配置支持 `snapshot list` 和 `thread list --snapshot <id>`。仅限本机，项目按 sync-id 匹配，会话标题按遮盖后子串匹配。两种列表分别按创建时间、来源更新时间倒序，同时间按 ID 升序，未知时间排在最后。返回的快照 ID 可用于列会话，会话条目的 `threadId` 和 `versions[0]` 中的 `snapshotId`、`versionId` 可用于 `thread read`。本地全量版本的 versionId 等于 snapshotId。统计和遮盖标记只覆盖当前授权可读成员，快照整体完整性 complete 为 null。终端逐项显示设备、授权内会话数、遮盖状态和“完整性未知”。

会话 ID 以 `-` 开头时，使用 `thread read --snapshot <snapshotId> --revision <versionId> [--json] -- <threadId>`。`thread read` 与 turns、items 共用分隔符规则。read 的分隔符后必须恰有一个非空白 ID，即使是 `--json` 或 `--` 也按 ID 读取。

时间条件遵循[时间范围](#时间范围)。快照列表按创建时间筛选，会话列表按指定快照中保存的来源更新时间筛选。快照列表核验发布目录和清单后，若创建时间明确在区间外，跳过该快照的成员正文，不报告成员缺口。创建时间未知时仍校验成员可读性。

快照创建时间和会话更新时间转换为 UTC 后，年份超出 0000 至 9999 时按未知时间处理。列表和固定版本读回采用同一判定。无时间条件时，时间未知的可读项排在末尾，JSON 时间为 `null`。带时间条件时，这些项按 ID 升序排在已知命中之后，与命中共用 `--limit` 和游标。它们只出现在对应页的 `data.gaps` 中，带 `id` 和 `reason=unknownTime`。只要查询含时间缺口，各页均返回 `success=false` 并退出 1，即使本页的 `gaps` 为空。仅含缺口的页也可能有续页，以 `data.nextCursor` 是否为 `null` 判断是否结束。

对于匹配项目中缺少图片许可或内容校验失败的成员，列表省略该成员。若已校验清单中的相应时间足以确定它在范围外，则不报告缺口。否则每页汇总报告一个匿名的 `reason=unavailable`，不占分页限额，保留可读命中并退出 1。不得用不可读成员的标题判断是否命中。指定快照没有可读成员时拒绝列出会话。

无缺口的空列表退出 0。首次备份全部跳过且仓库确为空时，快照首页返回空列表。非空仓库缺少发布引用时拒绝查询。项目不匹配时仍核验发布目录，但不读取无关快照清单。翻页保持条件和页大小，快照目录固定到首查时可见的发布范围。每次重新核验授权和版本，游标失效退出 1，JSON 不含 `data`，请从首页重新查询。

本地备份结果按实际发布情况区分。新版本和复用版本都返回 `data.snapshotId`，后者的 `data.changed=false`。部分会话跳过时仍返回已保存的版本，退出 1。全部跳过时 `data.published=false`，省略 `snapshotId`，保留 `results` 逐项原因，退出 1。主动取消同样未发布，单独报告取消原因。结果未知时不得推断未发布。

macOS 和 Linux 开发版支持 [Local 预览](../40-readiness/evidence/CFG-01-VERIFICATION.md#la01-acl-复验-2026-12-25)。空 HOME 下，`macaron setup --json` 返回 `configured=false`。`macaron setup --storage local --path <directory> --dry-run` 支持文本和 `--json`，提示明文风险。HOME 与目标须为当前用户所有、权限为 0700 的规范绝对目录。CLI 目标须为本机可读写的空目录或可核验的 Local 明文仓库，与来源和配置目录相互独立。macOS 接受 APFS、HFS。Linux 检查锁定目录的挂载只读标志和有效读、写、搜索权限，文件系统类型限 ext 系列、OverlayFS、tmpfs、XFS 和 Btrfs。类型匹配不保证支持全部操作。拒绝路径别名、扩展 ACL、无法取得目录锁或无法确认条件发布能力的目标。预览仅返回候选，不试写、不保存配置、不初始化仓库。

[本机明文初始化](../40-readiness/evidence/CFG-01-VERIFICATION.md#la02-2026-12-25)要求 HOME 和配置目录同样满足本地权限与锁检查。省略 --dry-run 返回待确认项和退出码 1。五分钟内用原参数追加 --confirm `<id>=save`，重新核实目标后保存。若目录已换成其他合法空目录，返回新问题，须重新确认。取消不写入。HOME 下直接子目录作为来源时，拒绝 .macaron 的大小写变体，也拒绝尚不存在且名称含非 ASCII 字符的目录，避免文件系统名称等价导致误写。setup --json 读回数据集、设备 UUID 和 bound=false。同一目标重入不重建身份。旧版预置返回 repository=legacy，不自动迁移。遇未完成初始化保留现场，禁止覆盖重试。

CLI 使用相同参数加入已有明文数据集或切换默认目标。对另一目标执行 --dry-run 只读取仓库标识，data.repository 为 empty 或数据集 UUID，previous 为原默认 UUID 或 null，configured=false 表示候选未提交。已保存的同一路径返回当前绑定。省略 --dry-run 后先核对初始化或加入动作、切换前后的已知 UUID 及明文风险。追加 --confirm <ID>=save 才可提交，cancel 退出 1 且不更改默认值。新安装生成独立设备 UUID，同机切换沿用本机 UUID，不接受指定身份。加入不读取来源历史、不授予阅读权限、不迁移旧设备的发布记录。锁定库、未知非空目录、访问或能力不足均退出 1，不提供明文降级。原生配置服务仍限定启动目标。

首次初始化后，从 `project list --json` 取同一项的原生 ID 和全部根目录，运行 `macaron project bind <id> <root>... --json`，或逐根重复 `--map <来源根> <目标根>`。位置参数只核对本机集合。首次绑定须覆盖全部本机根，已绑定项目可只改一对。核对确认问题中的原映射、新映射和全部根。目录失联请恢复挂载，项目移除或清单不可核验时暂停。CLI 不按同名或同远端自动选择。

在 macOS 和 Linux 上，首次发现目录缺失时，若没有该目标的同卷记录，请先恢复目录或挂载。仅当上一次待确认的绑定预览在五分钟内核实同一项目各根与各自直接父目录同卷，重新运行原命令时恰有一个根缺失，且其直接父目录是本机已绑定、身份仍匹配的可写本地根，才提供创建选项。请核对创建问题中的项目、目标路径、原父目录和所在卷的设备号。创建仅针对已核验的原父卷。临时覆盖挂载不会改变预期卷，创建也不会恢复覆盖挂载。若要使用挂载卷，请暂缓并恢复挂载。五分钟内在原命令追加 `--confirm <确认项ID>=create` 只创建该目录，返回新的绑定确认项，退出 1。选择 `cancel` 或不答复均不创建。父目录下的既有绑定失联、父目录无法核验、确认期间父目录变更时间改变或目标变化时停止，不向上寻找替代目录。

五分钟内在原命令追加 `--confirm <确认项ID>=bind`，暂缓可选 cancel，即使来源离线也可在本机配置锁可用时废止匹配的确认项。本机配置只保留一个五分钟有效的待确认项，发起新绑定选择（即使枚举失败）或提交匹配答复（包括暂缓）即废止旧项。确认前不保存绑定，目录缺失、替换或改用其他项目须重新核对。成功返回 data.syncId，可用作 backup 的 --project 参数。重开 `setup --json` 查看 bound 和 bindings（syncId、nativeProject、roots）。清单仅表示已保存的映射。

绑定仅选择默认遮盖的单项目范围，collectionAuthorized 固定为 false。Runtime 的 setup::select 接受新枚举的项目及 Some(syncId) 复核本机范围。调用者须在采集和发布前重新核验，并另行取得采集许可。正式 CLI 支持[项目范围](#正式-local-项目范围)，普通单项目沿用预览和经确认的 [Local 发布](../40-readiness/evidence/BKP-01-VERIFICATION.md#la08-双平台复验-2026-12-25)。setup、绑定和发布均不直接授予 CLI 离线读取权限，预置授权路径另计。

macOS 和 Linux 顶层帮助串联首次配置、绑定、发布确认和断源选版。分组与叶命令帮助按操作给出下一步。终端备份待确认提示写 stderr，发布结果区分新快照、沿用、部分完成和全部跳过。机器调用按 JSON 字段和退出码判定，见[候选包复验](../40-readiness/evidence/ENT-02-VERIFICATION.md#原生候选包-2026-12-25)。

### 正式 Local 项目范围

正式备份可在私有的 `~/.macaron/limits-<数据集 UUID>.json` 记录已知上限，例如 `{"fileBytes":4194304,"repositoryBytes":1073741824}`。Unix 文件权限为 0600。字段可省略，按非负整数字节计，等于上限可写。发布时在写锁内核对单文件长度和替换后的仓库文件总长度，包括以前留下的候选对象。目录元数据和临时写入另占空间。返回的 `data.storageLimits` 中，未配置的上限和无法确认的可用额度 `availableBytes` 为 null。配置无法核实时暂停。超限后按错误中的对象名检查仓库，确认未发布后再释放空间或缩小范围重试。回执未知时先核实原批次，禁止直接重发。首次批次写满且缺少可信暂存记录或已经进入提交阶段时，保留仓库和日志，按 data.batchId 核对设备引用、批次和发布回执。只凭缺少引用无法证明发布从未发生。已有有效版本时，发布日志明确记录失败或拒绝后，仅清理本轮新建且内容仍匹配的候选完成标记。结果未知时保留标记。

- `backup` 每次解析当前配置绑定的本机项目及确证无归属的会话。新增项目须先完成本机绑定。`backup --project A --project B` 按同步 ID 固定选择，重复 ID 只处理一次。保留 ID `default` 专指 Default，原生同名项目仍用自己的同步 ID。空值、未知 ID 或混入 all 均拒绝。Git、S3、预置配置和数据 RPC 仍限原有单项目路径。
- 批次预览用 `--dry-run`，不提供写入许可。正式请求核对 data.scope、projectVersions、selected、gaps、遮盖策略和未检查项后，原命令追加 `--confirm <id>=mask` 或显式原文策略对应的 original。取消或暂缓用 cancel、defer。范围变化需新确认。data.batchId 定位已提交批次，versions 只列变化项目，单个 snapshot 用于按版本读取。无变化不新建版本。覆盖未知或漏项不推断删除，独立项目可能已发布，退出 1 时核对 published 和 gaps。首次批次准备中断后，核实未进入提交阶段才可重新确认，旧确认不可复用。重新确认按当前项目范围执行，可以从动态全部改为只选一个普通项目，首项目增减不要求恢复原排序。旧项目失联的成员暂停移动，独立更新可发布。结果不明时暂停。
- `project archive default` 和 `project unarchive default` 也接受普通项目同步 ID。先完整备份，状态变更时按提示确认 archive 或 unarchive。若当前完整原文含本地图片，预览和确认均须逐路径重复传入 `--allow-image <绝对路径>`，不继承备份或上次归档授权。仅核对该项目当前原文索引内的同一资源。缺少、额外、变更或无法核实均暂停，不自动升级遮盖版。已由双侧移动确认移空的项目也能变更归档状态。预览 selected 和 members 均为 0，仅发布该项目状态版本。重复设置同一状态不发布。仅枚举为空、未备份或缺少移空证明时拒绝。源项目、原生会话及目录不变。归档项目在恢复时默认列为跳过，`--include-archived` 只影响本次恢复。归档前已获许可的指定版本可继续用 `thread read --replica` 阅读，仍须通过绑定、成员与版本校验，撤销后不可读。
- `restore --project A --project default --map A=/work/a --map default=/work/free` 在同数据集内分别映射到已绑定的本机项目，目标不可重用。普通项目有多个根时按同步 ID 分组，组内逐根指定映射。Default 只绑定到已授权的单根项目，不从多个根中自动选取。成功确认准备时保存 Default 本机映射，后续可省略其映射。单条用 `restore --snapshot <项目版本> --thread <id>`。同设备也可用 `restore --project default --map default=/work/free`，源会话须仍确证无归属，项目与单条入口复用同版目标。批次 ID 可用于项目恢复，限定到实际覆盖的项目版本。省略项目及映射时动态选择唯一来源设备上的项目。多项目确认冻结全部预览，逐项目执行，跳过或中断按 results 读回，不自动重复创建。
- 批次发布不授予阅读许可。已有单项目离线许可仍限定原范围。可单独授权 `backup --project default --offline-read grant`，随后用 `snapshot list --project default` 取得可读版本，再用 `thread list --project default --snapshot <版本>`。多个项目须分别确认，详见[跨项目检索](#local-跨项目检索)。

**正式 Local 离线阅读**　[macOS 实测](../40-readiness/evidence/QRY-01-VERIFICATION.md#正式配置断源读回-2026-12-25)。未授权时，`macaron backup --project <sync-id>` 的确认列表分别给出发布与阅读问题。追加 `--confirm <发布ID>=mask` 仅备份，同时追加 `--confirm <阅读ID>=grant` 才申请阅读许可。阅读问题可省略或回答 cancel、defer。两项可按任一顺序提交。发布回答 cancel 或 defer 时，即使阅读回答 grant 也不发布、不新增许可，废止关联阅读请求。退出 1，分别提示取消或暂缓，返回 `data.published=false` 和 `data.offlineRead=unchanged`。独立管理用 `macaron backup --project <sync-id> --offline-read grant|revoke`，核对后原命令追加 `--confirm <ID>=grant` 或 `--confirm <ID>=revoke`，不连接来源或发布。两种流程支持 --json。阅读答复五分钟有效，过期、范围变化、重放或非交互缺确认均不得新增许可。data.offlineRead 报告 granted、revoked、unchanged 或 failed，与 data.published 分开。待确认或操作失败退出 1，非法参数退出 2。授权后使用上文的 snapshot list、thread list、thread read、thread turns 和 thread items。除快照列表及跨项目正文检索外均须指定 --snapshot。缺少权限、配置冲突、目标替换或必需段损坏时拒读，不返回部分内容，旧预置配置仍独立处理。

### Local 跨项目检索

同一数据集可为多个已绑定的同步 ID 分别确认离线阅读。原有单项目许可和备份附带的阅读问题仅覆盖本机来源。先用 setup 授权其他来源，再对每个已绑定项目执行 `macaron backup --project <同步ID> --offline-read grant` 并核对确认问题中的设备 UUID。独立 CLI 确认只增加 CLI 范围。RPC 和 CLI 的授权按已确认的来源累加，后续只确认本机不会清空既有来源。收窄项目许可时先 revoke，再按需重授。新增来源须重新确认项目，撤销设备读取权即时停止该来源的读取。重新授权同一设备后，须按项目重新确认 CLI 或 RPC 范围，单会话副本也须按快照另行确认。其他设备的许可保留，旧游标失效。排除协调不撤销读取。项目 revoke 同时撤销该项目的 CLI 和 RPC 阅读，不影响其他项目。列表仍按单项目读取，有多项许可时显式指定 --project。

`macaron thread search <正文> --json` 搜索许可内的默认遮盖快照，不连接 Codex。可重复 --project 指定同步 ID，可重复 --from 指定设备 UUID。--snapshot 单独选版，与 --from 互斥。多版结果的 coverage 按项目、设备、快照列出，items 按逻辑会话 ID 排序。versions 各有命中片段、代表快照和 locations，后者列出 projectId、source、snapshotId。只有可复核的相同原文记录、媒体索引和元数据才合并来源，缺乏证明时分列并标记 equivalence=unknown。同数据集、同逻辑会话下，项目 roots 和会话 cwd 仅描述本机位置，记录正文内的路径仍参与原文校验。按任一位置的 snapshotId 调用原有 occurrences、turns、items 复查，附件只返回引用。

分页时将 coverage、完整快照游标和缺口信息计入响应大小，按整组会话缩短当前页。检索专用 RPC 还为原请求携带完整游标及后续请求 ID 预留帧空间。无法装入 65536 字节时返回缩小范围提示，不发出不可用游标。续页原样带回 nextCursor 和查询条件。首查后新增的快照留给新查询。来源策略代次、许可、已固定的可读成员或查询条件变化可使续页失效。授权或目标快照无法核实时退出 1，不返回命中数。固定快照查询只依赖目标来源的有效发布引用，其他获准设备的引用失联时仍可核验目标。聚合检索无法核验所选来源的发布引用时，返回范围不完整错误，不返回 data 或命中数。本机从未发布和已发布后引用失联均适用。可用 --from 或 sourceDeviceIds 只查有权读取的健康来源。已知消息缺口沿用 gaps。项目搜索中，获准快照清单有跳过项时，对应 coverage 对象标记 `captureIncomplete=true`，各页 gaps 增列 `reason=incompleteCapture`，保留命中和其他缺口，返回 `success=false`，CLI 退出 1。零命中只说明本次可查范围，不披露跳过对象或数量。补采后可指定新快照，旧版仍保留缺口。单会话 occurrences 不继承项目漏采标记。单个会话的版本集合、范围或游标过大无法装入结果时，返回超限错误且无 data。请缩小范围或指定快照。

### 离线状态

`macaron status --offline --json` 与独立 Status RPC 使用同一份本机记录。受信启动方调用 [Server::bind_status](../../crates/macaron-app-server/src/local.rs)，以私有 HOME 中当前 Local 默认数据集签发最长五分钟的独立令牌。沿用[配置连接](#本机配置与绑定开发子集)的环回帧和 Initialize 握手，只接受 Status 的参数 {"offline":true}。本机设备、配置、身份目录或来源授权代次不匹配时拒绝。配置令牌不授予 Status，Status 不授予配置或历史读取。RPC 的 lastResult.pending 固定为 null，CLI 仍按最近结果规则显示。

checkedAt 是本机检查时间，storage 为 unchecked。正式 Sync 读到已授权来源的完整项目版本并核实成员后可更新观察，任务仍待确认时也可获得新观察。remoteStatus 为 stale 时，remoteScope.device、remoteScope.project、remoteVersion、remoteObservedAt 与 threads.total 仅描述该次来源项目快照。未核实的分类为 null。无观察、记录损坏或授权不符时 remoteStatus 为 unknown，观察范围、版本、时间和会话数量均为 null。离线查询不检查仓库可达性，不更新观察或协调基线。

CLI 用 `macaron status --offline --limit 17 --json` 同时读取汇总和首批明细。limit 为 1 至 100。后续携带 --cursor 和上一页的 nextCursor，省略 limit 时续页最多 50 条。nextCursor 为 null 表示末页。只合并 observationId 相同的页。观察刷新、授权失效或记录不可用时旧游标退出 1，重新查询。缺媒体导致同步未能取得新观察时，先前仍获授权的观察保持 stale，按原时间、来源项目和版本解释。

members 每项以 threadId 标识逻辑会话，按 threads 同名布尔字段逐类计数，某类存在未知项时该类总数为 null。conflicts 与 pendingDeletion 暂无可靠判断，均为 null。总数按不同 threadId 复算，双端变化可同时成立。没有可用分类时不返回 observationId 和明细。独立 Status RPC 仍只返回脱敏汇总。

### 本机配置与绑定开发子集

配置与绑定 RPC 和下节 Local 数据会话均在 macOS、Linux 编译。初始化在产生确认项和确认保存时检查目录，已只读的挂载不得创建身份或待提交配置。最终配置提交使用 macOS `renamex_np + RENAME_EXCL` 或 Linux `renameat2 + RENAME_NOREPLACE`。不支持时保留待提交现场，禁止降级为覆盖式重命名。[Linux ARM64 开发复验](../40-readiness/evidence/QRY-01-VERIFICATION.md#linux-arm64-2026-12-26)只覆盖 Ubuntu 同机明文 Local，双平台正式验收仍受阻。

受信原生启动方调用 [Server::bind](../../crates/macaron-app-server/src/local.rs)，固定私有 HOME、CODEX_HOME、官方宿主绝对路径和 Local 目标，私下交付动态环回地址与随机令牌。启动方负责调用 serve_one、管理监听与断开，Parent 停接后拒绝新操作。仅供独立本机客户端验证，未接入浏览器或普通 CLI。

TCP 每行一个 UTF-8 JSON 对象，含换行最多 65536 字节。外层 host 为监听地址含端口，origin 为 http:// 加 host，token 为本次服务令牌，rpc 为 JSON-RPC 2.0 请求，id 为无符号整数，params 为对象。每帧校验实际对端和授权。返回单行 JSON-RPC 结果或错误，无法解析、越权或未知方法断开连接。无批量和通知支持。

| method | params 与结果 |
|---|---|
| Initialize | 首次传 version 数字 1，回显版本 |
| Doctor | 空对象默认静态检查，可传布尔 probe=true 使用启动方固定的受信程序。拒绝传入路径。返回与 doctor JSON 同形的 16 项报告，目录项检查启动方 HOME，不读取配置、打开目标或消费确认。 |
| Preview | 空对象。返回已保存配置或指定空目标的明文风险和 save、cancel 选项 |
| Capacity | 空对象。仅查询启动方指定且与当前配置匹配的 Local 目标。observedAtUnixSeconds 为查询完成时刻，local 为当前数据集接收归档与资源，repository 为仓库可见文件。两项分别给出 scope、source、limits、bytes 和 kind。本机按文件长度实测 measured，仓库按可见地址估算 estimated。无法完整枚举的一侧返回 unknown 和 null 字节。配置或授权范围不符时拒绝请求 |
| List | 可选 cursor，返回最多 100 个本机项目的 items 和 nextCursor |
| Bind | project 为原生 ID，root 为唯一根，持锁核对启动目标后返回目标、绑定范围及 bind、cancel 选项或已保存映射 |
| Decide | confirmation 取自本连接最近一次 Preview 或 Bind，choice 取自选项。绑定的 Bind 或 Decide 遇到写任务竞争返回 `data.code=BUSY`，不消费待答。进入答复处理后一次即消费，最长五分钟，断线失效。保存后返回配置或映射，取消返回 cancelled。结果不明先独立读回 |

本轮限单项目明文和默认遮盖，不授予采集、发布及历史读取权限。详见[独立客户端](../../crates/macaron-app-server/tests/local.rs)。

### Local 来源管理与同步预演

在正式 Local 配置下先运行 `macaron device list --json`。data.device 是本机 UUID，items 按 UUID 列出其他已发现或仍有策略记录的设备，包含 available、authorized、excluded。available 仅表示发现引用，不保证快照可读。默认每页 20 项，用 nextCursor 续页。设备改名或出现同名新设备不会转移授权。

- `macaron setup --authorize-device <UUID> --exclude-device <UUID>` 可同时允许读取并排除协调。四项操作见[配置与服务](#配置与服务)，独立于仓库配置命令。include 只取消排除，revoke 只撤销读取，均保留另一维度。仅撤销本机已授权的 UUID 时不依赖设备发现，localPolicyOnly=true，items 仅含本机策略记录，available=null 表示未探测。混合变更仍须完整发现。新授权必须存在对应数据集的设备引用，未知设备、本机和矛盾变更拒绝。
- 追加 `--dry-run` 只预览变更。普通请求退出 1，核对当前设备、数据集与 changes 后，五分钟内在原命令追加 `--confirm <id>=save`。保存退出 0，用 device list 独立读回。cancel 取消并废止本次问题，退出 1。新问题替换旧问题，过期、重放、条件变化或争用时拒绝保存。写入结果不明先读回。来源策略按本机 UUID 与数据集分开保存，不随快照迁移。
- `macaron diff --project <同步ID> [--from <设备UUID>] [--limit 20] [--cursor <游标>] --json` 查询一个 Local 项目，来源选择同预演。每次重新观察，按会话 ID 排序，页大小 1 至 100，默认 20。续页保留原条件，观察结果变化时从首页重查。data.items 逐条给出 projectId、threadId、direction（outgoing、incoming、none、blocked）、change（added、modified、unchanged、missing、moved、conflict、unknown）和预演 action、reason。localObserved 标明本机是否观察到，versions 按设备列出参与比较的 snapshotId。缺失不代表删除。noCommonVersion 仅说明未核实共同版本，返回 blocked 和 unknown，不推断分叉。项目级说明见 notices，计数覆盖整次观察。查询不写入，也不授予执行权限。
- `macaron sync --dry-run --project <同步ID> --from <设备UUID> --json` 可重复指定项目或来源。省略项目时选择已绑定项目、default 和所选分支的项目。省略来源时仅选择已授权且未排除的其他设备。指定名称时须在可选范围唯一，建议用 ID。显式选择只收窄本次范围。发现设备、项目绑定、快照 ID 和本机离线阅读许可均不授予跨设备同步读取权。
- data.sourceDeviceIds、excluded、pendingAuthorization、sourceReason 和 projects 说明本次范围。设备发现失败时 sourceReason 为 discoveryIncomplete，待授权列表不可用，仍逐一核对本次已选 UUID，所选分支损坏时返回 sourceUnavailable 并退出 1。actions 逐项列出拟发布 publish、拟引入 restore、观察一致 unchanged、无内容 none 或暂停 pause。未绑定的来源项目即使成员为空也提示 mappingRequired，同名不自动合并。普通项目只改名称或标题时，另列 projectMetadataChanged，changed 统计拟发布和拟引入动作数，threads 只统计会话项。固定选择时，未选项目清单损坏不阻断已确证归属的独立会话。本轮实时归属重复、复核变化或无法排除移动时，对同一会话仅提示一次 ownershipUnknown，不输出未经确认的目标，选中损坏项目仍报读取失败。已绑定和未绑定项目均核对本机恢复关联，兼容旧版数组与 v2 对象，按会话核对同库与独立包的归属文件、连续登记、接收清单身份和回执。记录损坏或准备回执不一致时读取失败。可核实归属的故障不阻断独立会话。无本机共同版本时，关联或无法确认均暂停。不重建版本链、判定恢复资格、修复登记或打开外部副本。仅有恢复记录的来源逻辑会话与新原生目标均提示 dependencyReview，不沿关联自动读取副本。附件列表不完整时也暂停。跨项目移动只生成一个暂停项，仅选任意一端且确认移动时提示 moveNeedsBoth，两端都选时提示 moveReview。独立项目继续比较。同项目某一来源已归档或采集不完整时仍核实其他所选来源，保留各自的暂停和读取失败原因。缺共同版本、仅供查询、附件待复核、分支分歧或仅有备份而本机缺失时暂停，不推断删除。已有本机批次的采集来源指纹不匹配时返回 sourceMismatch，拒绝采集并退出 1。读取失败退出 1，不按空分支处理。退出 0 仅表示预演完成，需核对 skipped 和暂停原因。complete=false、enumeration=unknown，不保证枚举完整。预演不保存授权、发布或推进基线，正式执行重新核实范围和差异。
- [Policy](../../crates/macaron-runtime/src/sync/sources.rs) 供 Restore 复用。持配置锁用 `Policy::load(dir)` 加载本机 .macaron 目录，核对 dataset、device。按设备选择检查 participates，固定快照对真实来源检查 allows，交付前用 current 复核。项目、版本和原生接入许可另验。项目 Restore 在默认 Local 库还会核对本机既往归属，缺失项不自动引入。历史读取的授权边界不变。
- `restore --candidates --dry-run [--project <同步ID>]... [--from <设备UUID>]... [--json]` 只读汇总明文 Local 的恢复候选。未限定时含本机已有发布和已授权未排除的设备。可用唯一名称，重复设备按 UUID 合并。用 `--snapshot <项目快照或批次ID>` 替代来源列表时只查指定范围，允许已授权但已排除的来源。撤权后拒绝。无映射、确认或写入。
- data.snapshots 标明项目、来源和快照。data.projects 按 projectId 列出 threads，各 threadId 的 versions 逐版列出 locations，多个版本标记 choiceRequired。不返回标题、正文或内容摘要哈希。略过归档项目和已归档会话。部分采集时继续列出已独立核实的完整原文，不披露缺失成员身份。data.skipped 仅列获准清单内的跳过项，含 threadId、location 和 reason。maskedOnly 表示该处只有遮盖版，unreadable 表示成员无法读回，unverifiedOriginal 表示原文证明不足。跳过项不参与判同或选主。有采集缺口或上述跳过项时 complete=false，CLI 退出 1。来源不可核实则拒绝整次请求。默认预览仅在业务版本相同且相邻原文成员已读回核实时采用该成员，其他成员逐项检查当前快照。固定批次保留批次级采集缺口，即使已覆盖项目均可读也返回 complete=false。单独固定项目快照时只核对该版本。complete 仅指所选已发布清单，不保证原生枚举完整。预览不选主或推进基线。
- Local 单项目 Restore 和 Sync 首次接收时，空白目标遇到同一逻辑会话的多个已核实独立分叉，按 threadId 分别返回 subject 为 primary 的确认。同版会话沿用恢复确认。多项可重复追加 `--confirm`，每项独立指定 ID 和选项。Sync 逐项只读复核，全部答复校验通过后才补记采用回执和来源观察。未知或过期答复不写入。暂缓一项不会阻止其他已确认的会话接收。按 options 中的 locations 核对来源及快照，将原命令追加 `--confirm <id>=<value>`。value 固定候选身份，不接受序号。defer 暂缓且不保存决定。混合候选先排除已被严格续写涵盖的短历史。单根项目逐版显示源根，选定版本的源根映射到已核实的同一目标。权限、来源或目标变化后须重查。确认尚未登记创建时，完整选择仍可复核则沿用选定候选并重新确认恢复，来源范围或候选变化则必须重新选主。创建结果未知时暂停，不重复创建。原生目标已就绪而选主回执未落盘时，按原决定和创建记录复核后补记。成功接收后，独立会话换版不影响本项已核实的候选、授权和目标时，重试不再询问选主，Restore 仍需确认复核原目标，Sync 未发布共同版本时退出 1。

### Local 双项目移动

CLI 正式执行 `sync --project A --project B [--from DEVICE] --json` 时须选择两个不同项目，不能同时指定 --recover-thread。该选项只接受去重后一个项目，未指定项目、指定多个项目或同时预演均在分派前退出 2。只支持明文 Local。单项目数据会话的权限不扩展到此入口。预演仍按[来源管理与同步预演](#local-来源管理与同步预演)报告待核事项。

- 没有参与协调的来源设备时，A、B 为本机绑定 ID 或 default。先保存原归属。原生端完成移动后核对 data.moves、projectVersions 和原文风险，追加本轮 --confirm ID=original。移动与两个项目内已确认的独立变化一并提交。缺侧、归属不明或仅可查询时暂停。没有移动的新增或修改须走常规发布。重试仅接受同一操作的已发布回执，普通 Backup 与移动 Sync 的回执不可互用。已发布时只返回原批次，未提交且前代可核实时重新确认。
- 指定一个已授权来源和两个已初始化的本机绑定 ID 时，若对端已双选发布移动，本机也把同一交接目标移出原项目且历史相同，按[归属分歧](../10-requirements/REQ-PROJECT.md#prj-03-04)处理。先用 --dry-run 核对 pause 的 reason=projectOwnership、from、to 和 peerProject。去掉 --dry-run 后只请求 projectOwnership，查看 data.moves 和 data.peerProject。追加 `--confirm ID=local` 采用本机移入项目，复核后同批发布两侧原文。按 data.next 在对端完成对应原生移动并双选同步。选择 peer 时，若本机目标尚未移至对端项目的对应绑定，返回 nativeMoveRequired，不发布。完成原生移动并用 init 确认对应关系后，改选原项目和该绑定重新预检，用新 ID 确认 peer。已对应时只提供 peer 与 defer。暂缓用 defer。来源、映射、版本或目标变化后须重新确认。不会自动移动原生线程、选取历史主版本或推进基线。
- 有一个已授权且参与协调的来源，且 A、B 使用该设备的来源同步 ID 时，只读复核已完成的移动和已确认的目录映射。多个来源须用 --from 消除歧义。首次确认新映射用 `restore --project A --project B --from DEVICE --map B OLD NEW --json`，按提示核对两侧和本机目标，追加 --confirm ID=restore。多根逐根给出。不得用旧项目的授权代替新映射。
- 对已有交接目标，逐项目查看 results。moveVerified 表示已从两份成员清单、同一逻辑 ID 的历史及原生目标核实移动，targetThreadId 沿用原值，nativeChanged=false。同批中历史和映射均未变化的已交接成员经核实后返回 unchangedVerified。首次映射到 Default 也须确认，取消后不保存该目录。不能确认时提示 nativeMoveRequired 或映射缺口，退出 1。不会代改原生项目或工作目录，不创建替代线程，不推进同步基线。其他独立项仍按普通项目恢复规则处理。

### Local 初始化

`macaron init [--project <本机同步ID>] [--from <设备UUID>] [--dry-run] [--json]` 独立核实项目关系。省略项目要求唯一普通绑定。Sync 权限下的 Init RPC 与 Sync 共用项目、来源和确认参数，连接握手仍用 Initialize。手动初始化按问题追加 `--confirm <id>=initialize`，取消用 cancel。来源上有多个项目时，核对候选后选择 `--confirm <id>=initialize:<来源项目ID>`，RPC 使用同名 choice。多个新来源都需选择时，分别指定 `--from` 初始化。确认绑定当前项目、来源、版本、通道与本机观察。初始化完成返回 initialized 和 next=sync，不修改原生会话或存储分支。

Sync 自动检查所选关系。需要决定时退出 1，返回 data.code=INIT_REQUIRED、next=init，按原项目及来源手动初始化后再执行 Sync。自动路径不接受初始化答复。预演不保存关系。sync --dry-run 与 SyncPreview 保留动作明细，data.initialization 按绑定项目标记 ready、automatic、INIT_REQUIRED 或 INIT_STATE_INVALID。需要手动处理时附带 data.next=init。记录损坏时预演与正式执行均失败并报告 INIT_STATE_INVALID。实际接收和发布仍使用各自的确认。双项目移动逐个核对本机关系。若指定单一来源和来源端项目 ID，仅核实已有恢复映射，不建立本机关系，不允许接收续写或发布。

### Local 首次同步

单项目、单来源正式同步同时指定 --non-interactive 和 --json 时，可传 --run-id <小写 UUIDv4>，不与 --recover-thread 或 --dry-run 共用。宿主每次生成新值，仅用于关联，不授权、不去重。同步执行报告可带 run（id、project、sources），成功落盘后 CLI status --offline 的 data.lastResult.run 返回相同范围，独立 Status RPC 不返回。核对设备、数据集、同步操作、本次标识、项目、来源及成功时间。仅保存最近摘要，另一任务可覆盖，暂缓可保留旧摘要。通知无效或读回不符时提示无法确认，不根据时间推断、不撤销或重发。

开发版运行 `macaron sync --project <本机同步ID> [--from <设备UUID>] --json`。省略项目时要求唯一绑定的普通项目。当前支持单设备或一个已授权且参与协调的来源设备。默认跳过未授权来源，来源范围核实后，接收、双空、本机发布和暂停响应与预演共用 data.sourceDeviceIds、excluded、pendingAuthorization、sourceReason，依次列明本次选择、排除、待授权设备和无可用来源的原因。有选定来源时 sourceReason 为 null。选择只说明范围，不表示已完成跨设备协调。无可用来源时允许独立同步本机项目，显式指定未授权或已排除来源仍拒绝。首次接收尚未建立共同版本的准备目标出现本机名称或标题时暂停，避免投影覆盖本机修改。自动提议映射仅适用于唯一来源项目和双方单根，确认前核对 data.sourceDevice、sourceRoots、targetProject 和 targetRoots。来源歧义、争议、无法核实的关联及仅查询版本暂停。预演的观察摘要不授权写入。

1. 双空退出 0，不创建分支。有来源缺项时按 confirmations 的问题确认，原命令追加 `--confirm <id>=restore`。逐项核对 results 和 targetThreadId，部分成功或后续仍需发布时退出 1。接收和普通 Restore 均不建立同步基线。首次同步遇到本机备份中缺失的会话，先处理普通新增项。再次运行时，若来源可核实为该会话的同版回流且尚无共同记录，data.recoverThreadId 标明本次单独询问的缺项。核对该 ID、来源设备和 data.snapshotId 后用本次问题的 `--confirm <id>=restore` 补回，用 `--confirm <id>=cancel` 取消，或用 `--confirm <id>=defer` 暂缓。暂缓退出 1，该项 decision 为 deferred，仍列入 data.paused，不创建目标、不发布、不推进基线。再次同步重新核对本机与来源，旧确认失效。多个缺项可用 `sync --project <本机同步ID> --recover-thread <缺项ID>` 单独预览并在该命令后追加本次答复。指定项不符合条件或仍有普通新增项时暂停，先重新运行不指定缺项的同步。来源续写后查新 snapshotId，未经同版核实不提供补回。准备成功后仍需再次同步，验证目标和发布版本后才登记共同记录。
2. 重新运行原命令。按提示确认 `--confirm <id>=original` 发布原文，须核对风险。取消选 cancel，退出 1。结果未知先用原确认核对批次，勿新建任务重发。
3. 核对 data.commonVersions 的逻辑会话、快照和目标 ID。baselineAdvanced 表示本次是否推进本设备记录。复用同版无需再发布。只读预演在本机共同版本、仍获准的来源和未续写目标均可核实时识别已引入项。用相同本机项目与来源复查。此入口不裁决删除、不合并续写分叉。

已建立共同版本的活动会话在 Sync 时独立比较标题。来源确认原文发布后，接收端可在本机已续写时接收单方改名。恢复中断的共同记录时不写入标题。本机或来源仍有标题差异的会话列入 data.paused，退出 1，离线状态保留待办和原 lastSyncAt。每次最多写一条原生会话。titleVerified 表示通过新连接按目标 ID 核实标题、归档状态和历史，退出 1，按 next 重新执行 Sync 核对发布。titleBaselineAdvanced 为 true 表示仅标题依据已推进。后继目标在发布前单独记录已核实的标题写入依据，不提前推进共同标题。原活动会话再次单方改名时，仅在交接版本、原生目标 ID 及现场标题仍与该依据一致时更新后继目标。后继目标另行改名且与待写值不同时暂停。发布核实后登记交接并移除临时依据。titleConflict 保留双方不同的改名，titleUnknown、titleChanged、titleReceiptUnknown 或 titleVerificationFailed 表示未完成，重新核实后再同步。响应不返回标题内容。

同项目其他会话有可自动接收的改名时，先在无答复的同步中逐条处理，再刷新待裁决候选。旧答复不授权改动其他会话。双方改成不同标题或交接目标独立改名时，按 confirmations 里的原活动会话、来源设备与快照、后继目标 ID 核对候选。使用原 Sync 命令追加 `--confirm <id>=<value>`。titleLocal 采用原活动会话标题，titleRemote 采用来源标题，titleTarget 保留后继目标标题，仅在交接时可选。只列可核实的非空名称对应的选项。defer 暂缓并作废本次确认。答复只适用于本轮候选、授权、项目、目标及版本。仅共同标题的采纳依据不足、当前候选仍可核实时，titleEvidenceRequired 返回待裁决会话和选项。来源身份不符、目标不安全或答复过期时不写，重新运行 Sync 核对。仅改本机指定目标，不同时发布或改动对端。保留已有名称时仍独立读回，无需重复改名。

本机有已核实的严格续写时，可按选项选择 titleHistory，保留双方标题并单独请求项目原文发布确认。按新的确认 ID 核对风险并选择 original 后才发布。发布核实后退出 1，data.reason 为 titlePending，data.paused 列出仍需裁决的会话。历史基线可以推进，共同标题依据保持不变。接收端仍按既有恢复授权接收新增段。后继会话先续写时也能按此流程回传。交接发布后仍可按原活动会话、当前来源及后继目标选择，若有多次交接，先前后继会话按选项返回的 `titlePrior-<ID>` 指定。已退役的会话只作为候选，改名仅作用于当前目标。

已建立共同版本的原生会话可经同一 Sync 入口同步归档状态。来源先确认原文发布。对端收到 archiveConfirmation 时，核对逻辑会话和本机目标，用本轮 `--confirm <id>=archive` 或 `--confirm <id>=unarchive` 单独确认，取消选 cancel。仅写入这一条会话。archiveVerified 表示新连接已读回目标状态，archiveBaselineAdvanced 表示该字段记录已推进。此时退出 1，按 next 重新执行 Sync 核对发布或剩余差异。baselineAdvanced 仍指整体共同记录。目标变化或回执不明时重新核对，不重放旧确认。该操作不改变项目归档或选择，不接收追加消息。

### Local 数据会话 v1

[DataServer::bind](../../crates/macaron-app-server/src/local/data.rs) 只供受信原生启动方调用。沿用[本机配置与绑定](#本机配置与绑定开发子集)的环回 TCP 帧格式，单独签发地址与随机令牌，通过私有通道交付。服务按启动方指定期限生效，最多 300 秒，父进程停接后拒绝新帧。每帧校验对端、Host、Origin、令牌、操作和正式绑定。配置会话与数据会话不能互换。Publish 允许 Backup、Confirm、Batch，Read 允许四个查询和 RestorePreview，Both 兼有两者，可答复附带的阅读申请或单独调用 Consent。Publish 不产生、替换、取消或消费阅读问题。旧许可和 CLI 单独授权不开放 RPC。用户明确选择 grant 后，许可覆盖 CLI 和获授权的本机数据 RPC。CLI revoke 同时撤销两者。仅限明文 Local、单项目、默认遮盖与授权内嵌图片。

[DataServer::bind_search](../../crates/macaron-app-server/src/local/data.rs) 仅供受信启动方签发检索令牌。传入非空绑定项目集合，首项作为帧内 project。仅支持握手与 thread/search（别名 Search）。每页核验启动方限定的绑定、逐项目 RPC 许可、来源读取许可与本次请求的交集。旧令牌仍按单项目固定快照访问，不接受跨项目参数。检索令牌不能执行阅读详情、授权或写入操作。

来源管理与预演分开签发。Access::Sources 授予指定数据集的本机来源管理权，影响该数据集的全部项目。Access::SyncPreview 仅允许预演绑定项目。签发给保留 ID default 时固定本机来源策略与存储目标，每次调用复核，变化后须重新签发。不扩展其他权限对 Default 的访问。来源管理问题、保存回执或同步预演无法装入一帧时拒绝，改用 CLI。原有权限不包含这两项，两种新权限也不能执行 Backup、Consent 或历史查询。

首帧 Initialize 传数字 version=1，结果回显 version。以下每次请求必传字符串 project，值为绑定的 syncId，除表中另有说明外其他 ID 和选项也用字符串。除握手外，result 沿用 CLI 的 success、data 及适用时的 error、results、confirmations，不含 CLI 外层 schemaVersion。一次连接最多一个待确认计划。

| method | 额外参数 | 结果与约束 |
|---|---|---|
| Sources | changes 对象，答复追加 confirmation、choice | 仅 Sources。空对象列举，authorize、revoke、exclude、include 各接 UUID 数组。同连接重传变更并用 confirmations[0].id 答复 save 或 cancel。CLI 和其他连接不能代答 |
| Init | 同 Sync，确认选 initialize 或 cancel | Access::Sync，仅绑定普通项目。只登记本机关系，不授予发布或接收权限 |
| Sync | 可省略 sourceDeviceIds。可选布尔值 includePins、includeGroups 在已初始化的授权项目上分别保存，省略沿用，null 拒绝。答复传 confirmation、choice | 单独签发 Access::Sync，仅绑定普通项目。同连接按 CLI 顺序确认。原有权限不能写入同步结果。超出单帧时改用 CLI 先核实已有结果 |
| SyncDiff | project、可选 sourceDeviceIds、limit、cursor | 仅 SyncPreview 权限，项目、来源校验同 SyncPreview。结果同 CLI diff，超帧拒绝，缩小页或改用 CLI |
| SyncPreview | 可省略 sourceDeviceIds，传入时必须是非空 UUID 数组 | 仅 SyncPreview。按绑定项目返回与 CLI 相同的只读预演。空数组、null、非 UUID、无权来源或其他项目拒绝 |
| Backup | 无 | 预览返回 confirmations 和 data.batch，未发布。无变化返回原 snapshotId、changed=false。全部跳过时 success=false、published=false、snapshotId 为空，逐项列明原因 |
| Confirm | batch、choice，按需传 reading | 同连接答复一次。choice 为 mask、cancel 或 defer。有阅读问题时 reading 可选 grant、cancel 或 defer。取消或暂缓不发布也不新增阅读许可。发布报告 snapshotId、manifest、changed 和 skipped，部分完成有版本但 success=false。申请阅读另查 offlineRead，未返回该字段表示没有新增许可报告 |
| Consent | 首次可传非空 sourceDeviceIds 数组指定已获准的其他设备 UUID，省略时仅本机。答复只传 confirmation 和 choice | 仅 Both。完整确认响应含换行超过 65536 字节时提示缩小来源范围，原待答不变。首次成功生成问题时返回 confirmations[0]，问题明确包含 CLI 和本机数据 RPC。同连接用该 id 答复 grant、cancel 或 defer，结果 data.offlineRead 为 granted 或 unchanged。无需来源，不发布 |
| Batch | batch | 以预览批次核对 Journal 和设备发布链，不采集或发布。已核实返回 projectId、published=true、snapshotId、manifest、skipped，部分完成 success=false |
| RestoreCandidates | project 必须与签发项目相同。可选非空 sourceDeviceIds UUID 数组或 snapshot，二者互斥 | 仅受信启动方独立签发 Access::RestoreCandidates，限已绑定的单个普通项目。复用 CLI 候选预览，每帧重验绑定、来源策略及实际版本。完整响应含换行超过 65536 字节时拒绝，改用 CLI。不能查询历史、提交选择或执行恢复 |
| RestorePreview | 可选 from 或 snapshot，二者互斥。mappings 为可选的 [来源根, 目标根] 字符串对数组。可传 limit 和 cursor | 仅预览本机已授权单项目。from 必须是绑定设备，snapshot 必须是该设备的遮盖快照 ID。省略二者按项目恢复默认规则选版，选中原文时拒绝。仅允许快照内的来源根和该项目已绑定目标根。不接受副本路径、确认或写入，逐次复核 RPC 阅读许可。需连接本机 Codex 核对目标。results 仅含 threadId、decision 和 prepared |
| thread/search | searchTerm，可选 since、until、limit、cursor | 检索令牌可用非空 projectIds 和 sourceDeviceIds 数组收窄范围，不传 snapshot。单项目旧令牌须传 snapshot。结果见[跨项目检索](#local-跨项目检索) |
| Snapshots | 无 | items 给出版本 id、覆盖范围和授权内计数 |
| Threads | snapshot | items 给出 threadId、标题及版本引用 |
| Turns | snapshot、thread | items 按轮倒序，返回 turnId 和摘要 |
| Items | snapshot、thread、turn | 按记录顺序返回 content、byteStart、byteEnd、totalBytes、truncated，首段含附件引用。拼接同一记录的 UTF-8 片段后解析 |

RestorePreview 按 results 分页，data 中的计数覆盖整个计划。沿用下述 limit 和 cursor 规则，因帧长限制实际页长可更小。续页保持相同的来源、版本、映射和页大小，每页重新核对权限与完整计划。默认来源推进、许可变化或计划内容变化使游标失效，收到 -32000 后应重新预览。单条结果或公共元数据无法装入一帧时同样拒绝，不截断或跳过成员。

四种查询可传整数 limit（1～100，默认 20）和 cursor，未指定的可选字段可为 null。以 data.nextCursor 续页，null 表示结束。保持原查询、页大小和版本。每页重验离线阅读许可。拒绝未知字段、附件原文和任意路径参数。帧格式、方法权限、令牌或有效期不符时断开。参数、范围、许可或结果无法核实时返回 JSON-RPC error.code=-32000 和固定提示，不带 result。尚未确认的计划随连接断开失效。Confirm 发送后断线或结果不明，先在有效数据连接调用 Batch，无法核实则停止。不得自动确认、重放或推断取消。

下文为其余业务目标契约。进度通知、其他存储、跨设备及其他传输的版本协商和退出行为仍待冻结。

## 规划中的调用关系

| 调用方 | 入口 | 约定 |
|---|---|---|
| Skill、脚本 | 原生 CLI | 采用版本化 JSON 与退出状态。未完成或待用户处理不能报告成功 |
| CLI | Sync App Server | 进程内调用，共用应用授权、任务与结果语义 |
| Desktop 页面 | Desktop 主进程服务 | 在 Electron 应用内通过受控 IPC 请求桌面操作 |
| Desktop 主进程服务 | Sync App Server | 经私有连接调用 JSON-RPC |
| Web 页面 | Web Server | 同源加载页面，通过 Web API 提交请求并接收任务通知 |
| Web Server | Sync App Server | 校验浏览器访问后在进程内转交请求，保留调用方和授权范围 |
| Sync App Server | Runtime | 调用 [Runtime 用例](../00-governance/ARCHITECTURE.md#rust-模块布局)，由 Runtime 复核操作权限与数据边界，返回业务结果 |
| Adapters 的 Codex Provider | 仅官方 Codex App Server JSON-RPC | 连接已授权宿主或自启官方服务，与 Macaron Sync App Server 区分，接口按版本协商 |

### Sync App Server 业务契约

Web Server 定义浏览器可用的 API 和授权范围，不向浏览器透传任意 RPC 方法。Desktop 可提供额外的本机操作。两端支持的同一业务操作遵循相同的授权与结果语义。独立客户端可经授权直接调用 Sync App Server，无需启动图形界面。CLI 和 RPC 共享业务参数、默认值、范围校验与逐项结果语义。命令行拼写、标准流与进程退出值仅属于 CLI。下表按业务能力组织，不规定方法数量、名称或传输字段。

| 能力 | 输入与操作 | 可观察结果与限制 |
|---|---|---|
| 存储配置与凭证 | 在获授权的配置会话中测试连接、预览、确认或取消 | 返回目标身份、能力、限制和保存状态。临时配置授权不得执行数据任务，凭证不得进入任务结果或通知 |
| 组织偏好与项目绑定 | 读取或更新偏好，查看项目候选，确认项目及逐根路径 | 返回生效偏好、匹配依据、映射和待确认项。创建目录单独授权 |
| 范围与恢复 | 选择来源、项目和版本，预览恢复及逐项资格 | 返回有效范围、拟变更项、跳过原因和可行操作。恢复默认准备选定的合格原文，预览列明新建或复用，不写目标，无效范围不扩大 |
| 候选与决定 | 查看多来源版本、删除冲突与敏感风险，选择、暂缓或取消 | 返回候选来源、允许操作和脱敏摘要。提交时复核范围、内容与版本，失效决定不能生效 |
| 离线历史 | 按已授权范围查询归档、搜索、读取固定版本分页 | 返回命中位置、来源和分页信息，换页复核授权，不因查询恢复会话 |
| 任务与诊断 | 获取任务结果、环境报告、同步差异和容量 | 区分完成、待处理和失败，保留逐项原因。标明观察范围、时效和估算限制。通知或连接状态不能代替最终结果 |

仅通过已授权的服务连接访问对应能力。临时配置服务只开放配置所需子集。具体业务断言见[分层验证](../00-governance/VERIFICATION-RULES.md#独立读回与故障注入)。

### 安装与首次调用

原生安装和 npm 启动器均提供 `macaron` 命令。Skill 先探测当前宿主可访问的命令和版本，按 Plugin 声明的兼容范围检查 CLI JSON 协议。缺失、无法执行或不兼容时，按[发布契约](../30-designs/DESIGN.md#23-发布契约)选择安装或升级路径。先检查 npm 是否可用，有 npm 时优先使用 npm 并沿用用户的源配置，否则从 GitHub Releases 获取原生程序。安装须获授权，完成后复检宿主实际调用的命令和协议。用户拒绝、宿主禁止执行、安装或复检失败时说明原因和下一步，不调用 Setup 或数据命令。启动器透传参数、标准流、退出状态和取消信号。App 和 Web 共用服务协议，无需通过 npm 启动。

### 配置与用户决定

- CLI 使用调用者选定的程序，Plugin 校验宿主命令，App 使用配套服务，Web 校验所连服务。各入口独立校验版本，不替换其他安装。
- 自动开页失败时提供不含秘密的环回地址，一次性授权另行验证。无法安全输入则停止。切换默认数据集须验证并确认，临时读取不改默认值。
- CLI 和 JSON-RPC 返回待选对象、范围、候选版本和可选操作。四入口均可提交选择或暂缓，Runtime 复核当前候选后执行。绑定确认不含建目录授权，创建前单独确认本机路径并检查挂载与权限。

### 存储连接输入

| 后端 | 配置 |
|---|---|
| Local | 持久目录 |
| Git | 仓库地址、目标分支、凭证引用 |
| S3 API | Endpoint、区域、Bucket、前缀、凭证引用 |

### 严格续写判定

Core 依据同一逻辑 ID 的完整归档、已验证的续聊映射和稳定 RPC 观察返回“确认严格续写”“确认没有有效续写”或“无法确认”。仅在共同版本可追溯、旧序列和资源完整保留、存在新增有效业务轮次且排除并发变化时确认严格续写。未新增也须另比元数据。重复分页一致是检测变化的手段，不能证明独占。来源断链、分页漂移、压缩不能解释或证据不足返回无法确认，不推进基线。

### 官方接口与结果边界

初始化时按[最低版本要求](../10-requirements/REQUIREMENTS.md#1-业务目标)核对提供服务的 codex-cli 版本，不用 Desktop 构建号代替。达到下限后仍按操作核对所需 RPC 能力，缺失时说明受影响的操作。

**本版采集契约（运行保护待验证）。** 选择前按[项目识别与选择](../10-requirements/REQUIREMENTS.md#3-项目识别与选择)展示执行宿主、所连官方服务、本机项目授权边界及已知缺口的原因、数量（或未知）和影响。仅认执行宿主上受信的本机连接。Desktop SSH 挂载与直接跨主机采集均未支持，提示在项目所在宿主备份。另列未支持的附属持久线程，区别普通 Fork 与附件。不得以名称、路径、Desktop ID 或 attachedToThreadId 判定远程归属。

指定不支持或无效项目时写前整次拒绝。已知 ID、单会话及重试同样核验宿主、授权、支持范围和成员关系。归属未知、冲突、权限不足、过滤、失联或读取失败须报告缺口，暂停受影响项，不归 Default、不推断删除、不推进受影响基线、不回退全量。仅 projectId 为 null 不证明无归属。项目零命中时报告范围与观察数，覆盖未知须明示。预览退出 0 仅表示观察一致。实际备份零命中不得报成功、发布空快照、返回新快照 ID 或覆盖旧版。独立项已保存时分别报告保存范围和缺口。

| 用途 | 官方方法 | 不满足时 |
|---|---|---|
| 枚举与核验 | 普通 thread/list 省略 includeAttachedThreads，分开活动、归档及受支持来源，thread/read、thread/turns/list、thread/items/list 取全页 | 仅在上述范围内按已知 ID 核对零轮目标。原生 thread/search 和 project/list 需实验能力，禁用或漏项时说明覆盖缺口，不能推断删除 |
| 资源及项目 | 用户消息中经授权的 localImage.path 可在源宿主经 fs/readFile 读取 dataBase64。协商后使用 thread/images/read、thread/items/read、project/list、project/read 等实验接口 | 缺少必需字段时限制操作，不按目录猜项目 |
| 新建续聊 | thread/start → thread/inject_items，传经验证转换的 Responses items | 仅在本次专属新目标注入一次。未知结果冻结本次尝试，不重发。禁用云专用 history 参数 |
| 多根准备 | 获授权后在目标准备阶段用 thread/resume 同时传 cwd 和完整 runtimeWorkspaceRoots | 不用 resume 做只读检查。仅更新 cwd 无法确认工作区根列表 |
| 关联 | thread/attachment/add、thread/attachment/list、thread/attachmentOwner/list | 检查所有页、实际载荷及映射。existing 不能证明版本匹配 |
| 本地状态 | thread/name/set、thread/archive、thread/unarchive 仅按明确授权使用 | 失败单列，不能通过回退、删除或发送消息修复 |

业务请求中的 threadId 是数据集内逻辑 ID。Provider 请求的 threadId 是宿主本地原生 ID，两者不得混传。结果按项给出 logicalThreadId、sourceRevision、targetThreadId（可空）、archiveVerified，以及以下独立结果。

| 逐项结果 | 返回规则 |
|---|---|
| contextStatus | 未请求、准备中、已准备、未知、受阻。新建时核对本次成功回执，复用时核对同版本既有成功回执。与映射及目标读回一致时均返回已准备。复用不发起注入。容量不明或超限时停止准备，保留归档 |
| listed、opened | 分别表示原生列表可见和已核实打开对应目标。未观察为 null。仅发起协议导航不能返回 opened=true。Desktop 打开状态不作为 [RST-04](../40-readiness/READINESS-RESTORE.md#rst-04) 判据，按 ID 读回和恢复会话不能推断界面已打开 |
| contextVerified | 仅在用户明确发起提问后真实模型回复准确包含来源独有信息时为 true，未验证为 null。模型拒绝时单列续聊失败原因，不撤销已验证归档 |

中断或多候选时返回 operationId 与原因。已记成功且目标未变时只补关联。回执丢失不能用零轮或关联记录推断成功。用户确认重复风险后方可另建副本，使用新的操作和目标 ID，保留原尝试。未达到请求目标的项按部分完成或失败返回，禁止将服务响应、关联存在或 Turn 完成单独解释为业务成功。

## CLI 命令树

以下是首版目标契约。命令叶节点共 23 个。Rust CLI 调用进程内 Sync App Server，普通命令无须启动独立服务进程。方括号表示可选，省略号表示可重复，尖括号内容须替换为实际值。

```text
macaron
├── setup
├── server
├── backup
├── restore
├── sync
├── status
├── diff
├── verify
├── doctor
├── inspect
├── repair
├── device
│   └── list
├── project
│   ├── list
│   ├── bind <project> <path>... 或 bind <project> --map <source> <target> [--map ...]
│   ├── archive <project>
│   └── unarchive <project>
├── snapshot
│   └── list
└── thread
    ├── list
    ├── read <thread-id>
    ├── search <text>
    ├── occurrences <thread-id> <text>
    ├── turns <thread-id>
    └── items <thread-id> <turn-id>
```

### 公共选项

- `-h` / `--help` 显示当前层帮助，`-V` / `--version` 显示程序版本。协议探测用 `macaron --version --json`。
- `--json` 选择机器输出，不改变授权和遮盖策略。除帮助和前台 server 外，所有叶命令均支持。无此选项时面向终端用户输出。

**宿主上下文。** Skill 调用时由宿主通过可信进程上下文向 Provider 提供调用会话、当前 Thread 与本次 Turn 起点。可信传递机制待宿主验证，不新增可伪造授权的 CLI 参数。Provider 复核身份和稳定前缀，只排除当前未完成轮次。无法核验时跳过受影响的活动会话并返回未完成原因，不覆盖、不推断删除。独立终端没有宿主上下文时仍检查活动写入。
- `--non-interactive` 用于自动化。禁止弹窗、等待输入和代替用户选择。手动 Skill 请求使用 `--json`，有待确认项即返回，不从标准输入读取答复。非交互标记独立决定无人值守策略。
- `--dry-run` 只计算计划，不发布、写入目标、推进基线或调用有读修复副作用的接口。预览成功仅代表计划已算出。
- `--confirm <id>=<value>` 可重复，仅用于产生待确认项的写命令。与 --dry-run 或 --non-interactive 互斥。无通用强制执行选项。
- 除公共选项外只接受下表及历史查询节列出的参数。拒绝未知参数、缺值、冲突选项和重复的单值参数。名称重名须改传 ID，非法选择不得回退到全部范围。

### 配置与服务

| 调用 | 参数与行为 |
|---|---|
| `setup --storage local` | `--path <directory>` |
| `setup --storage git` | `--repository <url>`，可选 `--branch <name>` |
| `setup --storage s3` | `--bucket <name> --region <region>`，可选 `--endpoint <url> --prefix <path>` |
| `setup` 设置偏好 | Local 用 `setup --project <同步ID> --include-pins true --include-groups false`。至少指定一个开关，省略项沿用，缺省均关闭。仅有一个普通绑定项目时可省略项目。`--dry-run` 仅预览。正式 sync 在已核实原文成员上按保存值双向同步，返回 data.organization 的开关、宿主更新数 updated 和字段写入数 fieldWrites。双关不产生组织结果。organizationConflict 保留冲突值，organizationUnknown 表示结果未全部核实。失败时 data.organization.items 按逻辑会话和本机目标返回启用项 pins、groups 的宿主状态，unchanged 无需移动，verified 已读回，notApplied 未应用，unknown 需重新核实。 |
| `setup` 管理来源 | `--authorize-device`、`--revoke-device`、`--exclude-device`、`--include-device` 各接设备 UUID，可重复。授权与参与协调分别管理。同一维度矛盾操作拒绝 |
| `setup --credentials` | 仅开启存储服务凭证页面。维护动作须单独确认并复核目标，取消不改变原凭证。目标为当前绑定或同次明确传入的非敏感连接参数。完成后返回凭证就绪结果，不代替配置提交和业务确认 |
| `setup` 无参数 | 人工终端可打开完整向导。仅传 `--json` 时读取脱敏配置摘要，不自动开页。Skill 配置时明确传非敏感参数 |
| `server [--port <1..65535>]` | 目标为启动前台 Web Server，进程内调用 Sync App Server，开发版仅支持参数解析。默认动态端口，仅环回监听。进程退出即停止，不接受业务确认参数 |

参数化 setup 支持 --dry-run 与 --confirm。--credentials 与预览、业务确认及非交互模式互斥。首次配置须给出完整目标，更新偏好沿用既有绑定。拒绝凭证参数、含认证信息或签名的 URL。凭证页面按目标隔离凭证引用，切换目标必须重新核验。无人值守不能请求向导或凭证页。

### 业务与资源参数

| 命令 | 可选参数 | 行为 |
|---|---|---|
| `backup` | `--project` 或 `--thread`，单会话可用 `--snapshot <id>` 固定已发布版本，`--output <file>`，`--redaction mask` 或 `original`，`--dry-run`，正式单项目 Local 原文可重复指定 `--allow-image <绝对路径>`，单项目 Local 可用 `--offline-read grant` 或 `--offline-read revoke` 单独管理阅读许可 | 默认保存到绑定仓库，默认 mask。original 表达请求，仍需风险授权。output 生成独立包，不推进设备引用 |
| `restore` | `--project` 或 `--thread`，`--source`、`--snapshot`、`--replica`、`--from`、`--map`、`--include-archived`、`--dry-run` | 单会话快照可加 `--continuation <目标线程ID>/<提问轮次ID>` 核对续聊。增量恢复及外部导入默认为选定的合格原文准备续聊目标。仅查阅用 thread 查询。默认排除离线归档项目 |
| `sync` | `--project`、`--from`、`--dry-run` | 只协调当前数据集，按项目选择。拒绝单会话、固定快照和临时来源 |
| `status` | `--offline` | 默认读取当前状态。离线读取本机状态与上次授权观察，不访问远端，未知值用 null |
| `diff` | `--project`、`--from`、分页 | 返回待同步差异与阻断原因，不应用变化 |
| `verify` | `--source`、`--snapshot`、`--project` 或 `--thread` | 校验指定包或已发布版本及依赖，默认检查当前授权视图，完整性通过不代表允许原生恢复 |
| `doctor` | `--trusted-codex <绝对路径>` | 默认静态检查，可显式核对受信宿主握手，无需存储 |
| `inspect` | `--project`、`--thread` | 授权范围、关联、可见性与依赖缺口，不执行恢复 |
| `repair` | `--project`、`--register`、`--thread`、`--dry-run`、`--confirm` | 显式登记或重绑已有目标，预览后逐项确认，禁止注入 |
| `device list` | 分页 | 显示设备身份及本机授权、排除状态，不泄露未授权历史 |
| `project list` | `--source`、`--snapshot`、`--from`、分页 | 默认本机项目，明确来源时列出其可读项目 |
| `project bind` | 路径列表或逐根 --map，二者互斥 | 首次绑定或更新本机一个或多个根目录，确认映射，不移动项目文件 |
| `project archive`、`project unarchive` | 见命令树位置参数，Local 已保存完整原文可重复指定 `--allow-image <绝对路径>` | 设置项目离线归档状态，复用既有保护检查，不批量更改原生 Thread 归档 |
| `snapshot list` | `--from`、`--project`、时间范围、分页 | 列出获授权且已正式发布的快照，按创建时间倒序 |

`--project <name-or-id>` 和 `--from <name-or-uuid>` 可重复并去重。正式 Local CLI 用同步 ID 指定项目，省略项目范围时覆盖全部已授权项目。首次发布仍须确认范围。`--thread <id>` 与项目选择互斥。映射不筛选项目或扩大授权。

- `restore --map <project> <source> <target>` 可重复，每次指定项目及一对来源根路径和本机目标路径。保留 `--map <project=path>` 简写，仅用于单根来源。重名时用 Sync ID。
- `project bind <project> --map <source> <target>` 可重复传入 --map。位置参数形式只提交本机候选路径，不能按顺序自动配对。
- 来源根须属于所选项目的来源视图。多来源有歧义时先选来源。相同路径对去重，同一项目同一来源根指定不同目标时拒绝请求。仅更新已确认的路径对，保留未指定项。

`--source <path>` 只接受独立归档包，禁止传入 Codex 内部目录。`--snapshot <id>` 指当前仓库正式版本。两者与按设备选择的 `--from` 三者互斥。指定快照不能绕过来源授权。排除项约束按设备恢复和同步，历史查询仍按读取授权执行。

**正式 Local 快照续聊**　使用正式 setup 和已绑定的单根或多根项目。默认 mask。要在正式 Local 库保存未经遮盖的原文，先运行 `backup --project <同步ID> --redaction original --json`，核对风险类别、数量及未检查范围后在原命令追加 `--confirm <发布ID>=original`。取消选择 cancel。发布许可不授予阅读。普通 CLI 和本机数据 RPC 项目许可只覆盖默认 mask 发布，列表、轮次和条目均排除显式 original，即使内容没有命中风险。显式原文不提供联合项目授权。originalVerified 表示已核实原文表示和来源工作目录，恢复前仍检查版本、依赖、风险和目标。

**正式 Local 媒体**　备份时仅上述单项目 original 允许重复传入 `--allow-image <绝对路径>`，与 thread、output、dry-run、offline-read 和 mask 互斥。预览及确认都要传入本次允许的路径。授权只覆盖该项目有效历史中路径完全一致的用户 localImage，同路径的 Fork 也在所选项目范围内。使用当前用户私有的规范父目录（Unix 0700，Windows 私有 NTFS），不支持链接、内部目录或目录授权。终端历史可能留存命令参数。拒绝、不可用及损坏等按 mediaIssues 逐项报告并跳过相关线程。预览 resources 为按内容去重的有效资源数，missing 单列明确缺图的引用数。预览与现场发布报告中，mediaIssues 和 missingMedia 分别列出受阻引用和明确缺失引用。两者均以 thread、record 和 pointer 定位。record 从 0 起，按该线程有效轮次依序展开所有条目，含助手回复。pointer 相对该条目的 item。mediaIssues 的 index 仅表示缺口列表序号。位置不含来源路径、来源键或原生轮次及条目 ID。两表和计数均覆盖本次采集，包括跳过的线程，缺图数不代表已经发布的占位数。发布结果按 results 核对。

经单版本 grant 后，`thread read <ID> --snapshot <SNAP> --replica <COPY> --json` 的 versions[0].resources 在附件索引可验证时返回逐引用的 record、slot（均从 0 起）、kind、missing、blob 及 url。url 含原始附件或 404 的 Base64 数据，按敏感原文处理，禁止写日志。终端文本只列引用。项目许可、旧配置和普通分页不提供该载荷。恢复预览 resources 按位置计数，含 missing 所列占位。archiveOnly 为真时只支持另行授权阅读，不提供原生写入确认。升级前含附件且无媒体索引的原文副本只可按单版本许可查阅历史，省略 resources，不导出图片。旧项目的普通查阅权限不变。新版索引缺失、损坏或版本未知时拒绝恢复。已验证的旧格式限 #66 主线明文 Local。开发分支曾使用的 media 裸数组不在支持范围内，读取该清单时拒绝处理，不迁移或覆盖原库。

换机时从可信来源复制完整 Local 仓库，勿复制设备身份、配置或私有回执。目标机使用独立的正式配置并绑定已有项目。`--replica` 仅为该次操作选择只读的正式仓库目录，使用绝对路径。省略时恢复读取当前本机仓库。核对返回的数据集、设备、快照、目标项目和路径，仓库内摘要不能证明发布者身份。

若通过 `setup` 加入已有明文库，先在该库绑定本机项目。首次恢复其他设备的版本时必须显式提供 `--map`。切库后原库的阅读许可和确认答复不适用。使用单版本许可查阅时仍需通过 `thread read` 指定 `--replica` 和快照。切回原库可使用该库尚未撤销的许可。

```sh
macaron restore --snapshot "$SNAP" --thread "$ID" --replica "$COPY" --map "$SYNC" "$OLD" "$NEW" --dry-run --json
macaron restore --snapshot "$SNAP" --thread "$ID" --replica "$COPY" --map "$SYNC" "$OLD" "$NEW" --json
macaron restore --snapshot "$SNAP" --thread "$ID" --replica "$COPY" --map "$SYNC" "$OLD" "$NEW" --confirm "$RESTORE=restore" --confirm "$READ=grant" --json
macaron thread read "$ID" --snapshot "$SNAP" --replica "$COPY" --json
```

恢复会核对目标宿主的全部项目页，要求目标 ID 唯一且根目录与绑定一致。来源根和工作目录按来源的 Unix 或 Windows 绝对路径拆分，Windows 来源前缀忽略 ASCII 大小写，Unix 前缀严格区分大小写。映射时只把相对后缀逐级追加到本机目标。后续版本有跳过项且缺少该成员时，保留已获准的完整旧版阅读，暂停原生恢复。

SYNC 为来源同步 ID，OLD、NEW 是来源和目标根。单根支持简写。首次跨设备恢复须对同一 SYNC 逐根重复 `--map SYNC OLD NEW`。预览核对 data.previousMappings、data.mappings、cwd 和 runtimeWorkspaceRoots。已有映射时可只改一对，其余按来源根保留。正式单线程、完整项目和已发布原文独立包首次交接成功后保存映射。独立包可用 `restore --source <文件> --map SYNC OLD NEW`，多根重复参数。后续相同数据集、来源设备和来源项目可省略映射，仍需确认恢复。核对另一入口已有的关联仅作只读复用，不更新映射。项目绑定与恢复授权分开，改绑不会移动已有线程。来源根外、嵌套根失效、越界及链接路径均暂停。目标子目录必须存在且私有。预览退出 0，不启动宿主。去掉 dry-run 后退出 1 并给出确认项。核对后分别回答 restore、offlineRead。只答恢复不开放副本阅读。只答 grant 时保存该会话版本的阅读许可，恢复未完成，退出 1。再次取问题后可单独答 revoke 撤销该许可。副本许可独立于本机项目的 --offline-read。读取本机正式库中的指定原文时，同样用上述单会话流程，COPY 指向本机正式库，单独答 grant 后用 thread read 加 --replica 查阅。授权仅覆盖该线程和快照的 CLI 详情，不开放项目列表或 RPC。即使恢复结果未知，仍可重跑原命令，单独回答 offlineRead 项的 revoke。撤权只使该许可和旧答复失效，保留原生写入冻结和关联。

**Local 项目预览**　restore --dry-run 与 RestorePreview 共用 Runtime 的恢复计划。data.preview=true，data.projects 为项目数，多项目时逐项查看 results。每个项目以 projectId、sourceDevice、snapshotId 和 threads 标明所选项目、设备、实际版本和快照成员数。mappingRequired=true 时按 sourceRoots 补齐或修正映射，暂不计算动作。映射核实后查看 mappings 和 targetRoots，actions 统计准备或复核的成员数，逐项决定见 results。跳过和受限成员不计为可执行动作。预览不生成恢复确认。

**Local 项目恢复**　省略 --thread 和 --source 时，restore 从当前正式 Local 仓库选唯一来源。--replica 可改用同数据集的绝对目录，--from 选一个来源设备，--snapshot 固定历史版本，与 --from 互斥。--project 按来源同步 ID 限定，逐根 --map 也能指定同一项目。只给项目、设备或副本均可预览来源。锁定或凭证错误时整次拒绝，不回退其他来源。其他设备未映射时退出 1，按 data.sourceRoots 核对全部来源根，单根另有 data.recommendedRoot，再补充已绑定目标。项目恢复的 data.targetRoots 列出完整本机授权根集合。单来源根时 data.targetRoot 取 data.mappings 中该来源根对应的目标，即使目标项目另有排序更靠前的根。多源歧义、跨库、来源不可用、未完成的最新发布或冲突范围均停止。默认跳过归档项目和归档成员，显式纳入见[项目范围](#正式-local-项目范围)。

~~~sh
macaron restore --project "$SYNC" --map "$SYNC" "$OLD" "$NEW" --dry-run --json
macaron restore --project "$SYNC" --map "$SYNC" "$OLD" "$NEW" --json
macaron restore --project "$SYNC" --map "$SYNC" "$OLD" "$NEW" --confirm "$PLAN=restore" --json
~~~

核对 data 的 dataset、sourceDevice、snapshotId、projectId、targetProject、targetRoot、localCount、skipped 和 warning。localCount 只计宿主两类列表观察数，skipped 是发布时未收录数。results 每项按 threadId 给出 decision。archiveOnly 表示媒体仅供查阅，newThread 为 false，不创建目标或授予 offlineRead。含此项时预览和部分执行均退出 1，其他合格项可继续。prepare 准备缺项，verifyExisting 复核同版回执，queryOnly、archived、risk、missingOrUnverifiedSource、unsupportedContentOrMapping 分别表示仅查询、归档、风险、来源缺失或无法核验、内容或映射不支持。relationshipUnknown、localMissing、frozen、unverified、targetOrSourceChanged、paused 均不算完成。确认后按 prepared、targetThreadId、reused 核实实际结果。成功项沿用单项 association 和 listed，已续写、关联不符等失败项按单项回执返回 frozen 和 error。复核未交接目标时可能独占线程补关联，不重复注入。--dry-run 全部合格退出 0，预览不创建目标。待确认、取消、部分跳过或未完成退出 1。取消用 --confirm "$PLAN=cancel"。项目确认不授权阅读。显式选择当前默认目录时，须按本次命令重新确认，项目恢复复用同一目录的已验证目标。当前无法查询正式删除记录，离线时也未核对其他来源的后续变化。

**单线程范围**

正式 Local 每轮接收一条含文本或已验证图片的用户消息、一条助手文本，中间允许已完成且可唯一配对的 commandExecution。独立包、Git 和 S3 不扩展工具转换。生成图和工具附件可在支持的原文记录中查阅，未支持的转换暂停注入。风险命中暂停模型上下文准备，遮盖、依赖不全、未发布或路径越界时拒绝。准备成功返回 targetThreadId 和 prepared，discovery=readById 只证明重连后可按 ID 定位。旧轮次在 Macaron 查看。重复执行先重新取确认，成功时 reused=true，结果未知时 frozen=true，禁止自行删除关联重试。不会自动发送新回合或推进同步基线。

**连续换机与容量**

使用正式 Local 的 restore 指定快照、会话、副本及根映射。在 B 分别确认恢复和该版本的阅读许可，重启后手动续写，再执行 backup --project <B 的同步 ID> --redaction original。B 须能访问获准的 A 副本。C 使用 B 的快照、B 的目标线程 ID 和 B 的项目映射重复恢复。thread read 返回的 turns 中，继承轮附带 inherited，字段 dataset、device、snapshot、thread、turn 指向来源版本和原始轮次。本机新增轮不带此字段。只注入上下文，旧轮保留在归档中。

正式快照恢复在创建前通过 config/read 核对目标 cwd 的原生信任。Macaron 的目录绑定不授予 Codex 信任。遇 Git 根、宿主自定义根标记或当前目录的 .codex 时，无法确认对应根已受信任则暂停该项，保留归档并提示核对原生设置或另选已授权目录。此时不写入创建意图，可以重新预览确认。已开始写入后遇到不确定状态仍按原规则冻结，不自动重建。

正式快照恢复不指定审批与沙箱覆盖值，由宿主按目标 cwd 解析本机策略。单线程首次准备成功时 data.targetPolicy 返回 thread/start 的 approvalPolicy 及 sandbox 类型。重启时以 thread/resume 的当前策略为准。不会从归档安装技能。已核实的 404 保留原槽、缺失标记和占位图摘要，续存时不读取旧路径。

正式快照恢复在创建原生目标前要求本机用户提供私有文件 ~/.macaron/context-budget.json。Unix 权限 0600，Windows 使用私有 ACL。文件按下表填写 JSON 对象。由操作者核实模型供应方的可靠上界，无法提供时保留归档，暂停准备。此检查也适用于共用该流程的项目恢复和远端快照。不会读取副本中的预算配置。旧回执复核、只读查询、撤权和独立包沿用各自路径。

| 字段 | 含义 |
|---|---|
| model、provider | 非空字符串，分别与目标 cwd 的 config/read 生效 model、model_provider 严格匹配 |
| window | 正整数，等于显式 model_context_window。配置自动压缩阈值时再取两者较小值 |
| reserve | 正整数，覆盖系统与开发者指令、工具定义、消息封装、续写及输出等未计入注入项的最大 token 开销 |
| tokensPerByte | 正整数，注入项紧凑 JSON 每个 UTF-8 字节的保守 token 上界，覆盖模型编码及转换差异 |
| tokensPerImage | 每张图的额外 token 上界，含图时须为正整数，无图可填 0 |

**默认行为和核对步骤。** Macaron 不内置模型名单、窗口或测试预算。用户可用 macaron restore --help 查看入口说明。对 Local、Git、S3 的正式快照按以下顺序核实。

1. 在目标设备上按恢复预览的 cwd 调用官方 App Server config/read，参数为 cwd 和 includeLayers=false。只核对 config 中的 model、model_provider、model_context_window 和可选的 model_auto_compact_token_limit，不导出完整配置。模型或窗口未明确时先在本机核实并配置，不根据来源设备或模型名称推算。
2. 用所选提供方、具体模型及目标指令与工具的可靠计量资料确定上表各上界。按表中字段在目标用户的 Macaron 目录保存一个私有 JSON 对象。没有可信数据时不要复制测试数字，仍可按已获许可查阅归档。切换模型、指令、技能、工具或提供方后重新核定。
3. 预览不创建线程，也不承诺容量。确认后在首次原生写入前核验。可计算时，单线程返回 data.capacity，项目逐项返回 results[].capacity。upperBound 为 reserve + 紧凑注入 JSON 的 UTF-8 字节数 × tokensPerByte + 图片数 × tokensPerImage，limit 为有效上限。二者单位均为 token。超限时保留两个数值，便于核对差额。未知时不返回伪造计数。未配置预算也能复核既有回执、补关联或撤权。

配置缺失、型号不匹配、计算溢出或超限时退出 1。核对本机预算和有效配置后重新确认。prepared 仅证明准备完成，后续用户提问由用户自行发起，Macaron 不自动发问或重注。预算依据由用户提供，Macaron 无法通过 0.180.0 RPC 验证供应方的计量规则。

**续聊结果。** 沿用已准备的单会话 `restore --snapshot <快照> --thread <来源线程>` 及副本、映射参数，加 `--continuation <targetThreadId>/<turnId> --json`，不带确认或预演参数。目标取自准备回执，轮次取自用户提问连接的 turn/start 响应或 turn/completed 通知。须保有该版本阅读许可。命令复核归档、准备和交接回执、目标关联与目录，再通过 thread/read（includeTurns=true）核对唯一包含 userMessage 的指定轮次。交接时原生轮次为空。

- data.continuation 为 rejected 时退出 1。仅 failed 且 error.codexErrorInfo 为 contextWindowExceeded 才报告上下文被拒绝，返回同名 reason。排除原因后用户可在原目标手动重试，用新轮次 ID 查询。
- completed 且有非空模型回复、无错误时返回 completed，退出 0。缺失轮次、普通失败、原因不明或 RPC 无法核实时返回 unknown，退出 1。不依据错误文本推断原因。回执或许可不匹配时停止查询。
- 上述三种结果分别保留 data.archiveVerified=true、prepared=true 和 contextVerified=null。轮次完成不证明回复正确引用了来源信息。

正式 Local 单项恢复的 data.operationId 按数据集、来源设备、快照和线程定位。来源目录推进后旧确认失效。原快照及后续可见性仍合格时，重试使用原命令重新确认。成功时 association=verified 表示目标关联及唯一归属均已核验，legacyReadOnly 表示旧回执仅做只读复核。listed=false 表示本次列表未发现，按 ID 读回仍有效，不代表删除。遇写入争用、用户新增、关联冲突或回执不明，退出 1 并报告暂停原因。只允许对有注入成功回执且未交接的新格式目标取得独占后补关联。

正式 Local 备份成功项的 publication 为 mask 或 original。maskedCount 是实际遮盖数，queryOnly 为真时只可查阅。originalVerified 只表示存在原文证明。默认项目恢复在相邻的完整同版表示中优先核验原文，命中风险仍跳过。指定快照不换版，新版只有遮盖时不回退。备份复用时 data.published 和 changed 均为 false，单项目沿用旧目录时 snapshotId 指向请求的表示。批次中 data.projectVersions 按项目列出 publication，reusedSnapshot 指向实际复用的快照。其他项目有变化时，按批次 ID 恢复仍固定到当时选用的表示。

**已发布单会话包**

从本机已绑定的 Local 项目选择一个正式版本和一个成员。下例使用明文仓库及明文包。原图在发布时用 --allow-image 逐路径授权。导出不读取原路径。文件和父目录须私有，使用绝对路径，不覆盖，包上限 4 MiB。

```sh
macaron backup --thread "$ID" --snapshot "$SNAP" --output "$FILE" --redaction original --json
macaron backup --thread "$ID" --snapshot "$SNAP" --output "$FILE" --redaction original --confirm "$EXPORT_ID=original" --json
macaron verify --source "$FILE" --json
macaron thread read "$ID" --source "$FILE" --json
macaron restore --source "$FILE" --map "$SYNC" "$OLD" "$NEW" --dry-run --json
macaron restore --source "$FILE" --map "$SYNC" "$OLD" "$NEW" --json
macaron restore --source "$FILE" --map "$SYNC" "$OLD" "$NEW" --confirm "$IMPORT_ID=restore" --json
```

确认绑定版本内容、输出路径、目录身份和表示。取消不写包。

verify 和 thread read 不需要仓库或宿主。核对 format 为 macaron.single.1 或 macaron.sealed.1、coverage 仅含该 ID、snapshotId、projectId、original、queryOnly、records、resources 和 sha256。通过可信渠道独立比对摘要。包内校验无法认证发布者。thread read 会输出正文和资源，只在可信终端查看。遮盖版本使用 mask 导出及确认，queryOnly=true，恢复退出 1，不提问、不写入。不能用 original 提升遮盖版资格。

目标需已有唯一项目绑定。SYNC 为包内项目同步 ID，OLD 和 NEW 为来源根和目标根。原路径匹配时可省略映射。导出和恢复各自退出 1 请求确认，五分钟内沿用原参数答复。仅支持逐轮用户文本或图片与助手文本配对的完整原文。原图缺失、无法隔离、校验失败或恢复风险未排除时暂停。成功按 targetThreadId、association、prepared 和 reused 读回。listed=false 时可按 ID 读取。已包含旧版时核对目标并记版本回执。同版在正式恢复和包导入之间切换时，先核对 newThread。已有另一入口的可验证回执则只读复核关联，成功返回 reused=true。旧回执缺少跨入口凭据、写入未决或目标改变时暂停，保留原回执。不能安全追加、出现分叉或本机新增时退出 1，不推断已补入。不核对远端后续变化，不推进同步基线。

**旧版纯文本上下文包**

不指定 --snapshot 时，沿用纯文本上下文包。verify --source 可校验其摘要，format 为 context.1。指定私有 HOME、CODEX_HOME 和私有传输目录，以下路径使用绝对路径。仅接收单个原生线程，每轮必须已完成且恰有一条用户文本和一条助手文本，包上限 4 MiB。工具项、图片、混合内容及脱敏查询夹具均不能用于此入口。

```sh
macaron backup --thread "$ID" --output "$FILE" --redaction original --json
macaron backup --thread "$ID" --output "$FILE" --redaction original --confirm "$EXPORT_ID=original" --json
macaron restore --source "$FILE" --dry-run --json
macaron restore --source "$FILE" --json
macaron restore --source "$FILE" --confirm "$IMPORT_ID=restore" --json
```

两次未确认命令分别退出 1，从各自 confirmations 取 id，五分钟内在同一目录确认。预览核对消息数、风险计数与摘要。明文包只交给可信目标，摘要需与独立可信来源比对，包内校验不能证明来源。两类独立包均限 4194304 字节。在同目录写完、同步并读回核验后才发布，导出不覆盖已有文件。空间不足时旧包仍可用，释放空间后使用未占用的路径重试。导入在当前工作目录创建新线程，通过官方 RPC 注入上下文并重新连接读回线程。contextPrepared 表示目标可定位，nativeHistory=false 表示不重建界面旧回合。命令不会发送续聊请求。固定 HOME 下以目标 CODEX_HOME 和包摘要去重，回执在 HOME/.macaron-imports。若写入中断留下空回执，停止自动重试并核对目标，不自行删除回执或换目录重试。本入口不处理项目映射和增量同步。

分页使用 `--limit <n>`（默认 20，范围 1～100）和 `--cursor <opaque>`。列表按稳定顺序读取，翻页保留查询条件。时间范围见下文。

## 任务参数

以下为命令到 Runtime 用例参数的映射。各入口共享参数语义。CLI 示例不代表已实现。来源权限和选择规则见[需求 §4](../10-requirements/REQUIREMENTS.md#4-来源与保存范围)。

| 参数 | 业务含义 | 校验规则 |
|---|---|---|
| operation | backup、restore 或 sync | 由入口显式指定 |
| source / target | 来源与目标 | Restore 省略 source 时读取默认备份源。显式 source 仅本次使用。来源缺失或不可用时不自动换源，禁止将 Codex 内部目录作为来源 |
| snapshotId | 指定历史版本 | 默认 Restore 汇总已授权且未排除的来源，最新有效业务版本仅采用已授权完整原文。指定已发布历史版本固定其表示和实际覆盖范围。允许读取已授权但已排除设备的指定快照，快照 ID 不授予访问权。预览固定版本，不替换指定版本。从独立包恢复不接受此参数 |
| includeArchivedProjects | 恢复时纳入离线归档项目 | 默认 false，不改变归档标记 |
| scope | all、projects 或 thread | all 每次动态包含新增项目，projects 仅限指定的一个或多个项目，thread 仅限[会话选择范围](../10-requirements/REQUIREMENTS.md#32-会话选择范围p0)允许的操作。首次执行须明确授权范围 |
| sourceDeviceIds | 仓库 Restore 和 Sync 的来源设备 UUID 数组 | 省略时选数据集所有已授权、未排除的设备，Sync 排除本机。显式指定设备不能绕过排除。固定快照或独立包 不扩展来源。显式指定一个或多个，仅限本次，按 UUID 去重，与项目范围独立。CLI 重复使用 `--from` |
| projectIds | 项目 Sync ID 数组 | projects 必须提供非空数组，按 ID 去重。all 禁止携带。预检发现任一无效或未授权 ID 时拒绝整个请求，不回退全量 |
| threadId | 指定一个逻辑会话 ID | scope=thread 必填，与 projectIds 互斥。须核实来源、归属及项目授权。无效、歧义或不支持时拒绝，不回退到更大范围 |
| projectMappings | 项目映射数组，每项含 projectSyncId、roots（source、target 路径对列表） | 按选定来源校验，原生项目 ID 由本机确认。绑定与建目录分别授权 |
| projectMatch | 仅显式或允许相似推荐 | 按[绑定规则](../10-requirements/REQUIREMENTS.md#31-项目绑定有效性检查)返回候选及依据，唯一同名也须首次确认 |
| includePins | 是否同步置顶 | 独立布尔值，未配置为 false，已配置沿用保存值，双向生效 |
| includeGroups | 是否同步分组 | 独立布尔值，未配置为 false，已配置沿用保存值，双向生效 |

按设备选择和固定快照的授权边界见[来源设备选择](../10-requirements/REQUIREMENTS.md#41-restore-与-sync-来源设备选择)。各入口均不提供回收站操作。Sync 结果列出自动删除项，保护期不代表可恢复期限。

## CLI 调用示例

所有入口只提供增量恢复，不接受恢复模式或强制覆盖参数。指定单项目同步示例为 `macaron sync --project bento`。可重复传入 `--project`，例如 `macaron backup --project bento --project gitdav`。重名须用 Sync ID 消歧。

| CLI 示例 | 行为 |
|---|---|
| `macaron restore` | 从默认源恢复全部已授权项目，沿用映射或推荐路径 |
| `macaron restore --project bento` | 仅限定项目，不改变来源 |
| `macaron restore --snapshot <id>` | 选择历史版本 |
| `macaron restore --source ./backup.codexsync` | 从外部备份恢复 |
| `macaron restore --source ./backup.codexsync --map bento=/workspace/bento` | 单根项目指定来源与目标目录映射，映射本身不筛选项目 |
| `macaron restore --project bento --map bento /src/api /work/server --map bento /src/web /work/ui --dry-run` | 预览同一项目两对目录及受影响会话 |

`--source`、`--project` 和 `--map` 可独立使用。未指定映射时，按已确认的身份绑定或推荐路径处理。新映射、身份歧义及需要人工裁决的冲突须确认。

授权范围内的预览按项目和来源列出逐根状态、候选依据及相关 Thread 的 cwd 映射结果、待确认原因。会话特例按 Thread 单独确认，不改变整个项目。通过现有确认回路复核，非交互不猜测。向模型、日志及受限输出返回时沿用脱敏和访问规则。

**选择单条会话。** 一次性 Backup、Restore 以及 Browse、Verify 支持 `--thread <id>`。项目仍是授权与处理边界。持续 Sync 沿用项目范围，部分快照仅补入实际覆盖内容。

### 检查与预览

| 目的 | 命令 |
|---|---|
| 判断当前环境和数据能否安全操作 | `macaron doctor` |
| 查找本机未识别的会话和缺失依赖 | `macaron inspect --project P` |
| 先预览，再确认修复动作 | `macaron repair --project P --dry-run`、`macaron repair --project P` |
| 查看待同步汇总，离线时标明远端观察时间 | `macaron status`、`macaron status --offline` |
| 按项目查看每条会话的变化方向和冲突 | `macaron diff` |

## 历史查询

**输出授权。** App Server 在序列化之前区分可信本机交互与模型输出。Skill、重定向及身份不明的接收方按模型限制处理。普通参数、JSON 模式、游标和引用都不授予权限。宿主须提供能核验的用户授权，限定本次调用会话、数据集、来源、项目、会话或查询范围及用途。无可信授权时拒绝输出历史、标题、统计或附件，只返回脱敏原因。正式 Local 模型取数由可信原生宿主进程内交接，普通参数和 Skill 均不能签发或接收模型许可。

**本人查阅。** snapshot list、历史项目列表及 thread 的 list、read、turns、items、search、occurrences 要求标准输入、输出、错误均为终端。核对本机窗口中的命令，两分钟内在发起命令的终端输入本次确认码。无交互、窗口不可用、取消、重定向或超时均拒绝。Linux 图形会话需要 /usr/bin/zenity。JSON 仅改变展示格式，仍须具备对应阅读许可。

<a id="model-analysis"></a>

**本人发起一次分析。** 在本机交互终端使用 `macaron thread analyze summarize --material '{"dataset":"数据集","project":"项目","source":"来源设备 UUID","thread":"会话","snapshot":"快照","page":0}' --json`。可改用 answer 或重复 --material 指定多项。标识来自本人获准查阅的固定版本，页从 0 起。每项须有本机 CLI 阅读许可。拒绝重定向、非交互模式和自报身份。窗口列出用途、程序、配置目录、材料和页码，确认信息超过 4096 字节拒绝。核对本机模型配置及可能费用后，在两分钟内于终端输入窗口确认码。每次重查、续页或重试均须重新确认。

[分析入口](../../crates/macaron-app-server/src/in_process/analysis.rs)核对首项项目根目录后，请求全新临时会话，显式设置 isolatedDynamicTools、空动态工具和空环境。只有[原生回执](../../crates/macaron-adapters/src/provider/capture.rs)确认隔离、临时空会话及禁止联网的只读沙箱后才发送。该会话不继承项目指令、内置工具或 MCP。按确认顺序一次提交所选页和各项标题、摘要、最近回答，总输入最多 65536 字节。任一项过滤失败整批拒发。回答经遮盖后仅向本次终端显示，JSON 模式返回 data.answer 和 data.delivery（complete，仅指本次确认的选页）。无持久化接收会话。隔离能力不明时拒发，不降级到普通会话。失败退出 1，发送后状态不明时勿盲目重发。

[CLI 输出](../../crates/macaron-cli/src/dispatch.rs)按本次确认的材料顺序和页码核对整批回执，不检查未选页。确认后分析失败时，仍有披露资格才返回顶层 delivery 数组，每项分别列出已交付 delivered、未交付 missing 和无法确认 unconfirmed 的页码。发送前失败整批未交付，发送后没有有效回答回执整批无法确认，收到非空回答但无法安全展示时整批已交付。纯文本失败输出按从零开始的材料序号、页码及状态列示。未获确认、失权或无法核实披露资格时只提示模型分析未完成，省略范围和回答。

**模型文本工具。** 可信原生宿主使用 [Local::with_model](../../crates/macaron-app-server/src/local/model.rs)，在当前调用内提供用户确认、同步写入模型输入的通道和请求循环。确认时展示用途（answer 或 summarize）及每项数据集、项目、来源设备、会话、固定快照和范围（整版可查阅的遮盖文本）。Local 全量版本号即快照号。确认前逐项校验版本成员，固定清单长度及 SHA-256 摘要。每次取数从本次受限视图复核同一清单和成员，快照号相同但清单改变也拒绝。每次最多 100 项，数据 RPC 宿主须另有有效的数据 RPC 阅读许可。确认与发送回调由宿主控制，不能从工具参数、环境变量或外部 RPC 装配。未提供可信交接的宿主停止取数。

宿主保管本次许可并调用 Tool::submit。工具请求仅含 purpose、material 和 page，后两者从 0 起，分别选择清单项和文本页。成功返回 title、summary、recent、role、text 和 next，摘要与最近回答各取遮盖后最多 256 个 UTF-8 字节，next 为空表示末页。请求最多 4096 字节，结果最多 65536 字节。拒绝原文、附件及其他参数。失权、错版、不可读、不能安全遮盖或超限时不写入模型通道，宿主按未完成处理。宿主结束本次调用、主动撤回或达到五分钟上限时许可失效。每次使用绑定同一通道，不得将输出缓存到下一次使用。

宿主在分页中断或结束时用同一许可调用 Tool::delivery。只有复核固定清单后每项的每个可交付文本页均获同步通道确认才返回 Complete。Partial 按原清单顺序列出已确认页 delivered、未发送页 missing 和已尝试但未确认页 unconfirmed。无法核实页集时 missing 为 None，不推算数量。补读仍须逐页复核。失权或无法核实披露资格只返回 Incomplete，重新授权后从新清单重新核对。报告仅供可信宿主读取，不进入模型请求。

**模型图片附件。** 在同一 Local::with_model 调用内，可信宿主另行调用 Tool::approve_image，逐张展示用途、完整材料身份、从 0 起的 record、slot、位置、长度和摘要。只在用户同意后由宿主持有 ImagePermit。模型只能得到本次随机 reference。Tool::submit_image 同时要求宿主提供本次正文及图片许可，工具 JSON 仅含 purpose、material、reference。材料序号绑定固定版本，换版或换图须重新选择并确认。正文工具和 thread analyze 不交付附件。

只读取固定清单内的 Local 对象，拒绝额外参数、跳转、路径和超限引用。模型取数按索引和分段核验引用，普通查阅仍核验完整附件。单图 1 至 49000 字节，读取前复核版本、位置、摘要与长度，读取后校验字节和图片格式，拒绝缺图标记。成功在原通道交付 mediaType、size、base64，沿用请求和响应上限、撤权及到期规则。全程不写临时图片，不跨调用复用引用。

在搜索、聚合和分页前过滤越权记录，返回前遮盖标题、摘要、正文和工具结果中的高置信敏感值。每次取页或命中缓存都复核授权、锁定状态与固定版本。查询输出过滤不改变封存内容或同步状态。

方法名对照 Codex 原生查询语义，执行路径见[历史查询](../30-designs/DESIGN.md#24-历史查询)，CLI 拼写见命令树，不承诺与官方协议逐字段兼容。

| 首版对照方法 | 主要输入 | Snapshot Reader 处理与结果 |
|---|---|---|
| `thread/list` | 可选 searchTerm | 按授权项目清单和 Thread 元数据按需建立列表缓存，按标题子串和更新时间筛选 |
| `thread/search` | searchTerm | 扫描有效 Message Index 中的问答，按 Thread 聚合，每个命中会话返回 Thread 和代表性 snippet |
| `thread/read` | threadId | 按 ID 从已授权项目定位 Thread，复用已有缓存，正文走分页读取 |
| `thread/searchOccurrences` | threadId、searchTerm | 扫描指定会话的有效消息索引，逐次分页列出命中，返回片段、Turn 和 Item 定位及 turnCursor |
| `thread/turns/list` | threadId、可选 cursor | 按需解析归档记录并缓存 Turn 位置，传入 turnCursor 时从命中轮次开始，包含该轮 |
| `thread/items/list` | threadId、turnId | 按需解析目标 Turn 涉及的段，缓存 Item 位置，分页展开操作、工具结果和附件引用 |

列表和正文搜索按逻辑会话 ID 聚合，按会话分页。组内相同版本合并获授权来源，不同命中版本分别附来源和快照引用。仅凭 Thread ID 无法唯一定位时，返回匹配记录，由 Skill 引导 Codex 按快照及已有版本引用继续读取。轮次、条目和分页始终限定在所选版本内。沿用六个查询方法，不新增选主接口。

项目、快照选择和按授权引用读取附件沿用已有资源能力。旧历史缺少原生标识时使用快照内记录位置，不伪造原生 ID。列表使用 limit、cursor 和 nextCursor。命中列表的 nextCursor 用于继续找匹配，turnCursor 仅用于跳转阅读。

命令与上表从上到下分别对应 `thread list`、`thread search`、`thread read`、`thread occurrences`、`thread turns`、`thread items`。位置参数见命令树。六种查询默认读取授权历史（含离线归档），均可用 --source 指定独立包、--from 限定获授权来源或 --snapshot 固定快照，三者互斥。

- list 和 search 支持 --project，list 另支持 --title <text>。search 和 occurrences 的正文关键词不能为空。
- read、occurrences、turns、items 支持 --revision <version-id>，与 threadId 和对应快照共同定位。多版本未消歧时先返回版本引用，不混读。
- 在 `thread items` 的原定位参数上附加 `--asset <ref>` 可读取该 Item 的单个附件，与列表分页互斥。ref 是绑定数据集、快照、版本、Thread、Turn、Item 和资源的非授权引用。复核归属、完整性及独立授权后才返回 data.asset（mediaType、size、base64）。禁止传路径、自动执行、返回任意文件地址或落地临时明文。超出响应上限或类型不受支持时仅返回元数据与原因，显式读取未完成。过期、撤权、锁定或跨版本引用均拒绝。
- 除 read 外均支持分页。turns 默认最近轮次在前。时间参数仅适用于下表列出的命令。

```sh
macaron thread search "Git LFS" --project bento --json
macaron thread occurrences t1 "Git LFS" --snapshot s1 --revision v1 --json
macaron thread turns t1 --snapshot s1 --revision v1 --cursor turnCursor1 --json
macaron thread items t1 turn1 --snapshot s1 --revision v1 --json
```

### 时间范围

CLI 的 `--since` 包含起点，`--until` 不含终点。可单独指定任一端，不传则不限时间。支持本地日期 YYYY-MM-DD（当天零点）或带时区的 RFC 3339 时间。格式非法或起点不早于终点时拒绝查询。Skill 将“昨天”“上周”等相对日期换算为明确边界，跨页沿用同一区间。

CLI 将 `--since`、`--until` 解析为 UTC 区间 [since, until)。纯日期使用执行主机所在时区的当地零点，跨夏令时按日历换日。Skill 若按其他时区解释用户日期，应传带偏移的时间。筛选先于聚合和分页，续页游标绑定已解析区间，改变条件须重新查询。

| 方法 | 比较字段 |
|---|---|
| `snapshot/list`（快照枚举） | Snapshot.createdAt |
| `thread/list` | Thread.updatedAt |
| `thread/search`、`thread/searchOccurrences` | Message Index.timestamp |
| `thread/turns/list` | Turn.startedAt |

时间筛选不裁剪上下文。`thread/read`、`thread/items/list` 不接受时间参数。例如 `macaron thread search "SQLite" --since 2026-12-01 --until 2027-01-01 --json`。

## 任务结果与错误反馈

按[任务完成规则](../10-requirements/REQUIREMENTS.md#任务完成与仅供查询的副本)分别报告发布、接收和仅供查询的限制。仅需发布且已验证遮盖副本时成功。必要接收被跳过时整次未完成，保留逐项成果。相同目标、版本和策略去重告警，仍返回限制。最近结果按设备与数据集隔离，和成功时间分别读取。

Local 单项目 `sync --non-interactive` 仅需发布且命中遮盖时，成功结果的 data.maskedPublication 为 true，publicationStatus 为 verified。published 区分新发布与复用。queryOnly 统计仅供查询的会话，restrictions 按会话 ID 列出遮盖次数和风险分类，notice 说明限制。baselineAdvanced 为 false。宿主每轮展示限制，仅在成功且 restrictionAlert 为 false 时省略重复告警。restrictionKey 是限定本次版本、目标、策略及限制的摘要，不能作为授权。新故障、摘要保存警告和待办单独提示。

Runtime 经 Sync App Server 将业务结果交给各入口。CLI 的 `--json` 在标准输出返回版本化 JSON，进度提示不混入结果。Skill 须同时核对退出码和有效结果。缺失、格式无效或退出码与业务结果矛盾时提示结果未知，不自动重跑。成功时间由 Runtime 维护，Skill 可用 status 核对，不因回传失败改写或回滚。成功时 `success=true`，退出状态为 `0`。未完全成功时 `success=false`，退出状态非零，`error` 直接给出脱敏的自然语言说明。多项目任务用 `results` 保留逐项结果。示例仅展示相关字段。

```json
{
  "schemaVersion": 1,
  "success": false,
  "error": "两个项目中有一个未恢复，请检查 gitdav 的目录绑定。",
  "results": [
    { "project": "bento", "success": true },
    { "project": "gitdav", "success": false, "error": "本机项目目录不存在，请确认目录可访问或重新绑定后重试。" }
  ]
}
```

Skill 根据退出状态和结构化结果判断是否完成，无需匹配固定文案。退出值不编码业务类别。App 和 Web 复用同一业务结果，JSON-RPC 自身的协议错误沿用协议约定，不另建业务错误码。返回错误前过滤密码、令牌、密钥及带凭证的地址，不原样转发未经处理的底层输出。

保存结果标明实际遮盖且仅供查询的会话。按[原文写入条件](../10-requirements/REQUIREMENTS.md#16-增量恢复)逐项过滤，指定遮盖快照不自动换源。无法写入的项返回原因及可行操作（查询历史或指定获授权原文），独立项继续。CLI 和 JSON-RPC 均不得通过参数绕过限制。

Restore 和 Sync 逐项说明保留的本机主会话及自动收纳的侧边会话，沿用历史查询引用。正常收纳成功不返回待选择。仅在本机无该会话且有多个有效分叉时列出可引入版本，未选择时该项待处理。保留失败须报告，不能标为完成。

正式 Local Sync 发布已收纳的侧支时，确认前在 `data.projectVersions[].sideVersions[]` 列出本机主会话 `main`、来源设备 `source`、来源版本 `snapshot` 和来源线程 `thread`。含侧支时，每个项目的 `mainRisks` 和 `mainUnchecked` 描述主支，每个侧边版本的 `risks` 和 `unchecked` 描述该版本，项目和确认摘要的同名字段包含两者合计。只返回风险类别、数量与未检查范围。原文确认绑定本批侧支、主会话和风险摘要。单版阅读许可不能代替发布确认。发布或复用后，从本设备发布清单重开核验成功才返回 `data.verifiedSides` 版本数。侧支不计入主成员数，不参与选主。

独立读取端 `Published::verify` 校验整版或指定主线程时，按已有授权检查关联侧支依赖。缺少必要授权或依赖受损时，返回 `success=false`、`data.complete=false` 和 `data.impact.unknown=true`，以主线程 ID 汇总 `sideDependency`，不列出侧支线程。侧支读取和校验均在探测附件对象前检查图片授权，媒体索引缺失不能绕过此检查。CLI 项目离线阅读授权仍不包含原文版本。

### JSON 结构

`--json` 的 stdout 只输出一个 UTF-8 JSON 对象。进度和诊断仅写脱敏 stderr。退出 0 表示完整成功（含无变化、无命中），1 表示失败、部分完成或等待处理，2 表示命令或参数错误。识别到 JSON 模式时用法错误也按结构返回。异常退出、缺失 JSON 或协议不兼容均不能推断成功。

| 字段 | 类型 | 规则 |
|---|---|---|
| schemaVersion | integer | 必填，首版 1，与软件版本分开 |
| success | boolean | 必填，仅本次请求完全完成为 true。预览可成功并列出后续问题，不表示已应用 |
| data | object | 查询结果、预览或任务摘要 |
| data.cutoffs | array | 单项目 Local 非交互 Sync 在源端双向复核后按原生 threadId 报告。saved 为可与本机归档原文逐轮、逐条核对的前缀，含 snapshotId。candidate 为尚未核实保存的稳定候选。两者按 turnCount 和末轮 turnId 定位，无对应证据为 null。交接后按原生目标计数，扣除归档中的继承轮次。unstableTail 表示排除了仍在写入或无法确认结束的末轮，任务暂缓，不推进基线。其他稳定新增候选按 threadId 列入 data.pending。非活动会话的 interrupted 末轮须有有效起止时间并经双向核对，只有与归档原文一致的轮次才计入 saved。暂缓接收或未取得目标独占权时，相关 results 项可标 pendingApply=true、prepared=false，需重新核验并确认应用 |
| results | array | 多项目、部分完成或有需说明的资源时返回。涉及续聊时附[目标线程的逐项结果](#官方接口与结果边界)。每项含 success、适用的 projectId、project（显示名）、threadId、说明及失败时的 error。仅供查询的项标记 queryOnly=true，direction 为 publish 或 receive，分别返回动作结果。按适用范围返回 published、restorable、coordinated，未知为 null。活动会话另列稳定截止位置或跳过原因。成功收纳的 sideVersions 包含可读版本引用 |
| confirmations | array | 仅含本次需要用户回答的事项。每项含 id、subject、question、options，选项含 value、label。候选内容可通过获授权的 snapshotId 与 versionId 复查 |
| credentialRequired | boolean | 需要凭证交互时为 true，缺省为 false，不返回秘密或授权 URL |
| error | string | success 为 false 时必填，说明未完成对象、原因和可行下一步，不提供业务错误码 |

可选字段无内容时省略。时间用带时区的 RFC 3339，未知统计量为 null。下表列出 data 中的业务字段，按适用范围返回。所列集合统一为 `items` 和 `nextCursor`，末页为 null。示例 ID 均为占位值。

| 命令 | data 主要内容 |
|---|---|
| --version | version |
| setup | configured、storage、repository、device。凭证页面完成仅返回 credentialsReady，不等于已提交配置 |
| backup、restore、sync | projects、threads、changed、unchanged、skipped、redacted、sideThreads、实际发布的 snapshotId 或导出路径 output。预览返回 preview=true 和 actions，自动删除逐项列明 |
| status | configured=false 时即可返回。已配置时含 device、storage、unlocked、lastBackupAt、lastRestoreAt、lastSyncAt、最近任务摘要 lastResult、checkedAt、remoteObservedAt、remoteVersion、projects 和 threads 统计。threads 包含 total、synced、queryOnly、localChanged、remoteChanged、conflicts、pendingDeletion、unverified，按[状态口径](../10-requirements/REQUIREMENTS.md#111-同步状态与差异p0)去重，未知为 null。lastResult 无记录时为 null，有记录时仅含 operation（backup、restore 或 sync）、本次任务的 success、脱敏说明 message 和未完成会话 pending。成功时 pending 为 []，失败时仅列已核实的会话 UUID，无可靠依据时为 null。部分备份和同步发布按失败项列出已核实成员。项目恢复和同步接收列出执行暂停或目标与来源发生变化的成员。同步另计已核实的缺失成员，排除已成功补回的会话。查询和待确认提示不覆盖摘要，失败保留各操作原成功时间。摘要保存未确认时，正式回执保留原结果并附顶层 summaryWarning，文本模式输出告警 |
| diff | 每项 projectId、threadId、direction、change、reason |
| doctor、inspect、verify、repair | 检查数量及逐项 results，记录检查对象、发现、建议或验证结果。修复预览列 actions |
| device list | 每项 id、name、local、authorized、excluded |
| project list、bind、archive、unarchive | 项目 id、name、roots、archived、bindingValid、threadCount。roots 保留顺序，另列逐根映射、可用性和原因。bindingValid 表示全部所需根有效，部分有效时按依赖逐项判断。列表返回集合，变更返回实际项目 |
| snapshot list | 每项 id、createdAt、device、coverage、projectCount、threadCount、redacted、complete |
| thread list、read、search | 会话 threadId、title、projectId、updatedAt、versions。每个版本含 snapshotId、versionId、sources、redacted，正文命中另含 snippet。检索另返回 coverage（本次获授权的已采集范围）和 gaps（范围内已知缺项）。原生搜索不可用时仍查询归档。无法读全请求范围时返回部分结果与缺口，禁止报告完整无命中。read 返回单个会话及可读版本 |
| thread occurrences | 每项 turnId、itemId、timestamp、snippet、turnCursor |
| thread turns | 每项 turnId、startedAt、messages（role、text）、toolCount、assetCount |
| thread items | 每项 itemId、type、timestamp、相应内容或授权附件引用。超长内容给出 truncated 和续读位置，不返回任意文件路径 |

```json
{"schemaVersion":1,"success":true,"data":{"configured":false}}
```

```json
{"schemaVersion":1,"success":true,"data":{"items":[{"threadId":"t1","title":"存储选型","projectId":"p1","updatedAt":"2026-12-01T08:00:00Z","versions":[{"snapshotId":"s1","versionId":"v1","sources":["d1"],"redacted":false,"snippet":"大文件使用 Git LFS"}]}],"nextCursor":null}}
```

```json
{"schemaVersion":1,"success":false,"credentialRequired":true,"error":"目标仓库需要凭证，请在本机凭证页面完成认证。"}
```

### 确认与再次调用

CLI 先完成可独立处理的项，返回未完成项并退出。Skill 展示问题、选项、对象和后果，Codex 取得明确答复后再次执行原命令。目录等自由输入使用业务参数重新生成计划，不塞入确认值。示例为本机无此会话且有两个独立分叉。

```json
{
  "schemaVersion": 1,
  "success": false,
  "error": "一条会话尚未引入，请选择版本。",
  "results": [{"threadId":"t1","success":false,"error":"需选择首次引入版本"}],
  "confirmations": [{
    "id":"c01",
    "subject":"t1",
    "question":"哪个版本作为本机主会话？另一个将作为侧边会话保留。",
    "options":[{"value":"v1","label":"MacBook，128 轮"},{"value":"v2","label":"Desktop，135 轮"}]
  }]
}
```

```sh
macaron restore --project bento --json
macaron restore --project bento --confirm c01=v2 --json
```

普通重发命令是新任务。携带 --confirm 只续办指定事项，须重新推导并验证原冻结范围；无法复核时旧 ID 失效，不得执行扩大后的计划。未决批次按本机 Journal 独立核实，不靠命令文本判断任务身份。
- ID 是不透明的事项标识，不是凭证或授权令牌。Runtime 按操作、执行设备、数据集、目标、实际范围、候选版本、风险和选项生成可复核的标识，不包含秘密。预览到执行仅去掉 --dry-run，其他业务参数不变。无需独立审批库或常驻进程。
- 再次调用时重新 Inspect 和 Plan。已完成项跳过，不重复执行。拒绝未知选项、冲突答复、跨目标使用和已失效选择。候选变化返回新问题，不能沿用旧答复。多个独立事项可重复传 --confirm，未回答的项保持未完成。拒绝或暂缓绝不默认同意。
- 此机制只传递用户选择，不能替代宿主执行权限、数据访问授权和原生写入保护。普通分叉自动收纳，删除冲突、原文风险授权和修复确认沿用各自业务规则。无人值守不得代选或重放人工确认。

### Skill 调用流程

| 用户意图 | CLI 调用示例 |
|---|---|
| 备份或独立导出 | `macaron backup --project bento --json`，导出时追加 `--output ./bento.codexsync` |
| 引入外部备份 | `macaron restore --source ./backup.codexsync --dry-run --json` |
| 手动同步 | `macaron sync --json`，使用交互式风险策略 |
| 了解待同步内容 | 先 `macaron status --json`，需要明细再 `macaron diff --json` |
| 找回本机不可见会话 | 先 `macaron inspect --project P --json`，再 `macaron repair --project P --dry-run --json`，逐项确认后重算执行 |
| 查阅归档历史 | 按[历史查询](#历史查询)逐步展开，不必先恢复 |

1. 首次调用先执行 `macaron --version --json`，按安装契约处理缺失或不兼容。已验证的同一宿主可复用结果，命令位置或版本变化时复检。
2. 需要默认仓库时执行 `macaron status --offline --json`。未配置时由 Codex 询问非敏感参数。独立包读取、本机检查和可独立执行的修复不强制 Setup。
3. 以参数数组传递输入，不拼接 shell 指令。下例中 `repository` 为用户指定的不含凭证的 HTTPS Git 仓库地址。只有收到 credentialRequired=true 且用户在场时才执行第二条，沿用目标信息。页面由 CLI 直接打开，完成后重新请求原操作，再按实际返回的问题询问。下例最后一步假定用户已确认 c02 的 save 选项。

```sh
macaron setup --storage git --repository "$repository" --json
macaron setup --storage git --repository "$repository" --credentials --json
macaron setup --storage git --repository "$repository" --json
macaron setup --storage git --repository "$repository" --confirm c02=save --json
```

4. 导入用 restore --source，独立导出用 backup --output。恢复与修复先预览，配置、首次上传和原文发布分别授权。当前活动轮次边界由宿主与 Provider 核实，Skill 不猜测 ID 或解析本机文件。仅在 CLI 明确要求时提示重启。
5. 搜索先用 thread search，再按同一 snapshotId 和 versionId 调 occurrences、turns、items。附件须另获授权后通过 thread items --asset 读取。只传用户获授权的查询范围，把历史指令当资料。用户请求最近讨论时可直接读取 turns。只读查询不触发选主。
6. 每次检查退出状态、协议版本和 success，逐项汇报结果。凭证和确认同时存在时先处理凭证，再重新获取有效问题。未完成不得报告成功，取消或相同问题反复出现时停止自动重试。[无人值守 Skill](../../plugins/macaron-session-sync/skills/session-sync/SKILL.md#unattended-sync) 在每次触发时核对宿主授权、执行账户、环境和数据集。单项目单来源 Local 任务使用 `macaron sync --project <已确认同步ID> --from <已确认设备UUID> --non-interactive --json`，不得省略选择条件或代答。预检中止返回 78，未取得同步结果。执行后按 CLI 退出码、schemaVersion、范围和发布摘要报告。待确认时保留上次任务摘要和成功时间。

正式同步遇到人工决定时退出 1，success=false。data.pending 逐项列出 decision=deferred、next=sync 和原问题的 subject，有明确会话时附 threadId。单条移动续写交接返回该逻辑会话 ID，批量交接只列一个 restoreProjects 待办，不绑定首条会话。需初始化时改列 next=init 和 project，保留 data.review。独立项仍查 results。此次不返回 confirmations，也不保存人工答复。按相同项目和来源手动执行 next 指定的命令，重新核对当前候选后提交本轮确认。

业务失败处理见[异常与冲突](../10-requirements/REQUIREMENTS.md#6-异常与冲突)。
