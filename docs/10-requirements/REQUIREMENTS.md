# Macaron Session Sync 用户需求

用户需要在两台 PC 之间往返工作，保留完整的项目会话。用户也需要把多个项目的工作过程长期保存，交给获准的 AI 工具分析自己的行为规律。两条路径可独立使用。首次 Sync 无需先 Backup，归档和分析取数无需建立同步关系。

**本阶段边界**　Macaron 负责获取、保存、搬运和按授权提供工作记录。历史阅读用于核对来源和内容。多个项目可以一起选择，交付时保留各自身份和原始会话。Workspace、合并成一条会话、推断跨会话因果关系、执行树可视化、行为画像和生成改进建议留给后续上层能力。

[双机往返](#双机往返) · [归档供 AI 使用](#归档供-ai-使用) · [业务分册](#业务需求与验收) · [组合验收](#专项验收与原场景追溯)

## HAPPY PATH

**MVP = 全部 52 个父需求的 HAPPY PATH。** 每个父需求从 01 连续编号。正常结果包含用户主动撤权、离线查看和在前提已满足后发起的恢复操作。在声明支持的平台和存储范围内，全部正常结果须可独立核实，并能串联完成两条基础路径。两条主路径可以独立使用，其他能力按各自前提验收。单条演示成功不能代表 MVP 完成。

1. **开始使用**　通过 [ENT 产品入口与交互](REQ-ENTRY.md) 安装或调用兼容程序，完成 [CFG 配置与凭证](REQ-CONFIGURATION.md)，在两台设备分别确认 [DEV 设备与运行环境](REQ-DEVICE.md)。配置完成后由用户主动发起首次保存。
2. **确定搬运范围**　按 [PRJ 项目与会话归属](REQ-PROJECT.md) 识别项目和会话，完成 [BND 项目绑定与路径映射](REQ-BINDING.md)，用 [SEL 同步范围与来源选择](REQ-SELECTION.md) 确认范围。依 [SEC 敏感信息与数据保护](REQ-SECURITY.md) 判断哪些内容能保存、能恢复。
3. **双机接力**　通过 [SYN 双向同步与冲突处理](REQ-SYNC.md) 往返续写。遇到可验证的多版本时保留主会话和侧边历史。需要换机时使用 [RST 恢复与增量引入](REQ-RESTORE.md)，按 [MED 媒体与附件](REQ-MEDIA.md) 核对图片。
4. **归档供 AI 使用**　通过 [BKP 备份与快照](REQ-BACKUP.md) 保存多个项目，离线按 [QRY 归档与历史查询](REQ-QUERY.md) 为指定用途提供可追溯的记录。
5. **长期运行**　按 [DEL 删除与回收站](REQ-DELETION.md) 处理已确认的逻辑删除，用 [AUT 部署与自动化](REQ-AUTOMATION.md) 定期保存，通过 [MNT 状态检查与维护](REQ-MAINTENANCE.md) 查看结果。完成、重试和版本支持按 [REL 可靠性与兼容性](REQ-RELIABILITY.md) 判定。

## BAD CASE

**完整产品 = 全部 HAPPY PATH + 全部 BAD CASE。** 各组正常结果之后接续编号，覆盖拒绝、暂停、部分完成、保留与重试。异常仅影响可隔离对象时，保留其已有数据，其他独立项继续。请求整体非法时在写入前拒绝。按实际结果说明已完成范围、受阻原因和下一步。重试前重新核对授权与版本。

## MVP 安全底线

所有入口和阶段都必须遵守共用约束。正常操作中不得出现的副作用仍以 BAD CASE 记录，便于独立核对。下表引用的保护与 HAPPY PATH 同时验收，不能推迟到完整产品。执行前后分别核对受保护的实际对象，不能只看提示。涉及拒绝的样本须验证没有产生受禁止的副作用。

| 保护对象 | MVP 必验依据 |
| --- | --- |
| 凭证、访问权与存储 | [CFG-01-05](REQ-CONFIGURATION.md#cfg-01-05)、[CFG-01-06](REQ-CONFIGURATION.md#cfg-01-06)、[CFG-01-07](REQ-CONFIGURATION.md#cfg-01-07)、[CFG-02-04](REQ-CONFIGURATION.md#cfg-02-04)、[SEC-01-03](REQ-SECURITY.md#sec-01-03)、[REL-03-02](REQ-RELIABILITY.md#rel-03-02)。 |
| 来源、项目与目标目录 | [SEL-01-04](REQ-SELECTION.md#sel-01-04)、[SEL-03-11](REQ-SELECTION.md#sel-03-11)、[SEL-03-12](REQ-SELECTION.md#sel-03-12)、[BND-01-03](REQ-BINDING.md#bnd-01-03)、[BND-03-02](REQ-BINDING.md#bnd-03-02)、[MED-01-03](REQ-MEDIA.md#med-01-03)、[DEV-02-03](REQ-DEVICE.md#dev-02-03) |
| 授权决定与原文 | [ENT-03-02](REQ-ENTRY.md#ent-03-02)、[SEC-02-03](REQ-SECURITY.md#sec-02-03)、[SEC-02-04](REQ-SECURITY.md#sec-02-04)、[SEC-02-05](REQ-SECURITY.md#sec-02-05)、[SEC-03-02](REQ-SECURITY.md#sec-03-02)、[SEC-03-03](REQ-SECURITY.md#sec-03-03)、[SEC-03-04](REQ-SECURITY.md#sec-03-04) |
| 模型与历史隔离 | [QRY-04-07](REQ-QUERY.md#qry-04-07)、[QRY-04-08](REQ-QUERY.md#qry-04-08)、[QRY-04-09](REQ-QUERY.md#qry-04-09)、[QRY-04-10](REQ-QUERY.md#qry-04-10)、[QRY-04-11](REQ-QUERY.md#qry-04-11)、[QRY-04-12](REQ-QUERY.md#qry-04-12)、[QRY-04-13](REQ-QUERY.md#qry-04-13)、[QRY-04-14](REQ-QUERY.md#qry-04-14)、[QRY-04-15](REQ-QUERY.md#qry-04-15)、[QRY-04-16](REQ-QUERY.md#qry-04-16) |
| 查询、校验与维护只读 | [QRY-03-08](REQ-QUERY.md#qry-03-08)、[BKP-02-16](REQ-BACKUP.md#bkp-02-16)、[MNT-01-02](REQ-MAINTENANCE.md#mnt-01-02)、[MNT-02-07](REQ-MAINTENANCE.md#mnt-02-07)、[REL-01-04](REQ-RELIABILITY.md#rel-01-04) |
| 恢复与原生工作 | [RST-01-05](REQ-RESTORE.md#rst-01-05)、[RST-02-03](REQ-RESTORE.md#rst-02-03)、[RST-02-04](REQ-RESTORE.md#rst-02-04)、[RST-02-05](REQ-RESTORE.md#rst-02-05)、[RST-02-06](REQ-RESTORE.md#rst-02-06)、[RST-02-07](REQ-RESTORE.md#rst-02-07)、[RST-03-03](REQ-RESTORE.md#rst-03-03)、[RST-04-06](REQ-RESTORE.md#rst-04-06)、[RST-04-07](REQ-RESTORE.md#rst-04-07)、[RST-04-09](REQ-RESTORE.md#rst-04-09)、[MED-02-02](REQ-MEDIA.md#med-02-02) |
| 写入、并发与重试 | [SYN-01-07](REQ-SYNC.md#syn-01-07)、[SYN-02-08](REQ-SYNC.md#syn-02-08)、[SYN-02-13](REQ-SYNC.md#syn-02-13)、[SYN-02-11](REQ-SYNC.md#syn-02-11)、[SYN-04-05](REQ-SYNC.md#syn-04-05)、[SYN-04-06](REQ-SYNC.md#syn-04-06)、[REL-02-02](REQ-RELIABILITY.md#rel-02-02)、[REL-02-03](REQ-RELIABILITY.md#rel-02-03)、[REL-02-04](REQ-RELIABILITY.md#rel-02-04)、[REL-02-05](REQ-RELIABILITY.md#rel-02-05)、[REL-02-06](REQ-RELIABILITY.md#rel-02-06)、[AUT-02-03](REQ-AUTOMATION.md#aut-02-03) |
| 删除与缺失 | [DEL-01-03](REQ-DELETION.md#del-01-03)、[DEL-01-04](REQ-DELETION.md#del-01-04)、[DEL-02-03](REQ-DELETION.md#del-02-03)、[DEL-04-02](REQ-DELETION.md#del-04-02)、[DEL-05-04](REQ-DELETION.md#del-05-04)、[RST-05-02](REQ-RESTORE.md#rst-05-02) |
| 未完成与实际覆盖 | [BKP-02-12](REQ-BACKUP.md#bkp-02-12)、[DEV-02-02](REQ-DEVICE.md#dev-02-02)、[SYN-01-08](REQ-SYNC.md#syn-01-08)、[REL-01-03](REQ-RELIABILITY.md#rel-01-03)、[REL-02-07](REQ-RELIABILITY.md#rel-02-07)、[AUT-02-02](REQ-AUTOMATION.md#aut-02-02)、[AUT-02-04](REQ-AUTOMATION.md#aut-02-04) |

**冻结与判定。** 三级需求及其引用的业务规则共同界定开发范围。共用样本可同时取证，每个子项只按本行主结果判定。MVP 要求全部适用正常结果、上述安全底线和两条用户路径均通过。完整产品再逐项核对所有适用保护、异常处理和恢复条件。缺证、受阻和未执行均不得判通过。Windows 及其他明确延期的组合按各自阶段单独验收。需求冻结不代表实现或验收通过。

## 开发与验收边界

**最小正交原则**　一个子需求只判定一个可观察结果。能分别成功或失败的结果分开编号。入口、平台和样本差异复用同一编号。共用保护按其所属业务定义一次，各操作遵守所有适用条件。业务依赖只决定先后，不传递通过结论。

**编号与验收。** 开发、审查按各章三段需求号执行。两段编号表示业务范围。跨文档引用须标明“需求”或“旧样本”并链接原文，例如[需求 SYN-02-01](REQ-SYNC.md#syn-02-01)与[旧样本 SYN-02-01](../40-readiness/READINESS-SYNC.md#old-syn-02-01)各自独立。不得按同号推定覆盖。各章末链接对应 Readiness 分册。

- 发现违反已编号结果或共用安全约束的行为，按对应子项修复。新的复现方法、反例和缺失证据归回原编号，不另立业务 CASE。
- 开发和审查不得自行新增功能、授权、数据范围或用户决定。确实无法归入现有编号的产品变更，先记录差异并交用户决定。规则冲突时暂停受影响写入，保留数据，不按推测扩大范围。
- 正反例采用相同的验证标准。实际进度见[当前状态](../40-readiness/CURRENT-READINESS.md)。

## 两条基础路径

两条路径分别使用 Local、Plugin 与 CLI 核对。使用隔离环境和合成记录，未执行的组合保持待验证。

### 双机往返

先用两台真实 PC，A 初始化已核实的 Local 存储，B 加入同一数据集，按 [CFG-01-03](REQ-CONFIGURATION.md#cfg-01-03) 核对。双方在设备可发现后各自按 [SEL-03-06](REQ-SELECTION.md#sel-03-06) 授权对方，再接收对方的工作。不得预置许可或把整个目录复制到另一台电脑代替同步。

1. A 在有明确归属的项目子目录中进行多轮对话，留下仅存在于历史中的随机串、一次工具操作和图片。将这段工作记作 A1。首次同步后从 B 读取实际发布内容。核对 [SYN-01-01](REQ-SYNC.md#syn-01-01)、[SYN-01-02](REQ-SYNC.md#syn-01-02)。仅复制目录只能证明迁移。
2. B 按确认的映射接收，重启后按目标 ID 打开。用户主动询问随机串，问题中不含答案，再要求工具在当前目录创建临时文件。分别核对 [RST-04-03](REQ-RESTORE.md#rst-04-03)、[RST-04-04](REQ-RESTORE.md#rst-04-04)、[BND-03-01](REQ-BINDING.md#bnd-03-01) 和 [MED-02-01](REQ-MEDIA.md#med-02-01)。
3. B 写入含新随机串的 B1 并回传。A 接收后从当前入口主动提问核对 B1，再另建独立会话，并在原逻辑会话写入含另一随机串的 A2。B 接收后从当前入口核对 A2。两次提问均不带答案。按 [SYN-02-01](REQ-SYNC.md#syn-02-01) 核对续聊，按 [SYN-02-04](REQ-SYNC.md#syn-02-04) 对照 A1、B1、A2 的顺序与次数。独立会话可读，临时文件不传回，无变化重试不重复发布。见 [SYN-02-02](REQ-SYNC.md#syn-02-02)、[SYN-02-03](REQ-SYNC.md#syn-02-03) 和[数据范围](REQ-BACKUP.md#2-数据范围与排除项)。

另以两端都已有独立会话的同一项目验证 [SYN-01-05](REQ-SYNC.md#syn-01-05)。两个起点都须通过。记录文件系统、挂载方式、两端宿主及实际读回，至少一种真实双机 Local 组合通过并验证条件写、并发、断连和恢复，才能判定同步 MVP 完成。

### 归档供 AI 使用

1. P、Q 各有同名会话，分别准备包含共同关键词和不含该词的轮次、不同指令、工具参数、成功与失败结果及附件。另备未授权项目 R。首次保存 P、Q，独立比对会话清单、全部有效轮次、操作配对及附件。见 [BKP-01-01](REQ-BACKUP.md#bkp-01-01)、[BKP-02](REQ-BACKUP.md#req-bkp-02) 和 [MED-01-01](REQ-MEDIA.md#med-01-01)。
2. 更新 P 后再保存，断开来源，用独立副本核对新旧版。无需先恢复到 Codex。对照 [BKP-01-02](REQ-BACKUP.md#bkp-01-02)、[BKP-01-04](REQ-BACKUP.md#bkp-01-04) 和 [QRY-01-01](REQ-QUERY.md#qry-01-01)。
3. 明确授权 AI 工具读取指定项目、会话及具体版本的材料，不授权附件。分别用关键词和无关键词方式取数，遍历所有页，逐条回查原记录。核对 [QRY-02](REQ-QUERY.md#req-qry-02)、[QRY-03](REQ-QUERY.md#req-qry-03)、[QRY-04](REQ-QUERY.md#req-qry-04)。比较实际模型输入与授权清单，确认 R、未授权附件和秘密未进入模型，历史命令未执行。取数期间发布新版，旧授权只能读原范围。按 [QRY-04-04](REQ-QUERY.md#qry-04-04)、[QRY-04-05](REQ-QUERY.md#qry-04-05) 和 [QRY-04-06](REQ-QUERY.md#qry-04-06) 回查记录来源、共同历史与整个集合的覆盖。另在取数中途撤权，按 [QRY-04-16](REQ-QUERY.md#qry-04-16) 核对未完成结论。无需生成分析报告。

**验收方法**　逐项记录实际版本、平台、入口、样本范围和观察结果。优先采用来源清单、真实目标读回、调用方实际收到的内容等独立对照。仅凭同一实现的两份摘要相符、退出成功或界面提示不能判定通过。涉及不写入、不越权的条件，比较操作前后的受保护对象。详见[组合流程](#专项验收与原场景追溯)。

## 平台支持范围

Macaron 的目标平台为 macOS、Linux 和 Windows。各平台复用同一套业务需求编号，按平台及设备组合分别验收。发布时只声明已通过验收的版本与能力。

| 平台         | 当前安排                     | 验收范围                                                                                                                                                                       |
| ------------ | ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| macOS、Linux | 本阶段实施                   | 覆盖同平台和双向跨平台使用，优先验证项目备份、断源查阅、跨机恢复和真实续聊                                                                                                     |
| Windows      | **已纳入需求，本阶段不实现** | 本阶段不纳入 MVP 或完整产品验收，不声明正式支持。后续按相同标准验证 Windows 本机归档与 AI 授权取数、两台 Windows 设备间往返，以及 Windows 与 macOS、Linux 之间的双向搬运和续聊 |

保留已有 Windows 兼容性设计、代码及测试。本阶段不新增 Windows 适配或专项优化。

### Windows 用例范围

Windows 是确定交付的后续平台。本阶段暂缓实施和验收，保留全部适用的 HAPPY PATH 与 BAD CASE。各分册中的 Windows 用例沿用原需求号，不另计功能数量。后续须按实际平台组合记录证据，其他平台通过不能代替 Windows 结论。

| 使用场景 | 后续必须覆盖的操作与结果 |
| --- | --- |
| Windows 本机 | 安装配置、保存项目、断源查阅、授权 AI 跨项目取数。撤权后旧许可与游标失效。 |
| 两台 Windows PC | 两台机器分别作为首发端，按[双机往返](#双机往返)核对不同盘符下的续聊、附件和实际工作目录。 |
| Windows 与 macOS、Linux | 分别覆盖 Windows → macOS、macOS → Windows、Windows → Linux、Linux → Windows。每个方向独立核对离线迁移与真实同步。同步后反向续写回传，路径差异不得造成错误合并或越界写入。 |
| 中断与恢复 | Windows 作为来源及目标时分别核对盘符不可用、文件占用和中途退出。保留已有工作，恢复后只补未完成项。 |

按分册查看 Windows 用例　[AUT](REQ-AUTOMATION.md#windows-用例) · [BKP](REQ-BACKUP.md#windows-用例) · [BND](REQ-BINDING.md#windows-用例) · [CFG](REQ-CONFIGURATION.md#windows-用例) · [DEL](REQ-DELETION.md#windows-用例) · [DEV](REQ-DEVICE.md#windows-用例) · [ENT](REQ-ENTRY.md#windows-用例) · [MED](REQ-MEDIA.md#windows-用例) · [MNT](REQ-MAINTENANCE.md#windows-用例) · [PRJ](REQ-PROJECT.md#windows-用例) · [QRY](REQ-QUERY.md#windows-用例) · [REL](REQ-RELIABILITY.md#windows-用例) · [RST](REQ-RESTORE.md#windows-用例) · [SEC](REQ-SECURITY.md#windows-用例) · [SEL](REQ-SELECTION.md#windows-用例) · [SYN](REQ-SYNC.md#windows-用例)

## 存储支持范围

**存储保密由用户负责。** Macaron 不提供仓库、快照或导出包的应用层加密，也不提供可选密钥模式。[明文风险提示与访问保护](REQ-CONFIGURATION.md#11-存储保密责任与访问保护)、[敏感信息检测与遮盖](REQ-SECURITY.md)、来源授权及完整性校验仍适用。

第一阶段只开发和验收本地目录（Local）后端。优先验证项目备份、断源查阅、迁移恢复、真实续聊和安全回传。复制备份到另一台设备只能证明离线迁移。共享目录同步须另验并发写入、冲突、断连与恢复，仅对实测通过的文件系统和挂载条件声明支持。

Git 与 S3 API 保留接口、已有实现、兼容性测试及证据，暂缓新增功能和正式验收。下文及配套文档中的专属行为供后续扩展使用。共享的权限、凭证隔离、完整性和失败保护仍须在 Local 验证。此范围不限制使用 Git 管理源码或识别项目。

<a id="1-业务目标"></a>

## 业务目标

**Codex 版本要求。** 原生会话接入最低支持 `codex-cli 0.179.0`，以实际提供 App Server 的程序版本为准。低于下限时提示升级，已有 Macaron 归档仍可按授权离线查阅。

**Snapshot（快照）是三类业务的核心数据载体。** 用户可离线保存多个版本，重装后恢复指定版本，也可从另一设备导出的授权归档包准备新会话。以上操作均无需先建立同步关系。

| 业务         | 输入与结果                                               | 对目标数据的影响                                                                                                               |
| ------------ | -------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| Backup 保存  | 选定 Codex 数据生成可移植快照，支持本地独立保存          | 不回写来源，不替换已有历史版本                                                                                                 |
| Restore 恢复 | 自动读取默认备份源，或指定其他备份、远端快照或独立归档包 | 仅非破坏性增量引入，保留目标独有内容，不传播来源删除，不建立同步关系                                                           |
| Sync 同步    | 按资源比较本机现状、选定设备分支及可验证的共同版本       | 只应用到发起设备并更新自身分支。其他设备在各自发起 Sync 时引入变化，已验证的严格续写优先于旧删除，其他删除与修改冲突由用户选择 |

**接入与身份。** 所有 Codex 读写仅使用官方 App Server RPC。Macaron 在数据集内分配逻辑会话 ID（logicalThreadId），关联各设备的原生线程。下文跨设备的 Thread、会话 ID 和版本关系均指逻辑会话。来源 ID、时间和轮次仅用于追溯，目标由服务分配新 ID。Fork 默认是独立会话，不能因继承标记自动合并。

**用户可得到的结果。** Backup 保存授权范围内 RPC 可读的有效历史。用户在 Macaron 查阅归档，在 Codex 新线程延续上下文。目标列表可见性、上下文准备和新增轮次分别报告。不承诺恢复原生 ID、原生历史列表、私有事件或未提交文本。遇到不可读取的必需内容必须列明缺口。

Backup、Restore、Sync 的项目范围包括全部、单选和多选。本版原生采集限制见[项目识别与选择](REQ-PROJECT.md#3-项目识别与选择)。Sync Core 按项目处理，同一任务统一计划。Git 按批次发布。一次性操作可按[第 3.2 节](REQ-SELECTION.md#32-会话选择范围p0)限定到会话。

**交付与兼容。** 首批优先 CLI 和 Plugin，App、Web 按各自验证结果独立交付。多份 CLI 并存时各入口独立选择兼容程序。Codex 支持范围按实测版本、平台和能力声明。Snapshot 优先向后读取，不承诺固定年限。未知格式仅在能验证权限、完整性和读取语义时开放安全只读能力，否则拒绝。禁止不兼容写入、自动改写或降级。

**存储范围。** 见[存储支持范围](REQUIREMENTS.md#存储支持范围)。

**容量。** 文件与仓库上限按后端能力和实测结果声明，未知不等于无限。遇到限制时报告受影响对象、实际限制和下一步，保留旧版，不截断内容或把缺失当作删除。

<a id="7-业务需求与验收"></a>

## 业务需求与验收

每组列出子需求末两位。点击范围跳到该组第一项。

### 产品接入与初始化

| 章节                                         | 父需求                                                                | HAPPY PATH                 | BAD CASE                   |
| -------------------------------------------- | --------------------------------------------------------------------- | -------------------------- | -------------------------- |
| <a id="ent-产品入口与交互"></a>[ENT](REQ-ENTRY.md) | <a id="req-ent-01"></a>[ENT-01 可用的产品入口](REQ-ENTRY.md#req-ent-01) | [01～02](REQ-ENTRY.md#ent-01-01) | [03～04](REQ-ENTRY.md#ent-01-03) |
|                                              | <a id="req-ent-02"></a>[ENT-02 任务结果与退出状态](REQ-ENTRY.md#req-ent-02) | [01～02](REQ-ENTRY.md#ent-02-01) | [03](REQ-ENTRY.md#ent-02-03) |
|                                              | <a id="req-ent-03"></a>[ENT-03 已确认的操作决定](REQ-ENTRY.md#req-ent-03) | [01](REQ-ENTRY.md#ent-03-01) | [02～03](REQ-ENTRY.md#ent-03-02) |
| <a id="cfg-配置与凭证"></a>[CFG](REQ-CONFIGURATION.md)     | <a id="req-cfg-01"></a>[CFG-01 已验证的存储配置](REQ-CONFIGURATION.md#req-cfg-01) | [01～03](REQ-CONFIGURATION.md#cfg-01-01) | [04～07](REQ-CONFIGURATION.md#cfg-01-04) |
|                                              | <a id="req-cfg-02"></a>[CFG-02 本机凭证交付结果](REQ-CONFIGURATION.md#req-cfg-02) | [01～03](REQ-CONFIGURATION.md#cfg-02-01) | [04～06](REQ-CONFIGURATION.md#cfg-02-04) |
| <a id="dev-设备与运行环境"></a>[DEV](REQ-DEVICE.md) | <a id="req-dev-01"></a>[DEV-01 设备身份与来源记录](REQ-DEVICE.md#req-dev-01) | [01～03](REQ-DEVICE.md#dev-01-01) | [04～05](REQ-DEVICE.md#dev-01-04) |
|                                              | <a id="req-dev-02"></a>[DEV-02 本机环境与任务时间](REQ-DEVICE.md#req-dev-02) | [01](REQ-DEVICE.md#dev-02-01) | [02～03](REQ-DEVICE.md#dev-02-02) |

### 项目与数据范围

| 章节                                             | 父需求                                                              | HAPPY PATH                 | BAD CASE                   |
| ------------------------------------------------ | ------------------------------------------------------------------- | -------------------------- | -------------------------- |
| <a id="prj-项目与会话归属"></a>[PRJ](REQ-PROJECT.md)     | <a id="req-prj-01"></a>[PRJ-01 项目当前版本](REQ-PROJECT.md#req-prj-01) | [01～02](REQ-PROJECT.md#prj-01-01) | [03](REQ-PROJECT.md#prj-01-03) |
|                                                  | <a id="req-prj-02"></a>[PRJ-02 Default 会话集合](REQ-PROJECT.md#req-prj-02) | [01](REQ-PROJECT.md#prj-02-01) | [02](REQ-PROJECT.md#prj-02-02) |
|                                                  | <a id="req-prj-03"></a>[PRJ-03 唯一的会话归属](REQ-PROJECT.md#req-prj-03) | [01～02](REQ-PROJECT.md#prj-03-01) | [03～05](REQ-PROJECT.md#prj-03-03) |
|                                                  | <a id="req-prj-04"></a>[PRJ-04 本机组织偏好](REQ-PROJECT.md#req-prj-04) | [01～02](REQ-PROJECT.md#prj-04-01) | [03](REQ-PROJECT.md#prj-04-03) |
| <a id="bnd-项目绑定与路径映射"></a>[BND](REQ-BINDING.md) | <a id="req-bnd-01"></a>[BND-01 已确认的项目关联](REQ-BINDING.md#req-bnd-01) | [01～02](REQ-BINDING.md#bnd-01-01) | [03](REQ-BINDING.md#bnd-01-03) |
|                                                  | <a id="req-bnd-02"></a>[BND-02 逐根目录映射](REQ-BINDING.md#req-bnd-02) | [01～02](REQ-BINDING.md#bnd-02-01) | [03](REQ-BINDING.md#bnd-02-03) |
|                                                  | <a id="req-bnd-03"></a>[BND-03 续聊工作目录](REQ-BINDING.md#req-bnd-03) | [01](REQ-BINDING.md#bnd-03-01) | [02](REQ-BINDING.md#bnd-03-02) |
| <a id="sel-同步范围与来源选择"></a>[SEL](REQ-SELECTION.md) | <a id="req-sel-01"></a>[SEL-01 任务项目集合](REQ-SELECTION.md#req-sel-01) | [01～03](REQ-SELECTION.md#sel-01-01) | [04](REQ-SELECTION.md#sel-01-04) |
|                                                  | <a id="req-sel-02"></a>[SEL-02 单会话可移植副本](REQ-SELECTION.md#req-sel-02) | [01～02](REQ-SELECTION.md#sel-02-01) | [03～04](REQ-SELECTION.md#sel-02-03) |
|                                                  | <a id="req-sel-03"></a>[SEL-03 已授权来源集合](REQ-SELECTION.md#req-sel-03) | [01～08](REQ-SELECTION.md#sel-03-01) | [09～12](REQ-SELECTION.md#sel-03-09) |

### 核心业务

| 章节                                             | 父需求                                                                | HAPPY PATH                 | BAD CASE                   |
| ------------------------------------------------ | --------------------------------------------------------------------- | -------------------------- | -------------------------- |
| <a id="bkp-备份与快照"></a>[BKP](REQ-BACKUP.md)         | <a id="req-bkp-01"></a>[BKP-01 独立可读的备份版本](REQ-BACKUP.md#req-bkp-01) | [01～04](REQ-BACKUP.md#bkp-01-01) | [05～06](REQ-BACKUP.md#bkp-01-05) |
|                                                  | <a id="req-bkp-02"></a>[BKP-02 备份完整性结论](REQ-BACKUP.md#req-bkp-02) | [01～10](REQ-BACKUP.md#bkp-02-01) | [11～16](REQ-BACKUP.md#bkp-02-11) |
| <a id="rst-恢复与增量引入"></a>[RST](REQ-RESTORE.md)     | <a id="req-rst-01"></a>[RST-01 恢复计划](REQ-RESTORE.md#req-rst-01) | [01～03](REQ-RESTORE.md#rst-01-01) | [04～05](REQ-RESTORE.md#rst-01-04) |
|                                                  | <a id="req-rst-02"></a>[RST-02 目标项目与会话集合](REQ-RESTORE.md#req-rst-02) | [01～02](REQ-RESTORE.md#rst-02-01) | [03～07](REQ-RESTORE.md#rst-02-03) |
|                                                  | <a id="req-rst-03"></a>[RST-03 归档增量与重试](REQ-RESTORE.md#req-rst-03) | [01～02](REQ-RESTORE.md#rst-03-01) | [03～04](REQ-RESTORE.md#rst-03-03) |
|                                                  | <a id="req-rst-04"></a>[RST-04 跨端上下文续聊](REQ-RESTORE.md#req-rst-04) | [01～05](REQ-RESTORE.md#rst-04-01) | [06～09](REQ-RESTORE.md#rst-04-06) |
|                                                  | <a id="req-rst-05"></a>[RST-05 逐项恢复资格](REQ-RESTORE.md#req-rst-05) | [01](REQ-RESTORE.md#rst-05-01) | [02](REQ-RESTORE.md#rst-05-02) |
| <a id="syn-双向同步与冲突处理"></a>[SYN](REQ-SYNC.md) | <a id="req-syn-01"></a>[SYN-01 首次协调基线](REQ-SYNC.md#req-syn-01) | [01～05](REQ-SYNC.md#syn-01-01) | [06～08](REQ-SYNC.md#syn-01-06) |
|                                                  | <a id="req-syn-02"></a>[SYN-02 双方协调结果](REQ-SYNC.md#req-syn-02) | [01～06](REQ-SYNC.md#syn-02-01) | [07～14](REQ-SYNC.md#syn-02-07) |
|                                                  | <a id="req-syn-03"></a>[SYN-03 多来源候选集合](REQ-SYNC.md#req-syn-03) | [01～04](REQ-SYNC.md#syn-03-01) | [05](REQ-SYNC.md#syn-03-05) |
|                                                  | <a id="req-syn-04"></a>[SYN-04 主会话与侧边历史](REQ-SYNC.md#req-syn-04) | [01～04](REQ-SYNC.md#syn-04-01) | [05～06](REQ-SYNC.md#syn-04-05) |
| <a id="del-删除与回收站"></a>[DEL](REQ-DELETION.md)       | <a id="req-del-01"></a>[DEL-01 生效的删除记录](REQ-DELETION.md#req-del-01) | [01～02](REQ-DELETION.md#del-01-01) | [03～05](REQ-DELETION.md#del-01-03) |
|                                                  | <a id="req-del-02"></a>[DEL-02 重连后的有效版本](REQ-DELETION.md#req-del-02) | [01～02](REQ-DELETION.md#del-02-01) | [03～04](REQ-DELETION.md#del-02-03) |
|                                                  | <a id="req-del-03"></a>[DEL-03 删除冲突决定](REQ-DELETION.md#req-del-03) | [01～02](REQ-DELETION.md#del-03-01) | [03](REQ-DELETION.md#del-03-03) |
|                                                  | <a id="req-del-04"></a>[DEL-04 设备独立的保护副本](REQ-DELETION.md#req-del-04) | [01](REQ-DELETION.md#del-04-01) | [02～03](REQ-DELETION.md#del-04-02) |
|                                                  | <a id="req-del-05"></a>[DEL-05 保护清理结果](REQ-DELETION.md#req-del-05) | [01～02](REQ-DELETION.md#del-05-01) | [03～04](REQ-DELETION.md#del-05-03) |

### 历史与资源

| 章节                                         | 父需求                                                                | HAPPY PATH                 | BAD CASE                   |
| -------------------------------------------- | --------------------------------------------------------------------- | -------------------------- | -------------------------- |
| <a id="qry-归档与历史查询"></a>[QRY](REQ-QUERY.md) | <a id="req-qry-01"></a>[QRY-01 离线归档项目](REQ-QUERY.md#req-qry-01) | [01～03](REQ-QUERY.md#qry-01-01) | [04](REQ-QUERY.md#qry-01-04) |
|                                              | <a id="req-qry-02"></a>[QRY-02 历史命中集合](REQ-QUERY.md#req-qry-02) | [01～08](REQ-QUERY.md#qry-02-01) | [09～10](REQ-QUERY.md#qry-02-09) |
|                                              | <a id="req-qry-03"></a>[QRY-03 固定版本的历史页](REQ-QUERY.md#req-qry-03) | [01～05](REQ-QUERY.md#qry-03-01) | [06～08](REQ-QUERY.md#qry-03-06) |
|                                              | <a id="req-qry-04"></a>[QRY-04 获准返回的历史内容](REQ-QUERY.md#req-qry-04) | [01～06](REQ-QUERY.md#qry-04-01) | [07～16](REQ-QUERY.md#qry-04-07) |
| <a id="med-媒体与附件"></a>[MED](REQ-MEDIA.md)     | <a id="req-med-01"></a>[MED-01 备份中的关联资源](REQ-MEDIA.md#req-med-01) | [01](REQ-MEDIA.md#med-01-01) | [02～03](REQ-MEDIA.md#med-01-02) |
|                                              | <a id="req-med-02"></a>[MED-02 会话中的可用附件](REQ-MEDIA.md#req-med-02) | [01](REQ-MEDIA.md#med-02-01) | [02](REQ-MEDIA.md#med-02-02) |

### 运行保障

| 章节                                             | 父需求                                                                | HAPPY PATH                 | BAD CASE                   |
| ------------------------------------------------ | --------------------------------------------------------------------- | -------------------------- | -------------------------- |
| <a id="sec-敏感信息与数据保护"></a>[SEC](REQ-SECURITY.md) | <a id="req-sec-01"></a>[SEC-01 敏感风险摘要](REQ-SECURITY.md#req-sec-01) | [01](REQ-SECURITY.md#sec-01-01) | [02～03](REQ-SECURITY.md#sec-01-02) |
|                                                  | <a id="req-sec-02"></a>[SEC-02 仅供查询的遮盖副本](REQ-SECURITY.md#req-sec-02) | [01～02](REQ-SECURITY.md#sec-02-01) | [03～05](REQ-SECURITY.md#sec-02-03) |
|                                                  | <a id="req-sec-03"></a>[SEC-03 已授权的原文版本](REQ-SECURITY.md#req-sec-03) | [01](REQ-SECURITY.md#sec-03-01) | [02～04](REQ-SECURITY.md#sec-03-02) |
| <a id="rel-可靠性与兼容性"></a>[REL](REQ-RELIABILITY.md)     | <a id="req-rel-01"></a>[REL-01 操作完成结论](REQ-RELIABILITY.md#req-rel-01) | [01](REQ-RELIABILITY.md#rel-01-01) | [02～05](REQ-RELIABILITY.md#rel-01-02) |
|                                                  | <a id="req-rel-02"></a>[REL-02 中断后的最终结果](REQ-RELIABILITY.md#req-rel-02) | [01](REQ-RELIABILITY.md#rel-02-01) | [02～07](REQ-RELIABILITY.md#rel-02-02) |
|                                                  | <a id="req-rel-03"></a>[REL-03 版本支持范围](REQ-RELIABILITY.md#req-rel-03) | [01](REQ-RELIABILITY.md#rel-03-01) | [02](REQ-RELIABILITY.md#rel-03-02) |
| <a id="mnt-状态检查与维护"></a>[MNT](REQ-MAINTENANCE.md)     | <a id="req-mnt-01"></a>[MNT-01 环境检查报告](REQ-MAINTENANCE.md#req-mnt-01) | [01](REQ-MAINTENANCE.md#mnt-01-01) | [02](REQ-MAINTENANCE.md#mnt-01-02) |
|                                                  | <a id="req-mnt-02"></a>[MNT-02 同步状态与差异](REQ-MAINTENANCE.md#req-mnt-02) | [01～05](REQ-MAINTENANCE.md#mnt-02-01) | [06～09](REQ-MAINTENANCE.md#mnt-02-06) |
|                                                  | <a id="req-mnt-03"></a>[MNT-03 修复后的会话映射](REQ-MAINTENANCE.md#req-mnt-03) | [01](REQ-MAINTENANCE.md#mnt-03-01) | [02](REQ-MAINTENANCE.md#mnt-03-02) |
|                                                  | <a id="req-mnt-04"></a>[MNT-04 容量与限制说明](REQ-MAINTENANCE.md#req-mnt-04) | [01](REQ-MAINTENANCE.md#mnt-04-01) | [02](REQ-MAINTENANCE.md#mnt-04-02) |
| <a id="aut-部署与自动化"></a>[AUT](REQ-AUTOMATION.md)       | <a id="req-aut-01"></a>[AUT-01 宿主部署结果](REQ-AUTOMATION.md#req-aut-01) | [01](REQ-AUTOMATION.md#aut-01-01) | [02～03](REQ-AUTOMATION.md#aut-01-02) |
|                                                  | <a id="req-aut-02"></a>[AUT-02 无人值守任务结果](REQ-AUTOMATION.md#req-aut-02) | [01](REQ-AUTOMATION.md#aut-02-01) | [02～05](REQ-AUTOMATION.md#aut-02-02) |
|                                                  | <a id="req-aut-03"></a>[AUT-03 自动保存的有效版本](REQ-AUTOMATION.md#req-aut-03) | [01～02](REQ-AUTOMATION.md#aut-03-01) | [03](REQ-AUTOMATION.md#aut-03-03) |

## 专项验收与原场景追溯

<a id="req-cfg-03"></a>

CFG-03 与 FLOW-02 已退出产品范围，编号仅保留给旧证据。旧矩阵涉及应用层加密、改密、密钥恢复和解锁的断言不再验收。混合样本仅复用仍适用的凭证隔离、访问控制、遮盖和完整性证据。

[组合验收](ACCEPTANCE.md)组织跨功能操作，按对应三级需求分别判定。旧样本与证据在 [Readiness 分册](../40-readiness/INDEX.md)追溯。

- [FLOW-01 首次安装与配置](ACCEPTANCE.md#flow-01-首次安装与配置)
- [FLOW-03 日常备份](ACCEPTANCE.md#flow-03-日常备份)
- [FLOW-04 恢复历史备份](ACCEPTANCE.md#flow-04-恢复历史备份)
- [FLOW-05 更换电脑](ACCEPTANCE.md#flow-05-更换电脑)
- [FLOW-06 跨设备继续工作](ACCEPTANCE.md#flow-06-跨设备继续工作)
- [FLOW-07 多设备日常同步](ACCEPTANCE.md#flow-07-多设备日常同步)
- [FLOW-08 会话冲突](ACCEPTANCE.md#flow-08-会话冲突)
- [FLOW-09 删除会话](ACCEPTANCE.md#flow-09-删除会话)
- [FLOW-10 项目归档与离线阅读](ACCEPTANCE.md#flow-10-项目归档与离线阅读)
- [FLOW-11 在 Codex 中查找历史](ACCEPTANCE.md#flow-11-在-codex-中查找历史)
- [FLOW-12 自动同步](ACCEPTANCE.md#flow-12-自动同步)
- [FLOW-13 中断后重新执行](ACCEPTANCE.md#flow-13-中断后重新执行)

## 业务规则导航

- <a id="设备发布与来源"></a>[设备发布与来源](REQ-DEVICE.md#设备发布与来源)
- <a id="产品交付与使用"></a>[产品交付与使用](REQ-ENTRY.md#产品交付与使用)
- [1.1 存储保密责任与访问保护](REQ-CONFIGURATION.md#11-存储保密责任与访问保护)
- <a id="首次配置与凭证维护"></a>[首次配置与凭证维护](REQ-CONFIGURATION.md#首次配置与凭证维护)
- <a id="12-部署到-codex-与非交互执行防护"></a>[1.2 部署到 Codex 与非交互执行防护](REQ-AUTOMATION.md#12-部署到-codex-与非交互执行防护)
- <a id="13-三类业务的统一执行规则"></a>[1.3 三类业务的统一执行规则](REQ-RELIABILITY.md#13-三类业务的统一执行规则)
- <a id="任务完成与仅供查询的副本"></a>[任务完成与仅供查询的副本](REQ-RELIABILITY.md#任务完成与仅供查询的副本)
- <a id="14-store-前的敏感信息风险提示首版"></a>[1.4 Store 前的敏感信息风险提示（首版）](REQ-SECURITY.md#14-store-前的敏感信息风险提示首版)
- <a id="增量保存"></a>[增量保存](REQ-BACKUP.md#增量保存)
- <a id="历史增量"></a>[历史增量](REQ-RESTORE.md#历史增量)
- <a id="15-统一恢复入口与外部来源"></a>[1.5 统一恢复入口与外部来源](REQ-RESTORE.md#15-统一恢复入口与外部来源)
- <a id="16-增量恢复"></a>[1.6 增量恢复](REQ-RESTORE.md#16-增量恢复)
- <a id="17-长期保存归档与离线查看"></a>[1.7 长期保存、归档与离线查看](REQ-QUERY.md#17-长期保存归档与离线查看)
- <a id="18-通过-skill-调用-cli-查询历史"></a>[1.8 通过 Skill 调用 CLI 查询历史](REQ-QUERY.md#18-通过-skill-调用-cli-查询历史)
- <a id="19-时间范围筛选首版"></a>[1.9 时间范围筛选（首版）](REQ-QUERY.md#19-时间范围筛选首版)
- <a id="110-运行环境与本机会话检查p0"></a>[1.10 运行环境与本机会话检查（P0）](REQ-MAINTENANCE.md#110-运行环境与本机会话检查p0)
- <a id="111-同步状态与差异p0"></a>[1.11 同步状态与差异（P0）](REQ-MAINTENANCE.md#111-同步状态与差异p0)
- <a id="112-本机会话修复p0原生能力待验证"></a>[1.12 本机会话修复（P0，原生能力待验证）](REQ-MAINTENANCE.md#112-本机会话修复p0原生能力待验证)
- <a id="113-回收站首版"></a>[1.13 回收站（首版）](REQ-DELETION.md#113-回收站首版)
- <a id="114-本机容量展示低优先级附加功能"></a>[1.14 本机容量展示（低优先级附加功能）](REQ-MAINTENANCE.md#114-本机容量展示低优先级附加功能)
- <a id="历史备份与仓库容量首版"></a>[历史备份与仓库容量（首版）](REQ-MAINTENANCE.md#历史备份与仓库容量首版)
- <a id="2-数据范围与排除项"></a>[2. 数据范围与排除项](REQ-BACKUP.md#2-数据范围与排除项)
- <a id="3-项目识别与选择"></a>[3. 项目识别与选择](REQ-PROJECT.md#3-项目识别与选择)
- <a id="31-项目绑定有效性检查"></a>[3.1 项目绑定有效性检查](REQ-BINDING.md#31-项目绑定有效性检查)
- <a id="311-会话工作目录"></a>[3.1.1 会话工作目录](REQ-BINDING.md#311-会话工作目录)
- <a id="32-会话选择范围p0"></a>[3.2 会话选择范围（P0）](REQ-SELECTION.md#32-会话选择范围p0)
- <a id="4-来源与保存范围"></a>[4. 来源与保存范围](REQ-SELECTION.md#4-来源与保存范围)
- <a id="置顶与分组"></a>[置顶与分组](REQ-PROJECT.md#置顶与分组)
- <a id="41-restore-与-sync-来源设备选择"></a>[4.1 Restore 与 Sync 来源设备选择](REQ-SELECTION.md#41-restore-与-sync-来源设备选择)
- <a id="42-首次与单设备-sync"></a>[4.2 首次与单设备 Sync](REQ-SYNC.md#42-首次与单设备-sync)
- <a id="43-项目当前版本与部分保存"></a>[4.3 项目当前版本与部分保存](REQ-BACKUP.md#43-项目当前版本与部分保存)
- <a id="5-会话与媒体恢复"></a>[5. 会话与媒体恢复](REQ-RESTORE.md#5-会话与媒体恢复)
- <a id="归档状态与媒体"></a>[归档状态与媒体](REQ-MEDIA.md#归档状态与媒体)
- <a id="成功的独立证据"></a>[成功的独立证据](REQ-RELIABILITY.md#成功的独立证据)
- <a id="6-异常与冲突"></a>[6. 异常与冲突](REQ-SYNC.md#6-异常与冲突)
