# DEV 设备与运行环境验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-DEVICE.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-DEVICE.md#windows-用例)

[DEV-01 设备身份与来源记录](#dev-01) · [DEV-02 本机环境与任务时间](#dev-02)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。待补证表示缺少已对齐的分项证据。

## DEV-01

**设备身份与来源记录** · [DEV-01](../10-requirements/REQ-DEVICE.md#req-dev-01)

[设计依据](../30-designs/DATA-MODEL-DESIGN.md#1-对象及版本关系) · **补证重点**　改名、重装和转存分别读回设备身份及来源。不复用原机写入权限。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="dev-01-01"></a>[DEV-01-01](../10-requirements/REQ-DEVICE.md#dev-01-01) 保持设备身份 | 正常 | 已确认部分路径 | 已有实测 | Core | [重开与改名沿用设备标识](../../crates/macaron-runtime/src/config/identity.rs) | [TEST-03](READINESS-SELECTION.md#test-03) | [保持设备身份](evidence/DEV-01-VERIFICATION.md#evidence-dev-01-01) | — |
| <a id="dev-01-02"></a>[DEV-01-02](../10-requirements/REQ-DEVICE.md#dev-01-02) 标明来源 | 正常 | 已确认部分路径 | 已有实测 | Core | [保留轮次来源，Web 中转待验](../../crates/macaron-core/src/session.rs) | [TEST-03](READINESS-SELECTION.md#test-03) | [标明来源](evidence/DEV-01-VERIFICATION.md#evidence-dev-01-02) | — |
| <a id="dev-01-03"></a>[DEV-01-03](../10-requirements/REQ-DEVICE.md#dev-01-03) 重装身份 | 正常 | 已确认部分路径 | 已有实测 | Core | [初始化生成设备身份](../../crates/macaron-runtime/src/config/identity.rs) | [TEST-03](READINESS-SELECTION.md#test-03) | [重装身份](evidence/DEV-01-VERIFICATION.md#evidence-dev-01-03) | — |
| <a id="dev-01-04"></a>[DEV-01-04](../10-requirements/REQ-DEVICE.md#dev-01-04) 防止身份接管 | 异常 | 已确认部分路径 | 已有实测 | Core | [设备引用按 UUID 隔离](../../crates/macaron-runtime/src/config/identity.rs) | [TEST-03](READINESS-SELECTION.md#test-03) | [防止身份接管](evidence/DEV-01-VERIFICATION.md#evidence-dev-01-04) | — |
| <a id="dev-01-05"></a>[DEV-01-05](../10-requirements/REQ-DEVICE.md#dev-01-05) 未知来源 | 异常 | 已实现 | 已有实测 | CLI | [首轮回执与版本内容复核](../../crates/macaron-runtime/src/session/origin.rs) | [TEST-03](READINESS-SELECTION.md#test-03) | [直存、中转、补证与冲突读回](evidence/DEV-01-VERIFICATION.md#evidence-dev-01-05) | — |

## DEV-02

**本机环境与任务时间** · [DEV-02](../10-requirements/REQ-DEVICE.md#req-dev-02)

[设计依据](../30-designs/DESIGN.md#25-任务结果与错误反馈) · **补证重点**　同一数据集对照成功、无变化、预览及失败的本机时间，跨机检查运行环境保持本机配置。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="dev-02-01"></a>[DEV-02-01](../10-requirements/REQ-DEVICE.md#dev-02-01) 记录完整成功 | 正常 | 已确认部分路径 | 已有实测 | Core | [分设备与数据集保存各操作时间](../../crates/macaron-runtime/src/config/recent.rs) | [TEST-30](READINESS-MAINTENANCE.md#test-30) | [CLI 重启、身份隔离与成员核实](evidence/MNT-02-VERIFICATION.md#mnt-02-02-repair-20261230) | — |
| <a id="dev-02-02"></a>[DEV-02-02](../10-requirements/REQ-DEVICE.md#dev-02-02) 保留上次成功时间 | 底线 | 已确认部分路径 | 已有实测 | Core | [失败仅更新最近结果](../../crates/macaron-runtime/src/config/recent.rs) | [TEST-30](READINESS-MAINTENANCE.md#test-30) | [部分接收后保留成功时间](evidence/MNT-02-VERIFICATION.md#mnt-02-02-sync-20261230) | — |
| <a id="dev-02-03"></a>[DEV-02-03](../10-requirements/REQ-DEVICE.md#dev-02-03) 保留本机环境 | 底线 | 已确认部分路径 | 已有实测 | Core | [使用目标宿主配置创建会话](../../crates/macaron-adapters/src/provider/mod.rs) | [TEST-25](READINESS-PROJECT.md#test-25) | [目标配置不变，账号、权限和插件待验](evidence/RST-04-VERIFICATION.md#local-restore-isolation) | — |

## 复测条件与适用需求

以下条件用于复测，按所列需求分别核对结果。

- 两台同名设备分别保存，随后改名、重复 Store 并跨设备 Restore → [DEV-01-01](READINESS-DEVICE.md#dev-01-01) · TEST-03、TEST-31
- A 直存、B 恢复续聊再存、C 重开。对照保存设备和原始来源，无证时标未知，独立导入 A 的首轮回执后复读同一版本，核对保存者不变、冲突时回到未知 → [DEV-01-05](#dev-01-05) · TEST-03
- 本机 Web 向远端存储保存，另一台设备转发删除记录及已有分支版本 → [DEV-01-02](READINESS-DEVICE.md#dev-01-02)、[DEV-01-05](READINESS-DEVICE.md#dev-01-05) · TEST-03、TEST-31
- 首次初始化、升级、改名，再模拟本机身份丢失后同名重装 → [DEV-01-03](READINESS-DEVICE.md#dev-01-03) · TEST-03、TEST-38
- 新 UUID B 重新授权后读取旧 UUID A 的快照，恢复并首次发布 → [DEV-01-04](READINESS-DEVICE.md#dev-01-04)、[RST-02-05](READINESS-RESTORE.md#rst-02-05) · TEST-03、TEST-10
- 尝试用旧 UUID 指定本机身份或用来源 UUID 作为发布目标 → [DEV-01-04](READINESS-DEVICE.md#dev-01-04) · TEST-03
- 完成备份、恢复和同步，再执行无变化 Sync、预览、失败及部分成功任务 → [DEV-02-01](READINESS-DEVICE.md#dev-02-01)、[DEV-02-02](READINESS-DEVICE.md#dev-02-02) · TEST-15、TEST-30
- 切换数据集、跨设备恢复并离线查看 status → [DEV-02-01](READINESS-DEVICE.md#dev-02-01)、[MNT-02-08](READINESS-MAINTENANCE.md#mnt-02-08) · TEST-37
- 两台设备使用不同模型、权限和技能，源会话包含工具调用、指令和结果。执行备份、恢复和双向同步 → [DEV-02-03](READINESS-DEVICE.md#dev-02-03) · TEST-10、TEST-16、TEST-25
