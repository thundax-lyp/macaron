# RST-04 正式 Local 快照恢复与重启续聊

[需求](../../10-requirements/REQUIREMENTS.md#req-rst-04) · [验收矩阵](../ACCEPTANCE-MATRIX.md#rst-04) · [逐项状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

以下均为 [Mac 开发轮次](#2-2026-12-26-mac-开发轮次)的局部证据。正式验收受阻。对 Linux、Windows 和九个来源目标组合尚无此版本的结论。

| 场景编号 | 条件 | 验收状态 | 本轮判定依据 | 剩余缺口 |
|---|---|---|---|---|
| BKP-01-01 | 正式明文 Local | 受阻 | 复制后断源重开 | 完整项目枚举和跨端 |
| SEC-03-02、SEC-03-04 | CLI | 受阻 | 默认遮盖、原文风险及失效确认 | 其他发布入口 |
| RST-01-01 | CLI 补证 | 受阻 | 固定旧版预览、未发布拒绝 | RPC 和更大范围 |
| BND-03-01、BND-03-02 | 单根 | 受阻 | 真实 cwd、缺目录和链接 | 跨端映射、工具落点 |
| RST-04-01、RST-04-04 | 独立宿主 | 受阻 | 重启后显式续聊，丢应答冻结 | Desktop 与其他故障点 |
| RST-02-02、RST-03-03 | 单线程 | 受阻 | 复用 ID，未重放 | 多线程增量、并发续写及关联补偿 |

## 2. 2026-12-26 Mac 开发轮次

### 版本与验证条件

- 基线 d858d52cd8c74834e0f3687a81af74b3b9de9132 加本轮 Rust 改动，debug macaron SHA-256 为 370d7e3971bd1ba8f71bf5dce936b0e4be1f0915bf5f8ec18d9847ba21f01ac6。
- macOS 26.5.1 ARM64，Rust 1.99.1，Node 24.19.0，pnpm 12.15.0，Codex CLI 0.180.0 独立 stdio App Server，实验接口，模型为仅回环的合成响应器。
- [真实入口用例](../../../crates/macaron-cli/tests/projects/restore.rs)从空白私有目录建立来源、目标和两个断连目标。每方独立 HOME、CODEX_HOME、项目和仓库，正式 setup、project bind。仅复制 Local 仓库，逐文件比较字节，关闭来源、改名隔离整个来源目录。没有复制身份、配置或日志。

### 执行与复跑

在 crates 目录运行以下命令。每次重新建立临时样本，用例结束后移除目录。覆盖 TEST-02、TEST-07、TEST-08、TEST-10～13、TEST-34 的局部断言。

```sh
LA03_CODEX=/Volumes/storage/utm-data/setup/macaron-ci/bin/codex cargo test -p macaron-cli --test projects offline::restore -- --ignored
```

### 逐项实测

| 场景 | 操作及预期 | 实际结果 |
|---|---|---|
| BKP-01-01、SEC-03-02 | 默认保存两轮干净问答，添加合成风险值后默认遮盖，再确认发布原文 | 三次正式发布。首版 originalVerified 为真，遮盖版为假且禁止恢复。副本独立阅读首版 2 轮和末版 4 轮，末版保留合成风险值。风险版暂停注入 |
| SEC-03-04 | 已有遮盖版，原文不确认、非交互、取消后重用、改内容、替换目标，预期不发布 | CLI 均退出 1，原仓库逐文件字节不变，替换目录仍空。重新确认后产生新快照 |
| RST-01-01 | 查不存在的快照，移除完成记录但保留引用，选旧版 dry-run | 前两项退出 1。预览退出 0，无目标意图，回环无请求。未授权读回退出 1，单独授权和撤权均核对实际读取，撤权后旧授权答复无效 |
| BND-03-01、BND-03-02 | 单根 nested 子目录，移除目录、改成根外链接、重建后沿用旧确认 | 反例退出 1，未创建恢复意图。新确认后独立 thread/read 返回目标项目 ID 和 nested 的绝对路径 |
| RST-04-01、RST-02-02 | 再次恢复选定版本并重启，手动续聊前后核对原生轮次 | 两次同一新 ID，与来源不同。thread/read 为 0 轮，thread/resume 后仅测试发起 turn/start。回环按顺序核对用户、助手、用户、助手、新用户共 5 个匹配项。原生读回 1 轮，旧历史在 Macaron。独立包 --source 另建不同目标 |
| RST-04-04、RST-03-03 | 在真实 thread/start 和 thread/inject_items 成功应答送达 Provider 前分别断开 | 两次都观察到应答，均返回 frozen，重跑未调用连接工厂。独立副本内容不变 |

### 调试记录与限制

早期在新建后、注入前直接读取空线程导致冻结，改为校验创建回执并在注入后独立重连。测试首次 resume 更换模型提供方返回 -32600，改为在隔离目标启动前配置一致的回环提供方。首次编译修正测试模块路径和切片借用，Clippy 修正固定分组及多余单元表达式。仓库回归先后发现发布前夹具残留新完成记录、帮助断言仍要求 restore 仅解析。已分别校正夹具和产品帮助测试，保留丢引用拒绝断言。

本轮未验证正式加入已有仓库的配置接口、Desktop 列表及打开、真实模型、其他平台、加密、媒体及工具恢复、历史原生重建或同步基线。独立目标配置使用只读副本，可信交接依赖用户核对来源，不提供发布者签名。

### 最终检查

- 根目录执行 `pnpm install --frozen-lockfile`，设置 MACARON_HEADLESS_SHELL 为本机 Google Chrome 可执行文件。修正后 `pnpm check:repo`、`pnpm run ci` 退出 0。Rust 按结果行含子进程共 217 通过、0 失败、9 默认忽略。App Server 库、CLI 主程序及三个文档测试目标共 5 个零测试。TypeScript App 9、Web 17、启动器 6 全部通过，含 Chromium。
- 上述单项补测 1 通过。另在 crates 目录设置同一 LA03_CODEX 和指向 target/debug/macaron 的绝对路径 LA12_CLI。执行 `cargo test -p macaron-cli --test projects -- --include-ignored --skip publication::reopen --test-threads=1`，主进程 7 通过，包含本轮用例。reopen 由两个父用例分别启动，各 1 通过。执行 `cargo test -p macaron-app-server --test local official -- --ignored`，1 通过。owned_service 由生命周期用例驱动。补测与 CI 存在重复，未相加。
- Git 新增行按生产 983、测试 466 统计，含源码内 28 行测试。未计文档和删除行。未改 setup、依赖锁和比较密钥定位。
