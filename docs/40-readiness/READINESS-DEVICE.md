# DEV 设备与运行环境验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-DEVICE.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-DEVICE.md#windows-用例)

[DEV-01 设备身份与来源记录](#dev-01) · [DEV-02 本机环境与任务时间](#dev-02)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。[旧样本](#旧样本追溯)只定位原范围，证据栏的旧号指向原记录，须核对适用断言后再判定。待补表示缺少已对齐的分项证据。

## DEV-01

**设备身份与来源记录** · [DEV-01](../10-requirements/REQ-DEVICE.md#req-dev-01)

**补证重点**　改名、重装和转存分别读回设备身份及来源。不复用原机写入权限。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="dev-01-01"></a>[DEV-01-01](../10-requirements/REQ-DEVICE.md#dev-01-01) 保持设备身份 | 正常 | 待核实 | 旧证待核 | Core | [TEST-03](READINESS-SELECTION.md#test-03) | [旧 DEV-01-01](evidence/DEV-01-VERIFICATION.md#sample-dev-01-01) | — |
| <a id="dev-01-02"></a>[DEV-01-02](../10-requirements/REQ-DEVICE.md#dev-01-02) 标明来源 | 正常 | 待核实 | 旧证待核 | Core | [TEST-03](READINESS-SELECTION.md#test-03) | [旧 DEV-01-02](evidence/DEV-01-VERIFICATION.md#sample-dev-01-02) | — |
| <a id="dev-01-03"></a>[DEV-01-03](../10-requirements/REQ-DEVICE.md#dev-01-03) 重装身份 | 正常 | 待核实 | 旧证待核 | Core | [TEST-03](READINESS-SELECTION.md#test-03) | [旧 DEV-01-03](evidence/DEV-01-VERIFICATION.md#sample-dev-01-03) | — |
| <a id="dev-01-04"></a>[DEV-01-04](../10-requirements/REQ-DEVICE.md#dev-01-04) 防止身份接管 | 异常 | 待核实 | 旧证待核 | Core | [TEST-03](READINESS-SELECTION.md#test-03) | [旧 DEV-01-04](evidence/DEV-01-VERIFICATION.md#sample-dev-01-04)、[旧 DEV-01-05](evidence/DEV-01-VERIFICATION.md#sample-dev-01-05) | — |
| <a id="dev-01-05"></a>[DEV-01-05](../10-requirements/REQ-DEVICE.md#dev-01-05) 未知来源 | 异常 | 待核实 | 旧证待核 | Core | [TEST-03](READINESS-SELECTION.md#test-03) | [旧 DEV-01-02](evidence/DEV-01-VERIFICATION.md#sample-dev-01-02) | — |

**原判定依据**　[候选与请求读回](evidence/RST-04-VERIFICATION.md#批次修复候选与请求读回对应表) [已发布设备批次复验](evidence/RST-04-VERIFICATION.md#18-2026-12-28-已发布设备批次复验) [同库首次原文发布](evidence/RST-04-VERIFICATION.md#16-2026-12-28-同库首次原文发布) [竞争、重放及拒写状态复验](evidence/RST-04-VERIFICATION.md#17-2026-12-28-同库竞争与中断恢复) · [三端摘要](evidence/RST-04-VERIFICATION.md#同库逐阶段摘要)，跨端待验 · [发布身份与逐轮来源](evidence/RST-04-VERIFICATION.md#12-2026-12-27-发布身份与逐轮来源) B 首次发布的清单与唯一新增引用均指向 B，A 的仓库不变 · [Mac 连续换机与三后端整合](evidence/RST-04-VERIFICATION.md#11-2026-12-27-三后端整合) 三个不同设备 ID，B 发布未改 A，C 恢复未改 B · [Local 加入与切换](evidence/CFG-01-VERIFICATION.md#local-加入与切换-2026-12-26)核对同名、改名及重装 UUID 与原引用。[LV01 macOS](evidence/DEV-01-VERIFICATION.md#lv01-macos-2026-12-25)、[补证](evidence/QRY-01-VERIFICATION.md#lv01-macos-许可与发布锁)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[DEV-01-01 身份层复验](evidence/DEV-01-VERIFICATION.md#3-2026-12-24-f07-主线复验)覆盖并发初始化、改名、来源冻结和引用隔离。[LA02 DEV-01-03](evidence/DEV-01-VERIFICATION.md#4-2026-12-25-la02) 新进程重开 UUID 与独立读取的身份一致。[复验](evidence/DEV-01-VERIFICATION.md#5-2026-12-25-la02-复验) 合入组合复验设备 UUID 稳定。[主线整合](evidence/DEV-01-VERIFICATION.md#6-2026-12-25-la02-主线整合) 独立读取 UUID 一致

## DEV-02

**本机环境与任务时间** · [DEV-02](../10-requirements/REQ-DEVICE.md#req-dev-02)

**补证重点**　同一数据集对照成功、无变化、预览及失败的本机时间，跨机检查运行环境保持本机配置。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="dev-02-01"></a>[DEV-02-01](../10-requirements/REQ-DEVICE.md#dev-02-01) 记录完整成功 | 正常 | 待核实 | 待补证 | Core | [TEST-30](READINESS-MAINTENANCE.md#test-30) | 待补 | — |
| <a id="dev-02-02"></a>[DEV-02-02](../10-requirements/REQ-DEVICE.md#dev-02-02) 保留上次成功时间 | 底线 | 待核实 | 待补证 | Core | [TEST-30](READINESS-MAINTENANCE.md#test-30) | 待补 | — |
| <a id="dev-02-03"></a>[DEV-02-03](../10-requirements/REQ-DEVICE.md#dev-02-03) 保留本机环境 | 底线 | 待核实 | 旧证待核 | Core | [TEST-25](READINESS-PROJECT.md#test-25) | [旧 DEV-02-03](evidence/RST-04-VERIFICATION.md#sample-dev-02-03) | — |

**原判定依据**　[Mac 连续换机与三后端整合](evidence/RST-04-VERIFICATION.md#11-2026-12-27-三后端整合) 三台 Mac 隔离客户端保留各自配置，核实模型、审批、沙箱、工具写入边界和技能隔离

## 旧样本追溯

按原始条件查阅历史记录。箭头指向需逐项核实的现行需求，末尾为原流程号。不得凭同号移交结论。

- <a id="old-dev-01-01"></a>**DEV-01-01**　两台同名设备分别保存，随后改名、重复 Store 并跨设备 Restore → [DEV-01-01](READINESS-DEVICE.md#dev-01-01) · TEST-03、TEST-31
- <a id="old-dev-01-02"></a>**DEV-01-02**　本机 Web 向远端存储保存，另一台设备转发删除记录及已有分支版本 → [DEV-01-02](READINESS-DEVICE.md#dev-01-02)、[DEV-01-05](READINESS-DEVICE.md#dev-01-05) · TEST-03、TEST-31
- <a id="old-dev-01-03"></a>**DEV-01-03**　首次初始化、升级、改名，再模拟本机身份丢失后同名重装 → [DEV-01-03](READINESS-DEVICE.md#dev-01-03) · TEST-03、TEST-38
- <a id="old-dev-01-04"></a>**DEV-01-04**　新 UUID B 重新授权后读取旧 UUID A 的快照，恢复并首次发布 → [DEV-01-04](READINESS-DEVICE.md#dev-01-04)、[RST-02-05](READINESS-RESTORE.md#rst-02-05) · TEST-03、TEST-10
- <a id="old-dev-01-05"></a>**DEV-01-05**　尝试用旧 UUID 指定本机身份或用来源 UUID 作为发布目标 → [DEV-01-04](READINESS-DEVICE.md#dev-01-04) · TEST-03
- <a id="old-dev-02-01"></a>**DEV-02-01**　完成备份、恢复和同步，再执行无变化 Sync、预览、失败及部分成功任务 → [DEV-02-01](READINESS-DEVICE.md#dev-02-01)、[DEV-02-02](READINESS-DEVICE.md#dev-02-02) · TEST-15、TEST-30
- <a id="old-dev-02-02"></a>**DEV-02-02**　切换数据集、跨设备恢复并离线查看 status → [DEV-02-01](READINESS-DEVICE.md#dev-02-01)、[MNT-02-08](READINESS-MAINTENANCE.md#mnt-02-08) · TEST-37
- <a id="old-dev-02-03"></a>**DEV-02-03**　两台设备使用不同模型、权限和技能，源会话包含工具调用、指令和结果。执行备份、恢复和双向同步 → [DEV-02-03](READINESS-DEVICE.md#dev-02-03) · TEST-10、TEST-16、TEST-25
