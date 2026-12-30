# REL 可靠性与兼容性验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-RELIABILITY.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-RELIABILITY.md#windows-用例)

[REL-01 操作完成结论](#rel-01) · [REL-02 中断后的最终结果](#rel-02) · [REL-03 版本支持范围](#rel-03)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。[旧样本](#旧样本追溯)只定位原范围，证据栏的旧号指向原记录，须核对适用断言后再判定。待补表示缺少已对齐的分项证据。

## REL-01

**操作完成结论** · [REL-01](../10-requirements/REQ-RELIABILITY.md#req-rel-01)

**补证重点**　按实际写入判定局部结果、任务结论及未完成说明，区分产品调用与取证请求。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="rel-01-01"></a>[REL-01-01](../10-requirements/REQ-RELIABILITY.md#rel-01-01) 核实实际完成 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-15](READINESS-SYNC.md#test-15) | [旧 REL-01-01](evidence/REL-01-VERIFICATION.md#sample-rel-01-01) | — |
| <a id="rel-01-02"></a>[REL-01-02](../10-requirements/REQ-RELIABILITY.md#rel-01-02) 隔离部分失败 | 异常 | 待核实 | 待补证 | RPC | [TEST-35](READINESS-BACKUP.md#test-35) | 待补 | — |
| <a id="rel-01-03"></a>[REL-01-03](../10-requirements/REQ-RELIABILITY.md#rel-01-03) 判断未完成 | 底线 | 待核实 | 旧证待核 | RPC | [TEST-35](READINESS-BACKUP.md#test-35) | [旧 REL-01-02](evidence/REL-01-VERIFICATION.md#sample-rel-01-02) | — |
| <a id="rel-01-04"></a>[REL-01-04](../10-requirements/REQ-RELIABILITY.md#rel-01-04) 不用模型试写验证 | 底线 | 待核实 | 待补证 | RPC | [TEST-16](READINESS-SYNC.md#test-16) | 待补 | — |
| <a id="rel-01-05"></a>[REL-01-05](../10-requirements/REQ-RELIABILITY.md#rel-01-05) 说明未完成项 | 异常 | 待核实 | 待补证 | RPC | [TEST-35](READINESS-BACKUP.md#test-35) | 待补 | — |

**原判定依据**　[Mac CLI](evidence/REL-02-VERIFICATION.md#19-2026-12-27-三种存储批次复验) 无变化复用，拒读不认删除。[LV01 macOS](evidence/REL-01-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[续页范围复验](evidence/REL-01-VERIFICATION.md#17-2026-12-25-续页范围复验)、[许可隔离复验](evidence/REL-01-VERIFICATION.md#16-2026-12-25-rpc-许可隔离)、[数据 RPC v1](evidence/REL-01-VERIFICATION.md#15-2026-12-25-local-rpc-v1) 取消与全部跳过不发布，部分完成可查回执，丢失响应后只查批次。[macOS 原生候选包](evidence/REL-01-VERIFICATION.md#14-2026-12-25-许可提示复验) 部分成功、全跳过和无变化重试通过。[LA08 双平台 CLI 复验](evidence/REL-01-VERIFICATION.md#12-2026-12-25-la08-双平台复验)、[Linux eced720 历史轮次](evidence/REL-01-VERIFICATION.md#8-2026-12-25-la08-linux-列表整合) 部分完成非零、全部跳过不发布。

## REL-02

**中断后的最终结果** · [REL-02](../10-requirements/REQ-RELIABILITY.md#req-rel-02)

**补证重点**　分别在目标注入、关联登记及条件发布前后中断。核对旧版本、回执、重复次数和基线。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="rel-02-01"></a>[REL-02-01](../10-requirements/REQ-RELIABILITY.md#rel-02-01) 主动重试 | 正常 | 待核实 | 旧证待核 | Core | [TEST-34](#test-34) | [旧 REL-02-02](evidence/REL-02-VERIFICATION.md#sample-rel-02-02) | — |
| <a id="rel-02-02"></a>[REL-02-02](../10-requirements/REQ-RELIABILITY.md#rel-02-02) 关联写入中断 | 底线 | 待核实 | 旧证待核 | Core | [TEST-13](READINESS-RESTORE.md#test-13) | [旧 RST-03-03](evidence/RST-03-VERIFICATION.md#sample-rst-03-03) | — |
| <a id="rel-02-03"></a>[REL-02-03](../10-requirements/REQ-RELIABILITY.md#rel-02-03) 防止重复注入 | 底线 | 待核实 | 旧证待核 | Core | [TEST-13](READINESS-RESTORE.md#test-13) | [旧 RST-04-04](evidence/RST-04-VERIFICATION.md#sample-rst-04-04) | — |
| <a id="rel-02-04"></a>[REL-02-04](../10-requirements/REQ-RELIABILITY.md#rel-02-04) 防止重复发布 | 底线 | 待核实 | 旧证待核 | Core | [TEST-34](#test-34) | [旧 REL-02-01](evidence/REL-02-VERIFICATION.md#sample-rel-02-01) | — |
| <a id="rel-02-05"></a>[REL-02-05](../10-requirements/REQ-RELIABILITY.md#rel-02-05) 保留中断期间的工作 | 底线 | 待核实 | 旧证待核 | Core | [TEST-34](#test-34) | [旧 REL-02-03](evidence/RST-03-VERIFICATION.md#sample-rel-02-03) | — |
| <a id="rel-02-06"></a>[REL-02-06](../10-requirements/REQ-RELIABILITY.md#rel-02-06) 保存中断 | 底线 | 待核实 | 旧证待核 | Core | [TEST-34](#test-34) | [旧 REL-02-05](evidence/CFG-01-VERIFICATION.md#sample-rel-02-05) | — |
| <a id="rel-02-07"></a>[REL-02-07](../10-requirements/REQ-RELIABILITY.md#rel-02-07) 未决发布 | 底线 | 已确认部分路径 | 已有实测 | Core | [TEST-34](#test-34) | [未决批次停写](evidence/REL-02-VERIFICATION.md#11-2026-12-25-la08-linux) | — |

**原判定依据**　[同版原文与独立接收对照](evidence/SYN-01-VERIFICATION.md#same-version)。[REL-02-01 首次同步丢回执与接收前停写](evidence/SYN-01-VERIFICATION.md#receive-retry) 限 macOS Local。[单项目查询限制](evidence/REL-02-VERIFICATION.md#23-2026-12-27-单项目查询限制) 根路径单独遮盖时补回执与首次发布一致。[多项目补回执](evidence/REL-02-VERIFICATION.md#22-2026-12-27-local-多项目补回执) 原覆盖快照、查询限制、部分缺口数和单次补帧通过，文证链接已复核。[整合复验](evidence/REL-02-VERIFICATION.md#21-2026-12-27-多项目与远端恢复整合) 远端范围拒绝及撤权回归通过。[Mac CLI](evidence/REL-02-VERIFICATION.md#19-2026-12-27-三种存储批次复验) 三种存储明密文批次核对、项目重试与续写冻结。[Mac S3](evidence/CFG-01-VERIFICATION.md#s3-隔离服务-2026-12-27) 上传中断、引用竞争、丢响应及原批次查证。[S3 复验](evidence/CFG-01-VERIFICATION.md#s3-探测与正式批次复验-2026-12-27) 正式发布竞争、丢响应及新版后重放旧确认。[M1 多归属修复复验](evidence/RST-04-VERIFICATION.md#15-2026-12-27-m1-多归属修复复验) 已完成、中断和缺目录混合重试，续写项冻结 · [Mac Git 复验](evidence/CFG-01-VERIFICATION.md#git-批次与匿名探测复验-2026-12-26) 竞争拒绝、分支删除、丢回执与引用保留。[迟到发布复验](evidence/CFG-01-VERIFICATION.md#git-迟到发布复验-2026-12-27)区分准备与可能在途，迟到成功复用原回执。仅确认未发布后重算，证据不足继续停写。[来源推进后单项续办](evidence/RST-03-VERIFICATION.md#3-2026-12-26-来源推进复验) · [LV01 macOS](evidence/REL-02-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[LA08 双平台 CLI 复验](evidence/REL-02-VERIFICATION.md#18-2026-12-25-la08-双平台复验)、[Linux eced720 历史轮次](evidence/REL-02-VERIFICATION.md#14-2026-12-25-la08-linux-列表整合) 丢回执先核批次。 [REL-02-01 发布日志](evidence/REL-02-VERIFICATION.md#7-2026-12-24-f08-媒体恢复整合复验)通过合成批次复用、暂停、截断和损坏验证。[REL-02-02](evidence/REL-02-VERIFICATION.md#2-2026-12-24-f02) 早期仅有隔离设施，当轮仅补单线程重试，项目混合重试见 M1 正式验收

## REL-03

**版本支持范围** · [REL-03](../10-requirements/REQ-RELIABILITY.md#req-rel-03)

**补证重点**　对照可读、可恢复、可续聊能力。未知格式须停止写入并保留原件。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="rel-03-01"></a>[REL-03-01](../10-requirements/REQ-RELIABILITY.md#rel-03-01) 说明版本能力 | 正常 | 待核实 | 旧证待核 | Core | [TEST-38](#test-38) | [旧 REL-03-01](evidence/REL-03-VERIFICATION.md#sample-rel-03-01) | — |
| <a id="rel-03-02"></a>[REL-03-02](../10-requirements/REQ-RELIABILITY.md#rel-03-02) 拒绝不兼容写入 | 底线 | 已确认部分路径 | 已有实测 | Core | [TEST-38](#test-38) | [未知格式拒写](evidence/REL-03-VERIFICATION.md#evidence-rel-03-02) · [旧 REL-03-01](evidence/REL-03-VERIFICATION.md#sample-rel-03-01) | — |

**原判定依据**　[Mac CLI](evidence/REL-02-VERIFICATION.md#19-2026-12-27-三种存储批次复验) 旧记录可读，未知格式拒写。[旧快照兼容复验](evidence/MED-01-VERIFICATION.md#14-2026-12-26-旧快照兼容) · [LV01 macOS](evidence/REL-03-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[REL-03-01 LA03](evidence/REL-03-VERIFICATION.md#6-2026-12-25-la03-主线整合) 跳过无执行位或启动被拒的候选，握手失败不切换宿主，旧宿主拒绝，实验能力缺失、未知结构、重复 ID、跨来源游标和两次读取漂移均不返回部分结果。[REL-03-01 版本复验](evidence/REL-03-VERIFICATION.md#4-2026-12-24-b03-主线复验)覆盖旧段原样读取、未知格式拒绝与缺少方法证据时只读

## 取证场景

- <a id="test-34"></a>**TEST-34 中断和重试**（受控，P0）　上传、封存、条件写、完成回执和本机应用逐点中断。共享挂载上分别在最终复核前后发布严格续写，交换时钟偏差。
- <a id="test-38"></a>**TEST-38 升级与历史可读性**（受控，P1）　原机升级与同名重装分开，旧快照离线读取后跨版本恢复。验证未知格式拒写和原件保护。

## 旧样本追溯

按原始条件查阅历史记录。箭头指向需逐项核实的现行需求，末尾为原流程号。不得凭同号移交结论。

- <a id="old-rel-01-01"></a>**REL-01-01**　日常执行 Backup、Restore、Sync、删除及无变化重试，检查操作后的调用 → [REL-01-01](READINESS-RELIABILITY.md#rel-01-01) · TEST-15、TEST-16、TEST-22
- <a id="old-rel-01-02"></a>**REL-01-02**　已有 Thread 可读但新增记录未生效，另测读取失败和删除结果不明 → [REL-01-03](READINESS-RELIABILITY.md#rel-01-03) · TEST-35
- <a id="old-rel-01-03"></a>**REL-01-03**　跨版本重启目标并调用真实工具 → [REL-01-01](READINESS-RELIABILITY.md#rel-01-01)、[RST-04-03](READINESS-RESTORE.md#rst-04-03) · TEST-10、TEST-16、TEST-38
- <a id="old-rel-02-01"></a>**REL-02-01**　Backup 或 Sync 发布后响应丢失，再次执行同一任务 → [REL-02-04](READINESS-RELIABILITY.md#rel-02-04) · TEST-34
- <a id="old-rel-02-02"></a>**REL-02-02**　从显式来源恢复中断时部分会话已验证，部分仅落盘或暂存，其他尚未导入 → [REL-02-01](READINESS-RELIABILITY.md#rel-02-01) · TEST-34
- <a id="old-rel-02-03"></a>**REL-02-03**　增量恢复写入期间中断，用户新增或继续会话后重试 → [REL-02-05](READINESS-RELIABILITY.md#rel-02-05) · TEST-11、TEST-34
- <a id="old-rel-02-04"></a>**REL-02-04**　Sync 远端已发布、本机尚未应用，期间另一设备又更新 → [REL-02-07](READINESS-RELIABILITY.md#rel-02-07) · TEST-34
- <a id="old-rel-02-05"></a>**REL-02-05**　分别在候选清单写完、引用条件更新失败、无引用变更的完成记录写入前后中断，并模拟成功响应丢失 → [REL-02-06](READINESS-RELIABILITY.md#rel-02-06)、[BKP-01-06](READINESS-BACKUP.md#bkp-01-06) · TEST-07
- <a id="old-rel-03-01"></a>**REL-03-01**　新版读旧 Snapshot，旧版遇未知格式，跨 Codex 版本恢复 → [REL-03-01](READINESS-RELIABILITY.md#rel-03-01)、[REL-03-02](READINESS-RELIABILITY.md#rel-03-02) · TEST-38
