# Macaron Session Sync 当前状态

当前处于开发阶段，产品未发布。[单项目 Local](../30-designs/DESIGN.md#开发版-local-路径) 已有[正式配置发布证据](evidence/BKP-01-VERIFICATION.md#25-2026-12-25-la08-双平台复验)。macOS 和 Linux 正式配置支持[独立数据会话](../20-interfaces/INTERFACE.md#local-数据会话-v1)及 CLI 断源查阅，须另获阅读许可。[独立纯文本包续聊](evidence/QRY-01-VERIFICATION.md#第八批独立包续聊复验-2026-12-26)通过三端九组实测。未重建旧回合，[正式 Local M1 验收](evidence/RST-04-VERIFICATION.md#7-2026-12-26-m1-正式验收)已执行 3/6 组（macOS、Linux 自验及 macOS → Linux），Windows 相关三组未执行，整体受阻。[主线整合后的 Mac 专项](evidence/RST-04-VERIFICATION.md#8-2026-12-27-主线整合专项复验)仅补证共用入口。同步与最终九组验收尚未完成。

[本机采集范围](evidence/INDEX.md#本机采集范围核对)限执行宿主受信连接下获准的本机项目。正式 Local CLI 已验证动态全部、固定多选和 Default，见[Mac CLI 第 5 轮](evidence/PRJ-02-VERIFICATION.md#5-2026-12-27-macos-项目批次)。Desktop SSH 挂载与直接跨主机采集暂不支持，附属持久线程另列遗留。CLI 在候选列表和备份前说明范围。归属冲突、漏项不作删除，单侧移动保留旧归属。图形入口待接通。独立调研不计验收，四项需求仍受阻。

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
| Rust Workspace 与 CLI 基础命令 | 已实现 | 通过 | [ENT-02-03 复验](evidence/ENT-02-VERIFICATION.md#4-2026-12-24-f06-集成复验)（`e255004`）覆盖分层帮助、版本、JSON 探测和未知命令 |
| CLI 业务命令及 JSON | 部分实现 | 受阻 | [ENT-02-03 复验](evidence/ENT-02-VERIFICATION.md#4-2026-12-24-f06-集成复验)覆盖 23 个叶命令的解析、互斥、分派与机器错误。[帮助和未发布结果](evidence/ENT-02-VERIFICATION.md#9-2026-12-24-cli-能力与未发布结果)区分仅解析、限定可用和全跳过。[doctor](evidence/MNT-01-VERIFICATION.md#5-2026-12-24-mnt01a-握手复验) 可在未配置时静态检查宿主、当前目录和执行位，输出 12 项人读或 JSON 结果，含未知或失败时退出 1。[B16](evidence/ENT-01-VERIFICATION.md#9-2026-12-24-b16-返修复验) 已接通 Unix 预置单项目 Local 的 `backup --project` 与 `thread read --snapshot`，[LA10](evidence/QRY-01-VERIFICATION.md#20-2026-12-25-la10-终端状态与年份边界) 接通 `snapshot list` 和 `thread list --snapshot`，[LA11](evidence/QRY-03-VERIFICATION.md#22-2026-12-25-la11-引号转义复验) 接通 thread turns 和 thread items，macOS 已接通首次 Local 明文初始化及单根绑定，缺正式采集及其他业务处理器 |
| Sync Core、Codex Provider、Snapshot 与三种存储 | 部分实现 | 受阻 | [Core](../../crates/macaron-core/src/lib.rs) 已有逐项契约、Provider、[按授权项目只读采集](../../crates/macaron-core/src/capture.rs)、[授权历史和文本依赖风险扫描](../../crates/macaron-core/src/risk.rs)、[合成历史图片与工具附件采集](../../crates/macaron-core/src/assets.rs)、[有效轮次图片恢复及暂存读回](../../crates/macaron-core/src/media_restore.rs)、内存及本地条件发布与[合成全量快照引用校验](../../crates/macaron-core/src/objects.rs)。[本机项目设置](../../crates/macaron-core/src/binding.rs)保存确认映射和项目偏好，[组织决策](../../crates/macaron-core/src/preferences_a.rs)分别比较置顶与分组，尚未接入 RPC 和宿主。[发布日志](../../crates/macaron-core/src/journal.rs)可持久化意图和回执，重开后核对原批次，未知或身份不符时暂停。格式 1 保留紧凑 JSON，[格式 2](../../crates/macaron-core/src/segments.rs) 可编解码全量 JSONL 和逐段问答索引，[离线读取](../../crates/macaron-core/src/reader.rs)按授权版本返回记录、工具配对、附件引用与已知缺口，[默认遮盖](../../crates/macaron-core/src/redaction.rs)支持无附件历史和[已核验的图片](../../crates/macaron-core/src/media_a.rs)，含遮盖的副本重开后仅供查询，未做图片 OCR，[版本判定](../../crates/macaron-core/src/versions_a.rs) 区分只读、拒绝和候选。[设备身份](../../crates/macaron-core/src/identity.rs)可持久化、改名并按设备和数据集隔离引用。[历史判定](../../crates/macaron-core/src/lineage.rs)可从可信基版识别严格续写与分叉，证据不足时暂停。[保存前复核](../../crates/macaron-core/src/review_a.rs)已用于[单项目本地快照](../../crates/macaron-core/src/backup.rs)。按可信绑定、授权线程和图片许可在内存暂存，复核后封存设备来源、项目、版本与遮盖回执，以设备引用条件发布。缺原生侧边写入、基版继承、完整覆盖范围、真实宿主采集及其他业务发布入口、云后端及跨设备恢复与续聊证据 |
| 本地存储 | 部分实现 | 受阻 | [本地对象和引用](evidence/BKP-01-VERIFICATION.md#6-2026-12-24-b02-目录链接复验)已在 macOS 验证目录链接别名拒绝、不可变写入、跨进程条件发布和副本独立读回。[B08 Linux 复验](evidence/BKP-01-VERIFICATION.md#11-2026-12-24-b08-元数据遮盖复验)覆盖线程局部校验失败时独立保存、根路径单独变化时复用原版、空轮次、状态与时间变更、转义元数据按 JSON 字节数遮盖、同机副本读回与首发重试，[B16](evidence/BKP-01-VERIFICATION.md#13-2026-12-24-b16-返修复验) 已接通原生 CLI 与合成来源，待验证真实宿主和独立导出 |
| Sync App Server | 部分实现 | 受阻 | [服务模块](../../crates/macaron-app-server/src/lib.rs) 已接入共享版本和本机会话权限检查，提供[宿主退出收尾接口](../../crates/macaron-app-server/src/parent.rs)。[Web 入口](../../crates/macaron-app-server/src/web.rs) 已接入该接口，[ENT-01-03 本机服务](evidence/ENT-01-VERIFICATION.md#7-2026-12-24-k13-本机服务)已验证受限静态资源、会话授权和实例收尾，缺 CLI 调用及正式页面。[临时凭证页](evidence/CFG-02-VERIFICATION.md#3-2026-12-24-k06-主线复验)支持指定目标的一次性授权、合成凭证交付与独立关闭。[业务契约](../20-interfaces/INTERFACE.md#sync-app-server-业务契约)已定义，单项目数据会话 v1 已由 macOS 和 Linux ARM64 独立客户端验证，其余协议待定。[本机配置和绑定](../20-interfaces/INTERFACE.md#本机配置与绑定开发子集)覆盖 4 项需求的部分 RPC 断言，21 项主测均未完整验收 |
| npm 启动器与原生交付 | 部分实现 | 受阻 | [K11 实包复验](evidence/ENT-01-VERIFICATION.md#6-2026-12-24-k11-主线复验)覆盖本机同版程序、参数透传、模拟授权安装和复检，缺真实分发及非 Unix 自启 |
| App 与 Web | 部分实现 | 受阻 | 已有 [pnpm 工作区](../../pnpm-workspace.yaml)、三包测试发现和共享路由及 RPC 客户端。[App 生命周期](../../packages/macaron-app/src/lifecycle.ts)支持末窗停接、写入等待和自有服务回收，缺真实窗口与服务联调。[部署面板](../../packages/macaron-web/src/deploy_panel.ts)可挂载，支持预览、复制和确认后三种导航，缺正式页面和 Electron 接入 |
| Plugin | 部分实现 | 受阻 | [打包清单](../../deploy/plugin/bundle.json)与开发 Skill，缺少业务调用路径，未验收宿主安装、调用或市场分发 |

交付清单为内部配置草案，尚无自动打包或发布流程。

## 逐项需求状态

[LA04](evidence/BND-01-VERIFICATION.md#11-2026-12-25-la04) 在 988ea7a 上补核单项目绑定与范围，[整合 481e836 后复验](evidence/BND-01-VERIFICATION.md#13-2026-12-25-la04-主线整合)。[LA09 离线读取](evidence/QRY-01-VERIFICATION.md#la09-qry-01-02)基于 e647eaf 更新 QRY-01、QRY-04 和 BKP-02，依次合入 875bec1、3534608、988ea7a 后复验，三项状态不变。此前核对基线为 `fa0f3b2`，CLI 工作树差异和验证结果见[入口复验](evidence/ENT-02-VERIFICATION.md#9-2026-12-24-cli-能力与未发布结果)。此前[本地命令构建](evidence/QRY-01-VERIFICATION.md#5-2026-12-24-b16-返修复验)的验证范围仍按原记录判定。按[业务需求](../10-requirements/REQUIREMENTS.md#7-业务需求与验收)的主输出物逐项汇总。表中列出主测层，点击编号可查验收矩阵中的子场景。每行判定依据结合上方[当前能力](#当前能力)中的源码与测试。剩余缺口列出需补证的结果，正反向条件均以矩阵为准。

53 项中，15 项待实现，38 项部分实现。ENT-01 的客户端、启动器、本机服务与 CLI 合计一项。BKP-01 的本地对象与单项目封存合计一项。BKP-02 的引用校验、采集和分段层合计一项。MNT-01 的 Provider 和 doctor 合计一项。SEC-01 扫描与复核合计一项。MED-01 采集与资源读回合计一项。全部 53 项因缺少完整业务路径而受阻。181 个子场景中，180 个纳入首版，MNT-04-03 为迁移储备，不计入首版判定。

### ENT 产品入口与交互

| 需求编号 | 主输出物 | 主测 | 开发状态 | 验收状态 | 判定依据 | 剩余缺口 |
|---|---|---|---|---|---|---|
| [ENT-01](ACCEPTANCE-MATRIX.md#ent-01) | 可用的产品入口 | 入口 | 部分实现 | 受阻 | [LV01 macOS](evidence/ENT-01-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux ARM64 开发复验](evidence/QRY-01-VERIFICATION.md#linux-arm64-2026-12-26)、[原候选 Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[macOS 原生候选包](evidence/ENT-01-VERIFICATION.md#11-2026-12-25-许可提示复验) 独立解包、正式配置及断源选版通过。[B16 返修复验](evidence/ENT-01-VERIFICATION.md#9-2026-12-24-b16-返修复验)伪终端取消明确未发布，退出 1。[ENT-01-01 B16](evidence/ENT-01-VERIFICATION.md#8-2026-12-24-b16-本地命令)原生 CLI 独立备份与查阅，核对成功、部分完成和用法错误。[ENT-01-03 客户端](evidence/ENT-01-VERIFICATION.md#4-2026-12-24-k10-集成复验)通过路由、授权与断连保护，CLI 可解析命令。[ENT-01-02 安装与 ENT-01-03 启动器](evidence/ENT-01-VERIFICATION.md#6-2026-12-24-k11-主线复验)通过模拟渠道与本机实包对照。[ENT-01-03 本机服务](evidence/ENT-01-VERIFICATION.md#7-2026-12-24-k13-本机服务)通过双环回和宿主退出验证 | 接通正式 Skill、恢复同步和正式页面，补双渠道插件实装、四入口独立业务和跨版本升级复检 |
| [ENT-02](ACCEPTANCE-MATRIX.md#ent-02) | 任务结果与退出状态 | CLI | 部分实现 | 受阻 | [第七批普通用户复验](evidence/QRY-01-VERIFICATION.md#第七批普通用户复验-2026-12-26) · [LV01 macOS](evidence/ENT-02-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[macOS 原生候选包](evidence/ENT-02-VERIFICATION.md#39-2026-12-25-许可提示复验) 标准流、确认与退出通过。[跨项目单答复复验](evidence/ENT-02-VERIFICATION.md#37-2026-12-25-跨项目单答复复验) B 取消或暂缓不影响 A。[双答复复验](evidence/ENT-02-VERIFICATION.md#36-2026-12-25-双答复复验) 取消和暂缓返回明确结果与退出码 1。[联合确认与断源复验](evidence/ENT-02-VERIFICATION.md#35-2026-12-25-联合确认与断源复验) 终端确认、JSON 结果和非法参数退出复验通过。[正式配置断源读回](evidence/ENT-02-VERIFICATION.md#34-2026-12-25-正式配置断源读回) ENT-02-03 正常终端和 JSON 整读退出 0，待确认与拒读退出 1，非法 limit=0 和无效 --offline-read 值退出 2。 [ENT-02-03 复验](evidence/ENT-02-VERIFICATION.md#4-2026-12-24-f06-集成复验)（`e255004`）通过入口层验证。非法参数退出 2，合法请求一次分派，错误 JSON 单文档且脱敏。[ENT-02-01 生命周期](evidence/ENT-02-VERIFICATION.md#8-2026-12-24-k10-集成复验)通过受控末窗与宿主中断验证。[CLI 复验](evidence/ENT-02-VERIFICATION.md#9-2026-12-24-cli-能力与未发布结果)覆盖能力提示、全跳过和逐项失败。[LA01](evidence/ENT-02-VERIFICATION.md#12-2026-12-25-la01-acl-复验) 首次配置摘要和明文预览退出 0，六类非法调用退出 2。[LA10](evidence/ENT-02-VERIFICATION.md#20-2026-12-25-la10-终端状态与年份边界) 年份越界且带时间条件时报告缺口并退出 1。空仓库或无命中退出 0，非空仓库缺引用、失效游标或范围内匿名缺口退出 1，范围外不可读成员不影响空页。查询含时间缺口时各页均退出 1，即使本页只有命中。[LA11](evidence/ENT-02-VERIFICATION.md#33-2026-12-25-la11-引号转义复验) 十五组非法参数退出 2，三个读取命令遇残留载荷或版本不符退出 1，合法操作读回退出 0 | 复核正式业务的无命中、部分完成、逐项结果与写入，补齐正式 App 退出及 Skill 交互验证 |
| [ENT-03](ACCEPTANCE-MATRIX.md#ent-03) | 已确认的操作决定 | RPC | 部分实现 | 受阻 | [LV01 macOS](evidence/ENT-03-VERIFICATION.md#lv01-macos-2026-12-25)、[补证](evidence/QRY-01-VERIFICATION.md#lv01-macos-许可与发布锁)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[跨项目单答复复验](evidence/ENT-03-VERIFICATION.md#21-2026-12-25-跨项目单答复复验) B 取消或暂缓不影响 A。[双答复复验](evidence/ENT-03-VERIFICATION.md#20-2026-12-25-双答复复验) 发布取消或暂缓优先，两种顺序共 12 组通过。[联合确认与断源复验](evidence/ENT-03-VERIFICATION.md#19-2026-12-25-联合确认与断源复验) 按终端提示顺序双确认成功。[正式配置断源读回](evidence/ENT-03-VERIFICATION.md#18-2026-12-25-正式配置断源读回) ENT-03-01 仅 mask 完成发布且仍拒读。双确认取得许可，取消、暂缓、无人值守缺确认、过期和撤权后重放均未新增许可。独立许可变更的 published 为 false。 [LA12 目标复验](evidence/ENT-03-VERIFICATION.md#17-2026-12-25-la12-目标复验) 越目标请求未消费原确认。[LA12 ENT-03-01](evidence/ENT-03-VERIFICATION.md#16-2026-12-25-la12) 配置与绑定跨连接答复均拒绝。零时限配置拒绝且目标仍空，绑定暂缓和重放均未额外提交。[ENT-03-01 LA04](evidence/ENT-03-VERIFICATION.md#11-2026-12-25-la04)、[改选失败](evidence/ENT-03-VERIFICATION.md#15-2026-12-25-la04-改选失败)、[候选恢复](evidence/ENT-03-VERIFICATION.md#14-2026-12-25-la04-候选恢复)及[确认失效复验](evidence/ENT-03-VERIFICATION.md#12-2026-12-25-la04-复验)及[离线暂缓](evidence/ENT-03-VERIFICATION.md#13-2026-12-25-la04-离线暂缓) 确认后保存一次，暂缓、目录替换、锁冲突与重复答复均未成功提交。[ENT-03-01 服务授权](evidence/ENT-03-VERIFICATION.md#4-2026-12-24-k10-集成复验)通过派发前检查及拒绝路径保护。[LA07 组合复验](evidence/SEC-01-VERIFICATION.md#13-2026-12-25-la07-组合复验)覆盖候选变化、取消、暂缓及版本复用免确认。[LA02 ENT-03-01](evidence/ENT-03-VERIFICATION.md#8-2026-12-25-la02) 取消、换目录与并发答复不会重复提交。[复验](evidence/ENT-03-VERIFICATION.md#9-2026-12-25-la02-复验) 空目录替换后重新提问，旧答复不写入。[主线整合](evidence/ENT-03-VERIFICATION.md#10-2026-12-25-la02-主线整合) 候选变化重问与遮盖复核分别通过 | 补四入口决定、暂缓、失效选择、Skill 确认与历史分页读回 |

### CFG 配置与凭证

| 需求编号 | 主输出物 | 主测 | 开发状态 | 验收状态 | 判定依据 | 剩余缺口 |
|---|---|---|---|---|---|---|
| [CFG-01](ACCEPTANCE-MATRIX.md#cfg-01) | 已验证的存储配置 | RPC | 部分实现 | 受阻 | [Mac S3](evidence/CFG-01-VERIFICATION.md#s3-隔离服务-2026-12-27) 专用桶及前缀初始化、加入与拒写。[S3 复验](evidence/CFG-01-VERIFICATION.md#s3-探测与正式批次复验-2026-12-27) 首次探测丢响应后查证清理、重新初始化与归属不明拒删。[Mac Git 复验](evidence/CFG-01-VERIFICATION.md#git-批次与匿名探测复验-2026-12-26) 专用空库初始化、加入和拒写。[Local 加入与切换](evidence/CFG-01-VERIFICATION.md#local-加入与切换-2026-12-26)已覆盖 Mac CLI 空目标、已有库和拒绝路径。[CLI 与临时页开发验证](evidence/CFG-02-VERIFICATION.md#5-2026-12-26-整合主线复验)补充 CFG-01-01 合成授权交接。[配置锁竞争复验](evidence/CFG-01-VERIFICATION.md#配置锁竞争复验-2026-12-26)记录两次 Linux CI 失败与隔离对照。[第七批普通用户复验](evidence/QRY-01-VERIFICATION.md#第七批普通用户复验-2026-12-26) · [三端集成复验](evidence/QRY-01-VERIFICATION.md#三端集成复验-2026-12-26) · [Linux 只读挂载与目录权限复验](evidence/CFG-01-VERIFICATION.md#linux-挂载与权限复验-2026-12-26)。[LV01 macOS](evidence/CFG-01-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux ARM64 开发复验](evidence/QRY-01-VERIFICATION.md#linux-arm64-2026-12-26)、[原候选 Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[LA12 目标复验](evidence/CFG-01-VERIFICATION.md#10-2026-12-25-la12-目标复验) 启动目标与已保存目标不一致时拒绝，原配置不变。[LA12 CFG-01-02](evidence/CFG-01-VERIFICATION.md#9-2026-12-25-la12) 空目标经确认初始化，CLI 读回同一数据集。未知目录拒绝，原文件不变。[CFG-01-02](evidence/CFG-01-VERIFICATION.md#2-2026-12-24-f05) 已验证内存空探测、权限与条件发布。[LA01](evidence/CFG-01-VERIFICATION.md#5-2026-12-25-la01-acl-复验) 空目录返回候选，非空、扩展 ACL、仅追加、锁冲突、权限和路径异常拒绝。[LA02 CFG-01-02](evidence/CFG-01-VERIFICATION.md#6-2026-12-25-la02) 确认空目标后建立明文仓库，拒绝覆盖并可重开。[复验](evidence/CFG-01-VERIFICATION.md#7-2026-12-25-la02-复验) 拒绝缺失来源与配置目录的大小写别名。[主线整合](evidence/CFG-01-VERIFICATION.md#8-2026-12-25-la02-主线整合) 初始化与重开通过 | 补 RPC、Git 加密组合、实际远端权限、S3 加密及三端验收 |
| [CFG-02](ACCEPTANCE-MATRIX.md#cfg-02) | 本机凭证交付结果 | RPC | 部分实现 | 受阻 | [Mac S3](evidence/CFG-01-VERIFICATION.md#s3-隔离服务-2026-12-27) 隔离凭证更新、复用、撤销及缺凭证拒绝。[S3 复验](evidence/CFG-01-VERIFICATION.md#s3-探测与正式批次复验-2026-12-27) 隔离凭证交接及缺授权复验。[Mac Git 复验](evidence/CFG-01-VERIFICATION.md#git-批次与匿名探测复验-2026-12-26) 回环 HTTP 验证、匿名探测异常拒绝、撤销及无人值守拒绝。[CFG-02-01～04 服务层](evidence/CFG-02-VERIFICATION.md#3-2026-12-24-k06-主线复验)已验证授权隔离、并发重放拒绝和取消回收。[CLI 与临时页开发验证](evidence/CFG-02-VERIFICATION.md#5-2026-12-26-整合主线复验)覆盖 Mac 合成维护、异常退出及非交互拒绝。[默认绑定独立读回](evidence/CFG-02-VERIFICATION.md#6-2026-12-26-默认绑定独立读回)核对取消、超时与终止后的数据集及设备身份。[加密 Local](evidence/CFG-03-VERIFICATION.md)补验临时页与实际封装校验 | 补系统库、桌面交接、Git 与 S3 系统库绑定及三端验收 |
| [CFG-03](ACCEPTANCE-MATRIX.md#cfg-03) | 可解锁的加密仓库 | Core | 部分实现 | 受阻 | [Mac → Docker Linux 加密包断源及续聊](evidence/SEC-03-VERIFICATION.md#4-2026-12-27-mac-到-linux-加密包) · [Mac 加密包复制、凭证隔离和断源续聊](evidence/SEC-03-VERIFICATION.md#3-2026-12-27-同版及断源补证) · [加密 Local 开发验证](evidence/CFG-03-VERIFICATION.md)覆盖 Mac 断源恢复、改密、自动解锁撤销和损坏拒写。[独审补证](evidence/CFG-03-VERIFICATION.md#3-2026-12-26-独审补证)核对两条路径各自独立绑定、恢复和拒写前后目标线程集合。[整合 #64](evidence/CFG-03-VERIFICATION.md#4-2026-12-26-整合新版回执)复核 v2 回执、唯一关联和交接重试 | 补独立安全评审、三端系统库、物理跨机加密包和存储端撤权 |

### DEV 设备与运行环境

| 需求编号 | 主输出物 | 主测 | 开发状态 | 验收状态 | 判定依据 | 剩余缺口 |
|---|---|---|---|---|---|---|
| [DEV-01](ACCEPTANCE-MATRIX.md#dev-01) | 设备身份与来源记录 | Core | 部分实现 | 受阻 | [Local 加入与切换](evidence/CFG-01-VERIFICATION.md#local-加入与切换-2026-12-26)核对同名、改名及重装 UUID 与原引用。[LV01 macOS](evidence/DEV-01-VERIFICATION.md#lv01-macos-2026-12-25)、[补证](evidence/QRY-01-VERIFICATION.md#lv01-macos-许可与发布锁)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[DEV-01-01 身份层复验](evidence/DEV-01-VERIFICATION.md#3-2026-12-24-f07-主线复验)覆盖并发初始化、改名、来源冻结和引用隔离。[LA02 DEV-01-03](evidence/DEV-01-VERIFICATION.md#4-2026-12-25-la02) 新进程重开 UUID 与独立读取的身份一致。[复验](evidence/DEV-01-VERIFICATION.md#5-2026-12-25-la02-复验) 合入组合复验设备 UUID 稳定。[主线整合](evidence/DEV-01-VERIFICATION.md#6-2026-12-25-la02-主线整合) 独立读取 UUID 一致 | 接入发布与恢复，核验升级、授权、转发与目标基线 |
| [DEV-02](ACCEPTANCE-MATRIX.md#dev-02) | 本机环境与任务时间 | Core | 待实现 | 受阻 | 无按设备记录成功时间或选择本机环境的逻辑 | 核对切换前后的时间、配置及实际执行环境 |

### PRJ 项目与会话归属

| 需求编号 | 主输出物 | 主测 | 开发状态 | 验收状态 | 判定依据 | 剩余缺口 |
|---|---|---|---|---|---|---|
| [PRJ-01](ACCEPTANCE-MATRIX.md#prj-01) | 项目当前版本 | Core | 部分实现 | 受阻 | [LV01 macOS](evidence/PRJ-01-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[零命中复验](evidence/PRJ-01-VERIFICATION.md#4-2026-12-25-la16-零命中复验) PRJ-01-03 已知会话失联时旧版仍可读，未推进基线。[LA16](evidence/PRJ-01-VERIFICATION.md#3-2026-12-25-la16) PRJ-01-03 合成枚举缺少已保存成员时停止发布，目标文件、设备引用和发布日志不变，不产生删除记录。[LA15 PRJ-01-03](evidence/PRJ-01-VERIFICATION.md#2-2026-12-25-la15-文档核对) 仅核对文档。[Mac CLI 第 5 轮](evidence/PRJ-02-VERIFICATION.md#5-2026-12-27-macos-项目批次) PRJ-01-01～03 核对按项目增量、旧批次覆盖和项目失联保留。[第 6 轮](evidence/PRJ-02-VERIFICATION.md#6-2026-12-27-macos-补证)核对 A、B 分轮版本时间与未选目录不变。[第 7 轮](evidence/PRJ-02-VERIFICATION.md#7-2026-12-27-macos-首轮独审返修)验证首批可证未提交时重新确认、结果不明时拒绝重发。[第 8 轮](evidence/PRJ-02-VERIFICATION.md#8-2026-12-27-macos-同版批次整合)核对相邻同版复用与批次覆盖。[第 9 轮](evidence/PRJ-02-VERIFICATION.md#9-2026-12-27-macos-首项目变化复验)核对首项目变化后仅一次有效发布。[第 10 轮](evidence/PRJ-02-VERIFICATION.md#10-2026-12-27-macos-首批失败后固定单选)复验仅 B 发布与旧单项目恢复 | 单条局部版本、跨机同步及三端验收待补 |
| [PRJ-02](ACCEPTANCE-MATRIX.md#prj-02) | Default 会话集合 | Core | 部分实现 | 受阻 | [LV01 macOS](evidence/PRJ-02-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[零命中复验](evidence/PRJ-02-VERIFICATION.md#4-2026-12-25-la16-零命中复验) PRJ-02-01 空归属与错误归属保留冲突原因，不转入 Default。[LA16](evidence/PRJ-02-VERIFICATION.md#3-2026-12-25-la16) PRJ-02-01 同路径下原生项目为空或不符，正文请求为零，未按路径绑定或划入 Default。[LA15 PRJ-02-01](evidence/PRJ-02-VERIFICATION.md#2-2026-12-25-la15-文档核对) 仅核对文档。[Mac CLI 第 5 轮](evidence/PRJ-02-VERIFICATION.md#5-2026-12-27-macos-项目批次) PRJ-02-01～03 已验证明确无归属、同名隔离、按版查询、绑定复用和归档筛选。[第 6 轮](evidence/PRJ-02-VERIFICATION.md#6-2026-12-27-macos-补证)核对混合故障注入、历史路径、重启续写及独立包拒绝。[第 7 轮](evidence/PRJ-02-VERIFICATION.md#7-2026-12-27-macos-首轮独审返修)验证已授权副本归档后仍可读并可撤销。[第 8 轮](evidence/PRJ-02-VERIFICATION.md#8-2026-12-27-macos-同版批次整合)核对 Default 同版原文优先、指定遮盖拒写与新版不回退。[第 9 轮](evidence/PRJ-02-VERIFICATION.md#9-2026-12-27-macos-首项目变化复验)核对 A 失联时仅保存独立无归属项。[第 10 轮](evidence/PRJ-02-VERIFICATION.md#10-2026-12-27-macos-首批失败后固定单选)核对多根与 Default 同批备份及离线许可隔离。[第 11 轮](evidence/PRJ-02-VERIFICATION.md#11-2026-12-27-macos-同设备-default-恢复)核对同设备恢复、唯一目标及源移动后暂停 | 稳定漏扫、跨端映射、归档同步及三端验收待补 |
| [PRJ-03](ACCEPTANCE-MATRIX.md#prj-03) | 唯一的会话归属 | Core | 部分实现 | 受阻 | [LV01 macOS](evidence/PRJ-03-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[分页复验](evidence/PRJ-03-VERIFICATION.md#3-2026-12-25-la05-分页复验) 异常页后无后续请求。[LA05](evidence/PRJ-03-VERIFICATION.md#2-2026-12-25-la05) 线程移出时停止后续正文请求，未推断删除。[Mac CLI 第 5 轮](evidence/PRJ-02-VERIFICATION.md#5-2026-12-27-macos-项目批次) PRJ-03-01～03 已读回单侧暂停、独立更新、双侧一次条件发布和新设备绑定。[第 7 轮](evidence/PRJ-02-VERIFICATION.md#7-2026-12-27-macos-首轮独审返修)补核旧单项目目录中单侧移出保留与独立更新。[第 9 轮](evidence/PRJ-02-VERIFICATION.md#9-2026-12-27-macos-首项目变化复验)复验未发布成员重核与持续暂停。[第 10 轮](evidence/PRJ-02-VERIFICATION.md#10-2026-12-27-macos-首批失败后固定单选)读回多根与 Default 的独立目标归属 | 旧目标改绑、跨端冲突和双向同步待验 |
| [PRJ-04](ACCEPTANCE-MATRIX.md#prj-04) | 本机组织偏好 | RPC | 部分实现 | 受阻 | [PRJ-04-01 Core](evidence/PRJ-04-VERIFICATION.md#8-2026-12-24-b07-风险复核整合)四组合持久化，关闭字段停止比较，重开重新判断分歧 | 补 RPC 省参调用、服务重启和两端宿主展示及写回 |

### BND 项目绑定与路径映射

| 需求编号 | 主输出物 | 主测 | 开发状态 | 验收状态 | 判定依据 | 剩余缺口 |
|---|---|---|---|---|---|---|
| [BND-01](ACCEPTANCE-MATRIX.md#bnd-01) | 已确认的项目关联 | RPC | 部分实现 | 受阻 | [Mac 逐根绑定与续聊](evidence/BND-03-VERIFICATION.md) · [第七批普通用户复验](evidence/QRY-01-VERIFICATION.md#第七批普通用户复验-2026-12-26) · [三端集成复验](evidence/QRY-01-VERIFICATION.md#三端集成复验-2026-12-26) · [LV01 macOS](evidence/BND-01-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux ARM64 开发复验](evidence/QRY-01-VERIFICATION.md#linux-arm64-2026-12-26)、[原候选 Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[LA12 目标复验](evidence/BND-01-VERIFICATION.md#16-2026-12-25-la12-目标复验) 错误目标直接绑定或预览失败后绑定均拒绝，原目标的确认仍可提交。[LA12 BND-01-02](evidence/BND-01-VERIFICATION.md#15-2026-12-25-la12) 两个同名候选按原生 ID 和根区分，CLI 重开仅见第二个项目，设备及数据集不变，仓库文件路径和字节不变。[BND-01-02 LA04](evidence/BND-01-VERIFICATION.md#11-2026-12-25-la04)、[候选恢复](evidence/BND-01-VERIFICATION.md#14-2026-12-25-la04-候选恢复)及[确认失效复验](evidence/BND-01-VERIFICATION.md#12-2026-12-25-la04-复验) 缺目录不创建，重开仅列选中映射，替换来源或根后拒绝复用。[BND-01-03 LA03](evidence/BND-01-VERIFICATION.md#10-2026-12-25-la03-主线整合) 同 Remote 三个同名项目按原生 ID 和根区分，分页与官方列表一致，见[开发版接口](../20-interfaces/INTERFACE.md#macaron-session-sync-调用边界)。[BND-01-01 Core](evidence/BND-01-VERIFICATION.md#8-2026-12-24-b07-风险复核整合)同名候选仅按策略推荐，确认后按项目与来源隔离根映射 | 补 RPC 首次恢复、目录授权、失联挂载和三克隆改名复跑 |
| [BND-02](ACCEPTANCE-MATRIX.md#bnd-02) | 逐根目录映射 | RPC | 部分实现 | 受阻 | [Mac 逐根绑定与续聊](evidence/BND-03-VERIFICATION.md) 覆盖 CLI 重排、逐对改绑、失联拒写、宿主不可核验与独立重开，另验[非首目标根预览](evidence/BND-03-VERIFICATION.md#4-2026-12-27-单来源根与非首目标根) | 补 RPC、三端实挂载及同步基线核对 |
| [BND-03](ACCEPTANCE-MATRIX.md#bnd-03) | 续聊工作目录 | Codex | 部分实现 | 受阻 | [M1 正式验收](evidence/RST-04-VERIFICATION.md#7-2026-12-26-m1-正式验收) 按 ID 核对子目录和缺目录拒写 · [正式 Local 单线程补测](evidence/RST-04-VERIFICATION.md) · 单根映射至已有私有子目录 · [Mac 逐根绑定与续聊](evidence/BND-03-VERIFICATION.md) 核对根、普通子目录和嵌套根、[非首根重开](evidence/BND-03-VERIFICATION.md#4-2026-12-27-单来源根与非首目标根)、工具相对写入、两端归档原路径及[独立包重试](evidence/BND-03-VERIFICATION.md#3-2026-12-27-独立包与本机补证) | 补三端、Desktop 和跨设备业务版本归并 |

### SEL 同步范围与来源选择

| 需求编号 | 主输出物 | 主测 | 开发状态 | 验收状态 | 判定依据 | 剩余缺口 |
|---|---|---|---|---|---|---|
| [SEL-01](ACCEPTANCE-MATRIX.md#sel-01) | 任务项目集合 | RPC | 部分实现 | 受阻 | [LV01 macOS](evidence/SEL-01-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[零命中复验](evidence/SEL-01-VERIFICATION.md#11-2026-12-25-la16-零命中复验) SEL-01-02、SEL-01-04 零命中仅补查已授权 ID 元数据，附属及错误归属未读正文。[LA16](evidence/SEL-01-VERIFICATION.md#10-2026-12-25-la16) SEL-01-02 未受信传输在握手前拒绝，撤权后无会话请求。SEL-01-04 未知和 SSH 形式的未绑定选择均拒绝，附属线程在列表和已知 ID 补查时均被拦截，普通 Fork 仍独立采集。[LA15 SEL-01-02、SEL-01-04](evidence/SEL-01-VERIFICATION.md#9-2026-12-25-la15-文档核对) 仅核对文档。[分页复验](evidence/SEL-01-VERIFICATION.md#8-2026-12-25-la05-分页复验) 异常页后无后续请求。[LA05](evidence/SEL-01-VERIFICATION.md#7-2026-12-25-la05) 只选 A，B 新增会话未计入预览。[SEL-01-04 LA04](evidence/SEL-01-VERIFICATION.md#4-2026-12-25-la04)、[候选恢复](evidence/SEL-01-VERIFICATION.md#6-2026-12-25-la04-候选恢复)及[确认失效复验](evidence/SEL-01-VERIFICATION.md#5-2026-12-25-la04-复验) 错根、多根、未知 ID 和项目混选均拒绝，未选项目不变。[SEL-01-02 LA03](evidence/SEL-01-VERIFICATION.md#3-2026-12-25-la03-主线整合) 新增 C 后 A、B 列表旧游标失效，刷新显示三个候选，交互与无人值守枚举均不写选择。[Mac CLI 第 5 轮](evidence/PRJ-02-VERIFICATION.md#5-2026-12-27-macos-项目批次) SEL-01-01～04 已核对范围提示、固定多选去重、动态新增和旧确认拒绝。[第 6 轮](evidence/PRJ-02-VERIFICATION.md#6-2026-12-27-macos-补证)核对恢复新增 C 后旧确认失效及指定批次范围。[第 7 轮](evidence/PRJ-02-VERIFICATION.md#7-2026-12-27-macos-首轮独审返修)验证首批准备失败后旧确认失效。[第 8 轮](evidence/PRJ-02-VERIFICATION.md#8-2026-12-27-macos-同版批次整合)验证动态全部及固定双选使用同版策略。[第 9 轮](evidence/PRJ-02-VERIFICATION.md#9-2026-12-27-macos-首项目变化复验)核对动态首项目增减后重新确认。[第 10 轮](evidence/PRJ-02-VERIFICATION.md#10-2026-12-27-macos-首批失败后固定单选)验证失败后固定单选及旧确认失效 | RPC 主测、自动化、真实 SSH 对照与三端验收待补 |
| [SEL-02](ACCEPTANCE-MATRIX.md#sel-02) | 单会话可移植副本 | Core | 部分实现 | 受阻 | [Mac 单会话包](evidence/SEL-02-VERIFICATION.md#2-2026-12-27-mac-开发验证) 共享图片裁剪、断源查验、两种导入顺序与关联读回。[部分快照补证](evidence/SEL-02-VERIFICATION.md#3-2026-12-27-部分快照补证) 恢复后单会话 Sync 拒绝，成员、回执和基线不变。[跨入口去重](evidence/SEL-02-VERIFICATION.md#4-2026-12-27-跨入口去重) 同版双向复用，续写后暂停。[整合复验](evidence/SEL-02-VERIFICATION.md#5-2026-12-27-s3-主线整合) 覆盖 S3 回归 | 先早后晚暂停，未安全追加。待三端正式验收及复杂历史 |
| [SEL-03](ACCEPTANCE-MATRIX.md#sel-03) | 已授权来源集合 | RPC | 部分实现 | 受阻 | [Local 加入与切换](evidence/CFG-01-VERIFICATION.md#local-加入与切换-2026-12-26)覆盖 SEL-03-07 的临时元数据读取、失败保留及成功切换，另见[配置锁竞争复验](evidence/CFG-01-VERIFICATION.md#配置锁竞争复验-2026-12-26) | 补授权来源筛选、临时历史读取、凭证及三端验收 |

### BKP 备份与快照

| 需求编号 | 主输出物 | 主测 | 开发状态 | 验收状态 | 判定依据 | 剩余缺口 |
|---|---|---|---|---|---|---|
| [BKP-01](ACCEPTANCE-MATRIX.md#bkp-01) | 独立可读的备份版本 | Core | 部分实现 | 受阻 | [Mac 单会话包](evidence/SEL-02-VERIFICATION.md#2-2026-12-27-mac-开发验证) · [Mac S3](evidence/CFG-01-VERIFICATION.md#s3-隔离服务-2026-12-27) 断源按版恢复、重启后上下文核对。[S3 复验](evidence/CFG-01-VERIFICATION.md#s3-探测与正式批次复验-2026-12-27) 候选恢复拒绝及胜者两版断源恢复。[M1 正式验收](evidence/RST-04-VERIFICATION.md#7-2026-12-26-m1-正式验收) 两端独立发布和断源选读两版 · [Mac Git 复验](evidence/CFG-01-VERIFICATION.md#git-批次与匿名探测复验-2026-12-26) 两版独立恢复及重启续聊。[原始条目和旧版重放复验](evidence/RST-04-VERIFICATION.md#5-2026-12-26-原始条目和旧版重放复验) · [正式 Local 单线程补测](evidence/RST-04-VERIFICATION.md) · [macOS 开发复验](evidence/BKP-02-VERIFICATION.md#30-2026-12-26-有效历史) 改名和追加复用旧段。[第七批普通用户复验](evidence/QRY-01-VERIFICATION.md#第七批普通用户复验-2026-12-26) · [三端集成复验](evidence/QRY-01-VERIFICATION.md#三端集成复验-2026-12-26) · [LV01 macOS](evidence/BKP-01-VERIFICATION.md#lv01-macos-2026-12-25)、[补证](evidence/QRY-01-VERIFICATION.md#lv01-macos-许可与发布锁)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[续页范围复验](evidence/BKP-01-VERIFICATION.md#33-2026-12-25-续页范围复验)、[许可隔离复验](evidence/BKP-01-VERIFICATION.md#32-2026-12-25-rpc-许可隔离)、[数据 RPC v1](evidence/BKP-01-VERIFICATION.md#31-2026-12-25-local-rpc-v1) 正式绑定单项目，两版断源独立读回，无变化重试不改目标。[联合确认与断源复验](evidence/BKP-01-VERIFICATION.md#30-2026-12-25-联合确认与断源复验) 新进程两版读回与目标不变复验通过。[正式配置断源读回](evidence/BKP-01-VERIFICATION.md#29-2026-12-25-正式配置断源读回) BKP-01-01 同名 A、B 两个非空项目仅绑定 A。两次发布的快照 ID 不同，关闭来源后新进程每版仅列出 A 的一条会话。 [零命中复验](evidence/BKP-01-VERIFICATION.md#28-2026-12-25-la16-零命中复验) BKP-01-01 预置项目双列表为零，终端和 JSON 均拒绝发布。[LA16](evidence/BKP-01-VERIFICATION.md#27-2026-12-25-la16) BKP-01-01 官方空项目未发布，非空两版独立 Core 读回。[LA15 BKP-01-01](evidence/BKP-01-VERIFICATION.md#26-2026-12-25-la15-文档核对) 仅核对文档。[LA08 双平台 CLI 复验](evidence/BKP-01-VERIFICATION.md#25-2026-12-25-la08-双平台复验)、[Linux eced720 历史轮次](evidence/BKP-01-VERIFICATION.md#21-2026-12-25-la08-linux-列表整合) 首发、两版及无变化复用。 [B16 返修复验](evidence/BKP-01-VERIFICATION.md#13-2026-12-24-b16-返修复验)取消后仓库文件及设备引用不变。[全跳过保护](evidence/BKP-01-VERIFICATION.md#14-2026-12-24-cli-全跳过保护)确认旧版不变、不返回新快照 ID。[BKP-01-01 B16](evidence/BKP-01-VERIFICATION.md#12-2026-12-24-b16-本地命令)单项目两版独立发布、重复不写、部分完成与离线读回。[BKP-01-01 元数据遮盖复验](evidence/BKP-01-VERIFICATION.md#11-2026-12-24-b08-元数据遮盖复验)通过 Linux 合成双线程局部失败隔离、全跳过、缺口重试、项目拒绝、根路径变化复用、历史路径原样读回、空轮次追加、仅状态或时间变化、转义元数据按 JSON 字节数遮盖、两版离线副本读回、四版轮次独立读回、图片与摘要核对、部分成功、首发重试及条件发布保护 | S3 待补三端正式组合。 Git 路径待补 Linux 官方宿主。Local 路径补 Windows 三组及独立断网设备选读，补 BKP-01-02 三端增量导出与恢复 |
| [BKP-02](ACCEPTANCE-MATRIX.md#bkp-02) | 备份完整性结论 | Core | 部分实现 | 受阻 | [Git 发布整合](evidence/MED-01-VERIFICATION.md#15-2026-12-27-git-发布整合) · [Mac 正式 Local 媒体](evidence/MED-01-VERIFICATION.md#10-2026-12-26-local-媒体往返)及[加密与锁定复验](evidence/MED-01-VERIFICATION.md#11-2026-12-26-加密整合)，断源复核两条有效历史和共享图片，损坏拒写。 [存储配置整合复验](evidence/BKP-02-VERIFICATION.md#32-2026-12-26-存储配置整合)通过。[macOS 开发复验](evidence/BKP-02-VERIFICATION.md#30-2026-12-26-有效历史) Fork、回退与压缩标记断源读回，损坏拒读。[压缩归档样本](evidence/BKP-02-VERIFICATION.md#31-2026-12-26-压缩归档样本)经测试端解压后，Core 重建字节和重复图片位置相符。未验证产品直接导入压缩包。[LV01 macOS](evidence/BKP-02-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[联合确认与断源复验](evidence/BKP-02-VERIFICATION.md#29-2026-12-25-联合确认与断源复验) 配置冲突和必需段损坏拒绝复验通过。[正式配置断源读回](evidence/BKP-02-VERIFICATION.md#28-2026-12-25-正式配置断源读回) BKP-02-01 相同内容替换目标目录，列表和正文均被拒绝。保存必需段并替换为截短副本，两入口均拒绝，无部分数据。还原后可读，目标文件和引用逐字节一致。 [LA08 双平台 CLI 复验](evidence/BKP-02-VERIFICATION.md#27-2026-12-25-la08-双平台复验)、[Linux eced720 历史轮次](evidence/BKP-02-VERIFICATION.md#23-2026-12-25-la08-linux-列表整合) 必需段损坏拒绝。 [分页复验](evidence/BKP-02-VERIFICATION.md#16-2026-12-25-la05-分页复验) 异常页后无后续请求。[LA05](evidence/BKP-02-VERIFICATION.md#15-2026-12-25-la05) 官方活动和归档各核对一轮，缺页拒绝。[LA09](evidence/QRY-01-VERIFICATION.md#la09-bkp-02-01) 验证断网索引降级、必需段与附件损坏拒读。[目录复验](evidence/QRY-01-VERIFICATION.md#8-2026-12-25-la09-目录读取复验)仍逐版校验内容。[BKP-02-01 空附件复验](evidence/BKP-02-VERIFICATION.md#5-2026-12-24-f03-空附件复验)（`7e66f0d`）仅 Core 引用层通过。合法空附件通过，测试调用方按报告阻止八组损坏样本推进，仅缺 Message Index 时保留原文可读性。[BKP-02-02 采集复验](evidence/BKP-02-VERIFICATION.md#7-2026-12-24-b01-主线复验)覆盖合成活动、归档、已知零轮与分页缺口。[BKP-02-01 分段复验](evidence/BKP-02-VERIFICATION.md#10-2026-12-24-b03-主线复验)验证有序重建、必需依赖阻断与问答索引降级。[Linux Core 预览](evidence/BKP-02-VERIFICATION.md#11-2026-12-25-la06-内嵌媒体预览)8 处引用去重为 3 份内容，独立摘要一致。[索引完好时独立缺段与截断均拒读](evidence/BKP-02-VERIFICATION.md#12-2026-12-25-la09-必需段独立故障)。[整合后索引降级与必需段拒读通过](evidence/BKP-02-VERIFICATION.md#13-2026-12-25-la09-读取整合复验)。[四组索引与必需段故障复验通过](evidence/BKP-02-VERIFICATION.md#14-2026-12-25-la09-配置整合) | 补三端官方宿主、真实工具及压缩还原和跨端继承位置 |

### RST 恢复与增量引入

| 需求编号 | 主输出物 | 主测 | 开发状态 | 验收状态 | 判定依据 | 剩余缺口 |
|---|---|---|---|---|---|---|
| [RST-01](ACCEPTANCE-MATRIX.md#rst-01) | 恢复计划 | RPC | 部分实现 | 受阻 | [M1 正式验收](evidence/RST-04-VERIFICATION.md#7-2026-12-26-m1-正式验收) 最新及指定版、默认与显式副本、异库拒写 · [混合项目复验](evidence/MED-01-VERIFICATION.md#13-2026-12-26-项目恢复整合) · [加密整合复验](evidence/RST-01-VERIFICATION.md#5-2026-12-26-加密-local-整合复验) · [新版回执](evidence/RST-01-VERIFICATION.md#4-2026-12-26-项目与新版回执整合复验) · 重新确认后同目录复用。 [Mac 项目恢复](evidence/RST-01-VERIFICATION.md#2-2026-12-26-mac-开发轮次) · 同源、固定版本及确认失效。 [正式 Local 单线程补测](evidence/RST-04-VERIFICATION.md) · 固定版本预览和确认，未覆盖 RPC | 比较目标计划、来源版本和实际引入范围 |
| [RST-02](ACCEPTANCE-MATRIX.md#rst-02) | 目标项目与会话集合 | Core | 部分实现 | 受阻 | [M1 正式验收](evidence/RST-04-VERIFICATION.md#7-2026-12-26-m1-正式验收) 缺目录后补缺、保留 21 条新增和分歧项 · [加密整合复验](evidence/RST-01-VERIFICATION.md#5-2026-12-26-加密-local-整合复验) · [新版回执](evidence/RST-01-VERIFICATION.md#4-2026-12-26-项目与新版回执整合复验) · 续写项冻结，其余 99 条关联通过。 [目标端四次读回](evidence/RST-01-VERIFICATION.md#3-2026-12-26-来源授权和目标状态复验) · 基线引用均不存在，未验已有基线和 Sync。 [Mac 项目恢复](evidence/RST-01-VERIFICATION.md#2-2026-12-26-mac-开发轮次) · 百条补一，保留新增和分歧，缺分叉收纳。 [正式 Local 单线程补测](evidence/RST-04-VERIFICATION.md) · 同版本专属线程复用，缺通用增量引入 | 核对换机前后成员、时间、重复执行和后续同步 |
| [RST-03](ACCEPTANCE-MATRIX.md#rst-03) | 归档增量与重试 | Core | 部分实现 | 受阻 | [M1 正式验收](evidence/RST-04-VERIFICATION.md#7-2026-12-26-m1-正式验收) 关联前断开，重启只补关联 · [来源推进后单项续办](evidence/RST-03-VERIFICATION.md#3-2026-12-26-来源推进复验) · [正式 Local 单线程补测](evidence/RST-04-VERIFICATION.md) · [冻结后仍可撤销阅读](evidence/RST-04-VERIFICATION.md#3-2026-12-26-阅读权限复验)，缺分叉处置 | 复查旧线程、目标映射和新增版本 |
| [RST-04](ACCEPTANCE-MATRIX.md#rst-04) | 跨端上下文续聊 | Codex | 部分实现 | 受阻 | [M1 正式验收](evidence/RST-04-VERIFICATION.md#7-2026-12-26-m1-正式验收) 唯一归属、回环上下文、重启后新增轮读回 · [来源推进后单项续办](evidence/RST-03-VERIFICATION.md#3-2026-12-26-来源推进复验) · [PR 62 返修复验](evidence/RST-04-VERIFICATION.md#6-2026-12-26-pr-62-返修复验) · [加入与切换复验](evidence/RST-04-VERIFICATION.md#4-2026-12-26-加入与切换复验) · [正式 Local 单线程补测](evidence/RST-04-VERIFICATION.md) · Mac 独立宿主重启后续聊，缺 Desktop 与跨平台验证 | 分别核对归档、定位、重启后上下文和三端续写 |
| [RST-05](ACCEPTANCE-MATRIX.md#rst-05) | 逐项恢复资格 | RPC | 部分实现 | 受阻 | [M1 正式验收](evidence/RST-04-VERIFICATION.md#7-2026-12-26-m1-正式验收) 缺对象独立补齐，删除限受控计划 · [加密整合复验](evidence/RST-01-VERIFICATION.md#5-2026-12-26-加密-local-整合复验) · [新版回执](evidence/RST-01-VERIFICATION.md#4-2026-12-26-项目与新版回执整合复验) · 交接标记损坏暂停。 [受控来源限制](evidence/RST-01-VERIFICATION.md#3-2026-12-26-来源授权和目标状态复验) · 越权项停写，独立项成功，缺正式成员权限配置。 [Mac 项目恢复](evidence/RST-01-VERIFICATION.md#2-2026-12-26-mac-开发轮次) · 混合项非零，删除仅受控判断，缺正式删除和 RPC | 核对跳过原因、已有数据、有效后继及重连结果 |

### SYN 双向同步与冲突处理

| 需求编号 | 主输出物 | 主测 | 开发状态 | 验收状态 | 判定依据 | 剩余缺口 |
|---|---|---|---|---|---|---|
| [SYN-01](ACCEPTANCE-MATRIX.md#syn-01) | 首次协调基线 | Core | 待实现 | 受阻 | 无首次协调和共同版本记录 | 核对首次结果、第二次差异与删除资格 |
| [SYN-02](ACCEPTANCE-MATRIX.md#syn-02) | 双方协调结果 | Core | 待实现 | 受阻 | 无双方差异计算和条件发布 | 交换执行顺序并核对两端最终版本和重试结果 |
| [SYN-03](ACCEPTANCE-MATRIX.md#syn-03) | 多来源候选集合 | RPC | 待实现 | 受阻 | 无多来源汇总、去重和主版本选择 | 改变来源顺序后核对候选、来源和选择次数 |
| [SYN-04](ACCEPTANCE-MATRIX.md#syn-04) | 主会话与侧边历史 | Codex | 部分实现 | 受阻 | [SYN-04-05 领域复验](evidence/SYN-04-VERIFICATION.md#4-2026-12-24-b13-主线复验)覆盖严格前缀、分叉双保留及证据不足暂停 | 接入双端原生写入，重启后核对主会话续聊、侧边版本、协调记录和重复同步 |

### DEL 删除与回收站

| 需求编号 | 主输出物 | 主测 | 开发状态 | 验收状态 | 判定依据 | 剩余缺口 |
|---|---|---|---|---|---|---|
| [DEL-01](ACCEPTANCE-MATRIX.md#del-01) | 生效的删除记录 | Core | 待实现 | 受阻 | 无删除修订发布和版本保护 | 核对授权、基线、保护、重试和保留的线程 |
| [DEL-02](ACCEPTANCE-MATRIX.md#del-02) | 重连后的有效版本 | Core | 待实现 | 受阻 | 无重连时删除与严格续写的判定 | 重连并重复同步，核对有效版本和各设备保护时间 |
| [DEL-03](ACCEPTANCE-MATRIX.md#del-03) | 删除冲突决定 | RPC | 待实现 | 受阻 | 无修改与删除冲突的确认路径 | 双向核对选择结果、待处理状态与未变基线 |
| [DEL-04](ACCEPTANCE-MATRIX.md#del-04) | 设备独立的保护副本 | Core | 待实现 | 受阻 | 无设备独立保护副本及起算记录 | 对照首次成功时间、保护引用和重试结果 |
| [DEL-05](ACCEPTANCE-MATRIX.md#del-05) | 保护清理结果 | Core | 待实现 | 受阻 | 无保护到期和成功保存后的清理 | 核对保护状态及旧版仍无法复活已删除会话 |

### QRY 归档与历史查询

| 需求编号 | 主输出物 | 主测 | 开发状态 | 验收状态 | 判定依据 | 剩余缺口 |
|---|---|---|---|---|---|---|
| [QRY-01](ACCEPTANCE-MATRIX.md#qry-01) | 离线归档项目 | RPC | 部分实现 | 受阻 | [第七批普通用户复验](evidence/QRY-01-VERIFICATION.md#第七批普通用户复验-2026-12-26) · [三端集成复验](evidence/QRY-01-VERIFICATION.md#三端集成复验-2026-12-26) · [LV01 macOS](evidence/QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)、[补证](evidence/QRY-01-VERIFICATION.md#lv01-macos-反例与未测范围)，[Linux ARM64 开发复验](evidence/QRY-01-VERIFICATION.md#linux-arm64-2026-12-26)、[原候选 Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[续页范围复验](evidence/QRY-01-VERIFICATION.md#38-2026-12-25-续页范围复验)、[许可隔离复验](evidence/QRY-01-VERIFICATION.md#37-2026-12-25-rpc-许可隔离)、[数据 RPC v1](evidence/QRY-01-VERIFICATION.md#36-2026-12-25-local-rpc-v1) 断源列出两版，每版仅含授权会话，正文和图片摘要与样本一致。[联合确认与断源复验](evidence/QRY-01-VERIFICATION.md#35-2026-12-25-联合确认与断源复验) 独立观测宿主启动和请求增量均为 0。[正式配置断源读回](evidence/QRY-01-VERIFICATION.md#34-2026-12-25-正式配置断源读回) QRY-01-02 终端与 JSON 按列表返回值断源读回旧版、新版、旧版。两版分别 1、2 轮，核对回答次数、问句标记、工具配对与结果、附件摘要和遮盖。 [LA09](evidence/QRY-01-VERIFICATION.md#la09-qry-01-02) Linux 断网断源读回两版标题、轮次、工具配对与附件引用。[终端复验](evidence/QRY-01-VERIFICATION.md#7-2026-12-25-la09-终端回答复验)逐版独立核对回答正文。[终端字段复验](evidence/QRY-01-VERIFICATION.md#9-2026-12-25-la09-终端字段复验)核对轮次、配对、操作结果及附件位置和摘要。[目录复验](evidence/QRY-01-VERIFICATION.md#8-2026-12-25-la09-目录读取复验)列举 1 至 5 版均只读一次完整目录。[B16 返修复验](evidence/QRY-01-VERIFICATION.md#5-2026-12-24-b16-返修复验)派生索引缺失时提示降级，必需段缺失和越权均拒绝。[QRY-01-02 B16](evidence/QRY-01-VERIFICATION.md#4-2026-12-24-b16-本地命令)断源重开独立终端和 JSON 选读两版对话、操作与附件引用。[QRY-01-02 Core 补证](evidence/QRY-01-VERIFICATION.md#3-2026-12-24-b09-身份复验)通过 Local 两版重开、配对及身份冲突、降级和拒绝测试。[主线两版复验](evidence/QRY-01-VERIFICATION.md#10-2026-12-25-la09-主线复验)。[入口整合后两版读回通过](evidence/QRY-01-VERIFICATION.md#11-2026-12-25-la09-入口整合复验)。[旧配置断源读回两版通过](evidence/QRY-01-VERIFICATION.md#12-2026-12-25-la09-配置整合)。[LA10](evidence/QRY-01-VERIFICATION.md#20-2026-12-25-la10-终端状态与年份边界) 终端显示设备、遮盖状态和完整性未知。断源后仅用列表逐项打开两版，旧清单可读，未改内容复用原版。快照列表校验目录与清单后跳过时间范围外的快照正文。[LA11](evidence/QRY-01-VERIFICATION.md#33-2026-12-25-la11-引号转义复验) 断源读回四类命令操作、问答和图片引用，路径元数据不展示，说明文字可读，不透明媒体和参数含空白的载荷拒读，覆盖引号内转义空白 | 补加密解锁、默认跳过和显式恢复 |
| [QRY-02](ACCEPTANCE-MATRIX.md#qry-02) | 历史命中集合 | RPC | 待实现 | 受阻 | 无授权正文索引和覆盖范围报告 | 核对命中位置、时间边界与不同入口结果 |
| [QRY-03](ACCEPTANCE-MATRIX.md#qry-03) | 固定版本的历史页 | RPC | 部分实现 | 受阻 | [LV01 macOS](evidence/QRY-03-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux ARM64 开发复验](evidence/QRY-01-VERIFICATION.md#linux-arm64-2026-12-26)、[原候选 Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[续页范围复验](evidence/QRY-03-VERIFICATION.md#27-2026-12-25-续页范围复验)、[许可隔离复验](evidence/QRY-03-VERIFICATION.md#26-2026-12-25-rpc-许可隔离)、[数据 RPC v1](evidence/QRY-03-VERIFICATION.md#25-2026-12-25-local-rpc-v1) 发布新版后原游标仍定位旧版，断源逐页对照 CLI，未执行历史命令。[联合确认与断源复验](evidence/QRY-03-VERIFICATION.md#24-2026-12-25-联合确认与断源复验) 绝对路径命令探针已做阳性对照，拼页与整读均未执行。[正式配置断源读回](evidence/QRY-03-VERIFICATION.md#23-2026-12-25-正式配置断源读回) QRY-03-01 旧版首条超过 4096 字节，首段标记截断。页间发布第二版，再用原游标续读，拼接结果等于旧版整读的逐项 JSON，无新版标记。历史命令标记未生成文件。 [LA10](evidence/QRY-03-VERIFICATION.md#9-2026-12-25-la10-终端状态与年份边界) 越界时间排在有效时间之后，筛选时列为缺口。命中和时间缺口共用每页限额，缺口排在命中后。会话按更新时间倒序，同时间按 ID 升序，发布新版后原页顺序不变，逐项读回固定版本，换版或收窄许可后拒绝续页。[LA11](evidence/QRY-03-VERIFICATION.md#22-2026-12-25-la11-引号转义复验) 发布新版后按原版拼页，顺序和字节范围一致，指令未执行，跨块转义空白未绕过检查 | 补跨来源聚合和选主前后对照 |
| [QRY-04](ACCEPTANCE-MATRIX.md#qry-04) | 获准返回的历史内容 | RPC | 部分实现 | 受阻 | [QRY-04-02 加密 Local](evidence/CFG-03-VERIFICATION.md)锁定后旧句柄、附件、续页拒读，冻结可撤销本机许可。[LV01 macOS](evidence/QRY-04-VERIFICATION.md#lv01-macos-2026-12-25)、[补证](evidence/QRY-01-VERIFICATION.md#lv01-macos-许可与发布锁)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[续页范围复验](evidence/QRY-04-VERIFICATION.md#14-2026-12-25-续页范围复验)、[许可隔离复验](evidence/QRY-04-VERIFICATION.md#13-2026-12-25-rpc-许可隔离)、[数据 RPC v1](evidence/QRY-04-VERIFICATION.md#12-2026-12-25-local-rpc-v1) 配置令牌、跨项目、撤权及重新授权后的旧游标均拒绝。[跨项目单答复复验](evidence/QRY-04-VERIFICATION.md#11-2026-12-25-跨项目单答复复验) B 取消或暂缓不影响 A。[双答复复验](evidence/QRY-04-VERIFICATION.md#10-2026-12-25-双答复复验) 旧答复重放未取得许可，列表拒读。[联合确认与断源复验](evidence/QRY-04-VERIFICATION.md#9-2026-12-25-联合确认与断源复验) 撤权和旧游标拒绝复验通过。[正式配置断源读回](evidence/QRY-04-VERIFICATION.md#8-2026-12-25-正式配置断源读回) QRY-04-01 跨项目 Thread、项目过滤、原始附件、设备字段不符、配置冲突及许可权限过宽均拒读。跨进程撤权后列表、正文和续页拒绝，重新授权后正文恢复，旧列表及内容游标仍拒绝。拒绝响应无 data、results。 [LA12 目标复验](evidence/QRY-04-VERIFICATION.md#7-2026-12-25-la12-目标复验) 逐帧授权与方法拒绝复验通过。[LA12 QRY-04-01](evidence/QRY-04-VERIFICATION.md#6-2026-12-25-la12) 错误令牌请求列表无响应数据。握手后改令牌、Host 或 Origin 均断开，历史方法和原文参数拒绝，授权列表未返回合成元数据标记。[LA09](evidence/QRY-04-VERIFICATION.md#2-2026-12-25-la09) 单项目 Local 拒绝跨项目 ID，撤权后目录、旧句柄、附件和续页均拒绝。[列举中撤权或发布引用变化](evidence/QRY-01-VERIFICATION.md#8-2026-12-25-la09-目录读取复验)均拒绝返回。[主线撤权复验](evidence/QRY-04-VERIFICATION.md#3-2026-12-25-la09-主线复验)。[无附件线程单独撤权后拒读，另一线程仍可读](evidence/QRY-04-VERIFICATION.md#4-2026-12-25-la09-独立撤销线程授权)。[新旧配置并存时拒读旧快照](evidence/QRY-04-VERIFICATION.md#5-2026-12-25-la09-配置隔离) | 补独立模型授权和模型实际输入检查 |

### MED 媒体与附件

| 需求编号 | 主输出物 | 主测 | 开发状态 | 验收状态 | 判定依据 | 剩余缺口 |
|---|---|---|---|---|---|---|
| [MED-01](ACCEPTANCE-MATRIX.md#med-01) | 备份中的关联资源 | Core | 部分实现 | 受阻 | [Git 发布整合](evidence/MED-01-VERIFICATION.md#15-2026-12-27-git-发布整合) · [旧快照兼容复验](evidence/MED-01-VERIFICATION.md#14-2026-12-26-旧快照兼容) · [Mac 正式 Local 媒体](evidence/MED-01-VERIFICATION.md#10-2026-12-26-local-媒体往返)及[加密与锁定复验](evidence/MED-01-VERIFICATION.md#11-2026-12-26-加密整合)，外置、内嵌、缺失、拒权及损坏对照，预览和发布均支持[跨轮定位](evidence/MED-01-VERIFICATION.md#12-2026-12-26-跨轮定位)，生成图和工具附件为 Core 合成。 [LV01 macOS](evidence/MED-01-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[MED-01-01～03 资源读回](evidence/MED-01-VERIFICATION.md#7-2026-12-24-med01a-查询整合复验)覆盖离线按位置读图、逐引用缺口、确认缺失的 404 标记与遮盖副本重开。[Linux Core 预览](evidence/MED-01-VERIFICATION.md#8-2026-12-25-la06-内嵌媒体预览)5 处图片与 3 处工具附件归属、8 处缺口及非法引用拒绝。[LA07 组合复验](evidence/SEC-01-VERIFICATION.md#13-2026-12-25-la07-组合复验)覆盖内嵌及外置图片越权排除与换图失效 | 补真实工具与生成图、压缩协议及跨端发布读取 |
| [MED-02](ACCEPTANCE-MATRIX.md#med-02) | 会话中的可用附件 | Codex | 部分实现 | 受阻 | [Git 发布整合](evidence/MED-01-VERIFICATION.md#15-2026-12-27-git-发布整合) · [旧快照兼容复验](evidence/MED-01-VERIFICATION.md#14-2026-12-26-旧快照兼容) · [混合项目复验](evidence/MED-01-VERIFICATION.md#13-2026-12-26-项目恢复整合) · [Mac 正式 Local 媒体](evidence/MED-01-VERIFICATION.md#10-2026-12-26-local-媒体往返)及[加密与锁定复验](evidence/MED-01-VERIFICATION.md#11-2026-12-26-加密整合)，Fork、Revert 后断源恢复，重启回环核对图片及 404 顺序与内容。 [MED-02-01 K07](evidence/MED-02-VERIFICATION.md#5-2026-12-24-k07-历史判定整合复验) 通过合成有效轮次映射、已标记 404 原位恢复及模拟目标重开核验 | 补真实模型、工具和压缩转换、连续换机与同步回传 |

### SEC 敏感信息与数据保护

| 需求编号 | 主输出物 | 主测 | 开发状态 | 验收状态 | 判定依据 | 剩余缺口 |
|---|---|---|---|---|---|---|
| [SEC-01](ACCEPTANCE-MATRIX.md#sec-01) | 敏感风险摘要 | RPC | 部分实现 | 受阻 | [Mac 内容和输出路径变更拒写](evidence/SEC-03-VERIFICATION.md#2-2026-12-27-mac-开发验证) · [macOS 开发复验](evidence/BKP-02-VERIFICATION.md#30-2026-12-26-有效历史) 合成风险计数、取消、授权失效与跳过隔离。[LV01 macOS](evidence/SEC-01-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[SEC-01-01 扫描层复验](evidence/SEC-01-VERIFICATION.md#3-2026-12-24-b05-主线复验)覆盖分类计数、展示权限与未检查范围。[SEC-01-01、02 公开接口复验](evidence/SEC-01-VERIFICATION.md#10-2026-12-24-sec01a-遮盖规则整合复验)覆盖两类目标的模拟取消、重复标识拒绝、授权失效、依赖跳过与独立项继续。[LA07 组合复验](evidence/SEC-01-VERIFICATION.md#13-2026-12-25-la07-组合复验)覆盖风险摘要、独立项继续及旧答复失效 | 待补三端 Backup、独立导出及 Sync 的明文与加密写入、确认失效、取消和失败保护，核对提示、日志与 Skill 输出 |
| [SEC-02](ACCEPTANCE-MATRIX.md#sec-02) | 仅供查询的遮盖副本 | Core | 部分实现 | 受阻 | [Mac 压缩分支及真实继承遮盖包](evidence/SEC-03-VERIFICATION.md#3-2026-12-27-同版及断源补证) · [Mac 双格式原始字节及遮盖包拒写](evidence/SEC-03-VERIFICATION.md#2-2026-12-27-mac-开发验证) · [Mac 单会话包](evidence/SEL-02-VERIFICATION.md#2-2026-12-27-mac-开发验证) · [macOS 开发复验](evidence/BKP-02-VERIFICATION.md#30-2026-12-26-有效历史) 原始条目的 3、6、6 字节遮盖。[LV01 macOS](evidence/SEC-02-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[LA08 双平台 CLI 复验](evidence/SEC-02-VERIFICATION.md#23-2026-12-25-la08-双平台复验)、[Linux eced720 历史轮次](evidence/SEC-02-VERIFICATION.md#19-2026-12-25-la08-linux-列表整合) 遮盖副本仅供查询。 [SEC-02-01、03 发布日志整合复验](evidence/SEC-02-VERIFICATION.md#9-2026-12-24-b06-发布日志整合复验)覆盖默认等字节遮盖、跨片及越界重叠跳过、独立读回、查询降级及模拟恢复拒绝。[LA07 组合复验](evidence/SEC-01-VERIFICATION.md#13-2026-12-25-la07-组合复验)覆盖复用版本用途、正文、消息索引、命令输出与 JSON 转义字节对照 | Linux 官方宿主未验。[Local CLI](evidence/ENT-01-VERIFICATION.md#8-2026-12-24-b16-本地命令)已验证遮盖计数和仅查询提示。待补三端独立包、加密存储、历史分支及继承和项目级 Sync |
| [SEC-03](ACCEPTANCE-MATRIX.md#sec-03) | 已授权的原文版本 | Core | 部分实现 | 受阻 | [冻结版双端专项 14/16，原文后遮盖默认失败](evidence/SEC-03-VERIFICATION.md#冻结版失败与修正范围) · [8ecf488 Mac 开发双顺序恢复与实际续聊](evidence/SEC-03-VERIFICATION.md#3-2026-12-27-同版及断源补证) · [Mac 同版两序复用及模型风险拒写](evidence/SEC-03-VERIFICATION.md#2-2026-12-27-mac-开发验证) · [M1 正式验收](evidence/RST-04-VERIFICATION.md#7-2026-12-26-m1-正式验收) 相同业务版本两种发布顺序，风险原文可读但拒写模型 · [加密整合复验](evidence/RST-01-VERIFICATION.md#5-2026-12-26-加密-local-整合复验) · [新版回执](evidence/RST-01-VERIFICATION.md#4-2026-12-26-项目与新版回执整合复验) · 遮盖与独立项分开处理。 [Mac 项目恢复](evidence/RST-01-VERIFICATION.md#2-2026-12-26-mac-开发轮次) · 新版遮盖不取旧原文。 [正式 Local 单线程补测](evidence/RST-04-VERIFICATION.md) · [原文与默认项目许可隔离](evidence/RST-04-VERIFICATION.md#3-2026-12-26-阅读权限复验)，CLI 和数据 RPC 补证 | 补三端正式同版恢复、Windows 三组及 Sync、Skill |

### REL 可靠性与兼容性

| 需求编号 | 主输出物 | 主测 | 开发状态 | 验收状态 | 判定依据 | 剩余缺口 |
|---|---|---|---|---|---|---|
| [REL-01](ACCEPTANCE-MATRIX.md#rel-01) | 操作完成结论 | RPC | 部分实现 | 受阻 | [LV01 macOS](evidence/REL-01-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[续页范围复验](evidence/REL-01-VERIFICATION.md#17-2026-12-25-续页范围复验)、[许可隔离复验](evidence/REL-01-VERIFICATION.md#16-2026-12-25-rpc-许可隔离)、[数据 RPC v1](evidence/REL-01-VERIFICATION.md#15-2026-12-25-local-rpc-v1) 取消与全部跳过不发布，部分完成可查回执，丢失响应后只查批次。[macOS 原生候选包](evidence/REL-01-VERIFICATION.md#14-2026-12-25-许可提示复验) 部分成功、全跳过和无变化重试通过。[LA08 双平台 CLI 复验](evidence/REL-01-VERIFICATION.md#12-2026-12-25-la08-双平台复验)、[Linux eced720 历史轮次](evidence/REL-01-VERIFICATION.md#8-2026-12-25-la08-linux-列表整合) 部分完成非零、全部跳过不发布。 | Linux 官方宿主未验。核对实际变更、返回状态及无额外续聊 |
| [REL-02](ACCEPTANCE-MATRIX.md#rel-02) | 中断后的最终结果 | Core | 部分实现 | 受阻 | [Mac S3](evidence/CFG-01-VERIFICATION.md#s3-隔离服务-2026-12-27) 上传中断、引用竞争、丢响应及原批次查证。[S3 复验](evidence/CFG-01-VERIFICATION.md#s3-探测与正式批次复验-2026-12-27) 正式发布竞争、丢响应及新版后重放旧确认。[M1 正式验收](evidence/RST-04-VERIFICATION.md#7-2026-12-26-m1-正式验收) 已完成、中断和缺目录混合重试，续写项冻结 · [Mac Git 复验](evidence/CFG-01-VERIFICATION.md#git-批次与匿名探测复验-2026-12-26) 竞争拒绝、分支删除、丢回执与引用保留。[迟到发布复验](evidence/CFG-01-VERIFICATION.md#git-迟到发布复验-2026-12-27)区分准备与可能在途，迟到成功复用原回执。仅确认未发布后重算，证据不足继续停写。[来源推进后单项续办](evidence/RST-03-VERIFICATION.md#3-2026-12-26-来源推进复验) · [LV01 macOS](evidence/REL-02-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[LA08 双平台 CLI 复验](evidence/REL-02-VERIFICATION.md#18-2026-12-25-la08-双平台复验)、[Linux eced720 历史轮次](evidence/REL-02-VERIFICATION.md#14-2026-12-25-la08-linux-列表整合) 丢回执先核批次。 [REL-02-01 发布日志](evidence/REL-02-VERIFICATION.md#7-2026-12-24-f08-媒体恢复整合复验)通过合成批次复用、暂停、截断和损坏验证。[REL-02-02](evidence/REL-02-VERIFICATION.md#2-2026-12-24-f02) 早期仅有隔离设施，当轮仅补单线程重试，项目混合重试见 M1 正式验收 | S3 待补三端正式组合。 Git 路径待补 Linux 官方宿主。Local 路径补 Windows 三组及发布中断，断网重启核对批次、发布次数、已写边界、两端基线及候选可见性 |
| [REL-03](ACCEPTANCE-MATRIX.md#rel-03) | 版本支持范围 | Core | 部分实现 | 受阻 | [旧快照兼容复验](evidence/MED-01-VERIFICATION.md#14-2026-12-26-旧快照兼容) · [LV01 macOS](evidence/REL-03-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[REL-03-01 LA03](evidence/REL-03-VERIFICATION.md#6-2026-12-25-la03-主线整合) 跳过无执行位或启动被拒的候选，握手失败不切换宿主，旧宿主拒绝，实验能力缺失、未知结构、重复 ID、跨来源游标和两次读取漂移均不返回部分结果。[REL-03-01 版本复验](evidence/REL-03-VERIFICATION.md#4-2026-12-24-b03-主线复验)覆盖旧段原样读取、未知格式拒绝与缺少方法证据时只读 | 补跨版本实机支持矩阵、恢复与持久基线对照 |

### MNT 状态检查与维护

| 需求编号 | 主输出物 | 主测 | 开发状态 | 验收状态 | 判定依据 | 剩余缺口 |
|---|---|---|---|---|---|---|
| [MNT-01](ACCEPTANCE-MATRIX.md#mnt-01) | 环境检查报告 | RPC | 部分实现 | 受阻 | [MNT-01-01](evidence/MNT-01-VERIFICATION.md#2-2026-12-24-f04) 已验证 Unix Provider 握手和模拟只读。[MNT-01-01、MNT-01-02](evidence/MNT-01-VERIFICATION.md#5-2026-12-24-mnt01a-握手复验) 通过 doctor 静态报告和只读样本对照，握手仅确认版本下限和连接，客户端开关不证明宿主方法可用 | 补真实配置、非 Unix 自启、宿主授权、inspect 和 repair 预览，核对远端零写入和 Revert 有效轮次 |
| [MNT-02](ACCEPTANCE-MATRIX.md#mnt-02) | 同步状态与差异 | RPC | 待实现 | 受阻 | 无同步差异及状态汇总 | 核对观察时间、各项计数、重启与切换数据集后的结果 |
| [MNT-03](ACCEPTANCE-MATRIX.md#mnt-03) | 修复后的会话映射 | Codex | 待实现 | 受阻 | 无唯一目标复核和确认重绑 | 核对预览、目标和重复执行 |
| [MNT-04](ACCEPTANCE-MATRIX.md#mnt-04) | 容量与限制说明 | RPC | 待实现 | 受阻 | 无容量统计和后端限制报告 | 核对统计范围、配额提示与旧版可读性 |

### AUT 部署与自动化

| 需求编号 | 主输出物 | 主测 | 开发状态 | 验收状态 | 判定依据 | 剩余缺口 |
|---|---|---|---|---|---|---|
| [AUT-01](ACCEPTANCE-MATRIX.md#aut-01) | 宿主部署结果 | 宿主 | 部分实现 | 受阻 | [第七批普通用户复验](evidence/QRY-01-VERIFICATION.md#第七批普通用户复验-2026-12-26) · [三端集成复验](evidence/QRY-01-VERIFICATION.md#三端集成复验-2026-12-26) · [AUT-01-01～03 客户端适配层](evidence/AUT-01-VERIFICATION.md#4-2026-12-24-aut01a-主线复验)通过双端模拟、禁用降级和无服务导航 | 接入正式客户端，核对目标设备、可信发布、跨主机拒绝和关闭界面与服务后的宿主独立执行 |
| [AUT-02](ACCEPTANCE-MATRIX.md#aut-02) | 无人值守任务结果 | CLI | 待实现 | 受阻 | 开发 Skill 未调用业务 CLI，调度原型仅使用合成命令 | 核对任务退出、稳定采集边界和受保护目标 |
| [AUT-03](ACCEPTANCE-MATRIX.md#aut-03) | 自动保存的有效版本 | Core | 待实现 | 受阻 | 无稳定采集和自动发布路径 | 对照连续运行的发布次数、查询限制、告警与时间 |

## 验证记录

- 2026-12-26，[Linux ARM64 开发复验](evidence/QRY-01-VERIFICATION.md#linux-arm64-2026-12-26)通过，仍待同版双平台复验。

- 2026-12-25，Linux 预置 Local [LA11 第 18 轮](evidence/QRY-03-VERIFICATION.md#18-2026-12-25-la11-列表与阅读复验)整合列表和逐轮导航，两项漏检修复后 Rust 工作区 180 项通过、0 失败、2 项忽略，9 个目标零执行。断网复跑 30 项通过，不重复计数。正式验收仍受阻。
- 2026-12-25，Linux 预置 Local [LA11 第 19 轮](evidence/QRY-03-VERIFICATION.md#19-2026-12-25-la11-命令与媒体复验)核对四类原生操作及媒体空白组合。Rust 182 项通过、0 失败、2 项忽略，9 个目标零执行。断网复跑 32 项通过，正式验收仍受阻。
- 2026-12-25，Linux 预置 Local [LA11 第 20 轮](evidence/QRY-03-VERIFICATION.md#20-2026-12-25-la11-媒体边界复验)复核三入口说明和载荷边界。Rust 182 项通过、0 失败、2 项忽略，9 个目标零执行。断网复跑 32 项通过，正式验收仍受阻。
- 2026-12-25，Linux 预置 Local [LA11 第 21 轮](evidence/QRY-03-VERIFICATION.md#21-2026-12-25-la11-参数空白复验)复核三入口未加引号的参数内空白，载荷拒读，空尾可读。Rust 182 项通过、0 失败、2 项忽略，9 个目标零执行。断网复跑 32 项通过，正式验收仍受阻。
- 2026-12-25，Linux 预置 Local [LA11 第 22 轮](evidence/QRY-03-VERIFICATION.md#22-2026-12-25-la11-引号转义复验)复核引号内转义与空白。三个入口拒绝残留载荷，空尾可读。Rust 183 项通过、0 失败、2 项忽略，9 个目标零执行。断网复跑 33 项通过，正式验收仍受阻。

- 2026-12-25，Linux 预置 Local [LA10 第 20 轮](evidence/QRY-01-VERIFICATION.md#20-2026-12-25-la10-终端状态与年份边界)被测 crates 树 `37671bc3bceb170b743830e9b78bd57c823a2b52`。终端状态与四位年份边界复验通过。Rust 工作区 168 项通过、0 失败、2 项忽略，9 个目标零执行。断网复跑 52 项通过，不重复计数。正式验收仍受阻。

- 2026-12-25，Linux 预置 Local [LA10 第 19 轮](evidence/QRY-01-VERIFICATION.md#19-2026-12-25-la10-时间过滤与分页)对应 `2d6f00d` 的 crates 树。Rust 工作区 168 项通过、0 失败、2 项忽略，9 个目标零执行。断网复跑 52 项通过，不重复计数。仅覆盖列表及相关读取子集，正式验收仍受阻。

- [B16 本地命令](evidence/QRY-01-VERIFICATION.md#5-2026-12-24-b16-返修复验) 使用合成 stdio 与预置授权。返修后专项 5 项，工作区 135 项。只验证同机独立进程，未作产品验收。

- 2026-12-24，[ENT-02-03 复验](evidence/ENT-02-VERIFICATION.md#4-2026-12-24-f06-集成复验)。CLI 6 项通过，正式验收受阻。
### 2026-12-24 需求与实施核对

以 `fa0f3b2` 和[本轮 CLI 工作树](evidence/ENT-02-VERIFICATION.md#9-2026-12-24-cli-能力与未发布结果)为准。按两段编号比对需求表、矩阵标题、逐项状态和主测层，53 项一一对应。181 个场景编号互异，均能回到所属需求。20 项部分实现均有证据文件和索引条目。编号覆盖不代表业务断言通过，未提升任何正式验收状态。

### 2026-12-25 工程验证

统一任务独审并将跨平台验证移至正式验收（第 1 轮，`REQ=NONE`）。被测提交 `bf7d6eb54af9b7a726ef925e71315abf49d11072`，基线 `d223f8174dc8f6dcafe020a13d55fb64975c0968`。环境为 macOS 26.5.1 arm64、Node.js 22.23.2、pnpm 12.15.0。

- 在独立 Git 索引从基线用 `git apply --cached` 应用 TODO-RULES.md、PR-RULES.md 和 macaron-task-master 三份 V2 补丁，执行 `git diff --exit-code` 与工作区逐文件比对。预期仅修改八个文件，实测八个文件内容一致。`git diff --check` 和 `pnpm check:repo` 通过，检查本地链接 2463 个。推送后用 `git ls-remote origin refs/heads/main refs/heads/codex/governance-v2` 读回，两端提交与上述基线及被测版本一致。
- `codex review -` 首次因临时 CODEX_HOME 未登录而中止，改用本机标准 CLI 重跑通过。规则与模板均要求所有派工任务独审，未发现按等级免审的路径。开发默认单平台，因平台特有行为需提前验证的例外须说明理由，正式验收集中核对多平台证据。本轮仅静态核对治理规则，未实际派工或执行跨平台验收。产品测试 0 项，无对应业务场景。

### 2026-12-24 工程验证

以下三项据已合并 PR 正文和对应提交的测试补录，无独立业务场景。本轮未重演历史故障，未列出的环境参数未核验。

- [#2](https://github.com/thundax-lyp/macaron/pull/2) 962d9ff，macOS 工作区和干净导出。在 crates/ 运行 cargo check --locked --workspace --all-targets 和 cargo test --locked --workspace，集成测试 5 项通过，三包单测和两库文档测试均为 0。cargo tree --locked --workspace 确认 CLI 与服务分别直依赖 Core，Core 当时无依赖。[CLI](../../crates/macaron-cli/tests/version.rs) 和[服务](../../crates/macaron-app-server/tests/version.rs) 分别输出 macaron 和 macaron-app-server 的 0.1.0-dev 版本行。非法命令退出 2、标准输出为空，隔离 CODEX_HOME 样本未变，临时目录已清理。未验证业务 RPC。
- [#3](https://github.com/thundax-lyp/macaron/pull/3) 160d095，Node 22.23.2、pnpm 12.15.0，临时 CODEX_HOME。根目录 pnpm install --frozen-lockfile 后 pnpm run test:ts 由[测试脚本](../../scripts/tests/typescript.mjs)发现三包各 1 项。逐包加入 assert.fail 探针，指定 smoke 单项退出 0，指定探针单项退出 1。三次根测试均发现 4 项、退出 1。删除探针后核对目录、TAP 和退出码，根重跑 3/3。仅覆盖入口加载和失败传播，当时 tsc 仅检查 src。
- [#4](https://github.com/thundax-lyp/macaron/pull/4) b41420c，Darwin arm64、rustc 1.99.1、pnpm 12.15.0，临时 CODEX_HOME 与合成内存数据。在 crates/ 执行 cargo test --locked -p macaron-core --test contracts，[契约测试](../../crates/macaron-core/tests/contracts.rs) 4/4。a 重复两轮仅一次注入并读回 new，未选 b 保留 keep 和 old，c 缺目标返回原因。缺版本零注入，丢回执两次未知、一次注入，独立读回 payload。未知动作拒绝，续聊失败保留归档核验。pnpm check:rust 首次发现冗余 clone，修正后通过，pnpm test:rust 9 项通过、4 组零测试。未验证真实传输或跨进程恢复。

[隔离设施](evidence/REL-02-VERIFICATION.md)、[Provider 与 doctor](evidence/MNT-01-VERIFICATION.md)、[内存存储](evidence/CFG-01-VERIFICATION.md)和[本地存储](evidence/BKP-01-VERIFICATION.md#6-2026-12-24-b02-目录链接复验)分别记录适用场景与产品缺口。

### 历史骨架基线 915e548

- Darwin arm64，macaron-cli 0.1.0-dev，Cargo 1.99.1。在 crates/ 执行 `cargo test --locked --offline -p macaron-cli`，长选项帮助与版本返回成功，未知命令退出 2，符合预期。集成测试 2 项通过，单元测试 0 项。
- 同一环境，Node.js 22.23.2、pnpm 12.15.0。根目录执行 `pnpm run ci`，工程检查及构建通过。检查脚本测试 12 项通过，三个 TypeScript 包均为零测试。结果仅覆盖本地开发骨架。

### 持续验证与业务缺口

- [B09 离线读取](evidence/QRY-01-VERIFICATION.md#3-2026-12-24-b09-身份复验)依赖可信目录提供版本摘要、实时授权、锁状态及采集缺口。[CLI 同机断源复验](evidence/QRY-01-VERIFICATION.md#4-2026-12-24-b16-本地命令)已覆盖离线终端展示与样本文件不变。仍缺真实解锁、跨设备撤权传播和运行环境保护验证。

- [K06 凭证页](evidence/CFG-02-VERIFICATION.md#3-2026-12-24-k06-主线复验)依赖可信本机交接和有界回调。[CLI 与临时页开发验证](evidence/CFG-02-VERIFICATION.md#5-2026-12-26-整合主线复验)使用隔离浏览器和内存库，真实桌面提示、自动开页回退与宿主日志仍须实测。

- [B02 本地目录](evidence/BKP-01-VERIFICATION.md#6-2026-12-24-b02-目录链接复验)依赖可信目录、协作式目录锁与原子改名。[B08 本地封存](evidence/BKP-01-VERIFICATION.md#11-2026-12-24-b08-元数据遮盖复验)仅验证合成单项目，专项集成 13 项和单测 1 项通过。原沙盒 `test:ci` 有 3 个文件失败。MASTER 在 Linux SSH 环境对本轮代码提交前的同一工作树运行 `pnpm run ci`，退出 0。尚缺掉电持久性、真实入口与跨设备独立恢复证据。

- [B06 遮盖](evidence/SEC-02-VERIFICATION.md#9-2026-12-24-b06-发布日志整合复验)要求可信原件和固定的副本凭据摘要。早期无附件路径的限制见该轮记录。[单项目备份](evidence/BKP-01-VERIFICATION.md#12-2026-12-24-b16-本地命令)已接入授权内嵌图片，缺少图片授权时跳过受影响的会话。已保存历史缺少消息索引时可降级读取，遮盖版仍仅供查询。
- [B03 分段](evidence/BKP-02-VERIFICATION.md#10-2026-12-24-b03-主线复验)只接受完整历史，未识别的查询事件报告不完整。方法证据为模拟输入，未验证原生恢复。
- [B01 采集](evidence/BKP-02-VERIFICATION.md#6-2026-12-24-b01-采集复核)实机仅探测隔离空项目列表。分页双向一致仍无法排除共同漏项，不能推断删除。非 Unix 自启未支持。

- [现有 CI](../../.github/workflows/checks.yml) 由 PR、main 推送和手动触发，范围见[工程检查](../00-governance/PR-RULES.md#ci-检查)。每日构建和业务回归属于[目标策略](COMPATIBILITY-TESTS.md#执行分层与发布判定)，尚未接入。远端结果按各 PR 的 Checks 单独核对。
- [用户验收](../10-requirements/ACCEPTANCE.md)与[验收矩阵](ACCEPTANCE-MATRIX.md)中的完整业务验证尚未执行，已有 Core、CLI 和本机服务的分层证据，尚未通过 Sync App Server 业务 RPC 的正式验收。优先验证纯 RPC 下的目标定位、注入异常恢复、真实续聊和三端归档链。下表列出正式入口仍须复验的条件。取证见[验证规则](../00-governance/VERIFICATION-RULES.md)。

## 原型证据与产品验收缺口

以下为独立原型或宿主样本的观察。对应的[集成测试](INTEGRATION-TESTS.md)均待使用产品执行。

| 已观察到的行为 | 产品仍须验证 |
|---|---|
| [多根工作区](../90-research/evidence/TR-08.md)中目录与根列表可分别变化 | TEST-04 重开不传覆盖参数，分别核对根列表和实际工具落点 |
| [稳定采集](../90-research/evidence/TR-11.md)仅覆盖已知基版和可控单写入者 | TEST-22 验证无法确认时保留现状，不传播删除 |
| [注入恢复](../90-research/evidence/TR-24.md)可区分已记回执和结果未知 | TEST-13、TEST-34 核对中断后补关联、暂停及确认另建副本 |
| [Desktop 手动首轮](../90-research/evidence/TR-28.md)返回了来源随机串，[多跳样本](../90-research/evidence/TR-29.md)受授权和预算限制 | TEST-12、TEST-16 分开验收重启后直接打开、首轮继承、三端历史及资源 |
| [原生搜索](../90-research/evidence/TR-35.md)可能漏项 | TEST-27 对照已授权归档正文，核对已知缺口 |
| [真实调度](../90-research/evidence/TR-36.md)使用合成命令传回部分完成 | TEST-32、TEST-33 换用正式 CLI，核对退出码、逐项结果、通知与成功时间 |
