# Macaron Session Sync 当前状态

**[目标架构](../00-governance/ARCHITECTURE.md#工程布局)部分实现。** [Rust 工作区](../00-governance/ARCHITECTURE.md#rust-模块布局)已拆为七个 crate。唯一产品入口 macaron 装配 Codex 客户端与系统凭证库。CLI 通过 [Sync App Server 进程内接口](../../crates/macaron-app-server/src/in_process/mod.rs) 调用 Runtime。[Adapters](../../crates/macaron-adapters/src/lib.rs) 已接管 Local、Git、S3、文件锁、目录扫描、日志落盘和图片编解码。Runtime 仍直接读写部分配置、恢复记录和查询状态，尚未验证所有用例可脱离文件系统运行。见[工程复核](evidence/ENGINEERING-VERIFICATION.md#module-split)。HTTP 和临时凭证页面已迁至 [Web Server](../../crates/macaron-web-server/src/lib.rs)。桌面包已更名为 `packages/macaron-desktop/`。`packages/macaron-web/` 保留原名，桌面与浏览器页面及通信代码的分离待完成。下表引用实际实现路径。

**存储保密。** 仓库和独立包使用明文存储，用户负责保密。应用层加密已移除，历史加密样本不计入当前验收。存储服务认证、敏感信息遮盖、授权及完整性校验仍须独立验证。

第一阶段按[平台范围与验收](../00-governance/VERIFICATION-RULES.md#平台范围与验收)及[存储范围](../10-requirements/REQUIREMENTS.md#存储支持范围)核对 macOS 和 Linux 上的 Local。当前双版本主路径按 Local 四个方向逐格取证，缺口不得由旧矩阵总数推算。原三平台数据保留当时的版本与范围。M2、M5 仍待验收，须逐项核对当前候选的双向迁移、同平台恢复及各自业务缺口。Windows 首跑异常和 [S3 跨端失败](evidence/CROSS-PLATFORM-VERIFICATION.md#历史跨端验证)保留待查。

当前处于开发阶段，产品未发布。[单项目 Local](../30-designs/DESIGN.md#开发版-local-路径) 已有[正式配置发布证据](evidence/BKP-01-VERIFICATION.md#la08-双平台复验-2026-12-25)。macOS 和 Linux 正式配置支持[独立数据会话](../20-interfaces/INTERFACE.md#local-数据会话-v1)及 CLI 断源查阅，须另获阅读许可。[独立纯文本包续聊](evidence/QRY-01-VERIFICATION.md#第八批独立包续聊复验-2026-12-26)通过三端九组实测。未重建旧回合，[正式 Local M1 多归属与重启读回](evidence/RST-04-VERIFICATION.md#m1-多归属与重启读回-2026-12-27)在本地候选通过三端 CI 及 6/6 组，待主线冻结核验。[主线整合后的 Mac 专项](evidence/RST-04-VERIFICATION.md#主线整合专项复验-2026-12-27)仅补证共用入口。[Local 文本续聊](evidence/RST-04-VERIFICATION.md#local-双向迁移与真实模型续聊-2026-12-28)在 macOS、Linux 两端经 App Server 重启后完成双向迁移、三身份连续发布和返原机，六次首轮准确复述。同步与最终四组验收尚未完成。

[本机采集范围](evidence/INDEX.md#本机采集范围核对)限执行宿主受信连接下获准的本机项目。正式 Local CLI 已验证动态全部、固定多选和 Default，见[macOS 项目批次](evidence/PRJ-02-VERIFICATION.md#macos-项目批次-2026-12-27)。Desktop SSH 挂载与直接跨主机采集暂不支持，附属持久线程另列遗留。CLI 在候选列表和备份前说明范围。归属冲突、漏项不作删除，单侧移动保留旧归属。图形入口待接通。独立调研不计验收，四项需求仍受阻。

## 兼容性与发布范围

[Linux ARM64 开发复验](evidence/QRY-01-VERIFICATION.md#linux-arm64-2026-12-26)限本机 Local 初始化、绑定及断源读回。[四向合成样本](evidence/CROSS-PLATFORM-VERIFICATION.md#逐格核对)和[文本双向续聊](evidence/RST-04-VERIFICATION.md#local-双向迁移与真实模型续聊-2026-12-28)保留各自范围。下表仅判定发布候选。

| Local 恢复来源 | 目标 macOS | 目标 Linux |
| --- | --- | --- |
| macOS | 缺发布候选证据 | 缺发布候选证据 |
| Linux | 缺发布候选证据 | 缺发布候选证据 |

以上四组分别记录真实恢复和续聊。另按 [TEST-16](READINESS-SYNC.md#test-16) 与 [TEST-34](READINESS-RELIABILITY.md#test-34) 验证两台 PC 共享挂载上的同步往返与故障恢复。

| 入口 | Local | Git | S3 API | 必看证据 |
|---|---|---|---|---|
| CLI | 未执行 | 暂缓 | 暂缓 | 实际安装包、JSON 与退出状态 |
| App | 未执行 | 暂缓 | 暂缓 | 可视操作、确认及最后窗口关闭 |
| 本机 Web | 未执行 | 暂缓 | 暂缓 | 浏览器操作、访问授权与环回限制 |
| Plugin | 未执行 | 暂缓 | 暂缓 | 按 TEST-01 验证宿主复用 CLI、npm 安装、无 npm 时的原生安装及脱敏反馈 |

**版本与方向均待发布验收。** 下限 codex-cli 0.179.0 与低于下限的版本单独对照。同系统同版本分新环境与已有索引，核对列表、零轮目标、首次手动续聊与增量。跨系统交换源和目标核对路径、权限和工具工作区。跨版本双向分别核对媒体、投影、组织字段及不支持项。原机升级与重装另验身份。各入口单列协议兼容性，优先 CLI、Plugin。Windows 延期。

## 第一阶段测试入口核验

[本地与 CI 测试分层](../00-governance/VERIFICATION-RULES.md#本地与-ci-测试分层)在 macOS arm64、基线 `1f4c85f` 加本轮测试调整的工作区核验。隔离 CODEX_HOME、RUST_TEST_THREADS=2 下 `pnpm run ci` 通过。Rust 默认 274 通过、121 忽略、6 个目标零测试，含 QRY-02 小样本与 MNT-01-01 进程回收。默认忽略的 101 会话边界用例由提交前入口自动补跑通过，单独指定全名执行 Release 专项也通过。TypeScript 31 通过、1 跳过。未执行 Linux CI 和其余扩展专项，产品验收结论不变。

Core 测试目录重组后，macOS arm64 隔离 CODEX_HOME 下连续 3 轮默认回归逐项核对 175 个用例，均为 166 通过、9 忽略，另有文档测试 0 项。测试程序从 23 个合并为 4 个。目录锁立即重获断言曾在并发运行时失败，隔离子进程创建后，integration 目标连续 10 轮每轮 31 项通过。pnpm run ci 通过，含 101 条会话的提交前专项。未复验 Linux 和 Windows。

2026-12-28，macOS arm64，基线 `fe43f341`。在 `f4b225a` 对应的工作区执行 `pnpm check:repo`、Rust 与 TypeScript 的 check、build、test 均通过。Rust 258 通过、81 忽略，两个单元测试目标与三个文档测试目标为零测试。TypeScript 31 通过、1 跳过。

补齐 Git 和 S3 驱动关联后，`scripts/tests/extended.mjs` 的 Git 对象为 `be19c9f5cc4740ba79b68e77b1994692f0c3c9e1`。运行 `pnpm test:extended --list` 默认列出 61 项（含 1 项 Linux 专用），追加 `--backend git`、`--backend s3`、`--backend all` 分别列出 14、9、82 项，共用驱动按名称去重。定向枚举 `offline::restore::s3::proofs::s3_remote_proofs` 同时列出 S3 驱动与物理读取子进程。枚举仅核验选项与用例关联，未证明专项业务或 M2、M5 通过。

## 开发状态、验收状态与下一步

**开发状态看交付物是否具备，验收状态看指定范围是否已经有足够证据。** 两列均以本行必测范围为单位。一个接口写完、默认方案写进文档，或某个场景在另一套环境通过，都只更新它实际覆盖的范围。

| 开发状态 | 判定依据 | 更新时记录 |
| --- | --- | --- |
| 待实现 | 本行所需的业务实现或部署交付物尚未落地。 | 缺少的组件、调用路径或部署配置。 |
| 部分实现 | 已有可运行的子路径，但正常入口、异常分支或部署交付物仍有缺项。 | 已工作的路径及其版本、缺项和对应场景。 |
| 已实现 | 本行所需的代码和部署交付物均已落地，从正常入口可走完整路径，关键断言有可复现的验证。 | 关联实现提交、正常入口和配置引用，附可复现的 测试用例 或验证记录，写明执行方式、输入条件与结果。 |

| 验收状态 | 触发条件 | 下一步 |
| --- | --- | --- |
| 受阻 | 当前范围缺实现、核准配置、依赖用例证据或能安全取证的环境。 | 记录阻塞项、解除条件和受影响的用例。 |
| 待验证 | 前置条件齐全，执行方可以开展验证，现场证据尚不完整。 | 执行尚缺的断言，保留已有子项证据。 |
| 执行受限 | 验证条件具备，但执行方受自身权限或安全策略限制，无法执行。 | 注明执行方、限制原因、未执行的断言和补证条件。取得可核验的实测记录后更新结论。 |
| 失败 | 在声明的环境下已执行，至少一条必测断言未通过。 | 保留失败现场与判定，修复后按影响范围复验。修复提交落地可将新版本置为待验证，原失败记录保留。 |
| 通过 | 目标环境和指定版本下，全部适用断言达到标准且实测证据可追溯。 | 关联目标环境证据，记录适用范围，按清单放行依赖项。 |
| 不适用 | 经评审确认该断言不适用于声明的部署。 | 写明原因、批准依据及相同用户承诺由哪项证据覆盖。 |

具体断言受限时，在待验缺口中标注执行方，例如「执行受限（Codex）」。受限的必测断言仍须补证，不计为通过或失败。若仅因执行方限制而无法完成必测断言，且其余审批事项不影响执行，整行记为「执行受限」，并单列审批缺口。若缺少开展验证所需的核准或其他前置条件，整行记为「受阻」。

验收结论限定到本行场景、构建、平台、宿主、存储后端和输入条件。按[验证记录](../00-governance/VERIFICATION-RULES.md#验证记录)保留日期、配置和证据。父项仅在所有适用必测子项通过后计为通过。已有部分断言通过时保留分项结果，按剩余缺口判定整行。

## 当前能力

| 范围 | 开发状态 | 验收状态 | 依据及限制 |
|---|---|---|---|
| Rust Workspace 与 CLI 基础命令 | 已实现 | 通过 | [CLI 命令解析](evidence/ENT-02-VERIFICATION.md#f06-集成复验-2026-12-24)（`e255004`）覆盖分层帮助、版本、JSON 探测和未知命令 |
| CLI 业务命令及 JSON | 部分实现 | 受阻 | [CLI 命令解析](evidence/ENT-02-VERIFICATION.md#f06-集成复验-2026-12-24)覆盖 23 个叶命令的解析、互斥、分派与机器错误。[帮助和未发布结果](evidence/ENT-02-VERIFICATION.md#cli-能力与未发布结果-2026-12-24)区分仅解析、限定可用和全跳过。[doctor](evidence/MNT-01-VERIFICATION.md#mnt-rpc-20261230) 可显式核对受信程序握手及列表方法，默认在未配置时静态检查宿主、当前目录和执行位，输出 16 项人读或 JSON 结果，含未知或失败时退出 1。[B16](evidence/ENT-01-VERIFICATION.md#b16-本地命令与退出状态-2026-12-24) 已接通 Unix 预置单项目 Local 的 `backup --project` 与 `thread read --snapshot`，[LA10](evidence/QRY-01-VERIFICATION.md#la10-终端状态与年份边界-2026-12-25) 接通 `snapshot list` 和 `thread list --snapshot`，[LA11](evidence/QRY-03-VERIFICATION.md#la11-引号转义复验-2026-12-25) 接通 thread turns 和 thread items，macOS 已接通首次 Local 明文初始化及单根绑定，另支持 [Local 来源管理与同步预演](evidence/SEL-03-VERIFICATION.md#采集来源不符与引用损坏-2026-12-28)。[正式 Local 同步](READINESS-SYNC.md#syn-01)已覆盖首次汇合，单方续写、标题与归档见 [SYN-02](READINESS-SYNC.md#syn-02)。[空白目标选主](READINESS-SYNC.md#syn-03-02)支持 Local 同项目逐会话决定，侧支发布和逻辑删除尚未接通 |
| Core、Runtime、Codex Provider、Snapshot 与三种存储 | 部分实现 | 受阻 | [Core](../../crates/macaron-core/src/lib.rs) 定义契约，Adapters 实现 Provider，现有[按授权项目只读采集](../../crates/macaron-adapters/src/provider/capture.rs)、[授权历史和文本依赖风险扫描](../../crates/macaron-core/src/protection/risk.rs)、[合成历史图片与工具附件采集](../../crates/macaron-runtime/src/media/assets.rs)、[有效轮次图片恢复及暂存读回](../../crates/macaron-runtime/src/media/restore.rs)、内存及本地条件发布与[合成全量快照引用校验](../../crates/macaron-core/src/snapshot/objects.rs)。[本机项目设置](../../crates/macaron-runtime/src/project/binding.rs)保存确认映射和项目偏好，[组织开关](../../crates/macaron-core/src/sync/preferences.rs)已接入本机设置和 [Local 同步](evidence/PRJ-04-VERIFICATION.md#evidence-prj-04-01)。[发布日志](../../crates/macaron-runtime/src/journal/mod.rs)可持久化意图和回执，重开后核对原批次，未知或身份不符时暂停。格式 1 保留紧凑 JSON，[格式 2](../../crates/macaron-core/src/snapshot/segments.rs) 可编解码全量 JSONL 和逐段问答索引，[离线读取](../../crates/macaron-runtime/src/query/reader.rs)按授权版本返回记录、工具配对、附件引用与已知缺口，[默认遮盖](../../crates/macaron-runtime/src/protection/redaction.rs)支持无附件历史和[已核验的图片](../../crates/macaron-runtime/src/media/mod.rs)，含遮盖的副本重开后仅供查询，未做图片 OCR，[版本判定](../../crates/macaron-core/src/snapshot/versions.rs) 区分只读、拒绝和候选。[设备身份](../../crates/macaron-runtime/src/config/identity.rs)可持久化、改名并按设备和数据集隔离引用。[历史判定](../../crates/macaron-core/src/sync/lineage.rs)可从可信基版识别严格续写与分叉，证据不足时暂停。[保存前复核](../../crates/macaron-runtime/src/protection/review.rs)已用于[单项目本地快照](../../crates/macaron-runtime/src/backup/mod.rs)。按可信绑定、授权线程和图片许可在内存暂存，复核后封存设备来源、项目、版本与遮盖回执，以设备引用条件发布。[实际宿主采集](READINESS-BACKUP.md#bkp-02)与[继承续聊](READINESS-RESTORE.md#rst-04)已有局部实测，缺完整覆盖证明、侧支发布与双机同步验收 |
| 本地存储 | 部分实现 | 受阻 | [本地对象和引用](evidence/BKP-01-VERIFICATION.md#b02-目录链接复验-2026-12-24)已在 macOS 验证目录链接别名拒绝、不可变写入、跨进程条件发布和副本独立读回。[B08 Linux 复验](evidence/BKP-01-VERIFICATION.md#b08-元数据遮盖复验-2026-12-24)覆盖线程局部校验失败时独立保存、根路径单独变化时复用原版、空轮次、状态与时间变更、转义元数据按 JSON 字节数遮盖、同机副本读回与首发重试，[B16](evidence/BKP-01-VERIFICATION.md#b16-本地命令与退出状态-2026-12-24) 已接通原生 CLI 与合成来源，[独立导出](evidence/SEL-02-VERIFICATION.md#逐项实测)已用合成会话核对依赖与断源读回，跨平台验收待补 |
| Sync App Server | 部分实现 | 受阻 | [服务模块](../../crates/macaron-app-server/src/lib.rs) 已接入共享版本和本机会话权限检查，提供[宿主退出收尾接口](../../crates/macaron-app-server/src/parent.rs)。[进程内查询](../../crates/macaron-app-server/src/in_process/archive.rs)通过回调保持授权至交付结束，见[锁回归用例](../../crates/macaron/tests/archive/listing.rs)。[业务契约](../20-interfaces/INTERFACE.md#sync-app-server-业务契约)已定义，单项目数据会话 v1 已由 macOS 和 Linux ARM64 独立客户端验证，其余协议待定。[本机配置和绑定](../20-interfaces/INTERFACE.md#本机配置与绑定开发子集)已有局部验证。业务 RPC 范围及验收逐项见[分册](INDEX.md) |
| Web Server | 部分实现 | 待验证 | [HTTP 入口](../../crates/macaron-web-server/src/web.rs)复用会话授权和实例收尾。[原有样本](evidence/ENT-01-VERIFICATION.md#k13-本机服务-2026-12-24)覆盖受限静态资源和操作探测。[临时凭证页](../../crates/macaron-web-server/src/credential.rs)已接入 CLI，保留[合成凭证交付证据](evidence/CFG-02-VERIFICATION.md#k06-主线复验-2026-12-24)。独立前台命令、正式页面和完整 Web API 待实现 |
| npm 启动器与原生交付 | 部分实现 | 受阻 | [K11 实包复验](evidence/ENT-01-VERIFICATION.md#k11-主线复验-2026-12-24)覆盖本机同版程序、参数透传、模拟授权安装和复检，缺真实分发及非 Unix 自启 |
| Desktop 与 Web | 部分实现 | 受阻 | 已有 [pnpm 工作区](../../pnpm-workspace.yaml)、三包测试发现。Web 包含路由和 RPC 客户端，Desktop 独立维护页面与本机服务。[Desktop 生命周期](../../packages/macaron-desktop/src/lifecycle.ts)支持末窗停接、写入等待和自有服务回收，缺真实窗口与服务联调。[部署面板](../../packages/macaron-web/src/deploy_panel.ts)可挂载，支持预览、复制和确认后三种导航，缺正式 Web 页面。Electron 端的部署交互尚未实现 |
| Plugin | 部分实现 | 受阻 | [打包清单](../../deploy/plugin/bundle.json)与 [Skill](../../plugins/macaron-session-sync/skills/session-sync/SKILL.md) 已接通已装程序与[授权补装](evidence/ENT-01-VERIFICATION.md#entry-install)，待真实发布和市场分发验收 |

交付清单为内部配置草案，尚无自动打包或发布流程。

## 判定口径

[需求总纲](../10-requirements/REQUIREMENTS.md)按 52 个父项、268 个三级需求判定。MVP 核对 138 项正常结果及 71 项安全底线，共 209 项，并单独走通两条用户路径。完整产品再核对其余 59 项异常。平台组合、重复执行、样本和流程不另计需求。未完成全部适用验证前不能宣称通过。

每个三级需求在对应分册独占一行。实现路径列定位主要代码或缺失能力的接入点，链接本身不证明业务可用。仅定位到实现、尚未核清完整调用和断言的项目仍标待核实。按本行的现行断言分别维护开发状态、验证状态和正式验收结论。不得复制父项状态，也不得把未合入分支、原型或其他场景的结果计作本项交付。

- **开发状态**按上表判定。尚未核实交付物完整性且无已对齐实测时标「待核实」，已有运行记录但完整性尚未核清时标「已确认部分路径」。两者仅标识待核工作，不计入已实现。确认缺项后改为待实现或部分实现，明确缺口。已实现须能从证据追溯到正式入口、实现版本和关键断言。
- **验证状态**按本项证据更新。「待补证」表示没有对齐本项的记录，「已有实测」表示有对应场景的实测记录，结果与限制见证据列。这些标记均不表示整项通过。具备明确判定依据时使用上表的受阻、待验证、执行受限、失败、通过或不适用，已知失败不得以缺证或已有实测代替。
- **验收**保留正式候选在必测范围内的独立判定。横线表示尚未作出判定。开发验证通过不能替代正式验收。证据按实际断言归属，保留未解决的失败和限制。
- 实现、返修或验证改变结论时，同步更新对应行和证据链接，注明被测版本、平台、实际结果及缺口。改版后重新核对证据适用性，未复验的变更不沿用原通过结论。

**双机往返受阻。** 按 [TEST-15](READINESS-SYNC.md#test-15)、[TEST-16](READINESS-SYNC.md#test-16)、[TEST-17](READINESS-SYNC.md#test-17)、[TEST-25](READINESS-PROJECT.md#test-25)、[TEST-34](READINESS-RELIABILITY.md#test-34) 联验共享存储、独立授权、已有工作汇合、双向真实续聊、元数据及中断恢复。双向复制和单机预演不能替代两台 PC 同步。

**归档供 AI 使用受阻。** 按 [TEST-06](READINESS-BACKUP.md#test-06)、[TEST-26](READINESS-QUERY.md#test-26)、[TEST-27](READINESS-QUERY.md#test-27)、[TEST-28](READINESS-QUERY.md#test-28) 核对独立清单、断源读取、跨项目分页、模型首个请求及中途撤权。本人阅读和工具模拟不能证明模型交付。

## 逐项需求状态

268 项中，246 项已有实测，19 项待补证。[仓库选版校验](READINESS-BACKUP.md#bkp-02-10)、[损坏定位](READINESS-BACKUP.md#bkp-02-15)与[同步差异](READINESS-MAINTENANCE.md#mnt-02-04)在验证范围内通过。[PRJ-03-02](READINESS-PROJECT.md#prj-03-02) 正式双机验收受阻，其余尚未判定。

19 项待补证中，16 项待实现，3 项部分实现。

| 分册 | 父项 | 正常 | MVP 底线 | 其他异常 | 子项合计 |
| --- | --- | --- | --- | --- | --- |
| [ENT 产品入口与交互](READINESS-ENTRY.md) | 3 | 5 | 1 | 4 | 10 |
| [CFG 配置与凭证](READINESS-CONFIGURATION.md) | 2 | 6 | 4 | 3 | 13 |
| [DEV 设备与运行环境](READINESS-DEVICE.md) | 2 | 4 | 2 | 2 | 8 |
| [PRJ 项目与会话归属](READINESS-PROJECT.md) | 4 | 7 | 0 | 6 | 13 |
| [BND 项目绑定与路径映射](READINESS-BINDING.md) | 3 | 5 | 2 | 1 | 8 |
| [SEL 同步范围与来源选择](READINESS-SELECTION.md) | 3 | 13 | 3 | 4 | 20 |
| [BKP 备份与快照](READINESS-BACKUP.md) | 2 | 14 | 2 | 6 | 22 |
| [RST 恢复与增量引入](READINESS-RESTORE.md) | 5 | 13 | 11 | 3 | 27 |
| [SYN 双向同步与冲突处理](READINESS-SYNC.md) | 4 | 19 | 7 | 7 | 33 |
| [DEL 删除与回收站](READINESS-DELETION.md) | 5 | 9 | 5 | 5 | 19 |
| [QRY 归档与历史查询](READINESS-QUERY.md) | 4 | 22 | 11 | 5 | 38 |
| [MED 媒体与附件](READINESS-MEDIA.md) | 2 | 2 | 2 | 1 | 5 |
| [SEC 敏感信息与数据保护](READINESS-SECURITY.md) | 3 | 4 | 7 | 1 | 12 |
| [REL 可靠性与兼容性](READINESS-RELIABILITY.md) | 3 | 3 | 9 | 2 | 14 |
| [MNT 状态检查与维护](READINESS-MAINTENANCE.md) | 4 | 8 | 2 | 5 | 15 |
| [AUT 部署与自动化](READINESS-AUTOMATION.md) | 3 | 4 | 3 | 4 | 11 |
| 合计 | 52 | 138 | 71 | 59 | 268 |

### ENT 产品入口与交互

| 需求 | 主输出物 | 开发状态 | 验收状态 | 核对重点 |
| --- | --- | --- | --- | --- |
| [ENT-01](READINESS-ENTRY.md#ent-01) | 可用的产品入口 | 部分实现 | 受阻 | [ENT-01-01](evidence/ENT-01-VERIFICATION.md#entry-host) 与 [ENT-01-04](evidence/ENT-01-VERIFICATION.md#entry-isolation) 已实现。macOS 本地插件通过回环模型调用已装程序，不兼容或[探测时换版](evidence/ENT-01-VERIFICATION.md#entry-replaced)均停止当前入口，另一 CLI 可重开合成记录。[ENT-01-02](evidence/ENT-01-VERIFICATION.md#entry-install) 和 [ENT-01-03](evidence/ENT-01-VERIFICATION.md#evidence-ent-01-03) 已实现，[正式打包候选](evidence/ENT-01-VERIFICATION.md#entry-bundle)的隔离源补装和取消已实测。未发布时停止，真实发布及正式宿主验收待补。 |
| [ENT-02](READINESS-ENTRY.md#ent-02) | 任务结果与退出状态 | 部分实现 | 受阻 | [缺项补回参数](evidence/ENT-02-VERIFICATION.md#evidence-ent-02-03)已核对非法组合不分派。对照逐项真实结果、标准流和退出状态，关闭最后窗口时核对其他独立进程仍存在。 |
| [ENT-03](READINESS-ENTRY.md#ent-03) | 已确认的操作决定 | 部分实现 | 受阻 | 在原候选、换版和暂缓三次答复前后分别读回决定。CLI 选主见 [SYN-03-02](READINESS-SYNC.md#syn-03-02)，预览 RPC 不取得执行权。[ENT-03-03](evidence/ENT-03-VERIFICATION.md#evidence-ent-03-03) 缺项暂缓后仍可重新选择。 |

### CFG 配置与凭证

| 需求 | 主输出物 | 开发状态 | 验收状态 | 核对重点 |
| --- | --- | --- | --- | --- |
| [CFG-01](READINESS-CONFIGURATION.md#cfg-01) | 已验证的存储配置 | 部分实现 | 受阻 | [绑定保护](evidence/CFG-01-VERIFICATION.md#evidence-cfg-01-04)已核对取消、校验失败和重启。[本机锁冲突](evidence/CFG-01-VERIFICATION.md#evidence-cfg-01-07)下同步拒绝写入，已授权遮盖版可读。[双机挂载](evidence/CFG-01-VERIFICATION.md#evidence-cfg-01-03)受文件系统限制，竞争失败方重开待验。 |
| [CFG-02](READINESS-CONFIGURATION.md#cfg-02) | 本机凭证交付结果 | 部分实现 | 受阻 | 用隔离服务凭证验证复用、取消、超时、重放及进程回收。Local 无凭证路径不证明服务交接。 |

### DEV 设备与运行环境

| 需求 | 主输出物 | 开发状态 | 验收状态 | 核对重点 |
| --- | --- | --- | --- | --- |
| [DEV-01](READINESS-DEVICE.md#dev-01) | 设备身份与来源记录 | 部分实现 | 受阻 | [来源标识](evidence/DEV-01-VERIFICATION.md#evidence-dev-01-02)覆盖同名设备和改名读回。Web 中转待验，[原始来源未知](evidence/DEV-01-VERIFICATION.md#evidence-dev-01-05)已与保存设备分列，Local 可显式导入首轮回执后重读。 |
| [DEV-02](READINESS-DEVICE.md#dev-02) | 本机环境与任务时间 | 部分实现 | 受阻 | 同一数据集对照成功、无变化、预览及失败的本机时间，跨机检查运行环境保持本机配置。[DEV-02-03](evidence/RST-04-VERIFICATION.md#local-restore-isolation) 恢复重试未改目标配置文件。 |

### PRJ 项目与会话归属

| 需求 | 主输出物 | 开发状态 | 验收状态 | 核对重点 |
| --- | --- | --- | --- | --- |
| [PRJ-01](READINESS-PROJECT.md#prj-01) | 项目当前版本 | 部分实现 | 受阻 | 比较部分保存的实际成员与继承视图，验证项目移除后的重新选择和漏列保护。 |
| [PRJ-02](READINESS-PROJECT.md#prj-02) | Default 会话集合 | 部分实现 | 受阻 | 从活动、归档和无归属独立清单核实 Default，冲突与无读取权限不得归入。 |
| [PRJ-03](READINESS-PROJECT.md#prj-03) | 唯一的会话归属 | 部分实现 | 受阻 | [PRJ-03-01](evidence/PRJ-03-VERIFICATION.md#evidence-prj-03-01) 与 [PRJ-03-05](evidence/PRJ-03-VERIFICATION.md#evidence-prj-03-05) 已在 macOS Local CLI 开发验证双侧唯一归属、原目标复核及提交中断后重试，补测[同批会话与 Default 映射](evidence/PRJ-03-VERIFICATION.md#move-recheck)、[回执隔离与两表计数](evidence/PRJ-03-VERIFICATION.md#move-receipt)，已[复验失败清理及新设备加入](evidence/PRJ-03-VERIFICATION.md#move-join)。[PRJ-03-02 移动伴随续写](evidence/PRJ-03-VERIFICATION.md#evidence-prj-03-02) 已在 TEST-24、TEST-17 开发验证双向交接、退役目标复核、多根映射、移动后无关发布、多项目来源、同批逐项交接、部分成功后跨版本重试、续聊后重试和改写拒绝。macOS 和 Linux 各 69 项关联回归及 5 项补测通过，四组双版本恢复和 Linux 双容器共享卷交接通过。[PRJ-03-04 归属分歧](evidence/PRJ-03-VERIFICATION.md#evidence-prj-03-04) 已在 macOS Local CLI 核对两种归属决定及[候选推进和目标续写后的拒写保护](evidence/PRJ-03-VERIFICATION.md#ownership-stale)，必要移动由用户在原生端完成。仍缺两台实体机共用 Local 的验收证据。 |
| [PRJ-04](READINESS-PROJECT.md#prj-04) | 本机组织偏好 | 已实现 | 受阻 | [macOS Local CLI 与 RPC](evidence/PRJ-04-VERIFICATION.md#evidence-prj-04-01) 已核对独立开关、双向重启读回和关闭项保护。宿主单会话只能选一个分组，仍缺同版 Linux 及双机联验。 |

### BND 项目绑定与路径映射

| 需求 | 主输出物 | 开发状态 | 验收状态 | 核对重点 |
| --- | --- | --- | --- | --- |
| [BND-01](READINESS-BINDING.md#bnd-01) | 已确认的项目关联 | 部分实现 | 受阻 | [TEST-04 创建目录开发验证](evidence/BND-01-VERIFICATION.md#evidence-bnd-01-02)已覆盖原父卷独立授权、目标卷卸载与临时覆盖。待验同名独立克隆。 |
| [BND-02](READINESS-BINDING.md#bnd-02) | 逐根目录映射 | 部分实现 | 受阻 | 两个项目共享同一来源根，按项目逐对读回；实挂载失联后核实未创建替代目录。 |
| [BND-03](READINESS-BINDING.md#bnd-03) | 续聊工作目录 | 部分实现 | 受阻 | 从两个根的子目录分别续聊，核对相对文件实际位置，另验越界、无权限和回退父目录保护。 |

### SEL 同步范围与来源选择

| 需求 | 主输出物 | 开发状态 | 验收状态 | 核对重点 |
| --- | --- | --- | --- | --- |
| [SEL-01](READINESS-SELECTION.md#sel-01) | 任务项目集合 | 部分实现 | 受阻 | 正式入口核对执行宿主、动态新增项目、固定选择与非法混选的零写入。 |
| [SEL-02](READINESS-SELECTION.md#sel-02) | 单会话可移植副本 | 部分实现 | 受阻 | 在独立副本核对继承前缀、资源及未选尾部，分别核验导出与单会话 Sync 拒绝。 |
| [SEL-03](READINESS-SELECTION.md#sel-03) | 已授权来源集合 | 部分实现 | 受阻 | [临时预览](evidence/SEL-03-VERIFICATION.md#evidence-sel-03-03)可读目标标识，不证明已获跨库内容授权。[SEL-03-08](evidence/SEL-03-VERIFICATION.md#evidence-sel-03-08) 已实现，macOS Local 已核对重授后的项目、单快照、旧游标及[副本迁移后重授](evidence/SEL-03-VERIFICATION.md#sel-03-08-b2)。[两轮源码回读](evidence/SEL-03-VERIFICATION.md#sel-03-08-b3)与原记录一致。Linux 待验证，正式验收未判定。其余来源授权、排除与旧附件仍须分别核实。 |

### BKP 备份与快照

| 需求 | 主输出物 | 开发状态 | 验收状态 | 核对重点 |
| --- | --- | --- | --- | --- |
| [BKP-01](READINESS-BACKUP.md#bkp-01) | 独立可读的备份版本 | 部分实现 | 受阻 | [跨端选版](evidence/BKP-01-VERIFICATION.md#evidence-bkp-01-04)和[未提交候选](evidence/BKP-01-VERIFICATION.md#evidence-bkp-01-06)分别核对。真实双机共享目录待验。 |
| [BKP-02](READINESS-BACKUP.md#bkp-02) | 备份完整性结论 | 部分实现 | 受阻 | [BKP-02-10 TEST-35](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-10) 在 macOS Local 通过指定旧版、合法零成员快照、损坏拒绝、跨项目清单、跨设备目录及批次故障隔离（含后续批次复用所选版本）、版本归属及只读开发验证。[损坏定位](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-15)在 macOS Local CLI 按可信引用列出受影响会话，区分正文、共享依赖和索引，无法核实清单时仅报影响未知。补回共享图片后已重验，并从隔离恢复目标读回。[单项缺口](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-13)已核对图片拒读后的独立发布。[BKP-02-03](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-03)、[BKP-02-04](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-04)、[BKP-02-05](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-05)、[BKP-02-16](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-16) 已核对跨日时间、同名会话采集、活动与归档集合及独立包只读性。 |

### RST 恢复与增量引入

| 需求 | 主输出物 | 开发状态 | 验收状态 | 核对重点 |
| --- | --- | --- | --- | --- |
| [RST-01](READINESS-RESTORE.md#rst-01) | 恢复计划 | 部分实现 | 受阻 | 独立比对预览、指定版本与实际成员。跨数据集同号时核对旧目标及来源均未被改写。 |
| [RST-02](READINESS-RESTORE.md#rst-02) | 目标项目与会话集合 | 部分实现 | 受阻 | [补入缺项](READINESS-RESTORE.md#rst-02-01)覆盖三个方向，重试无新增，21 条额外会话仍在。其他方向仍需核对。[RST-02-07](evidence/RST-04-VERIFICATION.md#local-restore-isolation) 恢复和重试均未搬运项目源码。 |
| [RST-03](READINESS-RESTORE.md#rst-03) | 归档增量与重试 | 部分实现 | 受阻 | 按有效轮次比对回退与新增历史，已有目标变化后重新取证。[RST-03-02](evidence/RST-03-VERIFICATION.md#evidence-rst-03-02) 恢复链排除了回退轮次。 |
| [RST-04](READINESS-RESTORE.md#rst-04) | 跨端上下文续聊 | 部分实现 | 受阻 | 逐方向验证官方目标、重启、模型实际回复及第三端完整继承。显式传入工作目录的结果不能代替默认入口。[RST-04-08](evidence/RST-04-VERIFICATION.md#evidence-rst-04-08) 在 macOS Local CLI 通过合成模型核对指定轮次拒绝、未知、完成与手动重试，归档结论独立保留。 |
| [RST-05](READINESS-RESTORE.md#rst-05) | 逐项恢复资格 | 部分实现 | 受阻 | [原文资格](READINESS-RESTORE.md#rst-05-01)有局部实测。[删除覆盖](READINESS-RESTORE.md#rst-05-02)仅有受控判定，正式恢复尚无删除修订输入。[RST-05-02](evidence/RST-05-VERIFICATION.md#evidence-rst-05-02) 删除阻断仅有分支测试，正式输入未接通。 |

### SYN 双向同步与冲突处理

| 需求 | 主输出物 | 开发状态 | 验收状态 | 核对重点 |
| --- | --- | --- | --- | --- |
| [SYN-01](READINESS-SYNC.md#syn-01) | 首次协调基线 | 部分实现 | 受阻 | [初始化调度](evidence/SYN-01-VERIFICATION.md#init-sync)已核对 macOS Local 自动与手动路径。[单设备续写](evidence/SYN-01-VERIFICATION.md#evidence-syn-01-03)后再预演无变化。[设备写入范围](evidence/SYN-01-VERIFICATION.md#evidence-syn-01-07)和[接收与发布](evidence/SYN-01-VERIFICATION.md#evidence-syn-01-08)限单机隔离样本。[SYN-01-02 空机接收](evidence/SYN-01-VERIFICATION.md#receive-images)在 macOS Local 核对授权原图、双端发布与共同记录，断源重开后核对宿主请求。断源重开前后列表未列出目标，按 ID 可读，原生零轮，继承两轮。真实模型与双机往返待验。[SYN-01-05 首次汇合](evidence/SYN-01-VERIFICATION.md#union-local)在 macOS Local 开发验证中双端各读回四条独立历史，未授权第三端未混入。双方重试后复核目标 ID，断源逐目标核对宿主请求中的两轮问答及[回流原图及多图故障位置](evidence/SYN-01-VERIFICATION.md#union-images)。[项目名遮盖回程](evidence/SYN-01-VERIFICATION.md#union-pair)已开发复验。 |
| [SYN-02](READINESS-SYNC.md#syn-02) | 双方协调结果 | 部分实现 | 受阻 | [合成往返](evidence/SYN-02-VERIFICATION.md#evidence-syn-02-01)已逐条读回三条消息，真实双机仍待验证。[SYN-02-04 单方增量](evidence/SYN-02-VERIFICATION.md#increment-handoff)在 macOS Local 覆盖双向交接、去重及[先续聊再发布](evidence/SYN-02-VERIFICATION.md#increment-pr140)及[中断恢复与缺项补回](evidence/SYN-02-VERIFICATION.md#increment-member-repair)、[部分恢复摘要复验](evidence/SYN-02-VERIFICATION.md#increment-partial-summary)、[待接收与暂缓摘要](evidence/SYN-02-VERIFICATION.md#increment-deferred-summary)、[归档待办](evidence/SYN-02-VERIFICATION.md#increment-archive-pending)。[SYN-02-05 同步标题](evidence/SYN-02-VERIFICATION.md#evidence-syn-02-05)已实现，macOS Local 已有双向改名、对端续写、并发变化、拒写和[改名后归档及解档](evidence/SYN-02-VERIFICATION.md#title-archive)、[交接期间再次改名](evidence/SYN-02-VERIFICATION.md#title-window)、[恢复期间标题待办](evidence/SYN-02-VERIFICATION.md#title-pending)实测，正式验收未判定。[SYN-02-06 会话归档](evidence/SYN-02-VERIFICATION.md#evidence-syn-02-06)已在 macOS Local 双向核对归档、解档、独立字段记录及[其他会话新增时的隔离](evidence/SYN-02-VERIFICATION.md#archive-siblings)，并验证[多次切换后分别独立备份和未核实变化保护](evidence/SYN-02-VERIFICATION.md#archive-repeated-backup)、[任务记录、回流预演与指定恢复隔离](evidence/SYN-02-VERIFICATION.md#archive-main-135)。[SYN-02-14 同字段分歧](evidence/SYN-02-VERIFICATION.md#evidence-syn-02-14)在 macOS Local 核对双向改名、三值交接、暂缓、过期拒写、依据不足时的裁决和标题待决期间的双向续写交接与后继续聊回传。[双会话复验](evidence/SYN-02-VERIFICATION.md#title-pair)覆盖另一会话单方改名与待决续写并存时的两种遍历顺序。双机往返、最新上下文、独立新增、标题、共同版本及条件发布仍待联验。[SYN-02-07](evidence/SYN-02-VERIFICATION.md#evidence-syn-02-07)、[SYN-02-13](evidence/SYN-02-VERIFICATION.md#evidence-syn-02-13) 已核对存储层交错发布和同步来源变化后的确认失效。 |
| [SYN-03](READINESS-SYNC.md#syn-03) | 多来源候选集合 | 部分实现 | 受阻 | 以不同来源顺序对照候选及来源集合。[候选预览](evidence/SYN-03-VERIFICATION.md#开发验证)已核对去重与来源范围，[SYN-03-01 · TEST-20](evidence/SYN-03-VERIFICATION.md#unique-receive) 已验证空白目标仅引入一次同版候选。[SYN-03-02 · TEST-20](evidence/SYN-03-VERIFICATION.md#primary-choice) 覆盖[同项目多会话独立决定、同批接收及整合复验](evidence/SYN-03-VERIFICATION.md#independent-primary)、暂缓、确认前目标变化、混合前缀、异根选主、独立换版、登记前换版重选及截断恢复、Sync 多项答复无效时不补记、创建结果未知时暂停、原生就绪后恢复及跨入口重试。多来源共同版本待验证。 |
| [SYN-04](READINESS-SYNC.md#syn-04) | 主会话与侧边历史 | 部分实现 | 受阻 | [SYN-04-04](evidence/SYN-04-VERIFICATION.md#evidence-syn-04-04) 已在 macOS Local CLI 核对侧支独有风险和取消保护，并用独立读取端校验侧支依赖和附件授权，经正式 Sync 发布后断源独立读回，并通过 RPC 核对两端原线程重启续写。Linux、跨机及多源交叉续写仍待验证。 |

### DEL 删除与回收站

| 需求 | 主输出物 | 开发状态 | 验收状态 | 核对重点 |
| --- | --- | --- | --- | --- |
| [DEL-01](READINESS-DELETION.md#del-01) | 生效的删除记录 | 部分实现 | 受阻 | [DEL-01-02 开发验证](evidence/DEL-01-VERIFICATION.md#evidence-del-01-02)覆盖 Local 首次同步确认补回、共同记录读回及[来源续写拒绝](evidence/DEL-01-VERIFICATION.md#continued)。[DEL-01-05](evidence/DEL-01-VERIFICATION.md#evidence-del-01-05) 已实现逐项暂缓，macOS Local CLI 已实测重启复核、跨项拒绝及[旧确认无创建回执](evidence/DEL-01-VERIFICATION.md#defer-recheck)。缺删除决定发布、正式删除记录读回及完整保护验证。 |
| [DEL-02](READINESS-DELETION.md#del-02) | 重连后的有效版本 | 待实现 | 受阻 | 按每条删除修订核对前缀、有效后继和离线未改副本，不依据设备时钟选择。 |
| [DEL-03](READINESS-DELETION.md#del-03) | 删除冲突决定 | 待实现 | 受阻 | 同一分歧分别验证保留、删除和暂缓，读回被覆盖版本及双方原状态。 |
| [DEL-04](READINESS-DELETION.md#del-04) | 设备独立的保护副本 | 待实现 | 受阻 | 分别核对各设备首次成功发布时间、保护依赖、失败保留和重试不续期。 |
| [DEL-05](READINESS-DELETION.md#del-05) | 保护清理结果 | 待实现 | 受阻 | 区分保护引用、历史引用与删除修订，比较到期前后及失败保存后的状态。 |

### QRY 归档与历史查询

| 需求 | 主输出物 | 开发状态 | 验收状态 | 核对重点 |
| --- | --- | --- | --- | --- |
| [QRY-01](READINESS-QUERY.md#qry-01) | 离线归档项目 | 部分实现 | 受阻 | 断源读取后交叉核对项目归档、解除归档和原生线程标记，不能用恢复线程代替查阅。[归档不明](evidence/QRY-01-VERIFICATION.md#evidence-qry-01-04)时已核对两种原生状态均保持。 |
| [QRY-02](READINESS-QUERY.md#qry-02) | 历史命中集合 | 部分实现 | 受阻 | [QRY-02-03](evidence/QRY-02-VERIFICATION.md#evidence-qry-02-03) 已实现，macOS Local CLI 实测未恢复设备分页、同名隔离与撤权。[QRY-02-09](evidence/QRY-02-VERIFICATION.md#evidence-qry-02-09) 已实现，macOS Local 实测漏采、补采与未授权来源隔离，正式验收待定。对照固定集合、时间边界与未知字段。无关键词读取须覆盖不含搜索词的材料。 |
| [QRY-03](READINESS-QUERY.md#qry-03) | 固定版本的历史页 | 部分实现 | 受阻 | [双来源分组](evidence/QRY-03-VERIFICATION.md#evidence-qry-03-05)已核对 CLI 与 RPC 首页的位置和版本。选主前后查询隔离待验。[QRY-03-07](evidence/QRY-03-VERIFICATION.md#evidence-qry-03-07) 追加后可续读，授权变化使旧游标失效。 |
| [QRY-04](READINESS-QUERY.md#qry-04) | 获准返回的历史内容 | 部分实现 | 受阻 | [QRY-04-04 来源回查及进程复验](evidence/QRY-04-VERIFICATION.md#locator-process)覆盖 macOS Local CLI 固定版读回。[QRY-04-05 共同记录](evidence/QRY-04-VERIFICATION.md#comparison-delivery)已开发验证同来源多版逐版交付、共同范围、未知时分列及单版失权整体拒绝。macOS Local 宿主已实测[单图授权](evidence/QRY-04-VERIFICATION.md#evidence-qry-04-09)和[错版附件拒绝](evidence/QRY-04-VERIFICATION.md#evidence-qry-04-15)。[QRY-04-16 中断交付范围](evidence/QRY-04-VERIFICATION.md#evidence-qry-04-16)已在 macOS Local 验证 CLI 确认选页与宿主逐页回执、损坏、撤权与重新授权，正式验收待定。[模型文本交付](evidence/QRY-04-VERIFICATION.md#model-text)已在 macOS 通过CLI 多项清单、同号替换拒绝、首包及重试遮盖、无输出命令、压缩会话及函数结果读取、接收端拒绝工具并核对后续请求、撤权与过期许可开发验证，真实窗口及跨平台验收待补。[QRY-04-07](evidence/QRY-04-VERIFICATION.md#evidence-qry-04-07) 检索未执行历史命令。 |

### MED 媒体与附件

| 需求 | 主输出物 | 开发状态 | 验收状态 | 核对重点 |
| --- | --- | --- | --- | --- |
| [MED-01](READINESS-MEDIA.md#med-01) | 备份中的关联资源 | 部分实现 | 受阻 | 核对真实附件位置与内容、备份时已丢失的原图。[MED-01-03](evidence/MED-01-VERIFICATION.md#evidence-med-01-03) 正文及命令输出中的普通路径未触发采集。 |
| [MED-02](READINESS-MEDIA.md#med-02) | 会话中的可用附件 | 部分实现 | 受阻 | 在接收宿主逐轮核对附件，归档后损坏不能降级成原图缺失占位。 |

### SEC 敏感信息与数据保护

| 需求 | 主输出物 | 开发状态 | 验收状态 | 核对重点 |
| --- | --- | --- | --- | --- |
| [SEC-01](READINESS-SECURITY.md#sec-01) | 敏感风险摘要 | 部分实现 | 受阻 | 区分历史中的合成敏感值与运行凭证，核对风险摘要、取消后目标和所有输出。[SEC-01-03](evidence/SEC-01-VERIFICATION.md#evidence-sec-01-03) 已核对手动 URL 不携带授权。 |
| [SEC-02](READINESS-SECURITY.md#sec-02) | 仅供查询的遮盖副本 | 部分实现 | 受阻 | 对照原始字节、封存结果和协调基线，仍需覆盖转换失败。[SEC-02-02](evidence/SEC-02-VERIFICATION.md#evidence-sec-02-02) 已对照零命中与实际遮盖的恢复资格。 |
| [SEC-03](READINESS-SECURITY.md#sec-03) | 已授权的原文版本 | 部分实现 | 受阻 | 逐次核对明确授权的内容与目标，拒绝无权原文和旧版替代。 |

### REL 可靠性与兼容性

| 需求 | 主输出物 | 开发状态 | 验收状态 | 核对重点 |
| --- | --- | --- | --- | --- |
| [REL-01](READINESS-RELIABILITY.md#rel-01) | 操作完成结论 | 部分实现 | 受阻 | 按实际写入判定局部结果、任务结论及未完成说明，区分产品调用与取证请求。[REL-01-04](evidence/REL-01-VERIFICATION.md#evidence-rel-01-04) 恢复与重试均未请求模型。 |
| [REL-02](READINESS-RELIABILITY.md#rel-02) | 中断后的最终结果 | 部分实现 | 受阻 | [关联中断](evidence/REL-02-VERIFICATION.md#evidence-rel-02-02)后重试仅增加关联，[注入次数](evidence/REL-02-VERIFICATION.md#evidence-rel-02-03)未变。其他中断点与设备组合单独核对。 |
| [REL-03](READINESS-RELIABILITY.md#rel-03) | 版本支持范围 | 部分实现 | 受阻 | [能力判定](evidence/REL-03-VERIFICATION.md#evidence-rel-03-01)已区分只读、候选与拒绝。[未知格式](evidence/REL-03-VERIFICATION.md#evidence-rel-03-02)拒写，续聊能力展示待验。 |

### MNT 状态检查与维护

| 需求 | 主输出物 | 开发状态 | 验收状态 | 核对重点 |
| --- | --- | --- | --- | --- |
| [MNT-01](READINESS-MAINTENANCE.md#mnt-01) | 环境检查报告 | 已实现 | 受阻 | [MNT-01-01、MNT-01-02 配置 RPC](evidence/MNT-01-VERIFICATION.md#mnt-rpc-20261230)覆盖 macOS 无存储 CLI 与配置 RPC，核实握手及列表调用，真实权限和条件发布无法安全确认时报告未知。两项均已实现、已有实测，未正式验收。Linux、非空原生样本和实际只读后端待补证。 |
| [MNT-02](READINESS-MAINTENANCE.md#mnt-02) | 同步状态与差异 | 部分实现 | 受阻 | [MNT-02-02 开发验证](evidence/MNT-02-VERIFICATION.md#evidence-mnt-02-02)覆盖 Local 备份、恢复和同步先成功再失败的重启读回、设备与数据集隔离、部分备份、单项目和多项目恢复、同步接收与补回的成员核对及摘要写入告警。[双确认复验](evidence/MNT-02-VERIFICATION.md#diff-pair)核实取消或暂缓发布保留原摘要，单独取消阅读仍记录成功发布。[MNT-02-04 逐会话差异](evidence/MNT-02-VERIFICATION.md#diff-local)已在 macOS Local 开发验证 CLI 与 RPC 的新增、未变、修改、缺失、权限过滤及只读性。[来源变更复验](evidence/MNT-02-VERIFICATION.md#diff-recheck)覆盖排除设备与切换采集来源。[单端续写](evidence/MNT-02-VERIFICATION.md#diff-echo)在单向接收和双向汇合后均核实回传原文，缺少分叉依据时显示未知。[来源端或接收端新增其他项目](evidence/MNT-02-VERIFICATION.md#diff-multi)后差异一致，串行回归和进程回收复验通过，整合后八项回归经[摘要、发布与批次日志故障复验](evidence/MNT-02-VERIFICATION.md#diff-recent)全部通过。[MNT-02-05](evidence/MNT-02-VERIFICATION.md#evidence-mnt-02-05) 和 [MNT-02-06](evidence/MNT-02-VERIFICATION.md#evidence-mnt-02-06) 已实现，macOS Local 断源查询、来源版本更新、授权隔离及[RPC 服务端出站限制与计数](evidence/MNT-02-VERIFICATION.md#mnt-status-rpc-20261231)已有实测，[最近任务与来源观察相互隔离](evidence/MNT-02-VERIFICATION.md#mnt-offline-134)已复核。未正式验收，Linux 待验证。[状态分类开发验证](evidence/MNT-02-VERIFICATION.md#evidence-mnt-02-03)核实 80 条已协调与 20 条仅供查询，以及补齐原文后协调数不变。[MNT-02-01 TEST-30 开发验证](evidence/MNT-02-VERIFICATION.md#evidence-mnt-02-01)已按逻辑会话逐页复算分类和总数，换版及撤权后旧游标失效。 |
| [MNT-03](READINESS-MAINTENANCE.md#mnt-03) | 修复后的会话映射 | 已实现 | 待验证 | [MNT-03-01、MNT-03-02 开发验证](evidence/MNT-03-VERIFICATION.md#local-repair)覆盖本机登记、取消、重绑与分叉拒绝。[](evidence/MNT-03-VERIFICATION.md#local-repair-2)补测临时文件残留和写后失联。[](evidence/MNT-03-VERIFICATION.md#local-repair-3)核对含图归档、正式及独立包交接、跨项目复制标记和活动响应。[](evidence/MNT-03-VERIFICATION.md#local-repair-4)补测交接列表迟到冲突。Linux 与真实并发窗口未验。 |
| [MNT-04](READINESS-MAINTENANCE.md#mnt-04) | 容量与限制说明 | 已实现 | 待验证 | macOS Local 已实测 [MNT-04-01 容量 RPC 与同步锁共存](evidence/MNT-04-VERIFICATION.md#evidence-mnt-04-01)和 [MNT-04-02 超限保护与重试](evidence/MNT-04-VERIFICATION.md#evidence-mnt-04-02)，含[单项目与首批提交边界](evidence/MNT-04-VERIFICATION.md#quota-recheck)和[失败后新设备接入](evidence/MNT-04-VERIFICATION.md#quota-join)。Linux 待验证，正式验收未判定。 |

### AUT 部署与自动化

| 需求 | 主输出物 | 开发状态 | 验收状态 | 核对重点 |
| --- | --- | --- | --- | --- |
| [AUT-01](READINESS-AUTOMATION.md#aut-01) | 宿主部署结果 | 部分实现 | 受阻 | 分别核对真实唤起、复制提示和实际计划建立，不能以适配层模拟代替部署。 |
| [AUT-02](READINESS-AUTOMATION.md#aut-02) | 无人值守任务结果 | 已实现 | 受阻 | [AUT-02-01](evidence/AUT-02-VERIFICATION.md#evidence-aut-02-01) 已实现，TEST-32 在 macOS 隔离 Codex 宿主实测单项目单来源复用、暂缓与无待办撤权拒写，正式验收未判定。[AUT-02-02](evidence/AUT-02-VERIFICATION.md#evidence-aut-02-02) 已实现，TEST-33 在 macOS CLI 核对分叉暂缓、独立结果、单条与批量移动交接待办和重启后手动重试，正式验收未判定。[AUT-02-03](evidence/AUT-02-VERIFICATION.md#evidence-aut-02-03) 已实现，TEST-31 在 macOS CLI、配置和数据 RPC 核对写任务竞争、绑定保护、锁故障和释放后重试，正式验收未判定。[AUT-02-04](evidence/AUT-02-VERIFICATION.md#evidence-aut-02-04) 已实现，macOS CLI 已实测存储撤权、凭证缺失与恢复权限后重试，正式验收未判定。[AUT-02-05](evidence/AUT-02-VERIFICATION.md#evidence-aut-02-05) 已实现，macOS 隔离宿主实测通知异常、旧成功和并发覆盖，正式验收未判定。待联验删除冲突、计划触发与通知。关闭图形入口后由 Codex Automations 触发，核对暂缓、互斥、执行账户权限及通知丢失。 |
| [AUT-03](READINESS-AUTOMATION.md#aut-03) | 自动保存的有效版本 | 已实现 | 受阻 | [AUT-03-01](evidence/AUT-03-VERIFICATION.md#evidence-aut-03-01) 已实现。macOS CLI 已实测稳定截止、持久中断后同名会话续写、独占复核与重试，正式验收未判定。macOS Local CLI 已实测 [AUT-03-02 仅发布遮盖版](evidence/AUT-03-VERIFICATION.md#evidence-aut-03-02) 与 [AUT-03-03 防止重复告警](evidence/AUT-03-VERIFICATION.md#evidence-aut-03-03)。已读回项目单独命中及与正文混合命中的分类、次数和重复提醒标记。另在 Runtime 验证新发布与复用在采集后和结果读回时撤销写权限均不报成功。三项均已实现，正式验收未判定。真实定时通知待核对。 |

## 持续验证与业务缺口

- 2026-12-29 共用宿主与离线双项目测试样本（REQ=NONE）。基线 `7bbb7d3`，CLI 测试目录 Git 树 `7a2dbfcb9a089ed9baf694f7c52ebdab7a837abc`。macOS 26.5.1 arm64，隔离 `CODEX_HOME`，`LA03_CODEX` 指向官方 0.180.0，使用合成会话和临时 Local。在 `crates/` 执行 `cargo test --locked -p macaron-cli --test projects --test storage_config -- --ignored --test-threads=1 two_versions other_project_cancel data_rpc::independent offline::restore::restart independent_publications_after_switch official_projects bind_local`，最终 6+1 通过。核对双版本旧新旧断源读取、取消后目标不变、独立 RPC 权限与写入互斥、重启后先拒读再授权及切换发布。首轮重启返回再次确认，原因未定，单独复跑及最终串行均通过。双版本首次执行探针缺计数，独立实验观察到 15 秒超时，改用独立目录预检脚本，正式探针仍核对一次启动和一次请求。两次工作区默认测试中止，未验证其他平台及完整验收，不变更需求状态。

- [B09 离线读取](evidence/QRY-01-VERIFICATION.md#b09-身份复验-2026-12-24)依赖可信目录提供版本摘要、实时授权及采集缺口。[CLI 同机断源复验](evidence/QRY-01-VERIFICATION.md#b16-本地命令-2026-12-24)已覆盖离线终端展示与样本文件不变。仍缺跨设备撤权传播和运行环境保护验证。

- [K06 凭证页](evidence/CFG-02-VERIFICATION.md#k06-主线复验-2026-12-24)依赖可信本机交接和有界回调。[CLI 与临时页开发验证](evidence/CFG-02-VERIFICATION.md#整合主线复验-2026-12-26)使用隔离浏览器和内存库，真实桌面提示、自动开页回退与宿主日志仍须实测。

- [B02 本地目录](evidence/BKP-01-VERIFICATION.md#b02-目录链接复验-2026-12-24)依赖可信目录、协作式目录锁与原子改名。[B08 本地封存](evidence/BKP-01-VERIFICATION.md#b08-元数据遮盖复验-2026-12-24)仅验证合成单项目，专项集成 13 项和单测 1 项通过。原沙盒 `test:ci` 有 3 个文件失败。MASTER 在 Linux SSH 环境对本轮代码提交前的同一工作树运行 `pnpm run ci`，退出 0。尚缺掉电持久性、真实入口与跨设备独立恢复证据。

- [B06 遮盖](evidence/SEC-02-VERIFICATION.md#b06-发布日志整合复验-2026-12-24)要求可信原件和固定的副本凭据摘要。早期无附件路径的限制见该轮记录。[单项目备份](evidence/BKP-01-VERIFICATION.md#b16-本地命令-2026-12-24)已接入授权内嵌图片，缺少图片授权时跳过受影响的会话。已保存历史缺少消息索引时可降级读取，遮盖版仍仅供查询。
- [B03 分段](evidence/BKP-02-VERIFICATION.md#b03-主线复验-2026-12-24)只接受完整历史，未识别的查询事件报告不完整。方法证据为模拟输入，未验证原生恢复。
- [B01 采集](evidence/BKP-02-VERIFICATION.md#b01-采集复核-2026-12-24)实机仅探测隔离空项目列表。分页双向一致仍无法排除共同漏项，不能推断删除。非 Unix 自启未支持。

- [现有 CI](../../.github/workflows/checks.yml) 由 PR、main 推送和手动触发，范围见[工程检查](../00-governance/PR-RULES.md#ci-检查)。每日构建和业务回归属于[目标策略](#兼容性与发布范围)，尚未接入。远端结果按各 PR 的 Checks 单独核对。
- [用户验收](../10-requirements/REQUIREMENTS.md#两条基础路径)与[验收分册](INDEX.md)中的完整业务验证尚未执行，已有 Core、CLI 和本机服务的分层证据，尚未通过 Sync App Server 业务 RPC 的正式验收。优先验证纯 RPC 下的目标定位、注入异常恢复、真实续聊和三端归档链。下表列出正式入口仍须复验的条件。取证见[验证规则](../00-governance/VERIFICATION-RULES.md)。

### 工程验证适用范围

[archive 固定合成宿主](evidence/ENGINEERING-VERIFICATION.md#archive-main-123)合入 #123 后在 macOS 单线程连续三轮各 29 项通过，断源误启动标记正反路径已核实，首版复跑首次启动曾接近超时。范围仅限 CLI 合成宿主工程验证，不变更业务状态及统计，不覆盖官方宿主、跨平台验收或长期稳定性。

## 原型证据与产品验收缺口

以下为独立原型或宿主样本的观察。对应的[取证场景](INDEX.md#历史场景)均待使用产品执行。

| 已观察到的行为 | 产品仍须验证 |
|---|---|
| [多根工作区](../90-research/evidence/TR-08.md)中目录与根列表可分别变化 | TEST-04 重开不传覆盖参数，分别核对根列表和实际工具落点 |
| [稳定采集](../90-research/evidence/TR-11.md)仅覆盖已知基版和可控单写入者 | TEST-22 验证无法确认时保留现状，不传播删除 |
| [注入恢复](../90-research/evidence/TR-24.md)可区分已记回执和结果未知 | TEST-13、TEST-34 核对中断后补关联、暂停及确认另建副本 |
| [Desktop 手动首轮](../90-research/evidence/TR-28.md)返回了来源随机串，[多跳样本](../90-research/evidence/TR-29.md)受授权和预算限制 | TEST-12、TEST-16 分开验收 App Server 重启后按 ID 恢复、首轮继承、三端历史及资源 |
| [原生搜索](../90-research/evidence/TR-35.md)可能漏项 | TEST-27 对照已授权归档正文，核对已知缺口 |
| [真实调度](../90-research/evidence/TR-36.md)使用合成命令传回部分完成 | TEST-32、TEST-33 换用正式 CLI，核对退出码、逐项结果、通知与成功时间 |
