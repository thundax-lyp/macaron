# 验收证据索引

[SYN-02-04 单方增量](SYN-02-VERIFICATION.md#evidence-syn-02-04)保留原分支失败轮次，[本轮](SYN-02-VERIFICATION.md#increment-handoff)核对双向严格续写、拒绝保护与重试去重，另见[目标与输入补证](SYN-02-VERIFICATION.md#increment-native-proof)、[整合及先续聊复验](SYN-02-VERIFICATION.md#increment-pr140)与[中断恢复及缺项补回](SYN-02-VERIFICATION.md#increment-member-repair)、[部分恢复摘要复验](SYN-02-VERIFICATION.md#increment-partial-summary)、[待接收与暂缓摘要](SYN-02-VERIFICATION.md#increment-deferred-summary)、[归档待办](SYN-02-VERIFICATION.md#increment-archive-pending)。

[SYN-02-05 同步标题](SYN-02-VERIFICATION.md#evidence-syn-02-05) · TEST-25，macOS Local 双向改名、对端续写、写前变化、失败保护及[连续归档解档](SYN-02-VERIFICATION.md#title-archive)、[交接期间再次改名](SYN-02-VERIFICATION.md#title-window)、[恢复期间标题待办](SYN-02-VERIFICATION.md#title-pending)。

[SYN-02-06 原生会话归档](SYN-02-VERIFICATION.md#evidence-syn-02-06) · TEST-25，macOS Local 双向归档、解档、交接关联、重试及[同批新增复验](SYN-02-VERIFICATION.md#archive-siblings)、[独立备份后解档](SYN-02-VERIFICATION.md#archive-verified-backup)及[连续四轮切换](SYN-02-VERIFICATION.md#archive-repeated-backup)、[任务记录、回流预演与指定恢复隔离](SYN-02-VERIFICATION.md#archive-main-135)。

[DEL-01-02 同步时补回缺项](DEL-01-VERIFICATION.md#evidence-del-01-02) · TEST-21，macOS Local 首次同步、取消、来源换版、[来源续写](DEL-01-VERIFICATION.md#continued)和交接中断开发验证。

[DEL-01-05 暂缓缺项](DEL-01-VERIFICATION.md#evidence-del-01-05) · TEST-21，macOS Local CLI 双缺项逐项选择、正常项接收和[来源续写复核](DEL-01-VERIFICATION.md#defer-recheck)。

[archive 固定合成宿主与逐例隔离](ENGINEERING-VERIFICATION.md#archive-fixed-host) · REQ=NONE，macOS 工程验证，含首版、[断源陷阱修订](ENGINEERING-VERIFICATION.md#archive-trap)、[合入 #123 后三轮及提交检查](ENGINEERING-VERIFICATION.md#archive-main-123)。

[QRY-04-05 共同范围与逐版交付](QRY-04-VERIFICATION.md#comparison-delivery) · TEST-28，macOS Local CLI 开发验证及[合成宿主启动对照](QRY-04-VERIFICATION.md#shared-process)。

[QRY-04-04 来源回查及进程复验](QRY-04-VERIFICATION.md#locator-process) · TEST-28，macOS Local CLI 双项目、跨版本、错库和撤权开发验证。

下列旧记录中的三段编号指[旧样本](../INDEX.md#历史场景)。从[现行分册](../INDEX.md)按旧样本追溯，不能凭同号推定通过。新增记录使用现行三级需求号，另列复用样本。当前结论见[逐项需求状态](../CURRENT-READINESS.md#逐项需求状态)，归档方式见[验证规则](../../00-governance/VERIFICATION-RULES.md#验收证据归档)，新增记录使用[证据模板](TEMPLATE.md)。

[SYN-03 恢复前汇总多来源候选并排除越权版本](SYN-03-VERIFICATION.md#开发验证) · SYN-03-01～03、SEL-03-02/03。macOS 明文 Local 开发预览、[部分批次复验](SYN-03-VERIFICATION.md#部分批次)、[混合快照](SYN-03-VERIFICATION.md#混合快照)和[双成员相邻版本回退](SYN-03-VERIFICATION.md#双成员回退)，[首次同步整合复验](SYN-03-VERIFICATION.md#首次同步整合)及[拒绝响应校验](SYN-03-VERIFICATION.md#拒绝响应校验)，选主与执行待验证。

[SYN-01-05 首次汇合](SYN-01-VERIFICATION.md#union-local) · TEST-17 双端独立会话并集、未授权来源、重试后目标映射、断源逐目标请求、本机续写保护和[原图回流与多图故障定位](SYN-01-VERIFICATION.md#union-images)及[配对原文复验](SYN-01-VERIFICATION.md#union-pair)。

[SYN-01-02 空机接收授权原图](SYN-01-VERIFICATION.md#receive-images) · macOS Local 开发验证，含断源宿主请求、共同记录及[恢复前读回](SYN-01-VERIFICATION.md#receive-pre-resume)。

[Local 首次同步](SYN-01-VERIFICATION.md#first-local) · SYN-01-01、SYN-01-03、REL-02-01、SEC-02-04、SEC-03-01，macOS 开发验证，含批次首发库加入对照及[接收前未决批次和部分重试](SYN-01-VERIFICATION.md#receive-retry)。 见[同版原文与独立接收对照](SYN-01-VERIFICATION.md#same-version)。 [整合 #91 后复验](SYN-01-VERIFICATION.md#qry-integration)。 [双方读回](SYN-01-VERIFICATION.md#both-readbacks)。 [PR #92 来源与名称保护](SYN-01-VERIFICATION.md#pr92-scope)。 [正式同步来源范围](SYN-01-VERIFICATION.md#result-sources)。

[QRY-03 跨授权项目检索并区分同一会话的多个版本](QRY-03-VERIFICATION.md#30-2026-12-28-双项目断源与撤权) · QRY-02-01、QRY-03-01/02、QRY-04-01。macOS 明文 Local 双项目断源、旧游标固定、附件摘要和撤权。[授权共存与来源失联](QRY-03-VERIFICATION.md#31-2026-12-28-授权共存与来源失联)复核两种授权顺序与独立选版。[完整分页与判同](QRY-03-VERIFICATION.md#32-2026-12-28-请求内复用与完整分页)覆盖长 ID、异目录与媒体对照。[双来源聚合与缺失引用](QRY-03-VERIFICATION.md#33-2026-12-28-双来源聚合与缺失引用)核对同版位置、逐版附件与撤权。[续页帧与受限读取](QRY-03-VERIFICATION.md#34-2026-12-28-续页帧与受限读取)复验长请求与普通 CLI 失败输出。[不可拆分结果超限](QRY-03-VERIFICATION.md#35-2026-12-28-不可拆分结果超限)核对双端无部分返回。[多来源确认帧](QRY-03-VERIFICATION.md#36-2026-12-29-多来源确认帧)补验待答保护。[按来源复核发布头](QRY-03-VERIFICATION.md#37-2026-12-29-按来源复核发布头)核对读取次数与版本变化。[同请求复用](QRY-03-VERIFICATION.md#38-2026-12-29-同请求权限与最新快照复用)核对双项目权限和快照读取次数。[受限视图](QRY-03-VERIFICATION.md#39-2026-12-29-受限视图发布头复核)补验发布头计数。另见[Core 判同对照](QRY-03-VERIFICATION.md#28-2026-12-28-跨项目检索开发验证)及[整合基线](QRY-03-VERIFICATION.md#29-2026-12-28-来源策略整合复验)。

[SEL-03-08 撤权后缩小阅读范围](SEL-03-VERIFICATION.md#evidence-sel-03-08) · TEST-03，macOS Local CLI 与数据 RPC 开发验证，含单快照、侧支和[副本迁移复验](SEL-03-VERIFICATION.md#sel-03-08-b2)。[两轮被测版本](SEL-03-VERIFICATION.md#sel-03-08-b3)。

[SEL-03-06 加入后来源授权](SEL-03-VERIFICATION.md#evidence-sel-03-06) · [RST-05-01 遮盖资格对照](RST-05-VERIFICATION.md#evidence-rst-05-01) · macOS Local 复验，含原失败。

[来源授权、首轮同步与跨项目查询回归整理](SEL-03-VERIFICATION.md#source-query-regression) · REQ=NONE，macOS Local 工程验证。来源授权与选择及故障 18 项、首轮同步 11 项、恢复候选 4 项、跨项目查询 5 项，另含 restart、media_project 和 archive 失败项复验。

[Local 来源管理与同步预演](SEL-03-VERIFICATION.md#22-2026-12-28-首轮独审返修与组合故障) · SEL-03-01～07、SYN-01-01，macOS 开发验证。未覆盖正式同步和既有历史入口撤权。

[Local 双向迁移与真实模型续聊](RST-04-VERIFICATION.md#19-2026-12-28-local-双向迁移与真实模型续聊) · RST-04-01～03，按 ID 重开、双向三身份连续换机与返原机，区分真实回答和回环对照。

[已发布设备批次复验](RST-04-VERIFICATION.md#18-2026-12-28-已发布设备批次复验) · RST-04-03、DEV-01-04，已发布设备可归档、取消归档和预览，仍拒绝批次首次加入。正式验收受阻。

[同库竞争与中断恢复](RST-04-VERIFICATION.md#17-2026-12-28-同库竞争与中断恢复) · RST-04-03、DEV-01-04，三端可追溯版本复验，见[逐阶段摘要](RST-04-VERIFICATION.md#同库逐阶段摘要)。

[同库首次原文发布](RST-04-VERIFICATION.md#16-2026-12-28-同库首次原文发布) · RST-04-03、DEV-01-04，[三端逐项读回](RST-04-VERIFICATION.md#同库三端读回索引)。

[单项目查询限制](REL-02-VERIFICATION.md#23-2026-12-27-单项目查询限制) · REL-02-01、REL-02-05，根路径遮盖与补帧。

[Local 多项目补回执](REL-02-VERIFICATION.md#22-2026-12-27-local-多项目补回执) · REL-02-01、REL-02-05，动态、固定、Default 和部分成功。

[多项目与远端恢复整合](REL-02-VERIFICATION.md#21-2026-12-27-多项目与远端恢复整合) · Mac CLI，远端范围、日志和撤权复验。

[三种存储批次复验](REL-02-VERIFICATION.md#19-2026-12-27-三种存储批次复验) · Mac CLI，REL-02、REL-01、REL-03，覆盖未决恢复、条件改密与撤权。

[同版原文恢复与断源补证](SEC-03-VERIFICATION.md#3-2026-12-27-同版及断源补证) · [原文与遮盖表示](SEC-03-VERIFICATION.md#2-2026-12-27-mac-开发验证) · SEC-01-01～02、SEC-02-01～04、SEC-03-02～05 的 Mac Local 复用与授权验证。

[单会话独立包](SEL-02-VERIFICATION.md#2-2026-12-27-mac-开发验证) · SEL-02-01～02、BKP-01-02、SEC-02-03～04 的 macOS 开发验证，含断源、两种导入顺序和遮盖拒写。[部分快照补证](SEL-02-VERIFICATION.md#3-2026-12-27-部分快照补证)核对恢复后单会话 Sync 拒绝。[跨入口去重](SEL-02-VERIFICATION.md#4-2026-12-27-跨入口去重)覆盖正式恢复和独立包两种次序。[主线整合复验](SEL-02-VERIFICATION.md#5-2026-12-27-s3-主线整合)包括 S3。

[项目范围与独立包回归拆分](PRJ-02-VERIFICATION.md#项目范围与独立包回归拆分) · 仅核对 CLI 测试迁移，不改变需求验收状态。

[PRJ-03-01 移动唯一归属](PRJ-03-VERIFICATION.md#evidence-prj-03-01) · [PRJ-03-05 移动中断](PRJ-03-VERIFICATION.md#evidence-prj-03-05) · TEST-24，macOS Local CLI 双项目提交、Default、既有原生目标核对和回执重试。补充[第三轮复验](PRJ-03-VERIFICATION.md#move-recheck)、[第四轮回执隔离与两表计数](PRJ-03-VERIFICATION.md#move-receipt)、[第五轮整合复验](PRJ-03-VERIFICATION.md#move-integration)、[第六轮失败清理](PRJ-03-VERIFICATION.md#move-cleanup)、[第七轮加入复验](PRJ-03-VERIFICATION.md#move-join)。

[项目批次与 Default](PRJ-02-VERIFICATION.md#5-2026-12-27-macos-项目批次) · SEL-01、PRJ-01～03 的 Mac CLI 开发断言，含移动两侧、归档筛选与 #71 正式恢复和独立包去重。[第 6 轮](PRJ-02-VERIFICATION.md#6-2026-12-27-macos-补证)补验混合扫描、项目时间、恢复范围、历史路径与包拒绝。[第 7 轮](PRJ-02-VERIFICATION.md#7-2026-12-27-macos-首轮独审返修)补验首批中断、旧目录移动和已授权归档阅读。[第 8 轮](PRJ-02-VERIFICATION.md#8-2026-12-27-macos-同版批次整合)核对 #72 两种发布顺序及批次恢复选版。[第 9 轮](PRJ-02-VERIFICATION.md#9-2026-12-27-macos-首项目变化复验)验证首次准备失败后移除或新增首项目。[第 10 轮](PRJ-02-VERIFICATION.md#10-2026-12-27-macos-首批失败后固定单选)核对动态全部失败后改为固定单选与多根整合。[第 11 轮](PRJ-02-VERIFICATION.md#11-2026-12-27-macos-同设备-default-恢复)验证同设备恢复与移动拒绝。[第 12 轮](PRJ-02-VERIFICATION.md#12-2026-12-27-macos-归档图片重授)验证图片重授与归档双向变更。[第 13 轮](PRJ-02-VERIFICATION.md#13-2026-12-27-macos-同设备项目入口)核对同设备项目恢复及跨入口复用。[第 14 轮](PRJ-02-VERIFICATION.md#14-2026-12-27-macos-移空后的归档状态)核对已确认移空后的归档与重试。

[分页与来源隔离](RST-01-VERIFICATION.md#7-2026-12-28-分页与来源隔离复验) · [Local 恢复预览](RST-01-VERIFICATION.md#6-2026-12-28-local-恢复预览) · [项目与新版回执整合](RST-01-VERIFICATION.md#4-2026-12-26-项目与新版回执整合复验) · [来源授权与目标状态复验](RST-01-VERIFICATION.md#3-2026-12-26-来源授权和目标状态复验) · [RST-01 项目预览和增量恢复](RST-01-VERIFICATION.md) · macOS CLI，关联 RST-02、RST-05 与 SEC-03。删除仅核对计划层。

[Local 明文四向双版本恢复](CFG-03-VERIFICATION.md#逐格核对) · [Git 根信任反例](CFG-03-VERIFICATION.md#检查与失败保留)。

[S3 探测与正式批次复验](CFG-01-VERIFICATION.md#s3-探测与正式批次复验-2026-12-27) · CFG-01、CFG-02、BKP-01、REL-02 的探测收尾、候选恢复拒绝、并发更新与旧确认重放。

[S3 隔离服务](CFG-01-VERIFICATION.md#s3-隔离服务-2026-12-27) · CFG-01、CFG-02、BKP-01、REL-02 的 Mac CLI 配置、RustFS 条件发布、批次查证和两版恢复。

[Git 专用仓库](CFG-01-VERIFICATION.md#git-专用仓库-2026-12-26) · CFG-01、CFG-02、BKP-01、REL-02 的 Mac 配置、凭证交接、批次发布与新设备按版恢复。[独审返修复验](CFG-01-VERIFICATION.md#git-批次与匿名探测复验-2026-12-26)覆盖未知批次查证和匿名探测。[迟到发布复验](CFG-01-VERIFICATION.md#git-迟到发布复验-2026-12-27)核对推送中断与回执收敛。

[Local 加入与切换](CFG-01-VERIFICATION.md#local-加入与切换-2026-12-26) · CFG-01、DEV-01、SEL-03 的 macOS CLI 开发验证及[配置锁竞争复验](CFG-01-VERIFICATION.md#配置锁竞争复验-2026-12-26)。

[第八批独立包续聊复验](QRY-01-VERIFICATION.md#第八批独立包续聊复验-2026-12-26) · 三端九组回环续聊与离线读回通过。

[配置内 Local 连续登记](RST-03-VERIFICATION.md#9-2026-12-28-配置内-local-连续登记) · RST-03-01～03、SEL-02-01/02，同库三版与双重丢失复验。

[双重丢失与接收清单](RST-03-VERIFICATION.md#8-2026-12-28-双重丢失与接收清单) · RST-03-01～03、SEL-02-01/02、BKP-01-02，整合 #88 后的 macOS 开发复验。

[中间版本回执缺失](RST-03-VERIFICATION.md#7-2026-12-28-中间版本回执缺失) · RST-03-01～03、SEL-02-01～02，macOS Local 三版双入口及独立会话对照。

[归属错置复验](RST-03-VERIFICATION.md#6-2026-12-28-可解析的错误归属) · [回执缺失与会话隔离](RST-03-VERIFICATION.md#5-2026-12-28-回执缺失与会话隔离) · [较新会话版本与旧目标](RST-03-VERIFICATION.md#4-2026-12-28-较新会话版本与旧目标) · macOS Local 开发验证，覆盖 RST-03-01～03、SEL-02-01～02 和 BKP-01-02。

[来源推进复验](RST-03-VERIFICATION.md#3-2026-12-26-来源推进复验) · [RST-03 单项中断续办](RST-03-VERIFICATION.md) · macOS CLI，含 RST-04 和 REL-02 的单线程开发断言。

[发布身份与逐轮来源](RST-04-VERIFICATION.md#12-2026-12-27-发布身份与逐轮来源) · [三后端整合](RST-04-VERIFICATION.md#11-2026-12-27-三后端整合) · [目标策略和缺图复验](RST-04-VERIFICATION.md#10-2026-12-27-目标策略和缺图复验) · [连续换机](RST-04-VERIFICATION.md#9-2026-12-27-连续换机) · macOS CLI 三个独立宿主，含 DEV-01、DEV-02、BND-03、MED-02 开发补证。

[主线整合专项复验](RST-04-VERIFICATION.md#8-2026-12-27-主线整合专项复验) 仅计 macOS 开发补证。

[M1 多归属修复复验](RST-04-VERIFICATION.md#15-2026-12-27-m1-多归属修复复验) · 三端单端多目标提示及冻结后读回，修复候选重建，Local 6/6、标题风险 24/24，待主线冻结。

[M1 同版复验](RST-04-VERIFICATION.md#14-2026-12-27-m1-同版复验) · 本地候选三端 CI、373 项并集、标题风险 24/24 和 Local 六组。

[M1 修复候选复验](RST-04-VERIFICATION.md#13-2026-12-27-m1-修复候选复验) · 同版标题风险旧版 14/16、修复版 16/16，含两端 326 项清单及 S3 补验。该轮归档时 Local 3/6，后续补验见第 14 轮。保留[旧候选正式验收](RST-04-VERIFICATION.md#7-2026-12-26-m1-正式验收)。

[PR 62 返修复验](RST-04-VERIFICATION.md#6-2026-12-26-pr-62-返修复验) · [原始条目和旧版重放复验](RST-04-VERIFICATION.md#5-2026-12-26-原始条目和旧版重放复验) · [加入与切换复验](RST-04-VERIFICATION.md#4-2026-12-26-加入与切换复验) · [原文许可和冻结撤权复验](RST-04-VERIFICATION.md#3-2026-12-26-阅读权限复验) · [RST-04 正式 Local 旧版恢复与重启续聊](RST-04-VERIFICATION.md) · macOS CLI，含 BKP-01、SEC-03、RST-01～03 和 BND-03 的开发断言。

## 本机采集范围核对

[Linux 只读挂载与目录权限复验](CFG-01-VERIFICATION.md#linux-挂载与权限复验-2026-12-26)，只读目标和 HOME 均在初始化写入前拒绝。

[ARM64 原生包](ENT-01-VERIFICATION.md#arm64-原生包-2026-12-26) · [Linux ARM64 开发复验](QRY-01-VERIFICATION.md#linux-arm64-2026-12-26) 覆盖空环境配置、绑定、授权发布与断源分页读回，未重判 LV01。

LV01 [逐场景反例及未测原因](QRY-01-VERIFICATION.md#lv01-macos-反例与未测范围) · [macOS 许可与发布锁补证](QRY-01-VERIFICATION.md#lv01-macos-许可与发布锁)。冻结 3fd05e5，包 SHA256 b9e204b4c01d877da5e1cbc9acfccafe23fc01ddfcacdda75c0c2a9917d0accb。macOS 官方宿主、CLI、独立 TCP RPC 与 Core 分层实测。仅同机明文子集，[Linux 缺少初始化、绑定和业务 RPC](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)，未放行。场景及限制见 [ENT-01](ENT-01-VERIFICATION.md#lv01-macos-2026-12-25) · [ENT-02](ENT-02-VERIFICATION.md#lv01-macos-2026-12-25) · [CFG-01](CFG-01-VERIFICATION.md#lv01-macos-2026-12-25) · [DEV-01](DEV-01-VERIFICATION.md#lv01-macos-2026-12-25) · [ENT-03](ENT-03-VERIFICATION.md#lv01-macos-2026-12-25) · [BND-01](BND-01-VERIFICATION.md#lv01-macos-2026-12-25) · [PRJ-01](PRJ-01-VERIFICATION.md#lv01-macos-2026-12-25) · [PRJ-02](PRJ-02-VERIFICATION.md#lv01-macos-2026-12-25) · [PRJ-03](PRJ-03-VERIFICATION.md#lv01-macos-2026-12-25) · [SEL-01](SEL-01-VERIFICATION.md#lv01-macos-2026-12-25) · [REL-03](REL-03-VERIFICATION.md#lv01-macos-2026-12-25) · [BKP-02](BKP-02-VERIFICATION.md#lv01-macos-2026-12-25) · [MED-01](MED-01-VERIFICATION.md#lv01-macos-2026-12-25) · [SEC-01](SEC-01-VERIFICATION.md#lv01-macos-2026-12-25) · [SEC-02](SEC-02-VERIFICATION.md#lv01-macos-2026-12-25) · [BKP-01](BKP-01-VERIFICATION.md#lv01-macos-2026-12-25) · [REL-01](REL-01-VERIFICATION.md#lv01-macos-2026-12-25) · [REL-02](REL-02-VERIFICATION.md#lv01-macos-2026-12-25) · [QRY-01](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25) · [QRY-03](QRY-03-VERIFICATION.md#lv01-macos-2026-12-25) · [QRY-04](QRY-04-VERIFICATION.md#lv01-macos-2026-12-25)。

本机数据 RPC 续页范围复验，轮次和条目游标绑定页大小。[BKP-01-01](BKP-01-VERIFICATION.md#33-2026-12-25-续页范围复验) · [REL-01-01](REL-01-VERIFICATION.md#17-2026-12-25-续页范围复验) · [QRY-01-02](QRY-01-VERIFICATION.md#38-2026-12-25-续页范围复验) · [QRY-03-01](QRY-03-VERIFICATION.md#27-2026-12-25-续页范围复验) · [QRY-04-01](QRY-04-VERIFICATION.md#14-2026-12-25-续页范围复验)

本机数据 RPC 许可隔离复验，CLI 单独许可不开放 RPC。[BKP-01-01](BKP-01-VERIFICATION.md#32-2026-12-25-rpc-许可隔离) · [REL-01-01](REL-01-VERIFICATION.md#16-2026-12-25-rpc-许可隔离) · [QRY-01-02](QRY-01-VERIFICATION.md#37-2026-12-25-rpc-许可隔离) · [QRY-03-01](QRY-03-VERIFICATION.md#26-2026-12-25-rpc-许可隔离) · [QRY-04-01](QRY-04-VERIFICATION.md#13-2026-12-25-rpc-许可隔离)

macOS 明文 Local 数据 RPC v1，同机子集通过，整项仍受阻。[BKP-01-01](BKP-01-VERIFICATION.md#31-2026-12-25-local-rpc-v1) · [REL-01-01](REL-01-VERIFICATION.md#15-2026-12-25-local-rpc-v1) · [QRY-01-02](QRY-01-VERIFICATION.md#36-2026-12-25-local-rpc-v1) · [QRY-03-01](QRY-03-VERIFICATION.md#25-2026-12-25-local-rpc-v1) · [QRY-04-01](QRY-04-VERIFICATION.md#12-2026-12-25-local-rpc-v1)

正式配置断源读回，macOS 明文 Local CLI 子集通过，整项仍受阻。[QRY-01-02](QRY-01-VERIFICATION.md#35-2026-12-25-联合确认与断源复验) · [QRY-03-01](QRY-03-VERIFICATION.md#24-2026-12-25-联合确认与断源复验) · [QRY-04-01](QRY-04-VERIFICATION.md#11-2026-12-25-跨项目单答复复验) · [BKP-01-01](BKP-01-VERIFICATION.md#30-2026-12-25-联合确认与断源复验) · [BKP-02-01](BKP-02-VERIFICATION.md#29-2026-12-25-联合确认与断源复验) · [ENT-02-03](ENT-02-VERIFICATION.md#37-2026-12-25-跨项目单答复复验) · [ENT-03-01](ENT-03-VERIFICATION.md#21-2026-12-25-跨项目单答复复验)

LA16 预置项目零命中复验，观察数与补查结果分列。[BKP-01](BKP-01-VERIFICATION.md#28-2026-12-25-la16-零命中复验) · [PRJ-01](PRJ-01-VERIFICATION.md#4-2026-12-25-la16-零命中复验) · [PRJ-02](PRJ-02-VERIFICATION.md#4-2026-12-25-la16-零命中复验) · [SEL-01](SEL-01-VERIFICATION.md#11-2026-12-25-la16-零命中复验)

LA16 本机单项目实机与合成 RPC，读回限 Core，整项受阻。[PRJ-01](PRJ-01-VERIFICATION.md#3-2026-12-25-la16) · [PRJ-02](PRJ-02-VERIFICATION.md#3-2026-12-25-la16) · [SEL-01](SEL-01-VERIFICATION.md#10-2026-12-25-la16) · [BKP-01](BKP-01-VERIFICATION.md#27-2026-12-25-la16)

LA15 仅核对文档，产品测试 0 项，验收受阻。[PRJ-01-03](PRJ-01-VERIFICATION.md#2-2026-12-25-la15-文档核对) · [PRJ-02-01](PRJ-02-VERIFICATION.md#2-2026-12-25-la15-文档核对) · [SEL-01-02、SEL-01-04](SEL-01-VERIFICATION.md#9-2026-12-25-la15-文档核对) · [BKP-01-01](BKP-01-VERIFICATION.md#26-2026-12-25-la15-文档核对)

## 业务需求

[CFG-01、BND-01、BKP-01、QRY-01 与 RST-01 第七批普通用户复验](QRY-01-VERIFICATION.md#第七批普通用户复验-2026-12-26) · 三端 CI 与适用补测通过，九组备份读回通过，实际恢复受阻。

macOS 原生候选包，明文单项目 CLI 子集通过，整项受阻。[ENT-01-03](ENT-01-VERIFICATION.md#11-2026-12-25-许可提示复验) · [ENT-02-03、ENT-02-04](ENT-02-VERIFICATION.md#39-2026-12-25-许可提示复验) · [REL-01-01](REL-01-VERIFICATION.md#14-2026-12-25-许可提示复验)

- LA08 正式配置单项目备份 · [BKP-01-01](BKP-01-VERIFICATION.md#25-2026-12-25-la08-双平台复验)、[BKP-02-01](BKP-02-VERIFICATION.md#27-2026-12-25-la08-双平台复验)、[REL-01-01](REL-01-VERIFICATION.md#12-2026-12-25-la08-双平台复验)、[REL-02-01](REL-02-VERIFICATION.md#18-2026-12-25-la08-双平台复验)、[SEC-02-03](SEC-02-VERIFICATION.md#23-2026-12-25-la08-双平台复验)。6b22799 在 macOS 官方隔离宿主及合成来源、Linux 合成来源通过指定 CLI 断言，Linux 官方宿主未验，正式验收受阻。

- [分页复验 BKP-02-02](BKP-02-VERIFICATION.md#16-2026-12-25-la05-分页复验) 异常页立即停读。[BKP-02-02 LA05](BKP-02-VERIFICATION.md#15-2026-12-25-la05) 官方活动和归档各核对一轮，缺页拒绝，正式验收受阻。
- [分页复验 PRJ-03-02](PRJ-03-VERIFICATION.md#3-2026-12-25-la05-分页复验) 异常页立即停读。[PRJ-03-02 LA05](PRJ-03-VERIFICATION.md#2-2026-12-25-la05) 线程移出时停止后续正文请求，未推断删除，正式验收受阻。
- [分页复验 SEL-01-02](SEL-01-VERIFICATION.md#8-2026-12-25-la05-分页复验) 异常页立即停读。[SEL-01-02 LA05](SEL-01-VERIFICATION.md#7-2026-12-25-la05) 只选 A，B 新增会话未计入预览，正式验收受阻。
- [ENT-01 可用的产品入口](ENT-01-VERIFICATION.md#4-2026-12-24-k10-集成复验) · ENT-01-03 客户端层及 [ENT-01-02 安装与 ENT-01-03 启动器](ENT-01-VERIFICATION.md#6-2026-12-24-k11-主线复验)、[ENT-01-03 本机服务](ENT-01-VERIFICATION.md#7-2026-12-24-k13-本机服务)本层通过，正式验收受阻。 [ENT-01-01 B16](ENT-01-VERIFICATION.md#8-2026-12-24-b16-本地命令)原生 CLI 独立备份与查阅，核对成功、部分完成和用法错误，缺真实 Skill、恢复与同步。 [B16 返修复验](ENT-01-VERIFICATION.md#9-2026-12-24-b16-返修复验)伪终端取消明确未发布，退出 1。
- [ENT-02 任务结果与退出状态](ENT-02-VERIFICATION.md#4-2026-12-24-f06-集成复验) · [CLI 能力与未发布结果](ENT-02-VERIFICATION.md#9-2026-12-24-cli-能力与未发布结果)、ENT-02-03 入口层及 [ENT-02-01 受控生命周期](ENT-02-VERIFICATION.md#8-2026-12-24-k10-集成复验)通过，正式验收受阻。 · [LA01 本机预览](ENT-02-VERIFICATION.md#12-2026-12-25-la01-acl-复验) · [LA10 终端状态与年份边界](ENT-02-VERIFICATION.md#20-2026-12-25-la10-终端状态与年份边界) 年份越界且带时间条件时报告缺口并退出 1。空仓库或无命中退出 0，非空仓库缺引用、失效游标或范围内匿名缺口退出 1，范围外不可读成员不影响空页。查询含时间缺口时各页均退出 1，即使本页只有命中。 [LA11](ENT-02-VERIFICATION.md#33-2026-12-25-la11-引号转义复验) 十五组非法参数退出 2，三个读取命令遇残留载荷或版本不符退出 1，合法操作读回退出 0。
- [ENT-03 已确认的操作决定](ENT-03-VERIFICATION.md#4-2026-12-24-k10-集成复验) · ENT-03-01 授权层通过，正式验收受阻。 [LA07 ENT-03-01 组合复验](SEC-01-VERIFICATION.md#13-2026-12-25-la07-组合复验)覆盖候选变化、取消、暂缓及版本复用免确认。 · [LA02 ENT-03-01](ENT-03-VERIFICATION.md#8-2026-12-25-la02) 取消、换目录与并发答复不会重复提交 · [复验](ENT-03-VERIFICATION.md#9-2026-12-25-la02-复验) 空目录替换后重新提问，旧答复不写入 · [LA02 主线整合](ENT-03-VERIFICATION.md#10-2026-12-25-la02-主线整合) · [ENT-03-01 LA04](ENT-03-VERIFICATION.md#11-2026-12-25-la04)、[改选失败](ENT-03-VERIFICATION.md#15-2026-12-25-la04-改选失败)、[候选恢复](ENT-03-VERIFICATION.md#14-2026-12-25-la04-候选恢复)及[确认失效复验](ENT-03-VERIFICATION.md#12-2026-12-25-la04-复验)及[离线暂缓](ENT-03-VERIFICATION.md#13-2026-12-25-la04-离线暂缓) 确认后保存一次，暂缓、目录替换、锁冲突与重复答复均未成功提交 · [LA12 ENT-03-01](ENT-03-VERIFICATION.md#16-2026-12-25-la12) 本机 RPC 子集通过 · [LA12 目标复验](ENT-03-VERIFICATION.md#17-2026-12-25-la12-目标复验)
- [CFG-01 已验证的存储配置](CFG-01-VERIFICATION.md) · CFG-01-02 Core 内存存储，正式验收受阻 · [LA01 本机预览](CFG-01-VERIFICATION.md#5-2026-12-25-la01-acl-复验) · [LA02 CFG-01-02](CFG-01-VERIFICATION.md#6-2026-12-25-la02) 确认空目标后建立明文仓库，拒绝覆盖并可重开 · [复验](CFG-01-VERIFICATION.md#7-2026-12-25-la02-复验) 拒绝缺失来源与配置目录的大小写别名 · [LA02 主线整合](CFG-01-VERIFICATION.md#8-2026-12-25-la02-主线整合) · [LA12 CFG-01-02](CFG-01-VERIFICATION.md#9-2026-12-25-la12) 本机 RPC 子集通过 · [LA12 目标复验](CFG-01-VERIFICATION.md#10-2026-12-25-la12-目标复验)
- [CFG-02 本机凭证交付结果](CFG-02-VERIFICATION.md#5-2026-12-26-整合主线复验) · CFG-02-01～04 Mac CLI 与隔离浏览器开发验证通过，补充[默认绑定独立读回](CFG-02-VERIFICATION.md#6-2026-12-26-默认绑定独立读回)，正式验收受阻。
- [DEV-01 设备身份与来源记录](DEV-01-VERIFICATION.md#3-2026-12-24-f07-主线复验) · DEV-01-01 Core 身份层通过，真实发布与恢复验收受阻。 · [LA02 DEV-01-03](DEV-01-VERIFICATION.md#4-2026-12-25-la02) 新进程重开 UUID 与独立读取的身份一致 · [复验](DEV-01-VERIFICATION.md#5-2026-12-25-la02-复验) 合入组合复验设备 UUID 稳定 · [LA02 主线整合](DEV-01-VERIFICATION.md#6-2026-12-25-la02-主线整合)
- [PRJ-04 本机组织偏好](PRJ-04-VERIFICATION.md#8-2026-12-24-b07-风险复核整合) · PRJ-04-01 Core 补证通过，正式验收受阻。
- [BND-03 跨设备逐根映射与续聊](BND-03-VERIFICATION.md) · [已信任 Git 连续换机与版本核对](BND-03-VERIFICATION.md#8-2026-12-28-已信任-git-连续换机与版本核对) · [整合复验](BND-03-VERIFICATION.md#7-2026-12-28-整合恢复预览) · [拒绝后改选与交接冻结](BND-03-VERIFICATION.md#6-2026-12-28-默认目标与未完成交接) · [Git 与自定义项目根信任](BND-03-VERIFICATION.md#5-2026-12-28-原生信任与工具落点) · BND-01～03 的 macOS CLI 开发断言、独立重开和回传，[独立包与本机补证](BND-03-VERIFICATION.md#3-2026-12-27-独立包与本机补证)及[单来源根与非首目标根](BND-03-VERIFICATION.md#4-2026-12-27-单来源根与非首目标根)，正式三端验收受阻。
- [BND-01 已确认的项目关联](BND-01-VERIFICATION.md#8-2026-12-24-b07-风险复核整合) · BND-01-01 Core 补证通过，正式验收受阻。 [BND-01-03 LA03](BND-01-VERIFICATION.md#10-2026-12-25-la03-主线整合) 同 Remote 三个同名项目按原生 ID 和根区分，分页与官方列表一致，见[开发版接口](../../20-interfaces/INTERFACE.md#macaron-session-sync-调用边界)。 · [BND-01-02 LA04](BND-01-VERIFICATION.md#11-2026-12-25-la04)、[候选恢复](BND-01-VERIFICATION.md#14-2026-12-25-la04-候选恢复)及[确认失效复验](BND-01-VERIFICATION.md#12-2026-12-25-la04-复验) 缺目录不创建，重开仅列选中映射，替换来源或根后拒绝复用 · [LA04 主线整合](BND-01-VERIFICATION.md#13-2026-12-25-la04-主线整合) · [LA12 BND-01-02](BND-01-VERIFICATION.md#15-2026-12-25-la12) 本机 RPC 子集通过 · [LA12 目标复验](BND-01-VERIFICATION.md#16-2026-12-25-la12-目标复验)
- [SEL-01-02 LA03](SEL-01-VERIFICATION.md#3-2026-12-25-la03-主线整合) 新增 C 后 A、B 列表旧游标失效，刷新显示三个候选，交互与无人值守枚举均不写选择，正式验收受阻。 · [SEL-01-04 LA04](SEL-01-VERIFICATION.md#4-2026-12-25-la04)、[候选恢复](SEL-01-VERIFICATION.md#6-2026-12-25-la04-候选恢复)及[确认失效复验](SEL-01-VERIFICATION.md#5-2026-12-25-la04-复验) 错根、多根、未知 ID 和项目混选均拒绝，未选项目不变
- [BKP-01 独立可读的备份版本](BKP-01-VERIFICATION.md#11-2026-12-24-b08-元数据遮盖复验) · [CLI 全跳过保护](BKP-01-VERIFICATION.md#14-2026-12-24-cli-全跳过保护)。B08 PR #32，第 11 轮复验（代码 `3c45ce3`），main 基线 `a88215e`。BKP-01-01 Linux Core 转义元数据等字节遮盖、两版同机副本离线读回与仅供查询标记通过。原沙盒 `test:ci` 失败。MASTER 在 Linux SSH 环境对本轮代码提交前的同一工作树运行 `pnpm run ci`，退出 0。真实入口与跨设备验收受阻。 [BKP-01-01 B16](BKP-01-VERIFICATION.md#12-2026-12-24-b16-本地命令)单项目两版独立发布、重复不写、部分完成与离线读回，缺真实来源和第二台断网设备。 [B16 返修复验](BKP-01-VERIFICATION.md#13-2026-12-24-b16-返修复验)取消后仓库文件及设备引用不变。 [macOS 有效历史](BKP-02-VERIFICATION.md#30-2026-12-26-有效历史)覆盖改名和追加复用旧段。
- [BKP-02 压缩归档样本](BKP-02-VERIFICATION.md#31-2026-12-26-压缩归档样本) · [存储配置整合复验](BKP-02-VERIFICATION.md#32-2026-12-26-存储配置整合)通过。macOS Core 样本重建及损坏拒读通过，产品压缩包导入未覆盖。 [BKP-02 备份完整性结论](BKP-02-VERIFICATION.md#5-2026-12-24-f03-空附件复验) · BKP-02-01 Core 合成快照引用层及[分段与问答索引](BKP-02-VERIFICATION.md#10-2026-12-24-b03-主线复验)通过，[BKP-02-02 采集前置层](BKP-02-VERIFICATION.md#7-2026-12-24-b01-主线复验)合成复验通过，正式验收受阻。 [Linux Core 预览](BKP-02-VERIFICATION.md#11-2026-12-25-la06-内嵌媒体预览)8 处引用去重为 3 份内容，独立摘要一致。 [LA09 BKP-02-01](QRY-01-VERIFICATION.md#la09-bkp-02-01) 断网索引降级与必需段拒读通过。 [目录读取复验](QRY-01-VERIFICATION.md#8-2026-12-25-la09-目录读取复验)本层通过。 [索引完好时独立缺段与截断均拒读](BKP-02-VERIFICATION.md#12-2026-12-25-la09-必需段独立故障)。[整合后索引降级与必需段拒读通过](BKP-02-VERIFICATION.md#13-2026-12-25-la09-读取整合复验)。[四组索引与必需段故障复验通过](BKP-02-VERIFICATION.md#14-2026-12-25-la09-配置整合)。 [macOS 有效历史](BKP-02-VERIFICATION.md#30-2026-12-26-有效历史)覆盖Fork、回退与压缩标记断源读回，损坏拒读。
- [SYN-04 主会话与侧边历史](SYN-04-VERIFICATION.md#22-2026-12-29-整合多来源候选) · [双端交换](SYN-04-VERIFICATION.md#7-2026-12-28-local-双端分叉)、断源读回、授权及严格追加开发复验。正式 Sync 和跨平台验收受阻。
- [QRY-01 离线归档项目](QRY-01-VERIFICATION.md#3-2026-12-24-b09-身份复验) · QRY-01-02 Core 本地读取通过，正式验收受阻。 [QRY-01-02 B16](QRY-01-VERIFICATION.md#4-2026-12-24-b16-本地命令)断源重开独立终端和 JSON 选读两版对话、操作与附件引用，缺真实授权、无 Codex 环境断网 RPC 验证。 [B16 返修复验](QRY-01-VERIFICATION.md#5-2026-12-24-b16-返修复验)派生索引缺失时提示降级，必需段缺失和越权均拒绝。 [LA09 QRY-01-02](QRY-01-VERIFICATION.md#la09-qry-01-02) Linux 断源断网读回两版，[终端回答复验](QRY-01-VERIFICATION.md#7-2026-12-25-la09-终端回答复验)检出漏答。 [目录读取复验](QRY-01-VERIFICATION.md#8-2026-12-25-la09-目录读取复验)本层通过。 [终端字段复验](QRY-01-VERIFICATION.md#9-2026-12-25-la09-终端字段复验)检出四类输出偏差。 [主线两版复验](QRY-01-VERIFICATION.md#10-2026-12-25-la09-主线复验)。[入口整合后两版读回通过](QRY-01-VERIFICATION.md#11-2026-12-25-la09-入口整合复验)。[旧配置断源读回两版通过](QRY-01-VERIFICATION.md#12-2026-12-25-la09-配置整合)。 · [LA10 终端状态与年份边界](QRY-01-VERIFICATION.md#20-2026-12-25-la10-终端状态与年份边界) 终端显示设备、遮盖状态和完整性未知。断源后仅用列表逐项打开两版，旧清单可读，未改内容复用原版。快照列表校验目录与清单后跳过时间范围外的快照正文。 [LA11](QRY-01-VERIFICATION.md#33-2026-12-25-la11-引号转义复验) 断源读回四类命令操作、问答和图片引用，路径元数据不展示，说明文字可读，不透明媒体和参数含空白的载荷拒读，覆盖引号内转义空白。
- [QRY-02-09 搜索采集缺口](QRY-02-VERIFICATION.md#evidence-qry-02-09) · TEST-27，macOS Local 固定与聚合搜索、补采和未授权来源对照。
- [QRY-02 历史命中集合](QRY-02-VERIFICATION.md#逐项实测) · macOS 固定快照开发验证，覆盖 QRY-02-02～05、QRY-04-01/02 及 ENT-02-02 的查询子集。[返修复验](QRY-02-VERIFICATION.md#返修复验)核对 101 个会话、逐页撤权。[字符与定位复验](QRY-02-VERIFICATION.md#字符与定位复验)覆盖 Unicode 折叠及控制字符。[标题分页复验](QRY-02-VERIFICATION.md#标题分页复验)核对超长标题及普通续页。[整合复验](QRY-02-VERIFICATION.md#整合复验)含原生信任基线。[定位缺口复验](QRY-02-VERIFICATION.md#定位缺口复验)核对超长标识后续页。[组合页预算复验](QRY-02-VERIFICATION.md#组合页预算复验)核对长会话与条目标识组合下的两页命中及跳转。[CLI 跳转补证](QRY-02-VERIFICATION.md#长标识跳转补证)核对四次读回。
- [QRY-03 固定版本的历史页](QRY-03-VERIFICATION.md#9-2026-12-25-la10-终端状态与年份边界) · 越界时间排在有效时间之后，筛选时列为缺口。命中和时间缺口共用每页限额，缺口排在命中后。会话按更新时间倒序，同时间按 ID 升序，发布新版后原页顺序不变，逐项读回固定版本，换版或收窄许可后拒绝续页。 [LA11](QRY-03-VERIFICATION.md#22-2026-12-25-la11-引号转义复验) 发布新版后按原版拼页，顺序和字节范围一致，指令未执行，跨块转义空白未绕过检查。
- [QRY-04 获准返回的历史内容](QRY-04-VERIFICATION.md#2-2026-12-25-la09) · [LA09 QRY-04-01](QRY-01-VERIFICATION.md#la09-qry-04-01) 本机项目隔离和撤权通过，正式验收受阻。 [目录读取复验](QRY-01-VERIFICATION.md#8-2026-12-25-la09-目录读取复验)本层通过。 [主线撤权复验](QRY-04-VERIFICATION.md#3-2026-12-25-la09-主线复验)。[无附件线程单独撤权后拒读，另一线程仍可读](QRY-04-VERIFICATION.md#4-2026-12-25-la09-独立撤销线程授权)。[新旧配置并存时拒读旧快照](QRY-04-VERIFICATION.md#5-2026-12-25-la09-配置隔离)。 · [LA12 QRY-04-01](QRY-04-VERIFICATION.md#6-2026-12-25-la12) 本机 RPC 子集通过 · [LA12 目标复验](QRY-04-VERIFICATION.md#7-2026-12-25-la12-目标复验)
- [MED-01-01 原图读回与许可](MED-01-VERIFICATION.md#evidence-med-01-01) · macOS 合成样本，含首轮失败与定向复验。
- [MED-01 备份中的关联资源](MED-01-VERIFICATION.md#7-2026-12-24-med01a-查询整合复验) · MED-01-01～03 合成图片离线读取、逐引用缺口与缺失标记，正式验收受阻。[Mac 正式 Local 媒体](MED-01-VERIFICATION.md#10-2026-12-26-local-媒体往返)覆盖 MED-01、MED-02、BKP-02 的 Mac 开发子集。[跨轮定位](MED-01-VERIFICATION.md#12-2026-12-26-跨轮定位)核对预览与部分发布中的受阻与缺失位置。 [Linux Core 预览](MED-01-VERIFICATION.md#8-2026-12-25-la06-内嵌媒体预览)5 处图片与 3 处工具附件归属、8 处缺口及非法引用拒绝。 [LA07 MED-01-03 组合复验](SEC-01-VERIFICATION.md#13-2026-12-25-la07-组合复验)覆盖内嵌及外置图片越权排除与换图失效。 [混合项目复验](MED-01-VERIFICATION.md#13-2026-12-26-项目恢复整合) [旧快照兼容复验](MED-01-VERIFICATION.md#14-2026-12-26-旧快照兼容) [Git 发布整合](MED-01-VERIFICATION.md#15-2026-12-27-git-发布整合)
- [MED-02 会话中的可用附件](MED-02-VERIFICATION.md#5-2026-12-24-k07-历史判定整合复验) · MED-02-01 合成映射与隔离目标复验通过，正式验收受阻。
- [SEC-01 敏感风险摘要](SEC-01-VERIFICATION.md#10-2026-12-24-sec01a-遮盖规则整合复验) · SEC-01-01、SEC-01-02 公开接口复验通过，正式验收受阻。 [LA07 SEC-01-01、SEC-01-02 组合复验](SEC-01-VERIFICATION.md#13-2026-12-25-la07-组合复验)覆盖风险摘要、独立项继续及旧答复失效。 [macOS 有效历史](BKP-02-VERIFICATION.md#30-2026-12-26-有效历史)覆盖合成风险计数、取消、授权失效与跳过隔离。
- [SEC-02 仅供查询的遮盖副本](SEC-02-VERIFICATION.md#9-2026-12-24-b06-发布日志整合复验) · SEC-02-01、SEC-02-03 完整历史副本层与模拟拒绝通过，正式验收受阻。 [LA07 SEC-02-01、SEC-02-02 组合复验](SEC-01-VERIFICATION.md#13-2026-12-25-la07-组合复验)覆盖复用版本用途、正文、消息索引、命令输出与 JSON 转义字节对照。 [macOS 有效历史](BKP-02-VERIFICATION.md#30-2026-12-26-有效历史)覆盖原始条目的 3、6、6 字节遮盖。
- [REL-02 中断后的最终结果](REL-02-VERIFICATION.md) · [REL-02-01 发布日志复验](REL-02-VERIFICATION.md#7-2026-12-24-f08-媒体恢复整合复验)、REL-02-02 隔离测试设施，正式验收受阻
- [REL-03-02 未知格式拒写](REL-03-VERIFICATION.md#evidence-rel-03-02) · macOS 本地仓库和独立包合成样本通过。
- [REL-03 版本支持范围](REL-03-VERIFICATION.md#4-2026-12-24-b03-主线复验) · REL-03-01 合成判定层通过，跨版本实机验收受阻。 [REL-03-01 LA03](REL-03-VERIFICATION.md#6-2026-12-25-la03-主线整合) 跳过无执行位或启动被拒的候选，握手失败不切换宿主，旧宿主拒绝，实验能力缺失、未知结构、重复 ID、跨来源游标和两次读取漂移均不返回部分结果。
- [MNT-01 环境检查报告](MNT-01-VERIFICATION.md) · [第 7 轮正式 RPC 与能力对照](MNT-01-VERIFICATION.md#mnt-rpc-20261230)、[MNT-01-01、MNT-01-02 受信宿主复验](MNT-01-VERIFICATION.md#mnt-host-20261230)、MNT-01-01 Unix Provider、[MNT-01-01 与 MNT-01-02 的 doctor 静态复验](MNT-01-VERIFICATION.md#5-2026-12-24-mnt01a-握手复验)，正式验收受阻
- [MNT-02-02 最近正式任务结果](MNT-02-VERIFICATION.md#evidence-mnt-02-02) · TEST-30，macOS Local 重启读回、已核实成员与未知对象、设备和数据集隔离开发验证。[第二轮](MNT-02-VERIFICATION.md#mnt-02-02-repair-20261230)补测三项成功时间、失败成员及摘要告警。[第三轮](MNT-02-VERIFICATION.md#mnt-02-02-project-20261230)核对单项目和多项目恢复失败成员。[第四轮](MNT-02-VERIFICATION.md#mnt-02-02-sync-20261230)核对同步部分接收、缺失和补回。
- [MNT-02 同步状态与差异](MNT-02-VERIFICATION.md) · [MNT-02-04 单项目差异](MNT-02-VERIFICATION.md#diff-local)及[来源变更复验](MNT-02-VERIFICATION.md#diff-recheck)、[单端续写整合复验](MNT-02-VERIFICATION.md#diff-echo)、[双向多项目及进程回收复验](MNT-02-VERIFICATION.md#diff-multi)及[摘要、发布与批次日志故障复验](MNT-02-VERIFICATION.md#diff-recent)及[双确认复验](MNT-02-VERIFICATION.md#diff-pair)，macOS Local 开发验证
- [MNT-02-05 离线查看](MNT-02-VERIFICATION.md#evidence-mnt-02-05) · [MNT-02-06 观察时效](MNT-02-VERIFICATION.md#evidence-mnt-02-06) · TEST-30，macOS Local 断源、只读 RPC、授权与数据集切换。[第二轮服务端网络取证](MNT-02-VERIFICATION.md#mnt-status-rpc-20261231) · [第三轮摘要与观察隔离](MNT-02-VERIFICATION.md#mnt-offline-134)。
- [MNT-03 本机映射](MNT-03-VERIFICATION.md#local-repair) · TEST-14，MNT-03-01、MNT-03-02，macOS 无备份登记、重绑和分叉保护。 [第二轮](MNT-03-VERIFICATION.md#local-repair-2)核对凭据暂存及写后失联。 [第三轮](MNT-03-VERIFICATION.md#local-repair-3)覆盖既有交接、依赖和冲突保护。 [第四轮](MNT-03-VERIFICATION.md#local-repair-4)补测交接列表冲突。
- [MNT-04-01 分开查看本地与仓库用量及统计依据](MNT-04-VERIFICATION.md#evidence-mnt-04-01) · TEST-36，macOS Local 容量 RPC 对账、不可读与重叠保护及[同步锁复验](MNT-04-VERIFICATION.md#capacity-lock)。
- [MNT-04-02 文件或仓库超限后仍能打开上次有效版本](MNT-04-VERIFICATION.md#evidence-mnt-04-02) · TEST-36，macOS Local 限额边界、独立包部分写入、竞写、旧版读回和[首次提交复验](MNT-04-VERIFICATION.md#quota-recheck)。另见[失败标记清理与新设备接入](MNT-04-VERIFICATION.md#quota-join)。
- [AUT-01 宿主部署结果](AUT-01-VERIFICATION.md#4-2026-12-24-aut01a-主线复验) · AUT-01-01～03 客户端适配和编译面板模拟通过，真实宿主验收受阻。
