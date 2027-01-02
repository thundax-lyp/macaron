# Readiness 索引

按三级需求号进入分册。每个三级需求有一行，分别列出[开发状态、验证状态与正式验收结论](CURRENT-READINESS.md#判定口径)。正向与安全底线合计 209 项，完整产品共 268 项。各父项链接到主责设计，三级行列出实现位置或阻塞点。点击需求号看原始断言，点击 TEST 查取证条件，按证据列定位实测范围。各分册末尾列出复测条件及适用需求。

| 分册 | 父项 | 正常 | MVP 底线 | 其他异常 | 子项合计 |
| --- | --- | --- | --- | --- | --- |
| [ENT 产品入口与交互](READINESS-ENTRY.md) | 3 | 5 | 1 | 4 | 10 |
| [CFG 配置与凭证](READINESS-CONFIGURATION.md) | 2 | 6 | 4 | 3 | 13 |
| [DEV 设备与运行环境](READINESS-DEVICE.md) | 2 | 4 | 2 | 2 | 8 |
| [PRJ 项目与会话归属](READINESS-PROJECT.md) | 4 | 7 | 0 | 6 | 13 |
| [BND 项目绑定与路径映射](READINESS-BINDING.md) | 3 | 5 | 2 | 1 | 8 |
| [SEL 同步范围与来源选择](READINESS-SELECTION.md) | 3 | 13 | 3 | 4 | 20 |
| [BKP 备份与快照](READINESS-BACKUP.md) | 2 | 14 | 2 | 6 | 22 |
| [RST 恢复与增量引入](READINESS-RESTORE.md) | 5 | 13 | 11 | 3 | 27 |
| [SYN 双向同步与冲突处理](READINESS-SYNC.md) | 4 | 19 | 7 | 7 | 33 |
| [DEL 删除与回收站](READINESS-DELETION.md) | 5 | 9 | 5 | 5 | 19 |
| [QRY 归档与历史查询](READINESS-QUERY.md) · [模型附件](READINESS-QUERY.md#qry-04-09) | 4 | 22 | 11 | 5 | 38 |
| [MED 媒体与附件](READINESS-MEDIA.md) | 2 | 2 | 2 | 1 | 5 |
| [SEC 敏感信息与数据保护](READINESS-SECURITY.md) | 3 | 4 | 7 | 1 | 12 |
| [REL 可靠性与兼容性](READINESS-RELIABILITY.md) | 3 | 3 | 9 | 2 | 14 |
| [MNT 状态检查与维护](READINESS-MAINTENANCE.md) | 4 | 8 | 2 | 5 | 15 |
| [AUT 部署与自动化](READINESS-AUTOMATION.md) | 3 | 4 | 3 | 4 | 11 |
| 合计 | 52 | 138 | 71 | 59 | 268 |

## 共用资料

- [本机采集范围核对](evidence/INDEX.md#本机采集范围核对) · 采集边界、项目归属及本机批次证据。
- [当前状态](CURRENT-READINESS.md) · [逐项需求状态](CURRENT-READINESS.md#逐项需求状态)、判定依据和剩余缺口。
- [验收证据](evidence/INDEX.md) · 按需求查阅实测记录，新增记录使用[证据模板](evidence/TEMPLATE.md)。

## 历史场景

TEST 为场景号，P0、P1 为原取证优先级。TEST-02 已退出，迁移实验单列储备。其他场景按分册查阅。

- [TEST-28 模型文本交付](READINESS-QUERY.md#test-28) · [CLI 多项许可、固定版本、无输出命令与函数结果遮盖、接收端工具隔离及后续请求](evidence/QRY-04-VERIFICATION.md#model-text) · [CLI 选页及宿主分页中断的交付范围](evidence/QRY-04-VERIFICATION.md#evidence-qry-04-16)
- [TEST-32 无人值守任务与真实新增记录](READINESS-AUTOMATION.md#test-32) · [TEST-33 无人值守失败后继续](READINESS-AUTOMATION.md#test-33) · [AUT-02-01 独立执行证据](evidence/AUT-02-VERIFICATION.md#evidence-aut-02-01) · [AUT-02-04 访问受阻证据](evidence/AUT-02-VERIFICATION.md#evidence-aut-02-04) · [AUT-02-05 通知缺失证据](evidence/AUT-02-VERIFICATION.md#evidence-aut-02-05) · [AUT-03-01 稳定截止与待应用](evidence/AUT-03-VERIFICATION.md#evidence-aut-03-01) · [AUT-03 遮盖发布与重复告警](evidence/AUT-03-VERIFICATION.md)
- [TEST-06 部分保存后的全量恢复](READINESS-BACKUP.md#test-06) · [TEST-08 断网保存与独立复制](READINESS-BACKUP.md#test-08) · [TEST-35 局部损坏及恢复](READINESS-BACKUP.md#test-35)
- [TEST-04 目录移动和项目重绑](READINESS-BINDING.md#test-04)
- [TEST-22 删除传播与旧快照保护](READINESS-DELETION.md#test-22) · [TEST-23 离线等价删除收敛](READINESS-DELETION.md#test-23)
- [TEST-01 首次安装与配置](READINESS-ENTRY.md#test-01) · [TEST-31 多入口同时运行](READINESS-ENTRY.md#test-31) · [写任务竞争](READINESS-AUTOMATION.md#aut-02-03)
- [TEST-14 无备份的本机会话修复](READINESS-MAINTENANCE.md#test-14) · [TEST-30 离线状态与差异预览](READINESS-MAINTENANCE.md#test-30) · [TEST-36 历史版本与容量预期](READINESS-MAINTENANCE.md#test-36)
- [TEST-05 无归属会话的默认项目](READINESS-PROJECT.md#test-05) · [TEST-24 跨项目移动的范围限制](READINESS-PROJECT.md#test-24) · [TEST-25 会话组织及运行环境隔离](READINESS-PROJECT.md#test-25)（[组织偏好双向读回](evidence/PRJ-04-VERIFICATION.md#evidence-prj-04-01)、[同字段分歧与交接裁决](evidence/SYN-02-VERIFICATION.md#evidence-syn-02-14)）
- [TEST-26 项目归档与离线阅读](READINESS-QUERY.md#test-26) · [TEST-27 多来源检索与版本去重](READINESS-QUERY.md#test-27) · [TEST-28 当前对话引用跨项目历史](READINESS-QUERY.md#test-28) · [TEST-29 跨时区检索与分页](READINESS-QUERY.md#test-29)
- [TEST-34 中断和重试](READINESS-RELIABILITY.md#test-34) · [TEST-38 升级与历史可读性](READINESS-RELIABILITY.md#test-38)
- [TEST-10 原设备永久丢失后的恢复](READINESS-RESTORE.md#test-10) · [TEST-11 非破坏性增量恢复](READINESS-RESTORE.md#test-11) · [TEST-12 复杂原生历史恢复](READINESS-RESTORE.md#test-12) · [TEST-13 活动会话占用与幂等重试](READINESS-RESTORE.md#test-13)
- [TEST-07 原文与遮盖副本交替保存](READINESS-SECURITY.md#test-07)
- [TEST-03 重装后恢复与排除旧来源](READINESS-SELECTION.md#test-03) · [TEST-09 单会话可移植副本](READINESS-SELECTION.md#test-09) · [TEST-37 切换存储与临时来源](READINESS-SELECTION.md#test-37)
- [TEST-15 首次同步与空仓库](READINESS-SYNC.md#test-15) · [TEST-16 跨设备续聊验收样例](READINESS-SYNC.md#test-16)（[指定轮次拒绝与手动重试](evidence/RST-04-VERIFICATION.md#evidence-rst-04-08)） · [TEST-17 多设备多项目正常汇总](READINESS-SYNC.md#test-17) · [TEST-18 已有会话自动收纳多个分叉](READINESS-SYNC.md#test-18) · [TEST-19 侧边会话续写与去重](READINESS-SYNC.md#test-19)（[断源读回自身发布侧支](evidence/SYN-04-VERIFICATION.md#evidence-syn-04-04)） · [TEST-20 空白设备首次引入分叉](READINESS-SYNC.md#test-20) · [TEST-21 首次同步前的本机缺失](READINESS-SYNC.md#test-21)

## 取证规则

- [分层验证](../00-governance/VERIFICATION-RULES.md#主测层选择) · Core、Sync App Server、入口和宿主的验证边界。
- [局部 TDD](../00-governance/VERIFICATION-RULES.md#局部-tdd) · 确定性规则与缺陷回归。
- [兼容性结论](CURRENT-READINESS.md#兼容性与发布范围) · Codex 版本及平台验证。
- [用户验收](../10-requirements/ACCEPTANCE.md) · 用户视角的通过条件。
