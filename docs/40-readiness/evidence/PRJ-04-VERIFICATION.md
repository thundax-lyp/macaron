# PRJ-04 本机组织偏好验证证据

[需求](../../10-requirements/REQ-PROJECT.md#req-prj-04) · [分册](../READINESS-PROJECT.md#prj-04) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-prj-04-01"></a>

## PRJ-04-01 同步置顶

### TEST-25 正式同步开发验证

[需求断言](../../10-requirements/REQ-PROJECT.md#prj-04-01) · [执行代码](../../../crates/macaron-runtime/src/sync/execution/organization.rs) · [宿主专项](../../../crates/macaron/tests/sync/initial/organization.rs)

- 共同条件　2027-01-02，基线 `c0252edc30840f27ea4d9bde3ad095d7324a9538` 加本轮改动，Git `crates` 树 `06b20a6b1ea2b4dc37d31f02913d5cb69588846e`。macOS 26.5.1 arm64、Rust 1.99.1、Node 24.19.0、pnpm 12.15.0。LA03_CODEX 指向官方 0.180.0，实验 API、隔离 HOME 与 CODEX_HOME、合成轮次、回环模型和临时 Local 仓库。A、B 为同机独立设备身份，分别绑定和授权，A 的逻辑会话在 B 以交接目标读回。
- 复跑　crates 下执行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron --test projects -- initial::organization:: --ignored`，退出 0，4 通过、0 失败、241 过滤。每次 CLI 调用重新启动，独立 App Server 以 thread/read 核对实际 section。预验证发现重复获取仓库锁，终止该次合成同步后改为复用已持有的写锁。首次加入曾因偏好引用被当作设备而无恢复确认，修正发现路径后复跑通过。
- PRJ-04-01　预期仅开置顶时可双向写回，分组受保护。organization_roundtrip 将 A 置顶、B 放入 G，B 同步返回 organizationConflict，双方和已有字段引用不变。手动移出 G 后 B 读回 Pinned，B 取消置顶后 A 读回空。organization_rpc 用 Access::Sync 只传 includePins，确认发布时省参，读回 true、false。重连只传 includeGroups，读回双开。SyncPreview 无权关置顶，随后 CLI 仍读回开启且字段写入 0。B 首次加入仅开置顶，独立读回 Pinned。
- 失败保护　organization_partial 让两条已交接会话同时接收置顶，第二次移动在传输层拒绝。返回失败，两个成员的 pins 分别为 verified 和 notApplied，groups 均为 unchanged。另开宿主读回第一条置顶、第二条未置顶，仓库文件与本机共同基线未变。恢复接口后重试只移动一条，两条均读回置顶。
- 结论　上述三项按各自断言在 macOS 开发层通过。Codex 0.180.0 内置 Pinned 与普通组占用同一 section，不能同时表达两个值。未覆盖宿主并发改组窗口、跨进程中断、多设备同时分歧、Linux 同版复验或双机验收。Linux 预期同一断言，正式验收未判定。

### 工程检查

根目录执行 `pnpm check:repo`、`pnpm run check:rust`、`pnpm run build:rust`、`RUST_TEST_THREADS=1 pnpm run test:rust`。格式、编译、Clippy 和默认回归通过，按各目标末次汇总计 361 通过、0 失败、258 忽略，另有提交前专项 1 通过。macaron 主程序、macaron_web_server 库单测及六个 Doc-tests 目标均为零测试。无 TS 改动。

### S06 本机配置与过期写入保护

TEST-25 补证。基线 `59d8235` 的 S06 工作区，Darwin arm64。用[配置夹具](../../../crates/macaron-runtime/tests/integration/config.rs)创建独立的临时目录和本机身份。在 crates 下执行 `cargo test --locked -p macaron-core -p macaron-runtime --test integration --test domain -- active_target config::preferences`。配置集成测试命中 2 项，均通过。Core 另有 2 项会话目标测试通过，Runtime domain 目标未命中用例。

- [independent_switches](../../../crates/macaron-runtime/tests/integration/config/preferences.rs) 核对默认均关闭、四个项目保存四种组合、重开后省参读回与原值一致。过期句柄尝试修改置顶时返回 Conflict，重新读取仍为双开。
- disabling_and_reopening_preserves_the_other_field 依次从双开变为关闭置顶、双关、仅开置顶。每次重开只改变指定字段。旧句柄即使写入与其缓存相同的值也返回 Conflict。

仅核对 Settings 本机配置。旧 B07 以合成值调用 Preferences::plan 的结果不再作为当前双端决策证据。未验证正式 RPC 省参、宿主重启、双端比较、删除保护与写回。

<a id="evidence-prj-04-02"></a>

## PRJ-04-02 同步分组

[需求断言](../../10-requirements/REQ-PROJECT.md#prj-04-02) · [共同条件和命令](#evidence-prj-04-01)

TEST-25 的 organization_roundtrip 仅开分组。预期置顶及未选项目成员不变。A 在 G、B 置顶时 B 返回 organizationConflict，引用未变。手动取消置顶后 B 接收 G，B 改为 H 后 A 读回 H。两端置顶引用与切换前逐字节相同。双开时从 J 切换到 Pinned，再反向切到 G，两端一致。双改 X、Y 时 B 明确冲突并保留两端原值和引用。B 另一个项目的未选会话始终留在 G。

<a id="evidence-prj-04-03"></a>

## PRJ-04-03 保持关闭项

[需求断言](../../10-requirements/REQ-PROJECT.md#prj-04-03) · [共同条件和命令](#evidence-prj-04-01)

TEST-25 预期关闭项不比较、不清空、不推进字段基线。organization_roundtrip 默认双关时 A 保持 Pinned，B 保持 G，无组织结果和字段引用。仅开置顶后两设备共 2 条引用，改为仅开分组后共 4 条。显式双关重新启动，A 从 H 改为 J，B 保持 H，双向同步均无组织结果，全部引用字节不变。重新开启分组后双方读回 J。双开收敛后复跑字段写入 0。单开时的互斥冲突见前两项。

organization_join_isolated 在 A 发布分组、B 加入后移走 A 的偏好值对象。C 未授权 A、B，显式双关后加入同一仓库，仅发布自己的项目。首次同步成功、无组织结果，共同版本核实，已有仓库文件字节不变，缺失值未补写。
