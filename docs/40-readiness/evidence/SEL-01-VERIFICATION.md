# SEL-01 任务项目集合验证证据

[需求](../../10-requirements/REQ-SELECTION.md#req-sel-01) · [分册](../READINESS-SELECTION.md#sel-01) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-sel-01-01"></a>

## SEL-01-01 确认采集边界

相关对照见[macOS Local 项目批次与归档](PRJ-02-VERIFICATION.md#macos-项目批次-2026-12-27)。

### LA03 2026-12-25

固定项目 · TEST-17 · CLI 补证。预期及实测一致，新增 C 后 A、B 列表旧游标失效，刷新显示三个候选，枚举不写选择。未接通固定任务范围、单会话执行或重选 C，正式验收受阻。

[同轮构建、环境、样本、命令及失败复验](BND-01-VERIFICATION.md#la03-2026-12-25)。建样连接先创建两个项目，CLI 取第一页，另建第三个项目后再传原游标返回 success=false。新查询逐页对照官方三项。真实 Provider 无选择写入及会话读取请求，不能据此判断后续任务的实际处理范围。

#### LA03 无人值守复验

2026-12-25，自审发现公共选项 --non-interactive 被误判为外部来源。修正后以代码与测试树 65b63017026136720900a9608e549dd146d7de42 沿用本轮环境、样本与命令。实机 1 通过，附加该选项前后 JSON 首页与游标一致，三页对照、来源拒绝和漂移检查均通过。pnpm check:rust、pnpm build:rust 通过，pnpm run test:rust 139 通过、0 失败、2 忽略、6 个零测试目标。原验收缺口不变。

#### LA03 接口快照复核

2026-12-25，复核补齐[开发版接口说明](../../20-interfaces/INTERFACE.md#macaron-session-sync-调用边界)。代码与测试仍为 3b5f1b6，同环境同命令复验，官方隔离项目列表测试 1 通过，Rust 工作区 139 通过、0 失败、2 忽略、6 个零测试目标。未扩大候选枚举的验证范围，原缺口保留。

### LA03 主线整合 2026-12-25

固定项目 沿用上一轮样本与预期。在 a786a5f 合入 main e9592f3 的树 6d0a192e8194c86dc3c0a70625b034c60a0cf689 上复验。[共同环境、命令与结果](BND-01-VERIFICATION.md#la03-主线整合-2026-12-25)。新增项目使旧游标失效，重查候选未改变选择。 两条 CLI 路径独立验证，未验证配置落盘或后续任务执行，正式验收仍受阻。

#### LA03 PATH 执行位复验

2026-12-25，[PR 36 意见](https://github.com/thundax-lyp/macaron/pull/36#discussion_r5051938247)。沿用主线整合轮的隔离环境与断言，PATH 前置无执行位的同名普通文件，后置官方 0.180.0-alpha.5.1。cacb379 加回归样本后首页受限，实机测试 1 失败。项目列表按执行位过滤后，树 4ff58b5cd07cbecb8cadb303532cc2135f00f8c9 在 crates/ 复跑 cargo test -p macaron-cli --test projects -- --ignored，1 通过，三页与官方对照一致，旧游标仍拒绝。pnpm check:rust、pnpm build:rust 通过，pnpm run test:rust 145 通过、0 失败、2 忽略、6 个零测试目标。未覆盖执行位存在但 ACL 拒绝执行的情形。正式验收仍受阻。

#### LA03 启动权限复验

2026-12-25，复核。主线整合轮同环境，普通用户拥有 PATH 前置 codex 文件，后置官方 0.180.0-alpha.5.1。ba49c4d 加回归样本后 0644 通过，0645 在首页失败（实机用例 1 失败）。树 1d7a85c685647cc05f92e62e90548cef022940b7 保留原候选过滤，仅在创建进程返回 PermissionDenied 时继续查找。crates/ 下 cargo test -p macaron-cli --test projects -- --ignored 1 通过，两组分别核对三页、请求白名单及旧游标拒绝。改以前置可启动的 /usr/bin/true 模拟握手中断，两组均返回受限，未改用后置宿主。pnpm check:rust、pnpm build:rust 通过，pnpm run test:rust 145 通过、0 失败、2 忽略、6 个零测试目标。未单独验证扩展 ACL。原正式验收缺口保留。

### LA04 2026-12-25

项目选择 · TEST-17、TEST-24 · CLI 与 Core 补证。预期与实测一致，错根、多根、未知 ID 和项目混选均拒绝，未选项目不变。待接通采集、动态全部及多项目执行，正式验收受阻。

[同轮构建、样本与独立读回](BND-01-VERIFICATION.md#la04-2026-12-25)。绑定时传另一项目的根或同时传两根退出 1。Core 对已绑定 ID 复核成功，对 unknown 拒绝。backup 混传项目和线程退出 2，两项目参数退出 1。新配置单项目也未接通发布，不能由退出码推断备份范围已执行。

### LA04 复验 2026-12-25

项目选择 同前轮条件与缺口。[确认失效修复与复跑](ENT-03-VERIFICATION.md#la04-复验-2026-12-25)沿用前轮断言，缺目录、原位替换和混合范围均拒绝，两项目标记及仓库引用不变。

### LA04 候选恢复 2026-12-25

项目选择 同前轮条件与缺口。[复验构建与命令](ENT-03-VERIFICATION.md#la04-候选恢复-2026-12-25)覆盖 #41 组合。候选恢复重放、错根及混选均拒绝，身份和仓库引用无变化。

### LA05 2026-12-25

固定项目，基线 e60abf8，代码与测试树 743879b0616dda431d9d24bf508c3d0a79657e25。macOS 26.5.1 arm64，pnpm 12.15.0。官方 0.180.0-alpha.5.1 stdio 实验接口。独立临时 HOME、CODEX_HOME、Local 目标与两个同名合成项目，回环服务提供合成模型回答。

从 crates/ 运行 `LA03_CODEX=<应用内绝对路径> cargo test -p macaron-cli --test projects bind_local -- --ignored`，1 通过。每次创建新目录，setup 确认后从 project list 选择 A，project bind 确认并重读 setup，thread/start、thread/inject_items、turn/start 后执行 backup --project <sync-id> --dry-run --json。对照目标目录快照未变，未生成旧配置。成功后清理样本。`cargo test -p macaron-core --test capture` 8 通过。

官方 stdio 独立 thread/read 核对 A、B 的 ID、项目与各一轮历史。按 A 的 projectId 分查活动、归档，列表只命中 A。CLI 只计一轮，错误 syncId 退出 1。归档 A 后独立 thread/list 仍命中同一 ID，预览为活动 0、归档 1。 动态全部、重试与写入范围未验证。本层断言通过，正式验收受阻。工程结果及探索失败见[采集记录](BKP-02-VERIFICATION.md#la05-2026-12-25)。

### LA05 分页复验 2026-12-25

固定项目，沿用上轮 macOS 与隔离样本。f11efa1 加入 invalid_first_page_is_the_last_request，运行失败 1 项。保留首个异常页的有效后续游标，期望请求止于本页。修复后代码与测试树 fa10a5aa744a3a6c1c5dc55586e46bfc65b0bf81，在 crates/ 执行 `cargo test -p macaron-core --test capture` 9 通过。核对受控请求方法和总帧数，跨项目线程行停于首个 thread/list，含握手 7 帧降至 5 帧，未再请求下一页。按上轮命令复跑官方 bind_local 1 通过，A 活动和归档各一轮，目标快照不变。正式验收仍受阻，原缺口保留。

### LA16 2026-12-25

固定项目 未受信传输在握手前拒绝，撤权后无会话请求。项目选择 未知和 SSH 形式的未绑定选择均拒绝，附属线程在列表和已知 ID 补查时均被拦截，普通 Fork 仍独立采集。 选择界面提前提示、动态全部及多项目任务待验。

环境、命令、原反例和读回见[同轮验证](BKP-01-VERIFICATION.md#la16-2026-12-25)。仅覆盖 macOS 本机单项目保护，整项仍受阻。

### LA16 零命中复验 2026-12-25

固定项目、项目选择 零命中仅补查已授权 ID 元数据，附属及错误归属未读正文。

[同轮环境、命令和结果](BKP-01-VERIFICATION.md#la16-零命中复验-2026-12-25)。原轮未覆盖预置授权补查后的零计数反馈，本次补验该路径，其余缺口不变。

### LV01 macOS 2026-12-25

固定项目 只绑定 A，B 未进入结果，跨项目提交被拒。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。

<a id="evidence-sel-01-02"></a>

## SEL-01-02 固定项目集合

固定 A、B、B 命中两项，新增 C 后原固定答复只更新 B。见[本机项目批次](PRJ-02-VERIFICATION.md#macos-项目批次-2026-12-27)。

<a id="evidence-sel-01-03"></a>

## SEL-01-03 动态全部项目

全选含无归属共三项，新增 C 后刷新为四项。见[本机项目批次](PRJ-02-VERIFICATION.md#macos-项目批次-2026-12-27)。

<a id="evidence-sel-01-04"></a>

## SEL-01-04 拒绝范围扩大

范围变化后旧全选答复不写入，混入 all 或未知 ID 退出 1。见[macOS Local 项目批次与归档](PRJ-02-VERIFICATION.md#macos-项目批次-2026-12-27)。
