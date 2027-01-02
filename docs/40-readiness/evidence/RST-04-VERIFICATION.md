# RST-04 正式 Local 快照恢复与重启续聊

[需求](../../10-requirements/REQ-RESTORE.md#req-rst-04) · [分册](../READINESS-RESTORE.md#rst-04) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-rst-04-01"></a>

## RST-04-01 建立原生目标

<a id="local-restore-isolation"></a>

### 恢复与重试的副作用

[Release 条件](ENGINEERING-VERIFICATION.md#local-1231)下，[restart::restart](../../../crates/macaron/tests/restore/restart.rs) 从原生来源备份后恢复到独立目标，再重试同一快照。读回同一目标 ID 和两轮历史。

- RST-02-07 备份前在来源子目录写入未作为附件的 not-an-attachment.rs，恢复与重试后目标子目录清单及原文件字节保持，未出现来源文件。
- DEV-02-03 目标 config.toml 字节不变。未独立比对账号、权限与插件清单。
- REL-01-04 恢复及重试后回环服务均未收到模型请求，主动发起续聊后收到首个请求。未测其他日常任务。
- SEC-02-02 默认遮盖策略在无命中快照上返回 originalVerified=true。同一来源追加合成敏感内容后，新快照为 queryOnly=true、originalVerified=false。原快照仍用于恢复。


### Mac 开发轮次 2026-12-26

#### 版本与验证条件

- 基线 d858d52cd8c74834e0f3687a81af74b3b9de9132 加本轮 Rust 改动，debug macaron SHA-256 为 370d7e3971bd1ba8f71bf5dce936b0e4be1f0915bf5f8ec18d9847ba21f01ac6。
- macOS 26.5.1 ARM64，Rust 1.99.1，Node 24.19.0，pnpm 12.15.0，Codex CLI 0.180.0 独立 stdio App Server，实验接口，模型为仅回环的合成响应器。
- [真实入口用例](../../../crates/macaron/tests/restore/restart.rs)从空白私有目录建立来源、目标和两个断连目标。每方独立 HOME、CODEX_HOME、项目和仓库，正式 setup、project bind。仅复制 Local 仓库，逐文件比较字节，关闭来源、改名隔离整个来源目录。没有复制身份、配置或日志。

#### 执行与复跑

在 crates 目录运行以下命令。每次重新建立临时样本，用例结束后移除目录。覆盖 TEST-02、TEST-07、TEST-08、TEST-10～13、TEST-34 的局部断言。

```sh
LA03_CODEX=/Volumes/storage/utm-data/setup/macaron-ci/bin/codex cargo test -p macaron-cli --test projects offline::restore -- --ignored
```

#### 逐项实测

| 场景 | 操作及预期 | 实际结果 |
|---|---|---|
| 发布与读回、默认遮盖 | 默认保存两轮干净问答，添加合成风险值后默认遮盖，再确认发布原文 | 三次正式发布。首版 originalVerified 为真，遮盖版为假且禁止恢复。副本独立阅读首版 2 轮和末版 4 轮，末版保留合成风险值。风险版暂停注入 |
| 指定版本 | 已有遮盖版，原文不确认、非交互、取消后重用、改内容、替换目标，预期不发布 | CLI 均退出 1，原仓库逐文件字节不变，替换目录仍空。重新确认后产生新快照 |
| 版本选择 | 查不存在的快照，移除完成记录但保留引用，选旧版 dry-run | 前两项退出 1。预览退出 0，无目标意图，回环无请求。未授权读回退出 1，单独授权和撤权均核对实际读取，撤权后旧授权答复无效 |
| 保持工作目录、防止越界 | 单根 nested 子目录，移除目录、改成根外链接、重建后沿用旧确认 | 反例退出 1，未创建恢复意图。新确认后独立 thread/read 返回目标项目 ID 和 nested 的绝对路径 |
| 恢复与重开、重复恢复 | 再次恢复选定版本并重启，手动续聊前后核对原生轮次 | 两次同一新 ID，与来源不同。thread/read 为 0 轮，thread/resume 后仅测试发起 turn/start。回环按顺序核对用户、助手、用户、助手、新用户共 5 个匹配项。原生读回 1 轮，旧历史在 Macaron。独立包 --source 另建不同目标 |
| 创建与注入、关联中断 | 在真实 thread/start 和 thread/inject_items 成功应答送达 Provider 前分别断开 | 两次都观察到应答，均返回 frozen，重跑未调用连接工厂。独立副本内容不变 |

#### 调试记录与限制

早期在新建后、注入前直接读取空线程导致冻结，改为校验创建回执并在注入后独立重连。测试首次 resume 更换模型提供方返回 -32600，改为在隔离目标启动前配置一致的回环提供方。首次编译修正测试模块路径和切片借用，Clippy 修正固定分组及多余单元表达式。仓库回归先后发现发布前夹具残留新完成记录、帮助断言仍要求 restore 仅解析。已分别校正夹具和产品帮助测试，保留丢引用拒绝断言。

该样本未验证正式加入已有仓库的配置接口、Desktop 列表及打开、真实模型、其他平台、加密、媒体及工具恢复、历史原生重建或同步基线。独立目标配置使用只读副本，可信交接依赖用户核对来源，不提供发布者签名。

#### 最终检查

- 根目录执行 `pnpm install --frozen-lockfile`，设置 MACARON_HEADLESS_SHELL 为本机 Google Chrome 可执行文件。修正后 `pnpm check:repo`、`pnpm run ci` 退出 0。Rust 按结果行含子进程共 217 通过、0 失败、9 默认忽略。App Server 库、CLI 主程序及三个文档测试目标共 5 个零测试。TypeScript App 9、Web 17、启动器 6 全部通过，含 Chromium。
- 上述单项补测 1 通过。另在 crates 目录设置同一 LA03_CODEX 和指向 target/debug/macaron 的绝对路径 LA12_CLI。执行 `cargo test -p macaron-cli --test projects -- --include-ignored --skip publication::reopen --test-threads=1`，主进程 7 通过，包含本轮用例。reopen 由两个父用例分别启动，各 1 通过。执行 `cargo test -p macaron-app-server --test local official -- --ignored`，1 通过。owned_service 由生命周期用例驱动。补测与 CI 存在重复，未相加。
- Git 新增行按生产 983、测试 466 统计，含源码内 28 行测试。未计文档和删除行。未改 setup、依赖锁和比较密钥定位。

### 阅读权限复验 2026-12-26

#### 版本与复跑

- 首次候选 428606c7a6c98a8dc6d23b6a2d0cddb9131b10bc 上补两项独审反例，再在同分支修复。基线仍为 d858d52。平台、隔离和正式入口沿用第 2 节，修复后 debug macaron SHA-256 为 59b26827a647b903523c90be0818d8d4e7b5deb34a390a03bfaeb77962015da0。
- 在 crates 配置第 2 节的 LA03_CODEX 和 LA12_CLI。运行 `cargo test -p macaron-cli --test projects -- offline::restore data_rpc::independent --ignored`。本轮在原样本增加内容与首版一致的显式原文，共四次成功发布。
- 初始反例 0/2 通过。CLI 查询原文错误退出 0，RPC Threads 错误返回成员。仅修正共享读取后 1/2 通过，创建响应丢失时复现无撤销问题。两处修复后 2/2 通过。增加相同内容不同策略和宿主目录离线后，一次并行运行 1/2 通过，另一项在原文发布前的配置写锁释放后首个 Snapshots 断言失败。未更改断言，串行全组通过，随后同命令并行连续三次各 2/2 通过，未定位该次波动原因。

#### 逐项实测

| 场景及独审项 | 预期与实测 | 判定 |
|---|---|---|
| 默认遮盖、指定版本、发布与读回，P1-01 | [CLI](../../../crates/macaron/tests/restore/restart.rs) 先授权项目阅读，再单独发布风险原文。列表只见两份默认版本，已遮盖版仍可读，内容相同和有风险的显式原文均拒读。仅对指定原文另答 grant 后，指定仓库详情可读，普通查询仍拒绝。单独 revoke 后该详情拒读 | Mac 子集通过 |
| 默认遮盖，P1-01 | [独立数据 RPC](../../../crates/macaron/tests/projects/data_rpc.rs) 已持有 Both 许可。断源后 Snapshots 仅两份默认版本，原文 Threads、Turns、Items 均拒绝，旧版仍可翻页，重新授权后仍拒绝原文。全文搜索尚未接通，无对应运行结论 | Mac 子集通过 |
| 关联中断、创建与注入、重复恢复，P1-02 | [丢回执测试](../../../crates/macaron/tests/restore/restart.rs) 同次确认恢复和阅读。创建、注入分别丢响应，两次冻结后读回成功。前者移走宿主目录后从 CLI 撤权，后者用禁止连接的工厂撤权。两次撤权后读取失败，恢复意图和已有创建记录逐字节不变，旧联合确认和恢复重试均不重连，仍冻结 | Mac 子集通过 |

根目录 pnpm check:repo、pnpm run ci 通过。按第 2 节同一口径 Rust 217 通过、0 失败、9 默认忽略、5 个零测试目标，TypeScript 32 通过（含 Chromium）。指定宿主串行补跑 projects 7/7，子进程 reopen 两次各 1/1，App Server official 1/1。其余平台、配置方加入已有库、Desktop、关联补偿和正式验收缺口同第 2 节。

### 加入与切换复验 2026-12-26

在 8faa11c69638d7e1565c5fc1485a3752f9cc133d 整合 main 2af560e57edd0b2dd946b7ae7d7c75efc37df124。环境、隔离、合成样本与宿主变量同第 2 节。debug macaron SHA-256 为 2631b7c66e6fb0de962655a18961848cf26801497a2d731fe1efcf82d3f444a3。

- 版本选择、保持工作目录、指定版本。在 crates 运行 `cargo test -p macaron-cli --test projects offline::restore -- --ignored`。新增用例首次 1 失败，加入已有库并绑定后，显式映射其他设备的版本仍被拒绝。修复后 1 通过。实际通过 setup 加入，设备不变，库身份匹配来源，原绑定和副本许可不随迁。绑定前及缺映射时拒绝，正确映射可预览。原库的恢复、授权和撤销答复不能在新库生效，普通读取仍无权访问。
- 重复恢复、恢复与重开。在加入的库确认恢复和单版本授权，独立读取成功。切回首库仍可按该库原许可读取，省略副本不能选中外库版本，显式选择遇到不同绑定的意图停写。撤销首库许可后读取失败，切回加入的库仍可读，恢复复用同一目标 ID。意图文件和副本内容独立比对未变。
- 宿主串行回归。运行 `cargo test -p macaron-cli --test projects -- --include-ignored --skip publication::reopen --test-threads=1`，7 通过，另有两次 reopen 子进程各 1 通过。运行 `cargo test -p macaron-app-server --test local official -- --ignored`，1 通过。配置补测首次误用 `--test setup`，目标不存在，退出 101，未执行测试。改用 `cargo test -p macaron-cli --test storage_config -- --include-ignored --test-threads=1`，25 通过。覆盖第 2、3 节的宿主、原文权限和冻结撤权断言及切库后的读取失效。各命令与 CI 有重叠，不合算用例数。
- 仓库根执行 `pnpm run ci` 通过。Rust 223 通过、0 失败、10 默认忽略、5 个零测试目标。TypeScript 32 通过，包含隔离 Chromium。仅为 macOS 开发复验，未验证跨平台组合、桌面发现或真实模型。

### 原始条目和旧版重放复验 2026-12-26

在 548f3e8f1c9be345e9030b038718097c47a3445b 整合 main 010e1658ddb275d03e0d641a57e8e1eacb417a56。环境、隔离和宿主变量沿用第 2 节。debug macaron SHA-256 为 098f03a5217ed5b71db6e297a8904ffcd21854871a694bff0907fce7c1fa1326。

- 发布与读回、指定版本。第 4 节提交自审发现 P2。Core 用合成旧格式清单和内存目录重放完成步骤，`cargo test -p macaron-core --lib legacy_replay` 修复前 1 失败，观察到新增完成标记。修复后连续两次检查旧遮盖清单仍进入项目阅读范围，独立读取均无完成标记。仅验证完成记录和实际许可筛选函数，未跨版本安装旧 CLI 重放整份日志。
- 整合时逐项核对 Provider 原始条目和 cwd 同时进入比较输入，分段使用经校验的条目。默认遮盖和显式原文分别暂存、重开校验，恢复仍核对清单、必需段、记录摘要和消息顺序。原始字节与遮盖的独立样本见[有效历史复验](BKP-02-VERIFICATION.md#有效历史-2026-12-26)。
- 重跑第 4 节的 projects、local official 和 storage_config 串行命令，分别 7 通过（另两次子进程各 1 通过）、1 通过、25 通过，无失败。沿用第 2 至 4 节断言，确认旧版断源读取、风险原文与遮盖权限隔离、重启续聊、丢响应冻结撤权和切库复用行为保持。未实测旧二进制升级、跨端组合、Desktop 和真实模型。
- 根目录 `pnpm run ci` 通过。Rust 230 通过、0 失败、10 默认忽略、5 个零测试目标。TypeScript 32 通过，含 Chromium。补测与 CI 不合并计数。

### 原生恢复与版本选择 2026-12-26

基于 1f0010f4e89eb19b889f2d48ac680e290a436a34 修复 GitHub Codex Review 三项 P2。主线 010e1658ddb275d03e0d641a57e8e1eacb417a56。环境和隔离同第 2 节，debug macaron SHA-256 为 94330709fe61058b995f462d376b483e91f710cb7dbed867cc75f6c1114b9934。进入 crates 执行 `cargo test -p macaron-core --lib backup::restore`，4 通过、0 失败，含旧格式重放回归。

- 重复恢复 PR #62 项目分页（评论 5060958763）。模拟 101 个候选分两页，首尾位置均可通过唯一性检查，重复、缺失和根变化均拒绝。未在实机创建 101 个项目。
- 保持工作目录、防止越界 PR #62 来源路径（评论 5060958767）。Windows 盘符、扩展盘符、UNC 和 Unix 来源映射到同一 macOS 已有子目录，跨盘、父级、伪前缀、相对路径和混合分隔符逃逸均拒绝。未在 Windows 目标执行。
- 版本选择 PR #62 后续跳过项（评论 5060958771）。Core 资格判断在后续缺少成员且有跳过项时仅允许阅读继续校验，恢复拒绝。项目归档或无跳过项的缺失均拒绝。未构造完整多版部分备份端到端样本。
- 按第 4 节的命令串行复跑隔离宿主，projects 7 通过（两次子进程各 1 通过），local official 1 通过，storage_config 25 通过。重启续聊、拒绝写入、切库和冻结撤权仍满足第 2 至 4 节的断言。根目录 `pnpm run ci` 通过，Rust 232 通过、0 失败、10 默认忽略、5 个零测试目标，TypeScript 32 通过含 Chromium。仍为 macOS 开发验证。

#### 整合凭证交付后的复验

3dd7f44 只读自审发现 Windows 来源大小写差异和设计缺口表述不一致。718cca20f6de14d7d0ecd1b2567227e07c5dc998 补上盘符、UNC 和普通前缀组件 ASCII 大小写对照，Unix 前缀仍严格区分。重复第 6 节 Core 命令，4 通过。非 ASCII 前缀仍要求精确匹配，不推断来源卷的大小写策略。

合入 #63 的 fed3a4c7450e33b5b1f483c906e8db2bca10eddb 后沿用主线依赖锁。核对配置、接口、设计、场景和证据索引，保留双方记录。环境和隔离同第 2 节，debug macaron SHA-256 为 214b1cd159dae151bf68259e1aad120a1b4f044c372c46639cf862945a563109。按第 4 节命令串行重跑 projects 7 通过（两次子进程各 1 通过）、local official 1 通过、storage_config 25 通过，重启与重试、授权、切库、加入和只读副本断言保持。第 6 节所列实机及端到端缺口不变。

根目录 `pnpm run ci` 通过，Rust 238 通过、0 失败、11 默认忽略、5 个零测试目标，TypeScript 32 通过，含隔离 Chromium。未单独复验 #63 的系统凭证链。

### M1 正式验收 2026-12-26

#### 版本与验证条件

按用户确认的[阶段范围](../../00-governance/VERIFICATION-RULES.md#三端用例与验收)，M1 核对三端自验和 macOS → Linux → Windows → macOS，合计六组。已执行 3/6 组，涉及 Windows 的三组未执行，M1 整体受阻。调整前已执行的反向结果单列。本轮计划中 M2 可反向，完整九组在最终阶段 M5 执行。

轮次 `ci.EBsP7s7m` 固定 PR #66 的 `4a3c87110976e3384fca648884cd69d4704d6907`，含 PR #62 和 PR #64。沿用第 3～6 轮、[来源推进](RST-03-VERIFICATION.md#来源推进复验-2026-12-26)和[项目整合](RST-01-VERIFICATION.md#加密-local-整合复验-2026-12-26)的断言，旧结果不计入本轮。用 `git archive --format=tar.gz HEAD` 打包，逐项对应 291 个 tracked 文件。源码 SHA-256 为 `d087af757204c30c505d274bd86ce5a058cc003250f83ec02ce3d8e579a8cab0`。

三端版本探针均为 Node 24.19.0、pnpm 12.15.0、Rust 1.99.1、Codex 0.180.0。Mac 调度，Linux 为 Docker 普通用户，隔离 HOME、CODEX_HOME、Local 目录和回环模型。只用官方 App Server RPC 操作合成会话。各端独立解包，执行 `pnpm install --frozen-lockfile`、`pnpm run ci`，在 crates 执行 `cargo build --release --locked -p macaron-cli`。下表列 CLI SHA-256。

| 端 | debug | release |
|---|---|---|
| M · macOS 26.5.1 ARM64 | `24633fdfecc638cf5cedd3b6ae35c9378e3daa550d09d4bbe4ee4365a383d957` | `3ecf747e7058dedacd01b2713bbb4ee9a3c268ebaeef03fb1294cfb9e8a7f5f2` |
| L · Ubuntu 24.04.5 LTS ARM64 | `ce82f737eeb41781967163170945653f4c49d5f081c01d09e11b3a7c3f962db8` | `b3e9e7765d477d8a7876b0c0703a82cdf4c09bd30816f7ef95731a473569b154` |
| W · Windows 11 ARM64 10.0.26300.9457 | Guest Agent 已运行，控制台 Conn，无普通用户 Active 会话 | 受阻，未用 SYSTEM 代测 |

#### 执行与复跑

- M、L 的 CI 均退出 0。Rust 汇总 M 244 通过、18 忽略，L 242 通过、19 忽略。各含一次嵌套 publication::reopen 的 1 通过，按用例去重。两端各有 5 个零测试目标（app-server 库、CLI main、三个 doc-tests），均不计覆盖。TypeScript M 32 通过，L 31 通过、1 个 Chromium 跳过。
- `cargo test --locked -p macaron-cli --test storage_config -- --ignored --exact switch::host::independent_publications_after_switch` 两端各 1 通过。M 首次误用 setup 目标，退出 101，改用清单登记名后通过。L 同目标单独运行 readonly_mount_rejects_preview_and_confirmation_before_writes，1 通过。M 的 uappnd、delete_child ACL 与 L 的 bwrap 只读挂载分别记录。M 另跑 `cargo test --locked -p macaron-cli --test credential_handoff -- --ignored --test-threads=1`，2 通过。L 不运行浏览器。
- K10_SERVER 指向各端 parent 测试二进制，运行 `node --experimental-strip-types --test tests/lifecycle.test.ts`，两端各 8 通过，含真实 owned_service 终止回收。父进程中途返回的 isolated_core_case 要求子进程输出 1 passed。publication::reopen 由 synthetic_local 提供样本，CI 核对两版各 2 条记录和子进程结果。加密 driver 仅由携带参数的父用例调用。

#### 正式来源与单线程读回

`node formal.mjs pack` 在独立项目创建 99 条根目录会话及 1 条子目录会话，经 CLI setup、project bind、backup --project 指定 original 并确认。再新增 1 条发布第二版。仅搬运 Local 存储及定位清单，移除源环境。各格独立解包并核对下列两个 SHA-256，写后重算排序文件清单，拒绝归档变化。

| 来源 | 传输包 | Local 文件清单 |
|---|---|---|
| M | `d88cef5b44d16e7607e652dcd1a86a4b0f455be1f98c1664c3fd46f83a434dfe` | `7bd4ec62c446d2196a79c5960e63d0caba139f87e8cc19af615a60091fa45da6` |
| L | `0dca2a0036f87f7c90d32ba2ff0338a3ab182e1e12ff5a1f3ac5217ba3d1d53d` | `b93a8b0659c28e23fd1ac09020c340fa282a7f538c1cc4a30df76bfd9c5ecc0b` |

发布与读回、指定版本、保持工作目录、恢复与重开、关联中断。运行 `node scoped.mjs read <来源>`，目标使用独立默认库和显式副本。首次脚本误期望旧版授权可读新版，四格均被拒。修正预期，复验旧版可读、新版仍拒，另答 grant 后两版各读回 1 轮。缺目录拒写，手动建目录后旧版恢复并重复确认复用同一新 ID。独立启动宿主核对项目、cwd、唯一 owner、原生旧轮 0。resume 后回环收到旧用户、旧助手、新用户三项有序内容。重启读回 1 个真实新增轮，重试冻结，再次重启核对新增轮未变。

| 来源 → 目标 | 单线程原文 | 独立包回归 |
|---|---|---|
| M → M | 通过 | 通过 |
| M → L | 通过 | 通过 |
| L → L | 通过 | 通过 |
| W → W | 受阻 | 受阻 |
| L → W | 受阻 | 受阻 |
| W → M | 受阻 | 受阻 |

范围调整前 L → M 单线程及独立包均通过，仅保留实测，不计 M1 六组。

独立包用 `node portable.mjs pack` 和 `node portable.mjs <来源>`，四格各注入 4 项、原生旧轮 0、新增 1、重复 0、篡改拒绝。该结果不计正式快照。未验证 Desktop、原生旧轮重建、双向同步或真实删除，M1 删除仅核对计划层。

#### 项目恢复与注入中断

以下三组为 M → M、M → L、L → L。另用 release CLI 按相同发布方法制备 3 条、4 条两版样本。M、L 传输包 SHA-256 分别为 `67eb5d7d8dd86a87cf613c47b2f3e313f8ec310bf67fd93eda84d102dbc3835c`、`f4f7c245875ac42017affa22f3517585229805b07dbd23176acec4c89f073585`。各组独立执行下列脚本，预期与实测一致。

| 场景 | 取证方法和实测 |
|---|---|
| 版本选择、计划核实、指定来源、防止越界 | `node small.mjs read <来源>`。缺映射时报告推荐根。单独给映射、另加同库副本、另加正确设备均得到相同最新 4 条计划。错误设备、项目不匹配、取消后重放均拒绝。固定旧版 3 条，缺子目录时仅写 2 条。补目录、续写其一并新增 21 条后确认显式副本，只补 1 条。再执行新增 0，分歧项冻结。重启按 ID 核对 3 个目标和 21 个新增，根和子目录各一次回环续聊，原仓库摘要不变。调整前 L → M 同样通过 |
| 目标保护、资源与授权、增量中断 | `node negative.mjs read <来源>`。拒绝空副本，用户新增使旧确认失效，无恢复意图。按正式成员 receipt 摘要移除 1 个对象，该项 missingOrUnverifiedSource，其他 3 项写入。还原对象、损坏一份本轮 Macaron handed 回执，1 项冻结且不覆盖损坏值。还原回执后 4 项复用，RPC 核对 4 个目标和原新增，配置和归档未变。空副本不代表另一个有效数据集 |
| 关联中断、恢复与重开、入口定位、创建与注入、恢复中断、增量中断 | `node mixed.mjs read <来源>`。隔离 RPC 转发器只计方法，在第 2 次 attachment/add 送达前断开。首轮有 1 项完成、1 项冻结、1 项缺目录。重启 CLI 重试后 start、inject_items 累计各 2 次不增，关联从 1 次变为 2 次。两项目标复用，RPC 各见唯一 owner。补关联目标续写，模型收到 3 项有序内容，重启读回 1 轮。再次重试冻结续写项，另一项复用，三种写入计数均不变，轮次与仓库未变 |
| 指定来源 | M、L CI 均执行 verified_deletion_and_uncertainty_stop_only_the_affected_member，受控计划层分别停止有效删除及删除不明项，独立项继续。真实删除接入留到 M4 |

#### 原文授权与遮盖反例

默认遮盖、指定版本、发布顺序、遮盖版本。各来源取同一线程两轮纯文本，第二轮放合成风险标记。分别按 mask → original、original → mask 通过正式 backup 确认发布，期间不续写。将两版复制到独立目标，删除源环境。直接比对 Macaron 清单，两个 snapshotId 不同，但成员 thread、business、updated_at 和 info 一致。原文有 original 证据且 masked 为 0，另一份无 original 且 masked 为 1。两端每种顺序均核对。最小复验只需上述一条线程和两次发布。

- `node dual.mjs pack <来源> <顺序首项>`。非交互、取消后重放和内容变化后使用旧确认均拒绝，仓库未变。首轮在已发布相同内容上尝试索取新确认，命中幂等返回 0，未用于失效判定。改为新增一轮取得待确认，再续写后验证旧确认失效。
- `node authorized.mjs read <来源> <顺序首项> same`。先拒绝原文详情，单独 grant 后读回 2 轮含合成标记。下表为三组各自的计划和实际执行。指定遮盖版不改取原文。初版脚本误期望含风险原文可直接写入，六次均退出 1。按[接口](../../20-interfaces/INTERFACE.md#业务与资源参数)复核，阅读许可不解除模型风险暂停。逐项确认原文后 prepared=false，无目标 ID，列表为空。撤销后详情拒读，重放旧授权仍拒。归档摘要未变。

| 发布顺序 | 默认项目 | 指定遮盖 | 指定原文 | 实际写入 |
|---|---|---|---|---|
| mask → original | risk | queryOnly | risk | 均未准备目标 |
| original → mask | queryOnly | queryOnly | risk | 均未准备目标 |

- `node clean.mjs read <来源> <顺序首项> clean` 对照无风险两轮。两种顺序各三组，清单 business 相等，默认策略和显式原文均有 original 证据。默认及两个指定版本计划均 prepare。默认确认后实际建 1 个目标，回环按序收到 5 项，重启新增 1 轮。
- `node dual.mjs read <来源> <顺序首项> new` 在原风险前缀后续写并新增独立原文，只发布新版 mask。两种顺序各三组，默认选新版，风险项 queryOnly，不取旧原文或后缀，独立项准备 1 条并按 ID 读回归属。
- **发布顺序 同版原文优先受阻。** 默认选择随顺序变化。真正遮盖的同版对中，原文虽获准发布和阅读，仍不具备模型写入资格。无风险对照的两份均为完整原文。解除条件为获得同版且可区分的仅遮盖表示和获准用于模型的完整原文，在两种发布顺序下验证默认均选后者、指定遮盖不写，并重启核对实际目标。上述结果不证明 Sync、必需祖先和媒体依赖。

#### 选择范围复核

版本选择。三组分别运行 `node selection.mjs read <来源>`。省略参数、只给设备和只给项目均返回推荐根并暂停。完整映射后默认恢复最新 4 条，显式传入副本、项目和设备重试，4 项均复用原目标 ID。逐项 RPC 读回项目。另将同一平台独立发布的百条库作为有效异库，预览和执行均拒绝，未建意图。核对两库文件清单及 setup 不变。未验证远端后端或自动同步。

#### 百条项目与重启读回（12 月 26～27 日）

补入缺项、重复恢复、外部来源、目标保护、恢复与重开、增量中断。使用本轮 100 和 101 条正式原文来源，目标独立配置并绑定，固定旧快照。M → M 用 `node hundred.mjs read darwin`，M → L 和 L → L 分别用 `node fast.mjs read darwin`、`node fast.mjs read linux`。来源标识和两项摘要见上表。两端使用 release 目标，按 RPC 读回判定。

| 来源 → 目标 | 缺目录时已准备 | 建目录后新增 / 冻结 | 再执行新增 | 重启独立读回 | 判定 |
|---|---:|---:|---:|---|---|
| M → M | 99 | 1 / 1 | 0 | 100 个不同目标、21 条新增、2 次续聊 | 通过 |
| M → L | 99 | 1 / 1 | 0 | 100 个不同目标、21 条新增、2 次续聊 | 通过 |
| L → L | 99 | 1 / 1 | 0 | 100 个不同目标、21 条新增、2 次续聊 | 通过 |
| W → W、L → W、W → M | 未执行 | 未执行 | 未执行 | 普通用户会话不可用 | 受阻 |

- 每组先在根目录对首次准备的目标续写，另建 21 条，再按显式副本确认。原续写项冻结，99 项关联通过，其中仅子目录一项新建。重复确认 99 项均复用。对新建项续写后重启宿主，逐 ID 核对项目、目录及轮数。根与子目录两次回环均按序核对源用户、助手及新增用户输入。归档摘要未变。不从列表数量推断零轮目标数。未执行后续 Sync。
- 首轮 debug 取证脚本的单命令上限为 300 秒。M → M 和调整前启动的 L → M 在确认时未取得退出码。M → L、L → L 已输出重复新增 0，未完成最终读回即触及脚本总时限。M → M 首次 release 同样触及单命令时限。以上均不计通过。M → M 另以全新隔离目标放宽时限执行写入及读回，沿用已核对的最新 101 条和固定 100 条计划。L → M 不在调整后的范围内，未追加复验。

#### 宿主补测、清单和限制（12 月 27 日）

两端在 crates 下设置 LA03_CODEX 为各端指定的 0.180.0，LA12_CLI 为本轮 debug CLI。执行以下命令。

```sh
cargo test --locked -p macaron-cli --test projects -- --ignored --skip publication::reopen --skip offline::restore::encrypted::driver --test-threads=1
cargo test --locked -p macaron-app-server --test local -- --ignored --exact official
```

- M、L 各 11 + 1 通过，0 失败。projects 分别耗时 1793.42、936.74 秒，另各见嵌套 reopen 1 通过。两个 skip 名称是需父样本的子进程，driver 由加密用例校验非空结果，未单独空跑。projects 第三个过滤项为 CI 已运行的 synthetic_local。official 各执行 1 项，非零测试。
- [正式宿主用例](../../../crates/macaron/tests/restore/restart.rs)覆盖 project_hundred 目标基线缺失与非回执状态不变、project_plan 受限成员与可独立准备项、restart 更换目标后旧确认失效、创建及注入丢应答冻结、仅关联修复、重复 owner 拒绝及冻结撤权。retry_pinned_version_after_publication 核对新发布使旧确认失效、固定旧版关联复用。上述故障点按端补证，跨端直接断连点为关联前。未将受控成员限制视为正式权限配置。
- 本轮隔离目录 `ci.EBsP7s7m/cases.csv` 的 SHA-256 为 `7909a805a543d55dc587a8f111bb9dd0d4c45ade666a8b4e2c9ff87d5fb5f313`。按包、测试目标、名称对照 CI 与补测，M、L 已发现并集 294，M 适用 293、L 适用 289，均有执行证据。Windows 未发现清单，专有用例和跨平台等价验证待补，不以此数作为三端并集。M、L 分端日志为 `{macos,linux}-{ci,extra,switch,service}.log`，其他补测为 `macos-browser.log`、`linux-readonly.log`。组合以脚本名和来源、目标代号定位，darwin 表示 M，linux 表示 L。
- 12 月 27 日 00:14 再查 Guest Agent 为 RUNNING，控制台仍为 Conn。未创建 Windows 测试用户，未执行其 CI 或三组恢复。未完成跨端全量故障点、真实活动写入排他、多根工具落点、Desktop 发现或回传。九项需求验收状态保持受阻，统计不变。矩阵明文副本已清理，待 Windows 复验的 Linux 合成样本在隔离区临时加密保存，完整性已回读，不入库。

### 主线整合专项复验 2026-12-27

主线 #68 变更了 Local 共用的配置、仓库打开、发布日志和恢复入口。对整合提交 `0f04d34b7e2d4f3b5dc8f7e5750d2626f6fa7e55` 做 macOS 开发补证。其 crates 与主线 `93b56fe7b296074961074f0eb2d784eb19c65eca` 一致。第 7 轮 M1 被测版本仍为 `4a3c871`，3/6、整体受阻。本轮不增加组合数。

- 同「M1 正式验收」 M 端工具版本。在独立目录解出该提交的 crates，使用独立 TMPDIR、CODEX_HOME、指定宿主、debug CLI 和回环模型。CLI SHA-256 为 `6cac2e5d0d507f65c7e78a7c47c4b50fdc64f452db9a4010c67550665f047ac7`。在 crates 下执行 `cargo test --locked -p macaron-cli --test projects -- --ignored --exact offline::restore::restart offline::restore::project_plan offline::restore::retry_pinned_version_after_publication --test-threads=1`，3 通过，0 失败，13 过滤。
- 发布与读回、默认遮盖、指定版本、版本选择、重复恢复、恢复与重开、遮盖版本、保持工作目录。上述[宿主用例](../../../crates/macaron/tests/restore/restart.rs)核对遮盖仅供查询、指定遮盖拒绝、风险原文单独授权阅读且不写模型。固定可用旧版重复恢复复用 ID，RPC 读回项目和子目录，回环按序包含两轮历史及新增输入，重启读回一轮。来源推进后旧确认失效，重新确认只补关联。
- 关联中断、创建与注入、恢复中断、增量中断。独立执行 `node small.mjs pack`、`node verify.mjs`、`node mixed.mjs read darwin`，脚本指向本轮 debug CLI。直接核对两份发布清单各 3、4 条。断源包 SHA-256 为 `ecec323a1764ac7b74cf7395944cb3ed5f155954d59c8fef97d6ae8efc55b413`。与「M1 正式验收」混合中断预期一致，1 项完成、1 项关联前断开、1 项缺目录。重试复用两个目标，创建和注入累计各 2，关联从 1 增至 2。两项各有唯一 owner，项目和 cwd 正确。回环收到 3 项，重启读回 1 轮，续写后重试冻结且计数未增。归档清单 SHA-256 保持 `2187445287c1e34242bd69a5df32a6302991d6caafd74747057d1422011f5d07`，已清理明文样本。
- 证据位于 `ci.EBsP7s7m/integration.ngHxfYSa` 下的 host.log、pack.log、mixed.log 和独立 cases.csv，清单 SHA-256 为 `4fe452a36c61a1060723c123048723063dfaff6e37cc4eb612212ccc79d0f50b`。未复跑百条矩阵或其他平台，未解除 发布顺序 前提缺口。既有冻结版和主线 Git 证据分别保留。

### M1 恢复候选与独立读回 2026-12-27

**M1 受阻。** 按用户确认的中间阶段范围，macOS（M）、Linux（L）自验和 M → L 通过，Windows（W）相关三组未执行。仅对 PR #72 合入后的 `c9506228de7feaedfd2baf183e3bc372f043141b` 计 3/6。第 7 轮、此后主线及第 9～12 轮的 Mac 开发证据均不累计。最终九组另验。

#### 发布顺序 失败与修复对照

在 M、L 分别运行 `node title.mjs pack <端> <首种表示>`，再以各自独立目标执行 `node title.mjs read <端> <首种表示> <选择>`。经官方 RPC 创建两轮安全正文，仅用 `thread/name/set` 在标题加入合成风险。重启读回标题和正文。分别授权发布 original 和 mask，期间不续写，核实同一线程、同一业务版本、不同快照。原文有完整原文引用且遮盖计数 0，遮盖版无该引用且计数 1。另续写后仅发布新版 mask，核实业务版本变化。默认及指定原文应准备，指定遮盖及新版仅遮盖应仅查询。每格先预览再实际执行。

| 候选 | 每端发布顺序 | 默认 | 指定原文 | 指定遮盖 | 新版仅遮盖 |
| --- | --- | --- | --- | --- | --- |
| 第 7 轮旧版 | mask → original | 准备 | 准备 | 仅查询 | 仅查询 |
| 第 7 轮旧版 | original → mask | **仅查询，失败** | 准备 | 仅查询 | 仅查询 |
| #72 | 两种顺序分别执行 | 准备 | 准备 | 仅查询 | 仅查询 |

- PR #69 归档时样本前提不足。随后对旧版 `4a3c87110976e3384fca648884cd69d4704d6907` 补齐标题样本，M、L 各 7/8，两次默认误选均未写入。旧轮 `ci.EBsP7s7m/sec-title/report.md` SHA-256 为 `4a9ca1b4be50d68a1c901b7e40c3564e8992a06df6570ec5034755115e02dc17`。
- #72 全新样本各 8/8。8 次准备均确认写入一个新目标，重复确认复用同一 ID。重启核对项目、目录及唯一归属，原生旧轮 0，回环按序收到 5 项且无风险标记，再重启读回 1 个新增轮。8 次拒写均为 `queryOnly`，无确认、意图、可见目标或模型请求，归档不变。正文带风险时仍须暂停，见下文正式恢复与独立读回。

#### 冻结构建和来源

从冻结提交执行 `git archive --format=tar.gz HEAD`，源码 SHA-256 为 `11d3d5a36df1548eb2d8bbd9fc3301db6c150cd5d36cc533b0046a8440d3c158`。M 为 macOS 26.5.1，L 为 Docker Ubuntu 24.04.5 普通用户，均 ARM64。Node 24.19.0、pnpm 12.15.0、Rust 1.99.1、Codex 0.180.0。两端独立解包，在 crates 运行 `cargo build --locked --release -p macaron-cli`。测试用隔离 CODEX_HOME、合成项目、正式 Local、官方 App Server stdio RPC 和回环模型。仅 M 使用 Chrome。

| 端 | CLI debug SHA-256 | CLI release SHA-256 |
| --- | --- | --- |
| M | `db894a6463050f416fdbb639241d09772e0db38143fe32e4e358a58a95e23c67` | `4217cefb16aeddfaab90b557fabf7c7f8661536f1d292dbb31435c2d25e8769e` |
| L | `971a48c3476ab0d531e3238ca713d1f8fdabf22d1592af9f6f43f5e0991cdc3d` | `7bad54e2a33e1b397933b8bb28c7fa6df3f8bdff0f009e7d5efc75d08a8cbe5a` |

分别运行 `node small.mjs pack` 和 `node hundred.mjs pack`，按「M1 正式验收」原文发布方法独立制备两版。用 `verify.mjs` 直接核对两份清单成员数，断源后逐格独立解包。来源传输包 SHA-256 如下。

| 来源 | 3、4 条 | 100、101 条 |
| --- | --- | --- |
| M | `2a7db3bf85fff8357c28c5183d984d54140c3c6c3fa2b25f0070c2be8206cf28` | `d9e137a2b988ba0b0a24b96ac3159fd69effddca393f9f088e1a0fb6dbc53e8c` |
| L | `8ea8c2b14860483292075803d9a75b24c2e0156d0bd67f6b966860e32dab8641` | `30a2ebbd61d84a94719c0adbfabd0c58b341f0b1953833619a21713da2a3c864` |

#### 正式恢复与独立读回

| 组合 | 固定 100 条时首次写入 / 补目录新增 / 再执行新增 | 重启读回目标 / 额外会话 | 中断重试后创建 / 注入 / 关联 | 判定 |
| --- | --- | --- | --- | --- |
| M → M | 99 / 1 / 0 | 100 / 21 | 2 / 2 / 2 | 通过 |
| L → L | 99 / 1 / 0 | 100 / 21 | 2 / 2 / 2 | 通过 |
| M → L | 99 / 1 / 0 | 100 / 21 | 2 / 2 / 2 | 通过 |
| W → W、L → W、W → M | 未执行 | 未执行 | 未执行 | 受阻 |

每组以 `node <脚本>.mjs read <来源>` 执行下列断言，预期与实测一致。逐项核对输入摘要、退出码和结果，独立包及 reopen 仅作回归。

- 发布与读回、默认遮盖、指定版本、保持工作目录。scoped 验证旧授权不能读新版，独立授权后各读 1 轮。缺目录拒写，补目录后复用唯一目标。dual、authorized、clean 按两种顺序分别发布和读取。取消、内容变化后旧确认失效，撤销后拒读。正文风险原文可获阅读许可，默认选原文仍拒写，指定遮盖仅查询。新版遮盖不回退，独立项写入 1。无风险对照回环 5 项，重启 1 轮。
- 版本选择、补入缺项、重复恢复、外部来源。selection、small、hundred 核对推荐根、设备与项目限制、异库拒绝，最新计划分别为 4、101 条。固定旧版先准备 2、99 条，补目录后各新增 1，分歧项各冻结 1。重启核对不同目标 3、100 个及各 21 条新增会话，根和子目录各续聊一次，归档不变。
- 目标保护、资源与授权。negative 验证旧确认失效，缺 1 个对象时其余 3 项成功，损坏回执冻结 1，修复后 4 项复用。指定来源 仅有受控计划层证据，不证明真实删除。遮盖版本 仅覆盖上述新版遮盖和独立项。
- 关联中断、恢复与重开、入口定位、创建与注入、恢复中断。mixed 在第二次关联送达前断开，完成、暂停、缺目录各 1。重启重试只补关联，创建、注入各保持 2，关联从 1 增至 2。RPC 核对两个目标各有唯一归属、项目和目录正确。回环收到 3 项，再重启读回 1 轮。续写后重试冻结该项，计数未增。独立包另测注入 4、原生旧轮 0、新增 1、重复 0、篡改拒绝。

#### 适用清单与 S3 补验

两端串行执行 `pnpm install --frozen-lockfile`、`pnpm run ci`，均退出 0。Rust M 260 通过、34 忽略，L 258 通过、35 忽略，均含嵌套 reopen 1 次。各端 App Server 库、CLI 主程序单测和三个 Doc-tests 共 5 个零测试目标，均不计覆盖。Node M 32 通过，L 31 通过、跳过 Chromium 1 项。

1. 在 crates 依第 7 轮宿主补测命令设置本端 LA03_CODEX、LA12_CLI。projects 各 22 通过、2 失败、5 过滤，退出 101。过滤项为 CI 三项及依赖父样本的 reopen、加密 driver。旧过滤条件漏掉 S3 私有 driver，直接运行无输入报 EOF，s3_restore 缺 MACARON_RUSTFS。保留两次失败运行。official 和切换发布各端各 1 通过，K10_SERVER 真实服务生命周期各 8 通过，M Chromium 补测 2 通过，L bwrap 只读挂载 1 通过。核对取消、媒体和加密分支在相应断言后返回，未把其他分支视为已覆盖。
2. 按 [S3 隔离服务](CFG-01-VERIFICATION.md#s3-隔离服务-2026-12-27) 分别使用 RustFS 1.0.7 ARM64，M 程序 SHA-256 与该轮相同，L 为 `5d25b07c2089accecdf7e8d81b43a991174bafeb4df599c353af329cf072a0d0`。每例独立回环端口、合成凭证和临时桶。设置 MACARON_RUSTFS，执行下列命令，最后一条仅 M。各端依次 3、1 通过，M 另 1 通过，均退出 0。父例用匿名管道驱动 S3 子进程并断言成功及非空结果，不单独空跑。namespace 与 CI 重合，仅算一次。服务已回收。

```sh
cargo test --locked -p macaron-core --lib s3:: -- --include-ignored --test-threads=1
cargo test --locked -p macaron-cli --test projects -- --ignored --exact offline::restore::s3::s3_restore --test-threads=1
cargo test --locked -p macaron-cli --test credential_handoff -- --ignored --exact s3_handoff --test-threads=1
```

按包、测试目标和用例名去重，M、L 已发现并集 326。补验前 M 有通过证据 320、失败 2、待补 3，L 分别为 316、2、2。补验后 M 325、L 320 项有通过证据，含父例验证的子进程。M 不适用 Linux 只读挂载 1 项。L 不适用 Mac 文件权限 2 项及 Chromium 4 项。S3 仅为专项，不增加 Local 组合数。

脱敏证据轮次 `sec72.1tXSc3fr`。各清单 SHA-256 如下。组合逐行记录来源、目标、检查名、来源摘要、退出码及判定，三组各 14 行。

| 相对位置 | 内容 | SHA-256 |
| --- | --- | --- |
| `cases.csv` | 标题风险专项 | `caa58c5da77271ef5991817bf6a9c829443a2b284cf3deb56d29a622a75307ca` |
| `matrix/matrix.csv` | 三组逐项读回 | `c35a770541bb0c16eeeb27339513b6a0394ac33f82b397dec015831d281f0105` |
| `matrix/cases.csv` | 含首次失败 | `77d1579993cd8267ed7a1ce0b90ae17701ec9d7e86ec5fc3369c8ac28de66375` |
| `s3/cases.csv` | 追记父例和专项结果 | `5c176387839f787d1fe9500eaae0806f90df81c59f768523ab172d1cf07e15da` |

#### 未验范围

W 的 QEMU Guest Agent 为 RUNNING，绝对路径调用 query 和 quser 仍显示控制台 Conn，无普通测试用户活动会话。控制通道的 SYSTEM 身份不满足条件。待人工登录后确认 Active、普通用户及中完整性探针，再从同版源码构建并补齐 W 清单及三组。L 的 10 份续验来源已隔离加密并读回核对，清理明文传输包。未证明真实删除、活动写入排他、必需祖先遮盖、全组合故障点、Desktop 发现、原生旧轮重建及双向同步。

### M1 同版六组的对照与命令 2026-12-27

**本地候选通过三端工程检查和 Local 六组恢复验证。** 被测提交为 `f16e151dbdc9a8eb0adf1c7d4d84ab7c62b0dded`，后续文档提交只记录结果。未推送、合并或执行主线冻结，不据此核销阶段任务。

#### 候选与证据

第 13 轮的 `c950622` 此后在本地补齐三组，但 Windows CI 退出 101，Clippy 报两处 unused_mut，另有 26 项失败、两个子进程缺证。本轮基于 `ccbad64` 和本地跨平台修复，重新构建并重新生成三个来源。旧版结果不计入本轮。

- 本轮 `m1.same01` 由 Mac 调度。源码包 SHA-256 为 `be1b4d81743740e814ac929d0f8b4cb5ec19812a3785209fb15c6d4e1e2fe746`。逐项比对 Git 树中的路径、模式和内容。三个隔离目录在验证中及结束时按路径排序核对 317 项，清单 SHA-256 均为 `e09562eaa04c639b6e611aeccd21357c929d2bcfa80f7aaea5376afd9525f69c`。
- 仓库外 `m1.same01/evidence/SHA256SUMS` 的 SHA-256 为 `d118177f57035b86b3d8c1e72a73f4989edefafbbbad274e941b1c7d72f2cb8e`。三端 debug 和 release 摘要分列于 `macos.bins`、`linux.bins`、`windows.bins`。同一端的正式恢复程序与百会话、混合中断日志逐项匹配。
- M、L、W 分别为 macOS ARM64、Ubuntu ARM64 容器和 Windows 11 ARM64 虚拟机。Node 24.19.0、pnpm 12.15.0、Rust 1.99.1、官方 Codex 0.180.0、RustFS 1.0.7。W1 使用活动控制台的中完整性非提升令牌，有效管理员权限为否，仍属于 Administrators 组。未覆盖完全不属于管理员组的身份。仅调度和转运使用 Guest Agent。
- 每端在相同源码根目录执行 `pnpm install --frozen-lockfile`、`pnpm run ci`、`pnpm test:extended`，均退出 0。M 的默认 CI 跳过编译面板，用隔离 Chromium 定向运行 `deploy_panel.test.ts`，通过 1 项。L、W 的浏览器用例按分工不适用。

#### 三端清单

| 平台 | 常规通过 | 补测通过 | 父项取证 | 不适用 | 失败或缺证 |
|---|---:|---:|---:|---:|---:|
| M | 296 | 67 | 5 | 5 | 0 |
| L | 294 | 64 | 5 | 10 | 0 |
| W | 295 | 63 | 5 | 10 | 0 |

`cases.csv` 按目标和用例名去重后并集 373 项。专项 `extended.csv` 已含在总表中，适用 208 项通过，另 8 项不适用。旧版 Windows 失败项在 `prior.tsv` 逐一对应，26 项均通过。两个 driver 由加密和 S3 父项证明。reopen、physical_reader 和 owned_service 同样按父项记录，未将嵌套输出重复计数。每端 5 个零测试目标为 app-server 库、CLI main 和三个文档测试，列于 `zero.txt`，不计通过。隔离配置测试的外层提前返回前核验同名子进程执行 1 项通过。未指定 MED01_PREVIOUS_CLI，不含旧 CLI 可选兼容分支。

#### 阶段六组

三端用合成宿主分别执行 `title.mjs pack/read`、`small.mjs pack` 和 `hundred.mjs pack`。通过官方 RPC 创建来源，核对两版成员数 3/4 和 100/101，再按来源摘要传入隔离目标。首轮旧脚本缺少私有 context-budget.json，Mac 的标题默认恢复和选择恢复在写前暂停。按[接口](../../20-interfaces/INTERFACE.md)补齐测试宿主 fixture-model、fixture、窗口 1000000、预留 65536、每字节 1 和每图 4096 的上界后重跑。未改变产品默认值或原断言。

| 来源 | 自验 | 循环目标 | 百会话包 SHA-256 |
|---|---|---|---|
| M | M 14/14 | L 14/14 | `6fc712bdab43669bc8569e3ca3caddf6ad4d8dc5c74b9145ac9eb5165e2c197f` |
| L | L 14/14 | W 14/14 | `b50bd2d1d891cef1582014c322f402fd84b2a14292f9d7f0d1622ae52213d2b8` |
| W | W 14/14 | M 14/14 | `ce51fd95eff4e782ebce6e1ea36209119fd86fb20168bc191281de41d0ba92ee` |

`local.csv` 记录 84 项的脚本退出码、PASS 标记和来源摘要。每组运行 scoped、small、negative、selection、mixed、hundred，按两种发布顺序运行 authorized、new、clean，再做 portable 和 reopen 两项对照。独立包和重开不代替正式恢复。下文区分日志摘录和通过断言所能证明的结果。

| 场景 | 本轮实测 |
|---|---|
| 发布与读回、默认遮盖、指定版本、发布顺序 | 断源选读两版，撤权和正文风险拒写。每端两种标题发布顺序各四个选择，默认及指定原文准备，指定遮盖和新版仅遮盖只查询，合计 24/24。 |
| 版本选择、保持工作目录、指定来源、资源与授权 | 核对最新和指定版、来源和目录映射，默认与显式副本复用同一目标，异库拒写。缺对象允许其余三项，修复后补齐且不重复。 |
| 补入缺项、重复恢复、外部来源、恢复与重开 | 每组首次准备 99 个，缺目录拒写。补目录新增 1 个，再次执行新增 0 个。重启宿主后读回 100 个目标和 21 个额外会话，核对两次回环续聊与新轮次，归档摘要不变。 |
| 目标保护、关联中断、创建与注入（关联前）、恢复中断 | 混合中断重试后累计创建 2、注入 2、关联 2。已有写入只补关联，续写目标冻结。 |

本轮限 CLI 正式明文 Local、隔离模型和 App Server 重启。不证明真实模型、Desktop、同步回传或 M5 最终九组。主线候选变化后按阶段规则重建复验。

#### 同版断言与读回补证

证据映射沿用 `f16e151dbdc9a8eb0adf1c7d4d84ab7c62b0dded`，未重跑三端矩阵。下文另列 Mac 定向补测。独立脱敏表 `m1.same01/supplement01/readback.csv` 的 SHA-256 为 `02a29e202527566f6e85cb5733f248fd370df174283246d41232233213bc3723`。表内按原文件行号、端、命令、断言位置和判定条件追溯。12 行拆解三个专项结果，24 行对应标题选择，36 行对应六组中的相关检查，均不新增计数。原 `evidence/SHA256SUMS` 保持不变。补证目录的 `SHA256SUMS` 摘要为 `90220f89855c2c6edf5a374a3c25b9b0cff734fb0e8d811aabd9f314c7272f7c`。

原临时环境已清理。`extract.txt` 只保留部分输出，`local.csv` 的 PASS 不含原始 RPC 值。以下按留存脚本中到达 PASS 必经的断言和退出码说明读回结果。脚本摘要由本次 `inputs.sha256` 补记，不能独立证明执行时脚本逐字相同。脚本相对轮次根目录定位，Windows 目标取 `win/` 下对应文件。记录中的 M、L、W 来源参数分别为 darwin、linux、win32。

##### 单端故障点与六组覆盖边界

三端 `pnpm test:extended` 的 `offline::restore::restart` 均为 passed，见 `extended.csv` 第 22、93、166 行。对应被测版本 restart 和 Lost `f16e151dbdc9a8eb0adf1c7d4d84ab7c62b0dded:crates/macaron-cli/tests/projects/restore.rs`（L748-L996）。

- 入口定位。第 862～889 行核实 `listed=false` 时仍可按 ID 读取，旧轮数 0。原操作及目标 ID 一致、关联已核实且唯一 owner 指向该目标，重复确认复用。第 890～925 行在关联已送达分支另建同键 owner，RPC 查得 2 个。再确认退出 1，结果冻结，意图文件和原目标关联未变，未自动认领。未用列表不可见推断删除。
- 创建与注入。第 748～805、975～996 行逐一对创建、注入、关联模拟发送前断开和收到成功结果后丢弃应答，均核对故障已触发及首次冻结。第 927～965 行核对创建或注入不确定时仍冻结，撤权后拒读，重放旧确认不重连。第 806～889 行按关联发送前、后分别读到 0、1 个关联，复核后复用原目标与操作，最终仅 1 个关联。
- 六组只直接注入第二次关联发送前断开。运行 `node mixed.mjs read <来源>`，见 `relay.mjs` 第 14～16 行及 `extract.txt` 第 25、29、33、37、41、45 行。重试前后创建、注入各保持 2，关联由 1 补至 2。两个目标各自唯一归属，回环 3 项，重启读回 1 轮，续写项冻结后写入次数未增。未在每个跨端组合重复其余五个故障点，未模拟系统断电。

##### 表示选择、撤权及异库拒写

- 发布顺序。见 `extract.txt` 第 1～24 行及 `title.mjs` 第 62～83、89～138 行。每端分别以 mask、original 首发，用 `node title.mjs read <来源> <首发> <选择>`。同版业务相同且表示不同，续写后新版业务已变。指定 mask 时传该快照 ID，new 时不指定版本。预览与实际返回的快照 ID 一致，分别等于指定遮盖版和最新遮盖版，未替换或回退。两步均退出 1，实际结果 queryOnly，无确认、准备、目标 ID 或恢复意图。RPC 的活动和归档列表均空且无下一页，模型请求 0，库摘要不变。另两种选择核实原文写入、重复复用、唯一归属、回环 5 项及重启 1 轮。
- 六组各两种顺序执行 `node dual.mjs read <来源> <首发> new`。第 82～93 行断言默认预览选最新版，风险项仅查询，确认退出 1，仅独立项准备成功，按 ID 读回项目与目录。此处不以项目中存在独立目标推断风险项写入。
- 指定版本。六组各两种顺序执行 `node authorized.mjs read <来源> <首发> same`。第 96～123 行先拒读，授权后读回 2 轮。正文风险阻止模型写入，确认后无目标 ID。撤权后读取、重放旧授权、再次读取均退出 1，活动列表为空，归档摘要未变。
- RST-01。六组分别运行 `node selection.mjs read <来源>`。第 66～90 行另载有效异库，指定该副本预览和实际执行均退出 1。无恢复意图，两库摘要及配置未变。以正确来源恢复后显式重试，4 项均复用原目标 ID，并分别经 RPC 核对项目。

##### Mac 单端列表与多归属定向补测

独立从 `git archive f16e151dbdc9a8eb0adf1c7d4d84ab7c62b0dded` 解包，在 crates 运行 `cargo build --locked --release -p macaron-cli`。本次 Mac 重建 CLI SHA-256 为 `9ac606163f389a775090614f4e3c52baa27c3c84dfd84b8599afcef8b306d09a`。使用 Codex 0.180.0、独立项目与隔离主目录，执行 `node owner.mjs pack darwin`、`node owner.mjs read darwin`。首次取证配置了另一发布目录，转运的文件集为空，预览失败，不计通过。修正临时脚本的发布目录并断言文件集非空，重新发布 3、4 条两版，断源包 SHA-256 为 `487c2f210750658f201f62f57f910153f06704a5cfd61e664d2b5a24934cc436`。

最终两条命令均退出 0。入口定位 的列表缺失读回和多归属冻结保护通过。明确指出多归属的提示未满足，场景整体仍受阻。恢复旧版后 CLI 明示 `listed=false`、`discovery=readById`、`association=verified`。独立重启后用目标 ID 分别查询活动及归档 `thread/list`，均 0 条且无下一页。按 ID 读取项目、子目录正确，旧轮 0，唯一 owner 为该目标。经 RPC 另建同键关联，确认 owner 数为 2。再次确认恢复退出 1，`frozen=true`，原文为“关联载荷、归属或分页无法核实。”该提示未单列重复 owner。再查仍有 2 个 owner，原目标关联内容、旧轮数和归档摘要不变。

取证过程中先记录冻结，再以新隔离目标辨认提示并逐字断言，重复运行不累计。已清理明文包。见补证目录 `owner.log`、`pack.log` 及 `owner.sha256`，后者 SHA-256 为 `c0b4ae46c96d77a7c9d2bb5a2f06baf91298812f6a0d9f16f760e3c0514de69f`。此项不外推 Linux、Windows 的独立列表查询或逐字提示，也不改变六组统计。

### M1 多归属与重启读回 2026-12-27

**修复候选通过三端单端 入口定位 断言、Local 六组及 发布顺序 的 24 项选择验证。** 被测提交 `78685b9f4bb88a0b1287b8ffc44c0466b5eee06b`。「M1 同版」的多归属提示缺口在本候选关闭。所有来源、目标和构建均重新生成，旧结果不计入。未冻结主线，需求状态及汇总不变。

#### 入口定位 提示与独立读回

「M1 同版」只能报告关联载荷、归属或分页无法核实。现在正式快照恢复在完整分页中核实同键对应多个不同目标后，返回“同一关联键对应多个目标，已冻结写入，请核对原目标。”重复列出同一 ID、归属数据不完整或分页失败不能单独证明多目标，仍按原有未知状态拒写。未改变授权、持久化格式或自动修复条件。

- 三端常规测试 `owner_and_payload_must_be_unique_across_pages` 均通过，核对跨页不同目标、重复同一目标、不完整记录和分页循环。专项 `offline::restore::restart` 在 M、L、W 各运行 1 项通过。分别在创建、注入、关联发送前断开及丢弃成功应答，按「M1 同版」边界核对冻结及复用。新增断言检查多目标确认退出 1、提示语义、冻结且未准备，核对意图文件、目标关联、owner 列表与原目标旧轮数。
- 另在每端运行 `node owner.mjs read <本端来源>`，用本轮 3、4 条两版合成来源。恢复旧版后重启，按 ID 分别查活动及归档列表均为 0 且无下一页。CLI 返回 `listed=false`、`discovery=readById`、`association=verified`。RPC 按 ID 读回项目及子目录正确，旧轮 0，唯一 owner 为目标。
- 在隔离目标经 RPC 创建第二条会话并加同键关联，确认 owner 数为 2。再次确认恢复，三端均逐字核实上述提示、退出 1、`frozen=true`、`prepared=false`。独立读回仍为两个 owner，原目标关联内容、旧轮数和归档摘要未变。三个脚本均退出 0。此项为单端专项，不扩展为跨端逐格多归属注入。

#### 同版构建、失败和补验

从被测提交执行 `git archive --format=tar.gz`，源码包 SHA-256 为 `c1c47d1e81c8c820e8814e1bfa368c078e0f56f26e5b9ff3a0ab8930487627d9`。三端各自解包，核对 317 个文件的排序路径与内容，摘要均为 `21e31d0152cc91ce207e6f7e73e9f1868d8667a769c72e88db09adf72bb5e357`。阶段结束后再次核对一致。沿用「M1 同版」平台及工具版本，M 为 macOS，L 为 Ubuntu 容器，W 为 Windows 11，均 ARM64。Windows 使用独立离线依赖和 LLVM 工具。Guest Agent 仅调度和转运，W1 活动控制台中完整性、有效管理员权限为否，仍属管理员组。使用独立临时目录、CODEX_HOME、合成项目、回环模型和官方 App Server RPC。

- 开发时首次命令变量展开有误，未执行 Rust 检查。修正后编译发现 Result 别名歧义，改用显式类型。最终 `pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust` 及 Mac 定向 restart 均通过。
- 三端各运行 `pnpm install --frozen-lockfile`、`pnpm run ci`、`pnpm test:extended`。W 首次 CI 退出 101，`restricted` 在清除未知文件后未取得预览确认。临时目录只授予修改权限，不符合私有目录可继承完全控制要求。仅调整本轮 temp 和 output 对 W1 的 ACL，保留原日志，同版同身份重跑安装及 CI 退出 0，restricted 通过。三端最终安装、CI 和专项全部退出 0。仅 M 运行 Chromium。
- Rust 汇总通过及默认忽略分别为 M 266/71、L 264/72、W 265/71，含嵌套执行。每端仍有 5 个零测试目标，见 `zero.txt`，不计覆盖。Node 分别通过 32、31、31，L、W 各跳过浏览器 1 项。L 的两个 version 用例输出落在 web 标题之后，按测试定义归回 version。按「M1 同版」规则去重后并集 373，专项 208 通过、8 不适用已并入下表，父项不重复计数。

| 端 | 常规通过 | 补测通过 | 父项取证 | 不适用 | 失败或缺证 |
| --- | ---: | ---: | ---: | ---: | ---: |
| M | 297 | 66 | 5 | 5 | 0 |
| L | 294 | 64 | 5 | 10 | 0 |
| W | 295 | 63 | 5 | 10 | 0 |

#### 六组恢复与表示选择

沿用「M1 同版」命令和预期，每端独立发布两版 3/4 条及 100/101 条正式原文，断源后按摘要传入独立目标。逐组复核 14 项，包括单列的 portable 和 reopen 回归。

| 来源 | 自验 | 循环 | 百会话包 SHA-256 |
| --- | --- | --- | --- |
| M | M 14/14 | L 14/14 | `5c1bd49abb49779be5a92d32dd894ec846b16251acef3b933dda8ede79376944` |
| L | L 14/14 | W 14/14 | `d74457262466483d9108bf229e06ea66918fb3e7e693eca9c6d6abf4e5979aca` |
| W | W 14/14 | M 14/14 | `4f6e1e0c12a6763daa03c6aa8b6dd464680275e1112f1660d8985bf8a60aac53` |

- 发布与读回、默认遮盖、指定版本、发布顺序。三端两种发布顺序各四种选择。默认及指定原文写入后复用，回环 5 项，重启读回 1 轮。指定遮盖不替换，默认新版仅遮盖不回退，预览和执行均退出 1，无确认、意图、可见目标或模型请求，归档不变。六组均验证正文风险拒写，撤权后拒读及旧授权失效。
- 版本选择、补入缺项、重复恢复、外部来源、保持工作目录、恢复与重开。异库拒写、配置和两库不变。每组最新计划 101，固定旧版首次准备 99，补目录新增 1，再次执行新增 0。重启按 ID 读回 100 个目标及额外 21 条会话，核对项目、目录、两次回环续聊和新增轮，归档不变。
- 目标保护、关联中断、创建与注入、恢复中断、指定来源、资源与授权。六组均在第二次关联送达前断开，只补缺失关联。累计创建、注入均为 2，关联从 1 增至 2，续写项冻结。缺对象时其余 3 项准备，修复后 4 项复用。新版遮盖不取后缀，独立项准备 1。删除限计划层。未逐组合覆盖其他五个故障点。

#### 复核材料与限制

脱敏材料位于 `m1.eRGW9FT2/evidence`，`SHA256SUMS` 的 SHA-256 为 `bb54e3ef9ee90e7ce722fc15fa74447fc50f11085eb0a9fec1397111069616be`。三端 debug、release 摘要见各端 .bins，身份见 `identity.csv`，首轮失败与复跑见 `ci.txt`。用例与父项对应见 `cases.csv`、`extended.csv`。逐格来源、退出码及断言见 `local.csv`，另见 `readback.txt` 的三端列表、冻结提示、表示选择、拒写、重启和回环读回。取证脚本摘要见 `scripts.sha256`。已清理本轮明文传输包。未覆盖非管理员组 Windows 身份、真实模型、Desktop、同步回传及最终九组。

### 同库首次原文发布 2026-12-28

**范围与版本。** 回退续写、[重装](DEV-01-VERIFICATION.md#evidence-dev-01-01) 的 Local 单项目原文发布。基线 `5eb29c3e098f7bdf9d8393e25139b1f68eb7076d`，修复 `ece660673876a36499ec200e190976beed276d6c`。与原修复 `d38944a149c40bca770cd78ae9eccd76f826d761` 逐树比较，仅相差 17 份 Readiness 文证。四个 Rust 文件逐字节一致，构建输入、测试和依赖完全相同。三端独立构建的原源码包 SHA-256 为 `65b382ee0b8c19a4e461f4d17c35165d4c14aa9230d6f3754c46d9b8a6341341`。

**反例与修复。** A 已在库中发布。新设备 B 加入同库并另获读取许可后仍无原文确认项。旧实现将 A 的首次发布意图与 B 的本机校验值比较。将新增回归单独放入基线隔离源码包，在 Mac 运行下述定向命令，1 项失败，退出 101，停在授权后的预览。修复后，在写锁内核对已有设备引用、数据集、首版目录封口、各版快照与完成标记。保留原发布者的全局槽位，加入者的意图与封口按设备隔离。外来意图仅校验结构，不取得其他设备的本机比较密钥。无可验证首版单项目封口、残留未知命名对象等情况仍拒绝加入。未扩展 Git、S3 或批次入口。

**真实入口与读回。** 每端使用临时 HOME、独立 CODEX_HOME、合成项目、私有 Local 存储、官方 App Server RPC 和回环模型。三端各自运行 [joined_first_original](../../../crates/macaron/tests/restore/joining.rs)，以下断言均通过。

| 操作 | 预期与实测 |
|---|---|
| A 发布，B 换根恢复，重启续写 | B 不继承读取许可，无原文确认项。单独授权后 A 库文件未变，B 可预览 |
| 预览后损坏 A 清单 | 确认拒写，损坏现场逐文件相同。还原清单后重新预览并确认 |
| B 首次发布 | A 文件逐字节不变。由 B 身份与数据集独立推导引用名，读第 1 版目录，核对设备、快照、清单摘要及 B 目标线程 |
| C 逐条恢复 B 快照，重启续聊 | 目标 ID 与 B 不同。回环服务收到的请求含 A、B、C 标记各一次且顺序正确，库未改写 |
| 移除已发布 B 引用 | 未重新开放首次发布确认，库无新增写入 |

**执行。** macOS、Linux、Windows 均为 ARM64，Node 24.19.0、pnpm 12.15.0、Rust 1.99.1、Codex 0.180.0，构建并发 2。Windows 已核对 Guest Agent、活动控制台和 macaron 普通用户中完整性。三端在原修复上运行冻结安装、`pnpm run ci` 和 `pnpm test:extended`。下表只计两项相关专项，单位为毫秒。异库 `restore_chain` 单列，不能代替同库回归。

| 端 | 同库首次发布 | 异库连续换机 |
|---|---|---|
| macOS | 通过 3335 | 通过 5867 |
| Linux | 通过 3704 | 通过 3222 |
| Windows | 通过 7855 | 通过 18625 |

外部背景，仅说明浏览器验证边界，不计入本修复的通过依据。Mac 原系统 Chrome 面板测试曾因钥匙串提示异常退出。常规 CI 按默认环境通过。另在隔离修复版本 `475c444cc55afb2bfdbe95f719dd20f9164667f4` 用系统 Chrome 对面板和三个凭证入口各冷启动 4 轮，16 项通过，52 个浏览器主进程未检出相关钥匙串请求。此分支未包含浏览器改动，未重跑风险入口。Linux、Windows 不适用 Chromium。Windows 的 RustFS 1.0.7 为 x86_64 仿真，上述两项仅需本机 Local 与原生 Codex。

仅为开发验证。三台设备角色在每个系统内模拟，未跨端转运新候选，未核销同库回退、媒体、工具、压缩历史或同步回 A。待验收主责重新冻结并执行六组。

**独立分支复核。** 在修复提交上运行 Mac `pnpm run check:rust`、`pnpm run build:rust`、`pnpm run test:rust`，均退出 0。Rust 输出 266 项通过，含嵌套子进程 publication::reopen 1 项，常规 265 项。默认忽略 72 项，失败 0。三个文档测试目标、app-server 库和 CLI main 共 5 个零测试目标。另在 crates 目录指定隔离的 LA03_CODEX，执行 `cargo test --locked -p macaron-cli --test projects -- --ignored --exact offline::restore::joined_first_original`，1 项通过，65 项被筛除。debug CLI SHA-256 为 `cc5feeb0b7a6cc93d8c5d954699c882a06f044b09c91536a03c2f73aec6e0299`。原修复三端全量 CI 均通过，Mac 与 Linux 专项分别通过 72 和 70 项，另有 1 和 3 项不适用。Windows 专项只引用上表两条已完成记录，不以进行中的整套结果判定本次修复。

#### 同库三端读回索引

固定证据提交 `543ca9102ae99e8acbd48f454a80cfd0dd1f770a` 相对独立修复 `ece660673876a36499ec200e190976beed276d6c` 只增加四份文证。CURRENT-READINESS 的 DEV-01 和 RST-04 两行、evidence/INDEX 的同库条目、DEV-01-VERIFICATION 的当前结论均指向本文件第 16 轮。此次补录仅调整索引和文证。原三端构建、独立修复及证据提交的 crates 树均为 `740d0694204498cec1e7f2f58dd2b255bfe27f36`，含回归文件 restore.rs 的 Git 对象 `3f5a43784567c70d6015716ef8345ece779fdcbb`。除 Readiness 外逐树无差异。

回读三端专项输出，完整用例名均为 `offline::restore::joined_first_original`，状态均为 `passed`。每行是一端独立的 A 原发布者、B 新设备、C 再次换机。下表按该用例实际执行的必经断言列出读回，未保存原文或真实标识。

| 平台 | 重装 A 历史及引用 | 重装 B 新引用 | 损坏拒写 | 丢失 B 引用 | 回退续写 C 续聊请求 |
|---|---|---|---|---|---|
| darwin | 全部原文件逐字节一致 | B 设备第 1 版，清单摘要与目标线程匹配 | 损坏前的确认被拒，损坏后文件集不变 | 无确认项，文件集不变 | 新目标，A、B、C 各 1 次且有序 |
| linux | 全部原文件逐字节一致 | B 设备第 1 版，清单摘要与目标线程匹配 | 损坏前的确认被拒，损坏后文件集不变 | 无确认项，文件集不变 | 新目标，A、B、C 各 1 次且有序 |
| win32 | 全部原文件逐字节一致 | B 设备第 1 版，清单摘要与目标线程匹配 | 损坏前的确认被拒，损坏后文件集不变 | 无确认项，文件集不变 | 新目标，A、B、C 各 1 次且有序 |

<a id="evidence-rst-04-02"></a>

## RST-04-02 定位当前入口

见[双平台文本目标 ID 重开](#local-双向迁移与真实模型续聊-2026-12-28)。

<a id="evidence-rst-04-03"></a>

## RST-04-03 重启定位

### 同库竞争与中断恢复 2026-12-28

**版本与范围。** 回退续写、重装。第 16 轮的原三端提交未推送，无法通过远端独立核对。本轮以已推送的 `74b4ff4d05f8dd770ae566d7d80357a5b533b7bb` 为基线，三端重新构建同一源码并执行加固后的同库测试。无需取得旧分支即可复核。

1. `git archive --format=tar.gz 74b4ff4d05f8dd770ae566d7d80357a5b533b7bb` 的本次传输包 SHA-256 为 `25f080436323b9f5ddf4c4b2c159c762b97bc46f477706980bccf96d96838d48`。三端解包后只替换 [restore.rs](../../../crates/macaron/tests/restore/restart.rs)，该文件实际 SHA-256 均为 `e6a04f18145e03591c0c0e356b1d0c2bf8c06658f3bf6c5a43e96634e8ba39ae`。
2. 该输入对应提交 `7a2bb8a37b07ece63c3424d9ec6732350685676f`。用 `git diff --name-only 74b4ff4 7a2bb8a` 核对唯一差异，`git show 7a2bb8a:crates/macaron-cli/tests/projects/restore.rs | shasum -a 256` 核对文件。crates 树为 `88577765526142fbb9f84e55d45c2b7bbcbf09a8`，测试文件对象为 `a0817ddb3956aebbe4d1f1abe38f9a36afbb8a95`。产品代码、依赖和入口未改。
3. 沿用「同库首次原文发布」工具版本和身份约束，独立临时样本、官方 App Server RPC、合成线程和回环模型。Windows 活动控制台 macaron，LIMITED、中完整性。三端在 crates 目录指定 LA03_CODEX，执行 `cargo test --locked -p macaron-cli --test projects -- --ignored --exact offline::restore::joined_first_original --nocapture`。Mac 开发时首次取错切库后的日志路径，测试自身报文件不存在，改为按数据集定位后复验。未触发浏览器或重跑整套 CI。

**三端实测与独立读回。** 每端均为同一项扩展后的自动回归，1 通过、0 失败、0 忽略、65 筛除。每端输出 `joined initial publications: 1`。下表摘要均为 SHA-256。

| ARM64 平台 | 用例耗时 | debug CLI | projects 测试程序 |
|---|---|---|---|
| macOS | 5.90 s | `f8d43f2a7ad9e1e235b975ed27783f3bcf619605fcd1af869a36f46b46dbf1e2` | `bb40c06a6934f46d3e3f8b9330990b8f120ea444df73b796339cb405703682fe` |
| Linux | 4.27 s | `06260fe8bb30c876015ac82eec0a8f5d2b91ff213a5eb9235787d33c90d2b4d0` | `11175ca66ac5f3ff426a8045c3daebfceaa1159a9188c2c44e760f702c989879` |
| Windows | 19.06 s | `1ba8e738d652ba7e650395466539655450c571d30e625e3634bfd3d1c5bcdf57` | `e5f56e2b80ed0db8e83d4f7cf49b121185b7707a0e507d271c27d255db93c6ea` |

三端均先通过[原 A、B、C 五项读回](#同库三端读回索引)，并分别在同一个物理库验证下列边界。

| 场景 | 三端一致的实测与判据 |
|---|---|
| 重装 同库竞争 | A、B 已有历史，D、E 各自绑定项目后启动两个 CLI 确认进程，再等候两者。一次成功，另一次退出 1。仅在状态非 unknown、设备引用和意图均不存在、本机发布日志不存在后，重新预览并确认。最终 D、E 名称不同，各只有第 1 版。直接读取封口与目录摘要、设备 ID、快照、清单摘要及所属线程，均对应本设备。A、B 原有文件逐字节不变 |
| 重装 引用更新前中断 | 由真实首次发布结果复原持久化边界，保留 B 封口与未决日志，移走完成标记和 B 引用。预览无确认项，引用仍缺失，封口、文件集合及日志原样保留。没有重发未知写入 |
| 重装 引用更新后中断 | B 引用第 1 版，封口与目录对象摘要一致。移除末尾 129 字节 Published 帧，分别模拟损坏完成标记、缺标记且错用 A 日志、缺标记且截断 B 日志。三种情况拒写，逐次核对引用、封口、日志和全库文件不变 |
| 回退续写、重装 恢复及旧确认重放 | 恢复 B 的匹配未决记录，结果 verified，快照 ID 不变，缺失完成标记按原字节补回。再次使用旧确认返回原快照、changed=false，完整日志和全库文件与中断前相同，引用及封口不变 |

中断通过重建边界文件模拟，未模拟物理掉电。竞争结果限于本轮两个进程，未作长时间压力测试。结论限于各操作系统内部的同库开发回归，未核销跨端或正式 M2。

#### 拒写状态补测

首次静态复审核对到只验证了拒写及文件不变，未区分返回状态。补充提交 `3770a5c262e475e04b6d7301e714620bee7dab90`，crates 树 `da02d2580434347c954c04f6f8faafbe75fb314a`。在上述同源包中仅以本提交的 restore.rs 替换上一版，三端 SHA-256 均为 `e41578191eaec16f4bb7383e9f1aac9a77f1ea028b9ec88db3e361fdd7699b0d`。同命令完整重做本轮专项，三端分别 1 通过、0 失败、0 忽略、65 筛除。每端首次竞争成功数仍为 1，CLI 摘要与上表一致。以下为最终测试程序 SHA-256。

| 平台 | 耗时 | projects |
|---|---|---|
| macOS | 6.12 s | `c2bae5cebe125f71443fda345bc271bb28e4d4fc3e51781cd40395208c36e07f` |
| Linux | 3.34 s | `6597ea05157572e4132b03328e8c0d17d80db9b9eac5e01a52dfe2e985e9407b` |
| Windows | 15.32 s | `f08d3735309b69e38c74ef5537f01b1067e22c278a34819aa2b87d3143e44ebf` |

每端均断言引用缺失且有未决记录、完成标记损坏、错用 A 日志三种情况的 `data.publicationStatus` 为 `unknown`。截断日志无法解码，返回错误且无该字段，单列为损坏拒写。四种情况均退出 1、无确认项，引用、封口、日志和全库文件相对各自故障现场保持不变。匹配日志补回后状态为 `verified`，再次使用旧确认无新增版本。

#### 同库逐阶段摘要

第 17 轮前两次实测保留了逐文件断言结论，但未留存可逐阶段比对的摘要。本次重新生成独立合成样本，以下数据仅来自本次运行。生产代码与已推送的 `74b4ff4d05f8dd770ae566d7d80357a5b533b7bb` 一致。用 `git diff 74b4ff4 9411765 -- . ':!docs/40-readiness' ':!crates/macaron-cli/tests/projects/restore.rs'` 核对无其他差异。

- 从 `a17dce313a8ee10c71a921de3986110c1120d9b9` 执行 `git archive --format=tar.gz`，包 SHA-256 为 `f9a0749545920f71934696cf9ca92fa34ddf94bcdc3a2702de2666de2a676ff5`。三端新目录中只更新 restore.rs，实测文件 SHA-256 均为 `caae457dfbca5bee2dde6e96067589cbb070e03b6c92f70d87e29363fd6cd2d7`。
- 最终被测提交 `94117654da6aa5cf77fc818e1a6abc85224b19c0`，crates 树 `02cb124a9953104f7e5c2eb0b925986ad7507732`，测试文件对象 `07f206f7fea2cb4d106b66fd7b7f331fcc78c1af`。相对 a17dce3 仅新增该测试文件的取证输出。后续文证不参与构建。
- 各端按本轮定向命令独立构建并执行。设置 `MACARON_JOINED_EVIDENCE=1`，不指定 ENT_BIN。测试内对实际启动路径 `CARGO_BIN_EXE_macaron` 读文件计算 SHA-256，外部再核对同一 debug CLI 及 projects 程序。以下 `cli` 行包含系统、包版本及实际 CLI 摘要。三端均为 ARM64、Rust 1.99.1、官方 Codex 0.180.0。
- 下列文本块为按运行顺序保留的脱敏日志，用 UTF-8、LF、末行换行计算 SHA-256。每个阶段的列依次为阶段名、B 数据集发布日志摘要、B 首版封口摘要、B 引用文件摘要、目录对象摘要、库文件数及全库清单摘要。缺失引用记为短横线。清单按路径排序，对文件名与内容 SHA-256 组成的二元组数组进行 JSON 序列化后取 SHA-256。仅记录摘要，无路径、标识或内容明文。
- `damaged`、`pre`、`foreign` 分别为完成标记损坏、引用未写入、错用 A 日志，均断言 unknown。`truncated` 为日志截断，断言错误且状态字段缺失。四组 before 与 after 各自相等。`pending` 为合法 B 未决记录，`repaired` 和 `replayed` 逐列等于 `committed`。本轮仅补充同机开发实测，不覆盖跨端验收或压力测试。

**mac-joined.log** · projects SHA-256 `e5da13ddb127d81c6a9883eec7735925ab0e2914403c642321fc386937415935` · 日志 SHA-256 `ff1f25977ddf4169b9ce21b90c8a13fddca684b951abb222fda6200c59713ace`

```text
JOIN cli macos 0.1.0-dev 4f4560c2dd86b6d4184380207588202aedf254e2e8bd70759408a5d8efd54933
JOIN committed 16b8d6d63830d9a124bbc68236f6dbd40c92d888aa595a9bce357b3fcefd9e18 b1bfb1591eb151a37e4061901770479edfed9b5429530a5f47df40abc7fd2a22 15395dd697957914fec6decac0fb72af2860693e9bc4d8ba26cfd83aca9c3830 2ca478b86c08fcf17059f9906587b7b0289d09d5a98a7bc601c474cbbecd17ba 30 d75362fc7f4d4ce33c487b5f65822d9ac65611712e2644c72a88b1d57adc7e66
JOIN damaged-before a4291c1ed05313757b2caa39e1f8856467b3f26679f14e556b2fa59af417a4a0 b1bfb1591eb151a37e4061901770479edfed9b5429530a5f47df40abc7fd2a22 15395dd697957914fec6decac0fb72af2860693e9bc4d8ba26cfd83aca9c3830 2ca478b86c08fcf17059f9906587b7b0289d09d5a98a7bc601c474cbbecd17ba 30 90a59aa7b34cd80024161d317d1e7c0a4ba2fb3a4baa0f1071639fc0145a85d6
JOIN damaged-after a4291c1ed05313757b2caa39e1f8856467b3f26679f14e556b2fa59af417a4a0 b1bfb1591eb151a37e4061901770479edfed9b5429530a5f47df40abc7fd2a22 15395dd697957914fec6decac0fb72af2860693e9bc4d8ba26cfd83aca9c3830 2ca478b86c08fcf17059f9906587b7b0289d09d5a98a7bc601c474cbbecd17ba 30 90a59aa7b34cd80024161d317d1e7c0a4ba2fb3a4baa0f1071639fc0145a85d6
JOIN pre-before a4291c1ed05313757b2caa39e1f8856467b3f26679f14e556b2fa59af417a4a0 b1bfb1591eb151a37e4061901770479edfed9b5429530a5f47df40abc7fd2a22 - 2ca478b86c08fcf17059f9906587b7b0289d09d5a98a7bc601c474cbbecd17ba 28 5dbbe77bda16ddc10617e442234c2294900c7ea316bc61d7a7a7e52495a706d2
JOIN pre-after a4291c1ed05313757b2caa39e1f8856467b3f26679f14e556b2fa59af417a4a0 b1bfb1591eb151a37e4061901770479edfed9b5429530a5f47df40abc7fd2a22 - 2ca478b86c08fcf17059f9906587b7b0289d09d5a98a7bc601c474cbbecd17ba 28 5dbbe77bda16ddc10617e442234c2294900c7ea316bc61d7a7a7e52495a706d2
JOIN foreign-before 80894b6df90df17bb12ffcf38239f3d71d227c9046c817d3077e3e81a896e57c b1bfb1591eb151a37e4061901770479edfed9b5429530a5f47df40abc7fd2a22 15395dd697957914fec6decac0fb72af2860693e9bc4d8ba26cfd83aca9c3830 2ca478b86c08fcf17059f9906587b7b0289d09d5a98a7bc601c474cbbecd17ba 29 b0f2cbb7e27a7b124ce1bd975773ec0aae157e4b1b14bdd633cb8375f7257981
JOIN foreign-after 80894b6df90df17bb12ffcf38239f3d71d227c9046c817d3077e3e81a896e57c b1bfb1591eb151a37e4061901770479edfed9b5429530a5f47df40abc7fd2a22 15395dd697957914fec6decac0fb72af2860693e9bc4d8ba26cfd83aca9c3830 2ca478b86c08fcf17059f9906587b7b0289d09d5a98a7bc601c474cbbecd17ba 29 b0f2cbb7e27a7b124ce1bd975773ec0aae157e4b1b14bdd633cb8375f7257981
JOIN truncated-before 0b9f2a5b552607f6b4c5e099e6969235a666a29a35a5a1159a701448ba49ac13 b1bfb1591eb151a37e4061901770479edfed9b5429530a5f47df40abc7fd2a22 15395dd697957914fec6decac0fb72af2860693e9bc4d8ba26cfd83aca9c3830 2ca478b86c08fcf17059f9906587b7b0289d09d5a98a7bc601c474cbbecd17ba 29 b0f2cbb7e27a7b124ce1bd975773ec0aae157e4b1b14bdd633cb8375f7257981
JOIN truncated-after 0b9f2a5b552607f6b4c5e099e6969235a666a29a35a5a1159a701448ba49ac13 b1bfb1591eb151a37e4061901770479edfed9b5429530a5f47df40abc7fd2a22 15395dd697957914fec6decac0fb72af2860693e9bc4d8ba26cfd83aca9c3830 2ca478b86c08fcf17059f9906587b7b0289d09d5a98a7bc601c474cbbecd17ba 29 b0f2cbb7e27a7b124ce1bd975773ec0aae157e4b1b14bdd633cb8375f7257981
JOIN pending a4291c1ed05313757b2caa39e1f8856467b3f26679f14e556b2fa59af417a4a0 b1bfb1591eb151a37e4061901770479edfed9b5429530a5f47df40abc7fd2a22 15395dd697957914fec6decac0fb72af2860693e9bc4d8ba26cfd83aca9c3830 2ca478b86c08fcf17059f9906587b7b0289d09d5a98a7bc601c474cbbecd17ba 29 b0f2cbb7e27a7b124ce1bd975773ec0aae157e4b1b14bdd633cb8375f7257981
JOIN repaired 16b8d6d63830d9a124bbc68236f6dbd40c92d888aa595a9bce357b3fcefd9e18 b1bfb1591eb151a37e4061901770479edfed9b5429530a5f47df40abc7fd2a22 15395dd697957914fec6decac0fb72af2860693e9bc4d8ba26cfd83aca9c3830 2ca478b86c08fcf17059f9906587b7b0289d09d5a98a7bc601c474cbbecd17ba 30 d75362fc7f4d4ce33c487b5f65822d9ac65611712e2644c72a88b1d57adc7e66
JOIN replayed 16b8d6d63830d9a124bbc68236f6dbd40c92d888aa595a9bce357b3fcefd9e18 b1bfb1591eb151a37e4061901770479edfed9b5429530a5f47df40abc7fd2a22 15395dd697957914fec6decac0fb72af2860693e9bc4d8ba26cfd83aca9c3830 2ca478b86c08fcf17059f9906587b7b0289d09d5a98a7bc601c474cbbecd17ba 30 d75362fc7f4d4ce33c487b5f65822d9ac65611712e2644c72a88b1d57adc7e66
joined initial publications: 1
test offline::restore::joined_first_original ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 65 filtered out; finished in 7.48s
```

**linux-joined.log** · projects SHA-256 `233c9175c5432e0364c34d45c05a1da0f71951c031e2e66c42c97506f9c45cd2` · 日志 SHA-256 `202907d2d1b812b1593312a77e787f65a2f706064c00c336047da0997c1e3776`

```text
JOIN cli linux 0.1.0-dev 06260fe8bb30c876015ac82eec0a8f5d2b91ff213a5eb9235787d33c90d2b4d0
JOIN committed 21556cfd4c574e9de21b390dc6a71fb3a994c93983e4256f460ee976a99181b5 0649efc032d905912e5ec97d61c2ae7063a7c34bbad957c00c3a99b48983d923 cedab063e8b67c86e33a177e252c96fc0ffb7481296173667331632d516275d4 42da2c6d48cb3e8bf3f9ac0977321c7c85cad7909684fd413f2792b236a34354 30 b9af071a9dd15adf2e7efff101de451eb6eb1bfc4ad08179e2263122fd88a14b
JOIN damaged-before f1b6d8522a64ad376c10850fd9c844b85248136d33a6c88fccce49fdbaa81746 0649efc032d905912e5ec97d61c2ae7063a7c34bbad957c00c3a99b48983d923 cedab063e8b67c86e33a177e252c96fc0ffb7481296173667331632d516275d4 42da2c6d48cb3e8bf3f9ac0977321c7c85cad7909684fd413f2792b236a34354 30 7a76246bdcf266bed440e25bb8a5dc444259bffecec0d0f25f5cfe97ad6baca7
JOIN damaged-after f1b6d8522a64ad376c10850fd9c844b85248136d33a6c88fccce49fdbaa81746 0649efc032d905912e5ec97d61c2ae7063a7c34bbad957c00c3a99b48983d923 cedab063e8b67c86e33a177e252c96fc0ffb7481296173667331632d516275d4 42da2c6d48cb3e8bf3f9ac0977321c7c85cad7909684fd413f2792b236a34354 30 7a76246bdcf266bed440e25bb8a5dc444259bffecec0d0f25f5cfe97ad6baca7
JOIN pre-before f1b6d8522a64ad376c10850fd9c844b85248136d33a6c88fccce49fdbaa81746 0649efc032d905912e5ec97d61c2ae7063a7c34bbad957c00c3a99b48983d923 - 42da2c6d48cb3e8bf3f9ac0977321c7c85cad7909684fd413f2792b236a34354 28 227ded8f60c88335aa9b2f8f0b5ad9f6459d8cdb6cc2c213a41e6d04feeee509
JOIN pre-after f1b6d8522a64ad376c10850fd9c844b85248136d33a6c88fccce49fdbaa81746 0649efc032d905912e5ec97d61c2ae7063a7c34bbad957c00c3a99b48983d923 - 42da2c6d48cb3e8bf3f9ac0977321c7c85cad7909684fd413f2792b236a34354 28 227ded8f60c88335aa9b2f8f0b5ad9f6459d8cdb6cc2c213a41e6d04feeee509
JOIN foreign-before f5aa943be02cb125a782cc2c157067592df6a9b093bbb6ee1b5f761095186be0 0649efc032d905912e5ec97d61c2ae7063a7c34bbad957c00c3a99b48983d923 cedab063e8b67c86e33a177e252c96fc0ffb7481296173667331632d516275d4 42da2c6d48cb3e8bf3f9ac0977321c7c85cad7909684fd413f2792b236a34354 29 e060962bbd805b04c64d7c9ad829e026045d0734df25ea6e5ff41cc017edc6a3
JOIN foreign-after f5aa943be02cb125a782cc2c157067592df6a9b093bbb6ee1b5f761095186be0 0649efc032d905912e5ec97d61c2ae7063a7c34bbad957c00c3a99b48983d923 cedab063e8b67c86e33a177e252c96fc0ffb7481296173667331632d516275d4 42da2c6d48cb3e8bf3f9ac0977321c7c85cad7909684fd413f2792b236a34354 29 e060962bbd805b04c64d7c9ad829e026045d0734df25ea6e5ff41cc017edc6a3
JOIN truncated-before b06398354735e2582160bbad934bc010876c463281b4e001f68124edef038af2 0649efc032d905912e5ec97d61c2ae7063a7c34bbad957c00c3a99b48983d923 cedab063e8b67c86e33a177e252c96fc0ffb7481296173667331632d516275d4 42da2c6d48cb3e8bf3f9ac0977321c7c85cad7909684fd413f2792b236a34354 29 e060962bbd805b04c64d7c9ad829e026045d0734df25ea6e5ff41cc017edc6a3
JOIN truncated-after b06398354735e2582160bbad934bc010876c463281b4e001f68124edef038af2 0649efc032d905912e5ec97d61c2ae7063a7c34bbad957c00c3a99b48983d923 cedab063e8b67c86e33a177e252c96fc0ffb7481296173667331632d516275d4 42da2c6d48cb3e8bf3f9ac0977321c7c85cad7909684fd413f2792b236a34354 29 e060962bbd805b04c64d7c9ad829e026045d0734df25ea6e5ff41cc017edc6a3
JOIN pending f1b6d8522a64ad376c10850fd9c844b85248136d33a6c88fccce49fdbaa81746 0649efc032d905912e5ec97d61c2ae7063a7c34bbad957c00c3a99b48983d923 cedab063e8b67c86e33a177e252c96fc0ffb7481296173667331632d516275d4 42da2c6d48cb3e8bf3f9ac0977321c7c85cad7909684fd413f2792b236a34354 29 e060962bbd805b04c64d7c9ad829e026045d0734df25ea6e5ff41cc017edc6a3
JOIN repaired 21556cfd4c574e9de21b390dc6a71fb3a994c93983e4256f460ee976a99181b5 0649efc032d905912e5ec97d61c2ae7063a7c34bbad957c00c3a99b48983d923 cedab063e8b67c86e33a177e252c96fc0ffb7481296173667331632d516275d4 42da2c6d48cb3e8bf3f9ac0977321c7c85cad7909684fd413f2792b236a34354 30 b9af071a9dd15adf2e7efff101de451eb6eb1bfc4ad08179e2263122fd88a14b
JOIN replayed 21556cfd4c574e9de21b390dc6a71fb3a994c93983e4256f460ee976a99181b5 0649efc032d905912e5ec97d61c2ae7063a7c34bbad957c00c3a99b48983d923 cedab063e8b67c86e33a177e252c96fc0ffb7481296173667331632d516275d4 42da2c6d48cb3e8bf3f9ac0977321c7c85cad7909684fd413f2792b236a34354 30 b9af071a9dd15adf2e7efff101de451eb6eb1bfc4ad08179e2263122fd88a14b
joined initial publications: 1
test offline::restore::joined_first_original ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 65 filtered out; finished in 11.30s
```

**windows-joined.log** · projects SHA-256 `81f72c438eb93f6898a16aa82b4c1559a037e216edd622c32c2a0c4b8851e715` · 日志 SHA-256 `c3e3f793e53584dd1ed4fb2473806186b59a62750dd06d09347d0196d208c986`

```text
JOIN cli windows 0.1.0-dev 36ae9ae3bbfdf1d7175625cbeb008707c178ed97008b4f756b92e0ed9d0014d8
JOIN committed 405f4b6e11dfea808fc762b3f7811a94d765dac7c1a3b9f75dd0d891a2dfdd31 53f91d0618987078dc32929b5e3d1f7f637968ee186fd8f12645129a462b5e7a 1c19a15b13cbce17409ac27449cf790e6c25e080f2d4b4d5d731c731198502ab 0e2a3d866754c1594132148460bb13e7d5df668952b183c95d798e15ec2d615c 30 3cdbdcdc7d429adf476f8529e1b38a41d7eebd1a52d33ef3f20a26a6886d4abc
JOIN damaged-before 0878129af61a091f4ce30d914e23008645077b4b56582e142e525b6f67d9ec69 53f91d0618987078dc32929b5e3d1f7f637968ee186fd8f12645129a462b5e7a 1c19a15b13cbce17409ac27449cf790e6c25e080f2d4b4d5d731c731198502ab 0e2a3d866754c1594132148460bb13e7d5df668952b183c95d798e15ec2d615c 30 8153a5bb02e67bcaccf2b741af26f60b9fb70a35ab185cbd1702a4876f50072a
JOIN damaged-after 0878129af61a091f4ce30d914e23008645077b4b56582e142e525b6f67d9ec69 53f91d0618987078dc32929b5e3d1f7f637968ee186fd8f12645129a462b5e7a 1c19a15b13cbce17409ac27449cf790e6c25e080f2d4b4d5d731c731198502ab 0e2a3d866754c1594132148460bb13e7d5df668952b183c95d798e15ec2d615c 30 8153a5bb02e67bcaccf2b741af26f60b9fb70a35ab185cbd1702a4876f50072a
JOIN pre-before 0878129af61a091f4ce30d914e23008645077b4b56582e142e525b6f67d9ec69 53f91d0618987078dc32929b5e3d1f7f637968ee186fd8f12645129a462b5e7a - 0e2a3d866754c1594132148460bb13e7d5df668952b183c95d798e15ec2d615c 28 9394b4cde881c6c27516e2175cdff5d0a152e4eb0d559a6101e92b9427e89172
JOIN pre-after 0878129af61a091f4ce30d914e23008645077b4b56582e142e525b6f67d9ec69 53f91d0618987078dc32929b5e3d1f7f637968ee186fd8f12645129a462b5e7a - 0e2a3d866754c1594132148460bb13e7d5df668952b183c95d798e15ec2d615c 28 9394b4cde881c6c27516e2175cdff5d0a152e4eb0d559a6101e92b9427e89172
JOIN foreign-before ded26499abce0cefd5cc701dea36c308a426edcb1ddb63b33d47df0b16ea833b 53f91d0618987078dc32929b5e3d1f7f637968ee186fd8f12645129a462b5e7a 1c19a15b13cbce17409ac27449cf790e6c25e080f2d4b4d5d731c731198502ab 0e2a3d866754c1594132148460bb13e7d5df668952b183c95d798e15ec2d615c 29 a69f4232c9bcde3c31eee67f6693c9a59e28d881864a76a912d6fffbb6b3ebbb
JOIN foreign-after ded26499abce0cefd5cc701dea36c308a426edcb1ddb63b33d47df0b16ea833b 53f91d0618987078dc32929b5e3d1f7f637968ee186fd8f12645129a462b5e7a 1c19a15b13cbce17409ac27449cf790e6c25e080f2d4b4d5d731c731198502ab 0e2a3d866754c1594132148460bb13e7d5df668952b183c95d798e15ec2d615c 29 a69f4232c9bcde3c31eee67f6693c9a59e28d881864a76a912d6fffbb6b3ebbb
JOIN truncated-before 209f31552d5a7eee910edb7799342451aa384a778d0507afc02403326a8ae818 53f91d0618987078dc32929b5e3d1f7f637968ee186fd8f12645129a462b5e7a 1c19a15b13cbce17409ac27449cf790e6c25e080f2d4b4d5d731c731198502ab 0e2a3d866754c1594132148460bb13e7d5df668952b183c95d798e15ec2d615c 29 a69f4232c9bcde3c31eee67f6693c9a59e28d881864a76a912d6fffbb6b3ebbb
JOIN truncated-after 209f31552d5a7eee910edb7799342451aa384a778d0507afc02403326a8ae818 53f91d0618987078dc32929b5e3d1f7f637968ee186fd8f12645129a462b5e7a 1c19a15b13cbce17409ac27449cf790e6c25e080f2d4b4d5d731c731198502ab 0e2a3d866754c1594132148460bb13e7d5df668952b183c95d798e15ec2d615c 29 a69f4232c9bcde3c31eee67f6693c9a59e28d881864a76a912d6fffbb6b3ebbb
JOIN pending 0878129af61a091f4ce30d914e23008645077b4b56582e142e525b6f67d9ec69 53f91d0618987078dc32929b5e3d1f7f637968ee186fd8f12645129a462b5e7a 1c19a15b13cbce17409ac27449cf790e6c25e080f2d4b4d5d731c731198502ab 0e2a3d866754c1594132148460bb13e7d5df668952b183c95d798e15ec2d615c 29 a69f4232c9bcde3c31eee67f6693c9a59e28d881864a76a912d6fffbb6b3ebbb
JOIN repaired 405f4b6e11dfea808fc762b3f7811a94d765dac7c1a3b9f75dd0d891a2dfdd31 53f91d0618987078dc32929b5e3d1f7f637968ee186fd8f12645129a462b5e7a 1c19a15b13cbce17409ac27449cf790e6c25e080f2d4b4d5d731c731198502ab 0e2a3d866754c1594132148460bb13e7d5df668952b183c95d798e15ec2d615c 30 3cdbdcdc7d429adf476f8529e1b38a41d7eebd1a52d33ef3f20a26a6886d4abc
JOIN replayed 405f4b6e11dfea808fc762b3f7811a94d765dac7c1a3b9f75dd0d891a2dfdd31 53f91d0618987078dc32929b5e3d1f7f637968ee186fd8f12645129a462b5e7a 1c19a15b13cbce17409ac27449cf790e6c25e080f2d4b4d5d731c731198502ab 0e2a3d866754c1594132148460bb13e7d5df668952b183c95d798e15ec2d615c 30 3cdbdcdc7d429adf476f8529e1b38a41d7eebd1a52d33ef3f20a26a6886d4abc
joined initial publications: 1
test offline::restore::joined_first_original ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 65 filtered out; finished in 15.46s
```

#### 首发槽位与适用边界

静态复核曾提出“库里只有设备专属意图和封口时新加入被拒”。核对 [Local 初始化与对象寻址](../../../crates/macaron-adapters/src/storage/local.rs) 和 [设备槽位选择](../../../crates/macaron-runtime/src/backup/formal/joined.rs) 的全部调用后，保留该拒写条件。

- 设备引用从首发起就有设备名。意图和封口的命名规则不同。新开 Local 的 branch 为空，首发前没有设备引用，`refs.is_empty()` 直接返回，未调用 `select_branch`。因此初始 A 始终使用全局意图和封口，即使使用修复后的 CLI 初始化也一样。
- 只有 joined.rs 调用 `select_branch`。其中已有本机引用的分支仅重选已存在的专属槽位。新加入的分支必须先证明全局封口与一个有效设备首版匹配，且逐一验证其余已发布设备的专属封口。两条路径均不会把 A 的全局槽位迁移成专属槽位或移除 A 引用。
- 三端本轮真实写入顺序是 A 全局首发、B 专属首发、D 和 E 在 A 与 B 都存在的状态竞争。B 的专属封口直接读回并与目录比对。D、E 分别发布成功也经过对 B 专属槽位的验证，原 A、B 文件均不变。最终移除 B 引用后拒写。三端日志记录 B 的中断及恢复，D、E 归属由同一用例的后续断言核对。
- 仅余专属槽位而无全局首发设备不能由上述正常发布流程产生。缺少初始归属证明时拒绝加入，未测试手工改写全库槽位或引入其他格式的迁移，不以此推断此类库可写。

### 已发布设备批次复验 2026-12-28

#### 回退续写、重装 同库发布后的项目操作

PR #80 的 P2（评论 5067402776） 暴露了「同库竞争与中断恢复」的遗漏。在 `7e770152d37dd1ed26b87cf8e82658126be1d2f5` 的生产代码上加回归断言，Mac 定向 1 例失败。B 已加入 A 的 Local 库并发布首版，执行动态 `backup --dry-run` 预期退出 0，实得 1（备份未完成）。批次处理读取 A 的全局意图来校验 B。最初用单项目预览验证损坏拒写的断言也失败了，该入口仅做本机预览，已分开验证。修复只在批次分流已有本设备目录时恢复已有槽位，沿用原意图校验，不从批次创建新设备槽位。

三端分别解开 `git archive --format=tar.gz 14c7cd40256554ddaf4791f7d2aa5c43c40e7e92` 的同一产物，SHA-256 为 `0198d9eba1cea71b7471c76e7a1c48213a19425f93aacf7878a820a63c0d4e47`。crates 树 `e540aa4fc758865d365def051d1b188ccf4809b0`，restore.rs 对象 `91e1a05c956a954560c50a3fc58a1148c71cabe8`。均为 ARM64，Node 24.19.0、pnpm 12.15.0、Rust 1.99.1、Codex 0.180.0。Windows Guest Agent 可用，活动控制台 1 的 macaron LIMITED、中等完整性，lane-rust 优先。各端新建隔离 HOME、临时目录及独立 CODEX_HOME，合成样本、官方 RPC 和回环模型。CARGO_BUILD_JOBS=2、MACARON_JOINED_EVIDENCE=1、LA03_CODEX 指向指定二进制，在 crates/ 执行以下命令独立构建和复验。

```sh
cargo test --locked -p macaron-cli --test projects -- --ignored --exact offline::restore::joined_first_original --nocapture
```

- B 首发前，动态预览、动态原文备份和归档均退出 1，无确认、无发布日志，库文件不变。单项目首发后复跑「同库竞争与中断恢复」同一用例的恢复、竞争、重放和拒写断言，移开 B 引用仍拒写，放回原引用再验证批次。
- B 的 `backup --project <sync> --dry-run` 与 `backup --dry-run` 分别退出 0、published 为 false，后者 dryRun 为 true。每次对照完整库文件路径和字节、B 的 .macaron 文件路径及内容封口（含回执），均无变化。将 B 意图改成等长全零后，动态预览和归档均退出 1，无确认，两次操作后库及本机文件保持损坏注入时的状态。
- 恢复原意图后，分别通过 CLI 预览并确认 `project archive <sync>`、`project unarchive <sync>`。另从库读 B 引用、验目录封口、核对历史长度与代次 2、3，最新版本归属 B 且快照与命令返回一致。重算清单封口，归档标记先为 true 再解除。每步相对批次前，除 B 引用外全部原有文件（含 A 的引用和历史）逐字节不变。

#### 独立读回

每端实际运行 1 例，通过 1，失败、忽略、提前返回及零测试均为 0，另过滤 65 例。沿用[同库逐阶段摘要](#同库逐阶段摘要)，下列为本轮新样本。cli 摘要对应实际启动的程序，projects 为测试程序 SHA-256，BATCH 行为操作、B 引用代次和独立读回的清单 SHA-256。

```text
projects 321d803e99439bf51ce506518c592716a48ea315a6783b1e205b23fc02496b84
JOIN cli macos 0.1.0-dev 854679dde7e99a4517cf86f5a976e3544f28fc83ecfc976117c72a4f3a651702
JOIN committed 5986a2d2252787e26ed7e02f9ae48d080ae31943efe288b4612e1d3870e924ff 5e93c9065bd078c42fe8921537fa98a3416fe22132aed766de5aea7e00713a4b 7e6ba7cd82a976fdb1cfbddabe39bc1ddbdec0260b0ac60f786183e3f9d69d35 8578fb8262ca79dbe3448f2ea66a1d97e615e25cf7d10ef3ae75b7b20af7e4a0 30 ee8c4d95c51bdac9a598928fd5addd4005948aaba2304284df26c6d2e6c58ee9
JOIN damaged-before a05a2085c03207775806ae75a8fee93185c1ad098b22bef92c0f34edf9092035 5e93c9065bd078c42fe8921537fa98a3416fe22132aed766de5aea7e00713a4b 7e6ba7cd82a976fdb1cfbddabe39bc1ddbdec0260b0ac60f786183e3f9d69d35 8578fb8262ca79dbe3448f2ea66a1d97e615e25cf7d10ef3ae75b7b20af7e4a0 30 21141ed62c931dc2e03e409d2c1a41edb321d13f0042255542e0e17ccf26a02e
JOIN damaged-after a05a2085c03207775806ae75a8fee93185c1ad098b22bef92c0f34edf9092035 5e93c9065bd078c42fe8921537fa98a3416fe22132aed766de5aea7e00713a4b 7e6ba7cd82a976fdb1cfbddabe39bc1ddbdec0260b0ac60f786183e3f9d69d35 8578fb8262ca79dbe3448f2ea66a1d97e615e25cf7d10ef3ae75b7b20af7e4a0 30 21141ed62c931dc2e03e409d2c1a41edb321d13f0042255542e0e17ccf26a02e
JOIN pre-before a05a2085c03207775806ae75a8fee93185c1ad098b22bef92c0f34edf9092035 5e93c9065bd078c42fe8921537fa98a3416fe22132aed766de5aea7e00713a4b - 8578fb8262ca79dbe3448f2ea66a1d97e615e25cf7d10ef3ae75b7b20af7e4a0 28 7ee68d88de40d4229ca83648fec107243c4ea0fd36f45cc9b32ecbb7c722a8c1
JOIN pre-after a05a2085c03207775806ae75a8fee93185c1ad098b22bef92c0f34edf9092035 5e93c9065bd078c42fe8921537fa98a3416fe22132aed766de5aea7e00713a4b - 8578fb8262ca79dbe3448f2ea66a1d97e615e25cf7d10ef3ae75b7b20af7e4a0 28 7ee68d88de40d4229ca83648fec107243c4ea0fd36f45cc9b32ecbb7c722a8c1
JOIN foreign-before 76a568f2cf1a20443dd0c62e4247a549529e48b19c42c8b98c356053d97c7142 5e93c9065bd078c42fe8921537fa98a3416fe22132aed766de5aea7e00713a4b 7e6ba7cd82a976fdb1cfbddabe39bc1ddbdec0260b0ac60f786183e3f9d69d35 8578fb8262ca79dbe3448f2ea66a1d97e615e25cf7d10ef3ae75b7b20af7e4a0 29 64940ccc51e53772c1f3e839fe7b7fd3b120e53a644250d36bf1cb9b14cf441b
JOIN foreign-after 76a568f2cf1a20443dd0c62e4247a549529e48b19c42c8b98c356053d97c7142 5e93c9065bd078c42fe8921537fa98a3416fe22132aed766de5aea7e00713a4b 7e6ba7cd82a976fdb1cfbddabe39bc1ddbdec0260b0ac60f786183e3f9d69d35 8578fb8262ca79dbe3448f2ea66a1d97e615e25cf7d10ef3ae75b7b20af7e4a0 29 64940ccc51e53772c1f3e839fe7b7fd3b120e53a644250d36bf1cb9b14cf441b
JOIN truncated-before 87b9b127187e265fa77a7ce66c39012d752ddd45c90c1010af4ca1cda8c06f9f 5e93c9065bd078c42fe8921537fa98a3416fe22132aed766de5aea7e00713a4b 7e6ba7cd82a976fdb1cfbddabe39bc1ddbdec0260b0ac60f786183e3f9d69d35 8578fb8262ca79dbe3448f2ea66a1d97e615e25cf7d10ef3ae75b7b20af7e4a0 29 64940ccc51e53772c1f3e839fe7b7fd3b120e53a644250d36bf1cb9b14cf441b
JOIN truncated-after 87b9b127187e265fa77a7ce66c39012d752ddd45c90c1010af4ca1cda8c06f9f 5e93c9065bd078c42fe8921537fa98a3416fe22132aed766de5aea7e00713a4b 7e6ba7cd82a976fdb1cfbddabe39bc1ddbdec0260b0ac60f786183e3f9d69d35 8578fb8262ca79dbe3448f2ea66a1d97e615e25cf7d10ef3ae75b7b20af7e4a0 29 64940ccc51e53772c1f3e839fe7b7fd3b120e53a644250d36bf1cb9b14cf441b
JOIN pending a05a2085c03207775806ae75a8fee93185c1ad098b22bef92c0f34edf9092035 5e93c9065bd078c42fe8921537fa98a3416fe22132aed766de5aea7e00713a4b 7e6ba7cd82a976fdb1cfbddabe39bc1ddbdec0260b0ac60f786183e3f9d69d35 8578fb8262ca79dbe3448f2ea66a1d97e615e25cf7d10ef3ae75b7b20af7e4a0 29 64940ccc51e53772c1f3e839fe7b7fd3b120e53a644250d36bf1cb9b14cf441b
JOIN repaired 5986a2d2252787e26ed7e02f9ae48d080ae31943efe288b4612e1d3870e924ff 5e93c9065bd078c42fe8921537fa98a3416fe22132aed766de5aea7e00713a4b 7e6ba7cd82a976fdb1cfbddabe39bc1ddbdec0260b0ac60f786183e3f9d69d35 8578fb8262ca79dbe3448f2ea66a1d97e615e25cf7d10ef3ae75b7b20af7e4a0 30 ee8c4d95c51bdac9a598928fd5addd4005948aaba2304284df26c6d2e6c58ee9
JOIN replayed 5986a2d2252787e26ed7e02f9ae48d080ae31943efe288b4612e1d3870e924ff 5e93c9065bd078c42fe8921537fa98a3416fe22132aed766de5aea7e00713a4b 7e6ba7cd82a976fdb1cfbddabe39bc1ddbdec0260b0ac60f786183e3f9d69d35 8578fb8262ca79dbe3448f2ea66a1d97e615e25cf7d10ef3ae75b7b20af7e4a0 30 ee8c4d95c51bdac9a598928fd5addd4005948aaba2304284df26c6d2e6c58ee9
joined initial publications: 1
BATCH archive 2 0a906084fbb40e4d317845f4349ad578a95950a93c00b2a7ce541e129f018dc3
BATCH unarchive 3 4f0af3939e6282d9291a2ff72f3691472c5f0108b4d4effedb94872c73506bce
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 65 filtered out; finished in 7.96s
```

```text
projects 32e66327ea4351a1dc98ca1c1278c337f406d949cf22557c1bd76173b378264a
JOIN cli linux 0.1.0-dev 377baa96780120bd9d439182c6b467e43e8f240f3140fc7d48822560589958b9
JOIN committed 041cfb5294f892585f0783416931e6290c8756cc15a59b35c291ba53fc5bc7f1 a933a06e414768e87d94ec22114f1a0c84ac4154d800f900fab2dbc305cf7f13 8b08b49414e2d4374978caa846f39df4d6c3a9c70324623d8d09ceacce908457 043dc657b7f1df89a3079ca5ac68506bc2969e8a948b66aa63f01acfb924a9ba 30 dced732852184a02e2ba2004b6474d7e9a388f63a265fe2b6eda7d5bed5ccebd
JOIN damaged-before 9640fb251ee14305da05a0b198b1fe21ca00533072d204f5af1a6733a1463b14 a933a06e414768e87d94ec22114f1a0c84ac4154d800f900fab2dbc305cf7f13 8b08b49414e2d4374978caa846f39df4d6c3a9c70324623d8d09ceacce908457 043dc657b7f1df89a3079ca5ac68506bc2969e8a948b66aa63f01acfb924a9ba 30 a3aafeb8b47583b6640d7d0938f1e12cf0efcbbb9f457d84feebe43a4f75a476
JOIN damaged-after 9640fb251ee14305da05a0b198b1fe21ca00533072d204f5af1a6733a1463b14 a933a06e414768e87d94ec22114f1a0c84ac4154d800f900fab2dbc305cf7f13 8b08b49414e2d4374978caa846f39df4d6c3a9c70324623d8d09ceacce908457 043dc657b7f1df89a3079ca5ac68506bc2969e8a948b66aa63f01acfb924a9ba 30 a3aafeb8b47583b6640d7d0938f1e12cf0efcbbb9f457d84feebe43a4f75a476
JOIN pre-before 9640fb251ee14305da05a0b198b1fe21ca00533072d204f5af1a6733a1463b14 a933a06e414768e87d94ec22114f1a0c84ac4154d800f900fab2dbc305cf7f13 - 043dc657b7f1df89a3079ca5ac68506bc2969e8a948b66aa63f01acfb924a9ba 28 6ab0613f3b420b0fc02363aac7152b372cc9662bd979d71a58b98851aa672a9a
JOIN pre-after 9640fb251ee14305da05a0b198b1fe21ca00533072d204f5af1a6733a1463b14 a933a06e414768e87d94ec22114f1a0c84ac4154d800f900fab2dbc305cf7f13 - 043dc657b7f1df89a3079ca5ac68506bc2969e8a948b66aa63f01acfb924a9ba 28 6ab0613f3b420b0fc02363aac7152b372cc9662bd979d71a58b98851aa672a9a
JOIN foreign-before e5594e77c9f9dbe2656ca4031d2b574f3a61a3919cc6504cd324022cad2bb574 a933a06e414768e87d94ec22114f1a0c84ac4154d800f900fab2dbc305cf7f13 8b08b49414e2d4374978caa846f39df4d6c3a9c70324623d8d09ceacce908457 043dc657b7f1df89a3079ca5ac68506bc2969e8a948b66aa63f01acfb924a9ba 29 30d5ad8b47a87737b5ac9a998798c7ec9e659032680a8b57ecdb064070bab766
JOIN foreign-after e5594e77c9f9dbe2656ca4031d2b574f3a61a3919cc6504cd324022cad2bb574 a933a06e414768e87d94ec22114f1a0c84ac4154d800f900fab2dbc305cf7f13 8b08b49414e2d4374978caa846f39df4d6c3a9c70324623d8d09ceacce908457 043dc657b7f1df89a3079ca5ac68506bc2969e8a948b66aa63f01acfb924a9ba 29 30d5ad8b47a87737b5ac9a998798c7ec9e659032680a8b57ecdb064070bab766
JOIN truncated-before 242e438c875535e099c144af4f5fdbca6429cfd4fab6ede833a857bc5c2bc0b1 a933a06e414768e87d94ec22114f1a0c84ac4154d800f900fab2dbc305cf7f13 8b08b49414e2d4374978caa846f39df4d6c3a9c70324623d8d09ceacce908457 043dc657b7f1df89a3079ca5ac68506bc2969e8a948b66aa63f01acfb924a9ba 29 30d5ad8b47a87737b5ac9a998798c7ec9e659032680a8b57ecdb064070bab766
JOIN truncated-after 242e438c875535e099c144af4f5fdbca6429cfd4fab6ede833a857bc5c2bc0b1 a933a06e414768e87d94ec22114f1a0c84ac4154d800f900fab2dbc305cf7f13 8b08b49414e2d4374978caa846f39df4d6c3a9c70324623d8d09ceacce908457 043dc657b7f1df89a3079ca5ac68506bc2969e8a948b66aa63f01acfb924a9ba 29 30d5ad8b47a87737b5ac9a998798c7ec9e659032680a8b57ecdb064070bab766
JOIN pending 9640fb251ee14305da05a0b198b1fe21ca00533072d204f5af1a6733a1463b14 a933a06e414768e87d94ec22114f1a0c84ac4154d800f900fab2dbc305cf7f13 8b08b49414e2d4374978caa846f39df4d6c3a9c70324623d8d09ceacce908457 043dc657b7f1df89a3079ca5ac68506bc2969e8a948b66aa63f01acfb924a9ba 29 30d5ad8b47a87737b5ac9a998798c7ec9e659032680a8b57ecdb064070bab766
JOIN repaired 041cfb5294f892585f0783416931e6290c8756cc15a59b35c291ba53fc5bc7f1 a933a06e414768e87d94ec22114f1a0c84ac4154d800f900fab2dbc305cf7f13 8b08b49414e2d4374978caa846f39df4d6c3a9c70324623d8d09ceacce908457 043dc657b7f1df89a3079ca5ac68506bc2969e8a948b66aa63f01acfb924a9ba 30 dced732852184a02e2ba2004b6474d7e9a388f63a265fe2b6eda7d5bed5ccebd
JOIN replayed 041cfb5294f892585f0783416931e6290c8756cc15a59b35c291ba53fc5bc7f1 a933a06e414768e87d94ec22114f1a0c84ac4154d800f900fab2dbc305cf7f13 8b08b49414e2d4374978caa846f39df4d6c3a9c70324623d8d09ceacce908457 043dc657b7f1df89a3079ca5ac68506bc2969e8a948b66aa63f01acfb924a9ba 30 dced732852184a02e2ba2004b6474d7e9a388f63a265fe2b6eda7d5bed5ccebd
joined initial publications: 1
BATCH archive 2 0cd4ab281dc5fe0eef0387f52841617707df6622e8f45d28d7f1deb8e17ed915
BATCH unarchive 3 538798d6d8f8be4720c9e7d8b563b39819b5fe20a35544da925a6303c5d0cd8f
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 65 filtered out; finished in 13.52s
```

```text
projects 6951ee93999a71e87b0a084db411d39e5c1f8c05c4d7917e78de012e7ffa35a5
JOIN cli windows 0.1.0-dev 501f10fc84067baebbb49b74efde8676cf7cef46ca9d7f60775b8e8f6e70dcae
JOIN committed a52280109e27c20b2d122446a9c584013ffc39e1f14e400cfecabb905e81e48b 0ef077ea7922da874d8a6de172f81b6cd4f2e118766c0cf5133dace44a7bd94d 3c47be78b613c3ff47e9ef5e91ec58c39c761c89740b7033b80b3b2ae8788ed4 8701589ac08e087e9fac086b5c32772893939ba9d3ea52afd3f6c53db52021ff 30 fa7a91618071d3e3721dd2d168ee564d52c2d8d55f86d93673dbb0150a8642a7
JOIN damaged-before a805975b140e3a43b6512736b66f721beeebf114df2937545a37bfe0acab9db5 0ef077ea7922da874d8a6de172f81b6cd4f2e118766c0cf5133dace44a7bd94d 3c47be78b613c3ff47e9ef5e91ec58c39c761c89740b7033b80b3b2ae8788ed4 8701589ac08e087e9fac086b5c32772893939ba9d3ea52afd3f6c53db52021ff 30 fd95dfe248e3dd6f2f764be5b39fdb63fc8bc7d0818ed2199625777155098bc5
JOIN damaged-after a805975b140e3a43b6512736b66f721beeebf114df2937545a37bfe0acab9db5 0ef077ea7922da874d8a6de172f81b6cd4f2e118766c0cf5133dace44a7bd94d 3c47be78b613c3ff47e9ef5e91ec58c39c761c89740b7033b80b3b2ae8788ed4 8701589ac08e087e9fac086b5c32772893939ba9d3ea52afd3f6c53db52021ff 30 fd95dfe248e3dd6f2f764be5b39fdb63fc8bc7d0818ed2199625777155098bc5
JOIN pre-before a805975b140e3a43b6512736b66f721beeebf114df2937545a37bfe0acab9db5 0ef077ea7922da874d8a6de172f81b6cd4f2e118766c0cf5133dace44a7bd94d - 8701589ac08e087e9fac086b5c32772893939ba9d3ea52afd3f6c53db52021ff 28 8803dcdded1f3ceb587348443d90fbd8195206bef8ae9c51db6359a69c7acbed
JOIN pre-after a805975b140e3a43b6512736b66f721beeebf114df2937545a37bfe0acab9db5 0ef077ea7922da874d8a6de172f81b6cd4f2e118766c0cf5133dace44a7bd94d - 8701589ac08e087e9fac086b5c32772893939ba9d3ea52afd3f6c53db52021ff 28 8803dcdded1f3ceb587348443d90fbd8195206bef8ae9c51db6359a69c7acbed
JOIN foreign-before 273efa12db83931c43f3360fca2e893f65ed62d54705d0178fdae8e2be9943c0 0ef077ea7922da874d8a6de172f81b6cd4f2e118766c0cf5133dace44a7bd94d 3c47be78b613c3ff47e9ef5e91ec58c39c761c89740b7033b80b3b2ae8788ed4 8701589ac08e087e9fac086b5c32772893939ba9d3ea52afd3f6c53db52021ff 29 6e3feef60d7bde93468af57ecc7b2847e5fa8874cab606ab3f96f7fdd8018ed5
JOIN foreign-after 273efa12db83931c43f3360fca2e893f65ed62d54705d0178fdae8e2be9943c0 0ef077ea7922da874d8a6de172f81b6cd4f2e118766c0cf5133dace44a7bd94d 3c47be78b613c3ff47e9ef5e91ec58c39c761c89740b7033b80b3b2ae8788ed4 8701589ac08e087e9fac086b5c32772893939ba9d3ea52afd3f6c53db52021ff 29 6e3feef60d7bde93468af57ecc7b2847e5fa8874cab606ab3f96f7fdd8018ed5
JOIN truncated-before bd0c5a53ecee5a03ae0e082ee7607d6f214193456e34aacbb33f39bf55518023 0ef077ea7922da874d8a6de172f81b6cd4f2e118766c0cf5133dace44a7bd94d 3c47be78b613c3ff47e9ef5e91ec58c39c761c89740b7033b80b3b2ae8788ed4 8701589ac08e087e9fac086b5c32772893939ba9d3ea52afd3f6c53db52021ff 29 6e3feef60d7bde93468af57ecc7b2847e5fa8874cab606ab3f96f7fdd8018ed5
JOIN truncated-after bd0c5a53ecee5a03ae0e082ee7607d6f214193456e34aacbb33f39bf55518023 0ef077ea7922da874d8a6de172f81b6cd4f2e118766c0cf5133dace44a7bd94d 3c47be78b613c3ff47e9ef5e91ec58c39c761c89740b7033b80b3b2ae8788ed4 8701589ac08e087e9fac086b5c32772893939ba9d3ea52afd3f6c53db52021ff 29 6e3feef60d7bde93468af57ecc7b2847e5fa8874cab606ab3f96f7fdd8018ed5
JOIN pending a805975b140e3a43b6512736b66f721beeebf114df2937545a37bfe0acab9db5 0ef077ea7922da874d8a6de172f81b6cd4f2e118766c0cf5133dace44a7bd94d 3c47be78b613c3ff47e9ef5e91ec58c39c761c89740b7033b80b3b2ae8788ed4 8701589ac08e087e9fac086b5c32772893939ba9d3ea52afd3f6c53db52021ff 29 6e3feef60d7bde93468af57ecc7b2847e5fa8874cab606ab3f96f7fdd8018ed5
JOIN repaired a52280109e27c20b2d122446a9c584013ffc39e1f14e400cfecabb905e81e48b 0ef077ea7922da874d8a6de172f81b6cd4f2e118766c0cf5133dace44a7bd94d 3c47be78b613c3ff47e9ef5e91ec58c39c761c89740b7033b80b3b2ae8788ed4 8701589ac08e087e9fac086b5c32772893939ba9d3ea52afd3f6c53db52021ff 30 fa7a91618071d3e3721dd2d168ee564d52c2d8d55f86d93673dbb0150a8642a7
JOIN replayed a52280109e27c20b2d122446a9c584013ffc39e1f14e400cfecabb905e81e48b 0ef077ea7922da874d8a6de172f81b6cd4f2e118766c0cf5133dace44a7bd94d 3c47be78b613c3ff47e9ef5e91ec58c39c761c89740b7033b80b3b2ae8788ed4 8701589ac08e087e9fac086b5c32772893939ba9d3ea52afd3f6c53db52021ff 30 fa7a91618071d3e3721dd2d168ee564d52c2d8d55f86d93673dbb0150a8642a7
joined initial publications: 1
BATCH archive 2 05943e416b7783a4d50cab749eddbec8f315f95189a13be6c627269a90af652e
BATCH unarchive 3 7ea1472cbfde99106cfc440ed1ed4fa4c519741149a795e5679abb667ac31ddf
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 65 filtered out; finished in 18.63s
```

Mac 的 `pnpm run check:rust`、`pnpm run build:rust` 通过。`pnpm run test:rust` 首轮至 macaron-app-server/tests/web.rs:48 的 independent_lifetimes_and_rebind 遇到 AddrInUse（18 通过、1 失败、2 忽略、1 零测试目标，余项未执行）。未改代码，在 crates/ 下用 `cargo test --locked -p macaron-app-server --test web -- --exact independent_lifetimes_and_rebind` 复跑 1 例通过，再次完整执行 test:rust 汇总 266 次通过（含子进程）、0 失败、72 忽略。App Server lib、CLI main 和三包文档测试共 5 个零测试目标。端口占用原因未确定。

「已发布设备批次」只覆盖上述 Local 入口。三端专项分别执行，未重跑全量三端 CI、旧浏览器入口或跨端六组。「同库竞争与中断恢复」限制仍适用，未核销 M2，需另行冻结候选复验。

#### 批次修复候选与请求读回对应表

第 18 轮代码提交 `14c7cd40256554ddaf4791f7d2aa5c43c40e7e92` 与文证提交 `9f2a6d9b90fb90820f8d3b73fcda259341df2cd5` 的 crates 树均为 `e540aa4fc758865d365def051d1b188ccf4809b0`。后者只增加四份 Readiness 文档。本表也仅补文证。以 `git diff --exit-code 14c7cd4 HEAD -- . ':!docs/40-readiness'` 核对所有构建输入，退出 0 时本轮实测适用于该文证 HEAD，不另计运行。下表 SHA-256 前缀对应上面同一运行的完整摘要，首版取 committed 行 B 封口，后两版取 BATCH 清单。各端 Cargo 退出 0。

| ARM64 | CLI / projects | B 首版封口 → 归档 v2 → 取消 v3 | 两种预览退出 / 文件变化 | A 既有文件字节变化 | C 请求顺序及次数 |
|---|---|---|---|---|---|
| mac | 854679dde7e9 / 321d803e9943 | 5e93c9065bd0 → 0a906084fbb4 → 4f0af3939e62 | 0、0 / 无 | 无 | A×1 → B×1 → C×1 |
| linux | 377baa967801 / 32e66327ea43 | a933a06e4147 → 0cd4ab281dc5 → 538798d6d8f8 | 0、0 / 无 | 无 | A×1 → B×1 → C×1 |
| windows | 501f10fc8406 / 6951ee93999a | 0ef077ea7922 → 05943e416b77 → 7ea1472cbfde | 0、0 / 无 | 无 | A×1 → B×1 → C×1 |

读回来自同一 projects 进程内不可跳过的断言。restore.rs 的 joined_first_original 在 B 引用 v1 核对目录中的设备、快照、清单和成员线程后，以该快照和线程恢复到 C 的映射根。C 新目标 ID 不同于来源，重启官方 App Server 后以此 ID、C 的 cwd 和项目执行 thread/resume 并发送新轮。projects.rs 的 observed_fixture 经 command_fixture 绑定 127.0.0.1 动态端口。模型提供方为 fixture，禁止请求重试。接收端读出 Responses 请求 input，在 5 秒内取得 SCOPE_TEST、JOINED_B_NEW、JOINED_C_NEW 三个合成标记，各出现一次且顺序严格递增。随后检查库文件不变。任一断言失败均无法到达本端 BATCH 两行。测试使用各设备临时主目录和独立 Codex 目录，未使用用户凭证或线上模型，不保存原始请求。该结果仅证明真实客户端向隔离服务发送的输入。

<a id="evidence-rst-04-04"></a>

## RST-04-04 继承上下文

### Local 双向迁移与真实模型续聊 2026-12-28

**结论。** [TEST-16](../READINESS-SYNC.md#test-16) 的 Local 文本补验通过。恢复与重开 的活动样本和 回退续写 的多跳顺序有真实模型证据。归档样本只用回环服务补验。没有用六次复述推断完整归档、原生旧轮重建或 Sync 成功。

#### 被测版本与环境

- 源码快照 SHA-256 `0c2d236568da35ae5cb72a62c21649eebd90377f5519b16cc5b3925ef6c3b6f3`。与 `f44083b3a64c4a78dbfeb9d3c7bce478fa7d24bd` 的归档逐文件比较，仅 Readiness 和专项脚本不同，后者新增 Git、S3 父入口关联。沿用相同产品源码构建，未把文档提交当作被测版本。
- macOS arm64 与 Linux x86_64 容器。Node 24.24.0、pnpm 12.15.0、Cargo 1.99.1。两端 release CLI 的 SHA-256 依次为 `5e9dea841fd512addf88d5d86851b0b2dd4606b5f1c13d21ed0a9d5ba98750dd`、`fadaa6c157ce4d88a9fc5e4132cbfb532ffdae305ef82ae05fe2ba515ae78bb3`。Codex CLI 0.180.0，官方 App Server stdio，初始化启用实验接口。
- M、L 为两端的专用合成身份，C 是 M 所在 Mac 的另一独立身份。每条链三个逻辑设备、两个物理环境。各身份隔离 CODEX_HOME，各站独立 Macaron HOME、项目根和明文 Local 库，返原机复用起点身份及绑定。只传合成项目的 Local 副本。
- 每个身份从真实 `thread/start` 和用量通知取得模型、提供方和窗口。三者均为 `gpt-6.3-astra`、`openai`、258400。原配置三键未设置。先在空白环境核对删除键语义，再用带 expectedVersion 的 `config/batchWrite` 临时写入并读回。纯文本预算 reserve 131072、tokensPerByte 1、tokensPerImage 0。每次恢复后、续聊前复原配置。最终分别重启读回三身份的 user 层均无这三个键，有效值均为 null。

#### 操作与独立读回

1. 以 `project/create` 建立新项目，执行 `macaron setup --storage local --path <库> --encrypted false` 和 `macaron project bind <项目> <根>`。两起点各生成独立的 8 字节随机码，首轮提问及回复确认原值。执行 `macaron backup --project <同步标识>`，按提示选 mask，逐站核对 published、单项结果和 originalVerified 均符合预期。
2. 每站使用上一站重新发布的副本。运行 `macaron restore --snapshot <版本> --thread <来源> --replica <副本> --map <同步标识> <来源根> <目标根>`。上述 CLI 操作使用 `--json`，预览退出 1 后按确认 ID 追加 `--confirm`，分别确认保存、绑定、发布、恢复及所需阅读授权，执行退出 0。
3. 从恢复回执取目标 ID。六次均为 prepared、association=verified、discovery=readById。重启后 `thread/read` 均为零轮，项目和 cwd 正确。以同一 ID 调用 `thread/resume`，显式传入预期 cwd。仅在授权的验收提问时调用 `turn/start`，要求按引入顺序以单空格分隔复述全部随机码，不提供答案、不用工具。等待 `turn/completed`，再次重启按 ID 读回 1 轮，去除回复首尾空白后与预期全文比较。
4. 先完成两端互迁，再沿两条链继续。中间站各新增一个随机码并只要求回复 ACK，重启读回第 2 轮再发布。首个追加请求被探针误将 ACK 判为泄露，尚未调用该轮 `turn/start`。修正后仅对追加轮放行 ACK，复述轮仍拒绝含答案的提示。另启进程按六个 ID 检查首轮输入均不含任一预期码，首轮均 completed、无工具项、回答正确，项目和 cwd 一致。

下表为实际读回。ID 和答复均取 SHA-256 前 16 个十六进制字符。最后一列为全部迁移结束后的独立读回，含中间站追加轮。每次复跑用新项目和新随机码，比较同轮摘要，不要求复现下表值。

| 场景 | 来源 → 目标 | 来源 ID 摘要 | 目标 ID 摘要 | 码数 | 预期与实答共同摘要 | 最终原生轮数 |
|---|---|---|---|---:|---|---:|
| 恢复与重开 | L → M | 14c53d649c3477ee | f97387fe7c93467c | 1 | ffd43ab271f920d0 | 2 |
| 恢复与重开 | M → L | 7592e5d4d71c6173 | 034718e24d730a9f | 1 | 03ccb3556df145c0 | 2 |
| 回退续写 | L → C | 034718e24d730a9f | bb618e129ba17cf6 | 2 | 25be7222d4b55af2 | 2 |
| 回退续写 | C → 原 M | bb618e129ba17cf6 | 767b6e231d8653e3 | 3 | 29e8f27affc66cd1 | 1 |
| 回退续写 | M → C | f97387fe7c93467c | 1fad2f993f654a67 | 2 | b64fc0ed09af25c4 | 2 |
| 回退续写 | C → 原 L | 1fad2f993f654a67 | a63dd196e7c58288 | 3 | ace84cc3e4b6ad31 | 1 |

返原机两次均在原项目和绑定下取得新 ID。以两起点原 ID 再读，均保留原来的 1 轮，原始答复、项目及 cwd 不变。两端 `macaron sync --json` 均退出 1，返回 `Command unavailable in this build. Check for updates.`。此次返原机仅证明 Backup 和 Restore 传递上下文。

#### 独立回环对照及缺口

- 恢复与重开、入口定位。M → M、M → L、L → M、L → L 各由本端独立发布，活动和归档分别恢复至独立目标。归档未指定 `--include-archived` 时暂停，显式包含后成功。8 个目标的活动和归档列表均无命中且无下一页，按 ID 可读。重复恢复均复用同一 ID。离线读到原 1 轮问答标记，原生旧轮 0，回环响应后重启读到新增 1 轮。各副本 20 个文件逐字节与来源一致。未授权读取退出 1，授权后可读，撤权、重放撤权确认后仍拒读。列表对照与真实模型样本分开统计。
- 回退续写、创建与注入。该样本未将回退、原图、工具配对或分阶段断连与真实模型组合验证。未验证 Windows、Git/S3 专项、真实工具落点、未传 cwd 的重开或 Desktop 界面。正式验收仍受阻。

#### 同快照工程检查

两端从快照根目录运行 `pnpm check:repo`、`pnpm test:extended --list`、默认 `pnpm test:extended` 和 `pnpm run ci`。安装使用 `pnpm install --frozen-lockfile`。检查和枚举最终均退出 0。专项按报告行计，含父用例覆盖，非独立执行次数。

- Mac 首次未指定 LA03_CODEX，2 过、58 受阻、1 不适用。指定原生宿主后 59 过、Linux 挂载项不适用、encrypted_page 缺隔离浏览器，退出 1。用上述主线专项脚本和相同 crates 复核默认清单 61 行一致，单独指定隔离 headless shell 执行 `pnpm test:extended encrypted_page`，1 过，退出 0。未改写默认退出码。
- Linux 初始临时挂载 noexec，换可执行目录后专项 14 过、46 失败、1 Chromium 不适用。CI 遇进程资源不足，观察到公共插件查询残留进程。待自然退出后用 bwrap 仅隔离专项进程外网，保留回环，串行复跑 60 过、1 不适用，退出 0。每秒采样的 PID 峰值 114/512。CI 另遇 isolated_binary 日期边界失败，退出 101。临时只读映射 America/New_York 后该项通过。
- 最终 CI 均退出 0。Rust 含嵌套输出，Mac 258 过、81 忽略，Linux 256 过、82 忽略，均无失败。两端 app-server 库、CLI main 及三组文档测试各零项。TypeScript 每端 31 过、1 跳过（AUT-01 Chromium）。归档版隔离面板补测不计主线。

<a id="evidence-rst-04-05"></a>

## RST-04-05 连续迁移

相关对照见[第三端合成对照](CROSS-PLATFORM-VERIFICATION.md#逐格核对)。

### 连续换机 2026-12-27

#### 版本与验证条件

- 基线 05e2732b3e92005b5a2cdfdadfdebdec01957e85，crates 树 084f54518c66d0d6eba9e7dab3d2d3bb12a03323，scripts 树 33565705b6ba80110d039756f2db2e09e758d865。debug CLI SHA-256 为 c51ea78a5f1d873e3beaa432be5aaeb25ba5a8a8b8486cd3c7d4c34e942fe151。生产增加 379 行、删除 28 行，测试增加 321 行、删除 17 行。
- macOS 26.5.1 arm64、Rust 1.99.1、Node 24.19.0、pnpm 12.15.0。[正式入口](../../../crates/macaron/tests/restore/restart.rs)使用私有 HOME、CODEX_HOME、独立项目和 Local 仓库。仅通过 Codex 0.180.0 stdio App Server RPC 访问合成会话。回环 Responses，未向真实模型发送数据。
- TEST-03、TEST-04、TEST-10、TEST-12、TEST-16 的 Mac 开发补证。专项在 crates 下运行，PATH 首项为 /Volumes/storage/utm-data/setup/macaron-ci/bin，LA03_CODEX 指向其中的 codex，LA12_CLI 指向本克隆 debug macaron。最终复跑另设临时 CODEX_HOME，Mac Chromium 使用 MACARON_HEADLESS_SHELL 指向本机 Google Chrome。

#### 正向与独立读回

| 场景 | 预期及实测 |
|---|---|
| 恢复与重开、回退续写、附件恢复 | restore_chain 从 A 有效首轮、含图命令结果、回退后末轮开始。B 对明确副本确认恢复和阅读，重启后续写一轮，经正式原文备份发布。断开 A 仓库后 C 独立读 B 快照。两次 thread read 分别 2、3 轮。后者前两轮引用 A 的快照及线程，新增轮无继承标记。每次恢复后 RPC resume 均为 0 个旧轮，续写重启后 read 各 1 个本机轮。两次回环输入均按序命中首轮、命令输出、末轮和 B 输入，各出现一次，撤销标识 0 次。命令和结果相邻且 call_id 一致。原图数据 URL 与归档及输入一致 |
| 重装、保留本机环境、保持工作目录 | 三个不同设备 UUID。B 恢复及首次发布前后 A 仓库文件逐字节一致，C 恢复前后 B 仓库一致。三份 setup 和宿主配置未改，B 与 C 使用不同审批配置和不同模型，resume 核对各自模型、项目、cwd。root_mapping 另核验嵌套根、相对读写工具实际落点、两侧原目录和重复发布 |
| 入口定位、创建与注入 | restart 和 retry_pinned_version_after_publication 对照丢应答、断连、重连、关联补偿、多 owner 和来源推进。已核实的原目标重复执行保留 ID，未决或冲突项冻结，不重注 |

#### 反例与限制

- 两次换机逐项移除窗口、替换模型、置空预算对象、将预留量调至整个窗口。各次退出 1，报告容量问题，私有恢复回执集合未变。恢复配置后重新执行成功。合成窗口 1000000、预留 65536、每字节 1、每图 4096 仅为回环契约样本，不能推广到实际模型。C 已准备后的独立续写收到 HTTP 400，turn/completed 为 failed，交接回执未改。
- B 失去来源或撤销版本阅读许可后再次请求备份，无确认、未发布，B 原仓库字节未改。单次 404 位置和普通图片见 media_roundtrip。已含 404 的来源再备份、旧版缺定位回执、未支持的工具转换均暂停。未做 Desktop、Linux、Windows、真实模型计量、技能配置迁移、跨设备同步及任务时间验收。

#### 执行与复跑

- 根目录 pnpm run ci 退出 0。Rust 结果行合计 262 通过（含 publication::reopen 子进程 1 项）、64 默认忽略、0 失败。App Server 库、CLI main 和三组 doc-tests 共 5 组零测试，不计覆盖。TypeScript App 9、Web 17、启动器 6 通过，0 失败、0 跳过，含 Chromium。pnpm check:repo 通过。
- cargo test -q -p macaron-cli --test projects -- --ignored --test-threads=3 offline::restore:: --skip ::driver --skip project_hundred --skip s3_restore 共 46 通过、0 失败、13 过滤。含中断、目录、媒体、加密、Git、独立包和范围回归。该组启动后只增强了 restore_chain 的不同目标模型、配置和来源仓库对照，最终树用 cargo test -q -p macaron-cli --test projects restore_chain -- --ignored 单独复跑 1 通过、0 失败、58 过滤。
- 调试过程保留失败。首轮 CI 在 Clippy unused_unit 停止，删除空表达式。第二轮 publication::synthetic_local 的模拟宿主未提供 attachment/list，补空页后通过。中间 CI 未指定浏览器，最终轮已指定。宿主子集首轮 7/9，混合项目使用无输出的失败命令导致备份跳过，多根样本未授权读取来源。改用有失败输出的缺文件读取以及明确的版本阅读授权，复跑 4/4。扩展宿主首轮 46/47，s3_restore 缺少 MACARON_RUSTFS，未启动服务。
- 最终树 cargo test -q -p macaron-cli --test projects s3_restore -- --ignored 单独复跑 1 通过、0 失败、58 过滤。MACARON_RUSTFS 指向临时 RustFS 1.0.7，SHA-256 为 05646b53bc37cc8d0c418158859cfd42a12cfbc2f2bf0588edc1612c506094ef，与[隔离服务记录](CFG-01-VERIFICATION.md#s3-隔离服务-2026-12-27)一致。只覆盖既有远端恢复入口，连续换机限 Local。
- 最终树 cargo test -q -p macaron-cli --test projects project_hundred -- --ignored 单独执行 1 通过、0 失败、58 过滤，881.87 秒。固定 100 条，首轮 99 准备；新增 21 个独立线程并续写已准备目标，补齐目录后仅新增 1 个目标，续写项冻结，再执行其余全部复用，来源仓库、目标配置和已有可见轮次不变。

### 目标策略和缺图复验 2026-12-27

#### 版本与条件

「连续换机」提交 01e6f1de36d28137d074d08b20f621d7252963b3 的首轮静态自审未通过。恢复目标固定使用 never 和 read-only，未核对目标实际策略及技能，连续换机缺少 404 证据。本轮沿用「连续换机」环境及场景，修正正式恢复启动参数和继承缺图处理。独立包仍沿用原路径。被测 crates 树 ec66a860b453529f76f79c16b54fd602d4e8a0e4，scripts 树不变。debug CLI SHA-256 为 d4352e2e7dba1a06b2e9c44c05b082f824e229fc6ec08fd7df9e55027716660f。相对派单基线，生产增加 422 行、删除 36 行，测试增加 448 行、删除 18 行。

#### 预期与独立读回

- 保留本机环境、保持工作目录。正式目标不带审批与沙箱覆盖值。B 的 thread/start 回执与重启 thread/resume 均为 never、readOnly，C 均为 on-request、workspaceWrite。两端均在目标项目根执行相同的隔离工具写入，未额外覆盖沙箱。thread/read 回查 B 命令未成功且文件不存在，C 退出 0 且文件存在。两次均未收到额外审批请求。A 在临时宿主配置独有合成技能，迁移前后分别用 skills/list 强制刷新，A 可见、B 和 C 均不可见。三者配置未变。
- 附件恢复。A 首轮在原图后再附独立 localImage，发布前移走并显式授权路径。B 续存未授权重读 A 路径。两站 thread read 核对 record 0、slot 1、missing=true，整项含 blob 摘要和占位 PNG 完全一致，区别于原图。回环核对原图和占位图分别在首轮内容索引 1、2。C 首次执行前损坏 B 的占位对象，退出 1，未产生恢复回执。还原字节后再执行成功。
- 恢复与重开、重装。第 9 轮来源、目录、命令配对、有效轮数、容量、模型拒绝、失联、撤权及仓库不变的断言随同一用例复跑。正式三端、真实模型和同步仍未验收。

#### 命令和结果

- pnpm run ci 退出 0，Rust 含子进程 262 通过、64 忽略，5 个零测试目标同「连续换机」，TypeScript 32 通过含 Chromium，均 0 失败。pnpm check:repo 通过。
- 在 crates 执行 cargo test -q -p macaron-cli --test projects -- --ignored --test-threads=3 offline::restore:: --skip ::driver --skip project_hundred 共 47 通过、0 失败、12 过滤。另用 cargo build --release --locked -p macaron-cli 构建，ENT_BIN 指向 SHA-256 为 e7be3f295b6e0c5e496f92b90cb1f8a2eabc5b2e18db460306c89651a9756bc8 的本克隆 release CLI，按「连续换机」命令重跑 project_hundred，1 通过、0 失败、58 过滤。上述进程启动后源码仅更新 root_mapping 一行测试注释，测试逻辑未变。

### 三后端整合 2026-12-27

#### 版本与验证条件

合入 #75 基线 06e1c775a1cd16a2f968b75249359d3c6a747e6c。crates 树 108d2c938f75024ffa2b8b868907b1af0f0a4526，scripts 树 33565705b6ba80110d039756f2db2e09e758d865。debug CLI SHA-256 为 fb8df1dd5454ee88e2693e7a84793077dc288fed254bb149da069f1b5339fd59。相对 #75，生产增加 433 行、删除 37 行，测试增加 509 行、删除 21 行。沿用「连续换机」 macOS、指定 Codex、隔离目录和 Chromium。远端仅使用隔离 bare Git 及回环 RustFS 1.0.7。加密测试使用隔离凭证驱动。没有真实云或用户会话。

#### 验证与独立读回

- 恢复与重开、附件恢复、重装、保留本机环境、保持工作目录。复跑第 9、10 轮的连续换机、访问控制、目录、独立归档、官方 RPC 和回环输入断言。连续换机只计 Local。三后端明密文仅复验正式快照原有恢复、重试及断源路径。
- [Local](../../../crates/macaron/tests/restore/restart.rs) 的 restore_chain 在两次换机前分别移走预算，确认后报告缺少 context-budget.json，未写恢复回执。有效契约下读回 capacity.limit 为 1000000，upperBound 高于预留量及两图额外上界之和。移走预算复核原 ID，reused=true。restart 在原宿主离线时核验既有快照。[加密 Local](../../../crates/macaron/tests/backup/representations.rs) 的 encrypted_restart 在移走来源后分别使用改密凭证和恢复材料，错误解锁、对象损坏和缺预算均拒绝创建，有效条件恢复成功。移走交接标记和预算后仍能恢复同一交接记录并只读复核。
- [Git](../../../crates/macaron/tests/projects/git.rs) 和 [S3](../../../crates/macaron/tests/projects/s3.rs) 明文各用两版，移走来源目录后新客户端重开。无预算确认暂停，配置后创建，再移走预算仍复用同一目标。git_sealed_batches 与 s3_sealed_batches 在轮换凭证、拒绝旧密码后移走来源宿主，缺预算确认后未见目标或新增回执，恢复预算后关联 verified。移除交接标记和预算仍复用原 ID，续写一轮后重试冻结且读回未变。跨客户端检查远端 HEAD 未改变。额外复核两项 remote_proofs，缺失或错代的完成记录不能授权重写。
- [使用说明](../../20-interfaces/INTERFACE.md#业务与资源参数)与实际 macaron restore --help 均列出本机预算契约。正式代码没有测试型号、默认窗口或特定后端放行。用户须提供经核实的上界，不能确定时只保留归档及允许的只读操作。模型拒绝仍以实际回合失败为准。

#### 命令和结果

1. 根目录 pnpm run ci 退出 0，Rust 含子进程 264 通过、71 默认忽略、0 失败。5 个零测试目标同「连续换机」。TypeScript 32 通过含 Chromium，0 失败、0 跳过。
2. 在 crates 按 [加密远端完成记录补证](REL-02-VERIFICATION.md#加密远端完成记录补证-2026-12-27)构建 MACARON_REL02_READER。cargo test -q -p macaron-cli --test projects -- --ignored --test-threads=3 offline::restore:: --skip ::driver --skip project_hundred 共 53 通过、0 失败、12 过滤，212.90 秒。子驱动由父用例启动。单独运行 restore_chain 另 1 通过、64 过滤，重复用例不累计。
3. 按「目标策略和缺图」构建 release CLI，SHA-256 为 834c65530486e3b0be03e486db264ed8119d0f7e2cd045f485b578c5d904c329。ENT_BIN 指向该构建，cargo test -q -p macaron-cli --test projects project_hundred -- --ignored 共 1 通过、0 失败、64 过滤，425.22 秒。百会话、缺目录补项、续写冻结和再次复用断言同「连续换机」。最终根目录 pnpm check:repo 通过。

### 发布身份与逐轮来源 2026-12-27

#### 版本与条件

复核对 1c991ad76757f978e61a34e5183558e518557c57 提出两项读回缺口。本轮仅增强 [restore_chain](../../../crates/macaron/tests/restore/chain.rs) 及文证。相对 06e1c775a1cd16a2f968b75249359d3c6a747e6c 累计生产增加 433 行、删除 37 行，测试增加 590 行、删除 21 行。被测 crates 树 876600b3f374e673d2a32e2bf3493bc09bd87c57，scripts 树和 debug CLI SHA-256 与「三后端整合」相同。

适用 TEST-03、TEST-10、TEST-12、TEST-16。沿用「三后端整合」 macOS arm64、指定 Codex 0.180.0、三个临时 HOME 和 CODEX_HOME、回环模型以及独立 Local 仓库。所有会话读回均经官方 stdio RPC。以下仅记录相等关系和数量，不保存会话、设备 UUID 或原始内容。

#### 预期与实测

| 场景 | 独立核对方式及结果 |
|---|---|
| 重装 | 从 A、B 本机身份库分别读 UUID，与各自配置一致。按 B 数据集独立生成两个候选引用名。首次发布前 B 仓库物理引用只有 repository，两设备引用均返回 Missing。正式 backup 返回 published，按结果中的 manifest 重开对象，重新计算摘要与长度一致，清单 origin.deviceId 等于 B 且不同于 A，数据集、快照与目标线程匹配。发布后物理引用共 2 条，repository 字节不变，唯一新增为 B，第 1 代目录仅 1 个版本，设备、数据集、快照、清单均匹配。A 的候选引用仍为 Missing。A 仓库、C 恢复前后 B 仓库和各机配置字节不变 |
| 回退续写、附件恢复 | A 回退前用 thread/read 记录撤销轮 ID，续写后再读 2 个不同的有效轮 ID，按消息标记核对顺序并排除撤销 ID。B 重启后独立读回唯一新增轮 ID。断开 A 仓库，C 用 thread read 读取 B 版本，sources 仅 B。前 2 轮 ID 及各自 inherited 的 dataset、device、snapshot、thread、turn 全部匹配 A 的本机配置、发布结果、原线程和对应 RPC 轮次。含原图和 404 的首轮保持原位。第 3 轮 ID 等于 B 重启读回且没有 inherited 字段。整版查无撤销轮 ID，回环仍无撤销内容 |

#### 验证范围

在 crates 执行 cargo test -q -p macaron-cli --test projects restore_chain -- --ignored，1 通过、0 失败、64 过滤。本轮没有改变生产调用方、存储格式及其他夹具，「三后端整合」三后端及百会话结果作为既有证据保留，未重复计数。正式三端、真实模型和同步回传未验收。

根目录 pnpm run ci 退出 0。Rust 含子进程 264 通过、71 默认忽略、0 失败，App Server 库、CLI main 及三个 doc-tests 共 5 个零测试目标不计覆盖。TypeScript 32 通过、0 失败、0 跳过，含 Mac Chromium。更新文证后 pnpm check:repo 通过。

<a id="evidence-rst-04-06"></a>

## RST-04-06 上下文超限

见[仅取 Local 缺预算时暂停的断言](#三后端整合-2026-12-27)。

<a id="evidence-rst-04-07"></a>

## RST-04-07 禁止自动发送

重启后按 ID 读到零轮目标，后续真实输入另行核对。见[Local 重启按 ID 核对零轮目标](#local-双向迁移与真实模型续聊-2026-12-28)。

<a id="evidence-rst-04-08"></a>

## RST-04-08 续聊失败

[需求](../../10-requirements/REQ-RESTORE.md#rst-04-08) · [分册](../READINESS-RESTORE.md#rst-04-08) · [TEST-16](../READINESS-SYNC.md#test-16)

### 指定轮次的模型拒绝与重试（2027-01-02）

- 被测版本为 `34e6122de8efa11b8c41f417b26b1ec345df716f` 加本轮 Rust 差异，`git diff 34e6122 -- crates | shasum -a 256` 为 `3e0510ac407bf77c392dac668ee009bcbfd07ad98d5ce7f0dc10b3949c7b4766`。macOS 26.5.1 arm64、Node 24.19.0、pnpm 12.15.0、Rust 1.99.1、Debug CLI、Local。LA03_CODEX 指向官方 0.180.0，临时 CODEX_HOME，三个独立合成环境和动态环回端口。
- 在 crates/ 执行 `RUST_TEST_THREADS=1 cargo test -p macaron --test projects chain::restore_chain -- --ignored`。[用例](../../../crates/macaron/tests/restore/chain.rs)由 A 备份、B 恢复续写再发布、C 恢复。C 重连看见空轮次，随后用官方 RPC 显式提问。以 turn/start 的 ID 及同线程 turn/completed 对照重开后的 thread/read，再独立执行原快照恢复参数加 `--continuation <目标>/<轮次> --json`。

| TEST-16 断言       | 预期                   | 实测与独立读回                                                                                                                                                     |
| ------------------ | ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 明确拒绝           | 单独报告续聊失败       | 合成模型返回 HTTP 400 context_length_exceeded。完成事件与重连读回同轮均为 failed、contextWindowExceeded。CLI 退出 1，rejected 和相同原因，提示排除原因后手动重试。 |
| 轮次无结果及错目标 | 不借用其他结果         | 来源轮次在目标中不存在，退出 1，unknown。改传来源线程作目标也退出 1，未返回续聊判定。                                                                              |
| 完成及显式重试     | 精确区分历史与新增轮次 | 较早成功轮次返回 completed、退出 0。查询前后三轮完全相同。切回成功模型手动提问后仅多一轮，第四轮 completed，第三轮仍 rejected。                                    |
| 归档独立           | 无回滚或重复准备       | 三类查询均保留 archiveVerified=true、prepared=true、contextVerified=null。重开 thread read 比对完整版本一致，B 仓库逐文件字节和 C 准备回执不变。                   |

专项曾因合成服务只读一次请求就关闭连接，得到 other，未计拒绝通过。改为收完整请求后返回，连续三次各 1 通过、0 失败。默认回归中的 [continuation_requires_unique_user_turn_and_structured_result](../../../crates/macaron-runtime/src/restore/native.rs) 覆盖重复 ID、普通失败、无原因、文本误导、非用户轮次与无回复。初次构造数组越界，修正后在 crates/ 执行 `cargo test -p macaron-runtime continuation_requires_unique_user_turn_and_structured_result --lib`，1 通过、0 失败。

开发验证限本机 CLI 与合成模型。未做真实供应方、双机共享挂载、跨平台矩阵或正式验收。仅确认轮次终态，未核实模型对来源信息的理解。

最终版本在根目录执行 pnpm check:repo、pnpm run check:rust、pnpm run build:rust、RUST_TEST_THREADS=1 pnpm run test:rust，均退出 0。默认 356 通过、0 失败、230 忽略。macaron 主程序、macaron_web_server 库单测及六个库的 Doc-tests 共 8 个目标零测试。提交前搜索分页专项 1 通过。最终再跑 chain::restore_chain，1 通过、0 失败、215 过滤。未改 TS。

### 整合 #168 后复验（2027-01-02）

同上环境，合并基线 `57a1c2f18966706be1aa71020ff8ae204a7c63d1` 与候选 `a8d7498554bc0aec31c8053b50332d61c4ac2d41`。相对基线的 Rust 差异 SHA-256 为 `65de343e90fb553f68e9cb488d346de3c7e54fa05e5f2a86d9c889aa3358e2ed`。保留侧支依赖、对象遍历及附件授权改动。以下均退出 0，Rust 测试设 RUST_TEST_THREADS=1。

- crates/ 下 `cargo test --locked -p macaron --test projects -- --ignored chain::restore_chain divergence::publish_sides divergence::exchange_preserves_local_main ownership_choice_`，7 通过、0 失败、210 过滤。上表四项断言全部复现，仍无自动发问，归档和回执不变。[侧支发布与独立读回](SYN-04-VERIFICATION.md#evidence-syn-04-04)、保留本机主线和四种归属选择均通过。
- 同目录 `cargo test --locked -p macaron --test projects -- --ignored single::single_pack_`，遮盖及多版本两项通过、0 失败、215 过滤。
- 根目录 pnpm check:repo、pnpm run check:rust、pnpm run build:rust、pnpm run test:rust。默认 358 通过、0 失败、231 忽略，含续聊状态、side_asset_scope 和 single_pack_exact_closure。零测试仍为上述 8 组，提交前搜索分页专项 1 通过。未改 TS。
- 对照分册 268 个唯一三级需求及两份索引的分组计数。SYN-04-04 从待补证转为已有实测，RST-04-08 保持已有实测。共 230 已有实测、34 待补证、3 通过、1 受阻。正式验收不变，仍缺双机与跨平台实测。

### 整合 #169 后复验（2027-01-02）

同上环境。基线 `bb3bce0f5975c64491d103d75be7651d6159b670` 合入候选 `b2d986aa5a7b180ef989894e1ee1c2acead1d4e0` 所在分支，相对基线的 Rust 差异 SHA-256 为 `4246a5f71fd6fec7c5944b876ccc3fe93d2d8509f7b187653390cb7e384e9551`。唯一冲突为 Readiness 汇总。逐行复核 268 项，保留 SYN-04-04 和 DEV-01-05 两项已有实测，合计 231 已有实测、33 待补证（26 待实现、7 部分实现）、3 通过、1 受阻，正式验收结论不变。

- 根目录 pnpm check:repo、pnpm run check:rust、pnpm run build:rust、RUST_TEST_THREADS=1 pnpm run test:rust 均退出 0。默认 358 通过、0 失败、234 忽略，零测试仍为上述 8 组，提交前搜索分页专项 1 通过。
- crates/ 执行 `RUST_TEST_THREADS=1 cargo test --locked -p macaron --test projects -- --ignored --exact chain::first_turn_timeout chain::creation_receipt chain::restore_chain chain::trusted_origin`，退出 0，4 通过、0 失败、216 过滤。保留首轮超时、创建回执、可信来源与保存设备断言。重跑 TEST-16 上表四项，指定轮次拒绝、未知、完成与用户重试均符合预期，查询未增加轮次，归档及回执不变。范围仍为 macOS Local 合成模型。

### 既有领域验证

[Debug 条件](ENGINEERING-VERIFICATION.md#local-1231)下，[verified_archive_survives_context_failure](../../../crates/macaron-core/tests/domain/contracts.rs)构造上下文失败，结果为 Partial 且 archive_verified=Some(true)。仅覆盖结论分离，未触发用户提问后的模型拒绝或核对提示。

<a id="evidence-rst-04-09"></a>

## RST-04-09 继承依据不足

见[同库三版、目标续写与登记缺失](RST-03-VERIFICATION.md#配置内-local-连续登记-2026-12-28)。
