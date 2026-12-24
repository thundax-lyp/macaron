# ENT-02 任务结果与退出状态验收证据

[需求](../../10-requirements/REQUIREMENTS.md#7-业务需求与验收) · [验收矩阵](../ACCEPTANCE-MATRIX.md#ent-02) · [当前状态](../CURRENT-READINESS.md#逐项需求状态) · [证据索引](INDEX.md)

## 1. 当前结论

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| ENT-02-03 | Darwin arm64，开发版 CLI，TEST-01 入口层 | 通过 | [F06 集成复验](#4-2026-12-24-f06-集成复验)覆盖 23 个叶命令的语法、分派、退出和机器输出 | 范围仅限解析器及进程边界 |
| ENT-02-03 | TEST-01 正式入口与业务联调 | 受阻 | 合法业务命令进入占位处理器后退出 1 | 接入 Core 后复核实际作用范围、逐项结果、标准流及副作用 |

ENT-02-01、ENT-02-02、ENT-02-04 未在本轮执行。ENT-02 整体验收受阻。

## 2. 2026-12-24 F06 初测

[PR #2](https://github.com/thundax-lyp/macaron/pull/2) 合入提交 `6f6215f` 引入 Core 共用版本输出。下述复跑沿用 [CLI 基础用例](../../../crates/macaron-cli/tests/cli.rs)和[版本用例](../../../crates/macaron-cli/tests/version.rs)，未单独重测 #2 的旧二进制。

在下轮相同平台，`ebc245fc7b33f716982627ca1985f9a4f80cae01` 按下轮命令运行，CLI 6 项通过。追加[审阅反例](https://github.com/thundax-lyp/macaron/pull/10#discussion_r5041496530)时，创建空目录 home，将其绝对路径设为 CODEX_HOME，在父目录执行 `macaron restore --source home/sessions --json`。预期退出 2，实测返回占位错误并退出 1，来源边界失败。删除空目录。原测试未覆盖自定义目录的相对别名。

## 3. 2026-12-24 F06 复验

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | ENT-02-03，TEST-01，CLI 入口主测，[命令契约](../../20-interfaces/INTERFACE.md#cli-命令树)与[历史查询](../../20-interfaces/INTERFACE.md#历史查询) |
| 被测交付物 | `230081a6acaa1b29662261e07a62fcafc74c15ab` 对应代码树，macaron-cli 0.1.0-dev，修复来源路径规范化 |
| 环境 | Darwin arm64，Rust 1.99.1，pnpm 12.15.0，chrono 0.4.46，serde_json 1.0.157，子进程 TZ=America/New_York |
| 隔离与样本 | 临时 CODEX_HOME，独立测试工作目录含自定义保护目录及一个符号链接，目录内仅有合成保护文件。未连接存储后端、真实会话、凭证或原生服务 |
| 独立对照 | [args.rs](../../../crates/macaron-cli/tests/args.rs) 手列 23 个合法调用和反向样本，以回调次数、进程退出、两条标准流和文件初值 unchanged 对照 |

### 执行与复跑

1. 在仓库根设置临时 `CODEX_HOME`，进入 `crates/` 执行 `cargo test --locked -p macaron-cli --test args` 和 `cargo test --locked -p macaron-cli`。分别通过 3 项和 6 项，后者包含前者，lib、bin 单测和文档测试均为 0。
2. 回根目录依次执行 `pnpm check:repo`、`pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust`。全部退出 0，仓库检查 12 项、Rust 工作区 23 项通过，工作区单元和文档目标均为 0。
3. 复跑同一组命令可重建隔离样本。isolated_binary 连续两轮启动独立子进程，每轮结束读回保护文件及外层目录项数，结束后清理样本和临时环境。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| ENT-02-03 命令树 | 正向 | 每个合法叶命令分派一次 | 23 个均为 1 次，sync 项目为 p、q，来源为 d，restore 去重后 2 对映射 | 通过 | leaves |
| ENT-02-03 非法选择 | 反向 | 退出 2、零分派 | 未知、缺值、重复单值、项目与线程冲突、sync 指定临时来源或快照、bind 混用路径和映射、confirm 与预览或非交互冲突均为 2 和 0 次 | 通过 | rejected_before_dispatch、leaves |
| ENT-02-03 版本与帮助 | 正向 | 版本一致，帮助定位当前层 | -V 和 --version 输出 macaron 0.1.0-dev，--version --json 返回 schemaVersion 1、success true、data.version 0.1.0-dev，组和叶帮助退出 0 | 通过 | version、cli、isolated_binary |
| ENT-02-03 来源保护 | 反向 | 内部来源拒绝，相邻路径保留 | 相对文件、目录、含 .. 的路径和符号链接退出 2，未进入固定退出 1 的处理器。同前缀相邻路径退出 1 | 通过 | isolated_binary |
| ENT-02-03 机器输出 | 反向 | 单文档且不回显输入 | 签名 URL 和非法来源均退出 2，stdout 可整体解析为一个对象，success false，有 error，无合成秘密，stderr 为空 | 通过 | isolated_binary |
| ENT-02-03 时间 | 双向 | 当地零点按偏移换算，拒绝空区间 | 纽约 3 月 10 日与 11 日零点分别等于 05:00Z 和 04:00Z，同一时刻作两端退出 2，跨日 23 小时区间进入处理器退出 1 | 通过 | isolated_binary，2024 年春季切换 |

### 写入与恢复读回

两轮 backup 指定保护文件均退出 1。各轮读回内容均为 unchanged，外层目录均为 2 项。返修测试初次将内层文件计入外层，断言实测 2、预期 3，测试退出 101。复核布局后更正预期为 2，清理两次失败运行的合成样本并完整复跑通过。未枚举内部会话。

### 限制与复验

[初测](#2-2026-12-24-f06-初测)的失败由路径规范化和已存在祖先的符号链接解析修复。语法检查未验证实际打开时的路径变化、授权、归档内容、跨平台行为或业务退出映射。正式验收须使用可执行业务的构建重新核对来源、保护对象及真实业务结果。

## 4. 2026-12-24 F06 集成复验

整合 #11 后被测代码为 `e25500412e693b1eb20b45082b93e9055279a78d`。与[上一轮](#3-2026-12-24-f06-复验)相比增加 Core 存储代码与测试，CLI 及锁文件未变。沿用该轮平台、隔离样本、对照和全部命令，重新执行 ENT-02-03 全部入口断言。

| 方向 | 预期与实测 | 证据定位 |
|---|---|---|
| 正向 | 23 个叶命令逐条分派一次，版本输出 0.1.0-dev，合法同前缀来源进入占位处理器 | leaves、version、isolated_binary |
| 反向 | 非法选项退出 2、回调 0 次。内部来源和链接退出 2，JSON 单文档且不含输入标记，两轮保护文件仍为 unchanged、外层目录 2 项，已清理 | rejected_before_dispatch、isolated_binary |

args 3 项、CLI 6 项、仓库检查 12 项、Rust 工作区 26 项通过，检查和构建退出 0，Rust 单元及文档目标为 0。入口层通过。业务依赖与正式验收缺口沿用上一轮，未以存储测试代替业务执行。
