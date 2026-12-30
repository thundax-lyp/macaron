# RST 恢复与增量引入验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-RESTORE.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-RESTORE.md#windows-用例)

[RST-01 恢复计划](#rst-01) · [RST-02 目标项目与会话集合](#rst-02) · [RST-03 归档增量与重试](#rst-03) · [RST-04 跨端上下文续聊](#rst-04) · [RST-05 逐项恢复资格](#rst-05)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。[旧样本](#旧样本追溯)只定位原范围，证据栏的旧号指向原记录，须核对适用断言后再判定。待补表示缺少已对齐的分项证据。

## RST-01

**恢复计划** · [RST-01](../10-requirements/REQ-RESTORE.md#req-rst-01)

**补证重点**　独立比对预览、指定版本与实际成员。跨数据集同号时核对旧目标及来源均未被改写。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="rst-01-01"></a>[RST-01-01](../10-requirements/REQ-RESTORE.md#rst-01-01) 预览恢复 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-11](#test-11) | [旧 RST-01-01](evidence/RST-01-VERIFICATION.md#sample-rst-01-01)、[旧 RST-01-03](evidence/RST-01-VERIFICATION.md#sample-rst-01-03) | — |
| <a id="rst-01-02"></a>[RST-01-02](../10-requirements/REQ-RESTORE.md#rst-01-02) 默认选版 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-06](READINESS-BACKUP.md#test-06) | [旧 RST-01-01](evidence/RST-01-VERIFICATION.md#sample-rst-01-01) | — |
| <a id="rst-01-03"></a>[RST-01-03](../10-requirements/REQ-RESTORE.md#rst-01-03) 指定选版 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-11](#test-11) | [旧 RST-01-02](evidence/RST-01-VERIFICATION.md#sample-rst-01-02) | — |
| <a id="rst-01-04"></a>[RST-01-04](../10-requirements/REQ-RESTORE.md#rst-01-04) 固定来源 | 异常 | 待核实 | 旧证待核 | RPC | [TEST-11](#test-11) | [旧 RST-01-03](evidence/RST-01-VERIFICATION.md#sample-rst-01-03) | — |
| <a id="rst-01-05"></a>[RST-01-05](../10-requirements/REQ-RESTORE.md#rst-01-05) 跨数据集同号 | 底线 | 待核实 | 待补证 | RPC | [TEST-37](READINESS-SELECTION.md#test-37) | 待补 | — |

**原判定依据**　[分页与来源隔离](evidence/RST-01-VERIFICATION.md#7-2026-12-28-分页与来源隔离复验) · [Local 恢复预览](evidence/RST-01-VERIFICATION.md#6-2026-12-28-local-恢复预览) Mac CLI 及单项目 RPC 固定旧版、映射与拒绝断言 · [M1 多归属修复复验](evidence/RST-04-VERIFICATION.md#15-2026-12-27-m1-多归属修复复验) 最新及指定版、默认与显式副本、异库拒写 · [混合项目复验](evidence/MED-01-VERIFICATION.md#13-2026-12-26-项目恢复整合) · [新版回执](evidence/RST-01-VERIFICATION.md#4-2026-12-26-项目与新版回执整合复验) · 重新确认后同目录复用。 [Mac 项目恢复](evidence/RST-01-VERIFICATION.md#2-2026-12-26-mac-开发轮次) · 同源、固定版本及确认失效。 [正式 Local 单线程补测](evidence/RST-04-VERIFICATION.md) · 固定版本预览和确认，未覆盖 RPC

## RST-02

**目标项目与会话集合** · [RST-02](../10-requirements/REQ-RESTORE.md#req-rst-02)

**补证重点**　换机前后核对成员、目标 ID、来源引用及同步记录，独立核实未搬运项目文件。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="rst-02-01"></a>[RST-02-01](../10-requirements/REQ-RESTORE.md#rst-02-01) 补入缺失会话 | 正常 | 待核实 | 旧证待核 | Core | [TEST-10](#test-10) | [旧 RST-02-01](evidence/RST-01-VERIFICATION.md#sample-rst-02-01) | — |
| <a id="rst-02-02"></a>[RST-02-02](../10-requirements/REQ-RESTORE.md#rst-02-02) 复用恢复目标 | 正常 | 已确认部分路径 | 已有实测 | Core | [TEST-13](#test-13) | [目标复用](evidence/CFG-03-VERIFICATION.md#逐格核对) | — |
| <a id="rst-02-03"></a>[RST-02-03](../10-requirements/REQ-RESTORE.md#rst-02-03) 保住后续工作 | 底线 | 待核实 | 旧证待核 | Core | [TEST-11](#test-11) | [旧 RST-02-02](evidence/RST-01-VERIFICATION.md#sample-rst-02-02) | — |
| <a id="rst-02-04"></a>[RST-02-04](../10-requirements/REQ-RESTORE.md#rst-02-04) 隔离恢复与同步 | 底线 | 待核实 | 旧证待核 | Core | [TEST-11](#test-11) | [旧 RST-01-02](evidence/RST-01-VERIFICATION.md#sample-rst-01-02)、[旧 RST-02-04](evidence/RST-01-VERIFICATION.md#sample-rst-02-04) | — |
| <a id="rst-02-05"></a>[RST-02-05](../10-requirements/REQ-RESTORE.md#rst-02-05) 恢复不发布 | 底线 | 待核实 | 旧证待核 | Core | [TEST-11](#test-11) | [旧 DEV-01-04](evidence/DEV-01-VERIFICATION.md#sample-dev-01-04)、[旧 RST-02-04](evidence/RST-01-VERIFICATION.md#sample-rst-02-04)、[旧 SYN-03-01](evidence/SYN-03-VERIFICATION.md#sample-syn-03-01) | — |
| <a id="rst-02-06"></a>[RST-02-06](../10-requirements/REQ-RESTORE.md#rst-02-06) 恢复不改来源 | 底线 | 待核实 | 旧证待核 | Core | [TEST-11](#test-11) | [旧 RST-02-04](evidence/RST-01-VERIFICATION.md#sample-rst-02-04) | — |
| <a id="rst-02-07"></a>[RST-02-07](../10-requirements/REQ-RESTORE.md#rst-02-07) 项目文件隔离 | 底线 | 待核实 | 待补证 | Core | [TEST-10](#test-10) | 待补 | — |

**原判定依据**　[M1 多归属修复复验](evidence/RST-04-VERIFICATION.md#15-2026-12-27-m1-多归属修复复验) 缺目录后补缺、保留 21 条新增和分歧项 · [新版回执](evidence/RST-01-VERIFICATION.md#4-2026-12-26-项目与新版回执整合复验) · 续写项冻结，其余 99 条关联通过。 [目标端四次读回](evidence/RST-01-VERIFICATION.md#3-2026-12-26-来源授权和目标状态复验) · 基线引用均不存在，未验已有基线和 Sync。 [Mac 项目恢复](evidence/RST-01-VERIFICATION.md#2-2026-12-26-mac-开发轮次) · 百条补一，保留新增和分歧，缺分叉收纳。 [正式 Local 单线程补测](evidence/RST-04-VERIFICATION.md) · 同版本专属线程复用，缺通用增量引入

## RST-03

**归档增量与重试** · [RST-03](../10-requirements/REQ-RESTORE.md#req-rst-03)

**补证重点**　按有效轮次比对回退与新增历史，已有目标变化后重新取证。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="rst-03-01"></a>[RST-03-01](../10-requirements/REQ-RESTORE.md#rst-03-01) 增量归档 | 正常 | 待核实 | 旧证待核 | Core | [TEST-11](#test-11) | [旧 RST-03-02](evidence/RST-03-VERIFICATION.md#sample-rst-03-02) | — |
| <a id="rst-03-02"></a>[RST-03-02](../10-requirements/REQ-RESTORE.md#rst-03-02) 回退后的有效历史 | 正常 | 待核实 | 旧证待核 | Core | [TEST-12](#test-12) | [旧 RST-04-03](evidence/RST-04-VERIFICATION.md#sample-rst-04-03) | — |
| <a id="rst-03-03"></a>[RST-03-03](../10-requirements/REQ-RESTORE.md#rst-03-03) 活动目标保护 | 底线 | 待核实 | 旧证待核 | Core | [TEST-13](#test-13) | [旧 RST-03-01](evidence/RST-03-VERIFICATION.md#sample-rst-03-01) | — |
| <a id="rst-03-04"></a>[RST-03-04](../10-requirements/REQ-RESTORE.md#rst-03-04) 目标已变 | 异常 | 待核实 | 旧证待核 | Core | [TEST-13](#test-13) | [旧 RST-03-01](evidence/RST-03-VERIFICATION.md#sample-rst-03-01)、[旧 RST-03-03](evidence/RST-03-VERIFICATION.md#sample-rst-03-03) | — |

**原判定依据**　[配置内 Local 复验](evidence/RST-03-VERIFICATION.md#9-2026-12-28-配置内-local-连续登记) 同库不复制归档，另以连续摘要核对中间版。[双重丢失复验](evidence/RST-03-VERIFICATION.md#8-2026-12-28-双重丢失与接收清单) 交接和独立登记均丢失时，仍在的连续接收清单阻止漏过中间版。全部旁证丢失未验证。[三版本复验](evidence/RST-03-VERIFICATION.md#7-2026-12-28-中间版本回执缺失) 独立登记仍在时，中间版交接文件整组缺失阻止两入口推进，独立会话可继续。[归属错置时仅暂停受影响项](evidence/RST-03-VERIFICATION.md#6-2026-12-28-可解析的错误归属) · [回执缺失与隔离复验](evidence/RST-03-VERIFICATION.md#5-2026-12-28-回执缺失与会话隔离) · [Mac 较新版本开发验证](evidence/RST-03-VERIFICATION.md#4-2026-12-28-较新会话版本与旧目标) 引入较新会话版本并保留旧目标，断源核实新旧 ID、关联和续聊，竞争、损坏或丢响应暂停。 [M1 多归属修复复验](evidence/RST-04-VERIFICATION.md#15-2026-12-27-m1-多归属修复复验) 关联前断开，重启只补关联 · [来源推进后单项续办](evidence/RST-03-VERIFICATION.md#3-2026-12-26-来源推进复验) · [正式 Local 单线程补测](evidence/RST-04-VERIFICATION.md) · [冻结后仍可撤销阅读](evidence/RST-04-VERIFICATION.md#3-2026-12-26-阅读权限复验)，缺复杂分叉处置

## RST-04

**跨端上下文续聊** · [RST-04](../10-requirements/REQ-RESTORE.md#req-rst-04)

**补证重点**　逐方向验证官方目标、重启、模型实际回复及第三端完整继承。显式传入工作目录的结果不能代替默认入口。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="rst-04-01"></a>[RST-04-01](../10-requirements/REQ-RESTORE.md#rst-04-01) 建立原生目标 | 正常 | 待核实 | 旧证待核 | Codex | [TEST-10](#test-10) | [旧 RST-04-01](evidence/RST-04-VERIFICATION.md#sample-rst-04-01)、[旧 RST-04-04](evidence/RST-04-VERIFICATION.md#sample-rst-04-04) | — |
| <a id="rst-04-02"></a>[RST-04-02](../10-requirements/REQ-RESTORE.md#rst-04-02) 定位当前入口 | 正常 | 待核实 | 旧证待核 | Codex | [TEST-16](READINESS-SYNC.md#test-16) | [旧 RST-04-01](evidence/RST-04-VERIFICATION.md#sample-rst-04-01)、[旧 RST-04-02](evidence/RST-04-VERIFICATION.md#sample-rst-04-02) | — |
| <a id="rst-04-03"></a>[RST-04-03](../10-requirements/REQ-RESTORE.md#rst-04-03) 重启定位 | 正常 | 待核实 | 旧证待核 | Codex | [TEST-16](READINESS-SYNC.md#test-16) | [旧 RST-04-01](evidence/RST-04-VERIFICATION.md#sample-rst-04-01)、[旧 RST-04-02](evidence/RST-04-VERIFICATION.md#sample-rst-04-02) | — |
| <a id="rst-04-04"></a>[RST-04-04](../10-requirements/REQ-RESTORE.md#rst-04-04) 继承上下文 | 正常 | 已确认部分路径 | 已有实测 | Codex | [TEST-16](READINESS-SYNC.md#test-16) | [文本续聊](evidence/RST-04-VERIFICATION.md#19-2026-12-28-local-双向迁移与真实模型续聊) | — |
| <a id="rst-04-05"></a>[RST-04-05](../10-requirements/REQ-RESTORE.md#rst-04-05) 连续迁移 | 正常 | 已确认部分路径 | 已有实测 | Codex | [TEST-12](#test-12) | [第三端合成对照](evidence/CFG-03-VERIFICATION.md#逐格核对) | — |
| <a id="rst-04-06"></a>[RST-04-06](../10-requirements/REQ-RESTORE.md#rst-04-06) 上下文超限 | 底线 | 待核实 | 旧证待核 | Codex | [TEST-12](#test-12) | [旧 RST-04-03](evidence/RST-04-VERIFICATION.md#sample-rst-04-03) | — |
| <a id="rst-04-07"></a>[RST-04-07](../10-requirements/REQ-RESTORE.md#rst-04-07) 禁止自动发送 | 底线 | 待核实 | 旧证待核 | Codex | [TEST-16](READINESS-SYNC.md#test-16) | [旧 RST-04-01](evidence/RST-04-VERIFICATION.md#sample-rst-04-01) | — |
| <a id="rst-04-08"></a>[RST-04-08](../10-requirements/REQ-RESTORE.md#rst-04-08) 续聊失败 | 异常 | 待核实 | 旧证待核 | Codex | [TEST-16](READINESS-SYNC.md#test-16) | [旧 RST-04-03](evidence/RST-04-VERIFICATION.md#sample-rst-04-03) | — |
| <a id="rst-04-09"></a>[RST-04-09](../10-requirements/REQ-RESTORE.md#rst-04-09) 继承依据不足 | 底线 | 待核实 | 旧证待核 | Codex | [TEST-12](#test-12) | [旧 RST-04-03](evidence/RST-04-VERIFICATION.md#sample-rst-04-03) | — |

RST-04 的 Local 合成样本通过[四向恢复与第三客户端续聊](evidence/CFG-03-VERIFICATION.md#逐格核对)，[原生 Git 根信任不变断言失败](evidence/CFG-03-VERIFICATION.md#检查与失败保留)，专项结果不改变整项受阻结论。

**原判定依据**　[整合复验](evidence/BND-03-VERIFICATION.md#7-2026-12-28-整合恢复预览) · [原生项目信任](evidence/BND-03-VERIFICATION.md#5-2026-12-28-原生信任与工具落点) macOS 已信任 Git 子目录无 cwd 重开并核实工具落点，未信任 Git 和自定义根创建前暂停。[默认目标可改选，交接中信任变化时冻结](evidence/BND-03-VERIFICATION.md#6-2026-12-28-默认目标与未完成交接)。[已信任 Git 连续换机与版本核对](evidence/BND-03-VERIFICATION.md#8-2026-12-28-已信任-git-连续换机与版本核对)通过，未信任 Git 临时根原成功断言仍失败 · [Local 双向与返原机](evidence/RST-04-VERIFICATION.md#19-2026-12-28-local-双向迁移与真实模型续聊) 两端真实模型六次按序复述，另测四向活动及归档目标共 8 个 · [候选与请求读回](evidence/RST-04-VERIFICATION.md#批次修复候选与请求读回对应表) [已发布设备批次复验](evidence/RST-04-VERIFICATION.md#18-2026-12-28-已发布设备批次复验) [同库首次原文发布](evidence/RST-04-VERIFICATION.md#16-2026-12-28-同库首次原文发布) [竞争、重放及拒写状态复验](evidence/RST-04-VERIFICATION.md#17-2026-12-28-同库竞争与中断恢复) · [三端摘要](evidence/RST-04-VERIFICATION.md#同库逐阶段摘要)，同库跨端待验 · [发布身份与逐轮来源](evidence/RST-04-VERIFICATION.md#12-2026-12-27-发布身份与逐轮来源) C 两条继承轮来源五元组与 A 逐条一致，新增轮匹配 B 重启读回 · [Mac 连续换机与三后端整合](evidence/RST-04-VERIFICATION.md#11-2026-12-27-三后端整合) A 回退后续写，B 重启新增再发布，C 断开 A 后按序续聊，核验预算、工具与失败回执 · [M1 多归属修复复验](evidence/RST-04-VERIFICATION.md#15-2026-12-27-m1-多归属修复复验) 列表缺失按 ID 读回，同键多目标明示冻结，重启后新增轮读回 · [来源推进后单项续办](evidence/RST-03-VERIFICATION.md#3-2026-12-26-来源推进复验) · [PR 62 返修复验](evidence/RST-04-VERIFICATION.md#6-2026-12-26-pr-62-返修复验) · [加入与切换复验](evidence/RST-04-VERIFICATION.md#4-2026-12-26-加入与切换复验) · [正式 Local 单线程补测](evidence/RST-04-VERIFICATION.md) · Mac 独立宿主重启后续聊

## RST-05

**逐项恢复资格** · [RST-05](../10-requirements/REQ-RESTORE.md#req-rst-05)

**补证重点**　分别记录混合版本可引入集合与有效删除覆盖，受控计划不能替代正式恢复读回。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="rst-05-01"></a>[RST-05-01](../10-requirements/REQ-RESTORE.md#rst-05-01) 恢复资格 | 正常 | 已确认部分路径 | 已有实测 | RPC | [TEST-07](READINESS-SECURITY.md#test-07) | [明文存储复验](evidence/SEC-03-VERIFICATION.md#plain-storage) · [遮盖资格对照](evidence/RST-05-VERIFICATION.md#evidence-rst-05-01) · [旧 RST-05-01](evidence/RST-01-VERIFICATION.md#sample-rst-05-01)、[旧 RST-05-05](evidence/RST-01-VERIFICATION.md#sample-rst-05-05) | — |
| <a id="rst-05-02"></a>[RST-05-02](../10-requirements/REQ-RESTORE.md#rst-05-02) 防止已删版本复活 | 底线 | 待核实 | 旧证待核 | RPC | [TEST-22](READINESS-DELETION.md#test-22) | [旧 RST-05-01](evidence/RST-01-VERIFICATION.md#sample-rst-05-01) | — |

**原判定依据**　[M1 多归属修复复验](evidence/RST-04-VERIFICATION.md#15-2026-12-27-m1-多归属修复复验) 缺对象独立补齐，删除限受控计划 · [新版回执](evidence/RST-01-VERIFICATION.md#4-2026-12-26-项目与新版回执整合复验) · 交接标记损坏暂停。 [受控来源限制](evidence/RST-01-VERIFICATION.md#3-2026-12-26-来源授权和目标状态复验) · 越权项停写，独立项成功，缺正式成员权限配置。 [Mac 项目恢复](evidence/RST-01-VERIFICATION.md#2-2026-12-26-mac-开发轮次) · 混合项非零，删除仅受控判断，缺正式删除和 RPC

## 取证场景

- <a id="test-10"></a>**TEST-10 原设备永久丢失后的恢复**（宿主，P0）　关闭原设备并隔离其磁盘与网络，新机从完整副本重绑。断开存储后重启，保留模型网络，再联网同步两次。
- <a id="test-11"></a>**TEST-11 非破坏性增量恢复**（受控，P0）　来源 100 条，目标缺 1 条、另增 21 条及独立分叉。分别测试默认与显式来源、媒体缺口及注入后断连。
- <a id="test-12"></a>**TEST-12 复杂原生历史恢复**（宿主，P0）　图文、工具、Fork、Revert、压缩与超长历史。目标重启后用户续聊，第三端承接。创建、注入及关联分别中断。
- <a id="test-13"></a>**TEST-13 活动会话占用与幂等重试**（宿主）　同一固定版本在占用中重试，释放后先观察再主动执行两次。另测直接应用、丢回执和用户抢先写入。

## 旧样本追溯

按原始条件查阅历史记录。箭头指向需逐项核实的现行需求，末尾为原流程号。不得凭同号移交结论。

- <a id="old-rst-01-01"></a>**RST-01-01**　单一设备来源有多个版本，在新设备恢复，分别测试缺少映射、指定旧版和源不可用 → [RST-01-01](READINESS-RESTORE.md#rst-01-01)、[RST-01-02](READINESS-RESTORE.md#rst-01-02) · TEST-10、TEST-12
- <a id="old-rst-01-02"></a>**RST-01-02**　同一快照分别使用默认源和显式源恢复，再指定跨数据集来源 → [RST-01-03](READINESS-RESTORE.md#rst-01-03)、[RST-02-04](READINESS-RESTORE.md#rst-02-04) · TEST-37
- <a id="old-rst-01-03"></a>**RST-01-03**　仅指定来源、仅指定项目、仅指定映射及组合使用，重复从独立包、本地备份、远端版本恢复 → [RST-01-01](READINESS-RESTORE.md#rst-01-01)、[RST-01-04](READINESS-RESTORE.md#rst-01-04) · TEST-37
- <a id="old-rst-02-01"></a>**RST-02-01**　快照 100 条，本机从未拥有 1 条，另增 21 条，已有 1 条与来源独立续写 → [RST-02-01](READINESS-RESTORE.md#rst-02-01)、[RST-02-02](READINESS-RESTORE.md#rst-02-02) · TEST-11
- <a id="old-rst-02-02"></a>**RST-02-02**　指定同一旧快照重复恢复，再检查写入计划 → [RST-02-03](READINESS-RESTORE.md#rst-02-03) · TEST-11
- <a id="old-rst-02-03"></a>**RST-02-03**　保存历史后恢复到另一设备，目标 Codex 重新计算时间和会话排序，再查询原快照并同步 → [RST-02-01](READINESS-RESTORE.md#rst-02-01)、[BKP-02-03](READINESS-BACKUP.md#bkp-02-03) · TEST-29
- <a id="old-rst-02-04"></a>**RST-02-04**　从外部来源或历史版本增量恢复后再同步 → [RST-02-04](READINESS-RESTORE.md#rst-02-04)、[RST-02-05](READINESS-RESTORE.md#rst-02-05)、[RST-02-06](READINESS-RESTORE.md#rst-02-06) · TEST-11、TEST-37
- <a id="old-rst-03-01"></a>**RST-03-01**　快照缺资源、目标活动写入或预览后出现新消息。另测另一实例仍在写但本实例未加载或显示 interrupted → [RST-03-03](READINESS-RESTORE.md#rst-03-03)、[RST-03-04](READINESS-RESTORE.md#rst-03-04) · TEST-11
- <a id="old-rst-03-02"></a>**RST-03-02**　同一逻辑会话分别出现单方新增、回退或独立分叉 → [RST-03-01](READINESS-RESTORE.md#rst-03-01) · TEST-12
- <a id="old-rst-03-03"></a>**RST-03-03**　注入成功未关联、响应丢失、并发续写 → [RST-03-04](READINESS-RESTORE.md#rst-03-04)、[REL-02-02](READINESS-RELIABILITY.md#rel-02-02) · TEST-13、TEST-34
- <a id="old-rst-04-01"></a>**RST-04-01**　归档和活动样本换机，含仅注入未产生轮次的目标 → [RST-04-04](READINESS-RESTORE.md#rst-04-04)、[RST-04-03](READINESS-RESTORE.md#rst-04-03)、[RST-04-01](READINESS-RESTORE.md#rst-04-01)、[RST-04-02](READINESS-RESTORE.md#rst-04-02)、[RST-04-07](READINESS-RESTORE.md#rst-04-07) · TEST-10、TEST-12、TEST-16
- <a id="old-rst-04-02"></a>**RST-04-02**　按 ID 可读但列表无结果，或同键多个 owner → [RST-04-03](READINESS-RESTORE.md#rst-04-03)、[RST-04-02](READINESS-RESTORE.md#rst-04-02) · TEST-10、TEST-12
- <a id="old-rst-04-03"></a>**RST-04-03**　A 回退再续写，B 换机后新增，C 再换机 → [RST-04-06](READINESS-RESTORE.md#rst-04-06)、[RST-04-08](READINESS-RESTORE.md#rst-04-08)、[RST-04-05](READINESS-RESTORE.md#rst-04-05)、[RST-04-09](READINESS-RESTORE.md#rst-04-09)、[RST-03-02](READINESS-RESTORE.md#rst-03-02) · TEST-12、TEST-16
- <a id="old-rst-04-04"></a>**RST-04-04**　分别在创建、注入及关联前后断连 → [RST-04-01](READINESS-RESTORE.md#rst-04-01)、[REL-02-03](READINESS-RELIABILITY.md#rel-02-03) · TEST-12
- <a id="old-rst-05-01"></a>**RST-05-01**　从默认源指定同一数据集的完整旧快照，其中 T 已有有效删除记录，另有可独立恢复的 U 和本机后增 V → [RST-05-01](READINESS-RESTORE.md#rst-05-01)、[RST-05-02](READINESS-RESTORE.md#rst-05-02) · TEST-22
- <a id="old-rst-05-02"></a>**RST-05-02**　A 导出含 T 的独立包 S1 后删除 T 并同步。全新 B 离线仅持 S1，恢复后分别保持原样、续写或丢失版本证据，再接入原数据集 → [RST-05-02](READINESS-RESTORE.md#rst-05-02)、[DEL-02-03](READINESS-DELETION.md#del-02-03) · TEST-22
- <a id="old-rst-05-03"></a>**RST-05-03**　T1 已删除，分别指定 T1、已核验的有效后继 T2 和关系不明的 T3，再删除 T2 后重试 → [RST-05-02](READINESS-RESTORE.md#rst-05-02)、[DEL-02-04](READINESS-DELETION.md#del-02-04) · TEST-22
- <a id="old-rst-05-04"></a>**RST-05-04**　移除必要资源、限制来源项目授权、模拟目标活动写入 → [BKP-02-11](READINESS-BACKUP.md#bkp-02-11) · TEST-12
- <a id="old-rst-05-05"></a>**RST-05-05**　已有原文的设备遇到仅前缀被遮盖且有新增轮次的版本。另测必需祖先被遮盖、同包有独立原文 → [RST-05-01](READINESS-RESTORE.md#rst-05-01)、[SEC-02-03](READINESS-SECURITY.md#sec-02-03) · TEST-07、TEST-11
