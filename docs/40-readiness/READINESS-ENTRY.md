# ENT 产品入口与交互验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-ENTRY.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-ENTRY.md#windows-用例)

[ENT-01 可用的产品入口](#ent-01) · [ENT-02 任务结果与退出状态](#ent-02) · [ENT-03 已确认的操作决定](#ent-03)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。[旧样本](#旧样本追溯)只定位原范围，证据栏的旧号指向原记录，须核对适用断言后再判定。待补表示缺少已对齐的分项证据。

## ENT-01

**可用的产品入口** · [ENT-01](../10-requirements/REQ-ENTRY.md#req-ent-01)

**补证重点**　正式插件两种安装渠道分别检查版本定位、取消与不兼容程序隔离，模拟入口不能代替宿主安装。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="ent-01-01"></a>[ENT-01-01](../10-requirements/REQ-ENTRY.md#ent-01-01) 调用产品 | 正常 | 待核实 | 旧证待核 | 入口 | [TEST-01](#test-01) | [旧 ENT-01-01](evidence/ENT-01-VERIFICATION.md#sample-ent-01-01)、[旧 ENT-01-03](evidence/ENT-01-VERIFICATION.md#sample-ent-01-03) | — |
| <a id="ent-01-02"></a>[ENT-01-02](../10-requirements/REQ-ENTRY.md#ent-01-02) 补装程序 | 正常 | 待核实 | 旧证待核 | 入口 | [TEST-01](#test-01) | [旧 ENT-01-02](evidence/ENT-01-VERIFICATION.md#sample-ent-01-02) | — |
| <a id="ent-01-03"></a>[ENT-01-03](../10-requirements/REQ-ENTRY.md#ent-01-03) 拒绝安装 | 异常 | 待核实 | 旧证待核 | 入口 | [TEST-01](#test-01) | [旧 ENT-01-02](evidence/ENT-01-VERIFICATION.md#sample-ent-01-02) | — |
| <a id="ent-01-04"></a>[ENT-01-04](../10-requirements/REQ-ENTRY.md#ent-01-04) 隔离不兼容入口 | 异常 | 待核实 | 待补证 | 入口 | [TEST-38](READINESS-RELIABILITY.md#test-38) | 待补 | — |

**原判定依据**　[LV01 macOS](evidence/ENT-01-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux ARM64 开发复验](evidence/QRY-01-VERIFICATION.md#linux-arm64-2026-12-26)、[原候选 Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[macOS 原生候选包](evidence/ENT-01-VERIFICATION.md#11-2026-12-25-许可提示复验) 独立解包、正式配置及断源选版通过。[B16 返修复验](evidence/ENT-01-VERIFICATION.md#9-2026-12-24-b16-返修复验)伪终端取消明确未发布，退出 1。[ENT-01-01 B16](evidence/ENT-01-VERIFICATION.md#8-2026-12-24-b16-本地命令)原生 CLI 独立备份与查阅，核对成功、部分完成和用法错误。[ENT-01-03 客户端](evidence/ENT-01-VERIFICATION.md#4-2026-12-24-k10-集成复验)通过路由、授权与断连保护，CLI 可解析命令。[ENT-01-02 安装与 ENT-01-03 启动器](evidence/ENT-01-VERIFICATION.md#6-2026-12-24-k11-主线复验)通过模拟渠道与本机实包对照。[ENT-01-03 本机服务](evidence/ENT-01-VERIFICATION.md#7-2026-12-24-k13-本机服务)通过双环回和宿主退出验证

## ENT-02

**任务结果与退出状态** · [ENT-02](../10-requirements/REQ-ENTRY.md#req-ent-02)

**补证重点**　对照逐项真实结果、标准流和退出状态，关闭最后窗口时核对其他独立进程仍存在。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="ent-02-01"></a>[ENT-02-01](../10-requirements/REQ-ENTRY.md#ent-02-01) 表达任务结果 | 正常 | 待核实 | 旧证待核 | CLI | [TEST-01](#test-01) | [旧 ENT-02-02](evidence/QRY-02-VERIFICATION.md#sample-ent-02-02)、[旧 ENT-02-04](evidence/ENT-02-VERIFICATION.md#sample-ent-02-04) | — |
| <a id="ent-02-02"></a>[ENT-02-02](../10-requirements/REQ-ENTRY.md#ent-02-02) 关闭入口 | 正常 | 待核实 | 旧证待核 | 入口 | [TEST-31](#test-31) | [旧 ENT-02-01](evidence/ENT-02-VERIFICATION.md#sample-ent-02-01) | — |
| <a id="ent-02-03"></a>[ENT-02-03](../10-requirements/REQ-ENTRY.md#ent-02-03) 拒绝非法调用 | 异常 | 待核实 | 旧证待核 | CLI | [TEST-01](#test-01) | [旧 ENT-02-03](evidence/ENT-02-VERIFICATION.md#sample-ent-02-03) | — |

**原判定依据**　[固定快照搜索](evidence/QRY-02-VERIFICATION.md#逐项实测)无命中退出 0 · [第七批普通用户复验](evidence/QRY-01-VERIFICATION.md#第七批普通用户复验-2026-12-26) · [LV01 macOS](evidence/ENT-02-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[macOS 原生候选包](evidence/ENT-02-VERIFICATION.md#39-2026-12-25-许可提示复验) 标准流、确认与退出通过。[跨项目单答复复验](evidence/ENT-02-VERIFICATION.md#37-2026-12-25-跨项目单答复复验) B 取消或暂缓不影响 A。[双答复复验](evidence/ENT-02-VERIFICATION.md#36-2026-12-25-双答复复验) 取消和暂缓返回明确结果与退出码 1。[联合确认与断源复验](evidence/ENT-02-VERIFICATION.md#35-2026-12-25-联合确认与断源复验) 终端确认、JSON 结果和非法参数退出复验通过。[正式配置断源读回](evidence/ENT-02-VERIFICATION.md#34-2026-12-25-正式配置断源读回) ENT-02-03 正常终端和 JSON 整读退出 0，待确认与拒读退出 1，非法 limit=0 和无效 --offline-read 值退出 2。 [ENT-02-03 复验](evidence/ENT-02-VERIFICATION.md#4-2026-12-24-f06-集成复验)（`e255004`）通过入口层验证。非法参数退出 2，合法请求一次分派，错误 JSON 单文档且脱敏。[ENT-02-01 生命周期](evidence/ENT-02-VERIFICATION.md#8-2026-12-24-k10-集成复验)通过受控末窗与宿主中断验证。[CLI 复验](evidence/ENT-02-VERIFICATION.md#9-2026-12-24-cli-能力与未发布结果)覆盖能力提示、全跳过和逐项失败。[LA01](evidence/ENT-02-VERIFICATION.md#12-2026-12-25-la01-acl-复验) 首次配置摘要和明文预览退出 0，六类非法调用退出 2。[LA10](evidence/ENT-02-VERIFICATION.md#20-2026-12-25-la10-终端状态与年份边界) 年份越界且带时间条件时报告缺口并退出 1。空仓库或无命中退出 0，非空仓库缺引用、失效游标或范围内匿名缺口退出 1，范围外不可读成员不影响空页。查询含时间缺口时各页均退出 1，即使本页只有命中。[LA11](evidence/ENT-02-VERIFICATION.md#33-2026-12-25-la11-引号转义复验) 十五组非法参数退出 2，三个读取命令遇残留载荷或版本不符退出 1，合法操作读回退出 0

## ENT-03

**已确认的操作决定** · [ENT-03](../10-requirements/REQ-ENTRY.md#req-ent-03)

**补证重点**　在原候选、换版和暂缓三次答复前后分别读回决定。CLI 执行选主，预览 RPC 不取得执行权。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="ent-03-01"></a>[ENT-03-01](../10-requirements/REQ-ENTRY.md#ent-03-01) 采用明确决定 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-20](READINESS-SYNC.md#test-20) | [旧 ENT-03-01](evidence/ENT-03-VERIFICATION.md#sample-ent-03-01) | — |
| <a id="ent-03-02"></a>[ENT-03-02](../10-requirements/REQ-ENTRY.md#ent-03-02) 废止过期决定 | 底线 | 已确认部分路径 | 已有实测 | RPC | [TEST-20](READINESS-SYNC.md#test-20) | [过期答复](evidence/ENT-03-VERIFICATION.md#lv01-macos-2026-12-25) | — |
| <a id="ent-03-03"></a>[ENT-03-03](../10-requirements/REQ-ENTRY.md#ent-03-03) 暂缓决定 | 异常 | 待核实 | 待补证 | RPC | [TEST-21](READINESS-SYNC.md#test-21) | 待补 | — |

**原判定依据**　[LV01 macOS](evidence/ENT-03-VERIFICATION.md#lv01-macos-2026-12-25)、[补证](evidence/QRY-01-VERIFICATION.md#lv01-macos-许可与发布锁)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[跨项目单答复复验](evidence/ENT-03-VERIFICATION.md#21-2026-12-25-跨项目单答复复验) B 取消或暂缓不影响 A。[双答复复验](evidence/ENT-03-VERIFICATION.md#20-2026-12-25-双答复复验) 发布取消或暂缓优先，两种顺序共 12 组通过。[联合确认与断源复验](evidence/ENT-03-VERIFICATION.md#19-2026-12-25-联合确认与断源复验) 按终端提示顺序双确认成功。[正式配置断源读回](evidence/ENT-03-VERIFICATION.md#18-2026-12-25-正式配置断源读回) ENT-03-01 仅 mask 完成发布且仍拒读。双确认取得许可，取消、暂缓、无人值守缺确认、过期和撤权后重放均未新增许可。独立许可变更的 published 为 false。 [LA12 目标复验](evidence/ENT-03-VERIFICATION.md#17-2026-12-25-la12-目标复验) 越目标请求未消费原确认。[LA12 ENT-03-01](evidence/ENT-03-VERIFICATION.md#16-2026-12-25-la12) 配置与绑定跨连接答复均拒绝。零时限配置拒绝且目标仍空，绑定暂缓和重放均未额外提交。[ENT-03-01 LA04](evidence/ENT-03-VERIFICATION.md#11-2026-12-25-la04)、[改选失败](evidence/ENT-03-VERIFICATION.md#15-2026-12-25-la04-改选失败)、[候选恢复](evidence/ENT-03-VERIFICATION.md#14-2026-12-25-la04-候选恢复)及[确认失效复验](evidence/ENT-03-VERIFICATION.md#12-2026-12-25-la04-复验)及[离线暂缓](evidence/ENT-03-VERIFICATION.md#13-2026-12-25-la04-离线暂缓) 确认后保存一次，暂缓、目录替换、锁冲突与重复答复均未成功提交。[ENT-03-01 服务授权](evidence/ENT-03-VERIFICATION.md#4-2026-12-24-k10-集成复验)通过派发前检查及拒绝路径保护。[LA07 组合复验](evidence/SEC-01-VERIFICATION.md#13-2026-12-25-la07-组合复验)覆盖候选变化、取消、暂缓及版本复用免确认。[LA02 ENT-03-01](evidence/ENT-03-VERIFICATION.md#8-2026-12-25-la02) 取消、换目录与并发答复不会重复提交。[复验](evidence/ENT-03-VERIFICATION.md#9-2026-12-25-la02-复验) 空目录替换后重新提问，旧答复不写入。[主线整合](evidence/ENT-03-VERIFICATION.md#10-2026-12-25-la02-主线整合) 候选变化重问与遮盖复核分别通过

## 取证场景

- <a id="test-01"></a>**TEST-01 首次安装与配置**（宿主，P0）　插件双渠道，已有 CLI、默认或自定义 Registry、无工具链安装、拒绝及复检失败。核对实际版本、凭证页回收和首次发布分离。
- <a id="test-31"></a>**TEST-31 多入口同时运行**（受控，P1）　App 写入时另一入口竞争，关闭最后窗口再解除暂停。独立 Web 由启动者结束，另验环回限制。

## 旧样本追溯

按原始条件查阅历史记录。箭头指向需逐项核实的现行需求，末尾为原流程号。不得凭同号移交结论。

- <a id="old-ent-01-01"></a>**ENT-01-01**　未启动 App、Web 或 Sync App Server，在 Codex 内通过 Skill 调用 CLI → [ENT-01-01](READINESS-ENTRY.md#ent-01-01) · TEST-01、TEST-31
- <a id="old-ent-01-02"></a>**ENT-01-02**　从两个插件渠道分别测试兼容 CLI、CLI 缺失或不兼容、有无 npm、自定义 Registry、拒绝安装与复检失败 → [ENT-01-02](READINESS-ENTRY.md#ent-01-02)、[ENT-01-03](READINESS-ENTRY.md#ent-01-03) · TEST-01
- <a id="old-ent-01-03"></a>**ENT-01-03**　分别使用原生 CLI、npm 启动器、App 和 Web，不安装 Plugin → [ENT-01-01](READINESS-ENTRY.md#ent-01-01) · TEST-01
- <a id="old-ent-01-04"></a>**ENT-01-04**　同时安装多版 CLI，分别从四入口启动，交叉升级 → [ENT-01-04](READINESS-ENTRY.md#ent-01-04) · TEST-01、TEST-38
- <a id="old-ent-02-01"></a>**ENT-02-01**　分别在空闲和正在写入时关闭 App 最后一个窗口，同时有独立启动的 Web 前台进程 → [ENT-02-02](READINESS-ENTRY.md#ent-02-02) · TEST-31
- <a id="old-ent-02-02"></a>**ENT-02-02**　分别执行无命中查询、目录无效的恢复及部分项目未完成的同步 → [ENT-02-01](READINESS-ENTRY.md#ent-02-01) · TEST-30
- <a id="old-ent-02-03"></a>**ENT-02-03**　逐项核对命令树、帮助中的可用范围、参数互斥、版本、标准流及退出状态 → [ENT-02-03](READINESS-ENTRY.md#ent-02-03) · TEST-01
- <a id="old-ent-02-04"></a>**ENT-02-04**　混合成功、待确认、需凭证与无交互调用 → [ENT-02-01](READINESS-ENTRY.md#ent-02-01) · TEST-01
- <a id="old-ent-03-01"></a>**ENT-03-01**　分别从四入口处理同一组待选候选，另测暂缓、候选变化和无人值守。Local CLI 分测仅备份、独立同意、取消、暂缓、过期重放及非交互缺确认 → [ENT-03-01](READINESS-ENTRY.md#ent-03-01) · TEST-01、TEST-20、TEST-22、TEST-24
- <a id="old-ent-03-02"></a>**ENT-03-02**　通过 Skill 确认多个事项，分别同意、拒绝、暂缓、重复调用和变更候选后重试 → [ENT-03-02](READINESS-ENTRY.md#ent-03-02)、[ENT-03-03](READINESS-ENTRY.md#ent-03-03) · TEST-01
- <a id="old-ent-03-03"></a>**ENT-03-03**　按项目查找历史、定位命中轮次、分页展开工具结果，含多个版本与历史指令 → [QRY-03-01](READINESS-QUERY.md#qry-03-01)、[QRY-04-07](READINESS-QUERY.md#qry-04-07) · TEST-28
