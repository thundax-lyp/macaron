# CFG 配置与凭证验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-CONFIGURATION.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-CONFIGURATION.md#windows-用例)

[CFG-01 已验证的存储配置](#cfg-01) · [CFG-02 本机凭证交付结果](#cfg-02)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。待补证表示缺少已对齐的分项证据。

## CFG-01

**已验证的存储配置** · [CFG-01](../10-requirements/REQ-CONFIGURATION.md#req-cfg-01)

[设计依据](../30-designs/DESIGN.md#开发版-local-路径) · **补证重点**　两台独立 PC 通过真实产品入口访问同一 Local 目录，保留挂载条件、数据集标识和拒写前后的引用。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="cfg-01-01"></a>[CFG-01-01](../10-requirements/REQ-CONFIGURATION.md#cfg-01-01) 新建存储 | 正常 | 已确认部分路径 | 已有实测 | RPC | [空目标初始化与配置落盘](../../crates/macaron-runtime/src/config/setup/configuration.rs) | [TEST-01](READINESS-ENTRY.md#test-01) | [新建存储](evidence/CFG-01-VERIFICATION.md#evidence-cfg-01-01) | — |
| <a id="cfg-01-02"></a>[CFG-01-02](../10-requirements/REQ-CONFIGURATION.md#cfg-01-02) 加入存储 | 正常 | 已确认部分路径 | 已有实测 | RPC | [已有数据集绑定](../../crates/macaron-runtime/src/config/setup/configuration.rs) | [TEST-01](READINESS-ENTRY.md#test-01) | [加入存储](evidence/CFG-01-VERIFICATION.md#evidence-cfg-01-02) | — |
| <a id="cfg-01-03"></a>[CFG-01-03](../10-requirements/REQ-CONFIGURATION.md#cfg-01-03) 双机共用存储 | 正常 | 部分实现 | 待补证 | 宿主 | [加入可读回设备发布，但共享挂载受文件系统限制](../../crates/macaron-runtime/src/config/setup/configuration.rs) | [TEST-15](READINESS-SYNC.md#test-15) | [同机加入不计双机，缺两台 PC 直接读回同一发布](evidence/CFG-01-VERIFICATION.md#evidence-cfg-01-03) | — |
| <a id="cfg-01-04"></a>[CFG-01-04](../10-requirements/REQ-CONFIGURATION.md#cfg-01-04) 保留原绑定 | 异常 | 已确认部分路径 | 已有实测 | RPC | [配置锁与旧值复核，并发切换失败后的重开待验](../../crates/macaron-runtime/src/config/setup.rs) | [TEST-37](READINESS-SELECTION.md#test-37) | [保留原绑定](evidence/CFG-01-VERIFICATION.md#evidence-cfg-01-04) | — |
| <a id="cfg-01-05"></a>[CFG-01-05](../10-requirements/REQ-CONFIGURATION.md#cfg-01-05) 防止误初始化 | 底线 | 已确认部分路径 | 已有实测 | RPC | [初始化前核对目录状态](../../crates/macaron-runtime/src/config/setup/configuration.rs) | [TEST-01](READINESS-ENTRY.md#test-01) | [防止误初始化](evidence/CFG-01-VERIFICATION.md#evidence-cfg-01-05) | — |
| <a id="cfg-01-06"></a>[CFG-01-06](../10-requirements/REQ-CONFIGURATION.md#cfg-01-06) 隔离配置与发布 | 底线 | 已确认部分路径 | 已有实测 | RPC | [配置路径与备份入口分开](../../crates/macaron-app-server/src/in_process/setup.rs) | [TEST-01](READINESS-ENTRY.md#test-01) | [隔离配置与发布](evidence/CFG-01-VERIFICATION.md#evidence-cfg-01-06) | — |
| <a id="cfg-01-07"></a>[CFG-01-07](../10-requirements/REQ-CONFIGURATION.md#cfg-01-07) 拒绝不安全同步 | 底线 | 已实现 | 已有实测 | RPC | [同步先取得独占锁并核实可写条件，读取独立授权版本](../../crates/macaron-adapters/src/storage/local/checks.rs) | [TEST-15](READINESS-SYNC.md#test-15) | [持共享锁时拒绝同步，引用不变且遮盖版仍可读](evidence/CFG-01-VERIFICATION.md#evidence-cfg-01-07) | — |

## CFG-02

**本机凭证交付结果** · [CFG-02](../10-requirements/REQ-CONFIGURATION.md#req-cfg-02)

[设计依据](../30-designs/DESIGN.md#32-存储保密与服务凭证) · **补证重点**　用隔离服务凭证验证复用、取消、超时、重放及进程回收。Local 无凭证路径不证明服务交接。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="cfg-02-01"></a>[CFG-02-01](../10-requirements/REQ-CONFIGURATION.md#cfg-02-01) 复用凭证 | 正常 | 已确认部分路径 | 已有实测 | RPC | [按目标访问系统凭证库](../../crates/macaron-adapters/src/credential.rs) | [TEST-01](READINESS-ENTRY.md#test-01) | [复用凭证](evidence/CFG-02-VERIFICATION.md#evidence-cfg-02-01) | — |
| <a id="cfg-02-02"></a>[CFG-02-02](../10-requirements/REQ-CONFIGURATION.md#cfg-02-02) 本机交付秘密 | 正常 | 已确认部分路径 | 已有实测 | 入口 | [临时页面交付](../../crates/macaron-web-server/src/credential.rs) | [TEST-01](READINESS-ENTRY.md#test-01) | [本机交付秘密](evidence/CFG-02-VERIFICATION.md#evidence-cfg-02-02) | — |
| <a id="cfg-02-03"></a>[CFG-02-03](../10-requirements/REQ-CONFIGURATION.md#cfg-02-03) 回收临时服务 | 正常 | 已确认部分路径 | 已有实测 | 入口 | [取消、停止与释放](../../crates/macaron-web-server/src/credential.rs) | [TEST-01](READINESS-ENTRY.md#test-01) | [回收临时服务](evidence/CFG-02-VERIFICATION.md#evidence-cfg-02-03) | — |
| <a id="cfg-02-04"></a>[CFG-02-04](../10-requirements/REQ-CONFIGURATION.md#cfg-02-04) 防止凭证外泄 | 底线 | 已确认部分路径 | 已有实测 | RPC | [原生提示与非交互拒绝](../../crates/macaron/src/bootstrap.rs) | [TEST-01](READINESS-ENTRY.md#test-01) | [防止凭证外泄](evidence/CFG-02-VERIFICATION.md#evidence-cfg-02-04) | — |
| <a id="cfg-02-05"></a>[CFG-02-05](../10-requirements/REQ-CONFIGURATION.md#cfg-02-05) 取消或超时 | 异常 | 已确认部分路径 | 已有实测 | RPC | [过期和取消后终止服务](../../crates/macaron-web-server/src/credential.rs) | [TEST-01](READINESS-ENTRY.md#test-01) | [取消或超时](evidence/CFG-02-VERIFICATION.md#evidence-cfg-02-05) | — |
| <a id="cfg-02-06"></a>[CFG-02-06](../10-requirements/REQ-CONFIGURATION.md#cfg-02-06) 一次性访问 | 异常 | 已确认部分路径 | 已有实测 | RPC | [一次性请求状态](../../crates/macaron-web-server/src/credential.rs) | [TEST-01](READINESS-ENTRY.md#test-01) | [一次性访问](evidence/CFG-02-VERIFICATION.md#evidence-cfg-02-06) | — |

## 复测条件与适用需求

以下条件用于复测，按所列需求分别核对结果。

- 从 Skill 配置三种存储，分别复用已有凭证和请求新凭证 → [CFG-01-01](READINESS-CONFIGURATION.md#cfg-01-01)、[CFG-01-02](READINESS-CONFIGURATION.md#cfg-01-02) · TEST-01
- 分别测试空目标、已有可读仓库、未知非空目标、无读取权限及缺少条件发布能力 → [CFG-01-04](READINESS-CONFIGURATION.md#cfg-01-04)、[CFG-01-05](READINESS-CONFIGURATION.md#cfg-01-05)、[CFG-01-07](READINESS-CONFIGURATION.md#cfg-01-07) · TEST-01
- 使用需认证的存储服务，换源及更新服务凭证，检查授权重放及信息泄露 → [CFG-02-01](READINESS-CONFIGURATION.md#cfg-02-01)、[CFG-02-02](READINESS-CONFIGURATION.md#cfg-02-02) · TEST-01、TEST-37
- 取消、闲置超时、终止 CLI，另有独立 Web 及 App 正在运行 → [CFG-02-05](READINESS-CONFIGURATION.md#cfg-02-05) · TEST-01
- 无人值守任务缺少凭证或授权 → [AUT-02-04](READINESS-AUTOMATION.md#aut-02-04) · TEST-01
- 自动开页失败、无本机浏览器、无人值守 → [CFG-02-04](READINESS-CONFIGURATION.md#cfg-02-04) · TEST-01、TEST-38
