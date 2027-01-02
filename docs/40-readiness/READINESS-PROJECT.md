# PRJ 项目与会话归属验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-PROJECT.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-PROJECT.md#windows-用例)

[PRJ-01 项目当前版本](#prj-01) · [PRJ-02 Default 会话集合](#prj-02) · [PRJ-03 唯一的会话归属](#prj-03) · [PRJ-04 本机组织偏好](#prj-04)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。待补证表示缺少已对齐的分项证据。

## PRJ-01

**项目当前版本** · [PRJ-01](../10-requirements/REQ-PROJECT.md#req-prj-01)

[设计依据](../30-designs/SYNC-DESIGN.md#42-项目版本与设备最新可用状态) · **补证重点**　比较部分保存的实际成员与继承视图，验证项目移除后的重新选择和漏列保护。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="prj-01-01"></a>[PRJ-01-01](../10-requirements/REQ-PROJECT.md#prj-01-01) 保留未选版本 | 正常 | 已确认部分路径 | 已有实测 | Core | [批次变更与未选项目继承](../../crates/macaron-runtime/src/backup/formal/batch.rs) | [TEST-06](READINESS-BACKUP.md#test-06) | [保留未选版本](evidence/PRJ-01-VERIFICATION.md#evidence-prj-01-01) | — |
| <a id="prj-01-02"></a>[PRJ-01-02](../10-requirements/REQ-PROJECT.md#prj-01-02) 重新引入项目 | 正常 | 已确认部分路径 | 已有实测 | Core | [重算全量项目](../../crates/macaron-runtime/src/backup/formal.rs) | [TEST-17](READINESS-SYNC.md#test-17) | [重新引入项目](evidence/PRJ-01-VERIFICATION.md#evidence-prj-01-02) | — |
| <a id="prj-01-03"></a>[PRJ-01-03](../10-requirements/REQ-PROJECT.md#prj-01-03) 保住已存项目 | 异常 | 已确认部分路径 | 已有实测 | Core | [失联与移空分别处理](../../crates/macaron-runtime/src/backup/formal/batch.rs) | [TEST-06](READINESS-BACKUP.md#test-06) | [保住已存项目](evidence/PRJ-01-VERIFICATION.md#evidence-prj-01-03) | — |

## PRJ-02

**Default 会话集合** · [PRJ-02](../10-requirements/REQ-PROJECT.md#req-prj-02)

[设计依据](../30-designs/DESIGN.md#53-绑定与原生应用) · **补证重点**　从活动、归档和无归属独立清单核实 Default，冲突与无读取权限不得归入。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="prj-02-01"></a>[PRJ-02-01](../10-requirements/REQ-PROJECT.md#prj-02-01) 无归属分类 | 正常 | 已确认部分路径 | 已有实测 | Core | [核实无归属后纳入 Default](../../crates/macaron-adapters/src/provider/capture.rs) | [TEST-05](#test-05) | [无归属分类](evidence/PRJ-02-VERIFICATION.md#evidence-prj-02-01) | — |
| <a id="prj-02-02"></a>[PRJ-02-02](../10-requirements/REQ-PROJECT.md#prj-02-02) 未知归属 | 异常 | 已确认部分路径 | 已有实测 | Core | [区分归属缺失与已确认空值](../../crates/macaron-adapters/src/provider/capture.rs) | [TEST-05](#test-05) | [未知归属](evidence/PRJ-02-VERIFICATION.md#evidence-prj-02-02) | — |

## PRJ-03

**唯一的会话归属** · [PRJ-03](../10-requirements/REQ-PROJECT.md#req-prj-03)

[设计依据](../30-designs/SYNC-DESIGN.md#43-会话跨项目移动) · **补证重点**　两项目成员表和会话历史分开核验，移动期间中断后不能只更新一侧。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="prj-03-01"></a>[PRJ-03-01](../10-requirements/REQ-PROJECT.md#prj-03-01) 移动唯一归属 | 正常 | 已实现 | 已有实测 | Core | [同批提交两侧成员表](../../crates/macaron-runtime/src/backup/formal/batch.rs) | [TEST-24](#test-24) | [移动唯一归属](evidence/PRJ-03-VERIFICATION.md#evidence-prj-03-01) | — |
| <a id="prj-03-02"></a>[PRJ-03-02](../10-requirements/REQ-PROJECT.md#prj-03-02) 移动伴随续写 | 正常 | 已实现 | 已有实测 | CLI | [按旧共同记录核验严格增量](../../crates/macaron-runtime/src/sync/execution/movement.rs)，[在新项目交接](../../crates/macaron-runtime/src/restore/project/movement.rs) | [TEST-24](#test-24)、[TEST-17](READINESS-SYNC.md#test-17) | [双端专项、四组恢复、共享卷交接、退役目标、多根映射、移动后无关发布、多项目来源、同批逐项交接、部分成功后跨版本重试、续聊重试及拒绝改写](evidence/PRJ-03-VERIFICATION.md#evidence-prj-03-02) | 受阻 |
| <a id="prj-03-03"></a>[PRJ-03-03](../10-requirements/REQ-PROJECT.md#prj-03-03) 拦截单侧移动 | 异常 | 已确认部分路径 | 已有实测 | Core | [双侧范围与未决移动检查](../../crates/macaron-runtime/src/backup/formal/batch.rs) | [TEST-24](#test-24) | [拦截单侧移动](evidence/PRJ-03-VERIFICATION.md#evidence-prj-03-03) | — |
| <a id="prj-03-04"></a>[PRJ-03-04](../10-requirements/REQ-PROJECT.md#prj-03-04) 归属分歧 | 异常 | 已实现 | 已有实测 | CLI | [同历史归属决定](../../crates/macaron-runtime/src/sync/execution/ownership.rs)、[交接目标复核](../../crates/macaron-runtime/src/restore/project/movement.rs)和[双侧条件发布](../../crates/macaron-runtime/src/backup/formal/batch.rs) | [TEST-24](#test-24) | [两种选择、暂缓、第三处移动、撤权、双端重开和同步摘要](evidence/PRJ-03-VERIFICATION.md#evidence-prj-03-04)及[真实候选推进和本机续写拒写](evidence/PRJ-03-VERIFICATION.md#ownership-stale) | — |
| <a id="prj-03-05"></a>[PRJ-03-05](../10-requirements/REQ-PROJECT.md#prj-03-05) 移动中断 | 异常 | 已实现 | 已有实测 | Core | [移动批次中断与对账](../../crates/macaron-runtime/src/journal/mod.rs) | [TEST-24](#test-24) | [移动中断](evidence/PRJ-03-VERIFICATION.md#evidence-prj-03-05) | — |

## PRJ-04

**本机组织偏好** · [PRJ-04](../10-requirements/REQ-PROJECT.md#req-prj-04)

[设计依据](../30-designs/SYNC-DESIGN.md#2-计算输入) · **补证重点**　四种开关组合重启后按字段分别判定，单端持久化不能代替对端写回。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="prj-04-01"></a>[PRJ-04-01](../10-requirements/REQ-PROJECT.md#prj-04-01) 同步置顶 | 正常 | 已实现 | 已有实测 | RPC | [独立置顶开关与宿主写回](../../crates/macaron-runtime/src/sync/execution/organization.rs) | [TEST-25](#test-25) | [同步置顶](evidence/PRJ-04-VERIFICATION.md#evidence-prj-04-01) | — |
| <a id="prj-04-02"></a>[PRJ-04-02](../10-requirements/REQ-PROJECT.md#prj-04-02) 同步分组 | 正常 | 已实现 | 已有实测 | RPC | [获准成员按分组名同步](../../crates/macaron-runtime/src/sync/execution/organization.rs) | [TEST-25](#test-25) | [同步分组](evidence/PRJ-04-VERIFICATION.md#evidence-prj-04-02) | — |
| <a id="prj-04-03"></a>[PRJ-04-03](../10-requirements/REQ-PROJECT.md#prj-04-03) 保持关闭项 | 异常 | 已实现 | 已有实测 | RPC | [关闭项不参与比较，重开复核](../../crates/macaron-runtime/src/sync/execution/organization.rs) | [TEST-25](#test-25) | [保持关闭项](evidence/PRJ-04-VERIFICATION.md#evidence-prj-04-03) | — |

## 取证场景

- <a id="test-05"></a>**TEST-05 无归属会话的默认项目**（宿主）　先存单项目再全量，换机为 Default 指定目录，实际工具写入后往返。另造归属读取失败。
- <a id="test-24"></a>**TEST-24 跨项目移动的范围限制**（受控）　移动前保存旧快照，仅选移出、仅选移入、两端均选后让对端重试。对照归属冲突与并发续写。
- <a id="test-25"></a>**TEST-25 会话组织及运行环境隔离**（宿主，P1）　改标题、归档及解档时对端追加，再造同字段双改。置顶和分组四种组合交换方向并重启。

## 项目版本样本

10 时全存 A、B、C，11 时只存 A，12 时只存 B，13 时只存 A 的会话 a。分别读取四个快照、最新视图和其他设备的比较结果，核对每个成员的实际来源时间。无变化重试后再读一次。

## 复测条件与适用需求

以下条件用于复测，按所列需求分别核对结果。

- 按[项目版本样本](#项目版本样本)依次保存全部、A、B、A 的单条会话，再无变化重试 → [PRJ-01-01](READINESS-PROJECT.md#prj-01-01)、[BKP-01-03](READINESS-BACKUP.md#bkp-01-03) · TEST-06
- 分别恢复全部、A、A 的指定会话，另测其他设备 Sync 和最新历史浏览 → [PRJ-01-01](READINESS-PROJECT.md#prj-01-01) · TEST-06
- A 本机移除 P，分别测试会话仍在、归属未知和一起消失，再执行 Backup 与 Sync，B 随后同步。另测过滤、失联和读取失败 → [PRJ-01-03](READINESS-PROJECT.md#prj-01-03) · TEST-24
- A 移除 P，B 仍保留 P。分别执行全量 Sync、固定只选 Q 的重复 Sync 和指定快照恢复，另测同名项目 → [PRJ-01-02](READINESS-PROJECT.md#prj-01-02) · TEST-24
- 无归属、普通同名项目和扫描失败同时存在，执行全量及指定项目 Backup。另测 projectId 为 null、项目筛选为零、归属冲突和权限不足 → [PRJ-02-01](READINESS-PROJECT.md#prj-02-01)、[PRJ-02-02](READINESS-PROJECT.md#prj-02-02) · TEST-05
- 新设备全量恢复或同步，再按 Default 查询并单选会话 → [PRJ-02-01](READINESS-PROJECT.md#prj-02-01)、[BND-01-01](READINESS-BINDING.md#bnd-01-01) · TEST-05
- 指定其他项目或归档 Default，再以默认范围和显式纳入归档两种方式恢复 → [SEL-01-02](READINESS-SELECTION.md#sel-01-02) · TEST-05、TEST-26
- T 从 A 移到 B，同时选择两项目，分别测试 Backup、Restore、Sync 和重试 → [PRJ-03-01](READINESS-PROJECT.md#prj-03-01)、[PRJ-03-05](READINESS-PROJECT.md#prj-03-05) · TEST-24
- 仅选择 A，另有无关会话更新 → [PRJ-03-03](READINESS-PROJECT.md#prj-03-03) · TEST-24
- 仅选择 B，设备上一版 A 仍含 T → [PRJ-03-03](READINESS-PROJECT.md#prj-03-03) · TEST-24
- 两端分别从 A 移到 B 和 C，历史相同。分别选择两种归属，暂缓、第三处移动和撤权后核对拒写，重开双方核对唯一成员、原文与删除记录 → [PRJ-03-04](READINESS-PROJECT.md#prj-03-04) · TEST-17、TEST-24
- 一端将 T 从 A 移到 B，另一端仅续写，范围完整 → [PRJ-03-02](READINESS-PROJECT.md#prj-03-02) · TEST-17、TEST-24
- 测试置顶和分组四种开关组合，再重新开启 → [PRJ-04-01](READINESS-PROJECT.md#prj-04-01)、[PRJ-04-02](READINESS-PROJECT.md#prj-04-02)、[PRJ-04-03](READINESS-PROJECT.md#prj-04-03) · TEST-25
