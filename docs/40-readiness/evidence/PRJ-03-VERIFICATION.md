# PRJ-03 唯一的会话归属验收证据

[需求](../../10-requirements/REQUIREMENTS.md#req-prj-03) · [验收分册](../READINESS-PROJECT.md#prj-03) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

[LV01 本轮实测](#lv01-macos-2026-12-25)，双平台验收受阻。

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| <a id="sample-prj-03-02"></a>PRJ-03-02 | macOS Local 预览 | 受阻 | [分页复验](#3-2026-12-25-la05-分页复验)，[LA05](#2-2026-12-25-la05) 线程移出时停止后续正文请求，未推断删除 | 无移动协调、基线保留或双端重试 |

## 2. 2026-12-25 LA05

PRJ-03-02，基线 e60abf8，代码与测试树 743879b0616dda431d9d24bf508c3d0a79657e25。macOS 26.5.1 arm64，pnpm 12.15.0。官方 0.180.0-alpha.5.1 stdio 实验接口。独立临时 HOME、CODEX_HOME、Local 目标与两个同名合成项目，回环服务提供合成模型回答。

从 crates/ 运行 `LA03_CODEX=<应用内绝对路径> cargo test -p macaron-cli --test projects bind_local -- --ignored`，1 通过。每次创建新目录，setup 确认后从 project list 选择 A，project bind 确认并重读 setup，thread/start、thread/inject_items、turn/start 后执行 backup --project <sync-id> --dry-run --json。对照目标目录快照未变，未生成旧配置。成功后清理样本。`cargo test -p macaron-core --test capture` 8 通过。

TEST-24 子集。受控 Provider 在初读、轮次页、两次条目页及完整读之前分别把归属改为 B，五组均返回 WrongIdentity，逐组核对请求数止于元数据。第二次列表缺失返回 Changed。撤销授权后没有轮次请求。仅测预览，不生成删除计划，未在官方宿主执行跨项目移动。 无移动协调、基线保留或双端重试。本层断言通过，正式验收受阻。工程结果及探索失败见[采集记录](BKP-02-VERIFICATION.md#15-2026-12-25-la05)。

## 3. 2026-12-25 LA05 分页复验

PRJ-03-02，沿用上轮 macOS 与隔离样本。f11efa1 加入 invalid_first_page_is_the_last_request，运行失败 1 项。保留首个异常页的有效后续游标，期望请求止于本页。修复后代码与测试树 fa10a5aa744a3a6c1c5dc55586e46bfc65b0bf81，在 crates/ 执行 `cargo test -p macaron-core --test capture` 9 通过。核对受控请求方法和总帧数，异轮条目停于首个 thread/items/list，含握手 18 帧降至 15 帧，未再请求下一页。按上轮命令复跑官方 bind_local 1 通过，A 活动和归档各一轮，目标快照不变。正式验收仍受阻，原缺口保留。

## LV01 macOS 2026-12-25

PRJ-03-02 Core 移动或撤权停止后续正文请求，断源移走根后两版仍在。未模拟真实跨项目迁移后的删除传播。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。
