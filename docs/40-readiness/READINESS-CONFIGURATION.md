# CFG 配置与凭证验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-CONFIGURATION.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-CONFIGURATION.md#windows-用例)

[CFG-01 已验证的存储配置](#cfg-01) · [CFG-02 本机凭证交付结果](#cfg-02)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。[旧样本](#旧样本追溯)只定位原范围，证据栏的旧号指向原记录，须核对适用断言后再判定。待补表示缺少已对齐的分项证据。

## CFG-01

**已验证的存储配置** · [CFG-01](../10-requirements/REQ-CONFIGURATION.md#req-cfg-01)

**补证重点**　两台独立 PC 通过真实产品入口访问同一 Local 目录，保留挂载条件、数据集标识和拒写前后的引用。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="cfg-01-01"></a>[CFG-01-01](../10-requirements/REQ-CONFIGURATION.md#cfg-01-01) 新建存储 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-01](READINESS-ENTRY.md#test-01) | [旧 CFG-01-01](evidence/CFG-01-VERIFICATION.md#sample-cfg-01-01) | — |
| <a id="cfg-01-02"></a>[CFG-01-02](../10-requirements/REQ-CONFIGURATION.md#cfg-01-02) 加入存储 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-01](READINESS-ENTRY.md#test-01) | [旧 CFG-01-01](evidence/CFG-01-VERIFICATION.md#sample-cfg-01-01) | — |
| <a id="cfg-01-03"></a>[CFG-01-03](../10-requirements/REQ-CONFIGURATION.md#cfg-01-03) 双机共用存储 | 正常 | 待核实 | 待补证 | 宿主 | [TEST-15](READINESS-SYNC.md#test-15) | 待补 | — |
| <a id="cfg-01-04"></a>[CFG-01-04](../10-requirements/REQ-CONFIGURATION.md#cfg-01-04) 保留原绑定 | 异常 | 待核实 | 旧证待核 | RPC | [TEST-37](READINESS-SELECTION.md#test-37) | [旧 CFG-01-02](evidence/CFG-01-VERIFICATION.md#sample-cfg-01-02)、[旧 SEL-03-07](evidence/SEL-03-VERIFICATION.md#sample-sel-03-07) | — |
| <a id="cfg-01-05"></a>[CFG-01-05](../10-requirements/REQ-CONFIGURATION.md#cfg-01-05) 防止误初始化 | 底线 | 待核实 | 旧证待核 | RPC | [TEST-01](READINESS-ENTRY.md#test-01) | [旧 CFG-01-02](evidence/CFG-01-VERIFICATION.md#sample-cfg-01-02) | — |
| <a id="cfg-01-06"></a>[CFG-01-06](../10-requirements/REQ-CONFIGURATION.md#cfg-01-06) 隔离配置与发布 | 底线 | 待核实 | 待补证 | RPC | [TEST-01](READINESS-ENTRY.md#test-01) | 待补 | — |
| <a id="cfg-01-07"></a>[CFG-01-07](../10-requirements/REQ-CONFIGURATION.md#cfg-01-07) 拒绝不安全同步 | 底线 | 待核实 | 旧证待核 | RPC | [TEST-15](READINESS-SYNC.md#test-15) | [旧 CFG-01-02](evidence/CFG-01-VERIFICATION.md#sample-cfg-01-02) | — |

**原判定依据**　[Mac S3](evidence/CFG-01-VERIFICATION.md#s3-隔离服务-2026-12-27) 专用桶及前缀初始化、加入与拒写。[S3 复验](evidence/CFG-01-VERIFICATION.md#s3-探测与正式批次复验-2026-12-27) 首次探测丢响应后查证清理、重新初始化与归属不明拒删。[Mac Git 复验](evidence/CFG-01-VERIFICATION.md#git-批次与匿名探测复验-2026-12-26) 专用空库初始化、加入和拒写。[Local 加入与切换](evidence/CFG-01-VERIFICATION.md#local-加入与切换-2026-12-26)已覆盖 Mac CLI 空目标、已有库和拒绝路径。[CLI 与临时页开发验证](evidence/CFG-02-VERIFICATION.md#5-2026-12-26-整合主线复验)补充 CFG-01-01 合成授权交接。[配置锁竞争复验](evidence/CFG-01-VERIFICATION.md#配置锁竞争复验-2026-12-26)记录两次 Linux CI 失败与隔离对照。[第七批普通用户复验](evidence/QRY-01-VERIFICATION.md#第七批普通用户复验-2026-12-26) · [三端集成复验](evidence/QRY-01-VERIFICATION.md#三端集成复验-2026-12-26) · [Linux 只读挂载与目录权限复验](evidence/CFG-01-VERIFICATION.md#linux-挂载与权限复验-2026-12-26)。[LV01 macOS](evidence/CFG-01-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux ARM64 开发复验](evidence/QRY-01-VERIFICATION.md#linux-arm64-2026-12-26)、[原候选 Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[LA12 目标复验](evidence/CFG-01-VERIFICATION.md#10-2026-12-25-la12-目标复验) 启动目标与已保存目标不一致时拒绝，原配置不变。[LA12 CFG-01-02](evidence/CFG-01-VERIFICATION.md#9-2026-12-25-la12) 空目标经确认初始化，CLI 读回同一数据集。未知目录拒绝，原文件不变。[CFG-01-02](evidence/CFG-01-VERIFICATION.md#2-2026-12-24-f05) 已验证内存空探测、权限与条件发布。[LA01](evidence/CFG-01-VERIFICATION.md#5-2026-12-25-la01-acl-复验) 空目录返回候选，非空、扩展 ACL、仅追加、锁冲突、权限和路径异常拒绝。[LA02 CFG-01-02](evidence/CFG-01-VERIFICATION.md#6-2026-12-25-la02) 确认空目标后建立明文仓库，拒绝覆盖并可重开。[复验](evidence/CFG-01-VERIFICATION.md#7-2026-12-25-la02-复验) 拒绝缺失来源与配置目录的大小写别名。[主线整合](evidence/CFG-01-VERIFICATION.md#8-2026-12-25-la02-主线整合) 初始化与重开通过

## CFG-02

**本机凭证交付结果** · [CFG-02](../10-requirements/REQ-CONFIGURATION.md#req-cfg-02)

**补证重点**　用隔离服务凭证验证复用、取消、超时、重放及进程回收。Local 无凭证路径不证明服务交接。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="cfg-02-01"></a>[CFG-02-01](../10-requirements/REQ-CONFIGURATION.md#cfg-02-01) 复用凭证 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-01](READINESS-ENTRY.md#test-01) | [旧 CFG-02-01](evidence/CFG-02-VERIFICATION.md#sample-cfg-02-01) | — |
| <a id="cfg-02-02"></a>[CFG-02-02](../10-requirements/REQ-CONFIGURATION.md#cfg-02-02) 本机交付秘密 | 正常 | 待核实 | 旧证待核 | 入口 | [TEST-01](READINESS-ENTRY.md#test-01) | [旧 CFG-02-01](evidence/CFG-02-VERIFICATION.md#sample-cfg-02-01) | — |
| <a id="cfg-02-03"></a>[CFG-02-03](../10-requirements/REQ-CONFIGURATION.md#cfg-02-03) 回收临时服务 | 正常 | 已确认部分路径 | 已有实测 | 入口 | [TEST-01](READINESS-ENTRY.md#test-01) | [端口回收](evidence/CFG-02-VERIFICATION.md#3-2026-12-24-k06-主线复验) | — |
| <a id="cfg-02-04"></a>[CFG-02-04](../10-requirements/REQ-CONFIGURATION.md#cfg-02-04) 防止凭证外泄 | 底线 | 待核实 | 旧证待核 | RPC | [TEST-01](READINESS-ENTRY.md#test-01) | [旧 CFG-02-04](evidence/CFG-02-VERIFICATION.md#sample-cfg-02-04) | — |
| <a id="cfg-02-05"></a>[CFG-02-05](../10-requirements/REQ-CONFIGURATION.md#cfg-02-05) 取消或超时 | 异常 | 待核实 | 旧证待核 | RPC | [TEST-01](READINESS-ENTRY.md#test-01) | [旧 CFG-02-02](evidence/CFG-02-VERIFICATION.md#sample-cfg-02-02) | — |
| <a id="cfg-02-06"></a>[CFG-02-06](../10-requirements/REQ-CONFIGURATION.md#cfg-02-06) 一次性访问 | 异常 | 已确认部分路径 | 已有实测 | RPC | [TEST-01](READINESS-ENTRY.md#test-01) | [Chromium重放](evidence/CFG-02-VERIFICATION.md#4-2026-12-26-cli-与临时页) | — |

**原判定依据**　[Mac S3](evidence/CFG-01-VERIFICATION.md#s3-隔离服务-2026-12-27) 隔离凭证更新、复用、撤销及缺凭证拒绝。[S3 复验](evidence/CFG-01-VERIFICATION.md#s3-探测与正式批次复验-2026-12-27) 隔离凭证交接及缺授权复验。[Mac Git 复验](evidence/CFG-01-VERIFICATION.md#git-批次与匿名探测复验-2026-12-26) 回环 HTTP 验证、匿名探测异常拒绝、撤销及无人值守拒绝。[CFG-02-01～04 服务层](evidence/CFG-02-VERIFICATION.md#3-2026-12-24-k06-主线复验)已验证授权隔离、并发重放拒绝和取消回收。[CLI 与临时页开发验证](evidence/CFG-02-VERIFICATION.md#5-2026-12-26-整合主线复验)覆盖 Mac 合成维护、异常退出及非交互拒绝。[默认绑定独立读回](evidence/CFG-02-VERIFICATION.md#6-2026-12-26-默认绑定独立读回)核对取消、超时与终止后的数据集及设备身份。

## 旧样本追溯

按原始条件查阅历史记录。箭头指向需逐项核实的现行需求，末尾为原流程号。不得凭同号移交结论。

- <a id="old-cfg-01-01"></a>**CFG-01-01**　从 Skill 配置三种存储，分别复用已有凭证和请求新凭证 → [CFG-01-01](READINESS-CONFIGURATION.md#cfg-01-01)、[CFG-01-02](READINESS-CONFIGURATION.md#cfg-01-02) · TEST-01
- <a id="old-cfg-01-02"></a>**CFG-01-02**　分别测试空目标、已有可读仓库、未知非空目标、无读取权限及缺少条件发布能力 → [CFG-01-04](READINESS-CONFIGURATION.md#cfg-01-04)、[CFG-01-05](READINESS-CONFIGURATION.md#cfg-01-05)、[CFG-01-07](READINESS-CONFIGURATION.md#cfg-01-07) · TEST-01
- <a id="old-cfg-02-01"></a>**CFG-02-01**　使用需认证的存储服务，换源及更新服务凭证，检查授权重放及信息泄露 → [CFG-02-01](READINESS-CONFIGURATION.md#cfg-02-01)、[CFG-02-02](READINESS-CONFIGURATION.md#cfg-02-02) · TEST-01、TEST-37
- <a id="old-cfg-02-02"></a>**CFG-02-02**　取消、闲置超时、终止 CLI，另有独立 Web 及 App 正在运行 → [CFG-02-05](READINESS-CONFIGURATION.md#cfg-02-05) · TEST-01
- <a id="old-cfg-02-03"></a>**CFG-02-03**　无人值守任务缺少凭证或授权 → [AUT-02-04](READINESS-AUTOMATION.md#aut-02-04) · TEST-01
- <a id="old-cfg-02-04"></a>**CFG-02-04**　自动开页失败、无本机浏览器、无人值守 → [CFG-02-04](READINESS-CONFIGURATION.md#cfg-02-04) · TEST-01、TEST-38
- <a id="old-cfg-03-01"></a>**CFG-03-01**　退出验收
- <a id="old-cfg-03-02"></a>**CFG-03-02**　退出验收
- <a id="old-cfg-03-03"></a>**CFG-03-03**　退出验收
