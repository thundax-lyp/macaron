# SEC 敏感信息与数据保护验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-SECURITY.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-SECURITY.md#windows-用例)

[SEC-01 敏感风险摘要](#sec-01) · [SEC-02 仅供查询的遮盖副本](#sec-02) · [SEC-03 已授权的原文版本](#sec-03)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。[旧样本](#旧样本追溯)只定位原范围，证据栏的旧号指向原记录，须核对适用断言后再判定。待补表示缺少已对齐的分项证据。

## SEC-01

**敏感风险摘要** · [SEC-01](../10-requirements/REQ-SECURITY.md#req-sec-01)

**补证重点**　区分历史中的合成敏感值与运行凭证，核对风险摘要、取消后目标和所有输出。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="sec-01-01"></a>[SEC-01-01](../10-requirements/REQ-SECURITY.md#sec-01-01) 显示风险 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-07](#test-07) | [旧 SEC-01-01](evidence/SEC-01-VERIFICATION.md#sample-sec-01-01)、[旧 SEC-01-02](evidence/SEC-01-VERIFICATION.md#sample-sec-01-02) | — |
| <a id="sec-01-02"></a>[SEC-01-02](../10-requirements/REQ-SECURITY.md#sec-01-02) 取消保存 | 异常 | 待核实 | 旧证待核 | RPC | [TEST-07](#test-07) | [旧 SEC-01-01](evidence/SEC-01-VERIFICATION.md#sample-sec-01-01) | — |
| <a id="sec-01-03"></a>[SEC-01-03](../10-requirements/REQ-SECURITY.md#sec-01-03) 保护秘密 | 底线 | 待核实 | 待补证 | RPC | [TEST-01](READINESS-ENTRY.md#test-01) | 待补 | — |

**原判定依据**　[Mac 内容和输出路径变更拒写](evidence/SEC-03-VERIFICATION.md#2-2026-12-27-mac-开发验证) · [macOS 开发复验](evidence/BKP-02-VERIFICATION.md#30-2026-12-26-有效历史) 合成风险计数、取消、授权失效与跳过隔离。[LV01 macOS](evidence/SEC-01-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[SEC-01-01 扫描层复验](evidence/SEC-01-VERIFICATION.md#3-2026-12-24-b05-主线复验)覆盖分类计数、展示权限与未检查范围。[SEC-01-01、02 公开接口复验](evidence/SEC-01-VERIFICATION.md#10-2026-12-24-sec01a-遮盖规则整合复验)覆盖两类目标的模拟取消、重复标识拒绝、授权失效、依赖跳过与独立项继续。[LA07 组合复验](evidence/SEC-01-VERIFICATION.md#13-2026-12-25-la07-组合复验)覆盖风险摘要、独立项继续及旧答复失效

## SEC-02

**仅供查询的遮盖副本** · [SEC-02](../10-requirements/REQ-SECURITY.md#req-sec-02)

**补证重点**　对照原始字节、封存结果和协调基线，分别验证零命中、实际遮盖和转换失败。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="sec-02-01"></a>[SEC-02-01](../10-requirements/REQ-SECURITY.md#sec-02-01) 生成查询副本 | 正常 | 待核实 | 旧证待核 | Core | [TEST-07](#test-07) | [旧 SEC-02-01](evidence/SEC-02-VERIFICATION.md#sample-sec-02-01)、[旧 SEC-02-02](evidence/SEC-02-VERIFICATION.md#sample-sec-02-02)、[旧 SEC-02-03](evidence/SEC-02-VERIFICATION.md#sample-sec-02-03) | — |
| <a id="sec-02-02"></a>[SEC-02-02](../10-requirements/REQ-SECURITY.md#sec-02-02) 未实际遮盖 | 正常 | 待核实 | 待补证 | Core | [TEST-07](#test-07) | 待补 | — |
| <a id="sec-02-03"></a>[SEC-02-03](../10-requirements/REQ-SECURITY.md#sec-02-03) 禁止遮盖恢复 | 底线 | 待核实 | 旧证待核 | Core | [TEST-07](#test-07) | [旧 RST-05-05](evidence/RST-01-VERIFICATION.md#sample-rst-05-05)、[旧 SEC-02-03](evidence/SEC-02-VERIFICATION.md#sample-sec-02-03)、[旧 SEC-02-04](evidence/SEC-02-VERIFICATION.md#sample-sec-02-04) | — |
| <a id="sec-02-04"></a>[SEC-02-04](../10-requirements/REQ-SECURITY.md#sec-02-04) 禁止遮盖建基线 | 底线 | 已确认部分路径 | 已有实测 | Core | [TEST-07](#test-07) | [表示与接收](evidence/SYN-01-VERIFICATION.md#same-version) | — |
| <a id="sec-02-05"></a>[SEC-02-05](../10-requirements/REQ-SECURITY.md#sec-02-05) 遮盖失败 | 底线 | 待核实 | 旧证待核 | Core | [TEST-07](#test-07) | [旧 SEC-01-02](evidence/SEC-01-VERIFICATION.md#sample-sec-01-02) | — |

**原判定依据**　[同版原文与独立接收对照](evidence/SYN-01-VERIFICATION.md#same-version)。[SEC-02-04 遮盖版拒绝同步引入](evidence/SYN-01-VERIFICATION.md#first-local) 限 macOS Local。[Mac 压缩分支及真实继承遮盖包](evidence/SEC-03-VERIFICATION.md#3-2026-12-27-同版及断源补证) · [Mac 双格式原始字节及遮盖包拒写](evidence/SEC-03-VERIFICATION.md#2-2026-12-27-mac-开发验证) · [Mac 单会话包](evidence/SEL-02-VERIFICATION.md#2-2026-12-27-mac-开发验证) · [macOS 开发复验](evidence/BKP-02-VERIFICATION.md#30-2026-12-26-有效历史) 原始条目的 3、6、6 字节遮盖。[LV01 macOS](evidence/SEC-02-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[LA08 双平台 CLI 复验](evidence/SEC-02-VERIFICATION.md#23-2026-12-25-la08-双平台复验)、[Linux eced720 历史轮次](evidence/SEC-02-VERIFICATION.md#19-2026-12-25-la08-linux-列表整合) 遮盖副本仅供查询。 [SEC-02-01、03 发布日志整合复验](evidence/SEC-02-VERIFICATION.md#9-2026-12-24-b06-发布日志整合复验)覆盖默认等字节遮盖、跨片及越界重叠跳过、独立读回、查询降级及模拟恢复拒绝。[LA07 组合复验](evidence/SEC-01-VERIFICATION.md#13-2026-12-25-la07-组合复验)覆盖复用版本用途、正文、消息索引、命令输出与 JSON 转义字节对照

**原记录中的补证说明**　Linux 官方宿主未验。[Local CLI](evidence/ENT-01-VERIFICATION.md#8-2026-12-24-b16-本地命令)已验证遮盖计数和仅查询提示。待补双平台独立包、历史分支及继承和跨平台项目级 Sync

## SEC-03

**已授权的原文版本** · [SEC-03](../10-requirements/REQ-SECURITY.md#req-sec-03)

**补证重点**　逐次核对明确授权的内容与目标，拒绝无权原文和旧版替代。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="sec-03-01"></a>[SEC-03-01](../10-requirements/REQ-SECURITY.md#sec-03-01) 授权原文 | 正常 | 已确认部分路径 | 已有实测 | Core | [TEST-07](#test-07) | [明文存储复验](evidence/SEC-03-VERIFICATION.md#plain-storage) · [旧 SEC-03-01](evidence/SYN-01-VERIFICATION.md#sample-sec-03-01)、[旧 SEC-03-03](evidence/SEC-03-VERIFICATION.md#sample-sec-03-03) | — |
| <a id="sec-03-02"></a>[SEC-03-02](../10-requirements/REQ-SECURITY.md#sec-03-02) 缺少原文授权 | 底线 | 已确认部分路径 | 已有实测 | Core | [TEST-07](#test-07) | [明文存储复验](evidence/SEC-03-VERIFICATION.md#plain-storage) · [旧 SEC-03-01](evidence/SYN-01-VERIFICATION.md#sample-sec-03-01)、[旧 SEC-03-02](evidence/SEC-03-VERIFICATION.md#sample-sec-03-02)、[旧 SEC-03-04](evidence/SEC-03-VERIFICATION.md#sample-sec-03-04) | — |
| <a id="sec-03-03"></a>[SEC-03-03](../10-requirements/REQ-SECURITY.md#sec-03-03) 禁止旧版替代 | 底线 | 待核实 | 旧证待核 | Core | [TEST-07](#test-07) | [旧 SEC-03-05](evidence/SEC-03-VERIFICATION.md#sample-sec-03-05) | — |
| <a id="sec-03-04"></a>[SEC-03-04](../10-requirements/REQ-SECURITY.md#sec-03-04) 指定遮盖版本 | 底线 | 待核实 | 旧证待核 | Core | [TEST-07](#test-07) | [旧 SEC-03-05](evidence/SEC-03-VERIFICATION.md#sample-sec-03-05) | — |

**原判定依据**　[同版原文与独立接收对照](evidence/SYN-01-VERIFICATION.md#same-version)。[SEC-03-01 明文目标原文确认](evidence/SYN-01-VERIFICATION.md#first-local) 限 macOS Local。[SEC-03-05 两顺序与同库再发布](evidence/CFG-03-VERIFICATION.md#逐格核对)、[冻结版双端专项 14/16，原文后遮盖默认失败](evidence/SEC-03-VERIFICATION.md#冻结版失败与修正范围) · [8ecf488 Mac 开发双顺序恢复与实际续聊](evidence/SEC-03-VERIFICATION.md#3-2026-12-27-同版及断源补证) · [Mac 同版两序复用及模型风险拒写](evidence/SEC-03-VERIFICATION.md#2-2026-12-27-mac-开发验证) · [M1 多归属修复复验](evidence/RST-04-VERIFICATION.md#15-2026-12-27-m1-多归属修复复验) 标题风险三端 24/24，正文风险原文可读但拒写模型 · [新版回执](evidence/RST-01-VERIFICATION.md#4-2026-12-26-项目与新版回执整合复验) · 遮盖与独立项分开处理。 [Mac 项目恢复](evidence/RST-01-VERIFICATION.md#2-2026-12-26-mac-开发轮次) · 新版遮盖不取旧原文。 [正式 Local 单线程补测](evidence/RST-04-VERIFICATION.md) · [原文与默认项目许可隔离](evidence/RST-04-VERIFICATION.md#3-2026-12-26-阅读权限复验)，CLI 和数据 RPC 补证

## 取证场景

- <a id="test-07"></a>**TEST-07 原文与遮盖副本交替保存**（受控）　交换两种表示的发布顺序后交替执行两轮，分别断在封存、条件提交和完成记录前后。覆盖祖先遮盖、同版原文补齐及较新版仅遮盖。

## 旧样本追溯

按原始条件查阅历史记录。箭头指向需逐项核实的现行需求，末尾为原流程号。不得凭同号移交结论。

- <a id="old-sec-01-01"></a>**SEC-01-01**　在问答、命令和工具输出放入合成凭证，使用 Local 仓库 → [SEC-01-01](READINESS-SECURITY.md#sec-01-01)、[SEC-01-02](READINESS-SECURITY.md#sec-01-02) · TEST-07
- <a id="old-sec-01-02"></a>**SEC-01-02**　遮盖后无法验证依赖边界，或确认后待保存内容改变 → [SEC-01-01](READINESS-SECURITY.md#sec-01-01)、[SEC-02-05](READINESS-SECURITY.md#sec-02-05) · TEST-07
- <a id="old-sec-02-01"></a>**SEC-02-01**　Local 目标通过交互及非交互入口按默认策略备份和导出，覆盖重复记录、消息索引、历史分支和继承历史 → [SEC-02-01](READINESS-SECURITY.md#sec-02-01) · TEST-07
- <a id="old-sec-02-02"></a>**SEC-02-02**　在 JSON 字符串中分别命中 ABC、直接编码的“密码”和转义形式 \u0041，覆盖压缩来源、重复上下文和继承历史 → [SEC-02-01](READINESS-SECURITY.md#sec-02-01) · TEST-07
- <a id="old-sec-02-03"></a>**SEC-02-03**　本机默认备份命中合成凭证的会话，指定该遮盖快照恢复，再续写并重试 → [SEC-02-03](READINESS-SECURITY.md#sec-02-03)、[SEC-02-01](READINESS-SECURITY.md#sec-02-01) · TEST-07
- <a id="old-sec-02-04"></a>**SEC-02-04**　空白 B 查询 A 的遮盖版，再分别通过 Restore、Sync 和独立包尝试引入 → [SEC-02-03](READINESS-SECURITY.md#sec-02-03)、[SEC-02-04](READINESS-SECURITY.md#sec-02-04) · TEST-07
- <a id="old-sec-03-01"></a>**SEC-03-01**　交互式 Sync 命中风险，分别确认继续或取消 → [SEC-03-01](READINESS-SECURITY.md#sec-03-01)、[SEC-03-02](READINESS-SECURITY.md#sec-03-02) · TEST-07
- <a id="old-sec-03-02"></a>**SEC-03-02**　Skill 默认备份后显式请求保留原文，分别测试未授权和已授权 → [SEC-03-02](READINESS-SECURITY.md#sec-03-02) · TEST-07
- <a id="old-sec-03-03"></a>**SEC-03-03**　分别以已授权原文 Sync、默认遮盖 Backup 起步，内容不变交替执行两轮 → [SEC-03-01](READINESS-SECURITY.md#sec-03-01)、[BKP-01-03](READINESS-BACKUP.md#bkp-01-03) · TEST-07
- <a id="old-sec-03-04"></a>**SEC-03-04**　只有遮盖副本时显式请求发布原文，再改变目标或内容 → [SEC-03-02](READINESS-SECURITY.md#sec-03-02) · TEST-07
- <a id="old-sec-03-05"></a>**SEC-03-05**　同版原文与遮盖版按两种顺序发布，分别默认恢复、同步及指定版本，再测试新版仅有遮盖 → [SEC-03-03](READINESS-SECURITY.md#sec-03-03)、[SEC-03-04](READINESS-SECURITY.md#sec-03-04) · TEST-07
