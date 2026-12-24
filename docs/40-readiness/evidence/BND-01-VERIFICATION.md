# BND-01 已确认的项目关联验收证据

[需求](../../10-requirements/REQUIREMENTS.md#7-业务需求与验收) · [验收矩阵](../ACCEPTANCE-MATRIX.md#bnd-01) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| BND-01-01 | macOS Local | 受阻 | [Core 补证](#5-2026-12-24-b07-附件恢复整合)同名候选仅按策略推荐，确认后按项目与来源隔离根映射 | 补 RPC 首次恢复、目录授权、失联挂载和三克隆改名复跑 |

## 2. 2026-12-24 B07 Core

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | BND-01-01，TEST-04，Core 补证，RPC 主测未接入 |
| 被测交付物 | `3f59f215f07ca29962d6c66eb0360c165943c58c`，基于 `4510578` 的需求与矩阵 |
| 环境 | macOS 26.5.1 arm64，rustc 1.99.1，pnpm 12.15.0 |
| 隔离与对照 | 临时 CODEX_HOME，每例新建 UUID 目录和 Local 设备。按[合成用例](../../../crates/macaron-core/tests/binding.rs)固定输入与期望，重新打开 Device 与 Settings 读回 |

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
