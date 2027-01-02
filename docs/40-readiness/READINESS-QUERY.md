# QRY 归档与历史查询验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-QUERY.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-QUERY.md#windows-用例)

[QRY-01 离线归档项目](#qry-01) · [QRY-02 历史命中集合](#qry-02) · [QRY-03 固定版本的历史页](#qry-03) · [QRY-04 获准返回的历史内容](#qry-04)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。待补证表示缺少已对齐的分项证据。

## QRY-01

**离线归档项目** · [QRY-01](../10-requirements/REQ-QUERY.md#req-qry-01)

[设计依据](../30-designs/DESIGN.md#31-离线归档与只读访问) · **补证重点**　断源读取后交叉核对项目归档、解除归档和原生线程标记，不能用恢复线程代替查阅。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="qry-01-01"></a>[QRY-01-01](../10-requirements/REQ-QUERY.md#qry-01-01) 离线读取 | 正常 | 已实现 | 已有实测 | CLI | [按本机许可打开已发布历史](../../crates/macaron-runtime/src/query/offline/query.rs) | [TEST-26](#test-26) | [离线读取](evidence/QRY-01-VERIFICATION.md#evidence-qry-01-01) | — |
| <a id="qry-01-02"></a>[QRY-01-02](../10-requirements/REQ-QUERY.md#qry-01-02) 归档项目 | 正常 | 已确认部分路径 | 已有实测 | RPC | [默认过滤归档项目](../../crates/macaron-runtime/src/restore/project.rs) | [TEST-26](#test-26) | [归档项目](evidence/QRY-01-VERIFICATION.md#evidence-qry-01-02) | — |
| <a id="qry-01-03"></a>[QRY-01-03](../10-requirements/REQ-QUERY.md#qry-01-03) 解除项目归档 | 正常 | 已确认部分路径 | 已有实测 | RPC | [变更项目归档标记](../../crates/macaron-runtime/src/backup/formal.rs) | [TEST-26](#test-26) | [解除项目归档](evidence/QRY-01-VERIFICATION.md#evidence-qry-01-03) | — |
| <a id="qry-01-04"></a>[QRY-01-04](../10-requirements/REQ-QUERY.md#qry-01-04) 保留原生归档状态 | 异常 | 已实现 | 已有实测 | RPC | [归档状态不明时在创建写客户端前暂停](../../crates/macaron-runtime/src/sync/execution.rs) | [TEST-26](#test-26) | [已归档与活动两方向均保持原状态，未采集逐帧日志](evidence/QRY-01-VERIFICATION.md#evidence-qry-01-04) | — |

## QRY-02

**历史命中集合** · [QRY-02](../10-requirements/REQ-QUERY.md#req-qry-02)

[设计依据](../30-designs/DESIGN.md#24-历史查询) · **补证重点**　对照固定集合、时间边界与未知字段。无关键词读取须覆盖不含搜索词的材料。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="qry-02-01"></a>[QRY-02-01](../10-requirements/REQ-QUERY.md#qry-02-01) 跨项目定位 | 正常 | 已确认部分路径 | 已有实测 | RPC | [多项目搜索与版本选择](../../crates/macaron-runtime/src/query/offline/query.rs) | [TEST-27](#test-27) | [跨项目定位](evidence/QRY-02-VERIFICATION.md#evidence-qry-02-01) | — |
| <a id="qry-02-02"></a>[QRY-02-02](../10-requirements/REQ-QUERY.md#qry-02-02) 按发生时间筛选 | 正常 | 已确认部分路径 | 已有实测 | RPC | [取消息时间进行筛选](../../crates/macaron-runtime/src/query/search.rs) | [TEST-29](#test-29) | [按发生时间筛选](evidence/QRY-02-VERIFICATION.md#evidence-qry-02-02) | — |
| <a id="qry-02-03"></a>[QRY-02-03](../10-requirements/REQ-QUERY.md#qry-02-03) 枚举项目 | 正常 | 已实现 | 已有实测 | CLI | [历史项目入口](../../crates/macaron-app-server/src/in_process/projects.rs)按[项目与来源授权](../../crates/macaron-runtime/src/query/offline/query.rs)枚举 | [TEST-27](#test-27) | [双设备逐页比对与撤权](evidence/QRY-02-VERIFICATION.md#evidence-qry-02-03) | — |
| <a id="qry-02-04"></a>[QRY-02-04](../10-requirements/REQ-QUERY.md#qry-02-04) 枚举会话 | 正常 | 已确认部分路径 | 已有实测 | RPC | [按快照列出会话](../../crates/macaron-runtime/src/query/mod.rs) | [TEST-27](#test-27) | [枚举会话](evidence/QRY-02-VERIFICATION.md#evidence-qry-02-04) | — |
| <a id="qry-02-05"></a>[QRY-02-05](../10-requirements/REQ-QUERY.md#qry-02-05) 枚举轮次 | 正常 | 已确认部分路径 | 已有实测 | RPC | [轮次定位与顺序分页](../../crates/macaron-runtime/src/query/mod.rs) | [TEST-27](#test-27) | [枚举轮次](evidence/QRY-02-VERIFICATION.md#evidence-qry-02-05) | — |
| <a id="qry-02-06"></a>[QRY-02-06](../10-requirements/REQ-QUERY.md#qry-02-06) 无关键词读取 | 正常 | 已确认部分路径 | 已有实测 | RPC | [无关键词列表及正文页](../../crates/macaron-runtime/src/query/mod.rs) | [TEST-28](#test-28) | [无关键词读取](evidence/QRY-02-VERIFICATION.md#evidence-qry-02-06) | — |
| <a id="qry-02-07"></a>[QRY-02-07](../10-requirements/REQ-QUERY.md#qry-02-07) 区分查询字段 | 正常 | 已确认部分路径 | 已有实测 | RPC | [正文匹配与标题列表分开](../../crates/macaron-runtime/src/query/search.rs) | [TEST-27](#test-27) | [区分查询字段](evidence/QRY-02-VERIFICATION.md#evidence-qry-02-07) | — |
| <a id="qry-02-08"></a>[QRY-02-08](../10-requirements/REQ-QUERY.md#qry-02-08) 时间边界 | 正常 | 已确认部分路径 | 已有实测 | RPC | [时间归一化及左闭右开比较](../../crates/macaron-runtime/src/query/search.rs) | [TEST-29](#test-29) | [时间边界](evidence/QRY-02-VERIFICATION.md#evidence-qry-02-08) | — |
| <a id="qry-02-09"></a>[QRY-02-09](../10-requirements/REQ-QUERY.md#qry-02-09) 提示覆盖不足 | 异常 | 已实现 | 已有实测 | RPC | [汇总可查范围与缺口](../../crates/macaron-runtime/src/query/search.rs) | [TEST-27](#test-27) | [提示覆盖不足](evidence/QRY-02-VERIFICATION.md#evidence-qry-02-09) | — |
| <a id="qry-02-10"></a>[QRY-02-10](../10-requirements/REQ-QUERY.md#qry-02-10) 保留未知时间 | 异常 | 已确认部分路径 | 已有实测 | RPC | [缺时间时的筛选分支](../../crates/macaron-runtime/src/query/search.rs) | [TEST-29](#test-29) | [保留未知时间](evidence/QRY-02-VERIFICATION.md#evidence-qry-02-10) | — |

## QRY-03

**固定版本的历史页** · [QRY-03](../10-requirements/REQ-QUERY.md#req-qry-03)

[设计依据](../30-designs/DESIGN.md#24-历史查询) · **补证重点**　按记录位置核对页间完整性和重复，跨版本、长内容及旧游标失效分别判定。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="qry-03-01"></a>[QRY-03-01](../10-requirements/REQ-QUERY.md#qry-03-01) 固定页内版本 | 正常 | 已确认部分路径 | 已有实测 | RPC | [固定版本读回](../../crates/macaron-runtime/src/query/offline/query.rs) | [TEST-27](#test-27) | [固定页内版本](evidence/QRY-03-VERIFICATION.md#evidence-qry-03-01) | — |
| <a id="qry-03-02"></a>[QRY-03-02](../10-requirements/REQ-QUERY.md#qry-03-02) 分页无遗漏 | 正常 | 已确认部分路径 | 已有实测 | RPC | [页位置与后续游标](../../crates/macaron-runtime/src/query/mod.rs) | [TEST-27](#test-27) | [分页无遗漏](evidence/QRY-03-VERIFICATION.md#evidence-qry-03-02) | — |
| <a id="qry-03-03"></a>[QRY-03-03](../10-requirements/REQ-QUERY.md#qry-03-03) 分页无重复 | 正常 | 已确认部分路径 | 已有实测 | RPC | [按命中位置续页](../../crates/macaron-runtime/src/query/search.rs) | [TEST-27](#test-27) | [分页无重复](evidence/QRY-03-VERIFICATION.md#evidence-qry-03-03) | — |
| <a id="qry-03-04"></a>[QRY-03-04](../10-requirements/REQ-QUERY.md#qry-03-04) 长内容续读 | 正常 | 已确认部分路径 | 已有实测 | RPC | [长记录分段与偏移](../../crates/macaron-runtime/src/query/mod.rs) | [TEST-27](#test-27) | [长内容续读](evidence/QRY-03-VERIFICATION.md#evidence-qry-03-04) | — |
| <a id="qry-03-05"></a>[QRY-03-05](../10-requirements/REQ-QUERY.md#qry-03-05) 版本分组 | 正常 | 已确认部分路径 | 已有实测 | RPC | [按会话聚合快照，跨设备同版去重待验](../../crates/macaron-runtime/src/query/aggregate.rs) | [TEST-27](#test-27) | [版本分组](evidence/QRY-03-VERIFICATION.md#evidence-qry-03-05) | — |
| <a id="qry-03-06"></a>[QRY-03-06](../10-requirements/REQ-QUERY.md#qry-03-06) 防止版本串读 | 异常 | 已确认部分路径 | 已有实测 | RPC | [按指定版本读取](../../crates/macaron-runtime/src/repository/published.rs) | [TEST-27](#test-27) | [防止版本串读](evidence/QRY-03-VERIFICATION.md#evidence-qry-03-06) | — |
| <a id="qry-03-07"></a>[QRY-03-07](../10-requirements/REQ-QUERY.md#qry-03-07) 观察失效 | 异常 | 已确认部分路径 | 已有实测 | RPC | [固定版本并复核授权与游标](../../crates/macaron-runtime/src/query/offline/query.rs) | [TEST-27](#test-27) | [固定观察可翻页，换权后拒绝旧游标](evidence/QRY-03-VERIFICATION.md#evidence-qry-03-07) | — |
| <a id="qry-03-08"></a>[QRY-03-08](../10-requirements/REQ-QUERY.md#qry-03-08) 查询只读 | 底线 | 已确认部分路径 | 已有实测 | RPC | [读取前后复核许可](../../crates/macaron-runtime/src/query/reader.rs) | [TEST-27](#test-27) | [查询只读](evidence/QRY-03-VERIFICATION.md#evidence-qry-03-08) | — |

## QRY-04

**获准返回的历史内容** · [QRY-04](../10-requirements/REQ-QUERY.md#req-qry-04)

[设计依据](../30-designs/DESIGN.md#24-历史查询) · **补证重点**　[CLI 单次分析](../20-interfaces/INTERFACE.md#model-analysis)使用禁用工具的临时会话，窗口交互用合成确认，Skill 不代办。比较授权清单、工具实际交付和模型首个请求。共同历史、漏交付、撤权无泄露分别取证，本人阅读不能代替模型授权。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="qry-04-01"></a>[QRY-04-01](../10-requirements/REQ-QUERY.md#qry-04-01) 授予本机阅读 | 正常 | 已确认部分路径 | 已有实测 | RPC | [签发与复核本机阅读许可](../../crates/macaron-runtime/src/query/offline/mod.rs) | [TEST-28](#test-28) | [授予本机阅读](evidence/QRY-04-VERIFICATION.md#evidence-qry-04-01) | — |
| <a id="qry-04-02"></a>[QRY-04-02](../10-requirements/REQ-QUERY.md#qry-04-02) 授权 AI 取数 | 正常 | 已实现 | 已有实测 | CLI、宿主 | [按用途、版本成员与清单摘要交付](../../crates/macaron-app-server/src/local/model.rs) | [TEST-28](#test-28) | [授权 AI 取数](evidence/QRY-04-VERIFICATION.md#evidence-qry-04-02) | — |
| <a id="qry-04-03"></a>[QRY-04-03](../10-requirements/REQ-QUERY.md#qry-04-03) 解析交付记录 | 正常 | 已确认部分路径 | 已有实测 | CLI | [记录投影和分段元数据，外部工具独立解析待验](../../crates/macaron-runtime/src/query/mod.rs) | [TEST-28](#test-28) | [解析交付记录](evidence/QRY-04-VERIFICATION.md#evidence-qry-04-03) | — |
| <a id="qry-04-04"></a>[QRY-04-04](../10-requirements/REQ-QUERY.md#qry-04-04) 定位原记录 | 正常 | 已实现 | 已有实测 | CLI | [固定来源与版本定位](../../crates/macaron-runtime/src/repository/published.rs) | [TEST-28](#test-28) | [定位原记录](evidence/QRY-04-VERIFICATION.md#evidence-qry-04-04) | — |
| <a id="qry-04-05"></a>[QRY-04-05](../10-requirements/REQ-QUERY.md#qry-04-05) 识别共同历史 | 正常 | 已实现 | 已有实测 | CLI | [比较多版本共同记录](../../crates/macaron-runtime/src/query/mod.rs) | [TEST-28](#test-28) | [识别共同历史](evidence/QRY-04-VERIFICATION.md#evidence-qry-04-05) | — |
| <a id="qry-04-06"></a>[QRY-04-06](../10-requirements/REQ-QUERY.md#qry-04-06) 集合交付完整 | 正常 | 已确认部分路径 | 已有实测 | CLI | [按授权选版，跨项目逐项交付待核](../../crates/macaron-runtime/src/query/offline/query.rs) | [TEST-28](#test-28) | [集合交付完整](evidence/QRY-04-VERIFICATION.md#evidence-qry-04-06) | — |
| <a id="qry-04-07"></a>[QRY-04-07](../10-requirements/REQ-QUERY.md#qry-04-07) 隔离历史指令 | 底线 | 已确认部分路径 | 已有实测 | 宿主 | [按历史条目投影查询结果](../../crates/macaron-runtime/src/query/mod.rs) | [TEST-28](#test-28) | [历史命令未执行，无关文件读取待验](evidence/QRY-04-VERIFICATION.md#evidence-qry-04-07) | — |
| <a id="qry-04-08"></a>[QRY-04-08](../10-requirements/REQ-QUERY.md#qry-04-08) 隔离模型授权 | 底线 | 已实现 | 已有实测 | CLI、宿主 | [独立确认与隔离通道](../../crates/macaron-app-server/src/in_process/analysis.rs) | [TEST-28](#test-28) | [隔离模型授权](evidence/QRY-04-VERIFICATION.md#evidence-qry-04-08) | — |
| <a id="qry-04-09"></a>[QRY-04-09](../10-requirements/REQ-QUERY.md#qry-04-09) 独立授权附件 | 底线 | 已实现 | 已有实测 | 宿主 | [单图确认和限长取数](../../crates/macaron-app-server/src/local/model.rs) | [TEST-28](#test-28) | [正文隔离、拒绝跳转与实收字节](evidence/QRY-04-VERIFICATION.md#evidence-qry-04-09) | — |
| <a id="qry-04-10"></a>[QRY-04-10](../10-requirements/REQ-QUERY.md#qry-04-10) 阻断旧续页 | 底线 | 已确认部分路径 | 已有实测 | RPC | [续页前重查许可](../../crates/macaron-runtime/src/query/offline/mod.rs) | [TEST-27](#test-27) | [阻断旧续页](evidence/QRY-04-VERIFICATION.md#evidence-qry-04-10) | — |
| <a id="qry-04-11"></a>[QRY-04-11](../10-requirements/REQ-QUERY.md#qry-04-11) 隔离未授权项目 | 底线 | 已确认部分路径 | 已有实测 | RPC | [核对项目可读范围](../../crates/macaron-runtime/src/query/offline/query.rs) | [TEST-27](#test-27) | [隔离未授权项目](evidence/QRY-04-VERIFICATION.md#evidence-qry-04-11) | — |
| <a id="qry-04-12"></a>[QRY-04-12](../10-requirements/REQ-QUERY.md#qry-04-12) 模型侧遮盖 | 底线 | 已实现 | 已有实测 | CLI、宿主 | [跳过无输出命令，函数结果先遮盖再摘录](../../crates/macaron-runtime/src/query/model.rs) | [TEST-28](#test-28) | [模型侧遮盖](evidence/QRY-04-VERIFICATION.md#evidence-qry-04-12) | — |
| <a id="qry-04-13"></a>[QRY-04-13](../10-requirements/REQ-QUERY.md#qry-04-13) 提交前过滤 | 底线 | 已实现 | 已有实测 | CLI、宿主 | [提交前复核并限制字段](../../crates/macaron-app-server/src/local/model.rs)及[接收端隔离](../../crates/macaron-adapters/src/provider/capture.rs) | [TEST-28](#test-28) | [提交前过滤](evidence/QRY-04-VERIFICATION.md#evidence-qry-04-13) | — |
| <a id="qry-04-14"></a>[QRY-04-14](../10-requirements/REQ-QUERY.md#qry-04-14) 会话授权到期 | 底线 | 已实现 | 已有实测 | CLI、宿主 | [单次使用与撤销](../../crates/macaron-app-server/src/local/model.rs) | [TEST-28](#test-28) | [会话授权到期](evidence/QRY-04-VERIFICATION.md#evidence-qry-04-14) | — |
| <a id="qry-04-15"></a>[QRY-04-15](../10-requirements/REQ-QUERY.md#qry-04-15) 跨版本附件隔离 | 底线 | 已实现 | 已有实测 | 宿主 | [按会话、固定材料与图片引用复核](../../crates/macaron-app-server/src/local/model.rs) | [TEST-28](#test-28) | [两版同位置复用旧引用被拒](evidence/QRY-04-VERIFICATION.md#evidence-qry-04-15) | — |
| <a id="qry-04-16"></a>[QRY-04-16](../10-requirements/REQ-QUERY.md#qry-04-16) 集合交付不全 | 底线 | 已实现 | 已有实测 | CLI | [确认选页批量回执](../../crates/macaron-app-server/src/in_process/analysis.rs)与[宿主逐页回执](../../crates/macaron-app-server/src/local/model.rs) | [TEST-28](#test-28) | [断读、损坏、未知回执、撤权与重新核对](evidence/QRY-04-VERIFICATION.md#evidence-qry-04-16) | — |

## 取证场景

- <a id="test-26"></a>**TEST-26 项目归档与离线阅读**（确定性，P1）　归档后断网分页，再显式恢复、解档。普通项目与 Default 移走最后成员后重放确认，另测图片逐路径授权变化。
- <a id="test-27"></a>**TEST-27 多来源检索与版本去重**（受控）　每页一条，多来源共享前缀及各自独有词，按旧快照和选主前后比对。撤销唯一可见来源再续页。
- <a id="test-28"></a>**TEST-28 当前对话引用跨项目历史**（宿主，P1）　无关键词遍历与命中读取分别核对独立清单、交付位置和模型首个请求。中途换版、撤权、损坏和拒读逐一注入。按[集合交付不全](#qry-04-16)比对重复页、未确认页和补读后的实际输入，失权只提示未完成。
- <a id="test-29"></a>**TEST-29 跨时区检索与分页**（确定性，P1）　同秒与乱序记录，单边区间、等价时区、跨日边界、缺时间旧索引。翻页时换时区并发布新版。

## 复测条件与适用需求

以下条件用于复测，按所列需求分别核对结果。

- 归档后执行默认恢复，再显式纳入 → [QRY-01-02](READINESS-QUERY.md#qry-01-02)、[QRY-01-04](READINESS-QUERY.md#qry-01-04) · TEST-26
- 无 Codex 环境、断网，读取本地归档 → [QRY-01-01](READINESS-QUERY.md#qry-01-01) · TEST-26
- A 同步两个已归档项目，B 未恢复项目，在当前会话跨项目检索 → [QRY-02-01](READINESS-QUERY.md#qry-02-01)、[QRY-02-03](READINESS-QUERY.md#qry-02-03)、[QRY-02-04](READINESS-QUERY.md#qry-02-04)、[QRY-02-05](READINESS-QUERY.md#qry-02-05) · TEST-28
- 分别直接调用 CLI 和通过 Skill 调用 CLI，查询只在标题、正文或工具输出出现的词，正文同词命中两轮 → [QRY-02-07](READINESS-QUERY.md#qry-02-07) · TEST-27、TEST-28
- 上周命中的会话本周又续写，按上周区间搜索并定位 → [QRY-02-02](READINESS-QUERY.md#qry-02-02) · TEST-29
- 测试单边区间、相邻日期、时区换算、无效区间及翻页 → [QRY-02-08](READINESS-QUERY.md#qry-02-08) · TEST-29
- 段内时间乱序、旧索引缺时间或原记录时间缺失 → [QRY-02-10](READINESS-QUERY.md#qry-02-10) · TEST-29
- 翻页中发布新版本，历史含超长工具结果和指令文本 → [QRY-03-01](READINESS-QUERY.md#qry-03-01)、[QRY-03-02](READINESS-QUERY.md#qry-03-02)、[QRY-03-03](READINESS-QUERY.md#qry-03-03)、[QRY-03-04](READINESS-QUERY.md#qry-03-04) · TEST-27、TEST-28
- 同一 Thread 在多个来源有相同及不同版本，分别在本机选主前后查询 → [QRY-03-06](READINESS-QUERY.md#qry-03-06)、[QRY-03-05](READINESS-QUERY.md#qry-03-05)、[QRY-03-08](READINESS-QUERY.md#qry-03-08) · TEST-27
- 只授权一个项目，尝试直接读取其他 Thread、共享附件和旧游标，另测异设备、原始附件、跨进程撤权和重新授权后重用旧游标 → [QRY-04-10](READINESS-QUERY.md#qry-04-10)、[QRY-04-11](READINESS-QUERY.md#qry-04-11) · TEST-27、TEST-28
- 锁库前提已退出，仅追溯撤权后旧游标拒读 → [QRY-04-10](READINESS-QUERY.md#qry-04-10)
- 两版同名异图，复用旧引用、请求跳转和超限图片，统计 Blob 读取与模型序列化，逐版授权后解码对照并核对临时目录 → [QRY-04-09](#qry-04-09)、[QRY-04-15](#qry-04-15) · TEST-28
- 模型请求含合成敏感值的命中、工具结果和附件，分别限制授权及中途撤权 → [QRY-04-02](READINESS-QUERY.md#qry-04-02)、[QRY-04-08](READINESS-QUERY.md#qry-04-08)、[QRY-04-09](READINESS-QUERY.md#qry-04-09)、[QRY-04-12](READINESS-QUERY.md#qry-04-12)、[QRY-04-13](READINESS-QUERY.md#qry-04-13) · TEST-28
