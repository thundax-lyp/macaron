# PRJ 项目与会话归属验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-PROJECT.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-PROJECT.md#windows-用例)

[PRJ-01 项目当前版本](#prj-01) · [PRJ-02 Default 会话集合](#prj-02) · [PRJ-03 唯一的会话归属](#prj-03) · [PRJ-04 本机组织偏好](#prj-04)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。[旧样本](#旧样本追溯)只定位原范围，证据栏的旧号指向原记录，须核对适用断言后再判定。待补表示缺少已对齐的分项证据。

## PRJ-01

**项目当前版本** · [PRJ-01](../10-requirements/REQ-PROJECT.md#req-prj-01)

**补证重点**　比较部分保存的实际成员与继承视图，验证项目移除后的重新选择和漏列保护。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="prj-01-01"></a>[PRJ-01-01](../10-requirements/REQ-PROJECT.md#prj-01-01) 保留未选版本 | 正常 | 待核实 | 待补证 | Core | [TEST-06](READINESS-BACKUP.md#test-06) | 待补 | — |
| <a id="prj-01-02"></a>[PRJ-01-02](../10-requirements/REQ-PROJECT.md#prj-01-02) 重新引入项目 | 正常 | 待核实 | 待补证 | Core | [TEST-17](READINESS-SYNC.md#test-17) | 待补 | — |
| <a id="prj-01-03"></a>[PRJ-01-03](../10-requirements/REQ-PROJECT.md#prj-01-03) 保住已存项目 | 异常 | 待核实 | 旧证待核 | Core | [TEST-06](READINESS-BACKUP.md#test-06) | [旧 PRJ-01-03](evidence/PRJ-01-VERIFICATION.md#sample-prj-01-03) | — |

**原判定依据**　[LV01 macOS](evidence/PRJ-01-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[零命中复验](evidence/PRJ-01-VERIFICATION.md#4-2026-12-25-la16-零命中复验) PRJ-01-03 已知会话失联时旧版仍可读，未推进基线。[LA16](evidence/PRJ-01-VERIFICATION.md#3-2026-12-25-la16) PRJ-01-03 合成枚举缺少已保存成员时停止发布，目标文件、设备引用和发布日志不变，不产生删除记录。[LA15 PRJ-01-03](evidence/PRJ-01-VERIFICATION.md#2-2026-12-25-la15-文档核对) 仅核对文档。[Mac CLI 第 5 轮](evidence/PRJ-02-VERIFICATION.md#5-2026-12-27-macos-项目批次) PRJ-01-01～03 核对按项目增量、旧批次覆盖和项目失联保留。[第 6 轮](evidence/PRJ-02-VERIFICATION.md#6-2026-12-27-macos-补证)核对 A、B 分轮版本时间与未选目录不变。[第 7 轮](evidence/PRJ-02-VERIFICATION.md#7-2026-12-27-macos-首轮独审返修)验证首批可证未提交时重新确认、结果不明时拒绝重发。[第 8 轮](evidence/PRJ-02-VERIFICATION.md#8-2026-12-27-macos-同版批次整合)核对相邻同版复用与批次覆盖。[第 9 轮](evidence/PRJ-02-VERIFICATION.md#9-2026-12-27-macos-首项目变化复验)核对首项目变化后仅一次有效发布。[第 10 轮](evidence/PRJ-02-VERIFICATION.md#10-2026-12-27-macos-首批失败后固定单选)复验仅 B 发布与旧单项目恢复。[第 12 轮](evidence/PRJ-02-VERIFICATION.md#12-2026-12-27-macos-归档图片重授)读回归档仅推进当前项目。[第 14 轮](evidence/PRJ-02-VERIFICATION.md#14-2026-12-27-macos-移空后的归档状态)核对移空后仅状态版本推进

## PRJ-02

**Default 会话集合** · [PRJ-02](../10-requirements/REQ-PROJECT.md#req-prj-02)

**补证重点**　从活动、归档和无归属独立清单核实 Default，冲突与无读取权限不得归入。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="prj-02-01"></a>[PRJ-02-01](../10-requirements/REQ-PROJECT.md#prj-02-01) 无归属分类 | 正常 | 已确认部分路径 | 已有实测 | Core | [TEST-05](#test-05) | [本机项目批次](evidence/PRJ-02-VERIFICATION.md#5-2026-12-27-macos-项目批次) · [旧 PRJ-02-01](evidence/PRJ-02-VERIFICATION.md#sample-prj-02-01)、[旧 PRJ-02-02](evidence/PRJ-02-VERIFICATION.md#sample-prj-02-02) | — |
| <a id="prj-02-02"></a>[PRJ-02-02](../10-requirements/REQ-PROJECT.md#prj-02-02) 未知归属 | 异常 | 待核实 | 旧证待核 | Core | [TEST-05](#test-05) | [旧 PRJ-02-01](evidence/PRJ-02-VERIFICATION.md#sample-prj-02-01) | — |

**原判定依据**　[LV01 macOS](evidence/PRJ-02-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[零命中复验](evidence/PRJ-02-VERIFICATION.md#4-2026-12-25-la16-零命中复验) PRJ-02-01 空归属与错误归属保留冲突原因，不转入 Default。[LA16](evidence/PRJ-02-VERIFICATION.md#3-2026-12-25-la16) PRJ-02-01 同路径下原生项目为空或不符，正文请求为零，未按路径绑定或划入 Default。[LA15 PRJ-02-01](evidence/PRJ-02-VERIFICATION.md#2-2026-12-25-la15-文档核对) 仅核对文档。[Mac CLI 第 5 轮](evidence/PRJ-02-VERIFICATION.md#5-2026-12-27-macos-项目批次) PRJ-02-01～03 已验证明确无归属、同名隔离、按版查询、绑定复用和归档筛选。[第 6 轮](evidence/PRJ-02-VERIFICATION.md#6-2026-12-27-macos-补证)核对混合故障注入、历史路径、重启续写及独立包拒绝。[第 7 轮](evidence/PRJ-02-VERIFICATION.md#7-2026-12-27-macos-首轮独审返修)验证已授权副本归档后仍可读并可撤销。[第 8 轮](evidence/PRJ-02-VERIFICATION.md#8-2026-12-27-macos-同版批次整合)核对 Default 同版原文优先、指定遮盖拒写与新版不回退。[第 9 轮](evidence/PRJ-02-VERIFICATION.md#9-2026-12-27-macos-首项目变化复验)核对 A 失联时仅保存独立无归属项。[第 10 轮](evidence/PRJ-02-VERIFICATION.md#10-2026-12-27-macos-首批失败后固定单选)核对多根与 Default 同批备份及离线许可隔离。[第 11 轮](evidence/PRJ-02-VERIFICATION.md#11-2026-12-27-macos-同设备-default-恢复)核对同设备恢复、唯一目标及源移动后暂停。[第 12 轮](evidence/PRJ-02-VERIFICATION.md#12-2026-12-27-macos-归档图片重授)核对归档与取消归档图片重授和拒写。[第 13 轮](evidence/PRJ-02-VERIFICATION.md#13-2026-12-27-macos-同设备项目入口)复验同设备项目与单条恢复互用。[第 14 轮](evidence/PRJ-02-VERIFICATION.md#14-2026-12-27-macos-移空后的归档状态)补验移空后归档和取消归档

## PRJ-03

**唯一的会话归属** · [PRJ-03](../10-requirements/REQ-PROJECT.md#req-prj-03)

**补证重点**　两项目成员表和会话历史分开核验，移动期间中断后不能只更新一侧。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="prj-03-01"></a>[PRJ-03-01](../10-requirements/REQ-PROJECT.md#prj-03-01) 移动唯一归属 | 正常 | 已实现 | 已有实测 | Core | [TEST-24](#test-24) | [macOS 双侧移动](evidence/PRJ-03-VERIFICATION.md#evidence-prj-03-01) · [第五轮](evidence/PRJ-03-VERIFICATION.md#move-integration) | — |
| <a id="prj-03-02"></a>[PRJ-03-02](../10-requirements/REQ-PROJECT.md#prj-03-02) 移动伴随续写 | 正常 | 待核实 | 待补证 | Core | [TEST-24](#test-24) | 待补 | — |
| <a id="prj-03-03"></a>[PRJ-03-03](../10-requirements/REQ-PROJECT.md#prj-03-03) 拦截单侧移动 | 异常 | 待核实 | 旧证待核 | Core | [TEST-24](#test-24) | [旧 PRJ-03-02](evidence/PRJ-03-VERIFICATION.md#sample-prj-03-02) | — |
| <a id="prj-03-04"></a>[PRJ-03-04](../10-requirements/REQ-PROJECT.md#prj-03-04) 归属分歧 | 异常 | 待核实 | 待补证 | Core | [TEST-24](#test-24) | 待补 | — |
| <a id="prj-03-05"></a>[PRJ-03-05](../10-requirements/REQ-PROJECT.md#prj-03-05) 移动中断 | 异常 | 已实现 | 已有实测 | Core | [TEST-24](#test-24) | [macOS 双侧移动](evidence/PRJ-03-VERIFICATION.md#evidence-prj-03-05) · [第五轮](evidence/PRJ-03-VERIFICATION.md#move-integration) | — |

**原判定依据**　[LV01 macOS](evidence/PRJ-03-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[分页复验](evidence/PRJ-03-VERIFICATION.md#3-2026-12-25-la05-分页复验) 异常页后无后续请求。[LA05](evidence/PRJ-03-VERIFICATION.md#2-2026-12-25-la05) 线程移出时停止后续正文请求，未推断删除。[Mac CLI 第 5 轮](evidence/PRJ-02-VERIFICATION.md#5-2026-12-27-macos-项目批次) PRJ-03-01～03 已读回单侧暂停、独立更新、双侧一次条件发布和新设备绑定。[第 7 轮](evidence/PRJ-02-VERIFICATION.md#7-2026-12-27-macos-首轮独审返修)补核旧单项目目录中单侧移出保留与独立更新。[第 9 轮](evidence/PRJ-02-VERIFICATION.md#9-2026-12-27-macos-首项目变化复验)复验未发布成员重核与持续暂停。[第 10 轮](evidence/PRJ-02-VERIFICATION.md#10-2026-12-27-macos-首批失败后固定单选)读回多根与 Default 的独立目标归属。[第 13 轮](evidence/PRJ-02-VERIFICATION.md#13-2026-12-27-macos-同设备项目入口)核对同设备源移动保护与目标唯一性。[第 14 轮](evidence/PRJ-02-VERIFICATION.md#14-2026-12-27-macos-移空后的归档状态)验证双侧移空与结果不明拒写

## PRJ-04

**本机组织偏好** · [PRJ-04](../10-requirements/REQ-PROJECT.md#req-prj-04)

**补证重点**　四种开关组合重启后按字段分别判定，单端持久化不能代替对端写回。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="prj-04-01"></a>[PRJ-04-01](../10-requirements/REQ-PROJECT.md#prj-04-01) 同步置顶 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-25](#test-25) | [旧 PRJ-04-01](evidence/PRJ-04-VERIFICATION.md#sample-prj-04-01) | — |
| <a id="prj-04-02"></a>[PRJ-04-02](../10-requirements/REQ-PROJECT.md#prj-04-02) 同步分组 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-25](#test-25) | [旧 PRJ-04-01](evidence/PRJ-04-VERIFICATION.md#sample-prj-04-01) | — |
| <a id="prj-04-03"></a>[PRJ-04-03](../10-requirements/REQ-PROJECT.md#prj-04-03) 保持关闭项 | 异常 | 待核实 | 旧证待核 | RPC | [TEST-25](#test-25) | [旧 PRJ-04-01](evidence/PRJ-04-VERIFICATION.md#sample-prj-04-01) | — |

**原判定依据**　[PRJ-04-01 Core](evidence/PRJ-04-VERIFICATION.md#8-2026-12-24-b07-风险复核整合)四组合持久化，关闭字段停止比较，重开重新判断分歧

## 取证场景

- <a id="test-05"></a>**TEST-05 无归属会话的默认项目**（宿主）　先存单项目再全量，换机为 Default 指定目录，实际工具写入后往返。另造归属读取失败。
- <a id="test-24"></a>**TEST-24 跨项目移动的范围限制**（受控）　移动前保存旧快照，仅选移出、仅选移入、两端均选后让对端重试。对照归属冲突与并发续写。
- <a id="test-25"></a>**TEST-25 会话组织及运行环境隔离**（宿主，P1）　改标题、归档及解档时对端追加，再造同字段双改。置顶和分组四种组合交换方向并重启。

## 项目版本样本

10 时全存 A、B、C，11 时只存 A，12 时只存 B，13 时只存 A 的会话 a。分别读取四个快照、最新视图和其他设备的比较结果，核对每个成员的实际来源时间。无变化重试后再读一次。

## 旧样本追溯

按原始条件查阅历史记录。箭头指向需逐项核实的现行需求，末尾为原流程号。不得凭同号移交结论。

- <a id="old-prj-01-01"></a>**PRJ-01-01**　按[项目版本样本](#项目版本样本)依次保存全部、A、B、A 的单条会话，再无变化重试 → [PRJ-01-01](READINESS-PROJECT.md#prj-01-01)、[BKP-01-03](READINESS-BACKUP.md#bkp-01-03) · TEST-06
- <a id="old-prj-01-02"></a>**PRJ-01-02**　分别恢复全部、A、A 的指定会话，另测其他设备 Sync 和最新历史浏览 → [PRJ-01-01](READINESS-PROJECT.md#prj-01-01) · TEST-06
- <a id="old-prj-01-03"></a>**PRJ-01-03**　A 本机移除 P，分别测试会话仍在、归属未知和一起消失，再执行 Backup 与 Sync，B 随后同步。另测过滤、失联和读取失败 → [PRJ-01-03](READINESS-PROJECT.md#prj-01-03) · TEST-24
- <a id="old-prj-01-04"></a>**PRJ-01-04**　A 移除 P，B 仍保留 P。分别执行全量 Sync、固定只选 Q 的重复 Sync 和指定快照恢复，另测同名项目 → [PRJ-01-02](READINESS-PROJECT.md#prj-01-02) · TEST-24
- <a id="old-prj-02-01"></a>**PRJ-02-01**　无归属、普通同名项目和扫描失败同时存在，执行全量及指定项目 Backup。另测 projectId 为 null、项目筛选为零、归属冲突和权限不足 → [PRJ-02-01](READINESS-PROJECT.md#prj-02-01)、[PRJ-02-02](READINESS-PROJECT.md#prj-02-02) · TEST-05
- <a id="old-prj-02-02"></a>**PRJ-02-02**　新设备全量恢复或同步，再按 Default 查询并单选会话 → [PRJ-02-01](READINESS-PROJECT.md#prj-02-01)、[BND-01-01](READINESS-BINDING.md#bnd-01-01) · TEST-05
- <a id="old-prj-02-03"></a>**PRJ-02-03**　指定其他项目或归档 Default，再以默认范围和显式纳入归档两种方式恢复 → [SEL-01-02](READINESS-SELECTION.md#sel-01-02) · TEST-05、TEST-26
- <a id="old-prj-03-01"></a>**PRJ-03-01**　T 从 A 移到 B，同时选择两项目，分别测试 Backup、Restore、Sync 和重试 → [PRJ-03-01](READINESS-PROJECT.md#prj-03-01)、[PRJ-03-05](READINESS-PROJECT.md#prj-03-05) · TEST-24
- <a id="old-prj-03-02"></a>**PRJ-03-02**　仅选择 A，另有无关会话更新 → [PRJ-03-03](READINESS-PROJECT.md#prj-03-03) · TEST-24
- <a id="old-prj-03-03"></a>**PRJ-03-03**　仅选择 B，设备上一版 A 仍含 T → [PRJ-03-03](READINESS-PROJECT.md#prj-03-03) · TEST-24
- <a id="old-prj-03-04"></a>**PRJ-03-04**　两端分别从 A 移到 B 和 C，历史相同 → [PRJ-03-04](READINESS-PROJECT.md#prj-03-04) · TEST-17、TEST-24
- <a id="old-prj-03-05"></a>**PRJ-03-05**　一端将 T 从 A 移到 B，另一端仅续写，范围完整 → [PRJ-03-02](READINESS-PROJECT.md#prj-03-02) · TEST-17、TEST-24
- <a id="old-prj-04-01"></a>**PRJ-04-01**　测试置顶和分组四种开关组合，再重新开启 → [PRJ-04-01](READINESS-PROJECT.md#prj-04-01)、[PRJ-04-02](READINESS-PROJECT.md#prj-04-02)、[PRJ-04-03](READINESS-PROJECT.md#prj-04-03) · TEST-25
