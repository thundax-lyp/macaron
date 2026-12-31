# BKP 备份与快照验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-BACKUP.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-BACKUP.md#windows-用例)

[BKP-01 独立可读的备份版本](#bkp-01) · [BKP-02 备份完整性结论](#bkp-02)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。待补证表示缺少已对齐的分项证据。

## BKP-01

**独立可读的备份版本** · [BKP-01](../10-requirements/REQ-BACKUP.md#req-bkp-01)

[设计依据](../30-designs/DATA-MODEL-DESIGN.md#2-物理存储与移植) · **补证重点**　以独立版本读回核对发布和复用。复制目录只证明可移植性，未完成候选不可见。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="bkp-01-01"></a>[BKP-01-01](../10-requirements/REQ-BACKUP.md#bkp-01-01) 首次备份 | 正常 | 已确认部分路径 | 已有实测 | Core | [发布完成凭据](../../crates/macaron-runtime/src/repository/publication.rs) | [TEST-08](#test-08) | [首次备份](evidence/BKP-01-VERIFICATION.md#evidence-bkp-01-01) | — |
| <a id="bkp-01-02"></a>[BKP-01-02](../10-requirements/REQ-BACKUP.md#bkp-01-02) 保留版本 | 正常 | 已确认部分路径 | 已有实测 | Core | [历史分段与读取](../../crates/macaron-core/src/snapshot/segments.rs) | [TEST-06](#test-06) | [保留版本](evidence/BKP-01-VERIFICATION.md#evidence-bkp-01-02) | — |
| <a id="bkp-01-03"></a>[BKP-01-03](../10-requirements/REQ-BACKUP.md#bkp-01-03) 无变化备份 | 正常 | 已确认部分路径 | 已有实测 | Core | [复用已核实版本](../../crates/macaron-runtime/src/backup/selection.rs) | [TEST-06](#test-06) | [无变化备份](evidence/BKP-01-VERIFICATION.md#evidence-bkp-01-03) | — |
| <a id="bkp-01-04"></a>[BKP-01-04](../10-requirements/REQ-BACKUP.md#bkp-01-04) 备份可移植 | 正常 | 已确认部分路径 | 已有实测 | Core | [由发布目录重建版本范围，脱离原配置重开待验](../../crates/macaron-runtime/src/repository/directory.rs) | [TEST-08](#test-08) | [备份可移植](evidence/BKP-01-VERIFICATION.md#evidence-bkp-01-04) | — |
| <a id="bkp-01-05"></a>[BKP-01-05](../10-requirements/REQ-BACKUP.md#bkp-01-05) 空采集 | 异常 | 已确认部分路径 | 已有实测 | Core | [空采集与已确认移空分开](../../crates/macaron-runtime/src/backup/formal/batch.rs) | [TEST-08](#test-08) | [空采集](evidence/BKP-01-VERIFICATION.md#evidence-bkp-01-05) | — |
| <a id="bkp-01-06"></a>[BKP-01-06](../10-requirements/REQ-BACKUP.md#bkp-01-06) 隐藏未发布候选 | 异常 | 已确认部分路径 | 已有实测 | Core | [检查发布证明，Local 首批候选不可恢复，Git 按 ID 直读待验](../../crates/macaron-runtime/src/repository/published.rs) | [TEST-34](READINESS-RELIABILITY.md#test-34) | [隐藏未发布候选](evidence/BKP-01-VERIFICATION.md#evidence-bkp-01-06) | — |

## BKP-02

**备份完整性结论** · [BKP-02](../10-requirements/REQ-BACKUP.md#req-bkp-02)

[设计依据](../30-designs/DESIGN.md#12-原生会话采集与恢复) · **补证重点**　对照采集前的活动与归档清单、工具配对及原始关系。损坏注入后分别核验定位、拒写与 Verify 只读。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="bkp-02-01"></a>[BKP-02-01](../10-requirements/REQ-BACKUP.md#bkp-02-01) 保存工作顺序 | 正常 | 已确认部分路径 | 已有实测 | Core | [分页采集有效轮次](../../crates/macaron-adapters/src/provider/capture.rs) | [TEST-12](READINESS-RESTORE.md#test-12) | [保存工作顺序](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-01) | — |
| <a id="bkp-02-02"></a>[BKP-02-02](../10-requirements/REQ-BACKUP.md#bkp-02-02) 保留操作配对 | 正常 | 已确认部分路径 | 已有实测 | Core | [按调用标识配对，需核对归档原记录](../../crates/macaron-runtime/src/query/reader.rs) | [TEST-12](READINESS-RESTORE.md#test-12) | [保留操作配对](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-02) | — |
| <a id="bkp-02-03"></a>[BKP-02-03](../10-requirements/REQ-BACKUP.md#bkp-02-03) 保留来源时间 | 正常 | 已确认部分路径 | 已有实测 | Core | [记录来源时间并从快照读回](../../crates/macaron-runtime/src/session/mod.rs) | [TEST-29](READINESS-QUERY.md#test-29) | [跨日时间可读，异日重复保存待验](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-03) | — |
| <a id="bkp-02-04"></a>[BKP-02-04](../10-requirements/REQ-BACKUP.md#bkp-02-04) 保留原始身份 | 正常 | 已确认部分路径 | 已有实测 | Core | [按项目和线程标识采集](../../crates/macaron-core/src/snapshot/segments.rs) | [TEST-17](READINESS-SYNC.md#test-17) | [同名跨项目采集，归档读回待验](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-04) | — |
| <a id="bkp-02-05"></a>[BKP-02-05](../10-requirements/REQ-BACKUP.md#bkp-02-05) 会话覆盖 | 正常 | 已确认部分路径 | 已有实测 | Core | [分别枚举活动和归档会话](../../crates/macaron-adapters/src/provider/capture.rs) | [TEST-06](#test-06) | [逐 ID 对照采集，最终快照待验](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-05) | — |
| <a id="bkp-02-06"></a>[BKP-02-06](../10-requirements/REQ-BACKUP.md#bkp-02-06) 轮次覆盖 | 正常 | 已确认部分路径 | 已有实测 | Core | [分页与完整历史复核](../../crates/macaron-adapters/src/provider/capture.rs) | [TEST-12](READINESS-RESTORE.md#test-12) | [轮次覆盖](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-06) | — |
| <a id="bkp-02-07"></a>[BKP-02-07](../10-requirements/REQ-BACKUP.md#bkp-02-07) 工具调用内容 | 正常 | 已确认部分路径 | 已有实测 | Core | [序列化调用条目，参数逐项待核](../../crates/macaron-core/src/snapshot/segments.rs) | [TEST-12](READINESS-RESTORE.md#test-12) | [工具调用内容](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-07) | — |
| <a id="bkp-02-08"></a>[BKP-02-08](../10-requirements/REQ-BACKUP.md#bkp-02-08) 工具执行结果 | 正常 | 已确认部分路径 | 已有实测 | Core | [保存结果条目，错误输出待核](../../crates/macaron-core/src/snapshot/segments.rs) | [TEST-12](READINESS-RESTORE.md#test-12) | [工具执行结果](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-08) | — |
| <a id="bkp-02-09"></a>[BKP-02-09](../10-requirements/REQ-BACKUP.md#bkp-02-09) 原始关联 | 正常 | 已确认部分路径 | 已有实测 | Core | [Fork 来源及历史核验](../../crates/macaron-adapters/src/provider/capture.rs) | [TEST-12](READINESS-RESTORE.md#test-12) | [原始关联](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-09) | — |
| <a id="bkp-02-10"></a>[BKP-02-10](../10-requirements/REQ-BACKUP.md#bkp-02-10) 独立校验 | 正常 | 已实现 | 通过 | CLI | [按授权快照重开回执并校验依赖](../../crates/macaron-runtime/src/repository/published.rs) | [TEST-35](#test-35) | [独立校验](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-10) | — |
| <a id="bkp-02-11"></a>[BKP-02-11](../10-requirements/REQ-BACKUP.md#bkp-02-11) 拒绝损坏历史 | 异常 | 已确认部分路径 | 已有实测 | Core | [核实成员与依赖](../../crates/macaron-runtime/src/repository/verification.rs) | [TEST-35](#test-35) | [拒绝损坏历史](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-11) | — |
| <a id="bkp-02-12"></a>[BKP-02-12](../10-requirements/REQ-BACKUP.md#bkp-02-12) 枚举不全 | 底线 | 已确认部分路径 | 已有实测 | Core | [分页漂移与缺口](../../crates/macaron-adapters/src/provider/capture.rs) | [TEST-06](#test-06) | [枚举不全](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-12) | — |
| <a id="bkp-02-13"></a>[BKP-02-13](../10-requirements/REQ-BACKUP.md#bkp-02-13) 单项读取失败 | 异常 | 已确认部分路径 | 已有实测 | Core | [成员跳过与批次结果](../../crates/macaron-runtime/src/backup/formal/batch.rs) | [TEST-35](#test-35) | [单项读取失败](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-13) | — |
| <a id="bkp-02-14"></a>[BKP-02-14](../10-requirements/REQ-BACKUP.md#bkp-02-14) 缺失字段 | 异常 | 已确认部分路径 | 已有实测 | Core | [可选来源字段，工具缺值待核](../../crates/macaron-core/src/session.rs) | [TEST-12](READINESS-RESTORE.md#test-12) | [缺失字段](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-14) | — |
| <a id="bkp-02-15"></a>[BKP-02-15](../10-requirements/REQ-BACKUP.md#bkp-02-15) 定位损坏 | 异常 | 已实现 | 通过 | CLI | [按快照可信引用报告损坏范围](../../crates/macaron-runtime/src/repository/verification.rs) | [TEST-35](#test-35) | [定位损坏](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-15) | — |
| <a id="bkp-02-16"></a>[BKP-02-16](../10-requirements/REQ-BACKUP.md#bkp-02-16) 校验只读 | 底线 | 部分实现 | 已有实测 | Core | [独立包校验](../../crates/macaron-runtime/src/restore/single.rs)与[仓库选版校验](../../crates/macaron-runtime/src/repository/published.rs) | [TEST-35](#test-35) | [独立包只读](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-16)与[仓库文件及合成线程对照](evidence/BKP-02-VERIFICATION.md#evidence-bkp-02-10) | — |

## 取证场景

- <a id="test-06"></a>**TEST-06 部分保存后的全量恢复**（确定性）　全量、仅项目、仅会话三次保存，分别比对继承视图与指定快照。另测空命中、漏页、稳定漏项。
- <a id="test-08"></a>**TEST-08 断网保存与独立复制**（确定性，P1）　断网保存两版，分别导出全部依赖，卸载源后在两个干净目标独立读回并重试。
- <a id="test-35"></a>**TEST-35 局部损坏及恢复**（受控，P0）　每个副本仅破坏一项，分别验证段、共享资源、消息索引和清单。补回原件后复验及恢复。

## 复测条件与适用需求

以下条件用于复测，按所列需求分别核对结果。

- 断网且未配置远端，连续保存两版并复制到另一台设备。另测项目连续零命中、稳定漏项及部分可保存 → [BKP-01-02](READINESS-BACKUP.md#bkp-01-02)、[BKP-01-05](READINESS-BACKUP.md#bkp-01-05)、[BKP-01-01](READINESS-BACKUP.md#bkp-01-01)、[BKP-01-04](READINESS-BACKUP.md#bkp-01-04) · TEST-08
- 保存后只改标题，再追加两轮，分别导出早期与最新版本 → [BKP-01-03](READINESS-BACKUP.md#bkp-01-03)、[SEL-02-02](READINESS-SELECTION.md#sel-02-02) · TEST-08
- 分别截断 Segment、交换顺序、删除媒体、篡改 Index → [BKP-02-11](READINESS-BACKUP.md#bkp-02-11)、[BKP-02-10](READINESS-BACKUP.md#bkp-02-10)、[BKP-02-15](READINESS-BACKUP.md#bkp-02-15) · TEST-35
- 相同图片在多处引用，历史含未知字段及压缩来源 → [BKP-02-09](READINESS-BACKUP.md#bkp-02-09)、[MED-01-01](READINESS-MEDIA.md#med-01-01) · TEST-09、TEST-12、TEST-38
