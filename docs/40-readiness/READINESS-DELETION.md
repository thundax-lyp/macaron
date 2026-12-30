# DEL 删除与回收站验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-DELETION.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-DELETION.md#windows-用例)

[DEL-01 生效的删除记录](#del-01) · [DEL-02 重连后的有效版本](#del-02) · [DEL-03 删除冲突决定](#del-03) · [DEL-04 设备独立的保护副本](#del-04) · [DEL-05 保护清理结果](#del-05)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。[旧样本](#旧样本追溯)只定位原范围，证据栏的旧号指向原记录，须核对适用断言后再判定。待补表示缺少已对齐的分项证据。

## DEL-01

**生效的删除记录** · [DEL-01](../10-requirements/REQ-DELETION.md#req-del-01)

**补证重点**　严格区分未核实缺失、已确认删除和首次补回。保留原生线程与基线读回。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="del-01-01"></a>[DEL-01-01](../10-requirements/REQ-DELETION.md#del-01-01) 发布逻辑删除 | 正常 | 待实现 | 待补证 | Core | [TEST-22](#test-22) | 待补 | — |
| <a id="del-01-02"></a>[DEL-01-02](../10-requirements/REQ-DELETION.md#del-01-02) 同步时补回缺项 | 正常 | 已实现 | 已有实测 | Core | [TEST-21](READINESS-SYNC.md#test-21) | [补回开发验证](evidence/DEL-01-VERIFICATION.md#evidence-del-01-02) · [续写拒绝](evidence/DEL-01-VERIFICATION.md#continued) · [旧 SYN-01-03](evidence/SYN-01-VERIFICATION.md#sample-syn-01-03) | — |
| <a id="del-01-03"></a>[DEL-01-03](../10-requirements/REQ-DELETION.md#del-01-03) 缺失待核实 | 底线 | 待核实 | 待补证 | Core | [TEST-21](READINESS-SYNC.md#test-21) | 待补 | — |
| <a id="del-01-04"></a>[DEL-01-04](../10-requirements/REQ-DELETION.md#del-01-04) 保留原生线程 | 底线 | 待核实 | 待补证 | Core | [TEST-22](#test-22) | 待补 | — |
| <a id="del-01-05"></a>[DEL-01-05](../10-requirements/REQ-DELETION.md#del-01-05) 暂缓缺项 | 异常 | 已实现 | 已有实测 | Core | [TEST-21](READINESS-SYNC.md#test-21) | [逐项暂缓与复核](evidence/DEL-01-VERIFICATION.md#evidence-del-01-05) · [旧确认补证](evidence/DEL-01-VERIFICATION.md#defer-recheck) | — |

**原判定依据**　无删除修订发布和版本保护

## DEL-02

**重连后的有效版本** · [DEL-02](../10-requirements/REQ-DELETION.md#req-del-02)

**补证重点**　按每条删除修订核对前缀、有效后继和离线未改副本，不依据设备时钟选择。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="del-02-01"></a>[DEL-02-01](../10-requirements/REQ-DELETION.md#del-02-01) 保留严格续写 | 正常 | 待核实 | 待补证 | Core | [TEST-23](#test-23) | 待补 | — |
| <a id="del-02-02"></a>[DEL-02-02](../10-requirements/REQ-DELETION.md#del-02-02) 未改设备接收删除 | 正常 | 待核实 | 待补证 | Core | [TEST-22](#test-22) | 待补 | — |
| <a id="del-02-03"></a>[DEL-02-03](../10-requirements/REQ-DELETION.md#del-02-03) 阻止旧副本再发布 | 底线 | 待核实 | 待补证 | Core | [TEST-23](#test-23) | 待补 | — |
| <a id="del-02-04"></a>[DEL-02-04](../10-requirements/REQ-DELETION.md#del-02-04) 多次删除 | 异常 | 待核实 | 待补证 | Core | [TEST-23](#test-23) | 待补 | — |

**原判定依据**　无重连时删除与严格续写的判定

## DEL-03

**删除冲突决定** · [DEL-03](../10-requirements/REQ-DELETION.md#req-del-03)

**补证重点**　同一分歧分别验证保留、删除和暂缓，读回被覆盖版本及双方原状态。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="del-03-01"></a>[DEL-03-01](../10-requirements/REQ-DELETION.md#del-03-01) 应用冲突决定 | 正常 | 待核实 | 待补证 | RPC | [TEST-22](#test-22) | 待补 | — |
| <a id="del-03-02"></a>[DEL-03-02](../10-requirements/REQ-DELETION.md#del-03-02) 冲突中选择删除 | 正常 | 待核实 | 待补证 | RPC | [TEST-22](#test-22) | 待补 | — |
| <a id="del-03-03"></a>[DEL-03-03](../10-requirements/REQ-DELETION.md#del-03-03) 暂停不明分歧 | 异常 | 待核实 | 待补证 | RPC | [TEST-22](#test-22) | 待补 | — |

**原判定依据**　无修改与删除冲突的确认路径

## DEL-04

**设备独立的保护副本** · [DEL-04](../10-requirements/REQ-DELETION.md#req-del-04)

**补证重点**　分别核对各设备首次成功发布时间、保护依赖、失败保留和重试不续期。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="del-04-01"></a>[DEL-04-01](../10-requirements/REQ-DELETION.md#del-04-01) 独立计期 | 正常 | 待核实 | 待补证 | Core | [TEST-22](#test-22) | 待补 | — |
| <a id="del-04-02"></a>[DEL-04-02](../10-requirements/REQ-DELETION.md#del-04-02) 保护失败 | 底线 | 待核实 | 待补证 | Core | [TEST-22](#test-22) | 待补 | — |
| <a id="del-04-03"></a>[DEL-04-03](../10-requirements/REQ-DELETION.md#del-04-03) 禁止重复计期 | 异常 | 待核实 | 待补证 | Core | [TEST-23](#test-23) | 待补 | — |

**原判定依据**　无设备独立保护副本及起算记录

## DEL-05

**保护清理结果** · [DEL-05](../10-requirements/REQ-DELETION.md#req-del-05)

**补证重点**　区分保护引用、历史引用与删除修订，比较到期前后及失败保存后的状态。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="del-05-01"></a>[DEL-05-01](../10-requirements/REQ-DELETION.md#del-05-01) 到期解除保护 | 正常 | 待核实 | 待补证 | Core | [TEST-23](#test-23) | 待补 | — |
| <a id="del-05-02"></a>[DEL-05-02](../10-requirements/REQ-DELETION.md#del-05-02) 保留历史查阅 | 正常 | 待核实 | 待补证 | Core | [TEST-22](#test-22) | 待补 | — |
| <a id="del-05-03"></a>[DEL-05-03](../10-requirements/REQ-DELETION.md#del-05-03) 禁止提前清理 | 异常 | 待核实 | 待补证 | Core | [TEST-23](#test-23) | 待补 | — |
| <a id="del-05-04"></a>[DEL-05-04](../10-requirements/REQ-DELETION.md#del-05-04) 保护到期不撤销删除 | 底线 | 待核实 | 待补证 | Core | [TEST-23](#test-23) | 待补 | — |

**原判定依据**　无保护到期和成功保存后的清理

## 取证场景

- <a id="test-22"></a>**TEST-22 删除传播与旧快照保护**（受控）　双向对照删除与非追加改写，缺少祖先、祖先不覆盖或仅有本机基线时单列。独立包离线恢复后接回原库，再验后继两次删除。
- <a id="test-23"></a>**TEST-23 离线等价删除收敛**（受控）　两端错开两天独立删除同版，交叉两轮后重启。分别在第 30、32 天无变化重试和保存无关变化，另测中间有修改。

## 旧样本追溯

按原始条件查阅历史记录。箭头指向需逐项核实的现行需求，末尾为原流程号。不得凭同号移交结论。

- <a id="old-del-01-01"></a>**DEL-01-01**　仅在 Desktop 删除已同步线程，随后非交互同步；另显式确认逻辑删除 → [DEL-01-01](READINESS-DELETION.md#del-01-01)、[DEL-01-03](READINESS-DELETION.md#del-01-03)、[DEL-01-04](READINESS-DELETION.md#del-01-04) · TEST-22
- <a id="old-del-01-02"></a>**DEL-01-02**　模拟过滤、移动、归档、扫描失败、失效绑定、回收站保护失败或旧版本不可恢复 → [DEL-01-03](READINESS-DELETION.md#del-01-03) · TEST-22
- <a id="old-del-01-03"></a>**DEL-01-03**　分别模拟手动移除、过滤与环境重建 → [DEL-01-03](READINESS-DELETION.md#del-01-03) · TEST-15、TEST-21、TEST-22
- <a id="old-del-01-04"></a>**DEL-01-04**　接续 SYN-01-03 首次 Sync，分别选择三项并测试无人值守和保护失败 → [DEL-01-02](READINESS-DELETION.md#del-01-02)、[DEL-01-05](READINESS-DELETION.md#del-01-05) · TEST-21
- <a id="old-del-01-05"></a>**DEL-01-05**　A、B 已同步 a@v1。A 删除后从未改的 B 同步 → [DEL-01-01](READINESS-DELETION.md#del-01-01) · TEST-15、TEST-21、TEST-22
- <a id="old-del-01-06"></a>**DEL-01-06**　B 主动同步 A 已发布的删除，本机仍为共同版本 v1 → [DEL-01-01](READINESS-DELETION.md#del-01-01)、[DEL-02-02](READINESS-DELETION.md#del-02-02) · TEST-15、TEST-21、TEST-22
- <a id="old-del-02-01"></a>**DEL-02-01**　双方已删除，或离线设备在回收站到期后重连 → [DEL-02-02](READINESS-DELETION.md#del-02-02) · TEST-22
- <a id="old-del-02-02"></a>**DEL-02-02**　A 删除 T1，B 离线严格续写为 T2，B 同步后 A 再同步、全新 C 首次同步、B 重试，随后删除 T2 → [DEL-02-01](READINESS-DELETION.md#del-02-01)、[DEL-02-04](READINESS-DELETION.md#del-02-04) · TEST-22
- <a id="old-del-02-03"></a>**DEL-02-03**　A 删除，B 离线期间分别保持原样或续写。另测只归档 → [DEL-02-01](READINESS-DELETION.md#del-02-01)、[DEL-02-03](READINESS-DELETION.md#del-02-03) · TEST-18、TEST-20、TEST-22
- <a id="old-del-02-04"></a>**DEL-02-04**　A 清理到期引用后，离线的 B 携未改或续写副本上线 → [DEL-02-03](READINESS-DELETION.md#del-02-03)、[DEL-02-02](READINESS-DELETION.md#del-02-02) · TEST-22、TEST-23
- <a id="old-del-03-01"></a>**DEL-03-01**　同一会话在远端追加、改名或归档，分别在扫描时和发布前复核时观察到 → [DEL-03-03](READINESS-DELETION.md#del-03-03) · TEST-22
- <a id="old-del-03-02"></a>**DEL-03-02**　删除与非追加改写冲突，分别保留修改、选择删除及暂缓 → [DEL-03-01](READINESS-DELETION.md#del-03-01)、[DEL-03-02](READINESS-DELETION.md#del-03-02) · TEST-22
- <a id="old-del-03-03"></a>**DEL-03-03**　同一基线模拟已证续写、未续写和不可判断；另测分页跨回退、服务不可用 → [DEL-03-03](READINESS-DELETION.md#del-03-03)、[DEL-02-01](READINESS-DELETION.md#del-02-01) · TEST-22
- <a id="old-del-03-04"></a>**DEL-03-04**　A 删除，B 非追加改写共同版本 v1 为 v2，分别测试两个方向 → [DEL-03-03](READINESS-DELETION.md#del-03-03) · TEST-15、TEST-21、TEST-22
- <a id="old-del-03-05"></a>**DEL-03-05**　A 持有删除记录，B 有同版本副本。独立初始化、祖先不可读或未覆盖该项且无其他共同证据 → [DEL-03-03](READINESS-DELETION.md#del-03-03) · TEST-15、TEST-21、TEST-22
- <a id="old-del-04-01"></a>**DEL-04-01**　离线移除已同步会话，延后扫描，首次发布失败，再成功发布但丢失响应。另测冲突确认删除 → [DEL-04-01](READINESS-DELETION.md#del-04-01)、[DEL-04-02](READINESS-DELETION.md#del-04-02) · TEST-22、TEST-23
- <a id="old-del-04-02"></a>**DEL-04-02**　A、B 分别于第 0、2 天发布同版删除，再交叉同步 → [DEL-04-01](READINESS-DELETION.md#del-04-01)、[DEL-04-03](READINESS-DELETION.md#del-04-03) · TEST-23
- <a id="old-del-05-01"></a>**DEL-05-01**　到期后启动、只读、Restore、保存失败，再分别测试 Backup 和 Sync 保存成功 → [DEL-05-01](READINESS-DELETION.md#del-05-01)、[DEL-05-03](READINESS-DELETION.md#del-05-03) · TEST-22、TEST-23
- <a id="old-del-05-02"></a>**DEL-05-02**　通过 Codex 请求查看或恢复回收站，另用 Restore 指定已删除会话和旧版 → [DEL-05-04](READINESS-DELETION.md#del-05-04)、[DEL-05-02](READINESS-DELETION.md#del-05-02) · TEST-22
