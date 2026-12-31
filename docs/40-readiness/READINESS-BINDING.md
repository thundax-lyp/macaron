# BND 项目绑定与路径映射验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-BINDING.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-BINDING.md#windows-用例)

[BND-01 已确认的项目关联](#bnd-01) · [BND-02 逐根目录映射](#bnd-02) · [BND-03 续聊工作目录](#bnd-03)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。待补证表示缺少已对齐的分项证据。

## BND-01

**已确认的项目关联** · [BND-01](../10-requirements/REQ-BINDING.md#req-bnd-01)

[设计依据](../30-designs/DESIGN.md#53-绑定与原生应用) · **补证重点**　使用同名独立克隆，分别确认关联和创建，拒绝后比较实际目录树。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="bnd-01-01"></a>[BND-01-01](../10-requirements/REQ-BINDING.md#bnd-01-01) 确认项目身份 | 正常 | 已确认部分路径 | 已有实测 | RPC | [本机项目与路径确认](../../crates/macaron-runtime/src/config/setup/projects.rs) | [TEST-04](#test-04) | [确认项目身份](evidence/BND-01-VERIFICATION.md#evidence-bnd-01-01) | — |
| <a id="bnd-01-02"></a>[BND-01-02](../10-requirements/REQ-BINDING.md#bnd-01-02) 创建目录 | 正常 | 已实现 | 已有实测 | RPC | [核验同卷预览，单独确认在原父卷创建](../../crates/macaron-runtime/src/config/setup/projects.rs) | [TEST-04](#test-04) | [原父卷授权、目标卷失联与临时覆盖对照](evidence/BND-01-VERIFICATION.md#evidence-bnd-01-02) | — |
| <a id="bnd-01-03"></a>[BND-01-03](../10-requirements/REQ-BINDING.md#bnd-01-03) 拒绝猜测关联 | 底线 | 已确认部分路径 | 已有实测 | RPC | [候选与确认分开，推荐排序待核](../../crates/macaron-runtime/src/project/binding.rs) | [TEST-04](#test-04) | [拒绝猜测关联](evidence/BND-01-VERIFICATION.md#evidence-bnd-01-03) | — |

## BND-02

**逐根目录映射** · [BND-02](../10-requirements/REQ-BINDING.md#req-bnd-02)

[设计依据](../30-designs/DESIGN.md#53-绑定与原生应用) · **补证重点**　两个项目共享同一来源根，按项目逐对读回；实挂载失联后核实未创建替代目录。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="bnd-02-01"></a>[BND-02-01](../10-requirements/REQ-BINDING.md#bnd-02-01) 确认根目录对 | 正常 | 已确认部分路径 | 已有实测 | RPC | [按项目核对来源根与目标根](../../crates/macaron-runtime/src/restore/mapping.rs) | [TEST-04](#test-04) | [三项目隔离](evidence/BND-03-VERIFICATION.md#macos-逐根映射-2026-12-27) | — |
| <a id="bnd-02-02"></a>[BND-02-02](../10-requirements/REQ-BINDING.md#bnd-02-02) 单根重绑 | 正常 | 已确认部分路径 | 已有实测 | RPC | [确认变更的路径对](../../crates/macaron-runtime/src/config/setup/projects.rs) | [TEST-04](#test-04) | [单根确认与取消](evidence/BND-03-VERIFICATION.md#macos-逐根映射-2026-12-27) | — |
| <a id="bnd-02-03"></a>[BND-02-03](../10-requirements/REQ-BINDING.md#bnd-02-03) 保留失效映射 | 异常 | 已确认部分路径 | 已有实测 | RPC | [复核目标有效性](../../crates/macaron-runtime/src/restore/mapping.rs) | [TEST-04](#test-04) | [移走根目录](evidence/BND-03-VERIFICATION.md#macos-逐根映射-2026-12-27) | — |

## BND-03

**续聊工作目录** · [BND-03](../10-requirements/REQ-BINDING.md#req-bnd-03)

[设计依据](../30-designs/DESIGN.md#53-绑定与原生应用) · **补证重点**　从两个根的子目录分别续聊，核对相对文件实际位置，另验越界、无权限和回退父目录保护。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="bnd-03-01"></a>[BND-03-01](../10-requirements/REQ-BINDING.md#bnd-03-01) 保持工作目录 | 正常 | 已确认部分路径 | 已有实测 | Codex | [按路径分量拼接相对子目录](../../crates/macaron-runtime/src/restore/mapping.rs) | [TEST-16](READINESS-SYNC.md#test-16) | [保持工作目录](evidence/BND-03-VERIFICATION.md#evidence-bnd-03-01) | — |
| <a id="bnd-03-02"></a>[BND-03-02](../10-requirements/REQ-BINDING.md#bnd-03-02) 防止越界 | 底线 | 已确认部分路径 | 已有实测 | Codex | [最深根消歧与越界检查](../../crates/macaron-runtime/src/restore/mapping.rs) | [TEST-04](#test-04) | [防止越界](evidence/BND-03-VERIFICATION.md#evidence-bnd-03-02) | — |

**补证范围**　[两端文本补验](evidence/RST-04-VERIFICATION.md#local-双向迁移与真实模型续聊-2026-12-28)显式传 cwd。仍需补跨平台多根、不覆盖 cwd 的工具落点及跨设备业务版本归并

## 取证场景

- <a id="test-04"></a>**TEST-04 目录移动和项目重绑**（受控，P1）　两项目共享根与嵌套根，移动、重排、卸载再挂载。比较只改 cwd 与完整运行根，重启后不覆盖参数，回传并核对第三端。

## 复测条件与适用需求

以下条件用于复测，按所列需求分别核对结果。

- 首次恢复时存在同名候选，分别选择仅显式映射与允许按名称推荐 → [BND-01-01](READINESS-BINDING.md#bnd-01-01) · TEST-04
- 唯一同名、目录不存在、未挂载、无人值守和再次运行 → [BND-01-03](READINESS-BINDING.md#bnd-01-03)、[BND-01-02](READINESS-BINDING.md#bnd-01-02) · TEST-04
- A 有同 Remote 的三个独立项目，B 绑定不同路径，随后改名再同步 → [BND-01-03](READINESS-BINDING.md#bnd-01-03) · TEST-04
- 已绑定项目从 A 改为 B，另有同 Remote 的独立项目 → [BND-02-02](READINESS-BINDING.md#bnd-02-02) · TEST-04
- 目录未挂载、项目读取失败或项目确已移除 → [BND-02-03](READINESS-BINDING.md#bnd-02-03) · TEST-04
- 多根项目调整顺序，再使一个根目录不可用并发起无人值守同步 → [BND-02-01](READINESS-BINDING.md#bnd-02-01) · TEST-04
- 两项目共享来源路径，目标目录不同，根目录顺序相反 → [BND-02-01](READINESS-BINDING.md#bnd-02-01)、[BND-02-02](READINESS-BINDING.md#bnd-02-02) · TEST-04
- 多根项目的会话分别位于根、子目录和嵌套根，跨系统恢复后重启并回传 → [BND-03-01](READINESS-BINDING.md#bnd-03-01) · TEST-04
- cwd 在根外、匹配根未绑定、子目录缺失或路径越界 → [BND-03-02](READINESS-BINDING.md#bnd-03-02) · TEST-04
