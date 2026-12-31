# RST-05 恢复资格验证证据

[需求](../../10-requirements/REQ-RESTORE.md#req-rst-05) · [分册](../READINESS-RESTORE.md#rst-05) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-rst-05-01"></a>

## RST-05-01 恢复资格

样本限于 macOS arm64，Local，CLI。仅补遮盖版本对照，未覆盖所有混合快照和 Linux。

<a id="eligibility"></a>

#### 2026-12-29 遮盖与关系不明

d969df8 未提交工作区，Rust 输入摘要 `1f0727af9094d9b0d838aba421fd109cdd4c6315a8083c3b5143536e9862d57a`，算法见 [实测](REL-03-VERIFICATION.md#legacy-refusal)。临时 CODEX_HOME、隔离项目和 Default、合成敏感标题与回环响应，官方宿主 0.180.0。

[批次双序](../../../crates/macaron-cli/tests/project/batch_retry.rs)返回 queryOnly。当前成员没有可恢复原文，另一快照的回执不能补足。确认项为空，目标线程和回执不变。

运行 `pnpm test:extended scope::batch_retry::batch_representation_orders scope::movement::same_device_default_moved`。先原文后遮盖与反向发布均通过，续写后最新遮盖版本不触发原生写入。独立的[同机移动](../../../crates/macaron-cli/tests/project/movement.rs)仍明确返回 `relationshipUnknown`，通过。

<a id="evidence-rst-05-02"></a>

## RST-05-02 防止已删版本复活

[Debug 条件](ENGINEERING-VERIFICATION.md#local-1231)下，[verified_deletion_and_uncertainty_stop_only_the_affected_member](../../../crates/macaron-core/src/restore/project.rs)直接向 blocked 传入 Some(true)、None、Some(false)，分别得到 deleted、deletionUnknown、无阻断，本机缺项另判 localMissing。正式调用固定传 Some(false)，未贯通有效删除覆盖、保护清理与后继判定。
