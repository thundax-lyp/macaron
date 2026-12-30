# QRY 归档与历史查询验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-QUERY.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-QUERY.md#windows-用例)

[QRY-01 离线归档项目](#qry-01) · [QRY-02 历史命中集合](#qry-02) · [QRY-03 固定版本的历史页](#qry-03) · [QRY-04 获准返回的历史内容](#qry-04)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。[旧样本](#旧样本追溯)只定位原范围，证据栏的旧号指向原记录，须核对适用断言后再判定。待补表示缺少已对齐的分项证据。

## QRY-01

**离线归档项目** · [QRY-01](../10-requirements/REQ-QUERY.md#req-qry-01)

**补证重点**　断源读取后交叉核对项目归档、解除归档和原生线程标记，不能用恢复线程代替查阅。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="qry-01-01"></a>[QRY-01-01](../10-requirements/REQ-QUERY.md#qry-01-01) 离线读取 | 正常 | 已实现 | 已有实测 | CLI | [TEST-26](#test-26) | [断源读回](evidence/QRY-01-VERIFICATION.md#34-2026-12-25-正式配置断源读回) · [旧 QRY-01-02](evidence/QRY-01-VERIFICATION.md#sample-qry-01-02) | — |
| <a id="qry-01-02"></a>[QRY-01-02](../10-requirements/REQ-QUERY.md#qry-01-02) 归档项目 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-26](#test-26) | [旧 QRY-01-01](evidence/QRY-01-VERIFICATION.md#sample-qry-01-01) | — |
| <a id="qry-01-03"></a>[QRY-01-03](../10-requirements/REQ-QUERY.md#qry-01-03) 解除项目归档 | 正常 | 待核实 | 待补证 | RPC | [TEST-26](#test-26) | 待补 | — |
| <a id="qry-01-04"></a>[QRY-01-04](../10-requirements/REQ-QUERY.md#qry-01-04) 保留原生归档状态 | 异常 | 待核实 | 旧证待核 | RPC | [TEST-26](#test-26) | [旧 QRY-01-01](evidence/QRY-01-VERIFICATION.md#sample-qry-01-01) | — |

**原判定依据**　[第七批普通用户复验](evidence/QRY-01-VERIFICATION.md#第七批普通用户复验-2026-12-26) · [三端集成复验](evidence/QRY-01-VERIFICATION.md#三端集成复验-2026-12-26) · [LV01 macOS](evidence/QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)、[补证](evidence/QRY-01-VERIFICATION.md#lv01-macos-反例与未测范围)，[Linux ARM64 开发复验](evidence/QRY-01-VERIFICATION.md#linux-arm64-2026-12-26)、[原候选 Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[续页范围复验](evidence/QRY-01-VERIFICATION.md#38-2026-12-25-续页范围复验)、[许可隔离复验](evidence/QRY-01-VERIFICATION.md#37-2026-12-25-rpc-许可隔离)、[数据 RPC v1](evidence/QRY-01-VERIFICATION.md#36-2026-12-25-local-rpc-v1) 断源列出两版，每版仅含授权会话，正文和图片摘要与样本一致。[联合确认与断源复验](evidence/QRY-01-VERIFICATION.md#35-2026-12-25-联合确认与断源复验) 独立观测宿主启动和请求增量均为 0。[正式配置断源读回](evidence/QRY-01-VERIFICATION.md#34-2026-12-25-正式配置断源读回) QRY-01-02 终端与 JSON 按列表返回值断源读回旧版、新版、旧版。两版分别 1、2 轮，核对回答次数、问句标记、工具配对与结果、附件摘要和遮盖。 [LA09](evidence/QRY-01-VERIFICATION.md#la09-qry-01-02) Linux 断网断源读回两版标题、轮次、工具配对与附件引用。[终端复验](evidence/QRY-01-VERIFICATION.md#7-2026-12-25-la09-终端回答复验)逐版独立核对回答正文。[终端字段复验](evidence/QRY-01-VERIFICATION.md#9-2026-12-25-la09-终端字段复验)核对轮次、配对、操作结果及附件位置和摘要。[目录复验](evidence/QRY-01-VERIFICATION.md#8-2026-12-25-la09-目录读取复验)列举 1 至 5 版均只读一次完整目录。[B16 返修复验](evidence/QRY-01-VERIFICATION.md#5-2026-12-24-b16-返修复验)派生索引缺失时提示降级，必需段缺失和越权均拒绝。[QRY-01-02 B16](evidence/QRY-01-VERIFICATION.md#4-2026-12-24-b16-本地命令)断源重开独立终端和 JSON 选读两版对话、操作与附件引用。[QRY-01-02 Core 补证](evidence/QRY-01-VERIFICATION.md#3-2026-12-24-b09-身份复验)通过 Local 两版重开、配对及身份冲突、降级和拒绝测试。[主线两版复验](evidence/QRY-01-VERIFICATION.md#10-2026-12-25-la09-主线复验)。[入口整合后两版读回通过](evidence/QRY-01-VERIFICATION.md#11-2026-12-25-la09-入口整合复验)。[旧配置断源读回两版通过](evidence/QRY-01-VERIFICATION.md#12-2026-12-25-la09-配置整合)。[LA10](evidence/QRY-01-VERIFICATION.md#20-2026-12-25-la10-终端状态与年份边界) 终端显示设备、遮盖状态和完整性未知。断源后仅用列表逐项打开两版，旧清单可读，未改内容复用原版。快照列表校验目录与清单后跳过时间范围外的快照正文。[LA11](evidence/QRY-01-VERIFICATION.md#33-2026-12-25-la11-引号转义复验) 断源读回四类命令操作、问答和图片引用，路径元数据不展示，说明文字可读，不透明媒体和参数含空白的载荷拒读，覆盖引号内转义空白

## QRY-02

**历史命中集合** · [QRY-02](../10-requirements/REQ-QUERY.md#req-qry-02)

**补证重点**　对照固定集合、时间边界与未知字段。无关键词读取须覆盖不含搜索词的材料。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="qry-02-01"></a>[QRY-02-01](../10-requirements/REQ-QUERY.md#qry-02-01) 跨项目定位 | 正常 | 已确认部分路径 | 已有实测 | RPC | [TEST-27](#test-27) | [双项目检索](evidence/QRY-03-VERIFICATION.md#30-2026-12-28-双项目断源与撤权) | — |
| <a id="qry-02-02"></a>[QRY-02-02](../10-requirements/REQ-QUERY.md#qry-02-02) 按发生时间筛选 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-29](#test-29) | [旧 QRY-02-03](evidence/QRY-02-VERIFICATION.md#sample-qry-02-03) | — |
| <a id="qry-02-03"></a>[QRY-02-03](../10-requirements/REQ-QUERY.md#qry-02-03) 枚举项目 | 正常 | 待核实 | 待补证 | RPC | [TEST-27](#test-27) | 待补 | — |
| <a id="qry-02-04"></a>[QRY-02-04](../10-requirements/REQ-QUERY.md#qry-02-04) 枚举会话 | 正常 | 待核实 | 待补证 | RPC | [TEST-27](#test-27) | 待补 | — |
| <a id="qry-02-05"></a>[QRY-02-05](../10-requirements/REQ-QUERY.md#qry-02-05) 枚举轮次 | 正常 | 待核实 | 待补证 | RPC | [TEST-27](#test-27) | 待补 | — |
| <a id="qry-02-06"></a>[QRY-02-06](../10-requirements/REQ-QUERY.md#qry-02-06) 无关键词读取 | 正常 | 待核实 | 待补证 | RPC | [TEST-28](#test-28) | 待补 | — |
| <a id="qry-02-07"></a>[QRY-02-07](../10-requirements/REQ-QUERY.md#qry-02-07) 区分查询字段 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-27](#test-27) | [旧 QRY-02-02](evidence/QRY-02-VERIFICATION.md#sample-qry-02-02) | — |
| <a id="qry-02-08"></a>[QRY-02-08](../10-requirements/REQ-QUERY.md#qry-02-08) 时间边界 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-29](#test-29) | [旧 QRY-02-04](evidence/QRY-02-VERIFICATION.md#sample-qry-02-04) | — |
| <a id="qry-02-09"></a>[QRY-02-09](../10-requirements/REQ-QUERY.md#qry-02-09) 提示覆盖不足 | 异常 | 已实现 | 已有实测 | RPC | [TEST-27](#test-27) | [漏采与补采](evidence/QRY-02-VERIFICATION.md#evidence-qry-02-09) | — |
| <a id="qry-02-10"></a>[QRY-02-10](../10-requirements/REQ-QUERY.md#qry-02-10) 保留未知时间 | 异常 | 待核实 | 旧证待核 | RPC | [TEST-29](#test-29) | [旧 QRY-02-05](evidence/QRY-02-VERIFICATION.md#sample-qry-02-05) | — |

**原判定依据**　[跨项目检索开发验证](evidence/QRY-03-VERIFICATION.md#30-2026-12-28-双项目断源与撤权)覆盖 macOS 明文 Local 双项目断源、固定翻页、独立附件和逐项撤权。[授权共存与来源失联](evidence/QRY-03-VERIFICATION.md#31-2026-12-28-授权共存与来源失联)补验授权顺序与无关来源缺失。[完整分页与判同](evidence/QRY-03-VERIFICATION.md#32-2026-12-28-请求内复用与完整分页)覆盖长 ID 与异目录来源。[双来源聚合与缺失引用](evidence/QRY-03-VERIFICATION.md#33-2026-12-28-双来源聚合与缺失引用)核对双端同版位置、逐版附件与撤权。[续页帧与受限读取](evidence/QRY-03-VERIFICATION.md#34-2026-12-28-续页帧与受限读取)复验长请求和失败输出。[单组超限](evidence/QRY-03-VERIFICATION.md#35-2026-12-28-不可拆分结果超限)双端拒绝部分返回。[多来源确认帧](evidence/QRY-03-VERIFICATION.md#36-2026-12-29-多来源确认帧)复核超限不替换待答。[发布头复核](evidence/QRY-03-VERIFICATION.md#37-2026-12-29-按来源复核发布头)覆盖逐来源检查与交付前总检。[同请求复用](evidence/QRY-03-VERIFICATION.md#38-2026-12-29-同请求权限与最新快照复用)核对权限与清单读取次数。[受限视图](evidence/QRY-03-VERIFICATION.md#39-2026-12-29-受限视图发布头复核)补验发布头计数。 [固定快照搜索](evidence/QRY-02-VERIFICATION.md#逐项实测) · macOS 单项目 Local 断源问答、逐次命中、区间缺口与跨日跳转。[返修复验](evidence/QRY-02-VERIFICATION.md#返修复验)覆盖 101 个会话、撤权和部分发布。[字符与定位复验](evidence/QRY-02-VERIFICATION.md#字符与定位复验)核对原文位置与终端导航。[标题分页复验](evidence/QRY-02-VERIFICATION.md#标题分页复验)覆盖超长标题。[整合复验](evidence/QRY-02-VERIFICATION.md#整合复验)保留相同范围。[超长定位标识](evidence/QRY-02-VERIFICATION.md#定位缺口复验)按缺口报告。[组合页预算复验](evidence/QRY-02-VERIFICATION.md#组合页预算复验)覆盖长会话与条目标识并存时的分页和跳转，[CLI 跳转补证](evidence/QRY-02-VERIFICATION.md#长标识跳转补证)核对四次读回

## QRY-03

**固定版本的历史页** · [QRY-03](../10-requirements/REQ-QUERY.md#req-qry-03)

**补证重点**　按记录位置核对页间完整性和重复，跨版本、长内容及旧游标失效分别判定。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="qry-03-01"></a>[QRY-03-01](../10-requirements/REQ-QUERY.md#qry-03-01) 固定页内版本 | 正常 | 已确认部分路径 | 已有实测 | RPC | [TEST-27](#test-27) | [固定翻页](evidence/QRY-03-VERIFICATION.md#30-2026-12-28-双项目断源与撤权) | — |
| <a id="qry-03-02"></a>[QRY-03-02](../10-requirements/REQ-QUERY.md#qry-03-02) 分页无遗漏 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-27](#test-27) | [旧 QRY-03-01](evidence/QRY-03-VERIFICATION.md#sample-qry-03-01) | — |
| <a id="qry-03-03"></a>[QRY-03-03](../10-requirements/REQ-QUERY.md#qry-03-03) 分页无重复 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-27](#test-27) | [旧 QRY-03-01](evidence/QRY-03-VERIFICATION.md#sample-qry-03-01) | — |
| <a id="qry-03-04"></a>[QRY-03-04](../10-requirements/REQ-QUERY.md#qry-03-04) 长内容续读 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-27](#test-27) | [旧 QRY-03-01](evidence/QRY-03-VERIFICATION.md#sample-qry-03-01) | — |
| <a id="qry-03-05"></a>[QRY-03-05](../10-requirements/REQ-QUERY.md#qry-03-05) 版本分组 | 正常 | 待核实 | 旧证待核 | RPC | [TEST-27](#test-27) | [旧 QRY-03-02](evidence/QRY-03-VERIFICATION.md#sample-qry-03-02) | — |
| <a id="qry-03-06"></a>[QRY-03-06](../10-requirements/REQ-QUERY.md#qry-03-06) 防止版本串读 | 异常 | 待核实 | 旧证待核 | RPC | [TEST-27](#test-27) | [旧 QRY-03-02](evidence/QRY-03-VERIFICATION.md#sample-qry-03-02) | — |
| <a id="qry-03-07"></a>[QRY-03-07](../10-requirements/REQ-QUERY.md#qry-03-07) 观察失效 | 异常 | 待核实 | 待补证 | RPC | [TEST-27](#test-27) | 待补 | — |
| <a id="qry-03-08"></a>[QRY-03-08](../10-requirements/REQ-QUERY.md#qry-03-08) 查询只读 | 底线 | 待核实 | 旧证待核 | RPC | [TEST-27](#test-27) | [旧 QRY-03-02](evidence/QRY-03-VERIFICATION.md#sample-qry-03-02) | — |

**原判定依据**　[跨项目检索开发验证](evidence/QRY-03-VERIFICATION.md#30-2026-12-28-双项目断源与撤权)覆盖 macOS 明文 Local 双项目断源、固定翻页、独立附件和逐项撤权。[授权共存与来源失联](evidence/QRY-03-VERIFICATION.md#31-2026-12-28-授权共存与来源失联)补验授权顺序与无关来源缺失。[完整分页与判同](evidence/QRY-03-VERIFICATION.md#32-2026-12-28-请求内复用与完整分页)覆盖长 ID 与异目录来源。[双来源聚合与缺失引用](evidence/QRY-03-VERIFICATION.md#33-2026-12-28-双来源聚合与缺失引用)核对双端同版位置、逐版附件与撤权。[续页帧与受限读取](evidence/QRY-03-VERIFICATION.md#34-2026-12-28-续页帧与受限读取)复验长请求和失败输出。[单组超限](evidence/QRY-03-VERIFICATION.md#35-2026-12-28-不可拆分结果超限)双端拒绝部分返回。[多来源确认帧](evidence/QRY-03-VERIFICATION.md#36-2026-12-29-多来源确认帧)复核超限不替换待答。[发布头复核](evidence/QRY-03-VERIFICATION.md#37-2026-12-29-按来源复核发布头)覆盖逐来源检查与交付前总检。[同请求复用](evidence/QRY-03-VERIFICATION.md#38-2026-12-29-同请求权限与最新快照复用)核对权限与清单读取次数。[受限视图](evidence/QRY-03-VERIFICATION.md#39-2026-12-29-受限视图发布头复核)补验发布头计数。 [LV01 macOS](evidence/QRY-03-VERIFICATION.md#lv01-macos-2026-12-25)，[Linux ARM64 开发复验](evidence/QRY-01-VERIFICATION.md#linux-arm64-2026-12-26)、[原候选 Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[续页范围复验](evidence/QRY-03-VERIFICATION.md#27-2026-12-25-续页范围复验)、[许可隔离复验](evidence/QRY-03-VERIFICATION.md#26-2026-12-25-rpc-许可隔离)、[数据 RPC v1](evidence/QRY-03-VERIFICATION.md#25-2026-12-25-local-rpc-v1) 发布新版后原游标仍定位旧版，断源逐页对照 CLI，未执行历史命令。[联合确认与断源复验](evidence/QRY-03-VERIFICATION.md#24-2026-12-25-联合确认与断源复验) 绝对路径命令探针已做阳性对照，拼页与整读均未执行。[正式配置断源读回](evidence/QRY-03-VERIFICATION.md#23-2026-12-25-正式配置断源读回) QRY-03-01 旧版首条超过 4096 字节，首段标记截断。页间发布第二版，再用原游标续读，拼接结果等于旧版整读的逐项 JSON，无新版标记。历史命令标记未生成文件。 [LA10](evidence/QRY-03-VERIFICATION.md#9-2026-12-25-la10-终端状态与年份边界) 越界时间排在有效时间之后，筛选时列为缺口。命中和时间缺口共用每页限额，缺口排在命中后。会话按更新时间倒序，同时间按 ID 升序，发布新版后原页顺序不变，逐项读回固定版本，换版或收窄许可后拒绝续页。[LA11](evidence/QRY-03-VERIFICATION.md#22-2026-12-25-la11-引号转义复验) 发布新版后按原版拼页，顺序和字节范围一致，指令未执行，跨块转义空白未绕过检查

## QRY-04

**获准返回的历史内容** · [QRY-04](../10-requirements/REQ-QUERY.md#req-qry-04)

**补证重点**　比较授权清单、工具实际交付和模型首个请求。共同历史、漏交付、撤权无泄露分别取证，本人阅读不能代替模型授权。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="qry-04-01"></a>[QRY-04-01](../10-requirements/REQ-QUERY.md#qry-04-01) 授予本机阅读 | 正常 | 已确认部分路径 | 已有实测 | RPC | [TEST-28](#test-28) | [项目阅读许可](evidence/QRY-03-VERIFICATION.md#30-2026-12-28-双项目断源与撤权) | — |
| <a id="qry-04-02"></a>[QRY-04-02](../10-requirements/REQ-QUERY.md#qry-04-02) 授权 AI 取数 | 正常 | 待核实 | 旧证待核 | 宿主 | [TEST-28](#test-28) | [旧 QRY-04-03](evidence/QRY-04-VERIFICATION.md#sample-qry-04-03) | — |
| <a id="qry-04-03"></a>[QRY-04-03](../10-requirements/REQ-QUERY.md#qry-04-03) 解析交付记录 | 正常 | 待核实 | 待补证 | CLI | [TEST-28](#test-28) | 待补 | — |
| <a id="qry-04-04"></a>[QRY-04-04](../10-requirements/REQ-QUERY.md#qry-04-04) 定位原记录 | 正常 | 已实现 | 已有实测 | CLI | [TEST-28](#test-28) | [QRY-04-04 来源回查及进程复验](evidence/QRY-04-VERIFICATION.md#locator-process) | — |
| <a id="qry-04-05"></a>[QRY-04-05](../10-requirements/REQ-QUERY.md#qry-04-05) 识别共同历史 | 正常 | 已实现 | 已有实测 | CLI | [TEST-28](#test-28) | [比较响应逐版交付开发验证](evidence/QRY-04-VERIFICATION.md#comparison-delivery) | — |
| <a id="qry-04-06"></a>[QRY-04-06](../10-requirements/REQ-QUERY.md#qry-04-06) 集合交付完整 | 正常 | 待核实 | 待补证 | CLI | [TEST-28](#test-28) | 待补 | — |
| <a id="qry-04-07"></a>[QRY-04-07](../10-requirements/REQ-QUERY.md#qry-04-07) 隔离历史指令 | 底线 | 待核实 | 待补证 | 宿主 | [TEST-28](#test-28) | 待补 | — |
| <a id="qry-04-08"></a>[QRY-04-08](../10-requirements/REQ-QUERY.md#qry-04-08) 隔离模型授权 | 底线 | 待核实 | 受阻 | 宿主 | [TEST-28](#test-28) | [旧 QRY-04-03](evidence/QRY-04-VERIFICATION.md#sample-qry-04-03) | — |
| <a id="qry-04-09"></a>[QRY-04-09](../10-requirements/REQ-QUERY.md#qry-04-09) 独立授权附件 | 底线 | 待核实 | 旧证待核 | 宿主 | [TEST-28](#test-28) | [旧 QRY-04-03](evidence/QRY-04-VERIFICATION.md#sample-qry-04-03) | — |
| <a id="qry-04-10"></a>[QRY-04-10](../10-requirements/REQ-QUERY.md#qry-04-10) 阻断旧续页 | 底线 | 已确认部分路径 | 已有实测 | RPC | [TEST-27](#test-27) | [撤权对照](evidence/QRY-03-VERIFICATION.md#30-2026-12-28-双项目断源与撤权) | — |
| <a id="qry-04-11"></a>[QRY-04-11](../10-requirements/REQ-QUERY.md#qry-04-11) 隔离未授权项目 | 底线 | 待核实 | 旧证待核 | RPC | [TEST-27](#test-27) | [旧 QRY-04-01](evidence/QRY-04-VERIFICATION.md#sample-qry-04-01) | — |
| <a id="qry-04-12"></a>[QRY-04-12](../10-requirements/REQ-QUERY.md#qry-04-12) 模型侧遮盖 | 底线 | 待核实 | 旧证待核 | 宿主 | [TEST-28](#test-28) | [旧 QRY-04-03](evidence/QRY-04-VERIFICATION.md#sample-qry-04-03) | — |
| <a id="qry-04-13"></a>[QRY-04-13](../10-requirements/REQ-QUERY.md#qry-04-13) 提交前过滤 | 底线 | 待核实 | 旧证待核 | 宿主 | [TEST-28](#test-28) | [旧 QRY-04-03](evidence/QRY-04-VERIFICATION.md#sample-qry-04-03) | — |
| <a id="qry-04-14"></a>[QRY-04-14](../10-requirements/REQ-QUERY.md#qry-04-14) 会话授权到期 | 底线 | 待核实 | 待补证 | 宿主 | [TEST-28](#test-28) | 待补 | — |
| <a id="qry-04-15"></a>[QRY-04-15](../10-requirements/REQ-QUERY.md#qry-04-15) 跨版本附件隔离 | 底线 | 待核实 | 待补证 | RPC | [TEST-28](#test-28) | 待补 | — |
| <a id="qry-04-16"></a>[QRY-04-16](../10-requirements/REQ-QUERY.md#qry-04-16) 集合交付不全 | 底线 | 待核实 | 待补证 | CLI | [TEST-28](#test-28) | 待补 | — |

**原判定依据**　[跨项目检索开发验证](evidence/QRY-03-VERIFICATION.md#30-2026-12-28-双项目断源与撤权)覆盖 macOS 明文 Local 双项目断源、固定翻页、独立附件和逐项撤权。[授权共存与来源失联](evidence/QRY-03-VERIFICATION.md#31-2026-12-28-授权共存与来源失联)补验授权顺序与无关来源缺失。[完整分页与判同](evidence/QRY-03-VERIFICATION.md#32-2026-12-28-请求内复用与完整分页)覆盖长 ID 与异目录来源。[双来源聚合与缺失引用](evidence/QRY-03-VERIFICATION.md#33-2026-12-28-双来源聚合与缺失引用)核对双端同版位置、逐版附件与撤权。[续页帧与受限读取](evidence/QRY-03-VERIFICATION.md#34-2026-12-28-续页帧与受限读取)复验长请求和失败输出。[单组超限](evidence/QRY-03-VERIFICATION.md#35-2026-12-28-不可拆分结果超限)双端拒绝部分返回。[多来源确认帧](evidence/QRY-03-VERIFICATION.md#36-2026-12-29-多来源确认帧)复核超限不替换待答。[发布头复核](evidence/QRY-03-VERIFICATION.md#37-2026-12-29-按来源复核发布头)覆盖逐来源检查与交付前总检。[同请求复用](evidence/QRY-03-VERIFICATION.md#38-2026-12-29-同请求权限与最新快照复用)核对权限与清单读取次数。[受限视图](evidence/QRY-03-VERIFICATION.md#39-2026-12-29-受限视图发布头复核)补验发布头计数。 [固定快照搜索](evidence/QRY-02-VERIFICATION.md#逐项实测)撤权与重授后旧游标拒读[LV01 macOS](evidence/QRY-04-VERIFICATION.md#lv01-macos-2026-12-25)、[补证](evidence/QRY-01-VERIFICATION.md#lv01-macos-许可与发布锁)，[Linux 入口受阻](evidence/QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。[续页范围复验](evidence/QRY-04-VERIFICATION.md#14-2026-12-25-续页范围复验)、[许可隔离复验](evidence/QRY-04-VERIFICATION.md#13-2026-12-25-rpc-许可隔离)、[数据 RPC v1](evidence/QRY-04-VERIFICATION.md#12-2026-12-25-local-rpc-v1) 配置令牌、跨项目、撤权及重新授权后的旧游标均拒绝。[跨项目单答复复验](evidence/QRY-04-VERIFICATION.md#11-2026-12-25-跨项目单答复复验) B 取消或暂缓不影响 A。[双答复复验](evidence/QRY-04-VERIFICATION.md#10-2026-12-25-双答复复验) 旧答复重放未取得许可，列表拒读。[联合确认与断源复验](evidence/QRY-04-VERIFICATION.md#9-2026-12-25-联合确认与断源复验) 撤权和旧游标拒绝复验通过。[正式配置断源读回](evidence/QRY-04-VERIFICATION.md#8-2026-12-25-正式配置断源读回) QRY-04-01 跨项目 Thread、项目过滤、原始附件、设备字段不符、配置冲突及许可权限过宽均拒读。跨进程撤权后列表、正文和续页拒绝，重新授权后正文恢复，旧列表及内容游标仍拒绝。拒绝响应无 data、results。 [LA12 目标复验](evidence/QRY-04-VERIFICATION.md#7-2026-12-25-la12-目标复验) 逐帧授权与方法拒绝复验通过。[LA12 QRY-04-01](evidence/QRY-04-VERIFICATION.md#6-2026-12-25-la12) 错误令牌请求列表无响应数据。握手后改令牌、Host 或 Origin 均断开，历史方法和原文参数拒绝，授权列表未返回合成元数据标记。[LA09](evidence/QRY-04-VERIFICATION.md#2-2026-12-25-la09) 单项目 Local 拒绝跨项目 ID，撤权后目录、旧句柄、附件和续页均拒绝。[列举中撤权或发布引用变化](evidence/QRY-01-VERIFICATION.md#8-2026-12-25-la09-目录读取复验)均拒绝返回。[主线撤权复验](evidence/QRY-04-VERIFICATION.md#3-2026-12-25-la09-主线复验)。[无附件线程单独撤权后拒读，另一线程仍可读](evidence/QRY-04-VERIFICATION.md#4-2026-12-25-la09-独立撤销线程授权)。[新旧配置并存时拒读旧快照](evidence/QRY-04-VERIFICATION.md#5-2026-12-25-la09-配置隔离)

## 取证场景

- <a id="test-26"></a>**TEST-26 项目归档与离线阅读**（确定性，P1）　归档后断网分页，再显式恢复、解档。普通项目与 Default 移走最后成员后重放确认，另测图片逐路径授权变化。
- <a id="test-27"></a>**TEST-27 多来源检索与版本去重**（受控）　每页一条，多来源共享前缀及各自独有词，按旧快照和选主前后比对。撤销唯一可见来源再续页。
- <a id="test-28"></a>**TEST-28 当前对话引用跨项目历史**（宿主，P1）　无关键词遍历与命中读取分别核对独立清单、交付位置和模型首个请求。中途换版、撤权、损坏和拒读逐一注入。
- <a id="test-29"></a>**TEST-29 跨时区检索与分页**（确定性，P1）　同秒与乱序记录，单边区间、等价时区、跨日边界、缺时间旧索引。翻页时换时区并发布新版。

## 旧样本追溯

按原始条件查阅历史记录。箭头指向需逐项核实的现行需求，末尾为原流程号。不得凭同号移交结论。

- <a id="old-qry-01-01"></a>**QRY-01-01**　归档后执行默认恢复，再显式纳入 → [QRY-01-02](READINESS-QUERY.md#qry-01-02)、[QRY-01-04](READINESS-QUERY.md#qry-01-04) · TEST-26
- <a id="old-qry-01-02"></a>**QRY-01-02**　无 Codex 环境、断网，读取本地归档 → [QRY-01-01](READINESS-QUERY.md#qry-01-01) · TEST-26
- <a id="old-qry-02-01"></a>**QRY-02-01**　A 同步两个已归档项目，B 未恢复项目，在当前会话跨项目检索 → [QRY-02-01](READINESS-QUERY.md#qry-02-01)、[QRY-02-03](READINESS-QUERY.md#qry-02-03)、[QRY-02-04](READINESS-QUERY.md#qry-02-04)、[QRY-02-05](READINESS-QUERY.md#qry-02-05) · TEST-28
- <a id="old-qry-02-02"></a>**QRY-02-02**　分别直接调用 CLI 和通过 Skill 调用 CLI，查询只在标题、正文或工具输出出现的词，正文同词命中两轮 → [QRY-02-07](READINESS-QUERY.md#qry-02-07) · TEST-27、TEST-28
- <a id="old-qry-02-03"></a>**QRY-02-03**　上周命中的会话本周又续写，按上周区间搜索并定位 → [QRY-02-02](READINESS-QUERY.md#qry-02-02) · TEST-29
- <a id="old-qry-02-04"></a>**QRY-02-04**　测试单边区间、相邻日期、时区换算、无效区间及翻页 → [QRY-02-08](READINESS-QUERY.md#qry-02-08) · TEST-29
- <a id="old-qry-02-05"></a>**QRY-02-05**　段内时间乱序、旧索引缺时间或原记录时间缺失 → [QRY-02-10](READINESS-QUERY.md#qry-02-10) · TEST-29
- <a id="old-qry-03-01"></a>**QRY-03-01**　翻页中发布新版本，历史含超长工具结果和指令文本 → [QRY-03-01](READINESS-QUERY.md#qry-03-01)、[QRY-03-02](READINESS-QUERY.md#qry-03-02)、[QRY-03-03](READINESS-QUERY.md#qry-03-03)、[QRY-03-04](READINESS-QUERY.md#qry-03-04) · TEST-27、TEST-28
- <a id="old-qry-03-02"></a>**QRY-03-02**　同一 Thread 在多个来源有相同及不同版本，分别在本机选主前后查询 → [QRY-03-06](READINESS-QUERY.md#qry-03-06)、[QRY-03-05](READINESS-QUERY.md#qry-03-05)、[QRY-03-08](READINESS-QUERY.md#qry-03-08) · TEST-27
- <a id="old-qry-04-01"></a>**QRY-04-01**　只授权一个项目，尝试直接读取其他 Thread、共享附件和旧游标，另测异设备、原始附件、跨进程撤权和重新授权后重用旧游标 → [QRY-04-10](READINESS-QUERY.md#qry-04-10)、[QRY-04-11](READINESS-QUERY.md#qry-04-11) · TEST-27、TEST-28
- <a id="old-qry-04-02"></a>**QRY-04-02**　锁库前提已退出，仅追溯撤权后旧游标拒读 → [QRY-04-10](READINESS-QUERY.md#qry-04-10)
- <a id="old-qry-04-03"></a>**QRY-04-03**　模型请求含合成敏感值的命中、工具结果和附件，分别限制授权及中途撤权 → [QRY-04-02](READINESS-QUERY.md#qry-04-02)、[QRY-04-08](READINESS-QUERY.md#qry-04-08)、[QRY-04-09](READINESS-QUERY.md#qry-04-09)、[QRY-04-12](READINESS-QUERY.md#qry-04-12)、[QRY-04-13](READINESS-QUERY.md#qry-04-13) · TEST-28
