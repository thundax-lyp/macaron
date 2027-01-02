# ENT 产品入口与交互验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-ENTRY.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-ENTRY.md#windows-用例)

[ENT-01 可用的产品入口](#ent-01) · [ENT-02 任务结果与退出状态](#ent-02) · [ENT-03 已确认的操作决定](#ent-03)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。待补证表示缺少已对齐的分项证据。

## ENT-01

**可用的产品入口** · [ENT-01](../10-requirements/REQ-ENTRY.md#req-ent-01)

[设计依据](../30-designs/DESIGN.md#22-plugin-执行边界) · **补证重点**　正式插件两种安装渠道分别检查版本定位、取消与不兼容程序隔离，模拟入口不能代替宿主安装。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="ent-01-01"></a>[ENT-01-01](../10-requirements/REQ-ENTRY.md#ent-01-01) 调用产品 | 正常 | 已实现 | 已有实测 | 入口 | [Skill 逐次探测，复核文件身份后调用解析目标](../../plugins/macaron-session-sync/skills/session-sync/SKILL.md) | [TEST-01](#test-01) | [调用产品](evidence/ENT-01-VERIFICATION.md#evidence-ent-01-01) | — |
| <a id="ent-01-02"></a>[ENT-01-02](../10-requirements/REQ-ENTRY.md#ent-01-02) 补装程序 | 正常 | 已实现 | 已有实测 | 入口 | [发布材料绑定](../../scripts/build/plugin.mjs)与[授权补装、同会话复检](../../plugins/macaron-session-sync/skills/session-sync/SKILL.md) | [TEST-01](#test-01) | [补装程序](evidence/ENT-01-VERIFICATION.md#evidence-ent-01-02) · [平台选择](evidence/ENT-01-VERIFICATION.md#entry-linux-arch) | — |
| <a id="ent-01-03"></a>[ENT-01-03](../10-requirements/REQ-ENTRY.md#ent-01-03) 拒绝安装 | 异常 | 已实现 | 已有实测 | 入口 | [拒绝和计划不符均停止，重试重新授权](../../plugins/macaron-session-sync/skills/session-sync/SKILL.md) | [TEST-01](#test-01) | [拒绝安装](evidence/ENT-01-VERIFICATION.md#evidence-ent-01-03) | — |
| <a id="ent-01-04"></a>[ENT-01-04](../10-requirements/REQ-ENTRY.md#ent-01-04) 隔离不兼容入口 | 异常 | 已实现 | 已有实测 | 入口 | [不兼容或探测时程序被替换则停止，其他入口独立选版](../../plugins/macaron-session-sync/skills/session-sync/SKILL.md) | [TEST-38](READINESS-RELIABILITY.md#test-38) | [隔离不兼容入口](evidence/ENT-01-VERIFICATION.md#evidence-ent-01-04) | — |

## ENT-02

**任务结果与退出状态** · [ENT-02](../10-requirements/REQ-ENTRY.md#req-ent-02)

[设计依据](../30-designs/DESIGN.md#25-任务结果与错误反馈) · **补证重点**　对照逐项真实结果、标准流和退出状态，关闭最后窗口时核对其他独立进程仍存在。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="ent-02-01"></a>[ENT-02-01](../10-requirements/REQ-ENTRY.md#ent-02-01) 表达任务结果 | 正常 | 已确认部分路径 | 已有实测 | CLI | [按命令分派退出状态](../../crates/macaron/src/main.rs) | [TEST-01](#test-01) | [表达任务结果](evidence/ENT-02-VERIFICATION.md#evidence-ent-02-01) | — |
| <a id="ent-02-02"></a>[ENT-02-02](../10-requirements/REQ-ENTRY.md#ent-02-02) 关闭入口 | 正常 | 已确认部分路径 | 已有实测 | 入口 | [跟踪子进程与窗口关闭](../../packages/macaron-desktop/src/lifecycle.ts) | [TEST-31](#test-31) | [关闭入口](evidence/ENT-02-VERIFICATION.md#evidence-ent-02-02) | — |
| <a id="ent-02-03"></a>[ENT-02-03](../10-requirements/REQ-ENTRY.md#ent-02-03) 拒绝非法调用 | 异常 | 已确认部分路径 | 已有实测 | CLI | [参数解析与互斥检查](../../crates/macaron-cli/src/args.rs) | [TEST-01](#test-01) | [拒绝非法调用](evidence/ENT-02-VERIFICATION.md#evidence-ent-02-03) | — |

## ENT-03

**已确认的操作决定** · [ENT-03](../10-requirements/REQ-ENTRY.md#req-ent-03)

[设计依据](../30-designs/DESIGN.md#51-统一执行管线) · **补证重点**　在原候选、换版和暂缓三次答复前后分别读回决定。CLI 执行选主，预览 RPC 不取得执行权。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="ent-03-01"></a>[ENT-03-01](../10-requirements/REQ-ENTRY.md#ent-03-01) 采用明确决定 | 正常 | 已确认部分路径 | 已有实测 | RPC | [原文决定绑定预览，其他决定分入口核对](../../crates/macaron-runtime/src/backup/confirmation.rs) | [TEST-20](READINESS-SYNC.md#test-20) | [采用明确决定](evidence/ENT-03-VERIFICATION.md#evidence-ent-03-01) | — |
| <a id="ent-03-02"></a>[ENT-03-02](../10-requirements/REQ-ENTRY.md#ent-03-02) 废止过期决定 | 底线 | 已确认部分路径 | 已有实测 | RPC | [确认前复查绑定和目标](../../crates/macaron-runtime/src/config/setup.rs) | [TEST-20](READINESS-SYNC.md#test-20) | [废止过期决定](evidence/ENT-03-VERIFICATION.md#evidence-ent-03-02) | — |
| <a id="ent-03-03"></a>[ENT-03-03](../10-requirements/REQ-ENTRY.md#ent-03-03) 暂缓决定 | 异常 | 部分实现 | 已有实测 | RPC | [缺项可暂缓，未覆盖所有冲突](../../crates/macaron-runtime/src/sync/execution.rs) | [TEST-21](READINESS-SYNC.md#test-21) | [缺项暂缓不代选，其他冲突待验](evidence/ENT-03-VERIFICATION.md#evidence-ent-03-03) | — |

## 取证场景

- <a id="test-01"></a>**TEST-01 首次安装与配置**（宿主，P0）　插件双渠道，已有 CLI、默认或自定义 Registry、无工具链安装、拒绝及复检失败。核对实际版本、凭证页回收和首次发布分离。
- <a id="test-31"></a>**TEST-31 多入口同时运行**（受控，P1）　App 写入时另一入口竞争，关闭最后窗口再解除暂停。独立 Web 由启动者结束，另验环回限制。

## 复测条件与适用需求

以下条件用于复测，按所列需求分别核对结果。

- 未启动 App、Web 或 Sync App Server，在 Codex 内通过 Skill 调用 CLI → [ENT-01-01](READINESS-ENTRY.md#ent-01-01) · TEST-01、TEST-31
- 从两个插件渠道分别测试兼容 CLI、CLI 缺失或不兼容、有无 npm、自定义 Registry、拒绝安装与复检失败 → [ENT-01-02](READINESS-ENTRY.md#ent-01-02)、[ENT-01-03](READINESS-ENTRY.md#ent-01-03) · TEST-01
- 分别使用原生 CLI、npm 启动器、App 和 Web，不安装 Plugin → [ENT-01-01](READINESS-ENTRY.md#ent-01-01) · TEST-01
- 同时安装多版 CLI，分别从四入口启动，交叉升级 → [ENT-01-04](READINESS-ENTRY.md#ent-01-04) · TEST-01、TEST-38
- 分别在空闲和正在写入时关闭 App 最后一个窗口，同时有独立启动的 Web 前台进程 → [ENT-02-02](READINESS-ENTRY.md#ent-02-02) · TEST-31
- 分别执行无命中查询、目录无效的恢复及部分项目未完成的同步 → [ENT-02-01](READINESS-ENTRY.md#ent-02-01) · TEST-30
- 逐项核对命令树、帮助中的可用范围、参数互斥、版本、标准流及退出状态 → [ENT-02-03](READINESS-ENTRY.md#ent-02-03) · TEST-01
- 混合成功、待确认、需凭证与无交互调用 → [ENT-02-01](READINESS-ENTRY.md#ent-02-01) · TEST-01
- 分别从四入口处理同一组待选候选，另测暂缓、候选变化和无人值守。Local CLI 分测仅备份、独立同意、取消、暂缓、过期重放及非交互缺确认 → [ENT-03-01](READINESS-ENTRY.md#ent-03-01) · TEST-01、TEST-20、TEST-22、TEST-24
- 通过 Skill 确认多个事项，分别同意、拒绝、暂缓、重复调用和变更候选后重试 → [ENT-03-02](READINESS-ENTRY.md#ent-03-02)、[ENT-03-03](READINESS-ENTRY.md#ent-03-03) · TEST-01
- 按项目查找历史、定位命中轮次、分页展开工具结果，含多个版本与历史指令 → [QRY-03-01](READINESS-QUERY.md#qry-03-01)、[QRY-04-07](READINESS-QUERY.md#qry-04-07) · TEST-28
