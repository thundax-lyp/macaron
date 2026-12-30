# AUT 部署与自动化验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-AUTOMATION.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-AUTOMATION.md#windows-用例)

[AUT-01 宿主部署结果](#aut-01) · [AUT-02 无人值守任务结果](#aut-02) · [AUT-03 自动保存的有效版本](#aut-03)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。[旧样本](#旧样本追溯)只定位原范围，证据栏的旧号指向原记录，须核对适用断言后再判定。待补表示缺少已对齐的分项证据。

## AUT-01

**宿主部署结果** · [AUT-01](../10-requirements/REQ-AUTOMATION.md#req-aut-01)

**补证重点**　分别核对真实唤起、复制提示和实际计划建立，不能以适配层模拟代替部署。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="aut-01-01"></a>[AUT-01-01](../10-requirements/REQ-AUTOMATION.md#aut-01-01) 进入宿主配置 | 正常 | 待核实 | 旧证待核 | 宿主 | [TEST-32](#test-32) | [旧 AUT-01-01](evidence/AUT-01-VERIFICATION.md#sample-aut-01-01)、[旧 AUT-01-03](evidence/AUT-01-VERIFICATION.md#sample-aut-01-03) | — |
| <a id="aut-01-02"></a>[AUT-01-02](../10-requirements/REQ-AUTOMATION.md#aut-01-02) 无法唤起宿主 | 异常 | 待核实 | 旧证待核 | 宿主 | [TEST-32](#test-32) | [旧 AUT-01-02](evidence/AUT-01-VERIFICATION.md#sample-aut-01-02) | — |
| <a id="aut-01-03"></a>[AUT-01-03](../10-requirements/REQ-AUTOMATION.md#aut-01-03) 不误报部署 | 异常 | 待核实 | 待补证 | 宿主 | [TEST-32](#test-32) | 待补 | — |

**原判定依据**　[第七批普通用户复验](evidence/QRY-01-VERIFICATION.md#第七批普通用户复验-2026-12-26) · [三端集成复验](evidence/QRY-01-VERIFICATION.md#三端集成复验-2026-12-26) · [AUT-01-01～03 客户端适配层](evidence/AUT-01-VERIFICATION.md#4-2026-12-24-aut01a-主线复验)通过双端模拟、禁用降级和无服务导航

## AUT-02

**无人值守任务结果** · [AUT-02](../10-requirements/REQ-AUTOMATION.md#req-aut-02)

**补证重点**　关闭图形入口后由真实宿主触发，核对暂缓、互斥、执行账户权限及通知丢失。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="aut-02-01"></a>[AUT-02-01](../10-requirements/REQ-AUTOMATION.md#aut-02-01) 独立执行 | 正常 | 待核实 | 待补证 | 宿主 | [TEST-32](#test-32) | 待补 | — |
| <a id="aut-02-02"></a>[AUT-02-02](../10-requirements/REQ-AUTOMATION.md#aut-02-02) 无人值守待确认 | 底线 | 待核实 | 待补证 | CLI | [TEST-33](#test-33) | 待补 | — |
| <a id="aut-02-03"></a>[AUT-02-03](../10-requirements/REQ-AUTOMATION.md#aut-02-03) 互斥写入 | 底线 | 待核实 | 待补证 | CLI | [TEST-31](READINESS-ENTRY.md#test-31) | 待补 | — |
| <a id="aut-02-04"></a>[AUT-02-04](../10-requirements/REQ-AUTOMATION.md#aut-02-04) 无人值守访问受阻 | 底线 | 待核实 | 旧证待核 | CLI | [TEST-33](#test-33) | [旧 CFG-02-03](evidence/CFG-02-VERIFICATION.md#sample-cfg-02-03) | — |
| <a id="aut-02-05"></a>[AUT-02-05](../10-requirements/REQ-AUTOMATION.md#aut-02-05) 通知缺失 | 异常 | 待核实 | 待补证 | 宿主 | [TEST-33](#test-33) | 待补 | — |

**原判定依据**　开发 Skill 未调用业务 CLI，调度原型仅使用合成命令

## AUT-03

**自动保存的有效版本** · [AUT-03](../10-requirements/REQ-AUTOMATION.md#req-aut-03)

**补证重点**　对照稳定历史截止位置、仅查询副本和重复告警，核实成功时间与协调基线。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="aut-03-01"></a>[AUT-03-01](../10-requirements/REQ-AUTOMATION.md#aut-03-01) 保存稳定历史 | 正常 | 待核实 | 待补证 | Core | [TEST-32](#test-32) | 待补 | — |
| <a id="aut-03-02"></a>[AUT-03-02](../10-requirements/REQ-AUTOMATION.md#aut-03-02) 仅发布遮盖版 | 正常 | 待核实 | 待补证 | Core | [TEST-32](#test-32) | 待补 | — |
| <a id="aut-03-03"></a>[AUT-03-03](../10-requirements/REQ-AUTOMATION.md#aut-03-03) 防止重复告警 | 异常 | 待核实 | 待补证 | Core | [TEST-33](#test-33) | 待补 | — |

**原判定依据**　无稳定采集和自动发布路径

## 取证场景

- <a id="test-32"></a>**TEST-32 无人值守任务与真实新增记录**（宿主）　固定输入连跑三次，再用真实宿主持久化任务会话，增加同标题普通会话，停止新增后再跑两次。
- <a id="test-33"></a>**TEST-33 无人值守失败后继续**（宿主，P1）　撤销写权限后触发，重新授权再触发。另测待选分叉、部分完成、无 JSON 和退出码矛盾。

## 旧样本追溯

按原始条件查阅历史记录。箭头指向需逐项核实的现行需求，末尾为原流程号。不得凭同号移交结论。

- <a id="old-aut-01-01"></a>**AUT-01-01**　分别从 App 和 Web 打开插件安装、预填提示词和 Automations 入口 → [AUT-01-01](READINESS-AUTOMATION.md#aut-01-01) · TEST-01
- <a id="old-aut-01-02"></a>**AUT-01-02**　本机 Web 禁用协议唤起，另测跨主机直连被拒绝 → [AUT-01-02](READINESS-AUTOMATION.md#aut-01-02) · TEST-01、TEST-31
- <a id="old-aut-01-03"></a>**AUT-01-03**　计划已在 Codex 中确认，退出 App、Web 和 Sync App Server，保持 Codex 执行环境可用 → [AUT-01-01](READINESS-AUTOMATION.md#aut-01-01) · TEST-33
- <a id="old-aut-02-01"></a>**AUT-02-01**　手动写入期间从另一入口发起非交互写入，分别测试同一数据集和不同数据集共用目标目录 → [AUT-02-03](READINESS-AUTOMATION.md#aut-02-03) · TEST-31、TEST-34
- <a id="old-aut-02-02"></a>**AUT-02-02**　无人值守同步分别遇到已有会话分叉、空白设备多个分叉、删除与非追加修改冲突 → [AUT-02-02](READINESS-AUTOMATION.md#aut-02-02) · TEST-20、TEST-33
- <a id="old-aut-02-03"></a>**AUT-02-03**　退出验收
- <a id="old-aut-02-04"></a>**AUT-02-04**　Skill 执行时源会话仍在追加，目标会话也被占用 → [AUT-02-01](READINESS-AUTOMATION.md#aut-02-01)、[AUT-03-01](READINESS-AUTOMATION.md#aut-03-01) · TEST-13、TEST-33
- <a id="old-aut-02-05"></a>**AUT-02-05**　Codex Automations 触发 Skill 调用 CLI，任务同时包含已完成和待处理项 → [AUT-02-05](READINESS-AUTOMATION.md#aut-02-05) · TEST-32、TEST-33
- <a id="old-aut-03-01"></a>**AUT-03-01**　非交互 Sync 连续两次遇到新增敏感内容，穿插默认 Backup，再无变化重试 → [AUT-03-01](READINESS-AUTOMATION.md#aut-03-01) · TEST-32、TEST-33
- <a id="old-aut-03-02"></a>**AUT-03-02**　自动任务留下可持久化的历史会话，下次全量保存 → [AUT-03-01](READINESS-AUTOMATION.md#aut-03-01) · TEST-32
- <a id="old-aut-03-03"></a>**AUT-03-03**　仅需发布遮盖副本，重复执行，再加入仅有遮盖版的必需接收项 → [AUT-03-03](READINESS-AUTOMATION.md#aut-03-03)、[AUT-03-02](READINESS-AUTOMATION.md#aut-03-02) · TEST-32、TEST-33
