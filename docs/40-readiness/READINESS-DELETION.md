# DEL 删除与回收站验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-DELETION.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-DELETION.md#windows-用例)

[DEL-01 生效的删除记录](#del-01) · [DEL-02 重连后的有效版本](#del-02) · [DEL-03 删除冲突决定](#del-03) · [DEL-04 设备独立的保护副本](#del-04) · [DEL-05 保护清理结果](#del-05)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。待补证表示缺少已对齐的分项证据。

## DEL-01

**生效的删除记录** · [DEL-01](../10-requirements/REQ-DELETION.md#req-del-01)

[设计依据](../30-designs/SYNC-DESIGN.md#44-回收站与删除传播) · **补证重点**　严格区分未核实缺失、已确认删除和首次补回。保留原生线程与基线读回。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="del-01-01"></a>[DEL-01-01](../10-requirements/REQ-DELETION.md#del-01-01) 发布逻辑删除 | 正常 | 待实现 | 待补证 | Core | [缺按覆盖版本发布的删除修订](../../crates/macaron-runtime/src/repository/directory.rs) | [TEST-22](#test-22) | 待读回删除修订及其实际覆盖版本 | — |
| <a id="del-01-02"></a>[DEL-01-02](../10-requirements/REQ-DELETION.md#del-01-02) 同步时补回缺项 | 正常 | 已实现 | 已有实测 | Core | [核实同版回流后补回](../../crates/macaron-runtime/src/sync/sources/first.rs) | [TEST-21](READINESS-SYNC.md#test-21) | [同步时补回缺项](evidence/DEL-01-VERIFICATION.md#evidence-del-01-02) | — |
| <a id="del-01-03"></a>[DEL-01-03](../10-requirements/REQ-DELETION.md#del-01-03) 缺失待核实 | 底线 | 已确认部分路径 | 已有实测 | Core | [缺项与决定分开，写入者失控待验](../../crates/macaron-runtime/src/sync/sources/first.rs) | [TEST-21](READINESS-SYNC.md#test-21) | [缺失待核实](evidence/DEL-01-VERIFICATION.md#evidence-del-01-03) | — |
| <a id="del-01-04"></a>[DEL-01-04](../10-requirements/REQ-DELETION.md#del-01-04) 保留原生线程 | 底线 | 待实现 | 待补证 | Core | [尚无已确认逻辑删除的执行路径](../../crates/macaron-runtime/src/sync/sources/first.rs) | [TEST-22](#test-22) | 待在逻辑删除后从原生宿主读回同一线程 | — |
| <a id="del-01-05"></a>[DEL-01-05](../10-requirements/REQ-DELETION.md#del-01-05) 暂缓缺项 | 异常 | 已实现 | 已有实测 | Core | [缺项暂缓及后续重算](../../crates/macaron-runtime/src/sync/sources/first.rs) | [TEST-21](READINESS-SYNC.md#test-21) | [暂缓缺项](evidence/DEL-01-VERIFICATION.md#evidence-del-01-05) | — |

## DEL-02

**重连后的有效版本** · [DEL-02](../10-requirements/REQ-DELETION.md#req-del-02)

[设计依据](../30-designs/SYNC-DESIGN.md#44-回收站与删除传播) · **补证重点**　按每条删除修订核对前缀、有效后继和离线未改副本，不依据设备时钟选择。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="del-02-01"></a>[DEL-02-01](../10-requirements/REQ-DELETION.md#del-02-01) 保留严格续写 | 正常 | 待实现 | 待补证 | Core | [严格续写未与有效删除覆盖联判](../../crates/macaron-core/src/sync/lineage.rs) | [TEST-23](#test-23) | 待核对删除覆盖外的严格续写仍保留 | — |
| <a id="del-02-02"></a>[DEL-02-02](../10-requirements/REQ-DELETION.md#del-02-02) 未改设备接收删除 | 正常 | 待实现 | 待补证 | Core | [缺保护完成后的逻辑移除](../../crates/macaron-runtime/src/sync/sources/first.rs) | [TEST-22](#test-22) | 待核对未改设备先完成保护再移除 | — |
| <a id="del-02-03"></a>[DEL-02-03](../10-requirements/REQ-DELETION.md#del-02-03) 阻止旧副本再发布 | 底线 | 待实现 | 待补证 | Core | [缺发布前删除覆盖检查](../../crates/macaron-runtime/src/backup/formal.rs) | [TEST-23](#test-23) | 待用离线旧副本重连，检查发布引用未复活 | — |
| <a id="del-02-04"></a>[DEL-02-04](../10-requirements/REQ-DELETION.md#del-02-04) 多次删除 | 异常 | 待实现 | 待补证 | Core | [缺逐修订核对后继资格](../../crates/macaron-core/src/sync/lineage.rs) | [TEST-23](#test-23) | 待按多次删除各自覆盖范围比对后继资格 | — |

## DEL-03

**删除冲突决定** · [DEL-03](../10-requirements/REQ-DELETION.md#req-del-03)

[设计依据](../30-designs/SYNC-DESIGN.md#44-回收站与删除传播) · **补证重点**　同一分歧分别验证保留、删除和暂缓，读回被覆盖版本及双方原状态。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="del-03-01"></a>[DEL-03-01](../10-requirements/REQ-DELETION.md#del-03-01) 应用冲突决定 | 正常 | 待实现 | 待补证 | RPC | [缺保留修改版的删除冲突决定](../../crates/macaron-runtime/src/sync/sources/first.rs) | [TEST-22](#test-22) | 待核对保留修改版决定与实际发布版本 | — |
| <a id="del-03-02"></a>[DEL-03-02](../10-requirements/REQ-DELETION.md#del-03-02) 冲突中选择删除 | 正常 | 待实现 | 待补证 | RPC | [缺针对新版本的删除修订](../../crates/macaron-runtime/src/repository/directory.rs) | [TEST-22](#test-22) | 待核对选择删除后新修订覆盖修改版 | — |
| <a id="del-03-03"></a>[DEL-03-03](../10-requirements/REQ-DELETION.md#del-03-03) 暂停不明分歧 | 异常 | 待实现 | 待补证 | RPC | [缺删除与非追加修改的联合判定](../../crates/macaron-core/src/sync/lineage.rs) | [TEST-22](#test-22) | 待核对无法判明追加时两端均停止改写 | — |

## DEL-04

**设备独立的保护副本** · [DEL-04](../10-requirements/REQ-DELETION.md#req-del-04)

[设计依据](../30-designs/SYNC-DESIGN.md#44-回收站与删除传播) · **补证重点**　分别核对各设备首次成功发布时间、保护依赖、失败保留和重试不续期。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="del-04-01"></a>[DEL-04-01](../10-requirements/REQ-DELETION.md#del-04-01) 独立计期 | 正常 | 待实现 | 待补证 | Core | [缺逐设备首次保护时间](../../crates/macaron-runtime/src/repository/publication.rs) | [TEST-22](#test-22) | 待错开两台设备首次保护时间并分别读回 | — |
| <a id="del-04-02"></a>[DEL-04-02](../10-requirements/REQ-DELETION.md#del-04-02) 保护失败 | 底线 | 待实现 | 待补证 | Core | [缺保护引用与移除前置检查](../../crates/macaron-runtime/src/repository/directory.rs) | [TEST-22](#test-22) | 待注入保护失败并核对本机项仍在 | — |
| <a id="del-04-03"></a>[DEL-04-03](../10-requirements/REQ-DELETION.md#del-04-03) 禁止重复计期 | 异常 | 待实现 | 待补证 | Core | [已有批次对账，缺保护起点复用](../../crates/macaron-runtime/src/journal/mod.rs) | [TEST-23](#test-23) | 待重复接收同一删除并比对首次保护时间 | — |

## DEL-05

**保护清理结果** · [DEL-05](../10-requirements/REQ-DELETION.md#req-del-05)

[设计依据](../30-designs/SYNC-DESIGN.md#44-回收站与删除传播) · **补证重点**　区分保护引用、历史引用与删除修订，比较到期前后及失败保存后的状态。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="del-05-01"></a>[DEL-05-01](../10-requirements/REQ-DELETION.md#del-05-01) 到期解除保护 | 正常 | 待实现 | 待补证 | Core | [缺随有效保存解除到期保护](../../crates/macaron-runtime/src/backup/formal.rs) | [TEST-23](#test-23) | 待跨到期边界核对有效保存后的保护引用 | — |
| <a id="del-05-02"></a>[DEL-05-02](../10-requirements/REQ-DELETION.md#del-05-02) 保留历史查阅 | 正常 | 待实现 | 待补证 | Core | [可读普通旧版，缺已删除版本场景](../../crates/macaron-runtime/src/repository/published.rs) | [TEST-22](#test-22) | 待从获准历史读回已删版本，普通版本不计入 | — |
| <a id="del-05-03"></a>[DEL-05-03](../10-requirements/REQ-DELETION.md#del-05-03) 禁止提前清理 | 异常 | 待实现 | 待补证 | Core | [缺保护期限与未决依赖核验](../../crates/macaron-runtime/src/repository/directory.rs) | [TEST-23](#test-23) | 待分别核对未到期与仍有依赖时均不清理 | — |
| <a id="del-05-04"></a>[DEL-05-04](../10-requirements/REQ-DELETION.md#del-05-04) 保护到期不撤销删除 | 底线 | 待实现 | 待补证 | Core | [缺独立保留的删除修订和保护引用](../../crates/macaron-runtime/src/repository/directory.rs) | [TEST-23](#test-23) | 待清理保护后独立读回删除覆盖并拒绝旧版 | — |

## 取证场景

- <a id="test-22"></a>**TEST-22 删除传播与旧快照保护**（受控）　双向对照删除与非追加改写，缺少祖先、祖先不覆盖或仅有本机基线时单列。独立包离线恢复后接回原库，再验后继两次删除。
- <a id="test-23"></a>**TEST-23 离线等价删除收敛**（受控）　两端错开两天独立删除同版，交叉两轮后重启。分别在第 30、32 天无变化重试和保存无关变化，另测中间有修改。

## 复测条件与适用需求

以下条件用于复测，按所列需求分别核对结果。

- 仅在 Desktop 删除已同步线程，随后非交互同步；另显式确认逻辑删除 → [DEL-01-01](READINESS-DELETION.md#del-01-01)、[DEL-01-03](READINESS-DELETION.md#del-01-03)、[DEL-01-04](READINESS-DELETION.md#del-01-04) · TEST-22
- 模拟过滤、移动、归档、扫描失败、失效绑定、回收站保护失败或旧版本不可恢复 → [DEL-01-03](READINESS-DELETION.md#del-01-03) · TEST-22
- 分别模拟手动移除、过滤与环境重建 → [DEL-01-03](READINESS-DELETION.md#del-01-03) · TEST-15、TEST-21、TEST-22
- 接续 SYN-01-03 首次 Sync，分别选择三项并测试无人值守和保护失败 → [DEL-01-02](READINESS-DELETION.md#del-01-02)、[DEL-01-05](READINESS-DELETION.md#del-01-05) · TEST-21
- A、B 已同步 a@v1。A 删除后从未改的 B 同步 → [DEL-01-01](READINESS-DELETION.md#del-01-01) · TEST-15、TEST-21、TEST-22
- B 主动同步 A 已发布的删除，本机仍为共同版本 v1 → [DEL-01-01](READINESS-DELETION.md#del-01-01)、[DEL-02-02](READINESS-DELETION.md#del-02-02) · TEST-15、TEST-21、TEST-22
- 双方已删除，或离线设备在回收站到期后重连 → [DEL-02-02](READINESS-DELETION.md#del-02-02) · TEST-22
- A 删除 T1，B 离线严格续写为 T2，B 同步后 A 再同步、全新 C 首次同步、B 重试，随后删除 T2 → [DEL-02-01](READINESS-DELETION.md#del-02-01)、[DEL-02-04](READINESS-DELETION.md#del-02-04) · TEST-22
- A 删除，B 离线期间分别保持原样或续写。另测只归档 → [DEL-02-01](READINESS-DELETION.md#del-02-01)、[DEL-02-03](READINESS-DELETION.md#del-02-03) · TEST-18、TEST-20、TEST-22
- A 清理到期引用后，离线的 B 携未改或续写副本上线 → [DEL-02-03](READINESS-DELETION.md#del-02-03)、[DEL-02-02](READINESS-DELETION.md#del-02-02) · TEST-22、TEST-23
- 同一会话在远端追加、改名或归档，分别在扫描时和发布前复核时观察到 → [DEL-03-03](READINESS-DELETION.md#del-03-03) · TEST-22
- 删除与非追加改写冲突，分别保留修改、选择删除及暂缓 → [DEL-03-01](READINESS-DELETION.md#del-03-01)、[DEL-03-02](READINESS-DELETION.md#del-03-02) · TEST-22
- 同一基线模拟已证续写、未续写和不可判断；另测分页跨回退、服务不可用 → [DEL-03-03](READINESS-DELETION.md#del-03-03)、[DEL-02-01](READINESS-DELETION.md#del-02-01) · TEST-22
- A 删除，B 非追加改写共同版本 v1 为 v2，分别测试两个方向 → [DEL-03-03](READINESS-DELETION.md#del-03-03) · TEST-15、TEST-21、TEST-22
- A 持有删除记录，B 有同版本副本。独立初始化、祖先不可读或未覆盖该项且无其他共同证据 → [DEL-03-03](READINESS-DELETION.md#del-03-03) · TEST-15、TEST-21、TEST-22
- 离线移除已同步会话，延后扫描，首次发布失败，再成功发布但丢失响应。另测冲突确认删除 → [DEL-04-01](READINESS-DELETION.md#del-04-01)、[DEL-04-02](READINESS-DELETION.md#del-04-02) · TEST-22、TEST-23
- A、B 分别于第 0、2 天发布同版删除，再交叉同步 → [DEL-04-01](READINESS-DELETION.md#del-04-01)、[DEL-04-03](READINESS-DELETION.md#del-04-03) · TEST-23
- 到期后启动、只读、Restore、保存失败，再分别测试 Backup 和 Sync 保存成功 → [DEL-05-01](READINESS-DELETION.md#del-05-01)、[DEL-05-03](READINESS-DELETION.md#del-05-03) · TEST-22、TEST-23
- 通过 Codex 请求查看或恢复回收站，另用 Restore 指定已删除会话和旧版 → [DEL-05-04](READINESS-DELETION.md#del-05-04)、[DEL-05-02](READINESS-DELETION.md#del-05-02) · TEST-22
