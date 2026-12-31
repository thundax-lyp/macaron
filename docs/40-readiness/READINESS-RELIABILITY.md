# REL 可靠性与兼容性验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-RELIABILITY.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-RELIABILITY.md#windows-用例)

[REL-01 操作完成结论](#rel-01) · [REL-02 中断后的最终结果](#rel-02) · [REL-03 版本支持范围](#rel-03)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。待补证表示缺少已对齐的分项证据。

## REL-01

**操作完成结论** · [REL-01](../10-requirements/REQ-RELIABILITY.md#req-rel-01)

[设计依据](../30-designs/DESIGN.md#51-统一执行管线) · **补证重点**　按实际写入判定局部结果、任务结论及未完成说明，区分产品调用与取证请求。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="rel-01-01"></a>[REL-01-01](../10-requirements/REQ-RELIABILITY.md#rel-01-01) 核实实际完成 | 正常 | 已确认部分路径 | 已有实测 | RPC | [发布凭据，原生目标另验](../../crates/macaron-runtime/src/repository/publication.rs) | [TEST-15](READINESS-SYNC.md#test-15) | [核实实际完成](evidence/REL-01-VERIFICATION.md#evidence-rel-01-01) | — |
| <a id="rel-01-02"></a>[REL-01-02](../10-requirements/REQ-RELIABILITY.md#rel-01-02) 隔离部分失败 | 异常 | 已确认部分路径 | 已有实测 | RPC | [按成员汇总准备结果](../../crates/macaron-runtime/src/restore/project.rs) | [TEST-35](READINESS-BACKUP.md#test-35) | [隔离部分失败](evidence/REL-01-VERIFICATION.md#evidence-rel-01-02) | — |
| <a id="rel-01-03"></a>[REL-01-03](../10-requirements/REQ-RELIABILITY.md#rel-01-03) 判断未完成 | 底线 | 已确认部分路径 | 已有实测 | RPC | [返回各入口业务退出状态](../../crates/macaron/src/main.rs) | [TEST-35](READINESS-BACKUP.md#test-35) | [判断未完成](evidence/REL-01-VERIFICATION.md#evidence-rel-01-03) | — |
| <a id="rel-01-04"></a>[REL-01-04](../10-requirements/REQ-RELIABILITY.md#rel-01-04) 不用模型试写验证 | 底线 | 已确认部分路径 | 已有实测 | RPC | [经官方接口核实恢复目标](../../crates/macaron-runtime/src/restore/recovery.rs) | [TEST-16](READINESS-SYNC.md#test-16) | [恢复及重试零请求，其他任务待验](evidence/REL-01-VERIFICATION.md#evidence-rel-01-04) | — |
| <a id="rel-01-05"></a>[REL-01-05](../10-requirements/REQ-RELIABILITY.md#rel-01-05) 说明未完成项 | 异常 | 已确认部分路径 | 已有实测 | RPC | [记录可核实的失败成员](../../crates/macaron-runtime/src/config/recent.rs) | [TEST-35](READINESS-BACKUP.md#test-35) | [说明未完成项](evidence/REL-01-VERIFICATION.md#evidence-rel-01-05) | — |

## REL-02

**中断后的最终结果** · [REL-02](../10-requirements/REQ-RELIABILITY.md#req-rel-02)

[设计依据](../30-designs/DESIGN.md#54-并发与故障恢复) · **补证重点**　分别在目标注入、关联登记及条件发布前后中断。核对旧版本、回执、重复次数和基线。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="rel-02-01"></a>[REL-02-01](../10-requirements/REQ-RELIABILITY.md#rel-02-01) 主动重试 | 正常 | 已确认部分路径 | 已有实测 | Core | [识别可复用目标与未尽操作](../../crates/macaron-runtime/src/restore/succession.rs) | [TEST-34](#test-34) | [主动重试](evidence/REL-02-VERIFICATION.md#evidence-rel-02-01) | — |
| <a id="rel-02-02"></a>[REL-02-02](../10-requirements/REQ-RELIABILITY.md#rel-02-02) 关联写入中断 | 底线 | 已确认部分路径 | 已有实测 | Core | [核对关联状态和已注入目标](../../crates/macaron-runtime/src/restore/recovery.rs) | [TEST-13](READINESS-RESTORE.md#test-13) | [关联写入中断](evidence/REL-02-VERIFICATION.md#evidence-rel-02-02) | — |
| <a id="rel-02-03"></a>[REL-02-03](../10-requirements/REQ-RELIABILITY.md#rel-02-03) 防止重复注入 | 底线 | 已确认部分路径 | 已有实测 | Core | [依据意图与现场复核，回执不明时暂停](../../crates/macaron-runtime/src/restore/recovery.rs) | [TEST-13](READINESS-RESTORE.md#test-13) | [防止重复注入](evidence/REL-02-VERIFICATION.md#evidence-rel-02-03) | — |
| <a id="rel-02-04"></a>[REL-02-04](../10-requirements/REQ-RELIABILITY.md#rel-02-04) 防止重复发布 | 底线 | 已确认部分路径 | 已有实测 | Core | [原批次对账后决定是否重试](../../crates/macaron-runtime/src/journal/mod.rs) | [TEST-34](#test-34) | [防止重复发布](evidence/REL-02-VERIFICATION.md#evidence-rel-02-04) | — |
| <a id="rel-02-05"></a>[REL-02-05](../10-requirements/REQ-RELIABILITY.md#rel-02-05) 保留中断期间的工作 | 底线 | 已确认部分路径 | 已有实测 | Core | [重验输入和目标](../../crates/macaron-runtime/src/restore/planning.rs) | [TEST-34](#test-34) | [保留中断期间的工作](evidence/REL-02-VERIFICATION.md#evidence-rel-02-05) | — |
| <a id="rel-02-06"></a>[REL-02-06](../10-requirements/REQ-RELIABILITY.md#rel-02-06) 保存中断 | 底线 | 已确认部分路径 | 已有实测 | Core | [发布完成点与原版本](../../crates/macaron-runtime/src/repository/publication.rs) | [TEST-34](#test-34) | [保存中断](evidence/REL-02-VERIFICATION.md#evidence-rel-02-06) | — |
| <a id="rel-02-07"></a>[REL-02-07](../10-requirements/REQ-RELIABILITY.md#rel-02-07) 未决发布 | 底线 | 已确认部分路径 | 已有实测 | Core | [未决发布与恢复](../../crates/macaron-runtime/src/journal/mod.rs) | [TEST-34](#test-34) | [未决发布](evidence/REL-02-VERIFICATION.md#evidence-rel-02-07) | — |

## REL-03

**版本支持范围** · [REL-03](../10-requirements/REQ-RELIABILITY.md#req-rel-03)

[设计依据](../30-designs/DESIGN.md#23-发布契约) · **补证重点**　对照可读、可恢复、可续聊能力。未知格式须停止写入并保留原件。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="rel-03-01"></a>[REL-03-01](../10-requirements/REQ-RELIABILITY.md#rel-03-01) 说明版本能力 | 正常 | 已确认部分路径 | 已有实测 | Core | [区分拒绝、只读和恢复候选，续聊能力展示待核](../../crates/macaron-core/src/snapshot/versions.rs) | [TEST-38](#test-38) | [说明版本能力](evidence/REL-03-VERIFICATION.md#evidence-rel-03-01) | — |
| <a id="rel-03-02"></a>[REL-03-02](../10-requirements/REQ-RELIABILITY.md#rel-03-02) 拒绝不兼容写入 | 底线 | 已确认部分路径 | 已有实测 | Core | [非空目标与格式核实](../../crates/macaron-runtime/src/config/setup/configuration.rs) | [TEST-38](#test-38) | [拒绝不兼容写入](evidence/REL-03-VERIFICATION.md#evidence-rel-03-02) | — |

## 取证场景

- <a id="test-34"></a>**TEST-34 中断和重试**（受控，P0）　上传、封存、条件写、完成回执和本机应用逐点中断。共享挂载上分别在最终复核前后发布严格续写，交换时钟偏差。
- <a id="test-38"></a>**TEST-38 升级与历史可读性**（受控，P1）　原机升级与同名重装分开，旧快照离线读取后跨版本恢复。验证未知格式拒写和原件保护。

## 复测条件与适用需求

以下条件用于复测，按所列需求分别核对结果。

- 日常执行 Backup、Restore、Sync、删除及无变化重试，检查操作后的调用 → [REL-01-01](READINESS-RELIABILITY.md#rel-01-01) · TEST-15、TEST-16、TEST-22
- 已有 Thread 可读但新增记录未生效，另测读取失败和删除结果不明 → [REL-01-03](READINESS-RELIABILITY.md#rel-01-03) · TEST-35
- 跨版本重启目标并调用真实工具 → [REL-01-01](READINESS-RELIABILITY.md#rel-01-01)、[RST-04-03](READINESS-RESTORE.md#rst-04-03) · TEST-10、TEST-16、TEST-38
- Backup 或 Sync 发布后响应丢失，再次执行同一任务 → [REL-02-04](READINESS-RELIABILITY.md#rel-02-04) · TEST-34
- 从显式来源恢复中断时部分会话已验证，部分仅落盘或暂存，其他尚未导入 → [REL-02-01](READINESS-RELIABILITY.md#rel-02-01) · TEST-34
- 增量恢复写入期间中断，用户新增或继续会话后重试 → [REL-02-05](READINESS-RELIABILITY.md#rel-02-05) · TEST-11、TEST-34
- Sync 远端已发布、本机尚未应用，期间另一设备又更新 → [REL-02-07](READINESS-RELIABILITY.md#rel-02-07) · TEST-34
- 分别在候选清单写完、引用条件更新失败、无引用变更的完成记录写入前后中断，并模拟成功响应丢失 → [REL-02-06](READINESS-RELIABILITY.md#rel-02-06)、[BKP-01-06](READINESS-BACKUP.md#bkp-01-06) · TEST-07
- 新版读旧 Snapshot，旧版遇未知格式，跨 Codex 版本恢复 → [REL-03-01](READINESS-RELIABILITY.md#rel-03-01)、[REL-03-02](READINESS-RELIABILITY.md#rel-03-02) · TEST-38
