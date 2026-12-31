# REL-01 操作完成结论验证证据

[需求](../../10-requirements/REQ-RELIABILITY.md#req-rel-01) · [分册](../READINESS-RELIABILITY.md#rel-01) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-rel-01-01"></a>

## REL-01-01 核实实际完成

相关对照见[双平台文本目标 ID 重开](RST-04-VERIFICATION.md#local-双向迁移与真实模型续聊-2026-12-28)。

### 原生候选包 2026-12-25

操作结果 / TEST-15、TEST-16、TEST-22 的 Backup 补证。沿用[原生候选包环境与命令](ENT-01-VERIFICATION.md#原生候选包-2026-12-25)的同一轮四项官方宿主测试及独立读回，不重复计数。

bind_local 在正式配置后仅答 mask。另起进程从 Local 引用重开两版，对照 snapshotId、manifest、遮盖状态与会话内容，旧新旧顺序一致。无变化重试退出 0，changed=false，快照 ID 沿用，发布批次日志与所有目标文件逐字节相同。模拟回执丢失后凭原确认核对原引用，未重复发布。

加入不支持的本地图片后两项中一项成功、一项有原因，退出 1，published=true，成功项与返回快照一致。截断末次回执后断源核实原发布，保留部分失败。两项均跳过时文本和 JSON 均退出 1，逐项有原因，无有效快照 ID，published=false，目标与批次日志不变。限 CLI 与 Core 读回，不替代 RPC 主测及其他操作。

### 许可提示复验 2026-12-25

操作结果。[同版解包和命令](ENT-01-VERIFICATION.md#许可提示复验-2026-12-25)四项及独立子进程通过。按[上一轮](#原生候选包-2026-12-25)再次核对两版真实引用与批次，部分成功与全跳过均退出 1，全跳过和无变化重试未新增发布。许可提示调整不改变发布结论，仍缺 RPC 主测和其他操作。

### Local RPC v1 2026-12-25

操作结果 / TEST-15、TEST-16、TEST-22。取消与全部跳过不发布，部分完成可查回执，丢失响应后只查批次。 [同轮构建、复跑、失败与独立读回](BKP-01-VERIFICATION.md#local-rpc-v1-2026-12-25)，见[逐项断言](BKP-01-VERIFICATION.md#rpc-逐项断言)中的 操作结果。仅限 macOS 明文单项目，整项仍缺恢复、同步、删除和 Linux 官方宿主。

### RPC 许可隔离 2026-12-25

操作结果。按[许可隔离复验](BKP-01-VERIFICATION.md#rpc-许可隔离-2026-12-25)重跑本机数据会话，覆盖[本场景原断言](BKP-01-VERIFICATION.md#rpc-逐项断言)。macOS 正式 Local 子集通过，沿用前轮范围限制。

### 续页范围复验 2026-12-25

操作结果。[续页范围复验](QRY-03-VERIFICATION.md#续页范围复验-2026-12-25)同轮重跑本场景，含[原断言](BKP-01-VERIFICATION.md#rpc-逐项断言)及[许可隔离](BKP-01-VERIFICATION.md#rpc-许可隔离-2026-12-25)。同机子集通过，整项范围与缺口不变。

### LV01 macOS 2026-12-25

操作结果 RPC 取消未发布，部分跳过 1 项的批次与回执一致，全跳过 2 项无快照。两版逐项核对 CLI。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。

<a id="evidence-rel-01-02"></a>

## REL-01-02 隔离部分失败

相关对照见[跨片段风险跳过、独立发布与部分退出](BKP-02-VERIFICATION.md#有效历史-2026-12-26)。

### LA08 Linux 列表整合 2026-12-25

操作结果，E 回传 eced720 实测。部分跳过 1 条、发布成功，全部跳过 2 条、不发布且存储不变，两次均退出 1。 本轮指定断言通过，Linux 官方宿主未验证，不能覆盖后续返修，正式验收受阻。

[历史轮次环境、命令、样本、计数和读回摘要](BKP-01-VERIFICATION.md#la08-linux-列表整合-2026-12-25)。

### LA08 双平台复验 2026-12-25

操作结果，6b22799，macOS 与 Linux 指定 CLI 子集通过。Linux 官方宿主、物理断网、跨设备迁移和原生续聊未验，正式验收受阻。

预期部分完成非零、全跳过不发布。两端分别构造一个和全部会话图片不可用，前者退出 1，skipped=1、published=true，后者退出 1，skipped=2、published=false，目标字节不变。过期确认拒绝，写入前失败后新确认可用。Linux 保存 a、跳过 b，独立核对快照 a2ff7bc3-3026-43f7-8274-e7589e96488f，清单 1142 字节。SHA-256 分别为清单 642e1a61b6aa7bfdd50046d142a8dd25d37cf2f3bd07bd715ffc50679dcc41c9、回执 99ffdb2eb256647b4da1c540be93ec056ef7ed160aeea2c59cc7261e3be7f4f8、索引 6d62807539ef1196ea243bbd7550f4798a07b94d87442d415cfebd938b707f6a、段 a245115954e0c6336d53ba8172c4c15bb4e89747f519b06bd741de8f8033b007。

[双平台输入、命令、计数与独立读回](REL-02-VERIFICATION.md#la08-双平台复验-2026-12-25)。

<a id="evidence-rel-01-03"></a>

## REL-01-03 判断未完成

见[跨片段风险跳过、独立发布与部分退出](BKP-02-VERIFICATION.md#有效历史-2026-12-26)。

<a id="evidence-rel-01-04"></a>

## REL-01-04 不用模型试写验证

[原生恢复与重试对照](RST-04-VERIFICATION.md#local-restore-isolation)核实恢复及重试零请求，其他任务待验。

<a id="evidence-rel-01-05"></a>

## REL-01-05 说明未完成项

见[项目恢复失败成员读回](MNT-02-VERIFICATION.md#mnt-02-02-project-20261230)。
