# BND-01 已确认的项目关联验证证据

[需求](../../10-requirements/REQ-BINDING.md#req-bnd-01) · [分册](../READINESS-BINDING.md#bnd-01) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-bnd-01-01"></a>

## BND-01-01 确认项目身份

相关对照见[Core 绑定与偏好，未验原生写回](ENT-02-VERIFICATION.md#checks-project)。

### B07 Core 2026-12-24

#### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | 同名候选，TEST-04，Core 补证，RPC 主测未接入 |
| 被测交付物 | `3f59f215f07ca29962d6c66eb0360c165943c58c`，基于 `4510578` 的需求与矩阵 |
| 环境 | macOS 26.5.1 arm64，rustc 1.99.1，pnpm 12.15.0 |
| 隔离与对照 | 临时 CODEX_HOME，每例新建 UUID 目录和 Local 设备。按[合成用例](../../../crates/macaron-runtime/tests/integration/config/binding.rs)固定输入与期望，重新打开 Device 与 Settings 读回 |

#### 执行与复跑

仓库根执行 `export CODEX_HOME=$(mktemp -d)`，在 crates 运行 `cargo test --locked -p macaron-core --test binding --test preferences_a`，回根执行 `pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust`。定向 3+2 项，提交后重复定向仍 5 项通过。工作区 80 项通过，4 个单元目标与 3 个文档目标零测试。Clippy 拒绝警告，全部退出 0。用例退出删除样本，命令结束 `rmdir "$CODEX_HOME"`。

#### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| 同名候选 推荐 | 正 | 显式模式无推荐，名称模式区分唯一和多个 | ExplicitRequired、Suggested(a)、Ambiguous(a,b)，重开仍未绑定 | 通过 | recommendations_never_bind |
| 同名候选 身份 | 正 | 两个同名项目独立，改名沿用 | first→b、second→a，另一数据集和新来源未绑定 | 通过 | recommendations_never_bind |
| 同名候选 拒绝 | 反 | 路径、撤权和旧版本均不能改绑 | 伪造来源同路径及空授权返回 Unauthorized，旧写 Conflict，复用已占身份返回 Occupied | 通过 | path_cannot_grant_or_replace、recommendations_never_bind |

#### 写入与恢复读回

确认 a，取消和拒绝后重开仍为 a。第二来源同路径确认另一目标后，两来源分别读回原目标与第二目标。重复确认 a 并更新偏好后仍绑定 a。

#### 限制与复验

仅重开本机存储句柄。补 RPC 首次恢复、目录授权、失联挂载和三克隆改名复跑。未调用 CLI 或真实宿主，未执行正式验收。

### B07 改绑复验 2026-12-24

被测提交 `9823bcb3b8c1d76e2d2d64ffa4165a7f09a92a2e`。同名候选 按[B07 Core](#b07-core-2026-12-24)条件与命令重复定向并复跑工作区。新增 path_cannot_grant_or_replace 断言。测试编辑时占位符造成编译失败，修正后在 e85088c 加新断言单跑该例，1 项失败，旧句柄改绑返回 Occupied，预期为 Storage(Conflict)。

修复后取消仍读回 a，并发偏好更新后旧句柄返回 Storage(Conflict)。重开仅授权 new，显式确认成功。再次重开读回 new，第二来源返回 ExplicitRequired，置顶偏好仍开。其他项目占用和未授权选择仍被拒绝。定向 5 项重复通过，工作区 87 项通过，7 个目标零测试，0 失败。构建、Clippy、仓库检查通过。RPC 及宿主限制沿用首轮。

### B07 风险复核整合 2026-12-24

被测提交 a3c8822de015bbe069b10b56a0bde804baffca72，主线新增风险复核，两模块自动注册，依赖锁及 B07 代码不变。按[B07 Core](#b07-core-2026-12-24)条件和命令复跑 同名候选，定向 5 项重复通过，工作区 106 项通过，parent.rs 1 项忽略，6 个目标零测试，0 失败。构建、Clippy 与仓库检查通过。推荐、拒绝和[改绑](#b07-改绑复验-2026-12-24)断言一致，重开确认新目标与旧根失效，RPC 仍受阻。

### LA03 2026-12-25

项目身份 · TEST-04 · CLI 补证。预期及实测一致，同 Remote 三个同名项目按原生 ID 和根区分，分页与官方列表一致。未验证跨机绑定、改名和再次同步，正式验收受阻。

基线 e647eaf，代码与测试树 091f3860f4ecc369996e8041dd6050a2a0a0b972，macOS 26.5.1 arm64，pnpm 12.15.0。独立临时 CODEX_HOME，三个不同父目录下同名 Git 仓库设置同一合成 origin。官方 0.180.0-alpha.5.1 stdio 实验接口 project/create、thread/start、thread/inject_items 各三次。首次 thread/list 未找到匹配，改用 thread/read（includeTurns=false）逐个核对 ID 和项目归属，仅用于建样。未证实列表能发现这些线程。

在 crates/ 以 LA03_CODEX 指向上述二进制运行 cargo test -p macaron-cli --test projects -- --ignored，1 通过。独立 project/list 对照 project list --json --limit 1 三页，逐项核对 ID、名称和根路径，末页游标为空。真实 Provider 请求仅允许 initialize、initialized 和 project/list。CLI 无预填线程或配置，输出不含合成正文和私有元数据标记。另测 --source 被拒绝。未查询绑定、归档状态或会话计数。

pnpm check:rust 首轮 Clippy chunks_exact_to_as_chunks 失败，修正后通过。pnpm build:rust 通过，pnpm run test:rust 139 通过、0 失败、2 忽略（生命周期及上述实机用例）、6 个零测试目标。未跑 TypeScript 或产品验收。

#### LA03 无人值守复验

2026-12-25，自审发现公共选项 --non-interactive 被误判为外部来源。修正后以代码与测试树 65b63017026136720900a9608e549dd146d7de42 沿用本轮环境、样本与命令。实机 1 通过，附加该选项前后 JSON 首页与游标一致，三页对照、来源拒绝和漂移检查均通过。pnpm check:rust、pnpm build:rust 通过，pnpm run test:rust 139 通过、0 失败、2 忽略、6 个零测试目标。原验收缺口不变。

#### LA03 接口快照复核

2026-12-25，复核补齐[开发版接口说明](../../20-interfaces/INTERFACE.md#macaron-session-sync-调用边界)。代码与测试仍为 3b5f1b6，同环境同命令复验，官方隔离项目列表测试 1 通过，Rust 工作区 139 通过、0 失败、2 忽略、6 个零测试目标。未扩大候选枚举的验证范围，原缺口保留。

### LA04 2026-12-25

目录与确认 · TEST-04 · CLI 与 Core 补证。预期与实测一致，缺目录不创建，重开仅列选中映射，替换来源或根后拒绝复用。未测物理卸载、授权建目录与跨机恢复，正式验收受阻。

#### 版本与验证条件

基线 988ea7a，LA04 工作树 debug macaron SHA-256 为 983d7428b83d0e0d857bd022432743c70c8378647353f7f2efa5502cd4ac1abe。Darwin 25.5.0 arm64，pnpm 12.15.0，Local 明文默认遮盖。临时 HOME、CODEX_HOME、空仓库及两个同名合成项目相互独立，各根一份不同标记文件。官方 Codex 0.180.0-alpha.5.1，stdio initialize 协商实验 API，用 project/create 建样及 project/list 枚举，不取真实会话。

#### 执行与独立读回

1. 在 crates/ 设置 LA03_CODEX 为上述官方程序绝对路径，运行 `cargo test -p macaron-cli --test projects -- --ignored`，2 通过、0 失败。每次新建临时树，结束删除。[bind_local](../../../crates/macaron/tests/projects.rs) 首次 setup 确认后按列表输出绑定，另起进程 setup --json 仅一条，原生 ID、根、Sync ID 一致，collectionAuthorized=false，未生成 local.json。两项目文件及仓库所有对象、引用按文件名和字节与绑定前完全一致。
2. 移走项目根后答复退出 1，路径仍不存在。原位新建目录后旧答复拒绝。[绑定失效回归](../../../crates/macaron/tests/setup.rs) 分别移走、链接、替换来源或项目根，Core 六次拒绝，恢复原目录后复核成功，前后树一致。该回归只使用合成空目录，不启动原生服务。
3. 根目录 pnpm check:rust、pnpm build:rust、pnpm run test:rust 均退出 0。工作区 164 通过，0 失败，3 忽略（上述两项已单跑，owned_service 未运行），6 个零用例目标。未做真实挂载故障、采集、发布或 RPC 主测。

### LA04 复验 2026-12-25

目录与确认 同前轮条件与缺口。[确认失效修复与复跑](ENT-03-VERIFICATION.md#la04-复验-2026-12-25)沿用前轮断言，缺目录、原位替换和混合范围均拒绝，两项目标记及仓库引用不变。

### LA04 候选恢复 2026-12-25

目录与确认 同前轮条件与缺口。[复验构建与命令](ENT-03-VERIFICATION.md#la04-候选恢复-2026-12-25)覆盖 #41 组合。候选恢复重放、错根及混选均拒绝，身份和仓库引用无变化。

### LA12 2026-12-25

目录与确认 本层按预期通过。两个同名候选按原生 ID 和根区分，CLI 重开仅见第二个项目，设备及数据集不变，仓库文件路径和字节不变。正式验收仍缺跨机、失联挂载与恢复。

[共用版本、隔离样本、命令、首轮失败及复验](CFG-01-VERIFICATION.md#la12-2026-12-25)。

### LA12 目标复验 2026-12-25

目录与确认 错误目标直接绑定或预览失败后绑定均拒绝，原目标的确认仍可提交。本层通过，前轮正式验收缺口保留。

[LA12](CFG-01-VERIFICATION.md#la12-2026-12-25)不变。同一临时 HOME 和来源，另建空目录 B，原目标 A 保留第二个同名项目的待确认项。复核指出绑定未检查启动目标。在 e91a256 加探针分别先跑直接 Bind 和 Preview 失败后 Bind，两轮各 1 通过、1 失败。B 的服务均能确认第一个项目，CLI 重开 A 读到 bound=true。

修复后测试树 655f3bf871b5a94e06f89d6422a815364948b520。Core 持配置锁先核对保存路径，再处理候选、答复或暂缓。两条路径均返回错误。每次独立执行 setup --json 确认 A 仍未绑定，A 仓库文件路径和字节不变，B 仍空。A 的原确认成功，重开仅见第二个项目及其根。pnpm check:rust、pnpm build:rust 通过，pnpm run test:rust 170 通过、0 失败、4 忽略、6 个零测试目标。相同宿主与新构建 CLI 执行 cargo test -p macaron-app-server --test local -- --include-ignored 2 通过。

### LV01 macOS 2026-12-25

项目身份 同名项目依根与原生 ID 区分，只有所选根写入绑定。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。

<a id="evidence-bnd-01-02"></a>

## BND-01-02 创建目录

[需求断言](../../10-requirements/REQ-BINDING.md#bnd-01-02) · [TEST-04](../READINESS-BINDING.md#test-04) · [分册状态](../READINESS-BINDING.md#bnd-01-02)

### 开发验证条件

- 2026-12-31，macOS arm64，Local，官方 Codex 0.180.0。基线 `39ef7fdccd1829172fba3f36b3bd58df395e4a8f`，整合前 `git diff 39ef7fdccd1829172fba3f36b3bd58df395e4a8f 1b0bf5ea8c575c0e90ee4e7a0d28cb488f21ad99 -- crates` 的 SHA-256 为 `9b36b98e8aadc8a03a955196052c8f53932ca927c0f3bf83f4549b16e89cdda1`。
- [隔离用例](../../../crates/macaron/tests/project/selection.rs)通过官方 RPC 注册合成项目，用独立 HOME、CODEX_HOME 和测试仓库运行正式 CLI。父项目已绑定，子项目未绑定。正常创建先用 project bind 预览在线子根，确认与直接父目录同卷后移除空的子根，重新发起预览。以父目录递归清单为对照。
- 在 crates/ 设置 LA03_CODEX 为官方原生程序绝对路径，执行 `cargo test -p macaron --test projects missing_target -- --ignored`。早期两轮使用 Node 启动脚本各执行 1 项，均在 RPC 初始化报 `Kind(TimedOut)`，退出 101。改用原生程序后 1 项通过。既有 projects 测试程序执行 `--ignored --exact bind_local` 通过 1 项，内含 publication::reopen 1 项通过。

### TEST-04 实测与独立读回

| 场景 | 预期 | CLI 与文件系统读回 | 判定 |
|---|---|---|---|
| 首次创建 | 仅创建指定目录，绑定另行确认 | project bind 返回 create。答复后退出 1，返回新 bind。目录树只增加 new-project 空目录，setup 仍仅有父绑定。重放 create 无新增，另答 bind 退出 0 | 符合 |
| 拒绝与无人值守 | 无独立同意不创建 | 无答复、cancel、重放取消项及将 create 改答 bind 后目录清单不变 | 符合 |
| 首次或确认后父目录失联、同名替换 | 不回退创建 | 移走父根后原路径仍不存在。替换根为空，移走的原树不变。子根绑定后再移除也不再提供创建 | 符合 |
| 目标已出现 | 不覆盖 | 确认前放入同名文件，答复后原内容仍为 keep | 符合 |

### 复核记录

- 最终构建在 crates/ 执行 `cargo test -p macaron --test projects target_ -- --include-ignored scope::selection::missing_target_requires_separate_consent scope::selection::target_creation_uses_one_component_and_never_overwrites --exact`，2 通过、0 失败、165 过滤。适配器拒绝越界及多层名称，已有目录返回 AlreadyExists，标记内容不变。
- 根目录 pnpm 12.15.0 执行 check:rust、build:rust、check:repo 均通过。test:rust 首轮与本克隆其他 Cargo 任务重叠，archive 1 通过、29 失败，启动 CLI 报 Malformed Mach-o file，另有 1 个零测试目标，退出 101。未确认根因。构建结束后核对 arm64 可执行文件及版本，保留原断言和默认并发复跑 test:rust，退出 0。默认 301 通过、0 失败、181 忽略，8 个目标零测试，archive 30 项均通过。提交前专项另 1 项通过。
- 本轮 Rust 新增生产 260 行、测试 285 行。main 保护要求 check，审批人数为 0。未建 PR，未执行 GitHub CI。

首轮静态自审覆盖基线至 03e075a，发现按路径拼写可能漏掉失联根的大小写变体。返修改为复核父目录及已绑定后代所属项目的身份，无法核验时停止，即使失联的是同一父目录下的其他绑定。正式 CLI 复测中，移除已绑定 new-project 后，用另一原生项目登记 NEW-PROJECT 并移除目录。请求绑定退出 1，无创建确认项，setup 两条绑定逐项不变，递归清单与创建前相同。返修后定向 2 项与 bind_local 及其内层回归均通过。按顺序复跑 check:rust、build:rust 和 test:rust，均退出 0，默认与专项计数同上。

### 首次独审返修 · TEST-04 目标卷卸载

独审在 84dc861 静态指出仅凭父根身份无法排除目标本身为失联挂载点。未在旧版执行故障复现。返修复用 bind.pending，在线预览核实各根与各自父目录同卷，后续缺失时核对五分钟内的上一次预览、项目、各根及父目录身份。没有依据时不提供创建，确认时再次核对父目录变更时间。

macOS 定向用例 missing_target_requires_separate_consent 通过 hdiutil 创建隔离的 32 MiB HFS+ 镜像。各轮核对目标与父目录设备号不同，卸载后移除挂载点。预期三种时序均不在父卷补建目录。

| 时序 | 确认项及独立读回 |
|---|---|
| 在挂载卷登记新项目，首次绑定前卸载 | 首次请求无创建项 |
| 挂载时预览，重新请求前卸载 | 在线返回 bind，卸载后无创建项 |
| 先获得同卷缺失目录的 create 项，再在该位置挂载并卸载独立卷 | 原 create 答复退出 1，父卷未新增目录 |

三轮分别比较父目录设备号和 inode、递归目录清单和 setup 绑定，均与初始值相同。每轮重挂镜像，标记文件仍为 original，再卸载。父目录自身失联另用移走和同路径替换模拟。未验证其他平台、跨机流程或正式验收。

ee125c8 开发验证中 check:rust、build:rust、check:repo 通过，上述定向命令 2 项通过，bind_local 与内层回归各 1 项通过。首次 test:rust 在 macaron-app-server/tests/local.rs:144 的 restricted 初始化预览未读到字符串确认项，退出 101，已执行 108 通过、1 失败、178 忽略，1 个零测试目标。未确认失败根因。保持断言与默认并发，在 crates/ 执行 `cargo test -p macaron-app-server --test local`，4 通过、2 忽略。根目录复跑 pnpm test:rust 退出 0，301 通过、181 忽略、8 个零测试目标，提交前专项 1 通过。

### TEST-04 临时覆盖与原父卷授权

对 ee125c8 的静态复审指出同卷预览到创建询问之间还有覆盖挂载窗口。该版本加镜像对照后运行 `cargo test -p macaron --test projects missing_target -- --ignored --nocapture`，1 项通过。卸载后原目录保留时提供 bind，移除后提供 create，答复后写入原父卷。旧问题只显示项目和路径，未明确告知写入卷。

本次授权对象为已核验的原父卷及指定单层目录。临时覆盖不改变预期卷。新确认项把父目录、句柄设备号及父目录身份纳入校验，提示不会恢复覆盖挂载。没有同卷依据、原父卷失联或确认期间父目录变化时均停止。设备号仅用于本次核对，不能单独证明卷身份。

最终版本复跑同一组定向命令。原目录保留时只返回 bind，原 inode 未变。卸载后另行删除原目录时，create 问题显示原父目录、对应设备号及不会恢复覆盖挂载的提示，不显示覆盖卷设备号。答复前目录树不变，答复后仅增加指定空目录，设备号与原父卷一致，另行返回 bind。两组父目录身份和绑定均不变，重挂后标记仍为 overlay。上述三轮失联反例同时通过。

根目录 check:rust、build:rust、check:repo 均通过。定向 2 通过、165 过滤，bind_local 与内层回归各 1 通过。pnpm test:rust 退出 0，默认 301 通过、0 失败、181 忽略、8 个零测试目标，提交前专项 1 通过。

### 整合 #151 后复验

2026-12-31 在任务分支 1b0bf5e 合入 main `cd9c3abf214dfdc81aace67a9d8ecbe8d67a5f85`。相对该基线的 `git diff cd9c3abf214dfdc81aace67a9d8ecbe8d67a5f85 HEAD -- crates` 摘要与上方 SHA-256 相同。仅状态统计冲突，保留[损坏定位证据](BKP-02-VERIFICATION.md#evidence-bkp-02-15)与本项记录。按分册逐行核对 268 个唯一编号，225 项已有实测、39 项待补证（29 项待实现、10 项部分实现）、3 项通过、1 项受阻，正式验收均未判定。

同一隔离条件及命令复跑。两项定向均通过、166 过滤，五轮镜像的目录树、父卷设备号、绑定及重挂标记读回均符合上表。bind_local 与内层回归各 1 通过。pnpm check:rust、build:rust、check:repo、test:rust 均退出 0，默认 302 通过、0 失败、182 忽略、8 个零测试目标，提交前专项 1 通过。默认回归含共享依赖损坏及分段独立读取。在 crates/ 补跑 `cargo test --locked -p macaron --test projects media::verify_repaired_media_then_restore -- --ignored --exact`，1 通过、167 过滤，覆盖补回媒体后的恢复读回。未执行正式验收。

<a id="evidence-bnd-01-03"></a>

## BND-01-03 拒绝猜测关联

相关对照见[Core 绑定与偏好，未验原生写回](ENT-02-VERIFICATION.md#checks-project)。

### LA03 主线整合 2026-12-25

项目身份 沿用上一轮样本与预期。在 a786a5f 合入 main e9592f3 的树 6d0a192e8194c86dc3c0a70625b034c60a0cf689 上复验。macOS arm64，临时私有 CODEX_HOME。crates/ 下 cargo test -p macaron-cli --test setup 6 通过，空目录预览及权限拒绝保持。LA03_CODEX 指向 0.180.0-alpha.5.1，cargo test -p macaron-cli --test projects -- --ignored 1 通过，三个同名项目仍与官方独立列表逐页一致。pnpm check:rust、pnpm build:rust 通过，pnpm run test:rust 145 通过、0 失败、2 忽略、6 个零测试目标。 两条 CLI 路径独立验证，未验证配置落盘或后续任务执行，正式验收仍受阻。

#### LA03 PATH 执行位复验

2026-12-25，[PR 36 意见](https://github.com/thundax-lyp/macaron/pull/36#discussion_r5051938247)。沿用主线整合轮的隔离环境与断言，PATH 前置无执行位的同名普通文件，后置官方 0.180.0-alpha.5.1。cacb379 加回归样本后首页受限，实机测试 1 失败。项目列表按执行位过滤后，树 4ff58b5cd07cbecb8cadb303532cc2135f00f8c9 在 crates/ 复跑 cargo test -p macaron-cli --test projects -- --ignored，1 通过，三页与官方对照一致，旧游标仍拒绝。pnpm check:rust、pnpm build:rust 通过，pnpm run test:rust 145 通过、0 失败、2 忽略、6 个零测试目标。未覆盖执行位存在但 ACL 拒绝执行的情形。正式验收仍受阻。

#### LA03 启动权限复验

2026-12-25，复核。主线整合轮同环境，普通用户拥有 PATH 前置 codex 文件，后置官方 0.180.0-alpha.5.1。ba49c4d 加回归样本后 0644 通过，0645 在首页失败（实机用例 1 失败）。树 1d7a85c685647cc05f92e62e90548cef022940b7 保留原候选过滤，仅在创建进程返回 PermissionDenied 时继续查找。crates/ 下 cargo test -p macaron-cli --test projects -- --ignored 1 通过，两组分别核对三页、请求白名单及旧游标拒绝。改以前置可启动的 /usr/bin/true 模拟握手中断，两组均返回受限，未改用后置宿主。pnpm check:rust、pnpm build:rust 通过，pnpm run test:rust 145 通过、0 失败、2 忽略、6 个零测试目标。未单独验证扩展 ACL。原正式验收缺口保留。
