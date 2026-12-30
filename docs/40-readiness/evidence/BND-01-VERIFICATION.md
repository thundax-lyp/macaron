# BND-01 已确认的项目关联验收证据

[需求](../../10-requirements/REQUIREMENTS.md#7-业务需求与验收) · [验收分册](../READINESS-BINDING.md#bnd-01) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

[LV01 本轮实测](#lv01-macos-2026-12-25)，双平台验收受阻。

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| <a id="sample-bnd-01-02"></a>BND-01-02 | macOS 本机 RPC | 受阻 | [目标复验](#16-2026-12-25-la12-目标复验) 错误目标直接绑定或预览失败后绑定均拒绝，原目标的确认仍可提交。[LA12](#15-2026-12-25-la12) 两个同名候选按原生 ID 和根区分，CLI 重开仅见第二个项目，设备及数据集不变，仓库文件路径和字节不变。 | 补跨机、失联挂载与恢复 |
| <a id="sample-bnd-01-01"></a>BND-01-01 | macOS Local | 受阻 | [Core 补证](#8-2026-12-24-b07-风险复核整合)同名候选仅按策略推荐，确认后按项目与来源隔离根映射 | 补 RPC 首次恢复、目录授权、失联挂载和三克隆改名复跑 |
| <a id="sample-bnd-01-03"></a>BND-01-03 | macOS CLI 本机候选 | 受阻 | [LA03](#9-2026-12-25-la03)及[主线整合](#10-2026-12-25-la03-主线整合) 同 Remote 三个同名项目按原生 ID 和根区分，分页与官方列表一致 | 未验证跨机绑定、改名和再次同步 |
| BND-01-02 | macOS CLI 单根绑定 | 受阻 | [LA04](#11-2026-12-25-la04)、[候选恢复](#14-2026-12-25-la04-候选恢复)及[复验](#12-2026-12-25-la04-复验) 缺目录不创建，重开仅列选中映射，替换来源或根后拒绝复用 | 未测物理卸载、授权建目录与跨机恢复 |

## 2. 2026-12-24 B07 Core

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | BND-01-01，TEST-04，Core 补证，RPC 主测未接入 |
| 被测交付物 | `3f59f215f07ca29962d6c66eb0360c165943c58c`，基于 `4510578` 的需求与矩阵 |
| 环境 | macOS 26.5.1 arm64，rustc 1.99.1，pnpm 12.15.0 |
| 隔离与对照 | 临时 CODEX_HOME，每例新建 UUID 目录和 Local 设备。按[合成用例](../../../crates/macaron-core/tests/integration/config/binding.rs)固定输入与期望，重新打开 Device 与 Settings 读回 |

### 执行与复跑

仓库根执行 `export CODEX_HOME=$(mktemp -d)`，在 crates 运行 `cargo test --locked -p macaron-core --test binding --test preferences_a`，回根执行 `pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust`。定向 3+2 项，提交后重复定向仍 5 项通过。工作区 80 项通过，4 个单元目标与 3 个文档目标零测试。Clippy 拒绝警告，全部退出 0。用例退出删除样本，命令结束 `rmdir "$CODEX_HOME"`。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| BND-01-01 推荐 | 正 | 显式模式无推荐，名称模式区分唯一和多个 | ExplicitRequired、Suggested(a)、Ambiguous(a,b)，重开仍未绑定 | 通过 | recommendations_never_bind |
| BND-01-01 身份 | 正 | 两个同名项目独立，改名沿用 | first→b、second→a，另一数据集和新来源未绑定 | 通过 | recommendations_never_bind |
| BND-01-01 拒绝 | 反 | 路径、撤权和旧版本均不能改绑 | 伪造来源同路径及空授权返回 Unauthorized，旧写 Conflict，复用已占身份返回 Occupied | 通过 | path_cannot_grant_or_replace、recommendations_never_bind |

### 写入与恢复读回

确认 a，取消和拒绝后重开仍为 a。第二来源同路径确认另一目标后，两来源分别读回原目标与第二目标。重复确认 a 并更新偏好后仍绑定 a。

### 限制与复验

仅重开本机存储句柄。补 RPC 首次恢复、目录授权、失联挂载和三克隆改名复跑。未调用 CLI 或真实宿主，未执行正式验收。

## 3. 2026-12-24 B07 主线复验

被测提交 `832d0b1a65607744378994af1beacdf872152ca4` 整合主线 `aef0cbf` 的历史判定模块。依赖锁、场景、样本和授权条件不变，按[首轮](#2-2026-12-24-b07-core)相同环境、命令及独立读回步骤复验 BND-01-01。定向 3+2 项和工作区 87 项通过，7 个目标零测试，0 失败。构建、Clippy 与仓库检查通过。

正反向断言及重开读回与首轮一致，沿用逐项实测表及限制。Core 补证通过，RPC 主测仍受阻。

## 4. 2026-12-24 B07 改绑复验

被测提交 `9823bcb3b8c1d76e2d2d64ffa4165a7f09a92a2e`。BND-01-01 按[首轮](#2-2026-12-24-b07-core)条件与命令重复定向并复跑工作区。新增 path_cannot_grant_or_replace 断言。测试编辑时占位符造成编译失败，修正后在 e85088c 加新断言单跑该例，1 项失败，旧句柄改绑返回 Occupied，预期为 Storage(Conflict)。

修复后取消仍读回 a，并发偏好更新后旧句柄返回 Storage(Conflict)。重开仅授权 new，显式确认成功。再次重开读回 new，第二来源返回 ExplicitRequired，置顶偏好仍开。其他项目占用和未授权选择仍被拒绝。定向 5 项重复通过，工作区 87 项通过，7 个目标零测试，0 失败。构建、Clippy、仓库检查通过。RPC 及宿主限制沿用首轮。

## 5. 2026-12-24 B07 附件恢复整合

被测提交 5c4eadbc67b753be31cf703337208a7112ced196，主线新增附件恢复，两模块自动注册，依赖锁及 B07 代码不变。按[首轮](#2-2026-12-24-b07-core)条件和命令复跑 BND-01-01，定向 5 项重复通过，工作区 91 项通过，7 个目标零测试，0 失败。构建、Clippy 与仓库检查通过。推荐、拒绝和[改绑](#4-2026-12-24-b07-改绑复验)断言一致，重开确认新目标与旧根失效，RPC 仍受阻。

## 6. 2026-12-24 B07 任务日志整合

被测提交 55fd30efcb76b713d53dc9cdc6f87b1c89b5176a，主线新增任务日志，两模块自动注册，依赖锁及 B07 代码不变。按[首轮](#2-2026-12-24-b07-core)条件和命令复跑 BND-01-01，定向 5 项重复通过，工作区 95 项通过，parent.rs 1 项忽略，7 个目标零测试，0 失败。构建、Clippy 与仓库检查通过。推荐、拒绝和[改绑](#4-2026-12-24-b07-改绑复验)断言一致，重开确认新目标与旧根失效，RPC 仍受阻。

## 7. 2026-12-24 B07 脱敏整合

被测提交 8206886aa373743506849b7d78b570ba48f7727c，主线新增脱敏，两模块自动注册，依赖锁及 B07 代码不变。按[首轮](#2-2026-12-24-b07-core)条件和命令复跑 BND-01-01，定向 5 项重复通过，工作区 102 项通过，parent.rs 1 项忽略，6 个目标零测试，0 失败。构建、Clippy 与仓库检查通过。推荐、拒绝和[改绑](#4-2026-12-24-b07-改绑复验)断言一致，重开确认新目标与旧根失效，RPC 仍受阻。

## 8. 2026-12-24 B07 风险复核整合

被测提交 a3c8822de015bbe069b10b56a0bde804baffca72，主线新增风险复核，两模块自动注册，依赖锁及 B07 代码不变。按[首轮](#2-2026-12-24-b07-core)条件和命令复跑 BND-01-01，定向 5 项重复通过，工作区 106 项通过，parent.rs 1 项忽略，6 个目标零测试，0 失败。构建、Clippy 与仓库检查通过。推荐、拒绝和[改绑](#4-2026-12-24-b07-改绑复验)断言一致，重开确认新目标与旧根失效，RPC 仍受阻。

## 9. 2026-12-25 LA03

[BND-01-03](../READINESS-BINDING.md#old-bnd-01-03) · TEST-04 · CLI 补证。预期及实测一致，同 Remote 三个同名项目按原生 ID 和根区分，分页与官方列表一致。未验证跨机绑定、改名和再次同步，正式验收受阻。

基线 e647eaf，代码与测试树 091f3860f4ecc369996e8041dd6050a2a0a0b972，macOS 26.5.1 arm64，pnpm 12.15.0。独立临时 CODEX_HOME，三个不同父目录下同名 Git 仓库设置同一合成 origin。官方 0.180.0-alpha.5.1 stdio 实验接口 project/create、thread/start、thread/inject_items 各三次。首次 thread/list 未找到匹配，改用 thread/read（includeTurns=false）逐个核对 ID 和项目归属，仅用于建样。未证实列表能发现这些线程。

在 crates/ 以 LA03_CODEX 指向上述二进制运行 cargo test -p macaron-cli --test projects -- --ignored，1 通过。独立 project/list 对照 project list --json --limit 1 三页，逐项核对 ID、名称和根路径，末页游标为空。真实 Provider 请求仅允许 initialize、initialized 和 project/list。CLI 无预填线程或配置，输出不含合成正文和私有元数据标记。另测 --source 被拒绝。未查询绑定、归档状态或会话计数。

pnpm check:rust 首轮 Clippy chunks_exact_to_as_chunks 失败，修正后通过。pnpm build:rust 通过，pnpm run test:rust 139 通过、0 失败、2 忽略（生命周期及上述实机用例）、6 个零测试目标。未跑 TypeScript 或产品验收。

### LA03 无人值守复验

2026-12-25，自审发现公共选项 --non-interactive 被误判为外部来源。修正后以代码与测试树 65b63017026136720900a9608e549dd146d7de42 沿用本轮环境、样本与命令。实机 1 通过，附加该选项前后 JSON 首页与游标一致，三页对照、来源拒绝和漂移检查均通过。pnpm check:rust、pnpm build:rust 通过，pnpm run test:rust 139 通过、0 失败、2 忽略、6 个零测试目标。原验收缺口不变。

### LA03 接口快照复核

2026-12-25，独审第 1 轮补齐[开发版接口说明](../../20-interfaces/INTERFACE.md#macaron-session-sync-调用边界)。代码与测试仍为 3b5f1b6，同环境同命令复验，官方隔离项目列表测试 1 通过，Rust 工作区 139 通过、0 失败、2 忽略、6 个零测试目标。未扩大候选枚举的验证范围，原缺口保留。

## 10. 2026-12-25 LA03 主线整合

BND-01-03 沿用上一轮样本与预期。在 a786a5f 合入 main e9592f3 的树 6d0a192e8194c86dc3c0a70625b034c60a0cf689 上复验。macOS arm64，临时私有 CODEX_HOME。crates/ 下 cargo test -p macaron-cli --test setup 6 通过，空目录预览及权限拒绝保持。LA03_CODEX 指向 0.180.0-alpha.5.1，cargo test -p macaron-cli --test projects -- --ignored 1 通过，三个同名项目仍与官方独立列表逐页一致。pnpm check:rust、pnpm build:rust 通过，pnpm run test:rust 145 通过、0 失败、2 忽略、6 个零测试目标。 两条 CLI 路径独立验证，未验证配置落盘或后续任务执行，正式验收仍受阻。

### LA03 PATH 执行位复验

2026-12-25，[PR 36 意见](https://github.com/thundax-lyp/macaron/pull/36#discussion_r5051938247)。沿用主线整合轮的隔离环境与断言，PATH 前置无执行位的同名普通文件，后置官方 0.180.0-alpha.5.1。cacb379 加回归样本后首页受限，实机测试 1 失败。项目列表按执行位过滤后，树 4ff58b5cd07cbecb8cadb303532cc2135f00f8c9 在 crates/ 复跑 cargo test -p macaron-cli --test projects -- --ignored，1 通过，三页与官方对照一致，旧游标仍拒绝。pnpm check:rust、pnpm build:rust 通过，pnpm run test:rust 145 通过、0 失败、2 忽略、6 个零测试目标。未覆盖执行位存在但 ACL 拒绝执行的情形。正式验收仍受阻。

### LA03 启动权限复验

2026-12-25，独审第 4 轮。主线整合轮同环境，普通用户拥有 PATH 前置 codex 文件，后置官方 0.180.0-alpha.5.1。ba49c4d 加回归样本后 0644 通过，0645 在首页失败（实机用例 1 失败）。树 1d7a85c685647cc05f92e62e90548cef022940b7 保留原候选过滤，仅在创建进程返回 PermissionDenied 时继续查找。crates/ 下 cargo test -p macaron-cli --test projects -- --ignored 1 通过，两组分别核对三页、请求白名单及旧游标拒绝。改以前置可启动的 /usr/bin/true 模拟握手中断，两组均返回受限，未改用后置宿主。pnpm check:rust、pnpm build:rust 通过，pnpm run test:rust 145 通过、0 失败、2 忽略、6 个零测试目标。未单独验证扩展 ACL。原正式验收缺口保留。

## 11. 2026-12-25 LA04

[BND-01-02](../READINESS-BINDING.md#old-bnd-01-02) · TEST-04 · CLI 与 Core 补证。预期与实测一致，缺目录不创建，重开仅列选中映射，替换来源或根后拒绝复用。未测物理卸载、授权建目录与跨机恢复，正式验收受阻。

### 版本与验证条件

基线 988ea7a，LA04 工作树 debug macaron SHA-256 为 983d7428b83d0e0d857bd022432743c70c8378647353f7f2efa5502cd4ac1abe。Darwin 25.5.0 arm64，pnpm 12.15.0，Local 明文默认遮盖。临时 HOME、CODEX_HOME、空仓库及两个同名合成项目相互独立，各根一份不同标记文件。官方 Codex 0.180.0-alpha.5.1，stdio initialize 协商实验 API，用 project/create 建样及 project/list 枚举，不取真实会话。

### 执行与独立读回

1. 在 crates/ 设置 LA03_CODEX 为上述官方程序绝对路径，运行 `cargo test -p macaron-cli --test projects -- --ignored`，2 通过、0 失败。每次新建临时树，结束删除。[bind_local](../../../crates/macaron-cli/tests/projects.rs) 首次 setup 确认后按列表输出绑定，另起进程 setup --json 仅一条，原生 ID、根、Sync ID 一致，collectionAuthorized=false，未生成 local.json。两项目文件及仓库所有对象、引用按文件名和字节与绑定前完全一致。
2. 移走项目根后答复退出 1，路径仍不存在。原位新建目录后旧答复拒绝。[绑定失效回归](../../../crates/macaron-cli/tests/setup.rs) 分别移走、链接、替换来源或项目根，Core 六次拒绝，恢复原目录后复核成功，前后树一致。该回归只使用合成空目录，不启动原生服务。
3. 根目录 pnpm check:rust、pnpm build:rust、pnpm run test:rust 均退出 0。工作区 164 通过，0 失败，3 忽略（上述两项已单跑，owned_service 未运行），6 个零用例目标。未做真实挂载故障、采集、发布或 RPC 主测。

## 12. 2026-12-25 LA04 复验

BND-01-02 同前轮条件与缺口。[确认失效修复与复跑](ENT-03-VERIFICATION.md#12-2026-12-25-la04-复验)沿用前轮断言，缺目录、原位替换和混合范围均拒绝，两项目标记及仓库引用不变。

## 13. 2026-12-25 LA04 主线整合

87748c8 合入 481e836 的构建 SHA-256 为 8594b1983b8cc6e4918cb5ceea82cabd2e39b466b8739e224d131e4e74a7afdb。沿用第 11 轮环境与命令，官方 2/2，Rust 检查和构建通过，169 通过、0 失败、3 忽略、6 个零用例目标。BND-01-02 缺目录不创建及绑定重开、SEL-01-04 混选拒绝、ENT-03-01 离线暂缓断言仍通过。GitHub 审阅指出枚举失败时匹配答复尚未消费，待修复重放路径。

## 14. 2026-12-25 LA04 候选恢复

BND-01-02 同前轮条件与缺口。[复验构建与命令](ENT-03-VERIFICATION.md#14-2026-12-25-la04-候选恢复)覆盖 #41 组合。候选恢复重放、错根及混选均拒绝，身份和仓库引用无变化。

## 15. 2026-12-25 LA12

BND-01-02 本层按预期通过。两个同名候选按原生 ID 和根区分，CLI 重开仅见第二个项目，设备及数据集不变，仓库文件路径和字节不变。正式验收仍缺跨机、失联挂载与恢复。

[共用版本、隔离样本、命令、首轮失败及复验](CFG-01-VERIFICATION.md#9-2026-12-25-la12)。

## 16. 2026-12-25 LA12 目标复验

BND-01-02 错误目标直接绑定或预览失败后绑定均拒绝，原目标的确认仍可提交。本层通过，前轮正式验收缺口保留。

[首轮环境与命令](CFG-01-VERIFICATION.md#9-2026-12-25-la12)不变。同一临时 HOME 和来源，另建空目录 B，原目标 A 保留第二个同名项目的待确认项。独审第 1 轮指出绑定未检查启动目标。在 e91a256 加探针分别先跑直接 Bind 和 Preview 失败后 Bind，两轮各 1 通过、1 失败。B 的服务均能确认第一个项目，CLI 重开 A 读到 bound=true。

修复后测试树 655f3bf871b5a94e06f89d6422a815364948b520。Core 持配置锁先核对保存路径，再处理候选、答复或暂缓。两条路径均返回错误。每次独立执行 setup --json 确认 A 仍未绑定，A 仓库文件路径和字节不变，B 仍空。A 的原确认成功，重开仅见第二个项目及其根。pnpm check:rust、pnpm build:rust 通过，pnpm run test:rust 170 通过、0 失败、4 忽略、6 个零测试目标。相同宿主与新构建 CLI 执行 cargo test -p macaron-app-server --test local -- --include-ignored 2 通过。

## LV01 macOS 2026-12-25

BND-01-03 同名项目依根与原生 ID 区分，只有所选根写入绑定。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。
