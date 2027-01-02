# AUT 部署与自动化验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-AUTOMATION.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-AUTOMATION.md#windows-用例)

[AUT-01 宿主部署结果](#aut-01) · [AUT-02 无人值守任务结果](#aut-02) · [AUT-03 自动保存的有效版本](#aut-03)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。待补证表示缺少已对齐的分项证据。

## AUT-01

**宿主部署结果** · [AUT-01](../10-requirements/REQ-AUTOMATION.md#req-aut-01)

[设计依据](../30-designs/DESIGN.md#1-组件协作与运行路径) · **补证重点**　分别核对真实唤起、复制提示和实际计划建立，不能以适配层模拟代替部署。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="aut-01-01"></a>[AUT-01-01](../10-requirements/REQ-AUTOMATION.md#aut-01-01) 进入宿主配置 | 正常 | 部分实现 | 已有实测 | 宿主 | [有链接适配，缺正式宿主联通](../../packages/macaron-web/src/deploy_a.ts) | [TEST-32](#test-32) | [进入宿主配置](evidence/AUT-01-VERIFICATION.md#evidence-aut-01-01) | — |
| <a id="aut-01-02"></a>[AUT-01-02](../10-requirements/REQ-AUTOMATION.md#aut-01-02) 无法唤起宿主 | 异常 | 部分实现 | 已有实测 | 宿主 | [有复制操作，缺实际宿主回退联验](../../packages/macaron-web/src/deploy_panel.ts) | [TEST-32](#test-32) | [无法唤起宿主](evidence/AUT-01-VERIFICATION.md#evidence-aut-01-02) | — |
| <a id="aut-01-03"></a>[AUT-01-03](../10-requirements/REQ-AUTOMATION.md#aut-01-03) 不误报部署 | 异常 | 部分实现 | 已有实测 | 宿主 | [区分请求与复制，正式部署入口未接通](../../packages/macaron-web/src/deploy_a.ts) | [TEST-32](#test-32) | [不误报部署](evidence/AUT-01-VERIFICATION.md#evidence-aut-01-03) | — |

## AUT-02

**无人值守任务结果** · [AUT-02](../10-requirements/REQ-AUTOMATION.md#req-aut-02)

[设计依据](../30-designs/DESIGN.md#1-组件协作与运行路径) · **补证重点**　关闭图形入口后由真实宿主触发，核对暂缓、互斥、执行账户权限及通知丢失。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="aut-02-01"></a>[AUT-02-01](../10-requirements/REQ-AUTOMATION.md#aut-02-01) 独立执行 | 正常 | 已实现 | 已有实测 | 宿主 | [Skill 按执行账户与已确认范围调用 CLI](../../plugins/macaron-session-sync/skills/session-sync/SKILL.md#unattended-sync) | [TEST-32](#test-32) | [隔离宿主复用、暂缓与无待办撤权对照](evidence/AUT-02-VERIFICATION.md#evidence-aut-02-01) | — |
| <a id="aut-02-02"></a>[AUT-02-02](../10-requirements/REQ-AUTOMATION.md#aut-02-02) 无人值守待确认 | 底线 | 已实现 | 已有实测 | CLI | [无人值守同步返回暂缓项并保留独立结果](../../crates/macaron-cli/src/sources.rs) | [TEST-33](#test-33) | [分叉、独立项重试与移动交接](evidence/AUT-02-VERIFICATION.md#evidence-aut-02-02) | — |
| <a id="aut-02-03"></a>[AUT-02-03](../10-requirements/REQ-AUTOMATION.md#aut-02-03) 互斥写入 | 底线 | 已实现 | 已有实测 | CLI | [配置、数据集与宿主任务锁](../../crates/macaron-runtime/src/config/setup/writer.rs) | [TEST-31](READINESS-ENTRY.md#test-31) | [忙碌、绑定保护、锁故障与重试](evidence/AUT-02-VERIFICATION.md#evidence-aut-02-03) | — |
| <a id="aut-02-04"></a>[AUT-02-04](../10-requirements/REQ-AUTOMATION.md#aut-02-04) 无人值守访问受阻 | 底线 | 已实现 | 已有实测 | CLI | [非交互入口](../../crates/macaron/src/main.rs)、[凭证读取](../../crates/macaron-adapters/src/credential.rs)与[存储拒绝](../../crates/macaron-app-server/src/in_process/sources.rs) | [TEST-33](#test-33) | [撤权、撤销凭证与恢复重试](evidence/AUT-02-VERIFICATION.md#evidence-aut-02-04) | — |
| <a id="aut-02-05"></a>[AUT-02-05](../10-requirements/REQ-AUTOMATION.md#aut-02-05) 通知缺失 | 异常 | 已实现 | 已有实测 | 宿主 | [按本次运行标识核对通知与离线摘要](../../plugins/macaron-session-sync/skills/session-sync/SKILL.md#unattended-sync) | [TEST-33](#test-33) | [通知故障、旧成功和摘要覆盖](evidence/AUT-02-VERIFICATION.md#evidence-aut-02-05) | — |

## AUT-03

**自动保存的有效版本** · [AUT-03](../10-requirements/REQ-AUTOMATION.md#req-aut-03)

[设计依据](../30-designs/DESIGN.md#1-组件协作与运行路径) · **补证重点**　对照稳定历史截止位置、仅查询副本和重复告警，核实成功时间与协调基线。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="aut-03-01"></a>[AUT-03-01](../10-requirements/REQ-AUTOMATION.md#aut-03-01) 保存稳定历史 | 正常 | 已实现 | 已有实测 | Core | [自动源端稳定前缀与归档截止核对](../../crates/macaron-runtime/src/sync/execution/saving.rs) | [TEST-32](#test-32)、[TEST-13](READINESS-RESTORE.md#test-13) | [同标题、写入尾轮、持久中断与释放重验](evidence/AUT-03-VERIFICATION.md#evidence-aut-03-01) | — |
| <a id="aut-03-02"></a>[AUT-03-02](../10-requirements/REQ-AUTOMATION.md#aut-03-02) 仅发布遮盖版 | 正常 | 已实现 | 已有实测 | CLI | [遮盖副本独立读回](../../crates/macaron-runtime/src/sync/execution/readback.rs) | [TEST-32](#test-32) | [项目与正文分类、成功时间、原文基线及发布中撤权](evidence/AUT-03-VERIFICATION.md#evidence-aut-03-02) | — |
| <a id="aut-03-03"></a>[AUT-03-03](../10-requirements/REQ-AUTOMATION.md#aut-03-03) 防止重复告警 | 异常 | 已实现 | 已有实测 | CLI | [按目标与版本记录限制](../../crates/macaron-runtime/src/config/recent.rs) | [TEST-33](#test-33) | [复用、混合风险变化及执行中撤权](evidence/AUT-03-VERIFICATION.md#evidence-aut-03-03) | — |

## 取证场景

- <a id="test-32"></a>**TEST-32 无人值守任务与真实新增记录**（宿主）　固定输入连跑三次，再用真实宿主持久化任务会话，增加同标题普通会话，停止新增后再跑两次。
- <a id="test-33"></a>**TEST-33 无人值守失败后继续**（宿主，P1）　撤销写权限后触发，重新授权再触发。另行撤销凭证，核对非零退出、脱敏原因、无交互、存储未变和未访问备用位置。另测待选分叉、部分完成、通知丢失、损坏、版本或标识错误与退出码矛盾。以正常通知为对照，分别注入另一任务覆盖和仅保留旧成功，重启核对任务范围、成功时间和发布次数。以打开但不写入的标准输入运行无人值守同步，限时核对退出 1、未弹页、逐项待办和独立结果。重启查状态，对照存储和目标，再按当前候选手动确认。

## 复测条件与适用需求

以下条件用于复测，按所列需求分别核对结果。

- 分别从 App 和 Web 打开插件安装、预填提示词和 Automations 入口 → [AUT-01-01](READINESS-AUTOMATION.md#aut-01-01) · TEST-01
- 本机 Web 禁用协议唤起，另测跨主机直连被拒绝 → [AUT-01-02](READINESS-AUTOMATION.md#aut-01-02) · TEST-01、TEST-31
- 计划已在 Codex 中确认，退出 App、Web 和 Sync App Server，保持 Codex 执行环境可用 → [AUT-01-01](READINESS-AUTOMATION.md#aut-01-01) · TEST-33
- 手动写入期间从另一入口发起非交互写入，分别测试同一数据集和不同数据集共用目标目录 → [AUT-02-03](READINESS-AUTOMATION.md#aut-02-03) · TEST-31、TEST-34
- 无人值守同步分别遇到已有会话分叉、空白设备多个分叉、删除与非追加修改冲突 → [AUT-02-02](READINESS-AUTOMATION.md#aut-02-02) · TEST-20、TEST-33

- Skill 执行时源会话仍在追加，目标会话也被占用 → [AUT-02-01](READINESS-AUTOMATION.md#aut-02-01)、[AUT-03-01](READINESS-AUTOMATION.md#aut-03-01) · TEST-13、TEST-33
- Codex Automations 触发 Skill 调用 CLI，任务同时包含已完成和待处理项 → [AUT-02-05](READINESS-AUTOMATION.md#aut-02-05) · TEST-32、TEST-33
- 非交互 Sync 连续两次遇到新增敏感内容，穿插默认 Backup，再无变化重试 → [AUT-03-01](READINESS-AUTOMATION.md#aut-03-01) · TEST-32、TEST-33
- 自动任务留下可持久化的历史会话，下次全量保存 → [AUT-03-01](READINESS-AUTOMATION.md#aut-03-01) · TEST-32
- 仅需发布遮盖副本，重复执行，再加入仅有遮盖版的必需接收项 → [AUT-03-03](READINESS-AUTOMATION.md#aut-03-03)、[AUT-03-02](READINESS-AUTOMATION.md#aut-03-02) · TEST-32、TEST-33
