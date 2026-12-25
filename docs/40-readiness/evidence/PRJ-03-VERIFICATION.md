# PRJ-03 唯一的会话归属验收证据

[需求](../../10-requirements/REQUIREMENTS.md#req-prj-03) · [验收矩阵](../ACCEPTANCE-MATRIX.md#prj-03) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| PRJ-03-02 | macOS Local 预览 | 受阻 | [LA05](#2-2026-12-25-la05) 线程移出时停止后续正文请求，未推断删除 | 无移动协调、基线保留或双端重试 |

## 2. 2026-12-25 LA05

PRJ-03-02，基线 e60abf8，代码与测试树 743879b0616dda431d9d24bf508c3d0a79657e25。macOS 26.5.1 arm64，pnpm 12.15.0。官方 0.180.0-alpha.5.1 stdio 实验接口。独立临时 HOME、CODEX_HOME、Local 目标与两个同名合成项目，回环服务提供合成模型回答。

从 crates/ 运行 `LA03_CODEX=<应用内绝对路径> cargo test -p macaron-cli --test projects bind_local -- --ignored`，1 通过。每次创建新目录，setup 确认后从 project list 选择 A，project bind 确认并重读 setup，thread/start、thread/inject_items、turn/start 后执行 backup --project <sync-id> --dry-run --json。对照目标目录快照未变，未生成旧配置。成功后清理样本。`cargo test -p macaron-core --test capture` 8 通过。

TEST-24 子集。受控 Provider 在初读、轮次页、两次条目页及完整读之前分别把归属改为 B，五组均返回 WrongIdentity，逐组核对请求数止于元数据。第二次列表缺失返回 Changed。撤销授权后没有轮次请求。仅测预览，不生成删除计划，未在官方宿主执行跨项目移动。 无移动协调、基线保留或双端重试。本层断言通过，正式验收受阻。工程结果及探索失败见[采集记录](BKP-02-VERIFICATION.md#15-2026-12-25-la05)。
