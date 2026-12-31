# SEL 同步范围与来源选择验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-SELECTION.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-SELECTION.md#windows-用例)

[SEL-01 任务项目集合](#sel-01) · [SEL-02 单会话可移植副本](#sel-02) · [SEL-03 已授权来源集合](#sel-03)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。待补证表示缺少已对齐的分项证据。

## SEL-01

**任务项目集合** · [SEL-01](../10-requirements/REQ-SELECTION.md#req-sel-01)

[设计依据](../30-designs/SYNC-DESIGN.md#2-计算输入) · **补证重点**　正式入口核对执行宿主、动态新增项目、固定选择与非法混选的零写入。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="sel-01-01"></a>[SEL-01-01](../10-requirements/REQ-SELECTION.md#sel-01-01) 确认采集边界 | 正常 | 已确认部分路径 | 已有实测 | RPC | [本机候选范围提示](../../crates/macaron-app-server/src/in_process/projects.rs) | [TEST-01](READINESS-ENTRY.md#test-01) | [确认采集边界](evidence/SEL-01-VERIFICATION.md#evidence-sel-01-01) | — |
| <a id="sel-01-02"></a>[SEL-01-02](../10-requirements/REQ-SELECTION.md#sel-01-02) 固定项目集合 | 正常 | 已确认部分路径 | 已有实测 | RPC | [固定项目选择与去重](../../crates/macaron-runtime/src/backup/formal.rs) | [TEST-17](READINESS-SYNC.md#test-17) | [固定项目集合](evidence/SEL-01-VERIFICATION.md#evidence-sel-01-02) | — |
| <a id="sel-01-03"></a>[SEL-01-03](../10-requirements/REQ-SELECTION.md#sel-01-03) 动态全部项目 | 正常 | 已确认部分路径 | 已有实测 | RPC | [任务开始时重新枚举](../../crates/macaron-runtime/src/backup/formal.rs) | [TEST-17](READINESS-SYNC.md#test-17) | [动态全部项目](evidence/SEL-01-VERIFICATION.md#evidence-sel-01-03) | — |
| <a id="sel-01-04"></a>[SEL-01-04](../10-requirements/REQ-SELECTION.md#sel-01-04) 拒绝范围扩大 | 底线 | 已确认部分路径 | 已有实测 | RPC | [空值预检，混选另核对批次入口](../../crates/macaron-cli/src/args.rs) | [TEST-17](READINESS-SYNC.md#test-17) | [拒绝范围扩大](evidence/SEL-01-VERIFICATION.md#evidence-sel-01-04) | — |

## SEL-02

**单会话可移植副本** · [SEL-02](../10-requirements/REQ-SELECTION.md#req-sel-02)

[设计依据](../30-designs/SYNC-DESIGN.md#42-项目版本与设备最新可用状态) · **补证重点**　在独立副本核对继承前缀、资源及未选尾部，分别核验导出与单会话 Sync 拒绝。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="sel-02-01"></a>[SEL-02-01](../10-requirements/REQ-SELECTION.md#sel-02-01) 单会话副本 | 正常 | 已确认部分路径 | 已有实测 | Core | [单会话依赖闭包](../../crates/macaron-runtime/src/restore/single.rs) | [TEST-09](#test-09) | [单会话副本](evidence/SEL-02-VERIFICATION.md#evidence-sel-02-01) | — |
| <a id="sel-02-02"></a>[SEL-02-02](../10-requirements/REQ-SELECTION.md#sel-02-02) 独立导出 | 正常 | 已确认部分路径 | 已有实测 | Core | [导出、读取与独立校验](../../crates/macaron-app-server/src/in_process/portable.rs) | [TEST-09](#test-09) | [独立导出](evidence/SEL-02-VERIFICATION.md#evidence-sel-02-02) | — |
| <a id="sel-02-03"></a>[SEL-02-03](../10-requirements/REQ-SELECTION.md#sel-02-03) 隔离失败 | 异常 | 已确认部分路径 | 已有实测 | Core | [校验依赖范围与完整性](../../crates/macaron-runtime/src/restore/single.rs) | [TEST-09](#test-09) | [隔离失败](evidence/SEL-02-VERIFICATION.md#evidence-sel-02-03) | — |
| <a id="sel-02-04"></a>[SEL-02-04](../10-requirements/REQ-SELECTION.md#sel-02-04) 拒绝单会话同步 | 异常 | 已确认部分路径 | 已有实测 | Core | [同步参数表拒绝 thread，recover-thread 仅处理缺项](../../crates/macaron-cli/src/args.rs) | [TEST-09](#test-09) | [拒绝单会话同步](evidence/SEL-02-VERIFICATION.md#evidence-sel-02-04) | — |

## SEL-03

**已授权来源集合** · [SEL-03](../10-requirements/REQ-SELECTION.md#req-sel-03)

[设计依据](../30-designs/SYNC-DESIGN.md#2-计算输入) · **补证重点**　从未预置许可开始，记录授权、重启、排除、取消排除、撤销和重新授权后的可见集合，另测旧快照与附件。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="sel-03-01"></a>[SEL-03-01](../10-requirements/REQ-SELECTION.md#sel-03-01) 选择来源 | 正常 | 已确认部分路径 | 已有实测 | RPC | [指定设备与默认集合解析](../../crates/macaron-runtime/src/sync/sources.rs) | [TEST-03](#test-03) | [选择来源](evidence/SEL-03-VERIFICATION.md#evidence-sel-03-01) | — |
| <a id="sel-03-02"></a>[SEL-03-02](../10-requirements/REQ-SELECTION.md#sel-03-02) 排除协调来源 | 正常 | 已确认部分路径 | 已有实测 | RPC | [分开判断阅读与协调资格](../../crates/macaron-runtime/src/sync/sources.rs) | [TEST-03](#test-03) | [排除协调来源](evidence/SEL-03-VERIFICATION.md#evidence-sel-03-02) | — |
| <a id="sel-03-03"></a>[SEL-03-03](../10-requirements/REQ-SELECTION.md#sel-03-03) 临时读取 | 正常 | 已确认部分路径 | 已有实测 | RPC | [只读副本路径，跨数据集待验](../../crates/macaron-runtime/src/restore/replica.rs) | [TEST-37](#test-37) | [临时读取](evidence/SEL-03-VERIFICATION.md#evidence-sel-03-03) | — |
| <a id="sel-03-04"></a>[SEL-03-04](../10-requirements/REQ-SELECTION.md#sel-03-04) 指定已发布快照 | 正常 | 已确认部分路径 | 已有实测 | RPC | [按快照限定来源与覆盖](../../crates/macaron-runtime/src/restore/project/discovery.rs) | [TEST-37](#test-37) | [指定已发布快照](evidence/SEL-03-VERIFICATION.md#evidence-sel-03-04) | — |
| <a id="sel-03-05"></a>[SEL-03-05](../10-requirements/REQ-SELECTION.md#sel-03-05) 撤销来源 | 正常 | 已确认部分路径 | 已有实测 | RPC | [撤权与许可代次更新](../../crates/macaron-runtime/src/sync/sources.rs) | [TEST-03](#test-03) | [撤销来源](evidence/SEL-03-VERIFICATION.md#evidence-sel-03-05) | — |
| <a id="sel-03-06"></a>[SEL-03-06](../10-requirements/REQ-SELECTION.md#sel-03-06) 首次授权来源 | 正常 | 已确认部分路径 | 已有实测 | RPC | [设备授权确认与持久化](../../crates/macaron-runtime/src/sync/sources.rs) | [TEST-03](#test-03) | [首次授权来源](evidence/SEL-03-VERIFICATION.md#evidence-sel-03-06) | — |
| <a id="sel-03-07"></a>[SEL-03-07](../10-requirements/REQ-SELECTION.md#sel-03-07) 取消排除 | 正常 | 已确认部分路径 | 已有实测 | RPC | [恢复协调资格后重新枚举](../../crates/macaron-runtime/src/sync/sources.rs) | [TEST-03](#test-03) | [取消排除](evidence/SEL-03-VERIFICATION.md#evidence-sel-03-07) | — |
| <a id="sel-03-08"></a>[SEL-03-08](../10-requirements/REQ-SELECTION.md#sel-03-08) 重新授权 | 正常 | 已实现 | 已有实测 | RPC | [重授后复核项目和来源](../../crates/macaron-runtime/src/query/offline/mod.rs) | [TEST-03](#test-03) | [重新授权](evidence/SEL-03-VERIFICATION.md#evidence-sel-03-08) | — |
| <a id="sel-03-09"></a>[SEL-03-09](../10-requirements/REQ-SELECTION.md#sel-03-09) 拒绝非法来源 | 异常 | 已确认部分路径 | 已有实测 | RPC | [校验指定集合，拒绝无效设备](../../crates/macaron-runtime/src/sync/sources.rs) | [TEST-03](#test-03) | [拒绝非法来源](evidence/SEL-03-VERIFICATION.md#evidence-sel-03-09) | — |
| <a id="sel-03-10"></a>[SEL-03-10](../10-requirements/REQ-SELECTION.md#sel-03-10) 来源不可达 | 异常 | 已确认部分路径 | 已有实测 | RPC | [区分来源读取失败与空分支](../../crates/macaron-runtime/src/sync/sources.rs) | [TEST-03](#test-03) | [来源不可达](evidence/SEL-03-VERIFICATION.md#evidence-sel-03-10) | — |
| <a id="sel-03-11"></a>[SEL-03-11](../10-requirements/REQ-SELECTION.md#sel-03-11) 新设备准入 | 底线 | 已确认部分路径 | 已有实测 | RPC | [未获批设备不在默认参与集合](../../crates/macaron-runtime/src/sync/sources.rs) | [TEST-03](#test-03) | [新设备准入](evidence/SEL-03-VERIFICATION.md#evidence-sel-03-11) | — |
| <a id="sel-03-12"></a>[SEL-03-12](../10-requirements/REQ-SELECTION.md#sel-03-12) 拦截撤权前引用 | 底线 | 已确认部分路径 | 已有实测 | RPC | [输出前复核版本与来源许可](../../crates/macaron-runtime/src/query/offline/query.rs) | [TEST-27](READINESS-QUERY.md#test-27) | [拦截撤权前引用](evidence/SEL-03-VERIFICATION.md#evidence-sel-03-12) | — |

## 取证场景

- <a id="test-03"></a>**TEST-03 重装后恢复与排除旧来源**（确定性）　同名重装后指定旧快照，首次发布后排除、撤权、重授并重启。分别检查设备与快照访问。
- <a id="test-09"></a>**TEST-09 单会话可移植副本**（受控，P1）　含继承前缀和共享媒体的单会话包，早晚版正反序导入。正式恢复与包导入交换顺序，另测拒权和部分项目。
- <a id="test-37"></a>**TEST-37 切换存储与临时来源**（受控，P1）　同库换地址、临时跨库、取消换源、确认新空库和拒绝未知非空目标。A→B→A 核对同号异历史及旧句柄。

## 复测条件与适用需求

以下条件用于复测，按所列需求分别核对结果。

- 首次选全部，随后新增项目。分别执行 Backup、Restore、Sync 及默认全量自动化 → [SEL-01-03](READINESS-SELECTION.md#sel-01-03) · TEST-17
- 固定选择 A、B 后新增 C，另测单会话操作及重新选择 C。另在选择前对照本机与 Desktop SSH 挂载的同名同路径候选，重试已知 ID → [SEL-01-02](READINESS-SELECTION.md#sel-01-02) · TEST-17
- 全量 P、Q 确认后新增 R，分别自动重试、提交旧答复、指定旧快照和重发无确认命令 → [SEL-01-03](READINESS-SELECTION.md#sel-01-03)、[ENT-03-02](READINESS-ENTRY.md#ent-03-02) · TEST-06、TEST-17
- 三类任务分别测试全部、单选、多选及重复 ID，再测试空数组、有效与无效 ID 混选、all 携带 ID。另测明确指定 SSH 挂载、直接跨主机项目及已知附属持久线程，以普通 Fork 和附件作对照 → [SEL-01-04](READINESS-SELECTION.md#sel-01-04) · TEST-17、TEST-24
- 备份一条含历史继承和共享媒体的会话，再做 Verify、恢复和重复导入 → [SEL-02-01](READINESS-SELECTION.md#sel-02-01)、[SEL-02-03](READINESS-SELECTION.md#sel-02-03) · TEST-09
- 恢复部分项目快照，再请求单会话 Sync → [SEL-02-01](READINESS-SELECTION.md#sel-02-01)、[SEL-02-04](READINESS-SELECTION.md#sel-02-04) · TEST-09
- A 默认 Sync，B、C 已授权，C 已排除，D 新发现 → [SEL-03-01](READINESS-SELECTION.md#sel-03-01) · TEST-03、TEST-17
- A 指定 B、C、B，限项目 P，B、C 均可用 → [SEL-03-01](READINESS-SELECTION.md#sel-03-01) · TEST-17
- Sync 混入未知、本机、未授权、排除或重名来源，另测空数组 → [SEL-03-09](READINESS-SELECTION.md#sel-03-09) · TEST-17
- 默认及固定来源自动化运行期间新增 D，随后显式授权 D → [SEL-03-11](READINESS-SELECTION.md#sel-03-11) · TEST-17
- 分别模拟首次无其他设备、所有来源排除和已选来源读取失败 → [SEL-03-10](READINESS-SELECTION.md#sel-03-10) · TEST-17
- 排除已授权设备，分别按设备和快照读取，再撤销授权 → [SEL-03-02](READINESS-SELECTION.md#sel-03-02)、[SEL-03-04](READINESS-SELECTION.md#sel-03-04)、[SEL-03-09](READINESS-SELECTION.md#sel-03-09)、[SEL-03-05](READINESS-SELECTION.md#sel-03-05)、[SEL-03-12](READINESS-SELECTION.md#sel-03-12) · TEST-03
- 默认数据集 A，临时读取 B，随后取消、失败及成功切换 → [SEL-03-03](READINESS-SELECTION.md#sel-03-03)、[CFG-01-04](READINESS-CONFIGURATION.md#cfg-01-04) · TEST-37
