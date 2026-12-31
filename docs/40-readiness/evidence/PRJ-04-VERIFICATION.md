# PRJ-04 本机组织偏好验证证据

[需求](../../10-requirements/REQ-PROJECT.md#req-prj-04) · [分册](../READINESS-PROJECT.md#prj-04) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-prj-04-01"></a>

## PRJ-04-01 同步置顶

相关对照见[Core 绑定与偏好，未验原生写回](ENT-02-VERIFICATION.md#checks-project)。

### B07 Core 2026-12-24

#### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | 组织偏好，TEST-25，Core 补证，RPC 主测未接入 |
| 被测交付物 | `3f59f215f07ca29962d6c66eb0360c165943c58c`，基于 `4510578` 的需求与矩阵 |
| 环境 | macOS 26.5.1 arm64，rustc 1.99.1，pnpm 12.15.0 |
| 隔离与对照 | 临时 CODEX_HOME，每例新建 UUID 目录和 Local 设备。按[合成用例](../../../crates/macaron-runtime/tests/integration/config/preferences.rs)固定输入与期望，重新打开 Device 与 Settings 读回 |

#### 执行与复跑

沿用[同批执行与复跑](BND-01-VERIFICATION.md#b07-core-2026-12-24)，其中 preferences_a 两例均重复通过，0 失败。

#### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| 组织偏好 独立开关 | 正 | 默认均关，四项目分别保存 00、01、10、11 | 重开省参逐项一致，启用项分别为 Restore、Publish，仅关闭分组后 11→10 | 通过 | independent_switches |
| 组织偏好 保护 | 反 | 禁用不清空，重启用时保留分歧 | 两项 Disabled→Conflict，双方值 (1,2)、(2,1) 和基线 (3,3) 不变，已读真/假与顺序 12/21 留在端内 | 通过 | reopening_recompares_without_erasing |
| 组织偏好 不完整 | 反 | 缺采集不表示删除，旧写不覆盖新值 | Incomplete，完整相等返回 Equal，旧写 Conflict | 通过 | 两个用例 |

#### 写入与恢复读回

四项目逐一保存后重开读取。旧句柄修改 d 失败后读回 11；重新关闭两项再打开仍按原基线比较。双端内容为只读合成输入，已读与最近顺序不进入接口。

#### 限制与复验

仅重开本机存储句柄。补 RPC 省参调用、服务重启和两端宿主展示及写回。未调用 CLI 或真实宿主，未执行正式验收。

### B07 改绑复验 2026-12-24

被测提交 `9823bcb3b8c1d76e2d2d64ffa4165a7f09a92a2e`。组织偏好 按[同批改绑复验](BND-01-VERIFICATION.md#b07-改绑复验-2026-12-24)执行。两例重复通过，四组合、禁用及重启用结果与[B07 Core](#b07-core-2026-12-24)一致。另在改绑后重开读回置顶开启，确认未覆盖并发保存的偏好。正式验收仍受阻。

### B07 风险复核整合 2026-12-24

被测提交 a3c8822de015bbe069b10b56a0bde804baffca72，主线新增风险复核，两模块自动注册，依赖锁及 B07 代码不变。按[同轮验证](BND-01-VERIFICATION.md#b07-风险复核整合-2026-12-24)复跑 组织偏好。两例重复通过，四组合独立读回、关闭和重启用决策与[B07 Core](#b07-core-2026-12-24)一致，改绑后保留置顶，宿主写回待验。

<a id="evidence-prj-04-02"></a>

## PRJ-04-02 同步分组

四种偏好组合重开后分开判定分组开关，未核对原生端写回。见[Core 绑定与偏好，未验原生写回](ENT-02-VERIFICATION.md#checks-project)。

<a id="evidence-prj-04-03"></a>

## PRJ-04-03 保持关闭项

关闭项读回 Disabled，未核对另一设备的结果。见[Core 绑定与偏好，未验原生写回](ENT-02-VERIFICATION.md#checks-project)。
