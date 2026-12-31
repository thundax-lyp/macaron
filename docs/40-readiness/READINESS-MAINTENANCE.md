# MNT 状态检查与维护验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-MAINTENANCE.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-MAINTENANCE.md#windows-用例)

[MNT-01 环境检查报告](#mnt-01) · [MNT-02 同步状态与差异](#mnt-02) · [MNT-03 修复后的会话映射](#mnt-03) · [MNT-04 容量与限制说明](#mnt-04)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。待补证表示缺少已对齐的分项证据。

## MNT-01

**环境检查报告** · [MNT-01](../10-requirements/REQ-MAINTENANCE.md#req-mnt-01)

[设计依据](../30-designs/DESIGN.md#52-独立只读入口) · **补证重点**　未配置存储时检查宿主，比较探测前后原生及仓库状态，无依据时报告未知。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="mnt-01-01"></a>[MNT-01-01](../10-requirements/REQ-MAINTENANCE.md#mnt-01-01) 检查环境 | 正常 | 已实现 | 已有实测 | RPC | [程序、目录与宿主探测](../../crates/macaron-app-server/src/in_process/doctor.rs) | [TEST-14](#test-14) | [检查环境](evidence/MNT-01-VERIFICATION.md#evidence-mnt-01-01) | — |
| <a id="mnt-01-02"></a>[MNT-01-02](../10-requirements/REQ-MAINTENANCE.md#mnt-01-02) 禁止试写探测 | 底线 | 已实现 | 已有实测 | RPC | [无法只读核实的写能力报告未知](../../crates/macaron-app-server/src/in_process/doctor.rs) | [TEST-14](#test-14) | [禁止试写探测](evidence/MNT-01-VERIFICATION.md#evidence-mnt-01-02) | — |

## MNT-02

**同步状态与差异** · [MNT-02](../10-requirements/REQ-MAINTENANCE.md#req-mnt-02)

[设计依据](../30-designs/DESIGN.md#52-独立只读入口) · **补证重点**　以独立成员清单核实分类和差异，在 Linux 复核断源重启、授权隔离及观察时间。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="mnt-02-01"></a>[MNT-02-01](../10-requirements/REQ-MAINTENANCE.md#mnt-02-01) 核对同版计数 | 正常 | 已实现 | 已有实测 | CLI | [同次观察的分类与分页](../../crates/macaron-runtime/src/config/recent.rs) | [TEST-30](#test-30) | [逐页复算、双端变化、删除与修改并存、刷新与撤权](evidence/MNT-02-VERIFICATION.md#evidence-mnt-02-01) | — |
| <a id="mnt-02-02"></a>[MNT-02-02](../10-requirements/REQ-MAINTENANCE.md#mnt-02-02) 查看最近任务 | 正常 | 已实现 | 已有实测 | RPC | [最近任务脱敏与持久化](../../crates/macaron-runtime/src/config/recent.rs) | [TEST-30](#test-30) | [查看最近任务](evidence/MNT-02-VERIFICATION.md#evidence-mnt-02-02) | — |
| <a id="mnt-02-03"></a>[MNT-02-03](../10-requirements/REQ-MAINTENANCE.md#mnt-02-03) 分类准确 | 正常 | 已实现 | 已有实测 | CLI | [逐成员复核原文与共同版本](../../crates/macaron-runtime/src/sync/sources/first/classification.rs) | [TEST-30](#test-30) | [混合样本、暂停后基线、续写与改名读回](evidence/MNT-02-VERIFICATION.md#evidence-mnt-02-03)及[重叠变化、归档确认与重新备份](evidence/MNT-02-VERIFICATION.md#mnt-02-03-overlap)、[多来源接收断言与读回](evidence/MNT-02-VERIFICATION.md#mnt-02-03-multi) | — |
| <a id="mnt-02-04"></a>[MNT-02-04](../10-requirements/REQ-MAINTENANCE.md#mnt-02-04) 同步差异 | 正常 | 已实现 | 通过 | RPC | [按观察版本判定会话差异](../../crates/macaron-runtime/src/sync/sources/observation.rs) | [TEST-30](#test-30) | [同步差异](evidence/MNT-02-VERIFICATION.md#evidence-mnt-02-04) | — |
| <a id="mnt-02-05"></a>[MNT-02-05](../10-requirements/REQ-MAINTENANCE.md#mnt-02-05) 离线查看 | 正常 | 已实现 | 已有实测 | CLI | [本机离线读取](../../crates/macaron-runtime/src/config/recent.rs) | [TEST-30](#test-30) | [离线查看](evidence/MNT-02-VERIFICATION.md#evidence-mnt-02-05) | — |
| <a id="mnt-02-06"></a>[MNT-02-06](../10-requirements/REQ-MAINTENANCE.md#mnt-02-06) 离线不冒充实时 | 异常 | 已实现 | 已有实测 | RPC | [区分过期观察和未知](../../crates/macaron-runtime/src/config/recent.rs) | [TEST-30](#test-30) | [离线不冒充实时](evidence/MNT-02-VERIFICATION.md#evidence-mnt-02-06) | — |
| <a id="mnt-02-07"></a>[MNT-02-07](../10-requirements/REQ-MAINTENANCE.md#mnt-02-07) 只读查询 | 底线 | 已确认部分路径 | 已有实测 | RPC | [只读差异与观察缓存，基线不变待验](../../crates/macaron-runtime/src/sync/sources.rs) | [TEST-30](#test-30) | [只读查询](evidence/MNT-02-VERIFICATION.md#evidence-mnt-02-07) | — |
| <a id="mnt-02-08"></a>[MNT-02-08](../10-requirements/REQ-MAINTENANCE.md#mnt-02-08) 最近结果隔离 | 异常 | 已确认部分路径 | 已有实测 | RPC | [校验设备及数据集范围](../../crates/macaron-runtime/src/config/recent.rs) | [TEST-30](#test-30) | [最近结果隔离](evidence/MNT-02-VERIFICATION.md#evidence-mnt-02-08) | — |
| <a id="mnt-02-09"></a>[MNT-02-09](../10-requirements/REQ-MAINTENANCE.md#mnt-02-09) 未确认对象 | 异常 | 已确认部分路径 | 已有实测 | RPC | [仅收录有可靠依据的未完成成员](../../crates/macaron-runtime/src/config/recent.rs) | [TEST-30](#test-30) | [未确认对象](evidence/MNT-02-VERIFICATION.md#evidence-mnt-02-09) | — |

## MNT-03

**修复后的会话映射** · [MNT-03](../10-requirements/REQ-MAINTENANCE.md#req-mnt-03)

[设计依据](../30-designs/DESIGN.md#14-本机会话修复) · **补证重点**　真实宿主只重绑已确认的唯一目标，多候选及活动写入时检查未修改。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="mnt-03-01"></a>[MNT-03-01](../10-requirements/REQ-MAINTENANCE.md#mnt-03-01) 修复映射 | 正常 | 已实现 | 已有实测 | Codex | [核对候选后重绑](../../crates/macaron-runtime/src/restore/repair.rs) | [TEST-14](#test-14) | [修复映射](evidence/MNT-03-VERIFICATION.md#evidence-mnt-03-01) | — |
| <a id="mnt-03-02"></a>[MNT-03-02](../10-requirements/REQ-MAINTENANCE.md#mnt-03-02) 候选不唯一 | 异常 | 已实现 | 已有实测 | Codex | [交接目标消歧](../../crates/macaron-runtime/src/restore/repair/handoff.rs) | [TEST-14](#test-14) | [候选不唯一](evidence/MNT-03-VERIFICATION.md#evidence-mnt-03-02) | — |

**当前范围**　本机显式登记、归档和内嵌资源，以及既有 Local 和独立包交接。缺少可信凭据、目标变化和关联冲突均暂停。

## MNT-04

**容量与限制说明** · [MNT-04](../10-requirements/REQ-MAINTENANCE.md#req-mnt-04)

[设计依据](../30-designs/DESIGN.md#42-仓库用量) · **补证重点**　区分本机与仓库容量、估算与实测，超限后旧版仍可读。整仓迁移不参与判定。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="mnt-04-01"></a>[MNT-04-01](../10-requirements/REQ-MAINTENANCE.md#mnt-04-01) 说明容量 | 正常 | 已实现 | 已有实测 | RPC | [区分本机与仓库范围](../../crates/macaron-runtime/src/config/setup/capacity.rs) | [TEST-36](#test-36) | [说明容量](evidence/MNT-04-VERIFICATION.md#evidence-mnt-04-01) | — |
| <a id="mnt-04-02"></a>[MNT-04-02](../10-requirements/REQ-MAINTENANCE.md#mnt-04-02) 超限保护 | 异常 | 已实现 | 已有实测 | RPC | [受限写入和上限检查](../../crates/macaron-adapters/src/storage/local/limits.rs) | [TEST-36](#test-36) | [超限保护](evidence/MNT-04-VERIFICATION.md#evidence-mnt-04-02) | — |

**判定依据**　已验证 macOS Local 用量与写入限额。可用空间未知时不作保证，Linux 和正式验收待补。

## 取证场景

- <a id="test-14"></a>**TEST-14 无备份的本机会话修复**（宿主，P0）　清空实验映射，取消再重绑，重启核对唯一归属。另测过滤、错绑、复制标记、只读存储及无远端检查。
- <a id="test-30"></a>**TEST-30 离线状态与差异预览**（受控，P1）　离线无缓存与过期缓存均观察网络。固定版本比对汇总、差异与预演，失败后重启连读两次并切换数据集。
- <a id="test-36"></a>**TEST-36 历史版本与容量预期**（受控，P1）　共享资源去掉一处引用，保护到期后保存无关变化，比较容量与历史可读性。另验单文件和仓库限额以下、等于、超过及未知额度，独立包写满后重开旧版，核对引用、摘要和缺项，释放空间后重试。

## 仓库迁移储备

[候选设计](../30-designs/MIGRATION-DESIGN.md)未执行，不计入当前交付。MIG-01 沿用导出或换址，MIG-02 核对源变化、目标非空或 LFS 缺失时拒写，MIG-03 断开 Git 与 LFS 后核对 S3 的全部设备、历史及删除依据。MIG-04 已退出。

MIG-05 仅在实验中以 100 GiB 总量、6 GiB 单文件、不可压缩内容和小文件测试 2 GiB 分包及条目 N、N+1 边界，逐包打开 ZIP，核对重组摘要与暂存峰值。MIG-06 缺包、分块损坏、异常清单及越界路径须定位且不误报完成。MIG-07 分别中断导出与还原并写满磁盘，重试仅复用已验证部分。

## 复测条件与适用需求

以下条件用于复测，按所列需求分别核对结果。

- 首次安装无远端，运行 doctor、inspect 和 repair --dry-run → [MNT-01-01](READINESS-MAINTENANCE.md#mnt-01-01) · TEST-14
- 仅凭读取无法确认条件发布，或原生会话发生 Revert → [MNT-01-02](READINESS-MAINTENANCE.md#mnt-01-02) · TEST-14
- 分别在无缓存、有旧缓存和远端不可达时查询状态 → [MNT-02-06](READINESS-MAINTENANCE.md#mnt-02-06)、[MNT-02-05](READINESS-MAINTENANCE.md#mnt-02-05) · TEST-30
- 双端追加、分叉、删除与修改并存，另有缺失媒体 → [MNT-02-01](READINESS-MAINTENANCE.md#mnt-02-01)、[MNT-02-07](READINESS-MAINTENANCE.md#mnt-02-07) · TEST-30
- 先成功再失败，重启查询结果，再切换数据集 → [MNT-02-02](READINESS-MAINTENANCE.md#mnt-02-02)、[MNT-02-08](READINESS-MAINTENANCE.md#mnt-02-08) · TEST-30
- 同范围 80 条已协调原文、20 条仅有遮盖表示，必需发布成功。另测同版原文和观察缺失 → [MNT-02-03](READINESS-MAINTENANCE.md#mnt-02-03) · TEST-30
- 本机映射丢失，服务能提供唯一可信的现存目标 → [MNT-03-01](READINESS-MAINTENANCE.md#mnt-03-01) · TEST-14
- 分别模拟归档过滤、已知删除、活动写入、依赖缺失及多个历史候选 → [MNT-03-02](READINESS-MAINTENANCE.md#mnt-03-02) · TEST-14
- 关联存在但目标错绑或 Fork 复制标记 → [MNT-03-02](READINESS-MAINTENANCE.md#mnt-03-02) · TEST-14
- 多个快照共享 Segment 和 Asset，分别模拟后端报告用量、仅能估算及无权限 → [MNT-04-01](READINESS-MAINTENANCE.md#mnt-04-01) · TEST-36
- 删除会话并等待回收站条目到期，分别检查 Git 历史和其他快照引用 → [MNT-04-01](READINESS-MAINTENANCE.md#mnt-04-01) · TEST-36

- 后端单文件限额、仓库配额临界及额度未知 → [MNT-04-02](READINESS-MAINTENANCE.md#mnt-04-02) · TEST-36
