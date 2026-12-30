# MED 媒体与附件验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-MEDIA.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-MEDIA.md#windows-用例)

[MED-01 备份中的关联资源](#med-01) · [MED-02 会话中的可用附件](#med-02)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。[旧样本](#旧样本追溯)只定位原范围，证据栏的旧号指向原记录，须核对适用断言后再判定。待补表示缺少已对齐的分项证据。

## MED-01

**备份中的关联资源** · [MED-01](../10-requirements/REQ-MEDIA.md#req-med-01)

**补证重点**　核对真实附件位置与内容、备份时已丢失的原图和正文路径隔离。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="med-01-01"></a>[MED-01-01](../10-requirements/REQ-MEDIA.md#med-01-01) 保存关联资源 | 正常 | 已确认部分路径 | 已有实测 | Core | [TEST-12](READINESS-RESTORE.md#test-12) | [原图读回与许可](evidence/MED-01-VERIFICATION.md#evidence-med-01-01) · [旧 BKP-02-02](evidence/BKP-02-VERIFICATION.md#sample-bkp-02-02)、[旧 MED-01-01](evidence/MED-01-VERIFICATION.md#sample-med-01-01)、[旧 MED-01-02](evidence/MED-01-VERIFICATION.md#sample-med-01-02) | — |
| <a id="med-01-02"></a>[MED-01-02](../10-requirements/REQ-MEDIA.md#med-01-02) 标明原图缺失 | 异常 | 待核实 | 旧证待核 | Core | [TEST-12](READINESS-RESTORE.md#test-12) | [旧 MED-01-03](evidence/MED-01-VERIFICATION.md#sample-med-01-03) | — |
| <a id="med-01-03"></a>[MED-01-03](../10-requirements/REQ-MEDIA.md#med-01-03) 限制资源采集 | 底线 | 待核实 | 待补证 | Core | [TEST-12](READINESS-RESTORE.md#test-12) | 待补 | — |

**原判定依据**　[Git 发布整合](evidence/MED-01-VERIFICATION.md#15-2026-12-27-git-发布整合) · [旧快照兼容复验](evidence/MED-01-VERIFICATION.md#14-2026-12-26-旧快照兼容) · [Mac 正式 Local 媒体](evidence/MED-01-VERIFICATION.md#10-2026-12-26-local-媒体往返)，外置、内嵌、缺失、拒权及损坏对照，预览和发布均支持[跨轮定位](evidence/MED-01-VERIFICATION.md#12-2026-12-26-跨轮定位)，生成图和工具附件为 Core 合成。 [LV01 macOS](evidence/MED-01-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[MED-01-01～03 资源读回](evidence/MED-01-VERIFICATION.md#7-2026-12-24-med01a-查询整合复验)覆盖离线按位置读图、逐引用缺口、确认缺失的 404 标记与遮盖副本重开。[Linux Core 预览](evidence/MED-01-VERIFICATION.md#8-2026-12-25-la06-内嵌媒体预览)5 处图片与 3 处工具附件归属、8 处缺口及非法引用拒绝。[LA07 组合复验](evidence/SEC-01-VERIFICATION.md#13-2026-12-25-la07-组合复验)覆盖内嵌及外置图片越权排除与换图失效

## MED-02

**会话中的可用附件** · [MED-02](../10-requirements/REQ-MEDIA.md#req-med-02)

**补证重点**　在接收宿主逐轮核对附件，归档后损坏不能降级成原图缺失占位。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="med-02-01"></a>[MED-02-01](../10-requirements/REQ-MEDIA.md#med-02-01) 还原附件 | 正常 | 待核实 | 旧证待核 | Codex | [TEST-12](READINESS-RESTORE.md#test-12) | [旧 MED-02-01](evidence/MED-02-VERIFICATION.md#sample-med-02-01)、[旧 MED-02-02](evidence/RST-04-VERIFICATION.md#sample-med-02-02) | — |
| <a id="med-02-02"></a>[MED-02-02](../10-requirements/REQ-MEDIA.md#med-02-02) 防止伪造恢复 | 底线 | 待核实 | 旧证待核 | Codex | [TEST-35](READINESS-BACKUP.md#test-35) | [旧 MED-02-01](evidence/MED-02-VERIFICATION.md#sample-med-02-01) | — |

**原判定依据**　[发布身份与逐轮来源](evidence/RST-04-VERIFICATION.md#12-2026-12-27-发布身份与逐轮来源) 原图及 404 所在轮次的来源与 A 有效首轮一致，撤销轮 ID 不存在 · [Mac 连续换机与三后端整合](evidence/RST-04-VERIFICATION.md#11-2026-12-27-三后端整合) 原图与已标记 404 随两次正式恢复进入回环输入，工具调用与结果配对，撤销轮未出现 · [Git 发布整合](evidence/MED-01-VERIFICATION.md#15-2026-12-27-git-发布整合) · [旧快照兼容复验](evidence/MED-01-VERIFICATION.md#14-2026-12-26-旧快照兼容) · [混合项目复验](evidence/MED-01-VERIFICATION.md#13-2026-12-26-项目恢复整合) · [Mac 正式 Local 媒体](evidence/MED-01-VERIFICATION.md#10-2026-12-26-local-媒体往返)，Fork、Revert 后断源恢复，重启回环核对图片及 404 顺序与内容。 [MED-02-01 K07](evidence/MED-02-VERIFICATION.md#5-2026-12-24-k07-历史判定整合复验) 通过合成有效轮次映射、已标记 404 原位恢复及模拟目标重开核验

## 旧样本追溯

按原始条件查阅历史记录。箭头指向需逐项核实的现行需求，末尾为原流程号。不得凭同号移交结论。

- <a id="old-med-01-01"></a>**MED-01-01**　内嵌、外置及混合记录，包含用户上传、生成图片与重复引用 → [MED-01-01](READINESS-MEDIA.md#med-01-01) · TEST-12
- <a id="old-med-01-02"></a>**MED-01-02**　工具结果、动态工具、Compacted 与 ReplaySource 引用 → [MED-01-01](READINESS-MEDIA.md#med-01-01)、[BKP-02-13](READINESS-BACKUP.md#bkp-02-13) · TEST-12
- <a id="old-med-01-03"></a>**MED-01-03**　缺图、占位 PNG、错误摘要、越权共享引用或非法指针 → [MED-01-02](READINESS-MEDIA.md#med-01-02) · TEST-12、TEST-35
- <a id="old-med-02-01"></a>**MED-02-01**　含图片的 Fork、Revert 及连续换机 → [MED-02-01](READINESS-MEDIA.md#med-02-01)、[MED-02-02](READINESS-MEDIA.md#med-02-02) · TEST-12
- <a id="old-med-02-02"></a>**MED-02-02**　重启目标后真实续聊再同步 → [MED-02-01](READINESS-MEDIA.md#med-02-01) · TEST-12
- <a id="old-med-02-03"></a>**MED-02-03**　外置、内嵌、重复引用和正文路径 → [MED-02-01](READINESS-MEDIA.md#med-02-01)、[MED-01-03](READINESS-MEDIA.md#med-01-03) · TEST-12
