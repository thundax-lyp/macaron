# RST-05 恢复资格验证证据

<a id="evidence-rst-05-01"></a>

## RST-05-01 恢复资格

| 现行需求号 | 旧样本号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|---|
| [RST-05-01](../../10-requirements/REQ-RESTORE.md#rst-05-01) | — | macOS arm64，Local，CLI | 受阻 | [遮盖与关系不明](#eligibility) 两项通过 | 仅补遮盖版本对照，未覆盖所有混合快照和 Linux |

<a id="eligibility"></a>

### 2026-12-29 遮盖与关系不明

d969df8 未提交工作区，Rust 输入摘要 `1f0727af9094d9b0d838aba421fd109cdd4c6315a8083c3b5143536e9862d57a`，算法见 [REL-03-02](REL-03-VERIFICATION.md#legacy-refusal)。临时 CODEX_HOME、隔离项目和 Default、合成敏感标题与回环响应，官方宿主 0.180.0。

首次全量专项及调试版复跑均在[批次双序](../../../crates/macaron-cli/tests/project/batch_retry.rs)返回 `queryOnly`，旧断言要求 `relationshipUnknown`。核对 d969df8 与现行项目资格判断，当前成员没有可恢复原文，已先判仅供查询，不能靠另一快照的回执补足。修正测试预期并补核线程身份和未准备状态，保留确认项为空、目标线程和回执不变。未修改产品决策顺序。

运行 `pnpm test:extended scope::batch_retry::batch_representation_orders scope::movement::same_device_default_moved`。先原文后遮盖与反向发布均通过，续写后最新遮盖版本不触发原生写入。独立的[同机移动](../../../crates/macaron-cli/tests/project/movement.rs)仍明确返回 `relationshipUnknown`，通过。
