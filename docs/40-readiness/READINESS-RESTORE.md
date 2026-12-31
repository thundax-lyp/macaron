# RST 恢复与增量引入验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-RESTORE.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-RESTORE.md#windows-用例)

[RST-01 恢复计划](#rst-01) · [RST-02 目标项目与会话集合](#rst-02) · [RST-03 归档增量与重试](#rst-03) · [RST-04 跨端上下文续聊](#rst-04) · [RST-05 逐项恢复资格](#rst-05)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。待补证表示缺少已对齐的分项证据。

## RST-01

**恢复计划** · [RST-01](../10-requirements/REQ-RESTORE.md#req-rst-01)

[设计依据](../30-designs/DESIGN.md#12-原生会话采集与恢复) · **补证重点**　独立比对预览、指定版本与实际成员。跨数据集同号时核对旧目标及来源均未被改写。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="rst-01-01"></a>[RST-01-01](../10-requirements/REQ-RESTORE.md#rst-01-01) 预览恢复 | 正常 | 已确认部分路径 | 已有实测 | RPC | [恢复预览分页](../../crates/macaron-runtime/src/restore/project/pagination.rs) | [TEST-11](#test-11) | [预览恢复](evidence/RST-01-VERIFICATION.md#evidence-rst-01-01) | — |
| <a id="rst-01-02"></a>[RST-01-02](../10-requirements/REQ-RESTORE.md#rst-01-02) 默认选版 | 正常 | 已确认部分路径 | 已有实测 | RPC | [发现可用项目版本](../../crates/macaron-runtime/src/restore/project/discovery.rs) | [TEST-06](READINESS-BACKUP.md#test-06) | [默认选版](evidence/RST-01-VERIFICATION.md#evidence-rst-01-02) | — |
| <a id="rst-01-03"></a>[RST-01-03](../10-requirements/REQ-RESTORE.md#rst-01-03) 指定选版 | 正常 | 已确认部分路径 | 已有实测 | RPC | [按快照与批次限定成员](../../crates/macaron-runtime/src/restore/project.rs) | [TEST-11](#test-11) | [指定选版](evidence/RST-01-VERIFICATION.md#evidence-rst-01-03) | — |
| <a id="rst-01-04"></a>[RST-01-04](../10-requirements/REQ-RESTORE.md#rst-01-04) 固定来源 | 异常 | 已确认部分路径 | 已有实测 | RPC | [核验固定来源许可](../../crates/macaron-runtime/src/restore/replica.rs) | [TEST-11](#test-11) | [固定来源](evidence/RST-01-VERIFICATION.md#evidence-rst-01-04) | — |
| <a id="rst-01-05"></a>[RST-01-05](../10-requirements/REQ-RESTORE.md#rst-01-05) 跨数据集同号 | 底线 | 部分实现 | 待补证 | RPC | [目标与来源绑定，未接跨库删除修订隔离](../../crates/macaron-runtime/src/restore/planning.rs) | [TEST-37](READINESS-SELECTION.md#test-37) | 待在两数据集复用同一标识，核对一侧删除不阻止另一侧恢复 | — |

## RST-02

**目标项目与会话集合** · [RST-02](../10-requirements/REQ-RESTORE.md#req-rst-02)

[设计依据](../30-designs/DESIGN.md#53-绑定与原生应用) · **补证重点**　换机前后核对成员、目标 ID、来源引用及同步记录，独立核实未搬运项目文件。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="rst-02-01"></a>[RST-02-01](../10-requirements/REQ-RESTORE.md#rst-02-01) 补入缺失会话 | 正常 | 已确认部分路径 | 已有实测 | Core | [本机成员清单与缺项计划](../../crates/macaron-runtime/src/restore/project.rs) | [TEST-10](#test-10) | [百条项目重启读回](evidence/RST-04-VERIFICATION.md#正式恢复与独立读回)中 M → M、L → L、M → L 依次新增 99、1、0 条，重启后 100 个目标与 21 条额外会话均保留。 | — |
| <a id="rst-02-02"></a>[RST-02-02](../10-requirements/REQ-RESTORE.md#rst-02-02) 复用恢复目标 | 正常 | 已确认部分路径 | 已有实测 | Core | [复用前核对已有目标](../../crates/macaron-runtime/src/restore/single.rs) | [TEST-13](#test-13) | [目标复用](evidence/CROSS-PLATFORM-VERIFICATION.md#逐格核对) | — |
| <a id="rst-02-03"></a>[RST-02-03](../10-requirements/REQ-RESTORE.md#rst-02-03) 保住后续工作 | 底线 | 已确认部分路径 | 已有实测 | Core | [写前检查目标变化](../../crates/macaron-runtime/src/restore/recovery.rs) | [TEST-11](#test-11) | [同库三版、目标续写与登记缺失](evidence/RST-03-VERIFICATION.md#配置内-local-连续登记-2026-12-28) | — |
| <a id="rst-02-04"></a>[RST-02-04](../10-requirements/REQ-RESTORE.md#rst-02-04) 隔离恢复与同步 | 底线 | 已确认部分路径 | 已有实测 | Core | [区分普通恢复与同步接收](../../crates/macaron-runtime/src/restore/project.rs) | [TEST-11](#test-11) | [侧支恢复后基线仍缺失](evidence/SYN-04-VERIFICATION.md#local-双端分叉-2026-12-28) | — |
| <a id="rst-02-05"></a>[RST-02-05](../10-requirements/REQ-RESTORE.md#rst-02-05) 恢复不发布 | 底线 | 已确认部分路径 | 已有实测 | Core | [本机接收归档](../../crates/macaron-runtime/src/restore/succession/received.rs) | [TEST-11](#test-11) | [同库三版、目标续写与登记缺失](evidence/RST-03-VERIFICATION.md#配置内-local-连续登记-2026-12-28) | — |
| <a id="rst-02-06"></a>[RST-02-06](../10-requirements/REQ-RESTORE.md#rst-02-06) 恢复不改来源 | 底线 | 已确认部分路径 | 已有实测 | Core | [来源读取与授权复核](../../crates/macaron-runtime/src/restore/replica.rs) | [TEST-11](#test-11) | [同库三版、目标续写与登记缺失](evidence/RST-03-VERIFICATION.md#配置内-local-连续登记-2026-12-28) | — |
| <a id="rst-02-07"></a>[RST-02-07](../10-requirements/REQ-RESTORE.md#rst-02-07) 项目文件隔离 | 底线 | 已实现 | 已有实测 | Core | [恢复历史和附件，排除项目文件](../../crates/macaron-runtime/src/restore/content.rs) | [TEST-10](#test-10) | [恢复及重试均未带入未附加的源码](evidence/RST-04-VERIFICATION.md#local-restore-isolation) | — |

## RST-03

**归档增量与重试** · [RST-03](../10-requirements/REQ-RESTORE.md#req-rst-03)

[设计依据](../30-designs/SYNC-DESIGN.md#32-归档增量与新线程准备) · **补证重点**　按有效轮次比对回退与新增历史，已有目标变化后重新取证。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="rst-03-01"></a>[RST-03-01](../10-requirements/REQ-RESTORE.md#rst-03-01) 增量归档 | 正常 | 已确认部分路径 | 已有实测 | Core | [识别严格追加与已接收历史](../../crates/macaron-runtime/src/restore/succession.rs) | [TEST-11](#test-11) | [增量归档](evidence/RST-03-VERIFICATION.md#evidence-rst-03-01) | — |
| <a id="rst-03-02"></a>[RST-03-02](../10-requirements/REQ-RESTORE.md#rst-03-02) 回退后的有效历史 | 正常 | 已确认部分路径 | 已有实测 | Core | [按有效历史构造恢复上下文](../../crates/macaron-adapters/src/provider/capture.rs) | [TEST-12](#test-12) | [回退轮次未继承，旧快照独立访问待验](evidence/RST-03-VERIFICATION.md#evidence-rst-03-02) | — |
| <a id="rst-03-03"></a>[RST-03-03](../10-requirements/REQ-RESTORE.md#rst-03-03) 活动目标保护 | 底线 | 已确认部分路径 | 已有实测 | Core | [写入权与目标归属复查](../../crates/macaron-runtime/src/restore/recovery.rs) | [TEST-13](#test-13) | [活动目标保护](evidence/RST-03-VERIFICATION.md#evidence-rst-03-03) | — |
| <a id="rst-03-04"></a>[RST-03-04](../10-requirements/REQ-RESTORE.md#rst-03-04) 目标已变 | 异常 | 已确认部分路径 | 已有实测 | Core | [回执与当前线程比对](../../crates/macaron-runtime/src/restore/recovery.rs) | [TEST-13](#test-13) | [目标已变](evidence/RST-03-VERIFICATION.md#evidence-rst-03-04) | — |

## RST-04

**跨端上下文续聊** · [RST-04](../10-requirements/REQ-RESTORE.md#req-rst-04)

[设计依据](../30-designs/DESIGN.md#12-原生会话采集与恢复) · **补证重点**　逐方向验证官方目标、重启、模型实际回复及第三端完整继承。显式传入工作目录的结果不能代替默认入口。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="rst-04-01"></a>[RST-04-01](../10-requirements/REQ-RESTORE.md#rst-04-01) 建立原生目标 | 正常 | 已确认部分路径 | 已有实测 | Codex | [按项目创建原生线程](../../crates/macaron-adapters/src/provider/mod.rs) | [TEST-10](#test-10) | [建立原生目标](evidence/RST-04-VERIFICATION.md#evidence-rst-04-01) | — |
| <a id="rst-04-02"></a>[RST-04-02](../10-requirements/REQ-RESTORE.md#rst-04-02) 定位当前入口 | 正常 | 已确认部分路径 | 已有实测 | Codex | [核对唯一目标](../../crates/macaron-runtime/src/restore/dependencies.rs) | [TEST-16](READINESS-SYNC.md#test-16) | [定位当前入口](evidence/RST-04-VERIFICATION.md#evidence-rst-04-02) | — |
| <a id="rst-04-03"></a>[RST-04-03](../10-requirements/REQ-RESTORE.md#rst-04-03) 重启定位 | 正常 | 已确认部分路径 | 已有实测 | Codex | [依据既有交接重新定位目标](../../crates/macaron-runtime/src/restore/recovery.rs) | [TEST-16](READINESS-SYNC.md#test-16) | [重启定位](evidence/RST-04-VERIFICATION.md#evidence-rst-04-03) | — |
| <a id="rst-04-04"></a>[RST-04-04](../10-requirements/REQ-RESTORE.md#rst-04-04) 继承上下文 | 正常 | 已确认部分路径 | 已有实测 | Codex | [组装继承历史，模型效果见实测](../../crates/macaron-runtime/src/restore/chain.rs) | [TEST-16](READINESS-SYNC.md#test-16) | [继承上下文](evidence/RST-04-VERIFICATION.md#evidence-rst-04-04) | — |
| <a id="rst-04-05"></a>[RST-04-05](../10-requirements/REQ-RESTORE.md#rst-04-05) 连续迁移 | 正常 | 已确认部分路径 | 已有实测 | Codex | [合并先前接收段和本机增量](../../crates/macaron-runtime/src/restore/chain.rs) | [TEST-12](#test-12) | [连续迁移](evidence/RST-04-VERIFICATION.md#evidence-rst-04-05) | — |
| <a id="rst-04-06"></a>[RST-04-06](../10-requirements/REQ-RESTORE.md#rst-04-06) 上下文超限 | 底线 | 已确认部分路径 | 已有实测 | Codex | [创建前核对上下文预算](../../crates/macaron-runtime/src/restore/chain.rs) | [TEST-12](#test-12) | [上下文超限](evidence/RST-04-VERIFICATION.md#evidence-rst-04-06) | — |
| <a id="rst-04-07"></a>[RST-04-07](../10-requirements/REQ-RESTORE.md#rst-04-07) 禁止自动发送 | 底线 | 已确认部分路径 | 已有实测 | Codex | [注入与用户首轮分开](../../crates/macaron-runtime/src/restore/recovery.rs) | [TEST-16](READINESS-SYNC.md#test-16) | [禁止自动发送](evidence/RST-04-VERIFICATION.md#evidence-rst-04-07) | — |
| <a id="rst-04-08"></a>[RST-04-08](../10-requirements/REQ-RESTORE.md#rst-04-08) 续聊失败 | 异常 | 部分实现 | 已有实测 | Codex | [能报告准备结果，未接用户提问后模型拒绝的单独反馈](../../crates/macaron-runtime/src/restore/native.rs) | [TEST-16](READINESS-SYNC.md#test-16) | [上下文失败保留归档结论，模型拒绝待接入](evidence/RST-04-VERIFICATION.md#evidence-rst-04-08) | — |
| <a id="rst-04-09"></a>[RST-04-09](../10-requirements/REQ-RESTORE.md#rst-04-09) 继承依据不足 | 底线 | 已确认部分路径 | 已有实测 | Codex | [检查继承依据](../../crates/macaron-runtime/src/restore/dependencies.rs) | [TEST-12](#test-12) | [继承依据不足](evidence/RST-04-VERIFICATION.md#evidence-rst-04-09) | — |

RST-04 的 Local 合成样本通过[四向恢复与第三客户端续聊](evidence/CROSS-PLATFORM-VERIFICATION.md#逐格核对)，[原生 Git 根信任不变断言失败](evidence/CROSS-PLATFORM-VERIFICATION.md#检查与失败保留)，专项结果不改变整项受阻结论。

## RST-05

**逐项恢复资格** · [RST-05](../10-requirements/REQ-RESTORE.md#req-rst-05)

[设计依据](../30-designs/SYNC-DESIGN.md#32-归档增量与新线程准备) · **补证重点**　分别记录混合版本可引入集合与有效删除覆盖，受控计划不能替代正式恢复读回。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="rst-05-01"></a>[RST-05-01](../10-requirements/REQ-RESTORE.md#rst-05-01) 恢复资格 | 正常 | 已确认部分路径 | 已有实测 | RPC | [逐成员判断原文、归档和依赖](../../crates/macaron-runtime/src/restore/project.rs) | [TEST-07](READINESS-SECURITY.md#test-07) | [恢复资格](evidence/RST-05-VERIFICATION.md#evidence-rst-05-01) | — |
| <a id="rst-05-02"></a>[RST-05-02](../10-requirements/REQ-RESTORE.md#rst-05-02) 防止已删版本复活 | 底线 | 部分实现 | 已有实测 | RPC | [blocked 有删除分支，正式调用固定传 Some(false)，未核对删除修订](../../crates/macaron-runtime/src/restore/project.rs) | [TEST-22](READINESS-DELETION.md#test-22) | [删除判定分支已测，正式输入缺失](evidence/RST-05-VERIFICATION.md#evidence-rst-05-02) | — |

## 取证场景

- <a id="test-10"></a>**TEST-10 原设备永久丢失后的恢复**（宿主，P0）　关闭原设备并隔离其磁盘与网络，新机从完整副本重绑。断开存储后重启，保留模型网络，再联网同步两次。
- <a id="test-11"></a>**TEST-11 非破坏性增量恢复**（受控，P0）　来源 100 条，目标缺 1 条、另增 21 条及独立分叉。分别测试默认与显式来源、媒体缺口及注入后断连。
- <a id="test-12"></a>**TEST-12 复杂原生历史恢复**（宿主，P0）　图文、工具、Fork、Revert、压缩与超长历史。目标重启后用户续聊，第三端承接。创建、注入及关联分别中断。
- <a id="test-13"></a>**TEST-13 活动会话占用与幂等重试**（宿主）　同一固定版本在占用中重试，释放后先观察再主动执行两次。另测直接应用、丢回执和用户抢先写入。

## 复测条件与适用需求

以下条件用于复测，按所列需求分别核对结果。

- 单一设备来源有多个版本，在新设备恢复，分别测试缺少映射、指定旧版和源不可用 → [RST-01-01](READINESS-RESTORE.md#rst-01-01)、[RST-01-02](READINESS-RESTORE.md#rst-01-02) · TEST-10、TEST-12
- 同一快照分别使用默认源和显式源恢复，再指定跨数据集来源 → [RST-01-03](READINESS-RESTORE.md#rst-01-03)、[RST-02-04](READINESS-RESTORE.md#rst-02-04) · TEST-37
- 仅指定来源、仅指定项目、仅指定映射及组合使用，重复从独立包、本地备份、远端版本恢复 → [RST-01-01](READINESS-RESTORE.md#rst-01-01)、[RST-01-04](READINESS-RESTORE.md#rst-01-04) · TEST-37
- 快照 100 条，本机从未拥有 1 条，另增 21 条，已有 1 条与来源独立续写 → [RST-02-01](READINESS-RESTORE.md#rst-02-01)、[RST-02-02](READINESS-RESTORE.md#rst-02-02) · TEST-11
- 指定同一旧快照重复恢复，再检查写入计划 → [RST-02-03](READINESS-RESTORE.md#rst-02-03) · TEST-11
- 保存历史后恢复到另一设备，目标 Codex 重新计算时间和会话排序，再查询原快照并同步 → [RST-02-01](READINESS-RESTORE.md#rst-02-01)、[BKP-02-03](READINESS-BACKUP.md#bkp-02-03) · TEST-29
- 从外部来源或历史版本增量恢复后再同步 → [RST-02-04](READINESS-RESTORE.md#rst-02-04)、[RST-02-05](READINESS-RESTORE.md#rst-02-05)、[RST-02-06](READINESS-RESTORE.md#rst-02-06) · TEST-11、TEST-37
- 快照缺资源、目标活动写入或预览后出现新消息。另测另一实例仍在写但本实例未加载或显示 interrupted → [RST-03-03](READINESS-RESTORE.md#rst-03-03)、[RST-03-04](READINESS-RESTORE.md#rst-03-04) · TEST-11
- 同一逻辑会话分别出现单方新增、回退或独立分叉 → [RST-03-01](READINESS-RESTORE.md#rst-03-01) · TEST-12
- 注入成功未关联、响应丢失、并发续写 → [RST-03-04](READINESS-RESTORE.md#rst-03-04)、[REL-02-02](READINESS-RELIABILITY.md#rel-02-02) · TEST-13、TEST-34
- 归档和活动样本换机，含仅注入未产生轮次的目标 → [RST-04-04](READINESS-RESTORE.md#rst-04-04)、[RST-04-03](READINESS-RESTORE.md#rst-04-03)、[RST-04-01](READINESS-RESTORE.md#rst-04-01)、[RST-04-02](READINESS-RESTORE.md#rst-04-02)、[RST-04-07](READINESS-RESTORE.md#rst-04-07) · TEST-10、TEST-12、TEST-16
- 按 ID 可读但列表无结果，或同键多个 owner → [RST-04-03](READINESS-RESTORE.md#rst-04-03)、[RST-04-02](READINESS-RESTORE.md#rst-04-02) · TEST-10、TEST-12
- A 回退再续写，B 换机后新增，C 再换机 → [RST-04-06](READINESS-RESTORE.md#rst-04-06)、[RST-04-08](READINESS-RESTORE.md#rst-04-08)、[RST-04-05](READINESS-RESTORE.md#rst-04-05)、[RST-04-09](READINESS-RESTORE.md#rst-04-09)、[RST-03-02](READINESS-RESTORE.md#rst-03-02) · TEST-12、TEST-16
- 分别在创建、注入及关联前后断连 → [RST-04-01](READINESS-RESTORE.md#rst-04-01)、[REL-02-03](READINESS-RELIABILITY.md#rel-02-03) · TEST-12
- 从默认源指定同一数据集的完整旧快照，其中 T 已有有效删除记录，另有可独立恢复的 U 和本机后增 V → [RST-05-01](READINESS-RESTORE.md#rst-05-01)、[RST-05-02](READINESS-RESTORE.md#rst-05-02) · TEST-22
- A 导出含 T 的独立包 S1 后删除 T 并同步。全新 B 离线仅持 S1，恢复后分别保持原样、续写或丢失版本证据，再接入原数据集 → [RST-05-02](READINESS-RESTORE.md#rst-05-02)、[DEL-02-03](READINESS-DELETION.md#del-02-03) · TEST-22
- T1 已删除，分别指定 T1、已核验的有效后继 T2 和关系不明的 T3，再删除 T2 后重试 → [RST-05-02](READINESS-RESTORE.md#rst-05-02)、[DEL-02-04](READINESS-DELETION.md#del-02-04) · TEST-22
- 移除必要资源、限制来源项目授权、模拟目标活动写入 → [BKP-02-11](READINESS-BACKUP.md#bkp-02-11) · TEST-12
- 已有原文的设备遇到仅前缀被遮盖且有新增轮次的版本。另测必需祖先被遮盖、同包有独立原文 → [RST-05-01](READINESS-RESTORE.md#rst-05-01)、[SEC-02-03](READINESS-SECURITY.md#sec-02-03) · TEST-07、TEST-11
