# RST-03 正式 Local 单项中断续办

[场景矩阵](../ACCEPTANCE-MATRIX.md) · [当前状态](../CURRENT-READINESS.md#逐项需求状态) · [前置回归](RST-04-VERIFICATION.md#6-2026-12-26-pr-62-返修复验)

## 1. 当前结论

[第 2 轮](#2-2026-12-26-mac-开发验证)及[来源推进复验](#3-2026-12-26-来源推进复验)为 macOS CLI 开发证据。固定版本的重试以第 3 轮为准。正式验收受阻。三端预期相同，Linux、Windows 和正式九组合本轮未执行。

| 场景 | 已验证子集 | 缺口 |
|---|---|---|
| RST-03-01、RST-03-03 | 锁竞争、跨实例占用、用户新增、补关联 | 真实 Desktop 并发、资源与增量 |
| RST-04-02、RST-04-04 | 列表缺失、重复归属、分阶段断连 | 其他宿主、跨平台 |
| REL-02-02、REL-02-03 | 重启后单项复核、已完成跳过、保留续写 | M1 项目混合中断联验、版本增量 |

## 2. 2026-12-26 Mac 开发验证

### 版本与环境

基于 b36b5ef2d42afa3c660af4570a442672781f5a4c 的本轮工作区，debug macaron SHA-256 为 d223196b277e2e7cf702eabba12199bac2e5584948191a21d88e5fa81c714143。macOS 26.5.1 arm64，Codex 0.180.0，官方 App Server stdio experimentalApi。测试独立 HOME、CODEX_HOME、项目和 Local 仓库，合成两轮原文、回环模型、断源副本。仅经 RPC 检查原生状态。按 Git 增行计生产 282 行、测试 245 行（含 Core 内联 49 行）。

### 命令与读回

在 crates 目录运行以下命令。与 CI 的交集不重复汇总。

```sh
export LA03_CODEX=/Volumes/storage/utm-data/setup/macaron-ci/bin/codex
export LA12_CLI="$PWD/target/debug/macaron"
cargo test -p macaron-cli --test projects -- --include-ignored --skip publication::reopen --test-threads=1
cargo test -p macaron-app-server --test local official -- --ignored
cargo test -p macaron-cli --test storage_config -- --include-ignored --test-threads=1
```

projects 7 通过，另两次 reopen 子进程各 1 通过。local official 1 通过，storage_config 25 通过，均无失败。[真实入口测试](../../../crates/macaron-cli/tests/projects/restore.rs)的 restart 为一个用例，以下为内部断言，按 TEST-10～13、TEST-34 复核。

- 创建、注入、关联分别在发送前阻断及实际成功后丢响应，共六个隔离目标。创建和注入四组均冻结，重试工厂禁止重连，撤权后阅读失败，意图文件集合和字节不变。嵌套同项请求均未取得锁。断点是传输故障模拟，未模拟磁盘掉电。
- 两组关联中断独立查询分别为零条和一条，目标均无可见轮。另一实例 resume 持有写权时观察端显示 notLoaded，补关联被拒，文件与空关联不变。释放后补齐并阻断交接后重连，下一次 CLI 复用原 ID。丢成功响应组保留原关联 ID，两个样本均只增交接记录，反查唯一非归档 owner，列表未列出但按 ID 可读。再次执行文件及关联不变。另一线程添加同键后读回两个 owner，重试冻结。
- 复用已准备目标，重启续聊首轮回环请求中两轮历史各一份。用户新增后在线及重启重试均暂停，独立读回用户轮次一致。副本文件逐字节对照。按 #62 结构构造旧回执，匹配时复用且文件不变，错配时冻结。未运行旧版二进制升级。
- [Core 判定](../../../crates/macaron-core/src/backup/restore/recovery.rs)补充跨页多归属、载荷冲突、重复游标、活动与 interrupted 状态。独占仅按本轮官方宿主竞争结果判断，未证明任意外部进程的全局空闲。

### 工程检查

根目录设置 MACARON_HEADLESS_SHELL 指向本机 Google Chrome，运行 pnpm run ci 通过。Rust 按结果行含子进程 240 通过、0 失败、11 默认忽略。App Server 库、CLI 主程序和三个文档测试目标共 5 个零测试。TypeScript App 9、Web 17、启动器 6 通过，含隔离 Chromium。未单跑系统凭证 Chromium 用例。文证更新后另跑 pnpm check:repo。

## 3. 2026-12-26 来源推进复验

RST-03-03、RST-04-04、REL-02-02～03，TEST-13、TEST-34。环境、隔离、命令与第 2 轮一致。首轮只读自审未发现问题，独审指出持久化意图误含当前目录头。基于 8bf8f62308bc458b781f8e8906e16a201bceb41c 返修，debug macaron SHA-256 为 2cb8869a10f9b37db712ffb0e43712801831928152677db5d2e31ec904ef3dc1。跨次身份保留选定版本及完成证明、来源目录身份、目标绑定、宿主、工作目录和映射。本次确认与执行另核对实时目录头。

在 crates 目录沿用 LA03_CODEX，执行 `cargo test -p macaron-cli --test projects retry_pinned_version -- --ignored`。[新用例](../../../crates/macaron-cli/tests/projects/restore.rs)初次复现 1 失败，V2 发布后 V1 无确认项。修复后负例准备阶段两次和一次诊断均遇正式备份拒绝发布缺失成员，改用下述独立夹具，最终 1 通过。

- 两个独立宿主及 Local 库，来源正式发布 V1，目标注入成功并在发送关联前断开。来源增加一轮并发布 V2，旧确认退出 1，回执不变，按 ID 查关联为空。重新确认 V1 后仍为原 ID，只增交接记录。独立读取关联一条、唯一非归档 owner、来源库字节不变。重试传输层禁止创建和注入。
- 再追加用户轮发布 V3。已交接的 V1 在禁止接管和写关联的连接上复用，CLI 重试返回同一 ID，回执与关联未变。
- V4 正式加入第二条线程，随后通过官方 RPC 将第一条移出项目。CLI 拒绝据此推断删除，原确认不变。通过隔离 Local 适配器追加只含第二成员的合成目录版本，条件发布后独立读回清单及跳过数。旧确认和重新取确认均无法执行，目标零轮，关联及回执不变。该反例仅验证后续清单资格。项目归档且成员仍在由 Core 可见性测试覆盖，未做真实归档发布。

按第 2 轮命令补跑 projects 8 通过（另两次 reopen 各 1 通过）、local official 1 通过、storage_config 25 通过。根目录 pnpm run ci 通过，Rust 240 通过、0 失败、12 默认忽略、同上 5 个零测试目标，TypeScript 32 通过含 Chromium。文证更新后 pnpm check:repo 通过。相对主线共新增生产 289 行、测试 492 行。第 2 轮的三端、Desktop、混合中断和增量缺口保持。未迁移未发布的首轮候选 v2 试验回执，摘要不匹配时仍停写。#62 旧回执只读复核不变。
