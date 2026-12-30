# BKP 备份与快照验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-BACKUP.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-BACKUP.md#windows-用例)

[BKP-01 独立可读的备份版本](#bkp-01) · [BKP-02 备份完整性结论](#bkp-02)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。[旧样本](#旧样本追溯)只定位原范围，证据栏的旧号指向原记录，须核对适用断言后再判定。待补表示缺少已对齐的分项证据。

## BKP-01

**独立可读的备份版本** · [BKP-01](../10-requirements/REQ-BACKUP.md#req-bkp-01)

**补证重点**　以独立版本读回核对发布和复用。复制目录只证明可移植性，未完成候选不可见。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="bkp-01-01"></a>[BKP-01-01](../10-requirements/REQ-BACKUP.md#bkp-01-01) 首次备份 | 正常 | 待核实 | 旧证待核 | Core | [TEST-08](#test-08) | [旧 BKP-01-01](evidence/BKP-01-VERIFICATION.md#sample-bkp-01-01) | — |
| <a id="bkp-01-02"></a>[BKP-01-02](../10-requirements/REQ-BACKUP.md#bkp-01-02) 保留版本 | 正常 | 待核实 | 旧证待核 | Core | [TEST-06](#test-06) | [旧 BKP-01-01](evidence/BKP-01-VERIFICATION.md#sample-bkp-01-01) | — |
| <a id="bkp-01-03"></a>[BKP-01-03](../10-requirements/REQ-BACKUP.md#bkp-01-03) 无变化备份 | 正常 | 待核实 | 旧证待核 | Core | [TEST-06](#test-06) | [旧 BKP-01-02](evidence/BKP-01-VERIFICATION.md#sample-bkp-01-02)、[旧 SEC-03-03](evidence/SEC-03-VERIFICATION.md#sample-sec-03-03) | — |
| <a id="bkp-01-04"></a>[BKP-01-04](../10-requirements/REQ-BACKUP.md#bkp-01-04) 备份可移植 | 正常 | 待核实 | 旧证待核 | Core | [TEST-08](#test-08) | [旧 BKP-01-01](evidence/BKP-01-VERIFICATION.md#sample-bkp-01-01) | — |
| <a id="bkp-01-05"></a>[BKP-01-05](../10-requirements/REQ-BACKUP.md#bkp-01-05) 空采集 | 异常 | 待核实 | 旧证待核 | Core | [TEST-08](#test-08) | [旧 BKP-01-01](evidence/BKP-01-VERIFICATION.md#sample-bkp-01-01) | — |
| <a id="bkp-01-06"></a>[BKP-01-06](../10-requirements/REQ-BACKUP.md#bkp-01-06) 隐藏未发布候选 | 异常 | 待核实 | 旧证待核 | Core | [TEST-34](READINESS-RELIABILITY.md#test-34) | [旧 REL-02-05](evidence/CFG-01-VERIFICATION.md#sample-rel-02-05) | — |

**原判定依据**　[回执缺失与隔离复验](evidence/RST-03-VERIFICATION.md#5-2026-12-28-回执缺失与会话隔离) · [Mac 较新版本开发验证](evidence/RST-03-VERIFICATION.md#4-2026-12-28-较新会话版本与旧目标) 改名复用段，追加两轮新增四个记录段，接收端共享图片一份。 [Local 双版本选择](evidence/CFG-03-VERIFICATION.md#逐格核对)、[Mac 单会话包](evidence/SEL-02-VERIFICATION.md#2-2026-12-27-mac-开发验证) · [Mac S3](evidence/CFG-01-VERIFICATION.md#s3-隔离服务-2026-12-27) 断源按版恢复、重启后上下文核对。[S3 复验](evidence/CFG-01-VERIFICATION.md#s3-探测与正式批次复验-2026-12-27) 候选恢复拒绝及胜者两版断源恢复。[M1 多归属修复复验](evidence/RST-04-VERIFICATION.md#15-2026-12-27-m1-多归属修复复验) 三端独立发布和断源选读两版 · [Mac Git 复验](evidence/CFG-01-VERIFICATION.md#git-批次与匿名探测复验-2026-12-26) 两版独立恢复及重启续聊。[原始条目和旧版重放复验](evidence/RST-04-VERIFICATION.md#5-2026-12-26-原始条目和旧版重放复验) · [正式 Local 单线程补测](evidence/RST-04-VERIFICATION.md) · [macOS 开发复验](evidence/BKP-02-VERIFICATION.md#30-2026-12-26-有效历史) 改名和追加复用旧段。[第七批普通用户复验](evidence/QRY-01-VERIFICATION.md#第七批普通用户复验-2026-12-26) · [三端集成复验](evidence/QRY-01-VERIFICATION.md#三端集成复验-2026-12-26) · [LV01 macOS](evidence/BKP-01-VERIFICATION.md#lv01-macos-2026-12-25)、[补证](evidence/QRY-01-VERIFICATION.md#lv01-macos-许可与发布锁)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[续页范围复验](evidence/BKP-01-VERIFICATION.md#33-2026-12-25-续页范围复验)、[许可隔离复验](evidence/BKP-01-VERIFICATION.md#32-2026-12-25-rpc-许可隔离)、[数据 RPC v1](evidence/BKP-01-VERIFICATION.md#31-2026-12-25-local-rpc-v1) 正式绑定单项目，两版断源独立读回，无变化重试不改目标。[联合确认与断源复验](evidence/BKP-01-VERIFICATION.md#30-2026-12-25-联合确认与断源复验) 新进程两版读回与目标不变复验通过。[正式配置断源读回](evidence/BKP-01-VERIFICATION.md#29-2026-12-25-正式配置断源读回) BKP-01-01 同名 A、B 两个非空项目仅绑定 A。两次发布的快照 ID 不同，关闭来源后新进程每版仅列出 A 的一条会话。 [零命中复验](evidence/BKP-01-VERIFICATION.md#28-2026-12-25-la16-零命中复验) BKP-01-01 预置项目双列表为零，终端和 JSON 均拒绝发布。[LA16](evidence/BKP-01-VERIFICATION.md#27-2026-12-25-la16) BKP-01-01 官方空项目未发布，非空两版独立 Core 读回。[LA15 BKP-01-01](evidence/BKP-01-VERIFICATION.md#26-2026-12-25-la15-文档核对) 仅核对文档。[LA08 双平台 CLI 复验](evidence/BKP-01-VERIFICATION.md#25-2026-12-25-la08-双平台复验)、[Linux eced720 历史轮次](evidence/BKP-01-VERIFICATION.md#21-2026-12-25-la08-linux-列表整合) 首发、两版及无变化复用。 [B16 返修复验](evidence/BKP-01-VERIFICATION.md#13-2026-12-24-b16-返修复验)取消后仓库文件及设备引用不变。[全跳过保护](evidence/BKP-01-VERIFICATION.md#14-2026-12-24-cli-全跳过保护)确认旧版不变、不返回新快照 ID。[BKP-01-01 B16](evidence/BKP-01-VERIFICATION.md#12-2026-12-24-b16-本地命令)单项目两版独立发布、重复不写、部分完成与离线读回。[BKP-01-01 元数据遮盖复验](evidence/BKP-01-VERIFICATION.md#11-2026-12-24-b08-元数据遮盖复验)通过 Linux 合成双线程局部失败隔离、全跳过、缺口重试、项目拒绝、根路径变化复用、历史路径原样读回、空轮次追加、仅状态或时间变化、转义元数据按 JSON 字节数遮盖、两版离线副本读回、四版轮次独立读回、图片与摘要核对、部分成功、首发重试及条件发布保护

## BKP-02

**备份完整性结论** · [BKP-02](../10-requirements/REQ-BACKUP.md#req-bkp-02)

**补证重点**　对照采集前的活动与归档清单、工具配对及原始关系。损坏注入后分别核验定位、拒写与 Verify 只读。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="bkp-02-01"></a>[BKP-02-01](../10-requirements/REQ-BACKUP.md#bkp-02-01) 保存工作顺序 | 正常 | 已确认部分路径 | 已有实测 | Core | [TEST-12](READINESS-RESTORE.md#test-12) | [原生有效历史](evidence/BKP-02-VERIFICATION.md#30-2026-12-26-有效历史) | — |
| <a id="bkp-02-02"></a>[BKP-02-02](../10-requirements/REQ-BACKUP.md#bkp-02-02) 保留操作配对 | 正常 | 待核实 | 待补证 | Core | [TEST-12](READINESS-RESTORE.md#test-12) | 待补 | — |
| <a id="bkp-02-03"></a>[BKP-02-03](../10-requirements/REQ-BACKUP.md#bkp-02-03) 保留来源时间 | 正常 | 待核实 | 待补证 | Core | [TEST-29](READINESS-QUERY.md#test-29) | 待补 | — |
| <a id="bkp-02-04"></a>[BKP-02-04](../10-requirements/REQ-BACKUP.md#bkp-02-04) 保留原始身份 | 正常 | 待核实 | 待补证 | Core | [TEST-17](READINESS-SYNC.md#test-17) | 待补 | — |
| <a id="bkp-02-05"></a>[BKP-02-05](../10-requirements/REQ-BACKUP.md#bkp-02-05) 会话覆盖 | 正常 | 待核实 | 待补证 | Core | [TEST-06](#test-06) | 待补 | — |
| <a id="bkp-02-06"></a>[BKP-02-06](../10-requirements/REQ-BACKUP.md#bkp-02-06) 轮次覆盖 | 正常 | 已确认部分路径 | 已有实测 | Core | [TEST-12](READINESS-RESTORE.md#test-12) | [合成归档](evidence/BKP-02-VERIFICATION.md#31-2026-12-26-压缩归档样本) | — |
| <a id="bkp-02-07"></a>[BKP-02-07](../10-requirements/REQ-BACKUP.md#bkp-02-07) 工具调用内容 | 正常 | 待核实 | 待补证 | Core | [TEST-12](READINESS-RESTORE.md#test-12) | 待补 | — |
| <a id="bkp-02-08"></a>[BKP-02-08](../10-requirements/REQ-BACKUP.md#bkp-02-08) 工具执行结果 | 正常 | 待核实 | 待补证 | Core | [TEST-12](READINESS-RESTORE.md#test-12) | 待补 | — |
| <a id="bkp-02-09"></a>[BKP-02-09](../10-requirements/REQ-BACKUP.md#bkp-02-09) 原始关联 | 正常 | 待核实 | 旧证待核 | Core | [TEST-12](READINESS-RESTORE.md#test-12) | [旧 BKP-02-02](evidence/BKP-02-VERIFICATION.md#sample-bkp-02-02) | — |
| <a id="bkp-02-10"></a>[BKP-02-10](../10-requirements/REQ-BACKUP.md#bkp-02-10) 独立校验 | 正常 | 待核实 | 旧证待核 | Core | [TEST-35](#test-35) | [旧 BKP-02-01](evidence/BKP-02-VERIFICATION.md#sample-bkp-02-01) | — |
| <a id="bkp-02-11"></a>[BKP-02-11](../10-requirements/REQ-BACKUP.md#bkp-02-11) 拒绝损坏历史 | 异常 | 待核实 | 旧证待核 | Core | [TEST-35](#test-35) | [旧 BKP-02-01](evidence/BKP-02-VERIFICATION.md#sample-bkp-02-01)、[旧 RST-05-04](evidence/RST-01-VERIFICATION.md#sample-rst-05-04) | — |
| <a id="bkp-02-12"></a>[BKP-02-12](../10-requirements/REQ-BACKUP.md#bkp-02-12) 枚举不全 | 底线 | 已确认部分路径 | 已有实测 | Core | [TEST-06](#test-06) | [异常页](evidence/BKP-02-VERIFICATION.md#16-2026-12-25-la05-分页复验) | — |
| <a id="bkp-02-13"></a>[BKP-02-13](../10-requirements/REQ-BACKUP.md#bkp-02-13) 单项读取失败 | 异常 | 待核实 | 旧证待核 | Core | [TEST-35](#test-35) | [旧 MED-01-02](evidence/MED-01-VERIFICATION.md#sample-med-01-02) | — |
| <a id="bkp-02-14"></a>[BKP-02-14](../10-requirements/REQ-BACKUP.md#bkp-02-14) 缺失字段 | 异常 | 待核实 | 待补证 | Core | [TEST-12](READINESS-RESTORE.md#test-12) | 待补 | — |
| <a id="bkp-02-15"></a>[BKP-02-15](../10-requirements/REQ-BACKUP.md#bkp-02-15) 定位损坏 | 异常 | 待核实 | 旧证待核 | Core | [TEST-35](#test-35) | [旧 BKP-02-01](evidence/BKP-02-VERIFICATION.md#sample-bkp-02-01) | — |
| <a id="bkp-02-16"></a>[BKP-02-16](../10-requirements/REQ-BACKUP.md#bkp-02-16) 校验只读 | 底线 | 待核实 | 待补证 | Core | [TEST-35](#test-35) | 待补 | — |

**原判定依据**　[Local 双版本读回](evidence/CFG-03-VERIFICATION.md#样本与取证索引)、[Git 发布整合](evidence/MED-01-VERIFICATION.md#15-2026-12-27-git-发布整合) · [Mac 正式 Local 媒体](evidence/MED-01-VERIFICATION.md#10-2026-12-26-local-媒体往返)，断源复核两条有效历史和共享图片，损坏拒写。 [存储配置整合复验](evidence/BKP-02-VERIFICATION.md#32-2026-12-26-存储配置整合)通过。[macOS 开发复验](evidence/BKP-02-VERIFICATION.md#30-2026-12-26-有效历史) Fork、回退与压缩标记断源读回，损坏拒读。[压缩归档样本](evidence/BKP-02-VERIFICATION.md#31-2026-12-26-压缩归档样本)经测试端解压后，Core 重建字节和重复图片位置相符。未验证产品直接导入压缩包。[LV01 macOS](evidence/BKP-02-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[联合确认与断源复验](evidence/BKP-02-VERIFICATION.md#29-2026-12-25-联合确认与断源复验) 配置冲突和必需段损坏拒绝复验通过。[正式配置断源读回](evidence/BKP-02-VERIFICATION.md#28-2026-12-25-正式配置断源读回) BKP-02-01 相同内容替换目标目录，列表和正文均被拒绝。保存必需段并替换为截短副本，两入口均拒绝，无部分数据。还原后可读，目标文件和引用逐字节一致。 [LA08 双平台 CLI 复验](evidence/BKP-02-VERIFICATION.md#27-2026-12-25-la08-双平台复验)、[Linux eced720 历史轮次](evidence/BKP-02-VERIFICATION.md#23-2026-12-25-la08-linux-列表整合) 必需段损坏拒绝。 [分页复验](evidence/BKP-02-VERIFICATION.md#16-2026-12-25-la05-分页复验) 异常页后无后续请求。[LA05](evidence/BKP-02-VERIFICATION.md#15-2026-12-25-la05) 官方活动和归档各核对一轮，缺页拒绝。[LA09](evidence/QRY-01-VERIFICATION.md#la09-bkp-02-01) 验证断网索引降级、必需段与附件损坏拒读。[目录复验](evidence/QRY-01-VERIFICATION.md#8-2026-12-25-la09-目录读取复验)仍逐版校验内容。[BKP-02-01 空附件复验](evidence/BKP-02-VERIFICATION.md#5-2026-12-24-f03-空附件复验)（`7e66f0d`）仅 Core 引用层通过。合法空附件通过，测试调用方按报告阻止八组损坏样本推进，仅缺 Message Index 时保留原文可读性。[BKP-02-02 采集复验](evidence/BKP-02-VERIFICATION.md#7-2026-12-24-b01-主线复验)覆盖合成活动、归档、已知零轮与分页缺口。[BKP-02-01 分段复验](evidence/BKP-02-VERIFICATION.md#10-2026-12-24-b03-主线复验)验证有序重建、必需依赖阻断与问答索引降级。[Linux Core 预览](evidence/BKP-02-VERIFICATION.md#11-2026-12-25-la06-内嵌媒体预览)8 处引用去重为 3 份内容，独立摘要一致。[索引完好时独立缺段与截断均拒读](evidence/BKP-02-VERIFICATION.md#12-2026-12-25-la09-必需段独立故障)。[整合后索引降级与必需段拒读通过](evidence/BKP-02-VERIFICATION.md#13-2026-12-25-la09-读取整合复验)。[四组索引与必需段故障复验通过](evidence/BKP-02-VERIFICATION.md#14-2026-12-25-la09-配置整合)

## 取证场景

- <a id="test-06"></a>**TEST-06 部分保存后的全量恢复**（确定性）　全量、仅项目、仅会话三次保存，分别比对继承视图与指定快照。另测空命中、漏页、稳定漏项。
- <a id="test-08"></a>**TEST-08 断网保存与独立复制**（确定性，P1）　断网保存两版，分别导出全部依赖，卸载源后在两个干净目标独立读回并重试。
- <a id="test-35"></a>**TEST-35 局部损坏及恢复**（受控，P0）　每个副本仅破坏一项，分别验证段、共享资源、消息索引和清单。补回原件后复验及恢复。

## 旧样本追溯

按原始条件查阅历史记录。箭头指向需逐项核实的现行需求，末尾为原流程号。不得凭同号移交结论。

- <a id="old-bkp-01-01"></a>**BKP-01-01**　断网且未配置远端，连续保存两版并复制到另一台设备。另测项目连续零命中、稳定漏项及部分可保存 → [BKP-01-02](READINESS-BACKUP.md#bkp-01-02)、[BKP-01-05](READINESS-BACKUP.md#bkp-01-05)、[BKP-01-01](READINESS-BACKUP.md#bkp-01-01)、[BKP-01-04](READINESS-BACKUP.md#bkp-01-04) · TEST-08
- <a id="old-bkp-01-02"></a>**BKP-01-02**　保存后只改标题，再追加两轮，分别导出早期与最新版本 → [BKP-01-03](READINESS-BACKUP.md#bkp-01-03)、[SEL-02-02](READINESS-SELECTION.md#sel-02-02) · TEST-08
- <a id="old-bkp-02-01"></a>**BKP-02-01**　分别截断 Segment、交换顺序、删除媒体、篡改 Index → [BKP-02-11](READINESS-BACKUP.md#bkp-02-11)、[BKP-02-10](READINESS-BACKUP.md#bkp-02-10)、[BKP-02-15](READINESS-BACKUP.md#bkp-02-15) · TEST-35
- <a id="old-bkp-02-02"></a>**BKP-02-02**　相同图片在多处引用，历史含未知字段及压缩来源 → [BKP-02-09](READINESS-BACKUP.md#bkp-02-09)、[MED-01-01](READINESS-MEDIA.md#med-01-01) · TEST-09、TEST-12、TEST-38
