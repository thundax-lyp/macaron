# MED 媒体与附件验收状态

[当前状态](CURRENT-READINESS.md#逐项需求状态) · [需求分册](../10-requirements/REQ-MEDIA.md) · [判定与范围](CURRENT-READINESS.md#判定口径) · [Windows 后续样本](../10-requirements/REQ-MEDIA.md#windows-用例)

[MED-01 备份中的关联资源](#med-01) · [MED-02 会话中的可用附件](#med-02)

正常和底线属于 MVP，异常补齐完整产品。点击需求号查看验收对照。开发状态与验证状态按[分项口径](CURRENT-READINESS.md#判定口径)分别更新。待补证表示缺少已对齐的分项证据。

## MED-01

**备份中的关联资源** · [MED-01](../10-requirements/REQ-MEDIA.md#req-med-01)

[设计依据](../30-designs/DESIGN.md#13-原生图片读写与恢复) · **补证重点**　核对真实附件位置与内容、备份时已丢失的原图和正文路径隔离。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="med-01-01"></a>[MED-01-01](../10-requirements/REQ-MEDIA.md#med-01-01) 保存关联资源 | 正常 | 已确认部分路径 | 已有实测 | Core | [资源位置与内容保存](../../crates/macaron-runtime/src/media/assets.rs) | [TEST-12](READINESS-RESTORE.md#test-12) | [保存关联资源](evidence/MED-01-VERIFICATION.md#evidence-med-01-01) | — |
| <a id="med-01-02"></a>[MED-01-02](../10-requirements/REQ-MEDIA.md#med-01-02) 标明原图缺失 | 异常 | 已确认部分路径 | 已有实测 | Core | [缺失标记与原图区分](../../crates/macaron-runtime/src/media/mod.rs) | [TEST-12](READINESS-RESTORE.md#test-12) | [标明原图缺失](evidence/MED-01-VERIFICATION.md#evidence-med-01-02) | — |
| <a id="med-01-03"></a>[MED-01-03](../10-requirements/REQ-MEDIA.md#med-01-03) 限制资源采集 | 底线 | 已确认部分路径 | 已有实测 | Core | [仅核实上传引用后采集](../../crates/macaron-runtime/src/backup/formal/uploads.rs) | [TEST-12](READINESS-RESTORE.md#test-12) | [正文和命令输出零读取，上传图为正对照](evidence/MED-01-VERIFICATION.md#evidence-med-01-03) | — |

## MED-02

**会话中的可用附件** · [MED-02](../10-requirements/REQ-MEDIA.md#req-med-02)

[设计依据](../30-designs/DESIGN.md#13-原生图片读写与恢复) · **补证重点**　在接收宿主逐轮核对附件，归档后损坏不能降级成原图缺失占位。

| 需求与结果 | 范围 | 开发状态 | 验证状态 | 主测 | 实现路径与边界 | 取证流程 | 证据 | 验收 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| <a id="med-02-01"></a>[MED-02-01](../10-requirements/REQ-MEDIA.md#med-02-01) 还原附件 | 正常 | 已确认部分路径 | 已有实测 | Codex | [依原位置转换并读回图像](../../crates/macaron-runtime/src/media/restore.rs) | [TEST-12](READINESS-RESTORE.md#test-12) | [还原附件](evidence/MED-02-VERIFICATION.md#evidence-med-02-01) | — |
| <a id="med-02-02"></a>[MED-02-02](../10-requirements/REQ-MEDIA.md#med-02-02) 防止伪造恢复 | 底线 | 已确认部分路径 | 已有实测 | Codex | [完整性不足时阻断上下文准备](../../crates/macaron-runtime/src/restore/chain.rs) | [TEST-35](READINESS-BACKUP.md#test-35) | [防止伪造恢复](evidence/MED-02-VERIFICATION.md#evidence-med-02-02) | — |

## 复测条件与适用需求

以下条件用于复测，按所列需求分别核对结果。

- 内嵌、外置及混合记录，包含用户上传、生成图片与重复引用 → [MED-01-01](READINESS-MEDIA.md#med-01-01) · TEST-12
- 工具结果、动态工具、Compacted 与 ReplaySource 引用 → [MED-01-01](READINESS-MEDIA.md#med-01-01)、[BKP-02-13](READINESS-BACKUP.md#bkp-02-13) · TEST-12
- 缺图、占位 PNG、错误摘要、越权共享引用或非法指针 → [MED-01-02](READINESS-MEDIA.md#med-01-02) · TEST-12、TEST-35
- 含图片的 Fork、Revert 及连续换机 → [MED-02-01](READINESS-MEDIA.md#med-02-01)、[MED-02-02](READINESS-MEDIA.md#med-02-02) · TEST-12
- 重启目标后真实续聊再同步 → [MED-02-01](READINESS-MEDIA.md#med-02-01) · TEST-12
- 外置、内嵌、重复引用和正文路径 → [MED-02-01](READINESS-MEDIA.md#med-02-01)、[MED-01-03](READINESS-MEDIA.md#med-01-03) · TEST-12
