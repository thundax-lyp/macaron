# SEL-01 任务项目集合验收证据

[需求](../../10-requirements/REQUIREMENTS.md#req-sel-01) · [验收矩阵](../ACCEPTANCE-MATRIX.md#sel-01) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| SEL-01-02 | macOS CLI 本机候选 | 受阻 | [LA03](#2-2026-12-25-la03)及[主线整合](#3-2026-12-25-la03-主线整合) 新增 C 后 A、B 列表旧游标失效，刷新显示三个候选，枚举不写选择 | 未接通固定任务范围、单会话执行或重选 C |

## 2. 2026-12-25 LA03

[SEL-01-02](../ACCEPTANCE-MATRIX.md#sel-01-02) · TEST-17 · CLI 补证。预期及实测一致，新增 C 后 A、B 列表旧游标失效，刷新显示三个候选，枚举不写选择。未接通固定任务范围、单会话执行或重选 C，正式验收受阻。

[同轮构建、环境、样本、命令及失败复验](BND-01-VERIFICATION.md#9-2026-12-25-la03)。建样连接先创建两个项目，CLI 取第一页，另建第三个项目后再传原游标返回 success=false。新查询逐页对照官方三项。真实 Provider 无选择写入及会话读取请求，不能据此判断后续任务的实际处理范围。

### LA03 无人值守复验

2026-12-25，自审发现公共选项 --non-interactive 被误判为外部来源。修正后以代码与测试树 65b63017026136720900a9608e549dd146d7de42 沿用本轮环境、样本与命令。实机 1 通过，附加该选项前后 JSON 首页与游标一致，三页对照、来源拒绝和漂移检查均通过。pnpm check:rust、pnpm build:rust 通过，pnpm run test:rust 139 通过、0 失败、2 忽略、6 个零测试目标。原验收缺口不变。

### LA03 接口快照复核

2026-12-25，独审第 1 轮补齐[开发版接口说明](../../20-interfaces/INTERFACE.md#session-sync-调用边界)。代码与测试仍为 3b5f1b6，同环境同命令复验，官方隔离项目列表测试 1 通过，Rust 工作区 139 通过、0 失败、2 忽略、6 个零测试目标。未扩大候选枚举的验证范围，原缺口保留。

## 3. 2026-12-25 LA03 主线整合

SEL-01-02 沿用上一轮样本与预期。在 a786a5f 合入 main e9592f3 的树 6d0a192e8194c86dc3c0a70625b034c60a0cf689 上复验。[共同环境、命令与结果](BND-01-VERIFICATION.md#10-2026-12-25-la03-主线整合)。新增项目使旧游标失效，重查候选未改变选择。 两条 CLI 路径独立验证，未验证配置落盘或后续任务执行，正式验收仍受阻。

### LA03 PATH 执行位复验

2026-12-25，[PR 36 意见](https://github.com/thundax-lyp/macaron/pull/36#discussion_r5051938247)。沿用主线整合轮的隔离环境与断言，PATH 前置无执行位的同名普通文件，后置官方 0.180.0-alpha.5.1。cacb379 加回归样本后首页受限，实机测试 1 失败。项目列表按执行位过滤后，树 4ff58b5cd07cbecb8cadb303532cc2135f00f8c9 在 crates/ 复跑 cargo test -p macaron-cli --test projects -- --ignored，1 通过，三页与官方对照一致，旧游标仍拒绝。pnpm check:rust、pnpm build:rust 通过，pnpm run test:rust 145 通过、0 失败、2 忽略、6 个零测试目标。未覆盖执行位存在但 ACL 拒绝执行的情形。正式验收仍受阻。

### LA03 启动权限复验

2026-12-25，独审第 4 轮。主线整合轮同环境，普通用户拥有 PATH 前置 codex 文件，后置官方 0.180.0-alpha.5.1。ba49c4d 加回归样本后 0644 通过，0645 在首页失败（实机用例 1 失败）。树 1d7a85c685647cc05f92e62e90548cef022940b7 保留原候选过滤，仅在创建进程返回 PermissionDenied 时继续查找。crates/ 下 cargo test -p macaron-cli --test projects -- --ignored 1 通过，两组分别核对三页、请求白名单及旧游标拒绝。改以前置可启动的 /usr/bin/true 模拟握手中断，两组均返回受限，未改用后置宿主。pnpm check:rust、pnpm build:rust 通过，pnpm run test:rust 145 通过、0 失败、2 忽略、6 个零测试目标。未单独验证扩展 ACL。原正式验收缺口保留。
