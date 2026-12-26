# RST-04 正式 Local 快照恢复与重启续聊

[需求](../../10-requirements/REQUIREMENTS.md#req-rst-04) · [验收矩阵](../ACCEPTANCE-MATRIX.md#rst-04) · [逐项状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

以下均为 [Mac 开发轮次](#2-2026-12-26-mac-开发轮次)、[加入与切换复验](#4-2026-12-26-加入与切换复验)和[阅读权限复验](#3-2026-12-26-阅读权限复验)及[原始条目和旧版重放复验](#5-2026-12-26-原始条目和旧版重放复验)及[PR 62 返修复验](#6-2026-12-26-pr-62-返修复验)的局部证据。第 2 轮未覆盖项目许可越权和冻结撤权，两项以第 3 轮为准。正式验收受阻。对 Linux、Windows 和九个来源目标组合尚无此版本的结论。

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

## 3. 2026-12-26 阅读权限复验

### 版本与复跑

- 首次候选 428606c7a6c98a8dc6d23b6a2d0cddb9131b10bc 上补两项独审反例，再在同分支修复。基线仍为 d858d52。平台、隔离和正式入口沿用第 2 节，修复后 debug macaron SHA-256 为 59b26827a647b903523c90be0818d8d4e7b5deb34a390a03bfaeb77962015da0。
- 在 crates 配置第 2 节的 LA03_CODEX 和 LA12_CLI。运行 `cargo test -p macaron-cli --test projects -- offline::restore data_rpc::independent --ignored`。本轮在原样本增加内容与首版一致的显式原文，共四次成功发布。
- 初始反例 0/2 通过。CLI 查询原文错误退出 0，RPC Threads 错误返回成员。仅修正共享读取后 1/2 通过，创建响应丢失时复现无撤销问题。两处修复后 2/2 通过。增加相同内容不同策略和宿主目录离线后，一次并行运行 1/2 通过，另一项在原文发布前的配置写锁释放后首个 Snapshots 断言失败。未更改断言，串行全组通过，随后同命令并行连续三次各 2/2 通过，未定位该次波动原因。

### 逐项实测

| 场景及独审项 | 预期与实测 | 判定 |
|---|---|---|
| SEC-03-02、SEC-03-04、BKP-01-01，P1-01 | [CLI](../../../crates/macaron-cli/tests/projects/restore.rs) 先授权项目阅读，再单独发布风险原文。列表只见两份默认版本，已遮盖版仍可读，内容相同和有风险的显式原文均拒读。仅对指定原文另答 grant 后，指定仓库详情可读，普通查询仍拒绝。单独 revoke 后该详情拒读 | Mac 子集通过 |
| SEC-03-02，P1-01 | [独立数据 RPC](../../../crates/macaron-cli/tests/projects/data_rpc.rs) 已持有 Both 许可。断源后 Snapshots 仅两份默认版本，原文 Threads、Turns、Items 均拒绝，旧版仍可翻页，重新授权后仍拒绝原文。全文搜索尚未接通，无对应运行结论 | Mac 子集通过 |
| RST-03-03、RST-04-04、RST-02-02，P1-02 | [丢回执测试](../../../crates/macaron-cli/tests/projects/restore.rs) 同次确认恢复和阅读。创建、注入分别丢响应，两次冻结后读回成功。前者移走宿主目录后从 CLI 撤权，后者用禁止连接的工厂撤权。两次撤权后读取失败，恢复意图和已有创建记录逐字节不变，旧联合确认和恢复重试均不重连，仍冻结 | Mac 子集通过 |

根目录 pnpm check:repo、pnpm run ci 通过。按第 2 节同一口径 Rust 217 通过、0 失败、9 默认忽略、5 个零测试目标，TypeScript 32 通过（含 Chromium）。指定宿主串行补跑 projects 7/7，子进程 reopen 两次各 1/1，App Server official 1/1。新增生产 127 行、测试 122 行，按本轮 Git 增行统计。其余平台、配置方加入已有库、Desktop、关联补偿和正式验收缺口同第 2 节。

## 4. 2026-12-26 加入与切换复验

在 8faa11c69638d7e1565c5fc1485a3752f9cc133d 整合 main 2af560e57edd0b2dd946b7ae7d7c75efc37df124。环境、隔离、合成样本与宿主变量同第 2 节。debug macaron SHA-256 为 2631b7c66e6fb0de962655a18961848cf26801497a2d731fe1efcf82d3f444a3。

- RST-01-01、BND-03-01、SEC-03-04。在 crates 运行 `cargo test -p macaron-cli --test projects offline::restore -- --ignored`。新增用例首次 1 失败，加入已有库并绑定后，显式映射其他设备的版本仍被拒绝。修复后 1 通过。实际通过 setup 加入，设备不变，库身份匹配来源，原绑定和副本许可不随迁。绑定前及缺映射时拒绝，正确映射可预览。原库的恢复、授权和撤销答复不能在新库生效，普通读取仍无权访问。
- RST-02-02、RST-04-01。在加入的库确认恢复和单版本授权，独立读取成功。切回首库仍可按该库原许可读取，省略副本不能选中外库版本，显式选择遇到不同绑定的意图停写。撤销首库许可后读取失败，切回加入的库仍可读，恢复复用同一目标 ID。意图文件和副本内容独立比对未变。
- 宿主串行回归。运行 `cargo test -p macaron-cli --test projects -- --include-ignored --skip publication::reopen --test-threads=1`，7 通过，另有两次 reopen 子进程各 1 通过。运行 `cargo test -p macaron-app-server --test local official -- --ignored`，1 通过。配置补测首次误用 `--test setup`，目标不存在，退出 101，未执行测试。改用 `cargo test -p macaron-cli --test storage_config -- --include-ignored --test-threads=1`，25 通过。覆盖第 2、3 节的宿主、原文权限和冻结撤权断言及切库后的读取失效。各命令与 CI 有重叠，不合算用例数。
- 仓库根执行 `pnpm run ci` 通过。Rust 223 通过、0 失败、10 默认忽略、5 个零测试目标。TypeScript 32 通过，包含隔离 Chromium。仅为 macOS 开发复验，未验证跨平台组合、桌面发现或真实模型。

## 5. 2026-12-26 原始条目和旧版重放复验

在 548f3e8f1c9be345e9030b038718097c47a3445b 整合 main 010e1658ddb275d03e0d641a57e8e1eacb417a56。环境、隔离和宿主变量沿用第 2 节。debug macaron SHA-256 为 098f03a5217ed5b71db6e297a8904ffcd21854871a694bff0907fce7c1fa1326。

- BKP-01-01、SEC-03-04。第 4 节提交自审发现 P2。Core 用合成旧格式清单和内存目录重放完成步骤，`cargo test -p macaron-core --lib legacy_replay` 修复前 1 失败，观察到新增完成标记。修复后连续两次检查旧遮盖清单仍进入项目阅读范围，独立读取均无完成标记。仅验证完成记录和实际许可筛选函数，未跨版本安装旧 CLI 重放整份日志。
- 整合时逐项核对 Provider 原始条目和 cwd 同时进入比较输入，分段使用经校验的条目。默认遮盖和显式原文分别暂存、重开校验，恢复仍核对清单、必需段、记录摘要和消息顺序。原始字节与遮盖的独立样本见[有效历史复验](BKP-02-VERIFICATION.md#30-2026-12-26-有效历史)。
- 重跑第 4 节的 projects、local official 和 storage_config 串行命令，分别 7 通过（另两次子进程各 1 通过）、1 通过、25 通过，无失败。沿用第 2 至 4 节断言，确认旧版断源读取、风险原文与遮盖权限隔离、重启续聊、丢响应冻结撤权和切库复用行为保持。未实测旧二进制升级、跨端组合、Desktop 和真实模型。
- 根目录 `pnpm run ci` 通过。Rust 230 通过、0 失败、10 默认忽略、5 个零测试目标。TypeScript 32 通过，含 Chromium。补测与 CI 不合并计数。

## 6. 2026-12-26 PR 62 返修复验

基于 1f0010f4e89eb19b889f2d48ac680e290a436a34 修复 GitHub Codex Review 三项 P2。主线 010e1658ddb275d03e0d641a57e8e1eacb417a56。环境和隔离同第 2 节，debug macaron SHA-256 为 94330709fe61058b995f462d376b483e91f710cb7dbed867cc75f6c1114b9934。进入 crates 执行 `cargo test -p macaron-core --lib backup::restore`，4 通过、0 失败，含旧格式重放回归。

- RST-02-02 [项目分页](https://github.com/thundax-lyp/macaron/pull/62#discussion_r5060958763)。模拟 101 个候选分两页，首尾位置均可通过唯一性检查，重复、缺失和根变化均拒绝。未在实机创建 101 个项目。
- BND-03-01、BND-03-02 [来源路径](https://github.com/thundax-lyp/macaron/pull/62#discussion_r5060958767)。Windows 盘符、扩展盘符、UNC 和 Unix 来源映射到同一 macOS 已有子目录，跨盘、父级、伪前缀、相对路径和混合分隔符逃逸均拒绝。未在 Windows 目标执行。
- RST-01-01 [后续跳过项](https://github.com/thundax-lyp/macaron/pull/62#discussion_r5060958771)。Core 资格判断在后续缺少成员且有跳过项时仅允许阅读继续校验，恢复拒绝。项目归档或无跳过项的缺失均拒绝。未构造完整多版部分备份端到端样本。
- 按第 4 节的命令串行复跑隔离宿主，projects 7 通过（两次子进程各 1 通过），local official 1 通过，storage_config 25 通过。重启续聊、拒绝写入、切库和冻结撤权仍满足第 2 至 4 节的断言。根目录 `pnpm run ci` 通过，Rust 232 通过、0 失败、10 默认忽略、5 个零测试目标，TypeScript 32 通过含 Chromium。仍为 macOS 开发验证。

### 整合凭证交付后的复验

3dd7f44 只读自审发现 Windows 来源大小写差异和设计缺口表述不一致。718cca20f6de14d7d0ecd1b2567227e07c5dc998 补上盘符、UNC 和普通前缀组件 ASCII 大小写对照，Unix 前缀仍严格区分。重复第 6 节 Core 命令，4 通过。非 ASCII 前缀仍要求精确匹配，不推断来源卷的大小写策略。

合入 #63 的 fed3a4c7450e33b5b1f483c906e8db2bca10eddb 后沿用主线依赖锁。核对配置、接口、设计、场景和证据索引，保留双方记录。环境和隔离同第 2 节，debug macaron SHA-256 为 214b1cd159dae151bf68259e1aad120a1b4f044c372c46639cf862945a563109。按第 4 节命令串行重跑 projects 7 通过（两次子进程各 1 通过）、local official 1 通过、storage_config 25 通过，重启与重试、授权、切库、加入和只读副本断言保持。第 6 节所列实机及端到端缺口不变。

根目录 `pnpm run ci` 通过，Rust 238 通过、0 失败、11 默认忽略、5 个零测试目标，TypeScript 32 通过，含隔离 Chromium。未单独复验 #63 的系统凭证链。
