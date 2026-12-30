# MNT-03 修复后的会话映射

[需求](../../10-requirements/REQ-MAINTENANCE.md#req-mnt-03) · [分册](../READINESS-MAINTENANCE.md#mnt-03) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

<a id="evidence-mnt-03-01"></a>

## MNT-03-01 确认唯一目标

| 现行需求号 | 旧样本号 | 适用条件 | 开发状态 | 验证状态 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|---|---|---|
| [MNT-03-01](../../10-requirements/REQ-MAINTENANCE.md#mnt-03-01) | [旧 MNT-03-01](../READINESS-MAINTENANCE.md#old-mnt-03-01) | macOS 本机无备份及已有交接 | 已实现 | 已有实测 | — | [TEST-14 A、B](#local-repair) · [复验](#local-repair-2) · [第三轮](#local-repair-3) · [第四轮](#local-repair-4) | Linux、Windows 和更多资源格式未验 |

<a id="evidence-mnt-03-02"></a>

## MNT-03-02 无法消歧

| 现行需求号 | 旧样本号 | 适用条件 | 开发状态 | 验证状态 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|---|---|---|
| [MNT-03-02](../../10-requirements/REQ-MAINTENANCE.md#mnt-03-02) | [旧 MNT-03-02](../READINESS-MAINTENANCE.md#old-mnt-03-02)、[旧 MNT-03-03](../READINESS-MAINTENANCE.md#old-mnt-03-03) | 同宿主分叉与映射冲突 | 已实现 | 已有实测 | — | [TEST-14 C、D](#local-repair) · [复验](#local-repair-2) · [第三轮](#local-repair-3) · [第四轮](#local-repair-4) | 真实并发、只读卷和逻辑删除记录待验 |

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

<a id="local-repair-3"></a>

### 2026-12-30 第三轮 既有交接与依赖核验

#### 版本与验证条件

前次静态复审覆盖 42912c97df96ad2747a01d121fb05c120030e528 至 f2d7b8a6e6a95e060d069899d40c0b05720bbb1d，暂存及写后复核两项 P2 已关闭。本轮扩充原分支生产路径，基线相同，全部 crates 差异 SHA-256 为 d964d1ce150db4ed051536f5cf0b643ab32cf1fae0aa0149b0a51c919a29fb3f。按授权扩充至生产 632、测试 531 非空新增或修改行，合计 1163。Debug CLI SHA-256 为 061723e6d027a7c497ab703b655847c1fee6ad950a46297daf1633a4e73fa25d。

沿用[首轮](#local-repair)平台、官方宿主、实验接口及隔离约束。新增独立源和目标 HOME、CODEX_HOME、项目根、Local 存储及独立包。通过正式备份和恢复入口建立意图、原生目标及附件。故障注入仅移除 Macaron 的 created、暂时移走实验媒体对象、在合成宿主准备额外 owner，或改变测试传输层响应。不读取原生内部文件。

#### 按需求核对

- MNT-03-01 的[本机登记](../../../crates/macaron-core/src/restore/repair.rs)校验活动或归档目标、原生 ID、项目、宿主、目录、有效轮次和依赖。已有[正式或独立包交接](../../../crates/macaron-core/src/restore/repair/handoff.rs)直接使用逻辑 ID，要求登记链、独立回执、版本和唯一原生 owner 一致。先预览再逐项确认，重新计算并只发布缺失的定位文件。原 Restore 可直接消费结果。
- MNT-03-02 拒绝多代候选、归属冲突、重复标记、权限不足、活动状态、目标换版或依赖不可核实。无可信原目标不代选。正式来源按 Restore 的逐版可见性复核，后续版本成员消失即停止。原生无目标、列表缺项或 RPC 失败不推断删除。现行 [Local 格式](../../../crates/macaron-core/src/restore/project.rs)没有独立逻辑删除记录，本轮未模拟未来格式。
- 两项开发状态按正常入口与关键保护落地判为已实现。平台并集及完整正式验收未执行。测试注入的 active 响应不证明独立客户端的实时活动一定可观测，写后变化仍须重新 inspect。

#### 逐项实测与写后独立读回

| TEST-14 断言 | 预期 | 实测与证据 |
|---|---|---|
| G 本机归档和内嵌资源 | 预览后归档使旧答复失效，明确登记归档目标后允许原状态重绑 | [archived_image](../../../crates/macaron-cli/tests/projects/repair.rs) 实测资源 1，旧确认退出 1、无登记目录。重新登记后删除 map，预览 archived=true，确认退出 0。重启 thread/list 归档视图仍为原 ID，thread/turns/list 含原 PNG |
| H 活动与外部变化 | 预览后出现活动写入、换项目或换目标时停止 | [local_rebind](../../../crates/macaron-cli/tests/projects/repair.rs) 对官方 RPC 读回分别注入 active、不同 projectId、不同 id，均确认故障到达，旧答复未执行。每组新进程读回活动 1 条、原文不变、无 map。另复跑 A–F |
| I 正式 Local | 缺少媒体、跨项目或取消时不重绑。唯一可信目标修复后被原入口复用 | [media_after_source_disconnect](../../../crates/macaron-cli/tests/restore/media.rs) 源宿主断开，读取授权后核实 PNG 1 个。删除 created，inspect 退出 1。错误项目退出 1，取消退出 0，依赖移走后确认退出 1，定位文件均缺失。放回依赖重新确认退出 0，created 与原件字节相同。再次 restore 返回同一目标、reused=true。源库逐文件不变 |
| J 重复 owner | 预览后在项目外复制同一关联，拒绝旧答复和新预览 | 同一专项经 RPC 构造第二归属，反查由 1 变 2。确认退出 1，actions 为空，意图及回执集合不变，created 仍缺失。按 ID 核对附件、两个 owner 与零可见轮次不变 |
| K 独立包 | 核验完整接收归档并恢复丢失 ID，正式入口重开同一目标 | [single_pack_versions 的 both](../../../crates/macaron-cli/tests/restore/import.rs) 独立包先引入时删除 created，repair 确认后 ID、定位文件字节和最近任务结果复核一致。交叉入口 reused=true、association=verified，计数仍为 1 次创建、1 次注入，已有线程及未选对照不变 |

#### 执行与复跑

进入 crates，使用 cargo test -p macaron-cli --test projects 加上述过滤条件及 -- --ignored。Debug 的本机两项和正式媒体专项分别通过。single::single_pack_versions 首次在 partial_project 对比失败，诊断复跑确认差异只有此设备和数据集的 recent 文件，status 显示 restore 失败、未推进成功时间。随后在 newer 的两处全状态比较及 both 的跨入口比较遇到同类旧断言。按现行状态契约分开核对精确的最近任务回执及其他文件，保留原有基线、会话和归档对照。修正后 Debug 单项通过，未改变状态生产代码。

根目录 pnpm check:repo、pnpm check:rust、pnpm build:rust 全部通过。RUST_TEST_THREADS=1 pnpm test:rust 工作区主测试 281 通过、0 失败、129 忽略，另有 publication 子进程及预提交专项各 1 通过。CLI main、Web Server lib 和四个 Doc-tests 零测试。指定 LA03_CODEX 为官方绝对路径，pnpm test:extended repair::local_rebind repair::archived_image media::media_after_source_disconnect single::single_pack_versions 四项 Release 全部通过，耗时分别为 1368、526、3099、48183 毫秒。Release CLI SHA-256 为 fdc6e5de1a7faeacda5ac477ec09bf6bcaefcb03fce55e6129ae8e6c29a1b883。未补跑其余无关忽略项。Linux 预期与 macOS 业务断言一致，Windows 后续单列，均未在本轮执行。

<a id="local-repair-4"></a>

### 2026-12-30 第四轮 交接候选的列表冲突

对 42912c97df96ad2747a01d121fb05c120030e528 至 360b5bd2cd166f00ef4676f581406441f211d877 的静态复审发现一项 P2。交接目标按 ID 读回后，活动列表若返回冲突元数据，原先仅核对 ID。返修后在列表前后两次按 ID 读回，要求目标保持一致。存在列表行时复核归属、活动状态、目录、来源和版本。无列表行仍要求独立完整回执和唯一原生 owner。其余 Restore 调用沿用原列表判断。

沿用[第三轮](#local-repair-3)的基线、隔离环境、命令和限制。全部 crates 差异 SHA-256 为 7e300bab3d5e113775f27ee2b7e97539441f30cd99682993d9d1d220155026d9。累计生产 658、测试 624 非空新增或修改行，共 1282 行，按授权补足列表复核和响应故障注入。

TEST-14 L 在 [media_after_source_disconnect](../../../crates/macaron-cli/tests/restore/media.rs) 用正式 CLI 生成确认。经 Core 在加锁提交前的第二次活动列表响应中，分别将先前成功读回的目标改为 active、不同项目、不同工作目录。三组均命中注入点、success=false、状态 unverified。created 保持缺失，重新启动官方服务按 ID 读取的完整线程和附件与原件相同，Macaron 意图和其余回执逐字节不变。未注入故障时按 I 继续重绑和原入口复用。Debug 定向 1 通过、0 失败。此处模拟列表冲突，未制造真实外部进程竞写。

最终 pnpm check:repo、pnpm check:rust、pnpm build:rust 均通过。RUST_TEST_THREADS=1 pnpm test:rust 主测试 281 通过、0 失败、129 忽略，另有子进程和预提交专项各 1 通过，六个零测试目标同第三轮。按第三轮原命令复跑四项 Release 专项均通过，覆盖 A 至 L，CLI SHA-256 为 c1bb95f53ad6df9904ddfad92526b06e3c7ace92e628d1758866c84e8aa4399d。未开展跨平台或正式验收。
