# SYN 双向同步与冲突处理验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-SYNC.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-SYNC.md#windows-用例)

[SYN-01 首次协调基线](#syn-01) · [SYN-02 双方协调结果](#syn-02) · [SYN-03 多来源候选集合](#syn-03) · [SYN-04 主会话与侧边历史](#syn-04)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。待补证表示缺少已对齐的分项证据。

## SYN-01

**首次协调基线** · [SYN-01](../10-requirements/REQ-SYNC.md#req-syn-01)

[初始化调度](../../crates/macaron-app-server/src/in_process/sources.rs)与[本机关系](../../crates/macaron-runtime/src/sync/init.rs)在 macOS、Local、Codex 0.180.0 隔离环境完成 TEST-15 和 TEST-21 的补充检查。四个 `init_` 用例验证双空自动建立关系、重复与预演无写入、新来源暂停、CLI 取消、RPC 手动确认、来源多项目选择与复用、本机缺项变更后旧答复失效和损坏记录拒绝执行。Linux、Windows 与真实跨设备组合待验证。

[设计依据](../30-designs/SYNC-DESIGN.md#41-设备分支与本机基线) · **补证重点**　区分首发、空机接收和已有工作汇合。验证本机分支与共同版本，单方发布不能证明另一端接收。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="syn-01-01"></a>[SYN-01-01](../10-requirements/REQ-SYNC.md#syn-01-01) 首次发布 | 正常 | 已确认部分路径 | 已有实测 | Core | [无自身发布时建立初版](../../crates/macaron-runtime/src/sync/execution.rs) | [TEST-15](#test-15) | [首次发布](evidence/SYN-01-VERIFICATION.md#evidence-syn-01-01) | — |
| <a id="syn-01-02"></a>[SYN-01-02](../10-requirements/REQ-SYNC.md#syn-01-02) 首次接收 | 正常 | 已实现 | 已有实测 | Core | [引入并核实共同记录](../../crates/macaron-runtime/src/sync/execution.rs) | [TEST-15](#test-15) | [初始化](evidence/SYN-01-VERIFICATION.md#init-sync) · [首次接收](evidence/SYN-01-VERIFICATION.md#evidence-syn-01-02) | — |
| <a id="syn-01-03"></a>[SYN-01-03](../10-requirements/REQ-SYNC.md#syn-01-03) 单设备更新 | 正常 | 已确认部分路径 | 已有实测 | Core | [从本机选择发布变化，单分支更新待验](../../crates/macaron-runtime/src/backup/formal.rs) | [TEST-15](#test-15) | [单设备更新](evidence/SYN-01-VERIFICATION.md#evidence-syn-01-03) | — |
| <a id="syn-01-04"></a>[SYN-01-04](../10-requirements/REQ-SYNC.md#syn-01-04) 双空同步 | 正常 | 已确认部分路径 | 已有实测 | Core | [空范围无变化返回](../../crates/macaron-runtime/src/sync/execution.rs) | [TEST-15](#test-15) | [初始化](evidence/SYN-01-VERIFICATION.md#init-sync) · [双空同步](evidence/SYN-01-VERIFICATION.md#evidence-syn-01-04) | — |
| <a id="syn-01-05"></a>[SYN-01-05](../10-requirements/REQ-SYNC.md#syn-01-05) 首次汇合 | 正常 | 已实现 | 已有实测 | Core | [双方独立成员的接收与发布](../../crates/macaron-runtime/src/sync/execution.rs) | [TEST-17](#test-17) | [首次汇合](evidence/SYN-01-VERIFICATION.md#evidence-syn-01-05) | — |
| <a id="syn-01-06"></a>[SYN-01-06](../10-requirements/REQ-SYNC.md#syn-01-06) 防止误补回 | 异常 | 已确认部分路径 | 已有实测 | Core | [补回需要核实同版与确认](../../crates/macaron-runtime/src/sync/execution.rs) | [TEST-21](#test-21) | [初始化](evidence/SYN-01-VERIFICATION.md#init-sync) · [防止误补回](evidence/SYN-01-VERIFICATION.md#evidence-syn-01-06) | — |
| <a id="syn-01-07"></a>[SYN-01-07](../10-requirements/REQ-SYNC.md#syn-01-07) 限定写入设备 | 底线 | 已确认部分路径 | 已有实测 | Core | [按本设备选择写入分支，多来源引用不变待验](../../crates/macaron-runtime/src/sync/execution.rs) | [TEST-15](#test-15) | [限定写入设备](evidence/SYN-01-VERIFICATION.md#evidence-syn-01-07) | — |
| <a id="syn-01-08"></a>[SYN-01-08](../10-requirements/REQ-SYNC.md#syn-01-08) 区分发布与接收 | 底线 | 已确认部分路径 | 已有实测 | Core | [来源集合与本机发布结果分列，对端离线时的结果待验](../../crates/macaron-runtime/src/sync/execution.rs) | [TEST-15](#test-15) | [区分发布与接收](evidence/SYN-01-VERIFICATION.md#evidence-syn-01-08) | — |

## SYN-02

**双方协调结果** · [SYN-02](../10-requirements/REQ-SYNC.md#req-syn-02)

[设计依据](../30-designs/SYNC-DESIGN.md#本机基线与操作边界) · **补证重点**　同一项目往返核对最新上下文、独立新增和重试。标题、归档状态、共同版本及条件发布分开核对。

**[TEST-25](READINESS-PROJECT.md#test-25) 交接复验**　在 macOS 和 Linux Local 分别交换方向。后继目标改名读回后、发布前，分别让原会话再次改名、后继目标独立改名，核对最新标题和冲突保留。再分别制造本机、来源改名后共同记录恢复的场景，核对待办、上次同步时间和重试结果。连续归档、解档后读回标题与历史。已有 [macOS 专项](evidence/SYN-02-VERIFICATION.md#title-pending)，仍缺同版双平台验收。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="syn-02-01"></a>[SYN-02-01](../10-requirements/REQ-SYNC.md#syn-02-01) 连续往返 | 正常 | 已确认部分路径 | 已有实测 | 宿主 | [交接后重开与目标复核，真实双机待验](../../crates/macaron-runtime/src/sync/execution/increment.rs) | [TEST-16](#test-16) | [连续往返](evidence/SYN-02-VERIFICATION.md#evidence-syn-02-01) | — |
| <a id="syn-02-02"></a>[SYN-02-02](../10-requirements/REQ-SYNC.md#syn-02-02) 独立新增 | 正常 | 已确认部分路径 | 已有实测 | Core | [独立新增与交接待办](../../crates/macaron-runtime/src/sync/execution.rs) | [TEST-16](#test-16) | [独立新增](evidence/SYN-02-VERIFICATION.md#evidence-syn-02-02) | — |
| <a id="syn-02-03"></a>[SYN-02-03](../10-requirements/REQ-SYNC.md#syn-02-03) 无变化重试 | 正常 | 已确认部分路径 | 已有实测 | Core | [已协调版本重试](../../crates/macaron-runtime/src/sync/execution.rs) | [TEST-16](#test-16) | [无变化重试](evidence/SYN-02-VERIFICATION.md#evidence-syn-02-03) | — |
| <a id="syn-02-04"></a>[SYN-02-04](../10-requirements/REQ-SYNC.md#syn-02-04) 单方增量 | 正常 | 已实现 | 已有实测 | Core | [前缀、追加段和交接目标核验](../../crates/macaron-runtime/src/sync/execution/increment.rs) | [TEST-16](#test-16) | [单方增量](evidence/SYN-02-VERIFICATION.md#evidence-syn-02-04) | — |
| <a id="syn-02-05"></a>[SYN-02-05](../10-requirements/REQ-SYNC.md#syn-02-05) 同步标题 | 正常 | 已实现 | 已有实测 | Core | [单方标题、交接写入依据和待办](../../crates/macaron-runtime/src/sync/execution/metadata.rs) | [TEST-25](READINESS-PROJECT.md#test-25) | [同步标题](evidence/SYN-02-VERIFICATION.md#evidence-syn-02-05) | — |
| <a id="syn-02-06"></a>[SYN-02-06](../10-requirements/REQ-SYNC.md#syn-02-06) 同步会话归档状态 | 正常 | 已实现 | 已有实测 | Core | [归档确认与独立读回](../../crates/macaron-runtime/src/sync/execution.rs) | [TEST-25](READINESS-PROJECT.md#test-25) | [同步会话归档状态](evidence/SYN-02-VERIFICATION.md#evidence-syn-02-06) | — |
| <a id="syn-02-07"></a>[SYN-02-07](../10-requirements/REQ-SYNC.md#syn-02-07) 保住并发发布 | 异常 | 已确认部分路径 | 已有实测 | Core | [按设备独立提交发布引用](../../crates/macaron-runtime/src/repository/publication.rs) | [TEST-34](READINESS-RELIABILITY.md#test-34) | [交错提交后两版共存，完整同步待验](evidence/SYN-02-VERIFICATION.md#evidence-syn-02-07) | — |
| <a id="syn-02-08"></a>[SYN-02-08](../10-requirements/REQ-SYNC.md#syn-02-08) 拒绝过期写入 | 底线 | 已确认部分路径 | 已有实测 | Core | [原批次核实，过期写入另核对存储条件](../../crates/macaron-runtime/src/journal/mod.rs) | [TEST-34](READINESS-RELIABILITY.md#test-34) | [拒绝过期写入](evidence/SYN-02-VERIFICATION.md#evidence-syn-02-08) | — |
| <a id="syn-02-09"></a>[SYN-02-09](../10-requirements/REQ-SYNC.md#syn-02-09) 来源并发更新 | 异常 | 部分实现 | 待补证 | Core | [比对已观察版本，未接删除与未见续写的保护](../../crates/macaron-runtime/src/sync/execution.rs) | [TEST-34](READINESS-RELIABILITY.md#test-34) | 待错开时钟核对下次仍发现未见续写，且原删除不覆盖该续写 | — |
| <a id="syn-02-10"></a>[SYN-02-10](../10-requirements/REQ-SYNC.md#syn-02-10) 前缀改写 | 异常 | 已确认部分路径 | 已有实测 | Core | [校验前缀后才认定追加](../../crates/macaron-runtime/src/sync/execution/increment.rs) | [TEST-18](#test-18) | [前缀改写](evidence/SYN-02-VERIFICATION.md#evidence-syn-02-10) | — |
| <a id="syn-02-11"></a>[SYN-02-11](../10-requirements/REQ-SYNC.md#syn-02-11) 缺少共同依据 | 底线 | 已确认部分路径 | 已有实测 | Core | [判定共同依据与暂停条件](../../crates/macaron-core/src/sync/lineage.rs) | [TEST-18](#test-18) | [缺少共同依据](evidence/SYN-02-VERIFICATION.md#evidence-syn-02-11) | — |
| <a id="syn-02-12"></a>[SYN-02-12](../10-requirements/REQ-SYNC.md#syn-02-12) 遮盖碰撞 | 异常 | 已确认部分路径 | 已有实测 | Core | [按原始内容计算业务比较值](../../crates/macaron-core/src/protection/comparison.rs) | [TEST-07](READINESS-SECURITY.md#test-07) | [遮盖碰撞](evidence/SYN-02-VERIFICATION.md#evidence-syn-02-12) | — |
| <a id="syn-02-13"></a>[SYN-02-13](../10-requirements/REQ-SYNC.md#syn-02-13) 来源已变化 | 底线 | 部分实现 | 已有实测 | Core | [会复查分支与来源许可，未接删除前重算](../../crates/macaron-runtime/src/sync/execution.rs) | [TEST-34](READINESS-RELIABILITY.md#test-34) | [来源更新使确认失效，删除前重算未接入](evidence/SYN-02-VERIFICATION.md#evidence-syn-02-13) | — |
| <a id="syn-02-14"></a>[SYN-02-14](../10-requirements/REQ-SYNC.md#syn-02-14) 同字段分歧 | 异常 | 已实现 | 已有实测 | CLI | [逐项复核标题候选，只改本机目标，待决时可独立确认续写发布](../../crates/macaron-runtime/src/sync/execution/metadata.rs) | [TEST-25](READINESS-PROJECT.md#test-25) | [同字段分歧](evidence/SYN-02-VERIFICATION.md#evidence-syn-02-14) | — |

## SYN-03

**多来源候选集合** · [SYN-03](../10-requirements/REQ-SYNC.md#req-syn-03)

[设计依据](../30-designs/SYNC-DESIGN.md#restore-和-sync-共用全量-merge) · **补证重点**　以不同来源顺序对照候选及来源集合。正式 CLI 选主后独立读回，RPC 只验预览和拒绝提交。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="syn-03-01"></a>[SYN-03-01](../10-requirements/REQ-SYNC.md#syn-03-01) 合并同版候选 | 正常 | 已实现 | 已有实测 | CLI | [Local 保留本机和单来源恢复，多来源同版仅接收一次](../../crates/macaron-runtime/src/sync/sources/candidates.rs) | [TEST-20](#test-20) | [合并同版候选](evidence/SYN-03-VERIFICATION.md#evidence-syn-03-01) | — |
| <a id="syn-03-02"></a>[SYN-03-02](../10-requirements/REQ-SYNC.md#syn-03-02) 首次选主 | 正常 | 已实现 | 已有实测 | CLI | [Local 空目标按会话决定，暂缓不阻断独立项，独立换版后复核原目标，登记前换版须重新确认，私有范围记录截断可重试，Sync 多项答复无效时不补记，未知结果暂停，复核预览、映射及完整来源分页](../../crates/macaron-runtime/src/sync/sources/candidates/choice.rs) | [TEST-20](#test-20) | [首次选主及多会话读回](evidence/SYN-03-VERIFICATION.md#independent-primary) | — |
| <a id="syn-03-03"></a>[SYN-03-03](../10-requirements/REQ-SYNC.md#syn-03-03) 多来源集合 | 正常 | 已确认部分路径 | 已有实测 | RPC | [按获准分支汇总预览](../../crates/macaron-runtime/src/sync/sources/candidates.rs) | [TEST-17](#test-17) | [多来源集合](evidence/SYN-03-VERIFICATION.md#evidence-syn-03-03) | — |
| <a id="syn-03-04"></a>[SYN-03-04](../10-requirements/REQ-SYNC.md#syn-03-04) 候选来源追溯 | 正常 | 已确认部分路径 | 已有实测 | RPC | [候选版本与来源集合](../../crates/macaron-runtime/src/sync/sources/candidates.rs) | [TEST-20](#test-20) | [候选来源追溯](evidence/SYN-03-VERIFICATION.md#evidence-syn-03-04) | — |
| <a id="syn-03-05"></a>[SYN-03-05](../10-requirements/REQ-SYNC.md#syn-03-05) 防止顺序代选 | 异常 | 部分实现 | 已有实测 | RPC | [反序预览不代选，完整顺序对照待验](../../crates/macaron-runtime/src/sync/sources/candidates.rs) | [TEST-20](#test-20) | [防止顺序代选](evidence/SYN-03-VERIFICATION.md#evidence-syn-03-05) | — |

## SYN-04

**主会话与侧边历史** · [SYN-04](../10-requirements/REQ-SYNC.md#req-syn-04)

[设计依据](../30-designs/SYNC-DESIGN.md#restore-和-sync-共用全量-merge) · **补证重点**　断开原来源后分别读取侧支与主线，核对本设备实际发布版本和侧支依赖，补齐 Linux 与跨机验证。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="syn-04-01"></a>[SYN-04-01](../10-requirements/REQ-SYNC.md#syn-04-01) 侧边查阅 | 正常 | 已确认部分路径 | 已有实测 | Codex | [本机侧支复核与读取](../../crates/macaron-runtime/src/restore/succession/side.rs) | [TEST-18](#test-18) | [侧边查阅](evidence/SYN-04-VERIFICATION.md#evidence-syn-04-01) | — |
| <a id="syn-04-02"></a>[SYN-04-02](../10-requirements/REQ-SYNC.md#syn-04-02) 侧边更新 | 正常 | 已确认部分路径 | 已有实测 | Codex | [区分历史关系与后续版本](../../crates/macaron-runtime/src/restore/succession.rs) | [TEST-19](#test-19) | [侧边更新](evidence/SYN-04-VERIFICATION.md#evidence-syn-04-02) | — |
| <a id="syn-04-03"></a>[SYN-04-03](../10-requirements/REQ-SYNC.md#syn-04-03) 侧支复用 | 正常 | 已确认部分路径 | 已有实测 | Codex | [侧支槽位与重试复用](../../crates/macaron-runtime/src/restore/succession.rs) | [TEST-19](#test-19) | [侧支复用](evidence/SYN-04-VERIFICATION.md#evidence-syn-04-03) | — |
| <a id="syn-04-04"></a>[SYN-04-04](../10-requirements/REQ-SYNC.md#syn-04-04) 自身分支保留侧支 | 正常 | 已实现 | 已有实测 | Core | [正式发布](../../crates/macaron-runtime/src/sync/execution/transfer.rs)与[独立读回](../../crates/macaron-runtime/src/repository/published.rs) | [TEST-19](#test-19) | [侧支风险确认、取消、断源、撤权、损坏、侧支依赖校验、附件授权、重试及发布后原线程续写](evidence/SYN-04-VERIFICATION.md#evidence-syn-04-04) | — |
| <a id="syn-04-05"></a>[SYN-04-05](../10-requirements/REQ-SYNC.md#syn-04-05) 保住本机主线 | 底线 | 已确认部分路径 | 已有实测 | Codex | [核对本机主会话与分叉](../../crates/macaron-runtime/src/restore/succession/side.rs) | [TEST-18](#test-18) | [保住本机主线](evidence/SYN-04-VERIFICATION.md#evidence-syn-04-05) | — |
| <a id="syn-04-06"></a>[SYN-04-06](../10-requirements/REQ-SYNC.md#syn-04-06) 侧支保存失败 | 底线 | 已确认部分路径 | 已有实测 | Core | [侧支保存与读回，失败时协调基线待验](../../crates/macaron-runtime/src/restore/succession.rs) | [TEST-19](#test-19) | [侧支保存失败](evidence/SYN-04-VERIFICATION.md#evidence-syn-04-06) | — |

## 取证场景

- <a id="test-15"></a>**TEST-15 首次同步与空仓库**（确定性）　先验证 [Init 与 Sync 分离](../../crates/macaron/tests/sync/initial.rs)，检查预演、自动初始化、手动确认和取消、损坏记录、来源变化及跨通道答复。记录空库双空、首次发布、空机接收和单端追加后的各端引用，重启与无变化重试。共享挂载另验条件写。
- <a id="test-16"></a>**TEST-16 跨设备续聊验收样例**（宿主）　同一共享挂载完成双机往返，另以备份恢复起步，第三端只恢复。逐跳核实目标发现、工具落点和随机串。
- <a id="test-17"></a>**TEST-17 多设备多项目正常汇总**（确定性，P0）　三源项目集合分别为 P/Q、Q/R、S，空目标分别恢复和同步，限源、限项目、倒序重试。另验两端已有独立会话的并集。
- <a id="test-18"></a>**TEST-18 已有会话自动收纳多个分叉**（受控）　已有主线同时引入两个分叉，离线查阅后重启倒序重试，再单独阻断必要附件。
- <a id="test-19"></a>**TEST-19 侧边会话续写与去重**（受控）　[SYN-04-04](#syn-04-04) 先正式发布已收纳的侧支，断开来源引用与接收归档后独立核对本机版本，撤权或损坏时核对未发布，重试不增副本。两端交叉两轮，第三端接收同一分叉的多个来源。侧支再续写，重试后对照单路前缀与多路分叉。
- <a id="test-20"></a>**TEST-20 空白设备首次引入分叉**（受控）　空目标先暂缓再非交互重试，CLI 选择后重启倒序重试。RPC 仅预览，另测只提供同版两份。
- <a id="test-21"></a>**TEST-21 首次同步前的本机缺失**（受控）　仅有备份依据的本机缺失，先默认恢复，再分别确认删除、补回、暂缓。另测非交互、保护失败与确认前来源续写。

## 同步对照样本

离线预置新增、修改、缺失和未变各一条。先过滤缺失项，再恢复完整枚举，最后单独确认逻辑删除。比较每一步的观察、实际引用和本机基线。首次汇合见 [FLOW-07](../10-requirements/ACCEPTANCE.md#flow-07-多设备日常同步)，删除方向与后继见[删除分册](READINESS-DELETION.md#取证场景)。

## 复测条件与适用需求

以下条件用于复测，按所列需求分别核对结果。

- 按[需求 §4.2](../10-requirements/REQUIREMENTS.md#42-首次与单设备-sync)五种组合分别执行首次或单设备 Sync → [SYN-01-01](READINESS-SYNC.md#syn-01-01)、[SYN-01-02](READINESS-SYNC.md#syn-01-02)、[SYN-01-04](READINESS-SYNC.md#syn-01-04)、[SYN-01-03](READINESS-SYNC.md#syn-01-03)、[SYN-01-07](READINESS-SYNC.md#syn-01-07)、[SYN-01-08](READINESS-SYNC.md#syn-01-08) · TEST-15
- 单设备首次同步后仅在 Desktop 移除线程，再确认删除逻辑版本 → [SYN-01-06](READINESS-SYNC.md#syn-01-06)、[DEL-01-01](READINESS-DELETION.md#del-01-01) · TEST-15
- A 保存 a、b、c 后删除 a，B 从该版本新增 d 并备份，A 默认引入 B 的快照 → [SYN-01-06](READINESS-SYNC.md#syn-01-06)、[DEL-01-02](READINESS-DELETION.md#del-01-02) · TEST-21
- 断网比较本机基线与当前会话，按 [同步对照样本](#同步对照样本) 执行 → [MNT-02-01](READINESS-MAINTENANCE.md#mnt-02-01)、[MNT-02-07](READINESS-MAINTENANCE.md#mnt-02-07) · TEST-15、TEST-21、TEST-22
- A、B 从同一版本续写，B 用旧版本发布 → [SYN-02-01](READINESS-SYNC.md#syn-02-01)、[SYN-02-04](READINESS-SYNC.md#syn-02-04)、[SYN-04-01](READINESS-SYNC.md#syn-04-01) · TEST-18、TEST-19、TEST-20、TEST-22
- 改变两端时钟，分别模拟本设备引用过期、已观察到来源变化、最后复核后来源独立发布 → [SYN-02-08](READINESS-SYNC.md#syn-02-08)、[SYN-02-09](READINESS-SYNC.md#syn-02-09)、[SYN-02-13](READINESS-SYNC.md#syn-02-13) · TEST-34
- 三个授权来源分别含项目 A、B，B、C 和 D。空白目标分别执行 Restore 和 Sync → [SYN-03-03](READINESS-SYNC.md#syn-03-03)、[SYN-01-07](READINESS-SYNC.md#syn-01-07)、[RST-02-05](READINESS-RESTORE.md#rst-02-05) · TEST-17
- 限定来源或项目，另测排除、未授权和固定快照 → [SEL-03-01](READINESS-SELECTION.md#sel-03-01)、[SEL-03-04](READINESS-SELECTION.md#sel-03-04)、[SEL-03-09](READINESS-SELECTION.md#sel-03-09)、[SEL-01-02](READINESS-SELECTION.md#sel-01-02) · TEST-17
- 空白 C 首次读取 A1、B1、D1 和重复的 B1。交换读取顺序，分别执行 Restore 和 Sync → [SYN-03-01](READINESS-SYNC.md#syn-03-01)、[SYN-03-04](READINESS-SYNC.md#syn-03-04)、[SYN-03-02](READINESS-SYNC.md#syn-03-02)、[SYN-03-05](READINESS-SYNC.md#syn-03-05) · TEST-20
- A、B 持有独立续写 A1、B1，互相同步并重启 → [SYN-04-05](READINESS-SYNC.md#syn-04-05)、[SYN-04-01](READINESS-SYNC.md#syn-04-01) · TEST-18、TEST-19
- A 已保留 B1，B 续写到 B2，与 A 的主版本仍分歧 → [SYN-04-06](READINESS-SYNC.md#syn-04-06)、[SYN-04-02](READINESS-SYNC.md#syn-04-02)、[SYN-04-03](READINESS-SYNC.md#syn-04-03) · TEST-19
- Restore 自动保留侧边会话后离线查看历史，再对相同来源执行 Sync → [SYN-04-01](READINESS-SYNC.md#syn-04-01)、[SYN-04-04](READINESS-SYNC.md#syn-04-04) · TEST-18、TEST-19、TEST-20、TEST-22
- 本机及多个来源分别续写同一 Thread，重启并重复同步 → [SYN-04-05](READINESS-SYNC.md#syn-04-05)、[SYN-04-01](READINESS-SYNC.md#syn-04-01) · TEST-18
- 双端分别续写，或丢失转换依据、同长度改写前缀，或不同原值产生相同遮盖结果 → [SYN-04-06](READINESS-SYNC.md#syn-04-06)、[SYN-02-10](READINESS-SYNC.md#syn-02-10)、[SYN-02-11](READINESS-SYNC.md#syn-02-11)、[SYN-02-12](READINESS-SYNC.md#syn-02-12) · TEST-07
