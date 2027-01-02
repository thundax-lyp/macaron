# PRJ-04 本机组织偏好验证证据

[需求](../../10-requirements/REQ-PROJECT.md#req-prj-04) · [分册](../READINESS-PROJECT.md#prj-04) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-prj-04-01"></a>

## PRJ-04-01 同步置顶

### S06 本机配置与过期写入保护

TEST-25 补证。基线 `59d8235` 的 S06 工作区，Darwin arm64。用[配置夹具](../../../crates/macaron-runtime/tests/integration/config.rs)创建独立的临时目录和本机身份。在 crates 下执行 `cargo test --locked -p macaron-core -p macaron-runtime --test integration --test domain -- active_target config::preferences`。配置集成测试命中 2 项，均通过。Core 另有 2 项会话目标测试通过，Runtime domain 目标未命中用例。

- [independent_switches](../../../crates/macaron-runtime/tests/integration/config/preferences.rs) 核对默认均关闭、四个项目保存四种组合、重开后省参读回与原值一致。过期句柄尝试修改置顶时返回 Conflict，重新读取仍为双开。
- disabling_and_reopening_preserves_the_other_field 依次从双开变为关闭置顶、双关、仅开置顶。每次重开只改变指定字段。旧句柄即使写入与其缓存相同的值也返回 Conflict。

仅核对 Settings 本机配置。旧 B07 以合成值调用 Preferences::plan 的结果不再作为当前双端决策证据。未验证正式 RPC 省参、宿主重启、双端比较、删除保护与写回。

<a id="evidence-prj-04-02"></a>

## PRJ-04-02 同步分组

分组开关独立保存和读回，见[本机配置](#evidence-prj-04-01)。未验证范围外成员保留和对端写回。

<a id="evidence-prj-04-03"></a>

## PRJ-04-03 保持关闭项

关闭项读回 false，另一项保持原值，见[本机配置](#evidence-prj-04-01)。未验证关闭期间的双端原值及基线保持。
