# SYN-03 恢复前汇总多来源候选并排除越权版本

[需求](../../10-requirements/REQUIREMENTS.md#req-syn-03) · [验收矩阵](../ACCEPTANCE-MATRIX.md#syn-03) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

仅验证 macOS 明文 Local 开发预览。[本轮记录](#开发验证)不改变正式验收状态。

| 场景编号 | 适用条件 | 验收状态 | 判定依据 | 剩余缺口 |
|---|---|---|---|---|
| [SYN-03-01](../ACCEPTANCE-MATRIX.md#syn-03-01) | 空白目标 | 受阻 | 三来源四项目、共享项目两个会话 | Restore 执行与 Sync 发布 |
| [SYN-03-02](../ACCEPTANCE-MATRIX.md#syn-03-02) | 固定或默认范围 | 受阻 | 项目、设备、快照和批次限定 | 执行读回 |
| [SYN-03-03](../ACCEPTANCE-MATRIX.md#syn-03-03) | 同一会话分叉 | 受阻 | 每会话三版，一处待选择标记 | 选主次数、跨设备独立决定 |
| [SEL-03-02](../ACCEPTANCE-MATRIX.md#sel-03-02)、[SEL-03-03](../ACCEPTANCE-MATRIX.md#sel-03-03) | 来源策略复用 | 受阻 | 临时来源去重与越权拒绝 | 正式 Sync，含本机与重名对照 |

<a id="开发验证"></a>
## 2. 2026-12-29 开发验证

### 版本与验证条件

- 基线 `03d22424b25f079721818876dee939b483d28547`，被测 Rust 差异 `git diff 03d22424 HEAD -- crates | git hash-object --stdin` 为 `fc1a2010a6942c3c04322ab219743ccbfc1d41e9`。macOS 26.5.1 arm64，Cargo 1.99.1，pnpm 12.15.0。
- TEST-17、TEST-20 的候选预览子集。[专项用例](../../../crates/macaron-cli/tests/projects/syn03.rs)用临时 HOME、CODEX_HOME 与 Local 存储。官方 Codex 0.180.0 stdio 初始化后通过 project/create、thread/start、turn/start 和本机回环模型创建合成样本。版本对照另用 Core 合成发布与完成记录，未读取原生持久化数据。
- 三个独立的同数据集空库分别发布 A 和 Default、Default 和 C、D，再合并测试库发布对象和设备引用。空白接收端授权三台。此样本不验证已有批次的首次加入。

### 执行与复跑

在 crates 目录设置临时 CODEX_HOME，LA03_CODEX 指向上述原生可执行文件。执行 `cargo test -p macaron-cli --test projects syn03 -- --ignored`。每轮重建样本，结束后移除临时测试目录。CLI 使用 `restore --candidates --dry-run --json`，RPC 使用本机 DataServer 的 Initialize 和 RestoreCandidates。

| 断言 | 预期与实测 | 结果 |
|---|---|---|
| 三来源汇总 | 逐个比对 5 个原生会话 ID，4 个项目均出现，共享项目 2 条。限定该项目及第二、第一、第二台只得 2 条。首批固定为第一台的 2 个项目 | 符合 |
| 判同与选择 | 两条合成会话各有 A、B、D、B 四处发布，比较键各异。逆序并重复来源后输出一致。逐版比对来源 UUID、项目与快照，位置数分别为 1、2、1，各有一个 choiceRequired，无确认项 | 符合 |
| 来源变化 | 未授权同版无设备和快照泄露。授权后并入 B，排除后同一 RPC 连接返回初始集合。排除时显式设备拒绝，固定已授权快照仅 1 处，撤权后 CLI 退出 1，原连接固定读取也拒绝 | 符合 |
| RPC 边界 | Read、Both、Publish、Sources、SyncPreview 旧令牌均无法调用，新令牌无法调用 RestorePreview。跨项目、空数组、null、混入未知 UUID、混用快照与来源及确认参数均拒绝。270 成员 CLI 结果超过 65536 字节，RPC 返回错误，无截断结果 | 符合 |
| 不完整 | 移除已选设备引用，默认 CLI 退出 1，无数据，显式其余范围保持不变。另移除一个成员回执，CLI 退出 1，只保留可核实的另一成员，complete=false，RPC 数据相同 | 符合 |

### 写入与恢复读回

每次 CLI 预览前后递归比较 .macaron 文件摘要及测试库逐文件字节。RPC 正向和非法参数组也做前后对照，均相同。来源配置操作另由后续独立 CLI 或原 RPC 连接重读。无恢复写入、选主、发布或基线推进，未执行重启恢复。

### 限制与复验

初轮低层发布缺少完成记录，Restore 拒绝。补齐合成完成记录后 versions 单测通过。多项目初轮及诊断重跑在已有批次库加入发布时失败，改用同数据集独立空库后 projects 单测通过。最终专项 2 通过、0 失败、93 过滤。另跑 sel03::single_device 基线对照 1 通过。未进行正式验收、跨平台验证、真实数据或远端存储测试。

根目录 pnpm check:rust、pnpm build:rust、pnpm check:repo 通过。pnpm test:rust 首轮汇总外壳使用 zsh 只读变量 status 退出 1，测试日志完整。修正汇总变量后以独立临时 CODEX_HOME 复跑，退出 0，两轮均 269 通过、0 失败、109 忽略。零测试目标为 App Server 库单元、CLI 主程序单元和三个 crate 的文档测试。按新增行统计，生产 312/460，测试 406/490，总计 718/950，不含文档。未运行 TypeScript、全量 CI 或 GitHub 审阅。
