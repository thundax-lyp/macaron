# SEL 同步范围与来源选择验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-SELECTION.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-SELECTION.md#windows-用例)

[SEL-01 任务项目集合](#sel-01) · [SEL-02 单会话可移植副本](#sel-02) · [SEL-03 已授权来源集合](#sel-03)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。[旧样本](#旧样本追溯)只定位原范围，证据栏的旧号指向原记录，须核对适用断言后再判定。待补表示缺少已对齐的分项证据。

## SEL-01

**任务项目集合** · [SEL-01](../10-requirements/REQ-SELECTION.md#req-sel-01)

**补证重点**　正式入口核对执行宿主、动态新增项目、固定选择与非法混选的零写入。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="sel-01-01"></a>[SEL-01-01](../10-requirements/REQ-SELECTION.md#sel-01-01) 确认采集边界 | 正常 | 待核实 | 待补证 | RPC | [TEST-01](READINESS-ENTRY.md#test-01) | 待补 | — |
| <a id="sel-01-02"></a>[SEL-01-02](../10-requirements/REQ-SELECTION.md#sel-01-02) 固定项目集合 | 正常 | 已确认部分路径 | 已有实测 | RPC | [TEST-17](READINESS-SYNC.md#test-17) | [本机项目批次](evidence/PRJ-02-VERIFICATION.md#5-2026-12-27-macos-项目批次) · [旧 PRJ-02-03](evidence/PRJ-02-VERIFICATION.md#sample-prj-02-03)、[旧 SEL-01-02](evidence/SEL-01-VERIFICATION.md#sample-sel-01-02)、[旧 SYN-03-02](evidence/SYN-03-VERIFICATION.md#sample-syn-03-02) | — |
| <a id="sel-01-03"></a>[SEL-01-03](../10-requirements/REQ-SELECTION.md#sel-01-03) 动态全部项目 | 正常 | 已确认部分路径 | 已有实测 | RPC | [TEST-17](READINESS-SYNC.md#test-17) | [本机项目批次](evidence/PRJ-02-VERIFICATION.md#5-2026-12-27-macos-项目批次) | — |
| <a id="sel-01-04"></a>[SEL-01-04](../10-requirements/REQ-SELECTION.md#sel-01-04) 拒绝范围扩大 | 底线 | 待核实 | 旧证待核 | RPC | [TEST-17](READINESS-SYNC.md#test-17) | [旧 SEL-01-04](evidence/SEL-01-VERIFICATION.md#sample-sel-01-04) | — |

**原判定依据**　[LV01 macOS](evidence/SEL-01-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[零命中复验](evidence/SEL-01-VERIFICATION.md#11-2026-12-25-la16-零命中复验) SEL-01-02、SEL-01-04 零命中仅补查已授权 ID 元数据，附属及错误归属未读正文。[LA16](evidence/SEL-01-VERIFICATION.md#10-2026-12-25-la16) SEL-01-02 未受信传输在握手前拒绝，撤权后无会话请求。SEL-01-04 未知和 SSH 形式的未绑定选择均拒绝，附属线程在列表和已知 ID 补查时均被拦截，普通 Fork 仍独立采集。[LA15 SEL-01-02、SEL-01-04](evidence/SEL-01-VERIFICATION.md#9-2026-12-25-la15-文档核对) 仅核对文档。[分页复验](evidence/SEL-01-VERIFICATION.md#8-2026-12-25-la05-分页复验) 异常页后无后续请求。[LA05](evidence/SEL-01-VERIFICATION.md#7-2026-12-25-la05) 只选 A，B 新增会话未计入预览。[SEL-01-04 LA04](evidence/SEL-01-VERIFICATION.md#4-2026-12-25-la04)、[候选恢复](evidence/SEL-01-VERIFICATION.md#6-2026-12-25-la04-候选恢复)及[确认失效复验](evidence/SEL-01-VERIFICATION.md#5-2026-12-25-la04-复验) 错根、多根、未知 ID 和项目混选均拒绝，未选项目不变。[SEL-01-02 LA03](evidence/SEL-01-VERIFICATION.md#3-2026-12-25-la03-主线整合) 新增 C 后 A、B 列表旧游标失效，刷新显示三个候选，交互与无人值守枚举均不写选择。[Mac CLI 第 5 轮](evidence/PRJ-02-VERIFICATION.md#5-2026-12-27-macos-项目批次) SEL-01-01～04 已核对范围提示、固定多选去重、动态新增和旧确认拒绝。[第 6 轮](evidence/PRJ-02-VERIFICATION.md#6-2026-12-27-macos-补证)核对恢复新增 C 后旧确认失效及指定批次范围。[第 7 轮](evidence/PRJ-02-VERIFICATION.md#7-2026-12-27-macos-首轮独审返修)验证首批准备失败后旧确认失效。[第 8 轮](evidence/PRJ-02-VERIFICATION.md#8-2026-12-27-macos-同版批次整合)验证动态全部及固定双选使用同版策略。[第 9 轮](evidence/PRJ-02-VERIFICATION.md#9-2026-12-27-macos-首项目变化复验)核对动态首项目增减后重新确认。[第 10 轮](evidence/PRJ-02-VERIFICATION.md#10-2026-12-27-macos-首批失败后固定单选)验证失败后固定单选及旧确认失效

## SEL-02

**单会话可移植副本** · [SEL-02](../10-requirements/REQ-SELECTION.md#req-sel-02)

**补证重点**　在独立副本核对继承前缀、资源及未选尾部，分别核验导出与单会话 Sync 拒绝。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="sel-02-01"></a>[SEL-02-01](../10-requirements/REQ-SELECTION.md#sel-02-01) 单会话副本 | 正常 | 待核实 | 旧证待核 | Core | [TEST-09](#test-09) | [旧 SEL-02-01](evidence/SEL-02-VERIFICATION.md#sample-sel-02-01)、[旧 SEL-02-02](evidence/SEL-02-VERIFICATION.md#sample-sel-02-02) | — |
| <a id="sel-02-02"></a>[SEL-02-02](../10-requirements/REQ-SELECTION.md#sel-02-02) 独立导出 | 正常 | 待核实 | 旧证待核 | Core | [TEST-09](#test-09) | [旧 BKP-01-02](evidence/BKP-01-VERIFICATION.md#sample-bkp-01-02) | — |
| <a id="sel-02-03"></a>[SEL-02-03](../10-requirements/REQ-SELECTION.md#sel-02-03) 隔离失败 | 异常 | 待核实 | 旧证待核 | Core | [TEST-09](#test-09) | [旧 SEL-02-01](evidence/SEL-02-VERIFICATION.md#sample-sel-02-01) | — |
| <a id="sel-02-04"></a>[SEL-02-04](../10-requirements/REQ-SELECTION.md#sel-02-04) 拒绝单会话同步 | 异常 | 待核实 | 旧证待核 | Core | [TEST-09](#test-09) | [旧 SEL-02-02](evidence/SEL-02-VERIFICATION.md#sample-sel-02-02) | — |

**原判定依据**　[配置内 Local 复验](evidence/RST-03-VERIFICATION.md#9-2026-12-28-配置内-local-连续登记) 同库不复制归档，另以连续摘要核对中间版。[双重丢失复验](evidence/RST-03-VERIFICATION.md#8-2026-12-28-双重丢失与接收清单) 交接和独立登记均丢失时，仍在的连续接收清单阻止漏过中间版。全部旁证丢失未验证。[三版本复验](evidence/RST-03-VERIFICATION.md#7-2026-12-28-中间版本回执缺失) 独立登记仍在时，中间版交接文件整组缺失阻止两入口推进，独立会话可继续。[回执缺失与隔离复验](evidence/RST-03-VERIFICATION.md#5-2026-12-28-回执缺失与会话隔离) · [Mac 较新版本开发验证](evidence/RST-03-VERIFICATION.md#4-2026-12-28-较新会话版本与旧目标) 独立包与 Local 双向交叉导入，先晚后早复用，先早后晚新建目标。 [Mac 单会话包](evidence/SEL-02-VERIFICATION.md#2-2026-12-27-mac-开发验证) 共享图片裁剪、断源查验、两种导入顺序与关联读回。[部分快照补证](evidence/SEL-02-VERIFICATION.md#3-2026-12-27-部分快照补证) 恢复后单会话 Sync 拒绝，成员、回执和基线不变。[跨入口去重](evidence/SEL-02-VERIFICATION.md#4-2026-12-27-跨入口去重) 同版双向复用，续写后暂停。[整合复验](evidence/SEL-02-VERIFICATION.md#5-2026-12-27-s3-主线整合) 覆盖 S3 回归

## SEL-03

**已授权来源集合** · [SEL-03](../10-requirements/REQ-SELECTION.md#req-sel-03)

**补证重点**　从未预置许可开始，记录授权、重启、排除、取消排除、撤销和重新授权后的可见集合，另测旧快照与附件。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="sel-03-01"></a>[SEL-03-01](../10-requirements/REQ-SELECTION.md#sel-03-01) 选择来源 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-03](#test-03) | [旧 SEL-03-01](evidence/SEL-03-VERIFICATION.md#sample-sel-03-01)、[旧 SEL-03-02](evidence/SEL-03-VERIFICATION.md#sample-sel-03-02)、[旧 SYN-03-02](evidence/SYN-03-VERIFICATION.md#sample-syn-03-02) | — |
| <a id="sel-03-02"></a>[SEL-03-02](../10-requirements/REQ-SELECTION.md#sel-03-02) 排除协调来源 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-03](#test-03) | [旧 SEL-03-06](evidence/SEL-03-VERIFICATION.md#sample-sel-03-06) | — |
| <a id="sel-03-03"></a>[SEL-03-03](../10-requirements/REQ-SELECTION.md#sel-03-03) 临时读取 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-37](#test-37) | [旧 SEL-03-07](evidence/SEL-03-VERIFICATION.md#sample-sel-03-07) | — |
| <a id="sel-03-04"></a>[SEL-03-04](../10-requirements/REQ-SELECTION.md#sel-03-04) 指定已发布快照 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-37](#test-37) | [旧 SEL-03-06](evidence/SEL-03-VERIFICATION.md#sample-sel-03-06)、[旧 SYN-03-02](evidence/SYN-03-VERIFICATION.md#sample-syn-03-02) | — |
| <a id="sel-03-05"></a>[SEL-03-05](../10-requirements/REQ-SELECTION.md#sel-03-05) 撤销来源 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-03](#test-03) | [旧 SEL-03-06](evidence/SEL-03-VERIFICATION.md#sample-sel-03-06) | — |
| <a id="sel-03-06"></a>[SEL-03-06](../10-requirements/REQ-SELECTION.md#sel-03-06) 首次授权来源 | 正常 | 已确认部分路径 | 已有实测 | RPC | [TEST-03](#test-03) | [加入后来源授权](evidence/SEL-03-VERIFICATION.md#evidence-sel-03-06) · [来源许可预演](evidence/SEL-03-VERIFICATION.md#2-2026-12-28-macos-local-开发验证) | — |
| <a id="sel-03-07"></a>[SEL-03-07](../10-requirements/REQ-SELECTION.md#sel-03-07) 取消排除 | 正常 | 已确认部分路径 | 已有实测 | RPC | [TEST-03](#test-03) | [排除与授权边界](evidence/SEL-03-VERIFICATION.md#2-2026-12-28-macos-local-开发验证) | — |
| <a id="sel-03-08"></a>[SEL-03-08](../10-requirements/REQ-SELECTION.md#sel-03-08) 重新授权 | 正常 | 已实现 | 已有实测 | RPC | [TEST-03](#test-03) | [macOS Local 缩小重授范围](evidence/SEL-03-VERIFICATION.md#evidence-sel-03-08)及[迁移复验](evidence/SEL-03-VERIFICATION.md#sel-03-08-b2) · [版本回读](evidence/SEL-03-VERIFICATION.md#sel-03-08-b3)，Linux 待验证 | — |
| <a id="sel-03-09"></a>[SEL-03-09](../10-requirements/REQ-SELECTION.md#sel-03-09) 拒绝非法来源 | 异常 | 待核实 | 旧证待核 | RPC | [TEST-03](#test-03) | [旧 SEL-03-03](evidence/SEL-03-VERIFICATION.md#sample-sel-03-03)、[旧 SEL-03-06](evidence/SEL-03-VERIFICATION.md#sample-sel-03-06)、[旧 SYN-03-02](evidence/SYN-03-VERIFICATION.md#sample-syn-03-02) | — |
| <a id="sel-03-10"></a>[SEL-03-10](../10-requirements/REQ-SELECTION.md#sel-03-10) 来源不可达 | 异常 | 待核实 | 旧证待核 | RPC | [TEST-03](#test-03) | [旧 SEL-03-05](evidence/SEL-03-VERIFICATION.md#sample-sel-03-05) | — |
| <a id="sel-03-11"></a>[SEL-03-11](../10-requirements/REQ-SELECTION.md#sel-03-11) 新设备准入 | 底线 | 待核实 | 旧证待核 | RPC | [TEST-03](#test-03) | [旧 SEL-03-04](evidence/SEL-03-VERIFICATION.md#sample-sel-03-04) | — |
| <a id="sel-03-12"></a>[SEL-03-12](../10-requirements/REQ-SELECTION.md#sel-03-12) 拦截撤权前引用 | 底线 | 待核实 | 旧证待核 | RPC | [TEST-27](READINESS-QUERY.md#test-27) | [旧 SEL-03-06](evidence/SEL-03-VERIFICATION.md#sample-sel-03-06) | — |

**原判定依据**　[macOS Local 来源管理与同步预演](evidence/SEL-03-VERIFICATION.md#22-2026-12-28-首轮独审返修与组合故障)覆盖四项来源变更、引用损坏时独立撤权、固定与默认范围、排除和拒绝、旧版与 v2 恢复关联、同库与独立包连续登记及回执缺失、采集来源切换、移动两端单选和双选、首次采集并发移动与归属复核断线、空项目映射、清单损坏、混合来源失败及采集来源不符并发故障、业务 RPC 及预演无写入。[策略接口](../20-interfaces/INTERFACE.md#local-来源管理与同步预演)供 Restore 复用。[分页与来源隔离](evidence/RST-01-VERIFICATION.md#7-2026-12-28-分页与来源隔离复验) · [Local 恢复预览](evidence/RST-01-VERIFICATION.md#6-2026-12-28-local-恢复预览) 复核撤权和默认配置 · [Local 加入与切换](evidence/CFG-01-VERIFICATION.md#local-加入与切换-2026-12-26)覆盖 SEL-03-07 的临时元数据读取、失败保留及成功切换，另见[配置锁竞争复验](evidence/CFG-01-VERIFICATION.md#配置锁竞争复验-2026-12-26)

## 取证场景

- <a id="test-03"></a>**TEST-03 重装后恢复与排除旧来源**（确定性）　同名重装后指定旧快照，首次发布后排除、撤权、重授并重启。分别检查设备与快照访问。
- <a id="test-09"></a>**TEST-09 单会话可移植副本**（受控，P1）　含继承前缀和共享媒体的单会话包，早晚版正反序导入。正式恢复与包导入交换顺序，另测拒权和部分项目。
- <a id="test-37"></a>**TEST-37 切换存储与临时来源**（受控，P1）　同库换地址、临时跨库、取消换源、确认新空库和拒绝未知非空目标。A→B→A 核对同号异历史及旧句柄。

## 旧样本追溯

按原始条件查阅历史记录。箭头指向需逐项核实的现行需求，末尾为原流程号。不得凭同号移交结论。

- <a id="old-sel-01-01"></a>**SEL-01-01**　首次选全部，随后新增项目。分别执行 Backup、Restore、Sync 及默认全量自动化 → [SEL-01-03](READINESS-SELECTION.md#sel-01-03) · TEST-17
- <a id="old-sel-01-02"></a>**SEL-01-02**　固定选择 A、B 后新增 C，另测单会话操作及重新选择 C。另在选择前对照本机与 Desktop SSH 挂载的同名同路径候选，重试已知 ID → [SEL-01-02](READINESS-SELECTION.md#sel-01-02) · TEST-17
- <a id="old-sel-01-03"></a>**SEL-01-03**　全量 P、Q 确认后新增 R，分别自动重试、提交旧答复、指定旧快照和重发无确认命令 → [SEL-01-03](READINESS-SELECTION.md#sel-01-03)、[ENT-03-02](READINESS-ENTRY.md#ent-03-02) · TEST-06、TEST-17
- <a id="old-sel-01-04"></a>**SEL-01-04**　三类任务分别测试全部、单选、多选及重复 ID，再测试空数组、有效与无效 ID 混选、all 携带 ID。另测明确指定 SSH 挂载、直接跨主机项目及已知附属持久线程，以普通 Fork 和附件作对照 → [SEL-01-04](READINESS-SELECTION.md#sel-01-04) · TEST-17、TEST-24
- <a id="old-sel-02-01"></a>**SEL-02-01**　备份一条含历史继承和共享媒体的会话，再做 Verify、恢复和重复导入 → [SEL-02-01](READINESS-SELECTION.md#sel-02-01)、[SEL-02-03](READINESS-SELECTION.md#sel-02-03) · TEST-09
- <a id="old-sel-02-02"></a>**SEL-02-02**　恢复部分项目快照，再请求单会话 Sync → [SEL-02-01](READINESS-SELECTION.md#sel-02-01)、[SEL-02-04](READINESS-SELECTION.md#sel-02-04) · TEST-09
- <a id="old-sel-03-01"></a>**SEL-03-01**　A 默认 Sync，B、C 已授权，C 已排除，D 新发现 → [SEL-03-01](READINESS-SELECTION.md#sel-03-01) · TEST-03、TEST-17
- <a id="old-sel-03-02"></a>**SEL-03-02**　A 指定 B、C、B，限项目 P，B、C 均可用 → [SEL-03-01](READINESS-SELECTION.md#sel-03-01) · TEST-17
- <a id="old-sel-03-03"></a>**SEL-03-03**　Sync 混入未知、本机、未授权、排除或重名来源，另测空数组 → [SEL-03-09](READINESS-SELECTION.md#sel-03-09) · TEST-17
- <a id="old-sel-03-04"></a>**SEL-03-04**　默认及固定来源自动化运行期间新增 D，随后显式授权 D → [SEL-03-11](READINESS-SELECTION.md#sel-03-11) · TEST-17
- <a id="old-sel-03-05"></a>**SEL-03-05**　分别模拟首次无其他设备、所有来源排除和已选来源读取失败 → [SEL-03-10](READINESS-SELECTION.md#sel-03-10) · TEST-17
- <a id="old-sel-03-06"></a>**SEL-03-06**　排除已授权设备，分别按设备和快照读取，再撤销授权 → [SEL-03-02](READINESS-SELECTION.md#sel-03-02)、[SEL-03-04](READINESS-SELECTION.md#sel-03-04)、[SEL-03-09](READINESS-SELECTION.md#sel-03-09)、[SEL-03-05](READINESS-SELECTION.md#sel-03-05)、[SEL-03-12](READINESS-SELECTION.md#sel-03-12) · TEST-03
- <a id="old-sel-03-07"></a>**SEL-03-07**　默认数据集 A，临时读取 B，随后取消、失败及成功切换 → [SEL-03-03](READINESS-SELECTION.md#sel-03-03)、[CFG-01-04](READINESS-CONFIGURATION.md#cfg-01-04) · TEST-37
