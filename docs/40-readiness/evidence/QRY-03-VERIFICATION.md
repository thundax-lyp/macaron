# QRY-03 固定版本的历史页验收证据

[需求](../../10-requirements/REQUIREMENTS.md#req-qry-03) · [验收矩阵](../ACCEPTANCE-MATRIX.md#qry-03) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| QRY-03-01 | Linux 单项目明文 Local | 受阻 | [固定页与断源 CLI](#2-2026-12-25-la11) 本层通过 | 补正式 RPC 和真实宿主 |
| QRY-03-02 | 多来源 | 受阻 | 未执行 | 补分叉、聚合与选主前后对照 |

## 2. 2026-12-25 LA11

### 版本与验证条件

QRY-03-01（TEST-27、TEST-28）CLI 补证，共用 QRY-01-02（TEST-26）与 ENT-02-03（TEST-01）入口断言。基线 481e836ce48a87ce1667caf85dd866e38cb9011b 加本轮修改，被测 crates 树 a936980f3a914439f50c9192f3b649b41a1d560c。Linux x86_64，rustc 1.99.1，Node.js 22.23.2，pnpm 12.15.0，macaron-cli 0.1.0-dev。按 Git 新增行统计，生产 388（估算 380），测试 339（估算 255），合计 727（估算 635）。保留附件投影保护及独立进程输出、时间缺口、撤权和文件回读断言。

### 执行与复跑

根目录设置独立临时 CODEX_HOME、CARGO_NET_OFFLINE=true、CARGO_BUILD_JOBS=2、RUST_TEST_THREADS=2。用例每次新建并回收私有临时目录。[归档用例](../../../crates/macaron-cli/tests/archive.rs)用合成 stdio App Server 双扫单项目，授权内嵌图片并默认遮盖。[分页用例](../../../crates/macaron-cli/tests/history.rs)直接构造合成历史，通过 Core 发布到真实 Local，逐页经 Published 读取。

1. 初测在 crates/ 运行 cargo test --locked -p macaron-cli --test history --test archive，12 项通过。新增 offline_pages 后单跑该项通过。
2. 最终根目录 pnpm check:rust、pnpm build:rust 退出 0。运行 unshare -Urn pnpm run test:rust --test archive --test history，断网 10 + 3 项通过。pnpm run test:rust 工作区 157 项通过，0 失败，含上述 13 项。8 个零测试目标为 app-server 与 CLI 库单测、CLI 二进制单测、projects 和 setup 集成目标、三个库文档测试。
3. 根目录 pnpm check:repo 通过，检查 1765 个本地链接。pnpm check:commit --title 校验候选标题通过。

### 逐项实测

| 场景与断言 | 方向 | 预期与实测 | 判定与定位 |
|---|---|---|---|
| QRY-03-01 固定顺序 | 正向 | 按 1 条分页，先读 t，发布第二版后续读第一版空轮。问答预览显示截断，工具和图片各 1。独立构造遮盖后问题与 slot 0 引用，逐段拼接命令、含 1200 组多字节文本的输出及 1500 组回答。各段起止与拼接字节数相符，三条内容按 u、x、v 与预期一致，末页游标为空 | 通过，fixed_snapshot |
| QRY-03-01 条件与副作用 | 反向 | 换快照、换命令、换时间范围或撤权均未返回页。时间左闭右开只命中空轮。历史操作未生成标记，身份和存储文件名、字节不变。终端无原始 ESC、C1 或方向覆盖符 | 通过，fixed_snapshot |
| QRY-01-02 阅读 | 正向 | 断源进程分别运行 read、turns、items，终端能依次定位轮次、操作、附件引用，工具命令和续读提示可见。JSON 版本与来源对应 read，下一页从前页 byteEnd 开始。未知时间筛选返回空列表且提示覆盖不完整 | 通过，offline_pages、offline_versions |
| QRY-01-02 附件 | 反向 | 三命令无样本 PNG 原文或秘密标记。撤销图片权限后 turns 与 items 续页均退出 1，响应与拒绝 read 相同。另测合成工具图片与资源，拼接后只有两处引用，无图片或资源载荷，交换引用和加入未知载荷均拒绝 | 通过，offline_pages、tool_attachments |
| ENT-02-03 参数 | 反向 | limit 0、101 和缺轮次均由独立进程退出 2，stdout 可解析为单个 schemaVersion 1 失败文档。另测 asset 与 cursor 并用、read 带 cursor，共五组均未进入处理器 | 通过，offline_pages、invalid_arguments |

### 写入与独立读回

offline_versions 分别备份两版，退出 0，删除合成宿主、来源目录及比较密钥后，以独立进程按两份回执读回标题、问答、工具配对与 68 字节图片的独立摘要。offline_pages 移除合成宿主与来源目录后，成功读取和撤权拒读前后分别对照全部文件，均无变化。fixed_snapshot 在两次发布之间取首页，第二次发布后重开旧快照续读，未混入新回答。

### 限制与复验

仅覆盖旧预置配置、单项目、合成来源。断网专项包含真实 CLI，翻页间插入版本由 CLI 分页函数和 Core 联测。每页仍校验完整历史，未验证大规模性能。未接入附件原文、正式配置、解锁、跨来源或 Sync App Server 查询，未用真实会话。三项正式验收均受阻。
