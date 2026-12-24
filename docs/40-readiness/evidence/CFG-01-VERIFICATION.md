# CFG-01 已验证的存储配置验收证据

[需求](../../10-requirements/REQUIREMENTS.md#cfg-配置与凭证) · [验收矩阵](../ACCEPTANCE-MATRIX.md#cfg-01) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

| 场景编号 | 适用条件 | 本层验证 | 正式验收 | 判定依据 | 剩余缺口与下一步 |
|---|---|---|---|---|---|
| CFG-01-02 | Core 内存存储 | 通过 | 受阻 | [F05 实测](#逐项实测) | 补真实后端、空目标确认、解锁加入、拒绝降级与零上传验证 |

## 2. 2026-12-24 F05

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | CFG-01-02，TEST-01，RPC 产品流程的补证，按 d098851 矩阵归档 |
| 被测交付物 | [a5ca9af098d06c6cd7860fc88d177e3ef95439dd](https://github.com/thundax-lyp/macaron/blob/a5ca9af098d06c6cd7860fc88d177e3ef95439dd/crates/macaron-core/tests/storage.rs)，本轮实测，提交前对应代码，见 [PR #11](https://github.com/thundax-lyp/macaron/pull/11) |
| 环境与接入 | Darwin arm64，Cargo 1.99.1，pnpm 12.15.0。无原生连接 |
| 隔离与样本 | 临时 CODEX_HOME，每次新建 Memory。空实例及 encrypted、unknown 各一个单键样本，另用 next 和独立 Archive 修订 |
| 独立对照 | 预置 protected 字节、对象数 1、无 head。两个写者先读同一版本，按固定顺序提交 |

### 执行与复跑

在 crates/ 连跑两次 `cargo test --locked -p macaron-core --test storage`，每次 3 通过、0 失败、0 忽略。根目录 `pnpm check:repo` 12/12、`pnpm run ci` 均退出 0。测试结束释放内存并移除临时目录。复跑从新实例开始。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 本层判定 | 证据定位 |
|---|---|---|---|---|---|
| CFG-01-02 空探测与去重 | 正向 | 空与非空可区分 | 空实例 0 对象、head 缺失。两类非空均返回 false，未知目标缺标记，重复写后仍各 1 对象 | 通过 | cfg_01_02_probe |
| CFG-01-02 权限及覆盖 | 反向 | 失败不能解释为空 | 读拒绝为 Denied，拒写为 Denied，条件能力缺失为 Unsupported，异内容 Conflict。head 仍缺失，原字节不变 | 通过 | cfg_01_02_probe |
| CFG-01-02 条件更新 | 正反向 | 仅一方成功 | 悬空目标 Missing。建引用后首写成功，旧版本和重复创建均 Conflict，读回 v2 指向 next | 通过 | competing_snapshots_and_lost_receipt |
| CFG-01-02 回执丢失 | 反向 | 冻结原操作 | 修改后注入 Unknown，第二次调用未进入写闭包。旧 Storage 发布也返回未知，异内容被拒绝 | 通过 | legacy_revision_uses_immutable_object 及竞争用例 |

### 写入与恢复读回

head 返回未知后经 read_ref 读回 v3，get 分别读回 protected 和 next。旧接口和对象接口均读回 [1]。同进程核对，无重启或跨进程去重证据。

### 限制与复验

仅覆盖Core 内存存储。补真实后端、空目标确认、解锁加入、拒绝降级与零上传验证。其余子场景未在本轮验证。
