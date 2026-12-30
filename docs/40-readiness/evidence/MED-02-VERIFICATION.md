# MED-02 会话中的可用附件验收证据

[需求](../../10-requirements/REQUIREMENTS.md#7-业务需求与验收) · [验收分册](../READINESS-MEDIA.md#med-02) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| <a id="sample-med-02-01"></a>MED-02-01 | 内存归档及隔离模拟目标 | 受阻 | [公开接口复验](#5-2026-12-24-k07-历史判定整合复验) 领域测试 4 项通过 | 接入真实有效历史与宿主，重启后核对位置、来源、字节及上下文 |

## 2. 2026-12-24 K07

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | MED-02-01，TEST-12 领域补证，矩阵基线 dae6899 |
| 被测交付物 | dae6899d6bbbb92b7748e1a4dd3af83f6170623d 加未提交模块及测试，git hash-object 分别为 bc621470296e449440b0ce7836a8cbcd6f58cab6、17c05e778173de2d7e1c0ab675af013d91ea5ca2。按路径加载 |
| 环境 | Darwin arm64，rustc 1.99.1，Memory |
| 原生接入 | 未连接宿主，Target 由测试实现 |
| 隔离与样本 | 临时 CODEX_HOME，3 个来源共用轮次及条目 ID，倒序库存，正文之后的索引 2。独立内存暂存区与目标 |
| 独立对照 | 原图 2×1 PNG，已标记占位 1×1 PNG，预置有效轮次数依次为 2、1、2、3、3 |

### 执行与复跑

1. 从根目录进入 crates，执行 `export CODEX_HOME=$(mktemp -d)`。连续两次运行 `cargo test --locked -p macaron-core --test media_restore`，各 4 通过、0 失败、0 忽略。
2. 运行 `cargo clippy --locked -q -p macaron-core --test media_restore -- -D warnings`，退出 0。退出测试子 Shell 时用 rmdir 移除临时目录，内存随进程释放。根目录 `pnpm check:repo` 通过，12 通过、0 失败。
3. [测试样本](../../../crates/macaron-core/tests/domain/media/media_restore.rs) 每例重建库存和目标。重跑使用相同命令。

### 逐项结果

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| MED-02-01 有效历史 | 正向 | 排除撤回轮次，保留来源及 404 | 5 次重开，逐项位置、标记和解码字节相同 | 领域通过 | fork_revert_and_move_again |
| MED-02-01 归档 | 反向 | 失败前不注入 | 10 组异常均零注入，库存计数未变，错误无样本条目原文 | 领域通过 | archive_errors_never_inject_or_create_placeholders |
| MED-02-01 目标 | 反向 | 预检拒绝或暂存异常保留旧目标 | 2 次预检拒绝、5 次重开不符、1 次注入中断，旧目标均不变 | 领域通过 | preflight_and_reopen_protect_existing_destination |
| MED-02-01 回执 | 反向 | 发布未知不重放 | 1 次写入，返回 PublishUnknown，独立读取已发布内容匹配 | 领域通过 | uncertain_ack_is_not_replayed |

### 写入与恢复读回

每次注入先写独立暂存区，重新从暂存区取完整批次比对后才替换目标。测试从发布后的目标读取并解码。两次相同三轮输入均得到三轮，未追加重复轮次。未重启真实进程或宿主。

### 限制与复验

有效轮次清单、来源授权及归档缺失标记由调用方提供。未验证实际 Fork、Revert、设备迁移、RPC 转换能力、宿主原子发布或 Desktop 展示。模块注册后须改用公开入口复跑，其他 MED-02 场景未测。

## 3. 2026-12-24 K07 公开接口复验

### 版本与验证条件

MED-02-01，TEST-12。注册提交 `8c5e485`，整合 origin/main `98fb93a` 后被测提交 `e6f7048`。沿用[首轮](#2-2026-12-24-k07)环境、独立对照和隔离样本。测试改用 macaron_core::media_restore，主线变更只涉及部署面板及文档。

### 执行与复跑

临时 CODEX_HOME 下在 crates 执行 `cargo test --locked -p macaron-core --test media_restore`，注册后两次、整合后一次，各 4 通过。两版均在根目录执行 `pnpm check:rust`（含 Clippy）、`pnpm build:rust`、`pnpm test:rust`，均退出 0，工作区各 74 通过、0 失败、7 个零测试目标。注册后 `pnpm check:repo` 12 通过。临时目录已移除。

### 逐项结果与写入读回

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| MED-02-01 公开接口 | 正向 | 有效顺序、来源和图片一致 | 每轮 5 次暂存重开及发布后解码，原图与 404 均原位保留 | 领域通过 | [样本](../../../crates/macaron-core/tests/domain/media/media_restore.rs) |
| MED-02-01 异常保护 | 反向 | 注入前阻断，重开不符不发布 | 每轮 10 组归档失败零注入，8 组目标异常未替换旧值，未知回执仅写一次 | 领域通过 | 同一测试文件的 3 个反向用例 |

### 限制与复验

沿用首轮限制。仅模拟暂存区重开，正式验收受阻，待真实宿主提供安全写入和独立读回能力。

## 4. 2026-12-24 K07 身份模块整合复验

### 版本与验证条件

MED-02-01，TEST-12。被测提交 `7e32d28` 合入 origin/main `4510578` 的身份模块及依赖。沿用[公开接口复验](#3-2026-12-24-k07-公开接口复验)的环境、样本和独立对照，新增依赖未改变媒体接口。

### 执行与复跑

临时 CODEX_HOME 下在 crates 连续执行两次 `cargo test --locked -p macaron-core --test media_restore`，各 4 通过、0 失败。根目录 `pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust` 均退出 0，工作区 79 通过、0 失败、7 个零测试目标。临时目录已移除。

### 逐项结果与写入读回

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| MED-02-01 映射 | 正向 | 来源、位置、404 及图片字节一致 | 每轮 5 次独立重开和发布后解码均一致 | 领域通过 | [测试](../../../crates/macaron-core/tests/domain/media/media_restore.rs) |
| MED-02-01 拒绝与保护 | 反向 | 失败不污染旧目标 | 每轮 10 组归档异常零注入，8 组目标异常旧值不变，未知结果仅一次写入 | 领域通过 | 同文件异常用例 |

### 限制与复验

未接入真实身份及宿主，跨设备正式验收仍受阻。

## 5. 2026-12-24 K07 历史判定整合复验

### 版本与验证条件

MED-02-01，TEST-12。被测提交 `6d0040e` 合入 origin/main `aef0cbf` 的历史判定模块。沿用[公开接口复验](#3-2026-12-24-k07-公开接口复验)的环境、样本和独立对照，锁文件与主线一致，历史判定和媒体模块均已注册，未验证二者业务串联。

### 执行与复跑

临时 CODEX_HOME 下在 crates 连续执行两次 `cargo test --locked -p macaron-core --test media_restore`，各 4 通过、0 失败。根目录 `pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust` 均退出 0，工作区 86 通过、0 失败、7 个零测试目标。临时目录已移除。

### 逐项结果与写入读回

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| MED-02-01 映射 | 正向 | 来源、位置、404 及图片字节一致 | 每轮 5 次独立重开和发布后解码均一致 | 领域通过 | [测试](../../../crates/macaron-core/tests/domain/media/media_restore.rs) |
| MED-02-01 拒绝与保护 | 反向 | 失败不污染旧目标 | 每轮 10 组归档异常零注入，8 组目标异常旧值不变，未知结果仅一次写入 | 领域通过 | 同文件异常用例 |

### 限制与复验

未接入真实身份及宿主，跨设备正式验收仍受阻。
