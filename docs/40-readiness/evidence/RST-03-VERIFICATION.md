# RST-03 正式 Local 单项中断续办

[场景矩阵](../ACCEPTANCE-MATRIX.md) · [当前状态](../CURRENT-READINESS.md#逐项需求状态) · [前置回归](RST-04-VERIFICATION.md#6-2026-12-26-pr-62-返修复验)

## 1. 当前结论

[第 2 轮](#2-2026-12-26-mac-开发验证)为 macOS CLI 开发证据。正式验收受阻。三端预期相同，Linux、Windows 和正式九组合本轮未执行。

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
