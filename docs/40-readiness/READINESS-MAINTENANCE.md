# MNT 状态检查与维护验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-MAINTENANCE.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-MAINTENANCE.md#windows-用例)

[MNT-01 环境检查报告](#mnt-01) · [MNT-02 同步状态与差异](#mnt-02) · [MNT-03 修复后的会话映射](#mnt-03) · [MNT-04 容量与限制说明](#mnt-04)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。[旧样本](#旧样本追溯)只定位原范围，证据栏的旧号指向原记录，须核对适用断言后再判定。待补表示缺少已对齐的分项证据。

## MNT-01

**环境检查报告** · [MNT-01](../10-requirements/REQ-MAINTENANCE.md#req-mnt-01)

**补证重点**　未配置存储时检查宿主，比较探测前后原生及仓库状态，无依据时报告未知。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="mnt-01-01"></a>[MNT-01-01](../10-requirements/REQ-MAINTENANCE.md#mnt-01-01) 检查环境 | 正常 | 已实现 | 已有实测 | RPC | [TEST-14](#test-14) | [RPC 能力与零试写](evidence/MNT-01-VERIFICATION.md#mnt-rpc-20261230) | — |
| <a id="mnt-01-02"></a>[MNT-01-02](../10-requirements/REQ-MAINTENANCE.md#mnt-01-02) 禁止试写探测 | 底线 | 已实现 | 已有实测 | RPC | [TEST-14](#test-14) | [RPC 能力与零试写](evidence/MNT-01-VERIFICATION.md#mnt-rpc-20261230) | — |

**原判定依据**　[MNT-01-01](evidence/MNT-01-VERIFICATION.md#2-2026-12-24-f04) 已验证 Unix Provider 握手和模拟只读。[MNT-01-01、MNT-01-02](evidence/MNT-01-VERIFICATION.md#5-2026-12-24-mnt01a-握手复验) 通过 doctor 静态报告和只读样本对照，握手仅确认版本下限和连接，客户端开关不证明宿主方法可用

## MNT-02

**同步状态与差异** · [MNT-02](../10-requirements/REQ-MAINTENANCE.md#req-mnt-02)

**补证重点**　以独立成员清单核实分类和差异，在 Linux 复核断源重启、授权隔离及观察时间。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="mnt-02-01"></a>[MNT-02-01](../10-requirements/REQ-MAINTENANCE.md#mnt-02-01) 核对同版计数 | 正常 | 待核实 | 待补证 | RPC | [TEST-30](#test-30) | 待补 | — |
| <a id="mnt-02-02"></a>[MNT-02-02](../10-requirements/REQ-MAINTENANCE.md#mnt-02-02) 查看最近任务 | 正常 | 已实现 | 已有实测 | RPC | [TEST-30](#test-30) | [重启读回、摘要写入故障、项目恢复与同步接收开发验证](evidence/MNT-02-VERIFICATION.md#evidence-mnt-02-02) · [双确认取消与发布对照](evidence/MNT-02-VERIFICATION.md#diff-pair) | — |
| <a id="mnt-02-03"></a>[MNT-02-03](../10-requirements/REQ-MAINTENANCE.md#mnt-02-03) 分类准确 | 正常 | 待核实 | 待补证 | RPC | [TEST-30](#test-30) | 待补 | — |
| <a id="mnt-02-04"></a>[MNT-02-04](../10-requirements/REQ-MAINTENANCE.md#mnt-02-04) 同步差异 | 正常 | 已实现 | 通过 | RPC | [TEST-30](#test-30) | [逐会话差异](evidence/MNT-02-VERIFICATION.md#diff-local) · [排除来源与来源切换](evidence/MNT-02-VERIFICATION.md#diff-recheck) · [单向接收与双向汇合后续写](evidence/MNT-02-VERIFICATION.md#diff-echo) · [来源端或接收端新增其他项目及进程回收复验](evidence/MNT-02-VERIFICATION.md#diff-multi)（macOS Local 六例通过，[摘要整合复验](evidence/MNT-02-VERIFICATION.md#diff-recent)全量扩展 117 过，批次返修定向扩展 3 过，双确认返修定向扩展 5 过，未正式验收） | — |
| <a id="mnt-02-05"></a>[MNT-02-05](../10-requirements/REQ-MAINTENANCE.md#mnt-02-05) 离线查看 | 正常 | 已实现 | 已有实测 | CLI | [TEST-30](#test-30) | [断源重启和授权隔离](evidence/MNT-02-VERIFICATION.md#evidence-mnt-02-05)、[RPC 服务端禁写与出站计数](evidence/MNT-02-VERIFICATION.md#mnt-status-rpc-20261231) · [摘要隔离](evidence/MNT-02-VERIFICATION.md#mnt-offline-134) | — |
| <a id="mnt-02-06"></a>[MNT-02-06](../10-requirements/REQ-MAINTENANCE.md#mnt-02-06) 离线不冒充实时 | 异常 | 已实现 | 已有实测 | RPC | [TEST-30](#test-30) | [观察时效和数据集切换](evidence/MNT-02-VERIFICATION.md#evidence-mnt-02-06)、[断源复验](evidence/MNT-02-VERIFICATION.md#mnt-status-rpc-20261231) · [摘要隔离](evidence/MNT-02-VERIFICATION.md#mnt-offline-134) | — |
| <a id="mnt-02-07"></a>[MNT-02-07](../10-requirements/REQ-MAINTENANCE.md#mnt-02-07) 只读查询 | 底线 | 待核实 | 待补证 | RPC | [TEST-30](#test-30) | 待补 | — |
| <a id="mnt-02-08"></a>[MNT-02-08](../10-requirements/REQ-MAINTENANCE.md#mnt-02-08) 最近结果隔离 | 异常 | 待核实 | 待补证 | RPC | [TEST-30](#test-30) | 待补 | — |
| <a id="mnt-02-09"></a>[MNT-02-09](../10-requirements/REQ-MAINTENANCE.md#mnt-02-09) 未确认对象 | 异常 | 待核实 | 待补证 | RPC | [TEST-30](#test-30) | 待补 | — |

**原判定依据**　无同步差异及状态汇总

## MNT-03

**修复后的会话映射** · [MNT-03](../10-requirements/REQ-MAINTENANCE.md#req-mnt-03)

**补证重点**　真实宿主只重绑已确认的唯一目标，多候选及活动写入时检查未修改。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="mnt-03-01"></a>[MNT-03-01](../10-requirements/REQ-MAINTENANCE.md#mnt-03-01) 修复映射 | 正常 | 已实现 | 已有实测 | Codex | [TEST-14](#test-14) | [本机修复](evidence/MNT-03-VERIFICATION.md#evidence-mnt-03-01) · [复验](evidence/MNT-03-VERIFICATION.md#local-repair-2) · [第三轮](evidence/MNT-03-VERIFICATION.md#local-repair-3) · [第四轮](evidence/MNT-03-VERIFICATION.md#local-repair-4) | — |
| <a id="mnt-03-02"></a>[MNT-03-02](../10-requirements/REQ-MAINTENANCE.md#mnt-03-02) 候选不唯一 | 异常 | 已实现 | 已有实测 | Codex | [TEST-14](#test-14) | [本机修复](evidence/MNT-03-VERIFICATION.md#evidence-mnt-03-02) · [复验](evidence/MNT-03-VERIFICATION.md#local-repair-2) · [第三轮](evidence/MNT-03-VERIFICATION.md#local-repair-3) · [第四轮](evidence/MNT-03-VERIFICATION.md#local-repair-4) | — |

**当前范围**　本机显式登记、归档和内嵌资源，以及既有 Local 和独立包交接。缺少可信凭据、目标变化和关联冲突均暂停。

## MNT-04

**容量与限制说明** · [MNT-04](../10-requirements/REQ-MAINTENANCE.md#req-mnt-04)

**补证重点**　区分本机与仓库容量、估算与实测，超限后旧版仍可读。整仓迁移不参与判定。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="mnt-04-01"></a>[MNT-04-01](../10-requirements/REQ-MAINTENANCE.md#mnt-04-01) 说明容量 | 正常 | 已实现 | 已有实测 | RPC | [TEST-36](#test-36) | [Local 容量对账、不可读降级与同步锁复验](evidence/MNT-04-VERIFICATION.md#evidence-mnt-04-01) | — |
| <a id="mnt-04-02"></a>[MNT-04-02](../10-requirements/REQ-MAINTENANCE.md#mnt-04-02) 超限保护 | 异常 | 已实现 | 已有实测 | RPC | [TEST-36](#test-36) | [Local 限额、旧版读回与独立包写满](evidence/MNT-04-VERIFICATION.md#evidence-mnt-04-02)、[单项目标记与首批写满复验](evidence/MNT-04-VERIFICATION.md#quota-recheck)、[新设备接入](evidence/MNT-04-VERIFICATION.md#quota-join) | — |

**判定依据**　已验证 macOS Local 用量与写入限额。可用空间未知时不作保证，Linux 和正式验收待补。

## 取证场景

- <a id="test-14"></a>**TEST-14 无备份的本机会话修复**（宿主，P0）　清空实验映射，取消再重绑，重启核对唯一归属。另测过滤、错绑、复制标记、只读存储及无远端检查。
- <a id="test-30"></a>**TEST-30 离线状态与差异预览**（受控，P1）　离线无缓存与过期缓存均观察网络。固定版本比对汇总、差异与预演，失败后重启连读两次并切换数据集。
- <a id="test-36"></a>**TEST-36 历史版本与容量预期**（受控，P1）　共享资源去掉一处引用，保护到期后保存无关变化，比较容量与历史可读性。另验单文件和仓库限额以下、等于、超过及未知额度，独立包写满后重开旧版，核对引用、摘要和缺项，释放空间后重试。

## 仓库迁移储备

[候选设计](../30-designs/MIGRATION-DESIGN.md)未执行，不计入当前交付。MIG-01 沿用导出或换址，MIG-02 核对源变化、目标非空或 LFS 缺失时拒写，MIG-03 断开 Git 与 LFS 后核对 S3 的全部设备、历史及删除依据。MIG-04 已退出。

MIG-05 仅在实验中以 100 GiB 总量、6 GiB 单文件、不可压缩内容和小文件测试 2 GiB 分包及条目 N、N+1 边界，逐包打开 ZIP，核对重组摘要与暂存峰值。MIG-06 缺包、分块损坏、异常清单及越界路径须定位且不误报完成。MIG-07 分别中断导出与还原并写满磁盘，重试仅复用已验证部分。

## 旧样本追溯

按原始条件查阅历史记录。箭头指向需逐项核实的现行需求，末尾为原流程号。不得凭同号移交结论。

- <a id="old-mnt-01-01"></a>**MNT-01-01**　首次安装无远端，运行 doctor、inspect 和 repair --dry-run → [MNT-01-01](READINESS-MAINTENANCE.md#mnt-01-01) · TEST-14
- <a id="old-mnt-01-02"></a>**MNT-01-02**　仅凭读取无法确认条件发布，或原生会话发生 Revert → [MNT-01-02](READINESS-MAINTENANCE.md#mnt-01-02) · TEST-14
- <a id="old-mnt-02-01"></a>**MNT-02-01**　分别在无缓存、有旧缓存和远端不可达时查询状态 → [MNT-02-06](READINESS-MAINTENANCE.md#mnt-02-06)、[MNT-02-05](READINESS-MAINTENANCE.md#mnt-02-05) · TEST-30
- <a id="old-mnt-02-02"></a>**MNT-02-02**　双端追加、分叉、删除与修改并存，另有缺失媒体 → [MNT-02-01](READINESS-MAINTENANCE.md#mnt-02-01)、[MNT-02-07](READINESS-MAINTENANCE.md#mnt-02-07) · TEST-30
- <a id="old-mnt-02-03"></a>**MNT-02-03**　先成功再失败，重启查询结果，再切换数据集 → [MNT-02-02](READINESS-MAINTENANCE.md#mnt-02-02)、[MNT-02-08](READINESS-MAINTENANCE.md#mnt-02-08) · TEST-30
- <a id="old-mnt-02-04"></a>**MNT-02-04**　同范围 80 条已协调原文、20 条仅有遮盖表示，必需发布成功。另测同版原文和观察缺失 → [MNT-02-03](READINESS-MAINTENANCE.md#mnt-02-03) · TEST-30
- <a id="old-mnt-03-01"></a>**MNT-03-01**　本机映射丢失，服务能提供唯一可信的现存目标 → [MNT-03-01](READINESS-MAINTENANCE.md#mnt-03-01) · TEST-14
- <a id="old-mnt-03-02"></a>**MNT-03-02**　分别模拟归档过滤、已知删除、活动写入、依赖缺失及多个历史候选 → [MNT-03-02](READINESS-MAINTENANCE.md#mnt-03-02) · TEST-14
- <a id="old-mnt-03-03"></a>**MNT-03-03**　关联存在但目标错绑或 Fork 复制标记 → [MNT-03-02](READINESS-MAINTENANCE.md#mnt-03-02) · TEST-14
- <a id="old-mnt-04-01"></a>**MNT-04-01**　多个快照共享 Segment 和 Asset，分别模拟后端报告用量、仅能估算及无权限 → [MNT-04-01](READINESS-MAINTENANCE.md#mnt-04-01) · TEST-36
- <a id="old-mnt-04-02"></a>**MNT-04-02**　删除会话并等待回收站条目到期，分别检查 Git 历史和其他快照引用 → [MNT-04-01](READINESS-MAINTENANCE.md#mnt-04-01) · TEST-36
- <a id="old-mnt-04-03"></a>**MNT-04-03**　整仓迁移储备，未纳入本期 · 储备，首版不验收
- <a id="old-mnt-04-04"></a>**MNT-04-04**　后端单文件限额、仓库配额临界及额度未知 → [MNT-04-02](READINESS-MAINTENANCE.md#mnt-04-02) · TEST-36
