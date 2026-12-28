# Macaron Session Sync 验收矩阵

[业务需求](../10-requirements/REQUIREMENTS.md#7-业务需求与验收)定义正向行为和反向保护。场景号末两位标识该需求下的独立样本。点击场景编号可返回对应的需求行。按[集成测试](INTEGRATION-TESTS.md)准备环境和操作，按[兼容性测试](COMPATIBILITY-TESTS.md)区分目标组合。第一阶段按[存储范围](../10-requirements/REQUIREMENTS.md#存储支持范围)逐项核对 Local 和共用断言，保留后续后端场景编号。备份恢复按[平台范围与验收](../00-governance/VERIFICATION-RULES.md#平台范围与验收)标明阶段和有向组合，本表的正反向断言均保留。部分样本已有分层实测，执行范围和未验项见[逐项需求状态](CURRENT-READINESS.md#逐项需求状态)。储备场景不计入首版判定。

每个场景分别执行适用变体。以满足前提的输入作正向对照，改变一个关键条件验证反向结果，同时核对受保护对象、未选范围和后续重试。正反向证据分开记录，不能以流程成功代替异常断言。每项需求按主输出物汇总一次结论。主测层负责该输出物的主要断言，关联流程补足可见结果与跨层条件，已有同构建、同环境、同断言证据直接引用。各入口仅重复验证自身适配差异。跨设备与真实宿主结果须在对应环境直接观察。

主测标记见[分层验证](INTEGRATION-TESTS.md#分层验证)。RPC 指本项目 Sync App Server。按两段编号定位主输出物，三段编号末段的范围仅在同一需求内展开。

## ENT 产品入口与交互

### ENT-01

安装与独立使用 · 主测 入口 · 关联流程 [TEST-01](INTEGRATION-TESTS.md#test-01-首次安装与配置) · [需求 ENT-01](../10-requirements/REQUIREMENTS.md#req-ent-01)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="ent-01-01" name="ent-01-01"></a>[ENT-01-01](../10-requirements/REQUIREMENTS.md#req-ent-01) | 未启动 App、Web 或 Sync App Server，在 Codex 内通过 Skill 调用 CLI | 可独立完成备份、恢复、同步和历史查询，无需启动图形界面或常驻服务 | TEST-01、TEST-31 |
| <a id="ent-01-02" name="ent-01-02"></a>[ENT-01-02](../10-requirements/REQUIREMENTS.md#req-ent-01) | 从两个插件渠道分别测试兼容 CLI、CLI 缺失或不兼容、有无 npm、自定义 Registry、拒绝安装与复检失败 | 兼容时不安装。需安装时经授权优先用 npm，无 npm 时用 GitHub Releases 原生程序。复检通过才继续，有效配置不重复初始化。拒绝或失败时说明原因，不上传会话 | TEST-01 |
| <a id="ent-01-03" name="ent-01-03"></a>[ENT-01-03](../10-requirements/REQUIREMENTS.md#req-ent-01) | 分别使用原生 CLI、npm 启动器、App 和 Web，不安装 Plugin | 各入口可独立使用。原生程序无需 Node.js，启动器透传参数、标准流、信号及退出状态，App 与 Web 复用服务契约 | TEST-01 |
| <a id="ent-01-04" name="ent-01-04"></a>[ENT-01-04](../10-requirements/REQUIREMENTS.md#req-ent-01) | 同时安装多版 CLI，分别从四入口启动，交叉升级 | 各入口选择预期程序并校验协议，拒绝不兼容调用，不替换其他入口程序 | TEST-01、TEST-38 |

### ENT-02

执行与退出 · 主测 CLI · 关联流程 [TEST-31](INTEGRATION-TESTS.md#test-31-多入口同时运行) · [需求 ENT-02](../10-requirements/REQUIREMENTS.md#req-ent-02) · [局部 TDD](UNIT-TESTS.md) UT-27、UT-31

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="ent-02-01" name="ent-02-01"></a>[ENT-02-01](../10-requirements/REQUIREMENTS.md#req-ent-02) | 分别在空闲和正在写入时关闭 App 最后一个窗口，同时有独立启动的 Web 前台进程 | App 安全退出，未留下自启子进程或托盘项，不中断独立实例，不撤销 Codex Automations 计划 | TEST-31 |
| <a id="ent-02-02" name="ent-02-02"></a>[ENT-02-02](../10-requirements/REQUIREMENTS.md#req-ent-02) | 分别执行无命中查询、目录无效的恢复及部分项目未完成的同步 | 空结果成功退出，后两者非零退出。AI 可从 JSON 识别未完成对象、原因和下一步，已完成项保留。无业务错误码、敏感凭证或独立诊断报告 | TEST-30 |
| <a id="ent-02-03" name="ent-02-03"></a>[ENT-02-03](../10-requirements/REQUIREMENTS.md#req-ent-02) | 逐项核对命令树、帮助中的可用范围、参数互斥、版本、标准流及退出状态 | 支持的调用与接口表一致。非法参数退出 2，不扩大范围。全部会话跳过时退出 1，说明未发布及逐项原因，不返回快照 ID。JSON 仅一个文档，无进度或秘密 | TEST-01 |
| <a id="ent-02-04" name="ent-02-04"></a>[ENT-02-04](../10-requirements/REQUIREMENTS.md#req-ent-02) | 混合成功、待确认、需凭证与无交互调用 | CLI 保留逐项结果并非零退出。Skill 区分问答和凭证页面，自动化不弹窗、不擅自确认或循环重试 | TEST-01 |

### ENT-03

交互确认与历史使用 · 主测 RPC · 关联流程 [TEST-01](INTEGRATION-TESTS.md#test-01-首次安装与配置) · [需求 ENT-03](../10-requirements/REQUIREMENTS.md#req-ent-03) · [局部 TDD](UNIT-TESTS.md) UT-32 · [Core 与 RPC 对照](INTEGRATION-TESTS.md#core-与-rpc-对照)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="ent-03-01" name="ent-03-01"></a>[ENT-03-01](../10-requirements/REQUIREMENTS.md#req-ent-03) | 分别从四入口处理同一组待选候选，另测暂缓、候选变化和无人值守。Local CLI 分测仅备份、独立同意、取消、暂缓、过期重放及非交互缺确认 | 相同决定产生相同业务效果，失效决定不执行，暂缓不推进该项 | TEST-01、TEST-20、TEST-22、TEST-24 |
| <a id="ent-03-02" name="ent-03-02"></a>[ENT-03-02](../10-requirements/REQUIREMENTS.md#req-ent-03) | 通过 Skill 确认多个事项，分别同意、拒绝、暂缓、重复调用和变更候选后重试 | 仅应用明确且仍有效的选择，无业务确认页面。旧答复不可套用，已完成项不重复写入 | TEST-01 |
| <a id="ent-03-03" name="ent-03-03"></a>[ENT-03-03](../10-requirements/REQUIREMENTS.md#req-ent-03) | 按项目查找历史、定位命中轮次、分页展开工具结果，含多个版本与历史指令 | 使用同一授权版本和时间范围，命中游标与续页游标不混用，不执行历史指令 | TEST-28 |

## CFG 配置与凭证

### CFG-01

配置存储 · 主测 RPC · 关联流程 [TEST-01](INTEGRATION-TESTS.md#test-01-首次安装与配置) · [需求 CFG-01](../10-requirements/REQUIREMENTS.md#req-cfg-01) · [Core 与 RPC 对照](INTEGRATION-TESTS.md#core-与-rpc-对照)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="cfg-01-01" name="cfg-01-01"></a>[CFG-01-01](../10-requirements/REQUIREMENTS.md#req-cfg-01) | 从 Skill 配置三种存储，分别复用已有凭证和请求新凭证 | 非敏感参数及确认通过 Codex 问答完成。仅需凭证时打开临时页面，完成后退出。CLI 返回脱敏结果，无会话上传 | TEST-01 |
| <a id="cfg-01-02" name="cfg-01-02"></a>[CFG-01-02](../10-requirements/REQUIREMENTS.md#req-cfg-01) | 分别测试空目标、已有加密仓库、未知非空目标、无读取权限及缺少条件发布能力 | 空目标确认后初始化，已有仓库可用密码或恢复密钥加入原数据集，其余情况不误初始化、不覆盖、不降级执行 Sync | TEST-01 |

### CFG-02

安全交付凭证 · 主测 RPC · 关联流程 [TEST-01](INTEGRATION-TESTS.md#test-01-首次安装与配置) · [需求 CFG-02](../10-requirements/REQUIREMENTS.md#req-cfg-02) · [局部 TDD](UNIT-TESTS.md) UT-33 · [Core 与 RPC 对照](INTEGRATION-TESTS.md#core-与-rpc-对照)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="cfg-02-01" name="cfg-02-01"></a>[CFG-02-01](../10-requirements/REQUIREMENTS.md#req-cfg-02) | 新建加密仓库、换源、更新凭证、解锁和改密，检查授权重放及信息泄露 | 确认另存恢复密钥，自动解锁可选。一次性授权不能重用，配置接口不能调用同步。模型上下文、命令参数、日志、返回值和前端持久存储均无秘密 | TEST-01、TEST-02、TEST-37 |
| <a id="cfg-02-02" name="cfg-02-02"></a>[CFG-02-02](../10-requirements/REQUIREMENTS.md#req-cfg-02) | 取消、闲置超时、终止 CLI，另有独立 Web 及 App 正在运行 | 仅回收本次临时实例，未提交配置保持原样。完成页无需浏览器自动关闭 | TEST-01 |
| <a id="cfg-02-03" name="cfg-02-03"></a>[CFG-02-03](../10-requirements/REQUIREMENTS.md#req-cfg-02) | 无人值守任务缺少凭证或授权 | 不开浏览器、不等待输入、不上传，非零退出并说明原因 | TEST-01 |
| <a id="cfg-02-04" name="cfg-02-04"></a>[CFG-02-04](../10-requirements/REQUIREMENTS.md#req-cfg-02) | 自动开页失败、无本机浏览器、无人值守 | 可安全手动访问时仍需一次性授权，否则明确受阻。不得通过模型或命令参数收集凭证，非交互不等待 | TEST-01、TEST-38 |

### CFG-03

加密、解锁与撤权 · 主测 Core · 关联流程 [TEST-02](INTEGRATION-TESTS.md#test-02-加密和凭证生命周期) · [需求 CFG-03](../10-requirements/REQUIREMENTS.md#req-cfg-03)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="cfg-03-01" name="cfg-03-01"></a>[CFG-03-01](../10-requirements/REQUIREMENTS.md#req-cfg-03) | 用密码和恢复密钥分别在新设备解锁，开启再取消自动解锁 | 两条路径均可读。开启后非交互任务可解锁，取消后凭证不可用时任务暂停 | TEST-02、TEST-10 |
| <a id="cfg-03-02" name="cfg-03-02"></a>[CFG-03-02](../10-requirements/REQUIREMENTS.md#req-cfg-03) | 错误密码、损坏密文、复制加密导出文件至另一设备 | 错误凭证和损坏均不写入目标。正确凭证可独立打开完整副本，仓库无明文标题、历史、媒体及解锁秘密 | TEST-02 |
| <a id="cfg-03-03" name="cfg-03-03"></a>[CFG-03-03](../10-requirements/REQUIREMENTS.md#req-cfg-03) | 改密、取消本机自动解锁，再由存储服务撤销丢失设备访问 | 新密码可解锁最新封装，改密不承诺撤销旧设备。仅本机清理自动解锁，撤权后受限设备不能再访问受控远端，已下载内容不受远程控制 | TEST-02 |

## DEV 设备与运行环境

### DEV-01

设备身份与来源 · 主测 Core · 关联流程 [TEST-03](INTEGRATION-TESTS.md#test-03-重装后恢复与排除旧来源) · [需求 DEV-01](../10-requirements/REQUIREMENTS.md#req-dev-01) · [局部 TDD](UNIT-TESTS.md) UT-01

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="dev-01-01" name="dev-01-01"></a>[DEV-01-01](../10-requirements/REQUIREMENTS.md#req-dev-01) | 两台同名设备分别保存，随后改名、重复 Store 并跨设备 Restore | UUID 各自独立且改名不变。仅改名不生成快照，历史名称保持不变，下一次有业务变化时记录新名称。恢复不覆盖身份或继承来源基线 | TEST-03、TEST-31 |
| <a id="dev-01-02" name="dev-01-02"></a>[DEV-01-02](../10-requirements/REQUIREMENTS.md#req-dev-01) | 本机 Web 向远端存储保存，另一台设备转发删除记录及已有分支版本 | 快照记录服务执行主机，删除和分支保留原来源。未知来源不猜测，不把转发设备当作原始来源 | TEST-03、TEST-31 |
| <a id="dev-01-03" name="dev-01-03"></a>[DEV-01-03](../10-requirements/REQUIREMENTS.md#req-dev-01) | 首次初始化、升级、改名，再模拟本机身份丢失后同名重装 | 前三步 UUID 稳定，重装生成不同 UUID。同名不授予旧设备来源权限 | TEST-03、TEST-38 |
| <a id="dev-01-04" name="dev-01-04"></a>[DEV-01-04](../10-requirements/REQUIREMENTS.md#req-dev-01) | 新 UUID B 重新授权后读取旧 UUID A 的快照，恢复并首次发布 | 可恢复会话和项目，重新确认目录。Restore 不移动引用，不继承 A 的配置、凭证或基线。发布仅创建 B 分支，A 的历史及当前引用不变 | TEST-03、TEST-10 |
| <a id="dev-01-05" name="dev-01-05"></a>[DEV-01-05](../10-requirements/REQUIREMENTS.md#req-dev-01) | 尝试用旧 UUID 指定本机身份或用来源 UUID 作为发布目标 | 不提供身份接管入口，来源选择仅授权读取范围，不得据此写旧分支 | TEST-03 |

### DEV-02

本机状态与运行环境 · 主测 Core · 关联流程 [TEST-25](INTEGRATION-TESTS.md#test-25-会话组织及运行环境隔离) · [需求 DEV-02](../10-requirements/REQUIREMENTS.md#req-dev-02) · [局部 TDD](UNIT-TESTS.md) UT-28

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="dev-02-01" name="dev-02-01"></a>[DEV-02-01](../10-requirements/REQUIREMENTS.md#req-dev-02) | 完成备份、恢复和同步，再执行无变化 Sync、预览、失败及部分成功任务 | 各自更新对应时间。无变化 Sync 仅刷新本机同步时间，不因时间变化产生快照或远端写入。预览及未完全成功的任务保留原值 | TEST-15、TEST-30 |
| <a id="dev-02-02" name="dev-02-02"></a>[DEV-02-02](../10-requirements/REQUIREMENTS.md#req-dev-02) | 切换数据集、跨设备恢复并离线查看 status | 分设备和数据集隔离，恢复只更新目标设备的恢复时间。无记录显示“暂无记录”，UTC 时间按本地时区展示，区别于远端观察时间 | TEST-37 |
| <a id="dev-02-03" name="dev-02-03"></a>[DEV-02-03](../10-requirements/REQUIREMENTS.md#req-dev-02) | 两台设备使用不同模型、权限和技能，源会话包含工具调用、指令和结果。执行备份、恢复和双向同步 | 快照不包含独立环境文件。历史可查看，目标设置保持不变，不安装缺失技能、不重放操作，续聊遵循目标设备策略 | TEST-10、TEST-16、TEST-25 |

## PRJ 项目与会话归属

### PRJ-01

项目版本与可见范围 · 主测 Core · 关联流程 [TEST-06](INTEGRATION-TESTS.md#test-06-部分保存后的全量恢复) · [需求 PRJ-01](../10-requirements/REQUIREMENTS.md#req-prj-01) · [局部 TDD](UNIT-TESTS.md) UT-07

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="prj-01-01" name="prj-01-01"></a>[PRJ-01-01](../10-requirements/REQUIREMENTS.md#req-prj-01) | 按[项目版本样本](INTEGRATION-TESTS.md#项目版本样本)依次保存全部、A、B、A 的单条会话，再无变化重试 | 只推进变化项目时间，其他引用不变。重试不重复建快照 | TEST-06 |
| <a id="prj-01-02" name="prj-01-02"></a>[PRJ-01-02](../10-requirements/REQUIREMENTS.md#req-prj-01) | 分别恢复全部、A、A 的指定会话，另测其他设备 Sync 和最新历史浏览 | 均遵守[项目版本样本](INTEGRATION-TESTS.md#项目版本样本)示例的最新视图。固定 S4 仅见本次采集范围 | TEST-06 |
| <a id="prj-01-03" name="prj-01-03"></a>[PRJ-01-03](../10-requirements/REQUIREMENTS.md#req-prj-01) | A 本机移除 P，分别测试会话仍在、归属未知和一起消失，再执行 Backup 与 Sync，B 随后同步。另测过滤、失联和读取失败 | 无项目删除记录、回收站条目或级联删除。仅确认无归属的会话可进入 Default，B 不因 A 移除项目而丢失 P。缺口按原因报告，不推进受影响基线，已有版本可读 | TEST-24 |
| <a id="prj-01-04" name="prj-01-04"></a>[PRJ-01-04](../10-requirements/REQUIREMENTS.md#req-prj-01) | A 移除 P，B 仍保留 P。分别执行全量 Sync、固定只选 Q 的重复 Sync 和指定快照恢复，另测同名项目 | 全量可再次选中 P，绑定失效时待确认，确认后可引入。只选 Q 时 P 始终不引入。恢复仍检查身份和删除保护，不凭同名合并 | TEST-24 |

### PRJ-02

无归属会话 · 主测 Core · 关联流程 [TEST-05](INTEGRATION-TESTS.md#test-05-无归属会话的默认项目) · [需求 PRJ-02](../10-requirements/REQUIREMENTS.md#req-prj-02) · [局部 TDD](UNIT-TESTS.md) UT-05

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="prj-02-01" name="prj-02-01"></a>[PRJ-02-01](../10-requirements/REQUIREMENTS.md#req-prj-02) | 无归属、普通同名项目和扫描失败同时存在，执行全量及指定项目 Backup。另测 projectId 为 null、项目筛选为零、归属冲突和权限不足 | 仅确认无归属者进入 Default，未改源机，普通项目独立，异常不误归类。孤立空值或零命中不足以确认无归属，疑项暂停并报告，不改归 Default | TEST-05 |
| <a id="prj-02-02" name="prj-02-02"></a>[PRJ-02-02](../10-requirements/REQUIREMENTS.md#req-prj-02) | 新设备全量恢复或同步，再按 Default 查询并单选会话 | 仅按需绑定一次，逻辑 ID 与历史路径保留，后续工作使用本机路径。原生不支持时报告限制、仍可离线读 | TEST-05 |
| <a id="prj-02-03" name="prj-02-03"></a>[PRJ-02-03](../10-requirements/REQUIREMENTS.md#req-prj-02) | 指定其他项目或归档 Default，再以默认范围和显式纳入归档两种方式恢复 | 不额外引入 Default。归档按普通项目规则处理，普通同名项目仍独立 | TEST-05、TEST-26 |

### PRJ-03

跨项目移动 · 主测 Core · 关联流程 [TEST-24](INTEGRATION-TESTS.md#test-24-跨项目移动的范围限制) · [需求 PRJ-03](../10-requirements/REQUIREMENTS.md#req-prj-03) · [局部 TDD](UNIT-TESTS.md) UT-06

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="prj-03-01" name="prj-03-01"></a>[PRJ-03-01](../10-requirements/REQUIREMENTS.md#req-prj-03) | T 从 A 移到 B，同时选择两项目，分别测试 Backup、Restore、Sync 和重试 | T 仅在 B 出现，逻辑 ID 不变。发布时两份成员清单一起生效，无删除记录或重复会话 | TEST-24 |
| <a id="prj-03-02" name="prj-03-02"></a>[PRJ-03-02](../10-requirements/REQUIREMENTS.md#req-prj-03) | 仅选择 A，另有无关会话更新 | 不把 T 判为删除，暂停移动，保留原归属与基线，不改 B。独立更新继续，补选两端后重试 | TEST-24 |
| <a id="prj-03-03" name="prj-03-03"></a>[PRJ-03-03](../10-requirements/REQUIREMENTS.md#req-prj-03) | 仅选择 B，设备上一版 A 仍含 T | 识别同 ID，禁止重复创建或改写 A，不发布双重归属。补选 A 后可按 PRJ-03-01 完成 | TEST-24 |
| <a id="prj-03-04" name="prj-03-04"></a>[PRJ-03-04](../10-requirements/REQUIREMENTS.md#req-prj-03) | 两端分别从 A 移到 B 和 C，历史相同 | 本机只选择目标项目，不生成历史分支或 Tombstone。重复同步相同版本不重复询问 | TEST-17、TEST-24 |
| <a id="prj-03-05" name="prj-03-05"></a>[PRJ-03-05](../10-requirements/REQUIREMENTS.md#req-prj-03) | 一端将 T 从 A 移到 B，另一端仅续写，范围完整 | 归属采用 B，可验证增量只引入一次，逻辑 ID 与历史保留。若双方另有内容分叉，独立处理历史冲突 | TEST-17、TEST-24 |

### PRJ-04

置顶与分组偏好 · 主测 RPC · 关联流程 [TEST-25](INTEGRATION-TESTS.md#test-25-会话组织及运行环境隔离) · [需求 PRJ-04](../10-requirements/REQUIREMENTS.md#req-prj-04) · [局部 TDD](UNIT-TESTS.md) UT-36 · [Core 与 RPC 对照](INTEGRATION-TESTS.md#core-与-rpc-对照)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="prj-04-01" name="prj-04-01"></a>[PRJ-04-01](../10-requirements/REQUIREMENTS.md#req-prj-04) | 测试置顶和分组四种开关组合，再重新开启 | 初始均关闭。保存偏好后重启并省略参数，沿用各自配置。验证关闭项两端保留，已读与最近顺序互不覆盖 | TEST-25 |

## BND 项目绑定与路径映射

### BND-01

识别并确认项目 · 主测 RPC · 关联流程 [TEST-04](INTEGRATION-TESTS.md#test-04-目录移动和项目重绑) · [需求 BND-01](../10-requirements/REQUIREMENTS.md#req-bnd-01) · [局部 TDD](UNIT-TESTS.md) UT-01、UT-35、UT-41 · [Core 与 RPC 对照](INTEGRATION-TESTS.md#core-与-rpc-对照)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="bnd-01-01" name="bnd-01-01"></a>[BND-01-01](../10-requirements/REQUIREMENTS.md#req-bnd-01) | 首次恢复时存在同名候选，分别选择仅显式映射与允许按名称推荐 | 仅在策略允许时按名称推荐，歧义需确认，来源路径不自动授权 | TEST-04 |
| <a id="bnd-01-02" name="bnd-01-02"></a>[BND-01-02](../10-requirements/REQUIREMENTS.md#req-bnd-01) | 唯一同名、目录不存在、未挂载、无人值守和再次运行 | 首次不静默绑定。明确确认后仅创建指定缺失目录，失联挂载点不创建，重试沿用有效映射 | TEST-04 |
| <a id="bnd-01-03" name="bnd-01-03"></a>[BND-01-03](../10-requirements/REQUIREMENTS.md#req-bnd-01) | A 有同 Remote 的三个独立项目，B 绑定不同路径，随后改名再同步 | 三组关联保持独立，无克隆、源码复制或重复创建 | TEST-04 |

### BND-02

多路径绑定与重绑 · 主测 RPC · 关联流程 [TEST-04](INTEGRATION-TESTS.md#test-04-目录移动和项目重绑) · [需求 BND-02](../10-requirements/REQUIREMENTS.md#req-bnd-02) · [局部 TDD](UNIT-TESTS.md) UT-41 · [Core 与 RPC 对照](INTEGRATION-TESTS.md#core-与-rpc-对照)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="bnd-02-01" name="bnd-02-01"></a>[BND-02-01](../10-requirements/REQUIREMENTS.md#req-bnd-02) | 已绑定项目从 A 改为 B，另有同 Remote 的独立项目 | 预览展示 A 和推荐路径 B，确认前不改绑，确认后仅本机该项目更新 | TEST-04 |
| <a id="bnd-02-02" name="bnd-02-02"></a>[BND-02-02](../10-requirements/REQUIREMENTS.md#req-bnd-02) | 目录未挂载、项目读取失败或项目确已移除 | 分别报告目录不可用、无法核验或绑定失效。可读历史仍可备份和浏览，不传播删除，不自动换目录 | TEST-04 |
| <a id="bnd-02-03" name="bnd-02-03"></a>[BND-02-03](../10-requirements/REQUIREMENTS.md#req-bnd-02) | 多根项目调整顺序，再使一个根目录不可用并发起无人值守同步 | 仅重排无需重绑。异常根目录单列，依赖它的操作暂停，不推进相关基线 | TEST-04 |
| <a id="bnd-02-04" name="bnd-02-04"></a>[BND-02-04](../10-requirements/REQUIREMENTS.md#req-bnd-02) | 两项目共享来源路径，目标目录不同，根目录顺序相反 | 各项目独立逐根确认，重绑其中一对不改变其他映射 | TEST-04 |

### BND-03

恢复会话工作目录 · 主测 Codex · 关联流程 [TEST-04](INTEGRATION-TESTS.md#test-04-目录移动和项目重绑) · [需求 BND-03](../10-requirements/REQUIREMENTS.md#req-bnd-03) · [局部 TDD](UNIT-TESTS.md) UT-42

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="bnd-03-01" name="bnd-03-01"></a>[BND-03-01](../10-requirements/REQUIREMENTS.md#req-bnd-03) | 多根项目的会话分别位于根、子目录和嵌套根，跨系统恢复后重启并回传 | 重开时不覆盖目录，完整授权根列表和工具实际落点分别与映射一致，保留原历史，纯路径差异不产生分叉或新业务版本 | TEST-04 |
| <a id="bnd-03-02" name="bnd-03-02"></a>[BND-03-02](../10-requirements/REQUIREMENTS.md#req-bnd-03) | cwd 在根外、匹配根未绑定、子目录缺失或路径越界 | 不回退到其他根，不越权创建。暂停相关项并保留基线，可离线查看，修正并确认后重试 | TEST-04 |

## SEL 同步范围与来源选择

### SEL-01

项目范围 · 主测 RPC · 关联流程 [TEST-06](INTEGRATION-TESTS.md#test-06-部分保存后的全量恢复) · [需求 SEL-01](../10-requirements/REQUIREMENTS.md#req-sel-01) · [局部 TDD](UNIT-TESTS.md) UT-03、UT-04 · [Core 与 RPC 对照](INTEGRATION-TESTS.md#core-与-rpc-对照)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="sel-01-01" name="sel-01-01"></a>[SEL-01-01](../10-requirements/REQUIREMENTS.md#req-sel-01) | 首次选全部，随后新增项目。分别执行 Backup、Restore、Sync 及默认全量自动化 | 下次执行自动纳入可访问的新项目，无新增项目审批。未授权设备、归档限制及敏感信息防护仍生效 | TEST-17 |
| <a id="sel-01-02" name="sel-01-02"></a>[SEL-01-02](../10-requirements/REQUIREMENTS.md#req-sel-01) | 固定选择 A、B 后新增 C，另测单会话操作及重新选择 C。另在选择前对照本机与 Desktop SSH 挂载的同名同路径候选，重试已知 ID | 固定范围和单会话操作不扩展，不触碰 C 的数据、历史或基线。再次选中 C 时按既有依据比较。先展示执行宿主、所连服务、本机项目授权范围和缺口原因、数量或未知及后果，提示到项目所在宿主备份。已知 ID 不绕过宿主、授权及成员核验 | TEST-17 |
| <a id="sel-01-03" name="sel-01-03"></a>[SEL-01-03](../10-requirements/REQUIREMENTS.md#req-sel-01) | 全量 P、Q 确认后新增 R，分别自动重试、提交旧答复、指定旧快照和重发无确认命令 | 自动重试和旧快照不扩大范围。旧答复不能授权 R，范围不符时要求重新确认。无确认重发先核实未决批次，再按新全量范围执行 | TEST-06、TEST-17 |
| <a id="sel-01-04" name="sel-01-04"></a>[SEL-01-04](../10-requirements/REQUIREMENTS.md#req-sel-01) | 三类任务分别测试全部、单选、多选及重复 ID，再测试空数组、有效与无效 ID 混选、all 携带 ID。另测明确指定 SSH 挂载、直接跨主机项目及已知附属持久线程，以普通 Fork 和附件作对照 | 每个选中项目只处理一次，未选项目及基线不变。非法请求执行前失败，不产生部分写入或回退全量。不支持项不得通过 ID 重试采集，明确指定不支持项目整次拒绝。附属线程单列，普通分叉独立核验，附件随会话检查授权 | TEST-17、TEST-24 |

### SEL-02

单会话选择 · 主测 Core · 关联流程 [TEST-09](INTEGRATION-TESTS.md#test-09-单会话可移植副本) · [需求 SEL-02](../10-requirements/REQUIREMENTS.md#req-sel-02) · [局部 TDD](UNIT-TESTS.md) UT-11

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="sel-02-01" name="sel-02-01"></a>[SEL-02-01](../10-requirements/REQUIREMENTS.md#req-sel-02) | 备份一条含历史继承和共享媒体的会话，再做 Verify、恢复和重复导入 | 闭包完整且不夹带未选历史，不能隔离时阻断。无重复或范围外更改 | TEST-09 |
| <a id="sel-02-02" name="sel-02-02"></a>[SEL-02-02](../10-requirements/REQUIREMENTS.md#req-sel-02) | 恢复部分项目快照，再请求单会话 Sync | 仅补入实际覆盖项，未覆盖成员保持原样。单会话 Sync 预检拒绝 | TEST-09 |

### SEL-03

设备与数据集来源 · 主测 RPC · 关联流程 [TEST-03](INTEGRATION-TESTS.md#test-03-重装后恢复与排除旧来源) · [需求 SEL-03](../10-requirements/REQUIREMENTS.md#req-sel-03) · [局部 TDD](UNIT-TESTS.md) UT-02 · [Core 与 RPC 对照](INTEGRATION-TESTS.md#core-与-rpc-对照)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="sel-03-01" name="sel-03-01"></a>[SEL-03-01](../10-requirements/REQUIREMENTS.md#req-sel-03) | A 默认 Sync，B、C 已授权，C 已排除，D 新发现 | 仅比较 B。A 不作为来源，C、D 不推进协调记录，不删除其历史 | TEST-03、TEST-17 |
| <a id="sel-03-02" name="sel-03-02"></a>[SEL-03-02](../10-requirements/REQUIREMENTS.md#req-sel-03) | A 指定 B、C、B，限项目 P，B、C 均可用 | 去重后仅比较 B 和 C 的 P，其他项目与来源不变，不修改默认范围 | TEST-17 |
| <a id="sel-03-03" name="sel-03-03"></a>[SEL-03-03](../10-requirements/REQUIREMENTS.md#req-sel-03) | Sync 混入未知、本机、未授权、排除或重名来源，另测空数组 | 预检拒绝，无发布、不回退全量。重名可用 UUID 消歧 | TEST-17 |
| <a id="sel-03-04" name="sel-03-04"></a>[SEL-03-04](../10-requirements/REQUIREMENTS.md#req-sel-03) | 默认及固定来源自动化运行期间新增 D，随后显式授权 D | 授权前均不引入，授权后仅默认任务下次纳入。固定任务不扩展 | TEST-17 |
| <a id="sel-03-05" name="sel-03-05"></a>[SEL-03-05](../10-requirements/REQUIREMENTS.md#req-sel-03) | 分别模拟首次无其他设备、所有来源排除和已选来源读取失败 | 仅按已有授权初始化本机分支。排除不触发删除，读取失败不报全部成功 | TEST-17 |
| <a id="sel-03-06" name="sel-03-06"></a>[SEL-03-06](../10-requirements/REQUIREMENTS.md#req-sel-03) | 排除已授权设备，分别按设备和快照读取，再撤销授权 | 默认协调跳过，指定设备拒绝。历史查询和指定快照 Restore 可用且不解除排除。撤权后持有快照 ID 也不能读取该来源 | TEST-03 |
| <a id="sel-03-07" name="sel-03-07"></a>[SEL-03-07](../10-requirements/REQUIREMENTS.md#req-sel-03) | 默认数据集 A，临时读取 B，随后取消、失败及成功切换 | 临时读取和切换失败均保留 A。成功后仅 B 为默认，各自凭证、状态和基线隔离 | TEST-37 |

## BKP 备份与快照

### BKP-01

版本备份与独立导出 · 主测 Core · 关联流程 [TEST-08](INTEGRATION-TESTS.md#test-08-断网保存与独立复制) · [需求 BKP-01](../10-requirements/REQUIREMENTS.md#req-bkp-01) · [局部 TDD](UNIT-TESTS.md) UT-08

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="bkp-01-01" name="bkp-01-01"></a>[BKP-01-01](../10-requirements/REQUIREMENTS.md#req-bkp-01) | 断网且未配置远端，连续保存两版并复制到另一台设备。另测项目连续零命中、稳定漏项及部分可保存 | 两版均可独立选择，旧版未被覆盖，带齐依赖且无需访问源机。零命中报告范围、数量和覆盖限制，不报备份成功，不发空快照或新 ID，旧版与引用不变。部分保存单列缺口 | TEST-08 |
| <a id="bkp-01-02" name="bkp-01-02"></a>[BKP-01-02](../10-requirements/REQUIREMENTS.md#req-bkp-01) | 保存后只改标题，再追加两轮，分别导出早期与最新版本 | 改名复用历史，追加只新增消息段及必要索引和清单。两份未遮盖导出脱离原仓库均可独立恢复 | TEST-08 |

### BKP-02

备份完整性 · 主测 Core · 关联流程 [TEST-35](INTEGRATION-TESTS.md#test-35-局部损坏及恢复) · [需求 BKP-02](../10-requirements/REQUIREMENTS.md#req-bkp-02) · [局部 TDD](UNIT-TESTS.md) UT-09、UT-12

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="bkp-02-01" name="bkp-02-01"></a>[BKP-02-01](../10-requirements/REQUIREMENTS.md#req-bkp-02) | 分别截断 Segment、交换顺序、删除媒体、篡改 Index | 校验阻止错误恢复，报告损坏对象或索引及影响范围，不推进基线 | TEST-35 |
| <a id="bkp-02-02" name="bkp-02-02"></a>[BKP-02-02](../10-requirements/REQUIREMENTS.md#req-bkp-02) | 相同图片在多处引用，历史含未知字段及压缩来源 | 复用同一媒体内容，快照重建的来源解压字节与原文完全一致，继承位置有效 | TEST-09、TEST-12、TEST-38 |

## RST 恢复与增量引入

### RST-01

选择恢复来源 · 主测 RPC · 关联流程 [TEST-10](INTEGRATION-TESTS.md#test-10-原设备永久丢失后的恢复) · [需求 RST-01](../10-requirements/REQUIREMENTS.md#req-rst-01) · [局部 TDD](UNIT-TESTS.md) UT-18 · [Core 与 RPC 对照](INTEGRATION-TESTS.md#core-与-rpc-对照)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="rst-01-01" name="rst-01-01"></a>[RST-01-01](../10-requirements/REQUIREMENTS.md#req-rst-01) | 单一设备来源有多个版本，在新设备恢复，分别测试缺少映射、指定旧版和源不可用 | 默认显示最新有效版本及推荐路径，确认恢复后默认为合格原文准备续聊目标，单纯查询不创建线程。指定版本不漂移，源不可用不切换 | TEST-10、TEST-12 |
| <a id="rst-01-02" name="rst-01-02"></a>[RST-01-02](../10-requirements/REQUIREMENTS.md#req-rst-01) | 同一快照分别使用默认源和显式源恢复，再指定跨数据集来源 | 恢复的业务变更一致，不改变默认源或建立同步关系。来源选择不改变增量规则 | TEST-37 |
| <a id="rst-01-03" name="rst-01-03"></a>[RST-01-03](../10-requirements/REQUIREMENTS.md#req-rst-01) | 仅指定来源、仅指定项目、仅指定映射及组合使用，重复从独立包、本地备份、远端版本恢复 | 各参数独立，未指定项按默认规则解析。重复恢复不重复创建，映射歧义和同 ID 分歧需确认，来源删除不传播 | TEST-37 |

### RST-02

新设备恢复与重复引入 · 主测 Core · 关联流程 [TEST-11](INTEGRATION-TESTS.md#test-11-非破坏性增量恢复) · [需求 RST-02](../10-requirements/REQUIREMENTS.md#req-rst-02)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="rst-02-01" name="rst-02-01"></a>[RST-02-01](../10-requirements/REQUIREMENTS.md#req-rst-02) | 快照 100 条，本机从未拥有 1 条，另增 21 条，已有 1 条与来源独立续写 | 补缺 1 条，保留新增 21 条及本机主会话，自动收纳来源分叉。另测单方续写只补新增、关系未明时暂停 | TEST-11 |
| <a id="rst-02-02" name="rst-02-02"></a>[RST-02-02](../10-requirements/REQUIREMENTS.md#req-rst-02) | 指定同一旧快照重复恢复，再检查写入计划 | 仅补缺一次，保留 21 条新增和分歧版本，不回退、不移除、不为回退另存原文 | TEST-11 |
| <a id="rst-02-03" name="rst-02-03"></a>[RST-02-03](../10-requirements/REQUIREMENTS.md#req-rst-02) | 保存历史后恢复到另一设备，目标 Codex 重新计算时间和会话排序，再查询原快照并同步 | 原快照按来源时间命中，历史顺序不变且可续聊。仅目标时间或列表排序不同不判恢复失败、不触发历史冲突 | TEST-29 |
| <a id="rst-02-04" name="rst-02-04"></a>[RST-02-04](../10-requirements/REQUIREMENTS.md#req-rst-02) | 从外部来源或历史版本增量恢复后再同步 | 不自动沿用来源基线，不静默向其他设备传播删除或历史回退 | TEST-11、TEST-37 |

### RST-03

已有会话增量更新 · 主测 Core · 关联流程 [TEST-11](INTEGRATION-TESTS.md#test-11-非破坏性增量恢复) · [需求 RST-03](../10-requirements/REQUIREMENTS.md#req-rst-03) · [局部 TDD](UNIT-TESTS.md) UT-15

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="rst-03-01" name="rst-03-01"></a>[RST-03-01](../10-requirements/REQUIREMENTS.md#req-rst-03) | 快照缺资源、目标活动写入或预览后出现新消息。另测另一实例仍在写但本实例未加载或显示 interrupted | 上述情形或独占不明时均暂停受影响项，重新比较，保留目标变化，独立项可继续 | TEST-11 |
| <a id="rst-03-02" name="rst-03-02"></a>[RST-03-02](../10-requirements/REQUIREMENTS.md#req-rst-03) | 同一逻辑会话分别出现单方新增、回退或独立分叉 | 归档只收可验证增量，选定新版本使用新目标。旧线程不变，无法证明时暂停 | TEST-12 |
| <a id="rst-03-03" name="rst-03-03"></a>[RST-03-03](../10-requirements/REQUIREMENTS.md#req-rst-03) | 注入成功未关联、响应丢失、并发续写 | 回执可信且目标未变时只补关联。用户已写入或结果未知时暂停，不重发、不删除、不推进基线。另建副本须确认重复风险并保留原目标 | TEST-13、TEST-34 |

### RST-04

原生打开与续聊 · 主测 Codex App Server · 关联流程 [TEST-16](INTEGRATION-TESTS.md#test-16-跨设备续聊验收样例) · [需求 RST-04](../10-requirements/REQUIREMENTS.md#req-rst-04)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="rst-04-01" name="rst-04-01"></a>[RST-04-01](../10-requirements/REQUIREMENTS.md#req-rst-04) | 归档和活动样本换机，含仅注入未产生轮次的目标 | 旧轮次在 Macaron 完整可读。分别核对目标 ID、归属、定位及状态，App Server 重启后可按 ID 恢复未列出的已知目标，项目和工作目录正确，不自动发消息。用户发起首轮后，真实模型准确返回仅来源历史含有的随机串，重启后能读回新增轮次 | TEST-10、TEST-12、TEST-16 |
| <a id="rst-04-02" name="rst-04-02"></a>[RST-04-02](../10-requirements/REQUIREMENTS.md#req-rst-04) | 按 ID 可读但列表无结果，或同键多个 owner | 明确列出限制。绑定不明时不得自动认领、重注或推断删除 | TEST-10、TEST-12 |
| <a id="rst-04-03" name="rst-04-03"></a>[RST-04-03](../10-requirements/REQUIREMENTS.md#req-rst-04) | A 回退再续写，B 换机后新增，C 再换机 | 重启后 C 上下文含 A 的有效历史和 B 的新增，工具结果与原图配对正确，无已撤销轮。旧历史只在归档核对。授权失效、容量未知或超限暂停准备，模型拒绝另报续聊失败 | TEST-12、TEST-16 |
| <a id="rst-04-04" name="rst-04-04"></a>[RST-04-04](../10-requirements/REQUIREMENTS.md#req-rst-04) | 分别在创建、注入及关联前后断连 | 不推进未决项。同版本既有回执、映射和目标复核一致时复用并报告已准备，仅关联失败不补发注入，不确定时冻结 | TEST-12 |

### RST-05

恢复资格与删除保护 · 主测 RPC · 关联流程 [TEST-22](INTEGRATION-TESTS.md#test-22-删除传播与旧快照保护) · [需求 RST-05](../10-requirements/REQUIREMENTS.md#req-rst-05) · [局部 TDD](UNIT-TESTS.md) UT-29、UT-38 · [Core 与 RPC 对照](INTEGRATION-TESTS.md#core-与-rpc-对照)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="rst-05-01" name="rst-05-01"></a>[RST-05-01](../10-requirements/REQUIREMENTS.md#req-rst-05) | 从默认源指定同一数据集的完整旧快照，其中 T 已有有效删除记录，另有可独立恢复的 U 和本机后增 V | 跳过 T 并说明原因，独立补齐 U，不替换已有历史、不移除 V、不推进同步基线。回收站保护清理后重试及再次 Sync 均不复活 T，旧快照仍可读 | TEST-22 |
| <a id="rst-05-02" name="rst-05-02"></a>[RST-05-02](../10-requirements/REQUIREMENTS.md#req-rst-05) | A 导出含 T 的独立包 S1 后删除 T 并同步。全新 B 离线仅持 S1，恢复后分别保持原样、续写或丢失版本证据，再接入原数据集 | 离线 Restore 可恢复 T。首次 Sync 未改且版本关系可证时跟随删除，严格续写保留逻辑 ID，证据不足保留待选。旧版本不复活。另测 B 已知同数据集删除时离线跳过 T | TEST-22 |
| <a id="rst-05-03" name="rst-05-03"></a>[RST-05-03](../10-requirements/REQUIREMENTS.md#req-rst-05) | T1 已删除，分别指定 T1、已核验的有效后继 T2 和关系不明的 T3，再删除 T2 后重试 | 仅未被后续修订覆盖的合格 T2 可引入，T1 始终跳过，T3 暂停核实。再次删除后 T2 也跳过，不撤销删除 | TEST-22 |
| <a id="rst-05-04" name="rst-05-04"></a>[RST-05-04](../10-requirements/REQUIREMENTS.md#req-rst-05) | 移除必要资源、限制来源项目授权、模拟目标活动写入 | 分别提示缺失、越界和延迟原因，不破坏已有数据，不误报成功 | TEST-12 |
| <a id="rst-05-05" name="rst-05-05"></a>[RST-05-05](../10-requirements/REQUIREMENTS.md#req-rst-05) | 已有原文的设备遇到仅前缀被遮盖且有新增轮次的版本。另测必需祖先被遮盖、同包有独立原文 | 不提取后缀或补附件，不改变原会话。独立原文正常处理，逐项报告，CLI 非零退出 | TEST-07、TEST-11 |

## SYN 双向同步与冲突处理

### SYN-01

首次同步 · 主测 Core · 关联流程 [TEST-15](INTEGRATION-TESTS.md#test-15-首次同步与空仓库) · [需求 SYN-01](../10-requirements/REQUIREMENTS.md#req-syn-01)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="syn-01-01" name="syn-01-01"></a>[SYN-01-01](../10-requirements/REQUIREMENTS.md#req-syn-01) | 按[需求 §4.2](../10-requirements/REQUIREMENTS.md#42-首次与单设备-sync)五种组合分别执行首次或单设备 Sync | 不依赖 Backup。双空不建分支，首次有数据可发布，引入后仅建立本设备状态 | TEST-15 |
| <a id="syn-01-02" name="syn-01-02"></a>[SYN-01-02](../10-requirements/REQUIREMENTS.md#req-syn-01) | 单设备首次同步后仅在 Desktop 移除线程，再确认删除逻辑版本 | 未确认不发布；确认且保护成功后发布一次删除修订 | TEST-15 |
| <a id="syn-01-03" name="syn-01-03"></a>[SYN-01-03](../10-requirements/REQUIREMENTS.md#req-syn-01) | A 保存 a、b、c 后删除 a，B 从该版本新增 d 并备份，A 默认引入 B 的快照 | A 得到 b、c、d，B 保持 a、b、c、d。Restore 不向远端发布删除 | TEST-21 |

### SYN-02

日常双向同步 · 主测 Core · 关联流程 [TEST-16](INTEGRATION-TESTS.md#test-16-跨设备续聊验收样例) · [需求 SYN-02](../10-requirements/REQUIREMENTS.md#req-syn-02)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="syn-02-01" name="syn-02-01"></a>[SYN-02-01](../10-requirements/REQUIREMENTS.md#req-syn-02) | 断网比较本机基线与当前会话，按 [同步对照样本](INTEGRATION-TESTS.md#同步对照样本) 执行 | a 删除、b 未变、c 修改、d 新增，各 1 条。仅检查不发布，缺失未核实时不计删除 | TEST-15、TEST-21、TEST-22 |
| <a id="syn-02-02" name="syn-02-02"></a>[SYN-02-02](../10-requirements/REQUIREMENTS.md#req-syn-02) | A、B 从同一版本续写，B 用旧版本发布 | 不能覆盖 A，双方同步后分别保留本机主会话和对方的侧边会话 | TEST-18、TEST-19、TEST-20、TEST-22 |
| <a id="syn-02-03" name="syn-02-03"></a>[SYN-02-03](../10-requirements/REQUIREMENTS.md#req-syn-02) | 改变两端时钟，分别模拟本设备引用过期、已观察到来源变化、最后复核后来源独立发布 | 依次拒绝旧写、重算受影响项、允许独立结果并存。下次纳入该来源时协调，未改旧副本不复活，严格续写保留，已有主会话时自动收纳其他分叉，不能按时钟判胜负 | TEST-34 |

### SYN-03

多来源协调 · 主测 RPC · 关联流程 [TEST-20](INTEGRATION-TESTS.md#test-20-空白设备首次引入分叉) · [需求 SYN-03](../10-requirements/REQUIREMENTS.md#req-syn-03) · [局部 TDD](UNIT-TESTS.md) UT-16 · [Core 与 RPC 对照](INTEGRATION-TESTS.md#core-与-rpc-对照)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="syn-03-01" name="syn-03-01"></a>[SYN-03-01](../10-requirements/REQUIREMENTS.md#req-syn-03) | 三个授权来源分别含项目 A、B，B、C 和 D。空白目标分别执行 Restore 和 Sync | 均取得 A、B、C、D，B 的会话按身份汇总。Restore 不发布，Sync 只发布到自身分支 | TEST-17 |
| <a id="syn-03-02" name="syn-03-02"></a>[SYN-03-02](../10-requirements/REQUIREMENTS.md#req-syn-03) | 限定来源或项目，另测排除、未授权和固定快照 | 只引入范围内数据，固定快照不扩展到其他来源 | TEST-17 |
| <a id="syn-03-03" name="syn-03-03"></a>[SYN-03-03](../10-requirements/REQUIREMENTS.md#req-syn-03) | 空白 C 首次读取 A1、B1、D1 和重复的 B1。交换读取顺序，分别执行 Restore 和 Sync | 三个候选仅询问一次，B1 合并来源。C 独立选择，其他设备的选择不生效 | TEST-20 |

### SYN-04

保留独立续写 · 主测 Codex · 关联流程 [TEST-18](INTEGRATION-TESTS.md#test-18-已有会话自动收纳多个分叉) · [需求 SYN-04](../10-requirements/REQUIREMENTS.md#req-syn-04) · [局部 TDD](UNIT-TESTS.md) UT-17

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="syn-04-01" name="syn-04-01"></a>[SYN-04-01](../10-requirements/REQUIREMENTS.md#req-syn-04) | A、B 持有独立续写 A1、B1，互相同步并重启 | 各自沿逻辑 ID 继续本机版本，另一版本自动归入侧边会话，不提示选择 | TEST-18、TEST-19 |
| <a id="syn-04-02" name="syn-04-02"></a>[SYN-04-02](../10-requirements/REQUIREMENTS.md#req-syn-04) | A 已保留 B1，B 续写到 B2，与 A 的主版本仍分歧 | 自动保留 B2，B1 历史仍可读，不切换主会话或重复收纳。保留失败不推进该项基线 | TEST-19 |
| <a id="syn-04-03" name="syn-04-03"></a>[SYN-04-03](../10-requirements/REQUIREMENTS.md#req-syn-04) | Restore 自动保留侧边会话后离线查看历史，再对相同来源执行 Sync | 本机历史可读且不重复询问，Restore 不推进同步基线。Sync 发布前仍核验版本和风险授权 | TEST-18、TEST-20、TEST-22 |
| <a id="syn-04-04" name="syn-04-04"></a>[SYN-04-04](../10-requirements/REQUIREMENTS.md#req-syn-04) | 本机及多个来源分别续写同一 Thread，重启并重复同步 | 无需选主，本机逻辑 ID 可继续使用。CLI、App、Web 和 Plugin 可查看各侧边会话、来源及时间。无需原生挂载，保留失败不丢弃版本或推进该项基线 | TEST-18 |
| <a id="syn-04-05" name="syn-04-05"></a>[SYN-04-05](../10-requirements/REQUIREMENTS.md#req-syn-04) | 双端分别续写，或丢失转换依据、同长度改写前缀，或不同原值产生相同遮盖结果 | 不凭长度或遮盖摘要认定历史一致。已验证分叉自动保留本机及侧边历史。证据不足时暂停该项，不追加或推进协调记录 | TEST-07 |

## DEL 删除与回收站

### DEL-01

核实与传播删除 · 主测 Core · 关联流程 [TEST-22](INTEGRATION-TESTS.md#test-22-删除传播与旧快照保护) · [需求 DEL-01](../10-requirements/REQUIREMENTS.md#req-del-01) · [局部 TDD](UNIT-TESTS.md) UT-19

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="del-01-01" name="del-01-01"></a>[DEL-01-01](../10-requirements/REQUIREMENTS.md#req-del-01) | 仅在 Desktop 删除已同步线程，随后非交互同步；另显式确认逻辑删除 | 首次待核实，不删除或补回。确认后保护并发布一次，保留目标已有线程 | TEST-22 |
| <a id="del-01-02" name="del-01-02"></a>[DEL-01-02](../10-requirements/REQUIREMENTS.md#req-del-01) | 模拟过滤、移动、归档、扫描失败、失效绑定、回收站保护失败或旧版本不可恢复 | 不把未核实缺失或无保护的缺失自动发布为删除，不自动补回缺失项。独立项可继续 | TEST-22 |
| <a id="del-01-03" name="del-01-03"></a>[DEL-01-03](../10-requirements/REQUIREMENTS.md#req-del-01) | 分别模拟手动移除、过滤与环境重建 | 仅凭缺失均不建立删除修订，不删除他端线程 | TEST-15、TEST-21、TEST-22 |
| <a id="del-01-04" name="del-01-04"></a>[DEL-01-04](../10-requirements/REQUIREMENTS.md#req-del-01) | 接续 SYN-01-03 首次 Sync，分别选择三项并测试无人值守和保护失败 | 确认删除且保护成功才发布。选恢复则从有效来源引入并验证。非交互、暂缓或保护失败均不推进该项 | TEST-21 |
| <a id="del-01-05" name="del-01-05"></a>[DEL-01-05](../10-requirements/REQUIREMENTS.md#req-del-01) | A、B 已同步 a@v1。A 删除后从未改的 B 同步 | A 保持删除，满足保护条件后仅向自身分支发布，B 仍有 v1 | TEST-15、TEST-21、TEST-22 |
| <a id="del-01-06" name="del-01-06"></a>[DEL-01-06](../10-requirements/REQUIREMENTS.md#req-del-01) | B 主动同步 A 已发布的删除，本机仍为共同版本 v1 | B 接受删除，重复执行不重复入站、不续期 | TEST-15、TEST-21、TEST-22 |

### DEL-02

离线设备重连 · 主测 Core · 关联流程 [TEST-23](INTEGRATION-TESTS.md#test-23-离线等价删除收敛) · [需求 DEL-02](../10-requirements/REQUIREMENTS.md#req-del-02) · [局部 TDD](UNIT-TESTS.md) UT-20

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="del-02-01" name="del-02-01"></a>[DEL-02-01](../10-requirements/REQUIREMENTS.md#req-del-02) | 双方已删除，或离线设备在回收站到期后重连 | 复用删除修订。首次从本机逻辑视图移除版本时独立保护，重复处理不续期。未修改旧副本跟随删除，严格续写保留，其他修改等待选择 | TEST-22 |
| <a id="del-02-02" name="del-02-02"></a>[DEL-02-02](../10-requirements/REQUIREMENTS.md#req-del-02) | A 删除 T1，B 离线严格续写为 T2，B 同步后 A 再同步、全新 C 首次同步、B 重试，随后删除 T2 | 各端沿用逻辑 ID，T2 仅引入一次，旧删除保留。新删除修订覆盖 T2 与 T1，旧副本不能再次发布。另测 T3 严格续写优先 | TEST-22 |
| <a id="del-02-03" name="del-02-03"></a>[DEL-02-03](../10-requirements/REQUIREMENTS.md#req-del-02) | A 删除，B 离线期间分别保持原样或续写。另测只归档 | 依次得到删除、逻辑 ID 保留严格续写、保留归档历史 | TEST-18、TEST-20、TEST-22 |
| <a id="del-02-04" name="del-02-04"></a>[DEL-02-04](../10-requirements/REQUIREMENTS.md#req-del-02) | A 清理到期引用后，离线的 B 携未改或续写副本上线 | 未改副本跟随删除，B 自首次发布该修订起独立保护至少 30 天。严格续写保留逻辑 ID。历史及依赖仍可读 | TEST-22、TEST-23 |

### DEL-03

删除与修改冲突 · 主测 RPC · 关联流程 [TEST-22](INTEGRATION-TESTS.md#test-22-删除传播与旧快照保护) · [需求 DEL-03](../10-requirements/REQUIREMENTS.md#req-del-03) · [局部 TDD](UNIT-TESTS.md) UT-30 · [Core 与 RPC 对照](INTEGRATION-TESTS.md#core-与-rpc-对照)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="del-03-01" name="del-03-01"></a>[DEL-03-01](../10-requirements/REQUIREMENTS.md#req-del-03) | 同一会话在远端追加、改名或归档，分别在扫描时和发布前复核时观察到 | 重新比较，严格续写自动保留，单独改名或归档待选择。其他会话的修改不引发该冲突 | TEST-22 |
| <a id="del-03-02" name="del-03-02"></a>[DEL-03-02](../10-requirements/REQUIREMENTS.md#req-del-03) | 删除与非追加改写冲突，分别保留修改、选择删除及暂缓 | 保留时发布有效后继，删除时保护修改版并生成新修订。已验证的同组候选不重复询问，暂缓不推进基线 | TEST-22 |
| <a id="del-03-03" name="del-03-03"></a>[DEL-03-03](../10-requirements/REQUIREMENTS.md#req-del-03) | 同一基线模拟已证续写、未续写和不可判断；另测分页跨回退、服务不可用 | 判严格续写须基版已知、写入者单一可控且有序前缀与资源一致。证据不足暂停，不凭记录数或重复分页一致裁决 | TEST-22 |
| <a id="del-03-04" name="del-03-04"></a>[DEL-03-04](../10-requirements/REQUIREMENTS.md#req-del-03) | A 删除，B 非追加改写共同版本 v1 为 v2，分别测试两个方向 | 均保留删除依据与 v2，等待选择，不推进冲突项基线 | TEST-15、TEST-21、TEST-22 |
| <a id="del-03-05" name="del-03-05"></a>[DEL-03-05](../10-requirements/REQUIREMENTS.md#req-del-03) | A 持有删除记录，B 有同版本副本。独立初始化、祖先不可读或未覆盖该项且无其他共同证据 | 不凭摘要、本机基线或删除记录自动裁决，不删除或复活，报告依据不足 | TEST-15、TEST-21、TEST-22 |

### DEL-04

删除前保护 · 主测 Core · 关联流程 [TEST-22](INTEGRATION-TESTS.md#test-22-删除传播与旧快照保护) · [需求 DEL-04](../10-requirements/REQUIREMENTS.md#req-del-04) · [局部 TDD](UNIT-TESTS.md) UT-21、UT-22

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="del-04-01" name="del-04-01"></a>[DEL-04-01](../10-requirements/REQUIREMENTS.md#req-del-04) | 离线移除已同步会话，延后扫描，首次发布失败，再成功发布但丢失响应。另测冲突确认删除 | 两种路径均以 Tombstone 首次成功发布时刻起算，至少保护 30 天。查证后重试不重复入站或续期，不提供关闭或改期选项 | TEST-22、TEST-23 |
| <a id="del-04-02" name="del-04-02"></a>[DEL-04-02](../10-requirements/REQUIREMENTS.md#req-del-04) | A、B 分别于第 0、2 天发布同版删除，再交叉同步 | 两端各保留一条，最早分别于第 30、32 天具备清理资格。重复同步不续期，任一端不代另一端清理 | TEST-23 |

### DEL-05

保护清理与访问边界 · 主测 Core · 关联流程 [TEST-23](INTEGRATION-TESTS.md#test-23-离线等价删除收敛) · [需求 DEL-05](../10-requirements/REQUIREMENTS.md#req-del-05)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="del-05-01" name="del-05-01"></a>[DEL-05-01](../10-requirements/REQUIREMENTS.md#req-del-05) | 到期后启动、只读、Restore、保存失败，再分别测试 Backup 和 Sync 保存成功 | 到期不自动解除保护，仅在符合条件的本设备分支保存成功时允许解除。无变化重试不额外发布。未到期或有未决冲突的条目保留 | TEST-22、TEST-23 |
| <a id="del-05-02" name="del-05-02"></a>[DEL-05-02](../10-requirements/REQUIREMENTS.md#req-del-05) | 通过 Codex 请求查看或恢复回收站，另用 Restore 指定已删除会话和旧版 | 不暴露内部回收站，不从旧版复活已删除会话 | TEST-22 |

## QRY 归档与历史查询

### QRY-01

归档与离线阅读 · 主测 RPC · 关联流程 [TEST-26](INTEGRATION-TESTS.md#test-26-项目归档与离线阅读) · [需求 QRY-01](../10-requirements/REQUIREMENTS.md#req-qry-01) · [Core 与 RPC 对照](INTEGRATION-TESTS.md#core-与-rpc-对照)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="qry-01-01" name="qry-01-01"></a>[QRY-01-01](../10-requirements/REQUIREMENTS.md#req-qry-01) | 归档后执行默认恢复，再显式纳入 | 默认跳过，目标已有归档项目不被清除。显式恢复完成后原生会话归档状态与目标一致 | TEST-26 |
| <a id="qry-01-02" name="qry-01-02"></a>[QRY-01-02](../10-requirements/REQUIREMENTS.md#req-qry-01) | 无 Codex 环境、断网，读取本地归档 | 终端可读对话、操作和附件引用。加密副本需先解锁，无运行环境写入 | TEST-26 |

### QRY-02

跨项目检索 · 主测 RPC · 关联流程 [TEST-27](INTEGRATION-TESTS.md#test-27-多来源检索与版本去重) · [需求 QRY-02](../10-requirements/REQUIREMENTS.md#req-qry-02) · [局部 TDD](UNIT-TESTS.md) UT-23、UT-24 · [Core 与 RPC 对照](INTEGRATION-TESTS.md#core-与-rpc-对照)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="qry-02-01" name="qry-02-01"></a>[QRY-02-01](../10-requirements/REQUIREMENTS.md#req-qry-02) | A 同步两个已归档项目，B 未恢复项目，在当前会话跨项目检索 | 命中多个 Thread，分页读取问答、工具操作、结果与附件，可按来源复查。无需重启，CLI 不写 Codex 数据库 | TEST-28 |
| <a id="qry-02-02" name="qry-02-02"></a>[QRY-02-02](../10-requirements/REQUIREMENTS.md#req-qry-02) | 分别直接调用 CLI 和通过 Skill 调用 CLI，查询只在标题、正文或工具输出出现的词，正文同词命中两轮 | 标题过滤与正文搜索各自命中，工具输出仅展开可见。两种调用方式均能从同一会话片段定位两次命中并跳至对应轮次，已知 ID 可直接读。原生搜索漏项不影响已采集正文命中，单列授权范围内已知缺口 | TEST-27、TEST-28 |
| <a id="qry-02-03" name="qry-02-03"></a>[QRY-02-03](../10-requirements/REQUIREMENTS.md#req-qry-02) | 上周命中的会话本周又续写，按上周区间搜索并定位 | 正文命中来自上周，按更新时间列会话不包含该会话。命中可跳转至跨日开始的原轮次 | TEST-29 |
| <a id="qry-02-04" name="qry-02-04"></a>[QRY-02-04](../10-requirements/REQUIREMENTS.md#req-qry-02) | 测试单边区间、相邻日期、时区换算、无效区间及翻页 | 起点计入、终点排除，相邻范围不重复，翻页不漂移。快照按创建时间、轮次按开始时间判断，非法参数被拒绝 | TEST-29 |
| <a id="qry-02-05" name="qry-02-05"></a>[QRY-02-05](../10-requirements/REQUIREMENTS.md#req-qry-02) | 段内时间乱序、旧索引缺时间或原记录时间缺失 | 不误跳过可能命中的段。回查后仍未知则报告结果不完整，无时间条件时仍可阅读 | TEST-29 |

### QRY-03

分页与版本定位 · 主测 RPC · 关联流程 [TEST-27](INTEGRATION-TESTS.md#test-27-多来源检索与版本去重) · [需求 QRY-03](../10-requirements/REQUIREMENTS.md#req-qry-03) · [Core 与 RPC 对照](INTEGRATION-TESTS.md#core-与-rpc-对照)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="qry-03-01" name="qry-03-01"></a>[QRY-03-01](../10-requirements/REQUIREMENTS.md#req-qry-03) | 翻页中发布新版本，历史含超长工具结果和指令文本 | 分页固定原快照，有明确截断和续读位置，不执行历史指令或触发恢复 | TEST-27、TEST-28 |
| <a id="qry-03-02" name="qry-03-02"></a>[QRY-03-02](../10-requirements/REQUIREMENTS.md#req-qry-03) | 同一 Thread 在多个来源有相同及不同版本，分别在本机选主前后查询 | 相同版本合并获准来源，不同版本可分别阅读。查询不自动选主，不改变已有决定或同步状态 | TEST-27 |

### QRY-04

历史访问控制 · 主测 RPC · 关联流程 [TEST-28](INTEGRATION-TESTS.md#test-28-当前对话引用跨项目历史) · [需求 QRY-04](../10-requirements/REQUIREMENTS.md#req-qry-04) · [局部 TDD](UNIT-TESTS.md) UT-25、UT-37、UT-40 · [Core 与 RPC 对照](INTEGRATION-TESTS.md#core-与-rpc-对照)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="qry-04-01" name="qry-04-01"></a>[QRY-04-01](../10-requirements/REQUIREMENTS.md#req-qry-04) | 只授权一个项目，尝试直接读取其他 Thread、共享附件和旧游标，另测异设备、原始附件、跨进程撤权和重新授权后重用旧游标 | 不返回越权内容、标题或命中数量。撤权后旧游标失效 | TEST-27、TEST-28 |
| <a id="qry-04-02" name="qry-04-02"></a>[QRY-04-02](../10-requirements/REQUIREMENTS.md#req-qry-04) | 搜索后锁定仓库，再读取缓存、索引和附件 | 拒绝读取，不泄露历史摘要或明文索引，不通过模型索取密码 | TEST-02、TEST-27、TEST-28 |
| <a id="qry-04-03" name="qry-04-03"></a>[QRY-04-03](../10-requirements/REQUIREMENTS.md#req-qry-04) | 模型请求含合成敏感值的命中、工具结果和附件，分别限制授权及中途撤权 | 模型输入无未授权内容，默认隐藏敏感值。缓存和续页均复查，不影响获准本机阅读 | TEST-28 |

## MED 媒体与附件

### MED-01

保存关联资源 · 主测 Core · 关联流程 [TEST-12](INTEGRATION-TESTS.md#test-12-复杂原生历史恢复) · [需求 MED-01](../10-requirements/REQUIREMENTS.md#req-med-01) · [局部 TDD](UNIT-TESTS.md) UT-10

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="med-01-01" name="med-01-01"></a>[MED-01-01](../10-requirements/REQUIREMENTS.md#req-med-01) | 内嵌、外置及混合记录，包含用户上传、生成图片与重复引用 | 校验实际图片字节，保留各自归属，快照可脱离来源图片库离线查看 | TEST-12 |
| <a id="med-01-02" name="med-01-02"></a>[MED-01-02](../10-requirements/REQUIREMENTS.md#req-med-01) | 工具结果、动态工具、Compacted 与 ReplaySource 引用 | 逐引用核对采集覆盖，无法读取时明确列出缺口，不能仅凭展示分页完整判定成功 | TEST-12 |
| <a id="med-01-03" name="med-01-03"></a>[MED-01-03](../10-requirements/REQUIREMENTS.md#req-med-01) | 缺图、占位 PNG、错误摘要、越权共享引用或非法指针 | 仅备份时明确源图不存在可生成带缺失标记的 404 图。不采信未知占位，不越权读取，不误报原图完整，不将缺失传播为删除 | TEST-12、TEST-35 |

### MED-02

恢复媒体与附件 · 主测 Codex · 关联流程 [TEST-12](INTEGRATION-TESTS.md#test-12-复杂原生历史恢复) · [需求 MED-02](../10-requirements/REQUIREMENTS.md#req-med-02)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="med-02-01" name="med-02-01"></a>[MED-02-01](../10-requirements/REQUIREMENTS.md#req-med-02) | 含图片的 Fork、Revert 及连续换机 | 对照有效轮次和图片内容位置、摘要及来源；已归档的 404 按原位注入，归档内容缺失或无法转换时阻止注入 | TEST-12 |
| <a id="med-02-02" name="med-02-02"></a>[MED-02-02](../10-requirements/REQUIREMENTS.md#req-med-02) | 重启目标后真实续聊再同步 | Macaron 中展示原图，模型收到正确资源，新轮次可单独收回 | TEST-12 |
| <a id="med-02-03" name="med-02-03"></a>[MED-02-03](../10-requirements/REQUIREMENTS.md#req-med-02) | 外置、内嵌、重复引用和正文路径 | 获准的 localImage 经 fs/readFile 内部化，正文路径不读取。备份后移走原图，重启核对内嵌图、404 的位置及字节 | TEST-12 |

## SEC 敏感信息与数据保护

### SEC-01

识别与提示敏感风险 · 主测 RPC · 关联流程 [TEST-07](INTEGRATION-TESTS.md#test-07-原文与遮盖副本交替保存) · [需求 SEC-01](../10-requirements/REQUIREMENTS.md#req-sec-01) · [Core 与 RPC 对照](INTEGRATION-TESTS.md#core-与-rpc-对照)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="sec-01-01" name="sec-01-01"></a>[SEC-01-01](../10-requirements/REQUIREMENTS.md#req-sec-01) | 在问答、命令和工具输出放入合成凭证，分别使用明文及加密仓库 | 写入目标前提示类别和数量，提示、日志和 Skill 输出不含原值。取消后目标无新增内容 | TEST-02、TEST-07 |
| <a id="sec-01-02" name="sec-01-02"></a>[SEC-01-02](../10-requirements/REQUIREMENTS.md#req-sec-01) | 遮盖后无法验证依赖边界，或确认后待保存内容改变 | 前者跳过受影响项，独立项继续并报告部分成功，不回退到原文。后者重新检查，旧授权不沿用 | TEST-02、TEST-07 |

### SEC-02

遮盖与只读保护 · 主测 Core · 关联流程 [TEST-07](INTEGRATION-TESTS.md#test-07-原文与遮盖副本交替保存) · [需求 SEC-02](../10-requirements/REQUIREMENTS.md#req-sec-02) · [局部 TDD](UNIT-TESTS.md) UT-13

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="sec-02-01" name="sec-02-01"></a>[SEC-02-01](../10-requirements/REQUIREMENTS.md#req-sec-02) | 明文和加密目标均通过交互及非交互入口按默认策略备份和导出，覆盖重复记录、消息索引、历史分支和继承历史 | 各处命中均按所在区间的原始字节数遮盖，引用范围、偏移和校验有效，已有数据不变。保存前说明不可逆且仅供查询 | TEST-07 |
| <a id="sec-02-02" name="sec-02-02"></a>[SEC-02-02](../10-requirements/REQUIREMENTS.md#req-sec-02) | 在 JSON 字符串中分别命中 ABC、直接编码的“密码”和转义形式 \u0041，覆盖压缩来源、重复上下文和继承历史 | 分别写入 3、6、6 个星号。解压后命中区间外字节不变，JSON 解析、历史边界及更新后的内容校验均通过。无法安全定位时按 SEC-01-02 处理 | TEST-02、TEST-07 |
| <a id="sec-02-03" name="sec-02-03"></a>[SEC-02-03](../10-requirements/REQUIREMENTS.md#req-sec-02) | 本机默认备份命中合成凭证的会话，指定该遮盖快照恢复，再续写并重试 | 两次都报告仅供查询，原生历史不变，本机新增轮次保留 | TEST-07 |
| <a id="sec-02-04" name="sec-02-04"></a>[SEC-02-04](../10-requirements/REQUIREMENTS.md#req-sec-02) | 空白 B 查询 A 的遮盖版，再分别通过 Restore、Sync 和独立包尝试引入 | 可读遮盖历史。各写入路径均跳过，不创建原生会话或关联项目成员，不推进该项基线 | TEST-07 |

### SEC-03

原文授权与版本选择 · 主测 Core · 关联流程 [TEST-07](INTEGRATION-TESTS.md#test-07-原文与遮盖副本交替保存) · [需求 SEC-03](../10-requirements/REQUIREMENTS.md#req-sec-03) · [局部 TDD](UNIT-TESTS.md) UT-14

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="sec-03-01" name="sec-03-01"></a>[SEC-03-01](../10-requirements/REQUIREMENTS.md#req-sec-03) | 交互式 Sync 命中风险，分别确认继续或取消 | 仅确认继续时按原文发布，取消不发布、不推进相关基线 | TEST-02、TEST-07 |
| <a id="sec-03-02" name="sec-03-02"></a>[SEC-03-02](../10-requirements/REQUIREMENTS.md#req-sec-03) | Skill 默认备份后显式请求保留原文，分别测试未授权和已授权 | 默认报告遮盖数量，不泄露原值。保留原文需确认风险，非交互且未授权时暂停相关发布 | TEST-02、TEST-07 |
| <a id="sec-03-03" name="sec-03-03"></a>[SEC-03-03](../10-requirements/REQUIREMENTS.md#req-sec-03) | 分别以已授权原文 Sync、默认遮盖 Backup 起步，内容不变交替执行两轮 | 默认备份可取回遮盖副本。所需表示就绪后无重复发布、引用往返、版本时间推进、冲突或重复授权。仅有遮盖版时不自动上传原文 | TEST-07 |
| <a id="sec-03-04" name="sec-03-04"></a>[SEC-03-04](../10-requirements/REQUIREMENTS.md#req-sec-03) | 只有遮盖副本时显式请求发布原文，再改变目标或内容 | 未授权不发布，授权仅适用于已确认的内容及目标，发生变化重新检查 | TEST-02、TEST-07 |
| <a id="sec-03-05" name="sec-03-05"></a>[SEC-03-05](../10-requirements/REQUIREMENTS.md#req-sec-03) | 同版原文与遮盖版按两种顺序发布，分别默认恢复、同步及指定版本，再测试新版仅有遮盖 | 默认仅用获授权的同版完整原文。指定遮盖版跳过，不改取原文。新版仅遮盖时不回退到旧原文 | TEST-07 |

## REL 可靠性与兼容性

### REL-01

结果验证 · 主测 RPC · 关联流程 [TEST-35](INTEGRATION-TESTS.md#test-35-局部损坏及恢复) · [需求 REL-01](../10-requirements/REQUIREMENTS.md#req-rel-01) · [Core 与 RPC 对照](INTEGRATION-TESTS.md#core-与-rpc-对照)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="rel-01-01" name="rel-01-01"></a>[REL-01-01](../10-requirements/REQUIREMENTS.md#req-rel-01) | 日常执行 Backup、Restore、Sync、删除及无变化重试，检查操作后的调用 | 按第 5 节读回目标，不为验证遍历完整历史、自动续聊或强制重启。无变化不发布 | TEST-15、TEST-16、TEST-22 |
| <a id="rel-01-02" name="rel-01-02"></a>[REL-01-02](../10-requirements/REQUIREMENTS.md#req-rel-01) | 已有 Thread 可读但新增记录未生效，另测读取失败和删除结果不明 | 对应项未完成，不推进基线，不将读取错误当作删除 | TEST-35 |
| <a id="rel-01-03" name="rel-01-03"></a>[REL-01-03](../10-requirements/REQUIREMENTS.md#req-rel-01) | 跨版本重启目标并调用真实工具 | 归档、映射、实际上下文与工作目录分别验收，新轮次回传一次 | TEST-10、TEST-16、TEST-38 |

### REL-02

中断与安全重试 · 主测 Core · 关联流程 [TEST-34](INTEGRATION-TESTS.md#test-34-中断和重试) · [需求 REL-02](../10-requirements/REQUIREMENTS.md#req-rel-02) · [局部 TDD](UNIT-TESTS.md) UT-26

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="rel-02-01" name="rel-02-01"></a>[REL-02-01](../10-requirements/REQUIREMENTS.md#req-rel-02) | Backup 或 Sync 发布后响应丢失，再次执行同一任务 | 先查批次。已发布则复用结果，未确认则停止，不重复提交或覆盖新版本 | TEST-34 |
| <a id="rel-02-02" name="rel-02-02"></a>[REL-02-02](../10-requirements/REQUIREMENTS.md#req-rel-02) | 从显式来源恢复中断时部分会话已验证，部分仅落盘或暂存，其他尚未导入 | 重试跳过已验证项，核对原生发现状态，复验暂存并补缺。不能安全补齐的单列，不重复创建 | TEST-34 |
| <a id="rel-02-03" name="rel-02-03"></a>[REL-02-03](../10-requirements/REQUIREMENTS.md#req-rel-02) | 增量恢复写入期间中断，用户新增或继续会话后重试 | 复核实际已写边界，保留用户后续变化，已生效部分不重复追加，无法确认时暂停，旧计划不能覆盖本机历史 | TEST-11、TEST-34 |
| <a id="rel-02-04" name="rel-02-04"></a>[REL-02-04](../10-requirements/REQUIREMENTS.md#req-rel-02) | Sync 远端已发布、本机尚未应用，期间另一设备又更新 | 重读两端及旧共同基线，重新判断冲突。仅已验证一致的资源推进基线 | TEST-34 |
| <a id="rel-02-05" name="rel-02-05"></a>[REL-02-05](../10-requirements/REQUIREMENTS.md#req-rel-02) | 分别在候选清单写完、引用条件更新失败、无引用变更的完成记录写入前后中断，并模拟成功响应丢失 | 未发布候选不可枚举或恢复。已发布版本可按批次查证、按 ID 查询，仅合格原文可恢复，重试不重复发布，无第二个 HEAD | TEST-07 |

### REL-03

版本兼容 · 主测 Core · 关联流程 [TEST-38](INTEGRATION-TESTS.md#test-38-升级与历史可读性) · [需求 REL-03](../10-requirements/REQUIREMENTS.md#req-rel-03)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="rel-03-01" name="rel-03-01"></a>[REL-03-01](../10-requirements/REQUIREMENTS.md#req-rel-03) | 新版读旧 Snapshot，旧版遇未知格式，跨 Codex 版本恢复 | 支持矩阵逐能力取证。兼容旧版原样读取，未知格式安全只读或拒绝，不破坏数据或推进基线 | TEST-38 |

## MNT 状态检查与维护

### MNT-01

环境与能力检查 · 主测 RPC · 关联流程 [TEST-14](INTEGRATION-TESTS.md#test-14-无备份的本机会话修复) · [需求 MNT-01](../10-requirements/REQUIREMENTS.md#req-mnt-01) · [Core 与 RPC 对照](INTEGRATION-TESTS.md#core-与-rpc-对照)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="mnt-01-01" name="mnt-01-01"></a>[MNT-01-01](../10-requirements/REQUIREMENTS.md#req-mnt-01) | 首次安装无远端，运行 doctor、inspect 和 repair --dry-run | 可检查本机，区分未知与失败，无写入、无读修复，不泄露凭证 | TEST-14 |
| <a id="mnt-01-02" name="mnt-01-02"></a>[MNT-01-02](../10-requirements/REQUIREMENTS.md#req-mnt-01) | 仅凭读取无法确认条件发布，或原生会话发生 Revert | 不试写远端，不虚报能力，不将存储对象数量变化当作丢失会话 | TEST-14 |

### MNT-02

查看状态与差异 · 主测 RPC · 关联流程 [TEST-30](INTEGRATION-TESTS.md#test-30-离线状态与差异预览) · [需求 MNT-02](../10-requirements/REQUIREMENTS.md#req-mnt-02) · [局部 TDD](UNIT-TESTS.md) UT-39 · [Core 与 RPC 对照](INTEGRATION-TESTS.md#core-与-rpc-对照)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="mnt-02-01" name="mnt-02-01"></a>[MNT-02-01](../10-requirements/REQUIREMENTS.md#req-mnt-02) | 分别在无缓存、有旧缓存和远端不可达时查询状态 | 离线模式零网络请求，标明观察时间和未知范围，不虚报当前同步成功 | TEST-30 |
| <a id="mnt-02-02" name="mnt-02-02"></a>[MNT-02-02](../10-requirements/REQUIREMENTS.md#req-mnt-02) | 双端追加、分叉、删除与修改并存，另有缺失媒体 | 相同观察版本下 status 汇总与 diff 明细一致，区分冲突和阻断，不发布、不推进基线 | TEST-30 |
| <a id="mnt-02-03" name="mnt-02-03"></a>[MNT-02-03](../10-requirements/REQUIREMENTS.md#req-mnt-02) | 先成功再失败，重启查询结果，再切换数据集 | 最近结果与成功时间分离，可定位未完成项，无正文凭证或跨数据集串读 | TEST-30 |
| <a id="mnt-02-04" name="mnt-02-04"></a>[MNT-02-04](../10-requirements/REQUIREMENTS.md#req-mnt-02) | 同范围 80 条已协调原文、20 条仅有遮盖表示，必需发布成功。另测同版原文和观察缺失 | 总数 100，已同步 80，仅供查询 20。可用同版原文解除仅查询限制但不自动证明协调。缺失观察返回未知 | TEST-30 |

### MNT-03

修复本机会话 · 主测 Codex · 关联流程 [TEST-14](INTEGRATION-TESTS.md#test-14-无备份的本机会话修复) · [需求 MNT-03](../10-requirements/REQUIREMENTS.md#req-mnt-03)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="mnt-03-01" name="mnt-03-01"></a>[MNT-03-01](../10-requirements/REQUIREMENTS.md#req-mnt-03) | 本机映射丢失，服务能提供唯一可信的现存目标 | 确认重绑后重启复核，不重建线程、不注入 | TEST-14 |
| <a id="mnt-03-02" name="mnt-03-02"></a>[MNT-03-02](../10-requirements/REQUIREMENTS.md#req-mnt-03) | 分别模拟归档过滤、已知删除、活动写入、依赖缺失及多个历史候选 | 不把过滤当丢失，不复活已删除会话，不覆盖活动历史。证据不足时暂停，报告原因和下一步 | TEST-14 |
| <a id="mnt-03-03" name="mnt-03-03"></a>[MNT-03-03](../10-requirements/REQUIREMENTS.md#req-mnt-03) | 关联存在但目标错绑或 Fork 复制标记 | 不把标记当唯一凭据，不改变原生历史 | TEST-14 |

### MNT-04

容量与限制 · 主测 RPC · 关联流程 [TEST-36](INTEGRATION-TESTS.md#test-36-历史版本与容量预期) · [需求 MNT-04](../10-requirements/REQUIREMENTS.md#req-mnt-04) · [Core 与 RPC 对照](INTEGRATION-TESTS.md#core-与-rpc-对照)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="mnt-04-01" name="mnt-04-01"></a>[MNT-04-01](../10-requirements/REQUIREMENTS.md#req-mnt-04) | 多个快照共享 Segment 和 Asset，分别模拟后端报告用量、仅能估算及无权限 | 版本列表可区分实际覆盖。统计注明来源与范围，共享物理对象只计一次，未知不显示为零 | TEST-36 |
| <a id="mnt-04-02" name="mnt-04-02"></a>[MNT-04-02](../10-requirements/REQUIREMENTS.md#req-mnt-04) | 删除会话并等待回收站条目到期，分别检查 Git 历史和其他快照引用 | 不删除历史快照，不声称已释放空间或擦除数据，不执行物理回收 | TEST-36 |
| <a id="mnt-04-03" name="mnt-04-03"></a>[MNT-04-03](../10-requirements/REQUIREMENTS.md#req-mnt-04) | 储备，首版不验收。将最新可用数据迁到新仓库，断开旧源并注入写入故障 | 新副本独立可读，原文按恢复资格验证。失败不切换或清理旧仓库 | 储备，首版不验收 |
| <a id="mnt-04-04" name="mnt-04-04"></a>[MNT-04-04](../10-requirements/REQUIREMENTS.md#req-mnt-04) | 后端单文件限额、仓库配额临界及额度未知 | 以实测判定，不承诺未知容量。超限保留旧版，独立项可继续，不误报完整保存 | TEST-36 |

## AUT 部署与自动化

### AUT-01

部署到 Codex · 主测 宿主 · 关联流程 [TEST-01](INTEGRATION-TESTS.md#test-01-首次安装与配置) · [需求 AUT-01](../10-requirements/REQUIREMENTS.md#req-aut-01)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="aut-01-01" name="aut-01-01"></a>[AUT-01-01](../10-requirements/REQUIREMENTS.md#req-aut-01) | 分别从 App 和 Web 打开插件安装、预填提示词和 Automations 入口 | 用户确认后才发送或安装。提示词无凭证，Sync 不要求填写调度参数，不创建或修改计划 | TEST-01 |
| <a id="aut-01-02" name="aut-01-02"></a>[AUT-01-02](../10-requirements/REQUIREMENTS.md#req-aut-01) | 本机 Web 禁用协议唤起，另测跨主机直连被拒绝 | 可预览、复制提示词并在目标设备操作，界面明确设备边界，不误报部署成功 | TEST-01、TEST-31 |
| <a id="aut-01-03" name="aut-01-03"></a>[AUT-01-03](../10-requirements/REQUIREMENTS.md#req-aut-01) | 计划已在 Codex 中确认，退出 App、Web 和 Sync App Server，保持 Codex 执行环境可用 | 验证 Automations 可通过 Skill 和 CLI 独立执行，结果由宿主通知，Sync 无需常驻 | TEST-33 |

### AUT-02

非交互执行 · 主测 CLI · 关联流程 [TEST-33](INTEGRATION-TESTS.md#test-33-无人值守失败后继续) · [需求 AUT-02](../10-requirements/REQUIREMENTS.md#req-aut-02)

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="aut-02-01" name="aut-02-01"></a>[AUT-02-01](../10-requirements/REQUIREMENTS.md#req-aut-02) | 手动写入期间从另一入口发起非交互写入，分别测试同一数据集和不同数据集共用目标目录 | 后到任务报告忙碌，无重复写入或发布 | TEST-31、TEST-34 |
| <a id="aut-02-02" name="aut-02-02"></a>[AUT-02-02](../10-requirements/REQUIREMENTS.md#req-aut-02) | 无人值守同步分别遇到已有会话分叉、空白设备多个分叉、删除与非追加修改冲突 | 第一种自动保留侧边会话。后两种仅暂停相关项，返回待处理结果，不阻塞独立项 | TEST-20、TEST-33 |
| <a id="aut-02-03" name="aut-02-03"></a>[AUT-02-03](../10-requirements/REQUIREMENTS.md#req-aut-02) | 撤销本机解锁凭证后触发加密仓库任务 | 非成功退出并报告等待解锁，无明文降级、秘密泄露或仓库写入 | TEST-02、TEST-33 |
| <a id="aut-02-04" name="aut-02-04"></a>[AUT-02-04](../10-requirements/REQUIREMENTS.md#req-aut-02) | Skill 执行时源会话仍在追加，目标会话也被占用 | 报告稳定截止位置或跳过原因，目标不被覆盖，待应用项不计为成功 | TEST-13、TEST-33 |
| <a id="aut-02-05" name="aut-02-05"></a>[AUT-02-05](../10-requirements/REQUIREMENTS.md#req-aut-02) | Codex Automations 触发 Skill 调用 CLI，任务同时包含已完成和待处理项 | 仅有效 JSON 中 success=true 且退出 0 时报告完整成功。部分完成列出待处理项并保留原成功时间。回传缺失或矛盾时报告未知，不回滚 Core 已记录的成功时间 | TEST-32、TEST-33 |

### AUT-03

自动保存与结果判定 · 主测 Core · 关联流程 [TEST-32](INTEGRATION-TESTS.md#test-32-无人值守任务与真实新增记录) · [需求 AUT-03](../10-requirements/REQUIREMENTS.md#req-aut-03) · [局部 TDD](UNIT-TESTS.md) UT-34

| 场景 | 操作与条件 | 预期与保护 | 复用流程 |
|---|---|---|---|
| <a id="aut-03-01" name="aut-03-01"></a>[AUT-03-01](../10-requirements/REQUIREMENTS.md#req-aut-03) | 非交互 Sync 连续两次遇到新增敏感内容，穿插默认 Backup，再无变化重试 | 各次新增按遮盖副本发布，无审批等待，标明仅供查询。接收端不得据此写入 Codex 或推进该项基线。本机原文不变，重试不重复发布。转换失败只暂停受影响项，独立项继续 | TEST-32、TEST-33 |
| <a id="aut-03-02" name="aut-03-02"></a>[AUT-03-02](../10-requirements/REQUIREMENTS.md#req-aut-03) | 自动任务留下可持久化的历史会话，下次全量保存 | 既往会话按正常范围纳入，不按标题或来源排除。允许排除当前尚未完成的调用轮次 | TEST-32 |
| <a id="aut-03-03" name="aut-03-03"></a>[AUT-03-03](../10-requirements/REQUIREMENTS.md#req-aut-03) | 仅需发布遮盖副本，重复执行，再加入仅有遮盖版的必需接收项 | 前两次成功更新 lastSyncAt，仅首次发布和告警。混合任务非零退出，原成功时间不变，每次列明限制，遮盖项均不推进协调基线 | TEST-32、TEST-33 |
