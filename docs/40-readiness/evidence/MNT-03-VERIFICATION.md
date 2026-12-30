# MNT-03 修复后的会话映射

[需求](../../10-requirements/REQ-MAINTENANCE.md#req-mnt-03) · [分册](../READINESS-MAINTENANCE.md#mnt-03) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

<a id="evidence-mnt-03-01"></a>

## MNT-03-01 确认唯一目标

| 现行需求号 | 旧样本号 | 适用条件 | 开发状态 | 验证状态 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|---|---|---|
| [MNT-03-01](../../10-requirements/REQ-MAINTENANCE.md#mnt-03-01) | [旧 MNT-03-01](../READINESS-MAINTENANCE.md#old-mnt-03-01) | macOS 本机无备份 | 部分实现 | 已有实测 | — | [TEST-14 A、B](#local-repair) · [复验](#local-repair-2) | Linux、复杂依赖及已有 Restore 回执未覆盖 |

<a id="evidence-mnt-03-02"></a>

## MNT-03-02 无法消歧

| 现行需求号 | 旧样本号 | 适用条件 | 开发状态 | 验证状态 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|---|---|---|
| [MNT-03-02](../../10-requirements/REQ-MAINTENANCE.md#mnt-03-02) | [旧 MNT-03-02](../READINESS-MAINTENANCE.md#old-mnt-03-02)、[旧 MNT-03-03](../READINESS-MAINTENANCE.md#old-mnt-03-03) | 同宿主分叉与映射冲突 | 部分实现 | 已有实测 | — | [TEST-14 C、D](#local-repair) · [复验](#local-repair-2) | 活动写入、权限受限、已知删除、复制标记和跨项目对照待补 |

<a id="local-repair"></a>

### 2026-12-30 本机登记和重绑

#### 版本与验证条件

[TEST-14](../READINESS-MAINTENANCE.md#test-14) 开发验证。基线 42912c97df96ad2747a01d121fb05c120030e528 加本轮 crates 差异，git diff 摘要 SHA-256 为 10b79f02982ac5622aec733eb6def0be01bb3f5e8d04fe4a4165bdce1ea361cf。Debug CLI SHA-256 为 a4fcf22cde922987610b970362528f22e9dd962c523326633db0e8c55ade665e。显式登记增加生产预算 20 行，实际生产 360、测试 224 非空新增或修改行，共 584 行。

macOS 26.5.1 arm64，pnpm 12.15.0，官方 Codex 0.180.0，stdio App Server，experimentalApi。临时私有 HOME、CODEX_HOME 和工作目录相互独立，无 Macaron setup、远端、备份和恢复回执。通过 project/create、thread/start、turn/start 与回环模型建立一个项目、一条纯文本会话，等待 turn/completed。只通过 RPC 读取原生数据。

#### 执行与复跑

[CLI 用例](../../../crates/macaron-cli/tests/projects/repair.rs) 以 LA03_CODEX 指定官方原生程序绝对路径。进入 crates 执行 `cargo test -p macaron-cli --test projects repair::local_rebind -- --ignored`。初轮登记和重绑通过。增加真实 Fork 后一次失败，列表未能可靠标识分叉，旧确认被接受。增加相同预览拒绝后复跑通过，随后补测归档、确认范围及改名，最终 Debug 1 通过、0 失败。每次运行使用新建 UUID 目录，成功后删除本次实验目录。

#### 逐项实测与独立读回

| 断言 | 操作与预期 | 实测 |
|---|---|---|
| A | repair --register --thread N --project P --dry-run，取消或改变名称后禁止旧确认登记 | 预览及取消退出 0，无状态目录。thread/name/set 后旧答复非零，轮次未变。重新预览并确认 register 退出 0，生成逻辑 ID L、独立凭据及映射。凭据和 CLI 输出不含实验正文标记 |
| B | 删除实验 map，inspect 失败，取消后保持缺失，重新预览再确认唯一目标 | --confirm ID=cancel 退出 0。改变 --thread 范围后旧确认失败。重新预览并 rebind 退出 0，映射字节与原件一致。独立 CLI inspect --project P --thread L 重启复查得到原目标 N。另启官方服务，thread/list 仍为 1，thread/turns/list 完整结果与登记前一致 |
| C | 预览后替换目标或改动映射，旧确认必须失效 | 换成其他 UUID 及同目标旧摘要两组均非零，各自原映射逐字节不变。换目标后独立复查线程数量及原文未变 |
| D | 同目标旧摘要重新预览后新增 Fork，活动与归档两种状态均拒绝 | thread/fork 后实测活动 2 条，旧确认非零，重预览 actions 为空。thread/archive 分叉后活动 1 条，再答仍非零。两次均保持故障映射、活动数和原目标全部轮次不变 |

#### 限制与复验

只证明显式登记的本机纯文本路径。独立 inspect 消费实际映射，未把登记当作同步基线或历史恢复授权。相同预览可能导致保守拒绝。进程间目录锁无法排除其他原生写入者，未验证并发窗口、只读卷、Linux 和 Windows。Linux 后续应执行同名专项并满足相同断言。未执行正式验收。

#### 工程检查

根目录 pnpm check:repo、pnpm check:rust、pnpm build:rust 均通过。RUST_TEST_THREADS=1 pnpm test:rust 的工作区主测试汇总 281 通过、0 失败、128 忽略。另有 publication 子进程 1 通过，预提交专项 access::search_crosses_100_once_per_page_and_rechecks_grant 1 通过。零测试为 CLI main、Web Server lib 及四个包的 Doc-tests。pnpm test:extended repair::local_rebind 在 Release 实测 1 通过、0 失败，CLI SHA-256 为 ee93e1532571a24175efa6dded0d260b5bd5616f83ebfdd96cd1607805ed51ce。其余忽略用例未全量补跑。

<a id="local-repair-2"></a>

### 2026-12-30 第二轮 暂存隔离和写后复验

第一轮自审覆盖 42912c97df96ad2747a01d121fb05c120030e528 至 06ad9d29d5d7b01d8fab1ff22ff46839844e1f9a 全部差异、调用方和证据。隔离 CLI 自审返回 401，按授权使用只读子代理。两项 P2 均返修。生产 369、测试 275 非空新增或修改行，按登记和复验授权将总预算从 620 调至 644 行。与第一轮相同的基线加本轮全部 crates 差异，SHA-256 为 f550fdfe7f6ac1dacf9f012296795c5e06630e3d53ef0f7f422dfdd8a26fd99f。

沿用[首轮](#local-repair)环境、样本、命令和限制。凭据也改用同目录暂存和原子发布。仅在发布后本地读回且重新查询宿主、核实候选和版本时返回 saved。新增两项断言，见[同一专项](../../../crates/macaron-cli/tests/projects/repair.rs)。

| 断言 | 故障位置与预期 | 实测和独立对照 |
|---|---|---|
| E | 模拟其他登记发布前中断，留下零字节临时文件，不影响有效登记 | 独立 CLI 进程 inspect 退出 0，原登记可复核。只模拟残留状态，未实际耗尽磁盘或杀进程 |
| F | 用正式 CLI 建立登记，移除 map。Core 通过官方 stdio 执行原计划，测试传输层在映射出现后中断首次出站 RPC | 返回 success=false、savedUnverified。落盘映射与原件逐字节一致。重新启动 CLI inspect 返回原目标 N，另启官方服务核对活动 1 条及原轮次未变，未自动重放 |

新增故障断言 Debug 1 通过。首次 check:rust 因 needless_borrows_for_generic_args 未通过，移除 rename 的多余借用后重跑。

最终 pnpm check:repo、pnpm check:rust、pnpm build:rust 均通过。RUST_TEST_THREADS=1 pnpm test:rust 主测试 281 通过、0 失败、128 忽略，另有子进程 1 通过、预提交专项 1 通过，六个零测试目标同首轮。pnpm test:extended repair::local_rebind 复跑 A 至 F，Release 1 通过，0 失败。CLI SHA-256 为 fed00ed90f9b32d338c5c213548bb58b30ac39ea9ea9b77b8798238fb14b0a30。此次仅注入写后失联，未模拟提交瞬间外部原生进程同时改写。
