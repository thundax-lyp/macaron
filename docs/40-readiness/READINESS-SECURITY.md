# SEC 敏感信息与数据保护验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-SECURITY.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-SECURITY.md#windows-用例)

[SEC-01 敏感风险摘要](#sec-01) · [SEC-02 仅供查询的遮盖副本](#sec-02) · [SEC-03 已授权的原文版本](#sec-03)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。待补证表示缺少已对齐的分项证据。

## SEC-01

**敏感风险摘要** · [SEC-01](../10-requirements/REQ-SECURITY.md#req-sec-01)

[设计依据](../30-designs/SYNC-DESIGN.md#31-生成发布表示) · **补证重点**　区分历史中的合成敏感值与运行凭证，核对风险摘要、取消后目标和所有输出。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="sec-01-01"></a>[SEC-01-01](../10-requirements/REQ-SECURITY.md#sec-01-01) 显示风险 | 正常 | 已确认部分路径 | 已有实测 | RPC | [风险类别及计数](../../crates/macaron-core/src/protection/risk.rs) | [TEST-07](#test-07) | [显示风险](evidence/SEC-01-VERIFICATION.md#evidence-sec-01-01) | — |
| <a id="sec-01-02"></a>[SEC-01-02](../10-requirements/REQ-SECURITY.md#sec-01-02) 取消保存 | 异常 | 已确认部分路径 | 已有实测 | RPC | [预览与确认分离](../../crates/macaron-runtime/src/backup/confirmation.rs) | [TEST-07](#test-07) | [取消保存](evidence/SEC-01-VERIFICATION.md#evidence-sec-01-02) | — |
| <a id="sec-01-03"></a>[SEC-01-03](../10-requirements/REQ-SECURITY.md#sec-01-03) 保护秘密 | 底线 | 已确认部分路径 | 已有实测 | RPC | [凭证和普通配置分离](../../crates/macaron-core/src/credential.rs) | [TEST-01](READINESS-ENTRY.md#test-01) | [手动 URL 无授权，其他输出待验](evidence/SEC-01-VERIFICATION.md#evidence-sec-01-03) | — |

## SEC-02

**仅供查询的遮盖副本** · [SEC-02](../10-requirements/REQ-SECURITY.md#req-sec-02)

[设计依据](../30-designs/SYNC-DESIGN.md#31-生成发布表示) · **补证重点**　对照原始字节、封存结果和协调基线，分别验证零命中、实际遮盖和转换失败。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="sec-02-01"></a>[SEC-02-01](../10-requirements/REQ-SECURITY.md#sec-02-01) 生成查询副本 | 正常 | 已确认部分路径 | 已有实测 | Core | [生成并复核副本](../../crates/macaron-runtime/src/protection/redaction.rs) | [TEST-07](#test-07) | [生成查询副本](evidence/SEC-02-VERIFICATION.md#evidence-sec-02-01) | — |
| <a id="sec-02-02"></a>[SEC-02-02](../10-requirements/REQ-SECURITY.md#sec-02-02) 未实际遮盖 | 正常 | 已实现 | 已有实测 | Core | [按实际替换结果判定原文资格](../../crates/macaron-runtime/src/protection/redaction.rs) | [TEST-07](#test-07) | [零命中可恢复，实际命中仅可查询](evidence/SEC-02-VERIFICATION.md#evidence-sec-02-02) | — |
| <a id="sec-02-03"></a>[SEC-02-03](../10-requirements/REQ-SECURITY.md#sec-02-03) 禁止遮盖恢复 | 底线 | 已确认部分路径 | 已有实测 | Core | [成员原文资格，祖先另核对继承链](../../crates/macaron-runtime/src/restore/project.rs) | [TEST-07](#test-07) | [禁止遮盖恢复](evidence/SEC-02-VERIFICATION.md#evidence-sec-02-03) | — |
| <a id="sec-02-04"></a>[SEC-02-04](../10-requirements/REQ-SECURITY.md#sec-02-04) 禁止遮盖建基线 | 底线 | 已确认部分路径 | 已有实测 | Core | [协调前核对原文依据](../../crates/macaron-runtime/src/sync/sources/first.rs) | [TEST-07](#test-07) | [禁止遮盖建基线](evidence/SEC-02-VERIFICATION.md#evidence-sec-02-04) | — |
| <a id="sec-02-05"></a>[SEC-02-05](../10-requirements/REQ-SECURITY.md#sec-02-05) 遮盖失败 | 底线 | 已确认部分路径 | 已有实测 | Core | [转换失败与跳过处理](../../crates/macaron-runtime/src/protection/redaction.rs) | [TEST-07](#test-07) | [遮盖失败](evidence/SEC-02-VERIFICATION.md#evidence-sec-02-05) | — |

**补证范围**　Linux 官方宿主未验。[Local CLI](evidence/ENT-01-VERIFICATION.md#b16-本地命令-2026-12-24)已验证遮盖计数和仅查询提示。待补双平台独立包、历史分支及继承和跨平台项目级 Sync

## SEC-03

**已授权的原文版本** · [SEC-03](../10-requirements/REQ-SECURITY.md#req-sec-03)

[设计依据](../30-designs/SYNC-DESIGN.md#31-生成发布表示) · **补证重点**　逐次核对明确授权的内容与目标，拒绝无权原文和旧版替代。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="sec-03-01"></a>[SEC-03-01](../10-requirements/REQ-SECURITY.md#sec-03-01) 授权原文 | 正常 | 已确认部分路径 | 已有实测 | Core | [授权绑定原文和目标](../../crates/macaron-runtime/src/backup/confirmation.rs) | [TEST-07](#test-07) | [授权原文](evidence/SEC-03-VERIFICATION.md#evidence-sec-03-01) | — |
| <a id="sec-03-02"></a>[SEC-03-02](../10-requirements/REQ-SECURITY.md#sec-03-02) 缺少原文授权 | 底线 | 已确认部分路径 | 已有实测 | Core | [按决定选择可发布表示](../../crates/macaron-runtime/src/protection/review.rs) | [TEST-07](#test-07) | [缺少原文授权](evidence/SEC-03-VERIFICATION.md#evidence-sec-03-02) | — |
| <a id="sec-03-03"></a>[SEC-03-03](../10-requirements/REQ-SECURITY.md#sec-03-03) 禁止旧版替代 | 底线 | 已确认部分路径 | 已有实测 | Core | [默认选版与同版表示核对](../../crates/macaron-runtime/src/restore/project/discovery.rs) | [TEST-07](#test-07) | [禁止旧版替代](evidence/SEC-03-VERIFICATION.md#evidence-sec-03-03) | — |
| <a id="sec-03-04"></a>[SEC-03-04](../10-requirements/REQ-SECURITY.md#sec-03-04) 指定遮盖版本 | 底线 | 已确认部分路径 | 已有实测 | Core | [指定快照逐项核实原文](../../crates/macaron-runtime/src/restore/project.rs) | [TEST-07](#test-07) | [指定遮盖版本](evidence/SEC-03-VERIFICATION.md#evidence-sec-03-04) | — |

## 取证场景

- <a id="test-07"></a>**TEST-07 原文与遮盖副本交替保存**（受控）　交换两种表示的发布顺序后交替执行两轮，分别断在封存、条件提交和完成记录前后。覆盖祖先遮盖、同版原文补齐及较新版仅遮盖。

## 复测条件与适用需求

以下条件用于复测，按所列需求分别核对结果。

- 在问答、命令和工具输出放入合成凭证，使用 Local 仓库 → [SEC-01-01](READINESS-SECURITY.md#sec-01-01)、[SEC-01-02](READINESS-SECURITY.md#sec-01-02) · TEST-07
- 遮盖后无法验证依赖边界，或确认后待保存内容改变 → [SEC-01-01](READINESS-SECURITY.md#sec-01-01)、[SEC-02-05](READINESS-SECURITY.md#sec-02-05) · TEST-07
- Local 目标通过交互及非交互入口按默认策略备份和导出，覆盖重复记录、消息索引、历史分支和继承历史 → [SEC-02-01](READINESS-SECURITY.md#sec-02-01) · TEST-07
- 在 JSON 字符串中分别命中 ABC、直接编码的“密码”和转义形式 \u0041，覆盖压缩来源、重复上下文和继承历史 → [SEC-02-01](READINESS-SECURITY.md#sec-02-01) · TEST-07
- 本机默认备份命中合成凭证的会话，指定该遮盖快照恢复，再续写并重试 → [SEC-02-03](READINESS-SECURITY.md#sec-02-03)、[SEC-02-01](READINESS-SECURITY.md#sec-02-01) · TEST-07
- 空白 B 查询 A 的遮盖版，再分别通过 Restore、Sync 和独立包尝试引入 → [SEC-02-03](READINESS-SECURITY.md#sec-02-03)、[SEC-02-04](READINESS-SECURITY.md#sec-02-04) · TEST-07
- 交互式 Sync 命中风险，分别确认继续或取消 → [SEC-03-01](READINESS-SECURITY.md#sec-03-01)、[SEC-03-02](READINESS-SECURITY.md#sec-03-02) · TEST-07
- Skill 默认备份后显式请求保留原文，分别测试未授权和已授权 → [SEC-03-02](READINESS-SECURITY.md#sec-03-02) · TEST-07
- 分别以已授权原文 Sync、默认遮盖 Backup 起步，内容不变交替执行两轮 → [SEC-03-01](READINESS-SECURITY.md#sec-03-01)、[BKP-01-03](READINESS-BACKUP.md#bkp-01-03) · TEST-07
- 只有遮盖副本时显式请求发布原文，再改变目标或内容 → [SEC-03-02](READINESS-SECURITY.md#sec-03-02) · TEST-07
- 同版原文与遮盖版按两种顺序发布，分别默认恢复、同步及指定版本，再测试新版仅有遮盖 → [SEC-03-03](READINESS-SECURITY.md#sec-03-03)、[SEC-03-04](READINESS-SECURITY.md#sec-03-04) · TEST-07
