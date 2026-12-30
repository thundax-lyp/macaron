# BND 项目绑定与路径映射验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-BINDING.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-BINDING.md#windows-用例)

[BND-01 已确认的项目关联](#bnd-01) · [BND-02 逐根目录映射](#bnd-02) · [BND-03 续聊工作目录](#bnd-03)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。[旧样本](#旧样本追溯)只定位原范围，证据栏的旧号指向原记录，须核对适用断言后再判定。待补表示缺少已对齐的分项证据。

## BND-01

**已确认的项目关联** · [BND-01](../10-requirements/REQ-BINDING.md#req-bnd-01)

**补证重点**　使用同名独立克隆，分别确认关联和创建，拒绝后比较实际目录树。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="bnd-01-01"></a>[BND-01-01](../10-requirements/REQ-BINDING.md#bnd-01-01) 确认项目身份 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-04](#test-04) | [旧 BND-01-01](evidence/BND-01-VERIFICATION.md#sample-bnd-01-01)、[旧 PRJ-02-02](evidence/PRJ-02-VERIFICATION.md#sample-prj-02-02) | — |
| <a id="bnd-01-02"></a>[BND-01-02](../10-requirements/REQ-BINDING.md#bnd-01-02) 创建目录 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-04](#test-04) | [旧 BND-01-02](evidence/BND-01-VERIFICATION.md#sample-bnd-01-02) | — |
| <a id="bnd-01-03"></a>[BND-01-03](../10-requirements/REQ-BINDING.md#bnd-01-03) 拒绝猜测关联 | 底线 | 待核实 | 旧证待核 | RPC | [TEST-04](#test-04) | [旧 BND-01-02](evidence/BND-01-VERIFICATION.md#sample-bnd-01-02)、[旧 BND-01-03](evidence/BND-01-VERIFICATION.md#sample-bnd-01-03) | — |

**原判定依据**　[Mac 逐根绑定与续聊](evidence/BND-03-VERIFICATION.md) · [第七批普通用户复验](evidence/QRY-01-VERIFICATION.md#第七批普通用户复验-2026-12-26) · [三端集成复验](evidence/QRY-01-VERIFICATION.md#三端集成复验-2026-12-26) · [LV01 macOS](evidence/BND-01-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux ARM64 开发复验](evidence/QRY-01-VERIFICATION.md#linux-arm64-2026-12-26)、[原候选 Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[LA12 目标复验](evidence/BND-01-VERIFICATION.md#16-2026-12-25-la12-目标复验) 错误目标直接绑定或预览失败后绑定均拒绝，原目标的确认仍可提交。[LA12 BND-01-02](evidence/BND-01-VERIFICATION.md#15-2026-12-25-la12) 两个同名候选按原生 ID 和根区分，CLI 重开仅见第二个项目，设备及数据集不变，仓库文件路径和字节不变。[BND-01-02 LA04](evidence/BND-01-VERIFICATION.md#11-2026-12-25-la04)、[候选恢复](evidence/BND-01-VERIFICATION.md#14-2026-12-25-la04-候选恢复)及[确认失效复验](evidence/BND-01-VERIFICATION.md#12-2026-12-25-la04-复验) 缺目录不创建，重开仅列选中映射，替换来源或根后拒绝复用。[BND-01-03 LA03](evidence/BND-01-VERIFICATION.md#10-2026-12-25-la03-主线整合) 同 Remote 三个同名项目按原生 ID 和根区分，分页与官方列表一致，见[开发版接口](../20-interfaces/INTERFACE.md#macaron-session-sync-调用边界)。[BND-01-01 Core](evidence/BND-01-VERIFICATION.md#8-2026-12-24-b07-风险复核整合)同名候选仅按策略推荐，确认后按项目与来源隔离根映射

## BND-02

**逐根目录映射** · [BND-02](../10-requirements/REQ-BINDING.md#req-bnd-02)

**补证重点**　两个项目共享同一来源根，按项目逐对读回；实挂载失联后核实未创建替代目录。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="bnd-02-01"></a>[BND-02-01](../10-requirements/REQ-BINDING.md#bnd-02-01) 确认根目录对 | 正常 | 已确认部分路径 | 已有实测 | RPC | [TEST-04](#test-04) | [三项目隔离](evidence/BND-03-VERIFICATION.md#2-2026-12-27-macos-逐根映射) | — |
| <a id="bnd-02-02"></a>[BND-02-02](../10-requirements/REQ-BINDING.md#bnd-02-02) 单根重绑 | 正常 | 已确认部分路径 | 已有实测 | RPC | [TEST-04](#test-04) | [单根确认与取消](evidence/BND-03-VERIFICATION.md#2-2026-12-27-macos-逐根映射) | — |
| <a id="bnd-02-03"></a>[BND-02-03](../10-requirements/REQ-BINDING.md#bnd-02-03) 保留失效映射 | 异常 | 已确认部分路径 | 已有实测 | RPC | [TEST-04](#test-04) | [移走根目录](evidence/BND-03-VERIFICATION.md#2-2026-12-27-macos-逐根映射) | — |

**原判定依据**　[Mac 逐根绑定与续聊](evidence/BND-03-VERIFICATION.md) 覆盖 CLI 重排、逐对改绑、失联拒写、宿主不可核验与独立重开，另验[非首目标根预览](evidence/BND-03-VERIFICATION.md#4-2026-12-27-单来源根与非首目标根)

## BND-03

**续聊工作目录** · [BND-03](../10-requirements/REQ-BINDING.md#req-bnd-03)

**补证重点**　从两个根的子目录分别续聊，核对相对文件实际位置，另验越界、无权限和回退父目录保护。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="bnd-03-01"></a>[BND-03-01](../10-requirements/REQ-BINDING.md#bnd-03-01) 保持工作目录 | 正常 | 已确认部分路径 | 已有实测 | Codex | [TEST-16](READINESS-SYNC.md#test-16) | [已信任根](evidence/BND-03-VERIFICATION.md#8-2026-12-28-已信任-git-连续换机与版本核对) | — |
| <a id="bnd-03-02"></a>[BND-03-02](../10-requirements/REQ-BINDING.md#bnd-03-02) 防止越界 | 底线 | 待核实 | 旧证待核 | Codex | [TEST-04](#test-04) | [旧 BND-03-02](evidence/RST-04-VERIFICATION.md#sample-bnd-03-02) | — |

**原判定依据**　[整合复验](evidence/BND-03-VERIFICATION.md#7-2026-12-28-整合恢复预览) · [原生项目信任](evidence/BND-03-VERIFICATION.md#5-2026-12-28-原生信任与工具落点) macOS 已信任 Git 子目录无 cwd 重开并核实工具落点，未信任 Git 和自定义根创建前暂停。[默认目标可改选，交接中信任变化时冻结](evidence/BND-03-VERIFICATION.md#6-2026-12-28-默认目标与未完成交接)。[已信任 Git 连续换机与版本核对](evidence/BND-03-VERIFICATION.md#8-2026-12-28-已信任-git-连续换机与版本核对)通过，未信任 Git 临时根原成功断言仍失败 · [Mac 连续换机与三后端整合](evidence/RST-04-VERIFICATION.md#11-2026-12-27-三后端整合) 两次重启按目标项目及 cwd 读回，另测多根子目录与相对工具落点 · [M1 多归属修复复验](evidence/RST-04-VERIFICATION.md#15-2026-12-27-m1-多归属修复复验) 按 ID 核对子目录和缺目录拒写 · [正式 Local 单线程补测](evidence/RST-04-VERIFICATION.md) · 单根映射至已有私有子目录 · [Mac 逐根绑定与续聊](evidence/BND-03-VERIFICATION.md) 核对根、普通子目录和嵌套根、[非首根重开](evidence/BND-03-VERIFICATION.md#4-2026-12-27-单来源根与非首目标根)、工具相对写入、两端归档原路径及[独立包重试](evidence/BND-03-VERIFICATION.md#3-2026-12-27-独立包与本机补证)

**原记录中的补证说明**　[两端文本补验](evidence/RST-04-VERIFICATION.md#19-2026-12-28-local-双向迁移与真实模型续聊)显式传 cwd。仍需补跨平台多根、不覆盖 cwd 的工具落点及跨设备业务版本归并

## 取证场景

- <a id="test-04"></a>**TEST-04 目录移动和项目重绑**（受控，P1）　两项目共享根与嵌套根，移动、重排、卸载再挂载。比较只改 cwd 与完整运行根，重启后不覆盖参数，回传并核对第三端。

## 旧样本追溯

按原始条件查阅历史记录。箭头指向需逐项核实的现行需求，末尾为原流程号。不得凭同号移交结论。

- <a id="old-bnd-01-01"></a>**BND-01-01**　首次恢复时存在同名候选，分别选择仅显式映射与允许按名称推荐 → [BND-01-01](READINESS-BINDING.md#bnd-01-01) · TEST-04
- <a id="old-bnd-01-02"></a>**BND-01-02**　唯一同名、目录不存在、未挂载、无人值守和再次运行 → [BND-01-03](READINESS-BINDING.md#bnd-01-03)、[BND-01-02](READINESS-BINDING.md#bnd-01-02) · TEST-04
- <a id="old-bnd-01-03"></a>**BND-01-03**　A 有同 Remote 的三个独立项目，B 绑定不同路径，随后改名再同步 → [BND-01-03](READINESS-BINDING.md#bnd-01-03) · TEST-04
- <a id="old-bnd-02-01"></a>**BND-02-01**　已绑定项目从 A 改为 B，另有同 Remote 的独立项目 → [BND-02-02](READINESS-BINDING.md#bnd-02-02) · TEST-04
- <a id="old-bnd-02-02"></a>**BND-02-02**　目录未挂载、项目读取失败或项目确已移除 → [BND-02-03](READINESS-BINDING.md#bnd-02-03) · TEST-04
- <a id="old-bnd-02-03"></a>**BND-02-03**　多根项目调整顺序，再使一个根目录不可用并发起无人值守同步 → [BND-02-01](READINESS-BINDING.md#bnd-02-01) · TEST-04
- <a id="old-bnd-02-04"></a>**BND-02-04**　两项目共享来源路径，目标目录不同，根目录顺序相反 → [BND-02-01](READINESS-BINDING.md#bnd-02-01)、[BND-02-02](READINESS-BINDING.md#bnd-02-02) · TEST-04
- <a id="old-bnd-03-01"></a>**BND-03-01**　多根项目的会话分别位于根、子目录和嵌套根，跨系统恢复后重启并回传 → [BND-03-01](READINESS-BINDING.md#bnd-03-01) · TEST-04
- <a id="old-bnd-03-02"></a>**BND-03-02**　cwd 在根外、匹配根未绑定、子目录缺失或路径越界 → [BND-03-02](READINESS-BINDING.md#bnd-03-02) · TEST-04
