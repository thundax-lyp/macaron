# BKP-01 独立可读的备份版本验收证据

[需求](../../10-requirements/REQUIREMENTS.md#bkp-备份与快照) · [验收分册](../READINESS-BACKUP.md#bkp-01) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

[单会话独立包](SEL-02-VERIFICATION.md#2-2026-12-27-mac-开发验证) 补充明文 Local 到 macOS CLI 的 BKP-01-02 原文改名、追加与断源导入。三端正式验收受阻。

[macOS Local 开发复验](BKP-02-VERIFICATION.md#30-2026-12-26-有效历史)覆盖 BKP-01-02 改名追加，仅限明文默认遮盖路径，三端验收受阻。

[LV01 本轮实测](#lv01-macos-2026-12-25)，双平台验收受阻。

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| <a id="sample-bkp-01-01"></a>BKP-01-01 | macOS 正式 Local 数据 RPC v1 子集 | 通过 | [续页范围复验](#33-2026-12-25-续页范围复验)、[许可隔离复验](#32-2026-12-25-rpc-许可隔离)、[独立客户端](#31-2026-12-25-local-rpc-v1) 正式绑定单项目，两版断源独立读回，无变化重试不改目标。 | 第二台设备、稳定漏项和 Linux 官方宿主 |
| BKP-01-01 | macOS 正式 Local CLI 同机子集 | 通过 | [联合确认与断源复验](#30-2026-12-25-联合确认与断源复验) 新进程两版读回与目标不变复验通过。[正式配置断源读回](#29-2026-12-25-正式配置断源读回) | 补第二台设备独立选读与 Linux 官方宿主 |
| BKP-01-01 | 本机单项目范围 | 受阻 | [零命中复验](#28-2026-12-25-la16-零命中复验) BKP-01-01 预置项目双列表为零，终端和 JSON 均拒绝发布。[LA16](#27-2026-12-25-la16) BKP-01-01 官方空项目未发布，非空两版独立 Core 读回。 | 正式配置 CLI 离线读取待验 |
| BKP-01-01 | macOS arm64 正式配置 Local CLI | 受阻 | [6b22799 双平台复验](#25-2026-12-25-la08-双平台复验)、[回执用途](#24-2026-12-25-la08-回执用途)、[连续取回](#23-2026-12-25-la08-连续取回)、[离线核实](#22-2026-12-25-la08-离线核实)、[首发暂存](#20-2026-12-25-la08-首发暂存)、[列表整合](#19-2026-12-25-la08-列表整合)、[失败重试](#17-2026-12-25-la08-失败重试)、[原确认复验](#16-2026-12-25-la08-原确认复验)、[LA08](#15-2026-12-25-la08-macos) 首发、两版及无变化复用，本层通过 | 第二台断网设备及增量导出未验 |
| BKP-01-01 | Linux x86_64 合成 stdio、真实 Local CLI | 受阻 | [6b22799 双平台复验](#25-2026-12-25-la08-双平台复验)、[c1d4bc2 历史补验](#linux-c1d4bc2-历史补验)、[eced720](#21-2026-12-25-la08-linux-列表整合)、[4f5bed2](#18-2026-12-25-la08-linux) 两版独立读回与无变化复用，本层通过 | 官方宿主未验。第二台断网设备及增量导出未验 |
| BKP-01-01 | macOS arm64 本地目录，Core | 受阻 | [B02 目录链接复验](#6-2026-12-24-b02-目录链接复验) 对象与引用层通过，删除源目录后两个版本均可读 | 补完整快照、依赖封存和第二台断网设备独立选读 |
| BKP-01-01 | Linux x86_64，Core 合成单项目，Local | 受阻 | [B08 元数据遮盖复验](#11-2026-12-24-b08-元数据遮盖复验)覆盖转义字符串按 JSON 字节数遮盖、两版副本离线读回、线程局部校验失败时独立保存、根路径单独变化时复用原版、历史消息路径原样读回、空轮次、转换前状态与时间比较、遮盖与授权副本读回 | 缺真实入口和另一台断网设备验证 |
| <a id="sample-bkp-01-02"></a>BKP-01-02 | 明文 Local 独立导出 | 受阻 | [Mac 主线整合复验](SEL-02-VERIFICATION.md#5-2026-12-27-s3-主线整合)及[逐项读回](SEL-02-VERIFICATION.md#逐项实测)。改名复用原段，追加两轮增加四段，早晚两版均可断源独立恢复 | 先早后晚暂停，未补入新版。待三端正式验收 |
| BKP-01-01 | Darwin arm64，Local，CLI | 受阻 | [全跳过保护](#14-2026-12-24-cli-全跳过保护)和 [B16 返修复验](#13-2026-12-24-b16-返修复验)确认全部跳过或取消后仓库文件及设备引用不变。[B16 本地命令](#12-2026-12-24-b16-本地命令)本层通过，单项目两版独立发布、重复不写、部分完成与离线读回 | 缺真实来源和第二台断网设备 |

## 2. 2026-12-24 B02

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | BKP-01-01，Core，TEST-08、历史增量复用 的本地对象子集，标准基线 `a985530` |
| 被测交付物 | `e10fda97e375dd9de25b7272f3ed753bdb5ea3a9` 的 [Local](../../../crates/macaron-core/src/storage/local.rs) 和[取证场景](../../../crates/macaron-core/tests/integration/storage/local.rs) |
| 环境 | macOS 26.5.1 arm64，rustc 1.99.1，pnpm 12.15.0，本机临时目录，无存储远端 |
| 原生接入 | 未调用 Codex 或网络服务，无宿主会话 |
| 隔离与样本 | 临时 CODEX_HOME，与临时源仓、目标仓及哨兵目录分离。two_versions 从空仓写入 old、new 两个 3 字节对象，按 ObjectRef::seal 生成键 |
| 独立对照 | 预设 head 从 1 到 2，keep 固定 1。按字面量核对键、原始字节、版本号和仓外 protected |

### 执行与复跑

1. 根目录设置 `export CODEX_HOME=$(mktemp -d)`，进入 crates 连续两次执行 `cargo test --locked -p macaron-core --test local`。两次各 4 passed、0 failed。
2. 回根目录依次执行 `pnpm test:rust`（42 通过、0 失败，7 个零测试目标）、`pnpm check:rust`、`pnpm check:repo`，均退出 0。断言失败由测试框架返回非零。
3. 测试退出时 Temp 删除各自目录，最后 `rmdir "$CODEX_HOME"`。复跑重新创建空目录。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| BKP-01-01 空仓与不可变性 | 正反 | 缺键不能证明空仓，同内容幂等，拒绝覆盖和缺目标 | 空仓 true，非空仓缺键 Missing 且 false。重复写成功，异内容和重复 None 均 Conflict，缺目标 Missing，Archive 仍为 old | 本层通过 | probe_and_immutable |
| BKP-01-01 条件发布 | 正反 | 两个独立句柄同争版本 1，仅一成功 | 屏障并发，1 Ok、1 Conflict，版本 2 指向赢家，原 a 未变 | 本层通过 | one_winner |
| BKP-01-01 越界 | 反 | 拒绝越界键、引用、符号链接 | Denied，仓外仅一个文件，内容 protected | 本层通过 | escape |
| BKP-01-01 中断与复制 | 正反 | 半写不可见，旧引用不变，独立副本可选两版 | 见下表 | 本层通过 | two_versions |

### 写入与恢复读回

| 操作与目标别名 | 请求结果与完成通知 | 退出或中断位置 | 重启前读回 | 重启后独立读回 | 重试与副作用 |
|---|---|---|---|---|---|
| new | Unknown | 写一半，rename 前返回 | 仅旧对象及两个引用 | 新句柄 Missing，head 1 为 old | 核对后重新写入，发布后注入丢回执返回 Unknown，独立读得 new |
| head | Unknown | 引用半写 | 目录 4 项，无本次临时文件 | head、keep 均为 1 和 old | 模拟遗留 .pending-0 和 .pending-1 链接，重开核对旧版再按版本 1 发布成功。partial、链接、仓外 protected 均不变 |
| 同机复制 | 4 文件复制成功 | 源目录销毁 | head 2、keep 1 | 仅从副本按引用读得 new、old | 排除两项模拟残留，未调用源存储 |

### 限制与复验

重开指新句柄。中断为同步故障注入，未实际杀进程、断电或关闭主机网络。仅支持 Unix 上可信且祖先稳定的私有目录，写方须遵守同一目录锁，依赖同目录原子改名、文件及目录 sync_all。未验证跨进程、其他文件系统、恶意并发换链、掉电持久性和其他平台。能力标志表示接口支持，实际权限和文件系统错误由操作返回。旧残留保留，需另行核对归属。未覆盖 CLI、云端、真实会话和完整跨设备业务验收。

## 3. 2026-12-24 B02 跨进程复验

### 版本与验证条件

BKP-01-01，Core，`8062c8f03c19a03d439b7fadaa7c2db322f81799`。沿用[首轮](#2-2026-12-24-b02)平台、隔离方式及双版本样本。仅调整测试，将 one_winner 的双线程替换为两个独立写进程和第三个读进程。

### 执行与复跑

按首轮全部命令重新执行。专项两轮各 4 通过，工作区 42 通过、7 个零测试目标，Rust 检查和仓库检查通过（检查脚本 12 通过），均退出 0。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| BKP-01-01 目录锁 | 反 | 父进程持锁时子进程不能取锁 | 两个独立进程 try_lock 均为 WouldBlock，各输出 READY 后父进程释放锁 | 本层通过 | [one_winner](../../../crates/macaron-core/tests/integration/storage/local.rs) |
| BKP-01-01 同版本发布 | 正反 | b、c 同争版本 1，恰有一个成功 | 成功子进程退出 0，Conflict 子进程按约定退出 42，无其他结果 | 本层通过 | one_winner |

### 写入与恢复读回

第三进程重开，按成功进程的候选值独立核对 head 版本 2、目标键及字节，旧对象仍为 a，退出 0。首轮其余三个用例重跑通过，两个模拟残留、仓外哨兵和副本读回结果均与首轮一致。

### 限制与复验

本轮补齐本机跨进程竞争与独立进程读回。其余首轮限制不变，正式验收受阻。

## 4. 2026-12-24 B02 主线复验

### 版本与验证条件

BKP-01-01，Core，主线 `4bc6ba0`，被测提交 `7f7dfde4b8345c725bfcfc99891b7113832932e1`。保留 capture 与 local 注册。沿用[首轮](#2-2026-12-24-b02)的环境、样本和隔离方式，以及[跨进程复验](#3-2026-12-24-b02-跨进程复验)的竞争对照。增加合成 Revision（a、1），预期归档字节 old。

### 执行与复跑

适配开发时首次编译因 Result 别名不接受 Failure 报 E0107、E0053，退出 101，未运行测试。修正后按首轮全部命令复跑，专项两轮各 4 通过，工作区 45 通过、0 失败、7 个零测试目标，Rust 检查、仓库检查（12 通过）均退出 0。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| BKP-01-01 修订发布 | 正反 | 丢回执禁止重放，重开可读，异内容不能覆盖或移动引用 | WriteAttempt 两次返回同一 Unknown，第二次闭包未执行。异内容 put 返回 Conflict，publish 返回 Rejected | 本层通过 | [probe_and_immutable](../../../crates/macaron-core/tests/integration/storage/local.rs) |
| BKP-01-01 竞争、中断、越界及复制 | 正反 | 保持前两轮保护范围 | 子进程退出码 0 和 42，第三进程读回成功。中断后旧版可读，重开发布成功，模拟残留和哨兵不变，源目录删除后副本两版均可读 | 本层通过 | one_winner、two_versions、escape |

### 写入与恢复读回

Storage::publish 写入后丢回执，重开 Storage::read 得 old。相同内容 put 幂等，显式创建 head 后尝试异内容发布，再重开 head 仍为版本 1 和原 Archive 键，get 仍得 old。

### 限制与复验

WriteAttempt 只在本次内存操作生命周期内防重放，未实现跨进程回执日志。其他限制沿用上一轮，产品验收仍受阻。

## 5. 2026-12-24 B02 集成复验

### 版本与验证条件

BKP-01-01，Core，合入主线 `e44ec1c` 后测试 `ce5659c0b9c1a5291cefce7df2f6867f787d31e0`。主线新增 doctor，保留 capture、local。沿用[第 4 轮](#4-2026-12-24-b02-主线复验)环境、隔离、样本和预期。

### 执行与复跑

按[首轮](#2-2026-12-24-b02)命令复跑，专项两轮各 4 通过，工作区 49 通过、0 失败、7 个零测试目标。Rust 检查与仓库检查（12 通过）均退出 0。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| BKP-01-01 不可变对象和路径 | 正反 | 同内容幂等、丢回执不重放、拒绝越界及覆盖 | 缺键 Missing 与空仓判定分离。Unknown 后独立读取 old，异内容 Conflict，越界 Denied，仓外 protected 不变 | 本层通过 | probe_and_immutable、escape |
| BKP-01-01 条件发布与中断 | 正反 | 仅一赢家，半写不可见 | 两进程退出码 0、42，第三进程核对版本 2 及赢家成功。对象半写后 Missing，引用半写后仍为 1 | 本层通过 | one_winner、two_versions |

### 写入与恢复读回

缺目标被拒，原引用仍为 1。中断后重开保留旧版，合法发布后 head 2、keep 1，残留文件、链接及哨兵不变。销毁源目录后从独立副本读得 new、old。

### 限制与复验

沿用第 4 轮限制。未测真实断网跨设备、完整快照、掉电恢复和云端。

## 6. 2026-12-24 B02 目录链接复验

### 版本与验证条件

BKP-01-01，Core。沿用[第 5 轮](#5-2026-12-24-b02-集成复验)的隔离环境与样本。根据 [PR #17 意见](https://github.com/thundax-lyp/macaron/pull/17#discussion_r5041867413)扩展 escape，源目录的 link 指向仓外临时目录，初始清单仅 sentinel，内容 protected。

### 执行与复跑

在 crates 执行 `cargo test --locked -p macaron-core --test local escape`。旧实现 `62a4dc1` 加回归断言，1 失败、3 过滤，退出 101。按组件重建绝对路径后 1 通过、3 过滤。首次 Rust 检查因测试中 cloned_ref_to_slice_refs 退出 101，改用 from_ref 后对 `1146805e17466b1a498add96e100c5f7fe63899b` 按[首轮](#2-2026-12-24-b02)命令全量复跑，专项两轮各 4 通过，工作区 49 通过、0 失败、7 个零测试目标，Rust 和仓库检查（12 通过）均退出 0。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| BKP-01-01 旧实现 | 反 | 拒绝目录链接 | link/ 未返回 Denied，前轮未覆盖尾部分隔符 | 失败 | escape 退出 101 |
| BKP-01-01 修复后 | 正反 | 保留父目录拒绝与可信根边界 | link、link/、link//、link/.、link/./、link/..、.. 均 Denied，可信目录附加 ./ 成功 | 本层通过 | [escape](../../../crates/macaron-core/tests/integration/storage/local.rs) |

### 写入与恢复读回

修复后越界操作结束，独立列目录仅得 sentinel，读回 protected。其余 3 项复验仍为单赢家、第三进程读回版本 2、丢回执未重放、中断保护及脱源副本两版可读。

### 限制与复验

本轮覆盖静态目录别名，不支持不受信任进程并发替换祖先目录。其余第 5 轮限制不变。

## 7. 2026-12-24 B08 单项目快照复验

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | BKP-01-01，TEST-08 的 Core 层，沿用[第 6 轮](#6-2026-12-24-b02-目录链接复验)的可信本地目录前提，新增单项目采集结果、遮盖和按版本读回 |
| 被测交付物 | 基线 `a88215e7f07c579fbf260d804ef8ffda6557398d`，被测代码提交 `c44f34e6a6cedfb4f23e87db7d2c0ce711ee13ca`。验证在提交前的 `codex/b08` 工作树执行，下列三份 Rust 文件的 SHA-256 与该提交一致 |
| [模块导出](../../../crates/macaron-core/src/lib.rs) | `cb794abc2f3f44ff3bb37c7d6664bea7dda28e369ca9ad7dc297f5e1770101af` |
| [封存实现](../../../crates/macaron-core/src/backup/mod.rs) | `17c1dcca995f46f2276c40f6ab585f4f49c07360d841975d385db6b657aff7be` |
| [专项用例](../../../crates/macaron-core/tests/backup.rs) | `0b73ad4fb8e2e500d9b046dbca947653136d4be3db1fe67ad146a8df4f16e1b0` |
| 原沙盒环境 | Linux x86_64，rustc 和 Cargo 1.99.1，仓库锁定依赖，Node.js 22.23.2，pnpm 12.15.0，无远端配置，网络受限 |
| 隔离与样本 | 临时 CODEX_HOME，身份库 A、Local 目标和副本 B 分目录。合成项目 1 个，基础线程 1 个，首版 1 条带敏感字段及图片的记录，次版追加 1 轮。部分成功样本加 1 个未获图片读取授权的线程 |
| 独立对照 | 预设遮盖文本与追加记录，重建期望事件序列及 SHA-256 和长度。独立生成 2×3 PNG 核对字节与摘要。可信作用域从调用方传入 |

### 原沙盒执行与复跑

1. 从指定克隆根执行 `source ../bin/dev.sh`，设置独立临时 `CODEX_HOME` 和 `CARGO_NET_OFFLINE=true`，进入 `crates/`。用例每次新建随机临时目录，退出时清理。
2. `cargo test --locked -p macaron-core --test backup` 初次 3 项失败，结构化复核将图片记作 `NonText`，整项被判 `Review(Unchecked)`。修正后保留结构化风险提示，核对图片槽数、位置、内容与显式许可，单独复核文本和遮盖副本。最终 3 通过、0 失败、0 忽略，退出 0。
3. `cargo test --workspace --locked` 在 credential 停止，1 通过、4 失败、0 忽略。以 `cargo test --workspace --locked --no-fail-fast` 跑完，110 通过、9 失败、1 忽略，均退出 101。credential 和 web 各 4 项在本机监听时遇到 `Operation not permitted`，含子进程启动失败。parent 的 1 项留给 TypeScript 生命周期驱动。App Server 库、CLI 库及二进制单测和三个包文档测试共 6 个零测试目标。
4. 余下 1 项失败为 `only_owned_process_is_reaped` 在 `provider.rs:192` 等待回收超时。`cargo test --locked -p macaron-core` 在此停止，62 通过、1 失败、0 忽略。`cargo test --locked -p macaron-core --test provider only_owned_process_is_reaped -- --exact` 复现 Timeout，1 失败、6 过滤，两次退出 101。原因未确定。
5. `cargo fmt --all -- --check` 和 `cargo clippy --workspace --all-targets --locked -- -D warnings` 均退出 0。回根目录执行 `pnpm check:repo`，结构、1,055 个本地链接及 Prettier 通过，`test:ci` 的 checks、prettier、review-context 三个测试文件均退出 1，文件级汇总 0 通过、3 失败、0 跳过，未给出具体子用例错误。单跑 review-context 仍退出 1。两条拟提交标题经 `pnpm check:commit --title` 校验通过。

### Linux SSH 复验（MASTER）

MASTER 经授权通过 Linux SSH 在提交前的同一工作树执行复验，三份 Rust 文件及当时的三份文档均与原沙盒最终验证时一致。从仓库根目录执行 `source ../bin/dev.sh`，使用临时 `CODEX_HOME` 和 `CARGO_NET_OFFLINE=true`，启用 `pipefail` 后运行 `pnpm run ci`，退出 0，Rust 无失败，TS 跳过 1 项。此结果仅适用于该次 SSH 运行，原沙盒超时原因未确定。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| BKP-01-01 两版 | 正向 | 无变化复用，追加后独立选择 | 首次退出语义 0，重复保存引用相同，复制后按新旧顺序分别读到 2、1 条记录，清单、事件及图片摘要相符，索引无降级 | 通过 | offline_two_versions |
| BKP-01-01 保密与完整性 | 反向 | 遮盖且拒绝错配，缺图不能成功读回 | 遍历全部目标文件未见合成敏感原文，两版均标记遮盖。混用两版清单、错误项目或线程均拒绝。删除副本 PNG 后读取失败 | 通过 | offline_two_versions |
| BKP-01-01 复核与缺口 | 反向 | 拒绝不变，禁止未授权依赖，部分成功非零 | 取消、暂停和越权未写入，已有版本取消前后全目录字节一致。确认缺失及未许可图片均无版本、返回码 1。双线程仅发布 1 个，重开缺口计数 1，未写入被跳过文本，返回码 1 | 通过 | refusal_and_gaps |
| BKP-01-01 发布保护 | 反向 | 故障不移动旧引用，竞争不覆盖，未知不重发 | 第 4 次对象写入失败，交换 0 次。竞争返回 Conflict。交换已生效但丢失回执时返回 Unknown 和原版本定位，交换仅 1 次 | 通过 | failure_race_and_lost_ack |

### 写入与恢复读回

| 操作与目标别名 | 请求结果与完成通知 | 退出或中断位置 | 重启前读回 | 重开后独立读回 | 重试与副作用 |
|---|---|---|---|---|---|
| A 保存后复制 Local 到空目录 B | 两版发布成功 | 丢弃源句柄、身份目录和源库 | 无变化复用首版 | B 重开，按可信项目与设备定位，由 reader 再核对版本回执、记录和附件 | 无源库访问，无重复版本 |
| A 失败、竞争、丢回执 | Denied、Conflict、Unknown | 对象写入、条件交换、交换后 | 失败后目录仅首版可见 | 分别重开核对首版、赢家和丢回执版，最终仅这 3 版可见 | 未重发，失败或竞争留下的不可变对象不可按版本选择 |

### 限制与复验

仅同机隔离目录重开，调用方须验证目标、主体和作用域，持有授权至发布完成。单项目按完整线程封存，图片未做 OCR。未联调真实 Provider、CLI 退出码、跨进程任务日志恢复或第二台断网设备，未检验掉电、垃圾回收、正式导出和原生恢复。BKP-01-02 未执行。BKP-01 正式验收仍受阻。

## 8. 2026-12-24 B08 业务版本与首发重试复验

### 版本与验证条件

BKP-01-01，TEST-08，Linux x86_64 Core。main 基线 `a88215e7f07c579fbf260d804ef8ffda6557398d`，PR #32 的 `codex/b08` 从 `36395e0606211ccfd45307d41d1eaf040f95ed11` 返修，被测代码对应提交 `b6600f085f6955d55a7b50876cd2a2fa6e14e240`。按工作树 SHA-256 定位本轮构建。

| 文件 | SHA-256 |
|---|---|
| [封存实现](../../../crates/macaron-core/src/backup/mod.rs) | `6fb07f3dcf35999a2449e0575e8631e7153c0342ab2f2399b28a637fffba4e12` |
| [专项用例](../../../crates/macaron-core/tests/backup.rs) | `626abf1c9edb6058c149e463cd1255350e40057e355240db578affca28933d4f` |

沿用[第 7 轮](#7-2026-12-24-b08-单项目快照复验)的工具版本、模块导出、隔离目录、合成历史及 PNG 对照。新增等长合成赋值、四组项目名与线程标题及归档状态、仅元数据命中、空仓首发故障和陌生目录。仅使用测试比较材料，无真实凭证、宿主会话和远端访问。

### 执行与复跑

1. 每条 Shell 在仓库根执行 `source ../bin/dev.sh`，设置 `export CODEX_HOME=$(mktemp -d) CARGO_NET_OFFLINE=true`，退出清理临时目录。进入 `crates/` 执行 `cargo test --locked -p macaron-core --test backup`。旧实现加前三项回归，3 通过、3 失败，退出 101。等长变化和项目改名均未置 changed，重开首发返回 Storage(Conflict)。修复后 6 通过。扩测首次编译报 E0502，明确闭包的项目借用类型后复跑。
2. 最终工作树执行 `cargo test --locked -p macaron-core --lib backup::`，1 通过、1 过滤。上述 backup 集成测试 8 通过、0 失败、0 忽略。`cargo fmt --all -- --check` 和 `cargo clippy --workspace --all-targets --locked -- -D warnings` 均退出 0。
3. 根目录两条拟提交标题通过 `pnpm check:commit --title`。`pnpm check:repo` 退出 1，结构、1,058 个本地链接及 Prettier 通过，`test:ci` 的 checks、prettier、review-context 三个测试文件均退出 1，文件级 0 通过、3 失败、0 跳过，未报告具体子用例原因。

### Linux SSH 复验（MASTER）

MASTER 在本轮代码提交前的同一工作树中，从仓库根目录执行 `source ../bin/dev.sh`，使用临时 `CODEX_HOME` 和 `CARGO_NET_OFFLINE=true` 运行 `pnpm run ci`，退出 0。治理测试 12 通过，Rust 125 通过、0 失败、1 忽略、6 个测试套件为零测试，TS 31 通过、1 跳过。原沙盒的 `test:ci` 失败原因仍未确定。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| BKP-01-01 [等长变化](https://github.com/thundax-lyp/macaron/pull/32#discussion_r5042745141) | 正反 | 遮盖相同也区分原始变化，重试不写 | 两次均读得五个星号的赋值，版本数 2。各自重试版本和全目录字节不变，未检出合成值、原始 entries 的公开摘要或比较密钥字节。HMAC-SHA256 标准向量一致 | 本层通过 | equal_masks_distinct_versions、comparison_tag_matches_rfc4231_case_one |
| BKP-01-01 [元数据](https://github.com/thundax-lyp/macaron/pull/32#discussion_r5042745145) | 正反 | 项目改名、线程改标题、归档分别发布，运行状态不推进版本 | 共 4 版，变更更新时间及运行状态均复用，副本逆序核对项目名、有序根、线程标题、归档、事件和 PNG，越权读元数据 Denied | 本层通过 | metadata_versions |
| BKP-01-01 元数据风险 | 正反 | 正文清洁时仍提示并限制原生使用 | 项目标题和线程名共 2 次命中，取消后空仓，确认后两字段各 14 个星号，等长改名另存，重试复用，两版 reader 均标记遮盖，未见原值和排除的环境字段 | 本层通过 | sensitive_metadata_is_query_only |
| BKP-01-01 首发中断 | 正反 | 已核验未完成首发可重试，失引用和陌生仓拒写 | 第 4 次 put 返回 Denied，交换 0 次。重开后错误目标或密钥均 Conflict，正确绑定可发布。删除真实引用、陌生文件、伪造意图均 Conflict，拒绝前后目录字节相同 | 本层通过 | retry_first_publication |
| BKP-01-01 竞争与丢回执 | 反 | 仅赢家可见，未知不重放 | 首发赢家仅交换 1 次，Unknown 携带的版本与重开清单一致，竞争者和再次首发均 Conflict。已有版本故障、竞争和丢回执后仍仅首版、赢家和丢回执版可见 | 本层通过 | first_race_and_unknown、failure_race_and_lost_ack |
| BKP-01-01 原有保护 | 正反 | 保持第 7 轮两版及拒绝断言 | 源库销毁后两版读回、错配和缺图拒绝、取消暂停、未授权图片、部分成功及缺口计数均符合原预期 | 本层通过 | offline_two_versions、refusal_and_gaps |

### 写入与恢复读回

首发对象失败后销毁故障句柄，Local 非空，设备引用 Missing。重新复核相同绑定和未关闭的意图后用新操作 ID 发布，独立读回事件与图片。元数据样本复制后销毁身份目录、源库与合成输入，仅凭副本、可信作用域和已发布版本读回，不需要比较密钥。

### 限制与复验

调用方须独立保管设备与目标绑定的稳定随机比较密钥。归档可观察同一绑定下的版本相等性和遮盖长度。元数据仅保留项目名称、标题、有序根与归档以及线程名称、标题和归档，命中字符串整字段遮盖。首发关闭标记在条件交换前写入，关闭后中断或结果不明须人工核对，不自动重发。依赖可信 Local 目录及不可变对象，未覆盖恶意目录回滚、密钥轮换、旧试验清单迁移和掉电。第 7 轮的真实入口、第二台断网设备和 BKP-01-02 缺口仍在，正式验收受阻。

## 9. 2026-12-24 B08 轮次封存复验

### 版本与验证条件

BKP-01-01，TEST-08，Linux x86_64 Core。PR #32 第二轮返修，main 基线 `a88215e7f07c579fbf260d804ef8ffda6557398d`，`codex/b08` 被测代码提交 `c99a56ef072378af9eb91935248cf0842dfba8cf`（父提交 `2cdbcf85b4544f66d735054a3eb178ecd73d091c`）。沿用[第 8 轮](#8-2026-12-24-b08-业务版本与首发重试复验)的工具链、Local 隔离目录、合成历史及图片对照，基础轮次显式设为 completed。截至被测代码提交，相对 main 基线累计变更 6 个文件，新增 1,646 行、删除 7 行，其中封存实现 804 行、专项用例 744 行。未访问真实会话、凭证或远端。

| 文件 | SHA-256 |
|---|---|
| [封存实现](../../../crates/macaron-core/src/backup/mod.rs) | `2776167c3e1d99cc4faf3643312f393244d48a54b64a6dd92dc6fa6f4e1ffce4` |
| [专项用例](../../../crates/macaron-core/tests/backup.rs) | `4ea0a0b46cd6efefc0521c03dcc7ed54d2adb4b6c5a7d57366f962dff5fb289d` |

### 执行与复跑

每条 Shell 从仓库根执行 `source ../bin/dev.sh`，验证使用临时 `CODEX_HOME` 和 `CARGO_NET_OFFLINE=true`，退出清理。进入 `crates/`，rustc 和 Cargo 均为 1.99.1。

1. 旧实现加回归执行 `cargo test --locked -p macaron-core --test backup turn_versions`，追加独立 ID 的 interrupted 空页时 changed 为 false，1 失败、8 过滤，退出 101。
2. 保留轮次修复后执行 `cargo test --locked -p macaron-core --test backup roots_are_snapshot_only`，仅交换根顺序即触发发布，1 失败、10 过滤，退出 101。分离路径封存与业务比较后同命令通过。
3. 合并修复后执行 `cargo test --locked -p macaron-core --lib backup::`，1 通过、1 过滤。`cargo test --locked -p macaron-core --test backup` 11 通过、0 失败、0 忽略。`cargo fmt --all -- --check` 和 `cargo clippy --workspace --all-targets --locked -- -D warnings` 均退出 0。
4. 合并标题通过根目录 `pnpm check:commit --title`。原沙盒在轮次修复阶段运行 `pnpm check:repo` 退出 1，结构、1,061 个本地链接及 Prettier 通过，`test:ci` 的 checks、prettier、review-context 三个文件均退出 1，文件级 0 通过、3 失败、0 跳过，未给出子用例原因。路径修复后单独运行 `node scripts/checks/repository.mjs`，结构与 1,062 个本地链接通过，沙盒内未重跑 `test:ci`，失败原因未明。

MASTER 在 Linux SSH 环境中对本轮代码提交前的同一工作树执行全量复验。从仓库根目录执行 `source ../bin/dev.sh`，使用临时 `CODEX_HOME` 和 `CARGO_NET_OFFLINE=true` 运行 `pnpm run ci`，退出 0。治理测试 12 通过，Rust 128 通过、0 失败、1 忽略、6 个测试套件为零测试，TS 31 通过、1 跳过。

### 逐项实测与写入读回

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| BKP-01-01 轮次变化 | 正向 | 记录不变，三次变化分别发布，重复保存复用 | 首版 completed、startedAt 为 10，追加 extra 空轮次，再仅改首轮为 failed，再仅改时间为 11。共 4 版，每版重试 changed 均为 false | 本层通过 | turn_versions |
| BKP-01-01 副本 | 正反 | 脱源按版本读回，拒绝越权 | 复制后销毁源库、身份目录和输入，重开逆序核对轮次顺序、状态、时间及空轮次缺失时间。每版均只读得原事件和 PNG，清单无 items，撤销线程授权后 Denied | 本层通过 | turn_versions、verify |
| BKP-01-01 仅空轮次 | 正反 | 无事件时仍复核，遮盖前比较，不泄露原值 | completedAt 合成敏感文本命中 1 次，取消后空仓。等长变化发布两版，重试复用。重开两版均为 14 个星号、durationMs 为 42，reader 标记遮盖且记录为空。全目录未见原文、排除字段值或 items。时间对象和敏感 ID 均 Invalid，目录字节不变 | 本层通过 | turn_only_mask |
| BKP-01-01 [根路径与版本](https://github.com/thundax-lyp/macaron/pull/32#discussion_r5042841600) | 反向 | 按[同步设计 §2](../../30-designs/SYNC-DESIGN.md#2-计算输入)复用原版 | 交换根顺序、改变路径写法、更换绑定、增加敏感根均返回首版，changed 为 false，全目录字节不变。敏感根仍提示 1 次 | 本层通过 | roots_are_snapshot_only |
| BKP-01-01 新增轮次 | 正向 | 发布新根并保留消息路径 | 追加含新路径的消息后共两版。重开逐条核对两版事件，旧消息路径原样保留。首版根顺序不变，第二版封存新根，敏感根为 14 个星号，仅第二版标记遮盖，目录未见合成敏感值 | 本层通过 | roots_are_snapshot_only |

### 限制与复验

路径参与复核和遮盖回执，业务比较排除项目根及其遮盖计数。仅变更绑定时沿用原版封存的根。轮次仅封存有序 ID、终态、startedAt、completedAt 和 durationMs。时间保留整数或经扫描的文本，时长为整数，不推算缺值。未核验扩展载荷不随轮次复制。旧清单缺失轮次信息时不补造，未实测旧库迁移。第 8 轮其余保护用例复跑通过。仅同机隔离副本，真实采集、CLI、第二台断网设备和 BKP-01-02 仍待验证，正式验收受阻。

## 10. 2026-12-24 B08 线程跳过复验

### 版本与验证条件

BKP-01-01，TEST-08，PR #32 独立评审 P2，需求第 113 行。Linux x86_64 Core，Rust 和 Cargo 1.99.1，Node.js 22.23.2，pnpm 12.15.0。main 基线 `a88215e7f07c579fbf260d804ef8ffda6557398d`，`codex/b08` 第三轮返修代码提交 `d95fc51666385aceec6ad918a6c8c97504b221fd`。验证在父提交 `66ea13e98e60667b0c948e9eefd887034a9cec7f` 上应用本轮修复后的工作树中完成。沿用[第 9 轮](#9-2026-12-24-b08-轮次封存复验)合成历史、图片和隔离 Local 目录。每条 shell 在根目录先执行 `source ../bin/dev.sh`，使用临时 `CODEX_HOME` 和 `CARGO_NET_OFFLINE=true`。未访问真实会话或凭证。

| 文件 | SHA-256 |
|---|---|
| crates/macaron-core/src/backup.rs | `e8a32a3138c2e4912a836f18753ffa75d37d17c60641eb02cc3601a9392c8b4c` |
| crates/macaron-core/tests/backup.rs | `8ce2bbc1ab5ee49c595bace60c435b10b1533d1966c15aeed3b69382611c3ec0` |

### 命令与结果

前 3 项在 crates 目录执行。

1. 旧实现执行 `cargo test --locked -p macaron-core --test backup invalid_thread_is_skipped`，敏感轮次 ID 导致整体返回 `Invalid`，1 失败、11 过滤。
2. 修复后 `cargo test --locked -p macaron-core --test backup` 12 通过、0 失败、0 忽略。`cargo test --locked -p macaron-core --lib backup::` 1 通过、1 过滤。
3. 首次 `cargo fmt --all -- --check` 报两处导入顺序差异，按项目格式修正后复跑通过。`cargo clippy --workspace --all-targets --locked -- -D warnings` 通过。
4. 原沙盒在根目录运行 `pnpm check:commit --title` 通过。`pnpm check:repo` 退出 1，结构、1,063 个本地链接与 Prettier 通过，`test:ci` 的 checks、prettier、review-context 文件级 0 通过、3 失败、0 跳过，未显示子用例原因。失败原因未明。
5. MASTER 在 Linux SSH 环境对本轮代码提交前的同一工作树复验。从仓库根目录执行 `source ../bin/dev.sh`，使用临时 `CODEX_HOME` 和 `CARGO_NET_OFFLINE=true` 运行 `pnpm run ci`，退出 0。治理测试 12 通过，Rust 129 通过、0 失败、1 忽略、6 个测试套件为零测试，TS 31 通过、1 跳过。

### 逐项实测与写入读回

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| BKP-01-01 独立保存 | 正向 | 跳过首个线程 B 后仍保存 A | 三组均重开 Local，A 逐条事件、摘要与图片字节相符，清单缺口 1 | 本层通过 | invalid_thread_is_skipped |
| BKP-01-01 局部错误 | 反向 | B 不发布，重试保留缺口 | 敏感轮次 ID 报 InvalidTurns，数组标题或名称报 InvalidMetadata。B 定位拒绝，逐文件未见三种排除标记。首发及重试 exit_code() 均为 1，重试原因与版本相同，目录字节不变 | 本层通过 | invalid_thread_is_skipped |
| BKP-01-01 全跳过 | 反向 | 不发布空版本 | 第 9 轮的时间对象与敏感 ID 两例现均跳过唯一线程，返回码 1，无版本、无写入 | 本层通过 | turn_only_mask |
| BKP-01-01 项目边界 | 反向 | 整体拒绝 | B 标题非法且项目不符返回 Denied，项目标题非法返回 Invalid，均未进入确认，目标为空 | 本层通过 | refusal_and_gaps |

仅验证 Core 返回值与同机副本。含本轮补证文档的工作树相对 main 累计 6 文件，新增 1,804 行、删除 7 行。真实采集、CLI 进程退出状态、第二台断网设备与 BKP-01-02 仍待验证，验收受阻。

## 11. 2026-12-24 B08 元数据遮盖复验

### 版本与验证条件

BKP-01-01，TEST-08，PR #32 自审 P2，需求第 108 行。main 基线 `a88215e7f07c579fbf260d804ef8ffda6557398d`，被测版本为 `codex/b08` 的 `26dd25629ccd99172aa154ddf30862bb2c8eaa40` 加本轮工作树改动，对应代码提交 `3c45ce3ba0faf347e562759772f7d69431304622`。沿用[第 10 轮](#10-2026-12-24-b08-线程跳过复验)的 Linux x86_64 Core、工具版本、合成数据与隔离方式。每条 shell 从根目录执行 `source ../bin/dev.sh`，测试使用临时 `CODEX_HOME` 和 `CARGO_NET_OFFLINE=true`。

- `crates/macaron-core/src/backup.rs` SHA-256 为 `1cec9ea1829761005c05739cf69fc6793196679cdb9524912d87aac4e6a384b3`。
- `crates/macaron-core/tests/backup.rs` SHA-256 为 `5eee40f54e502d9bdaf87331ea67008a27148c2ca051624eca26b05a9d8b1102`。

### 命令与结果

在 crates 目录执行。旧实现加回归用例运行 `cargo test --locked -p macaron-core --test backup escaped_metadata_offline`，反斜杠样本预期 20 个星号，实得 19 个，1 失败、12 过滤。修复后 `cargo test --locked -p macaron-core --test backup` 13 通过，`cargo test --locked -p macaron-core --lib backup::` 1 通过、1 过滤，均 0 失败、0 忽略。`cargo fmt --all -- --check` 与 `cargo clippy --workspace --all-targets --locked -- -D warnings` 通过。

### 逐项实测与写入读回

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| BKP-01-01 遮盖范围 | 正向 | 命中字符串整字段按清单 JSON 字节数替换，扣除两侧定界引号，根路径逐项处理 | 项目标题含反斜杠、单个根含引号、线程标题含换行，各为 20 个星号。轮次结束时间含三种转义与汉字，为 23 个星号。线程名从普通命中到含控制字符，分别为 14、20 个星号 | 本层通过 | escaped_metadata_offline |
| BKP-01-01 副本读回 | 正向 | 去除源目录后独立选读两版，未命中值不变 | 仅从同机 Local 副本逆序读回两版。项目名、相邻根、轮次开始时间均保留原值，空轮次无消息，两版均标记仅供查询 | 本层通过 | escaped_metadata_offline |
| BKP-01-01 泄漏与误写保护 | 反向 | 引号及换行后的尾段也不落盘，取消不写入 | 两次提示各计 5 处，源线程名不变，逐文件未见合成命中标记和尾段。取消后目标为空，敏感轮次 ID 仍跳过 | 本层通过 | escaped_metadata_offline、sensitive_metadata_is_query_only、turn_only_mask |

原沙盒在根目录执行 `pnpm check:commit --title` 校验候选标题通过。`pnpm check:repo` 的结构、1,064 个本地链接和 Prettier 通过，`test:ci` 的 checks、prettier、review-context 文件级 0 通过、3 失败、0 跳过，退出 1。单跑 `node scripts/checks/prettier.test.mjs` 两项均报 `spawnSync … EPERM`，其余两文件原因未确认。

MASTER 在 Linux SSH 环境对本轮代码提交前的同一工作树复验。从仓库根目录执行 `source ../bin/dev.sh`，使用临时 `CODEX_HOME` 和 `CARGO_NET_OFFLINE=true` 运行 `pnpm run ci`，退出 0。治理测试 12 通过，Rust 130 通过、0 失败、1 忽略、6 个测试套件为零测试，TS 31 通过、1 跳过。

本轮仅验证已命中的元数据与现有失败保护，未扩大识别规则。含本轮补证文档的工作树相对 main 累计 6 文件，新增 1,893 行、删除 7 行。真实采集、CLI、第二台断网设备和 BKP-01-02 仍未验证，验收受阻。

## 12. 2026-12-24 B16 本地命令

BKP-01-01 为 CLI 补证。单项目两版独立发布、重复不写、部分完成与离线读回。版本、配置、复跑、保护对象和写入后读回见[同轮完整记录](QRY-01-VERIFICATION.md#4-2026-12-24-b16-本地命令)及[逐项断言](QRY-01-VERIFICATION.md#b16-逐项实测)。本层通过，缺真实来源和第二台断网设备，正式验收受阻。

## 13. 2026-12-24 B16 返修复验

BKP-01-01 在 Darwin arm64 复跑上一轮 CLI 样本，取消后仓库文件及设备引用不变。本层通过，详见[同轮条件、断言和写入对照](QRY-01-VERIFICATION.md#5-2026-12-24-b16-返修复验)。正式验收缺口沿用上一轮。

## 14. 2026-12-24 CLI 全跳过保护

BKP-01-01，TEST-08 的旧版本保护补证。环境、构建、命令与逐项实测见 [ENT-02 第 9 轮](ENT-02-VERIFICATION.md#9-2026-12-24-cli-能力与未发布结果)。撤销唯一会话的图片授权后，终端和 JSON 均未发布，目标文件不变，恢复授权后旧快照仍可查阅。仅限同机合成来源，第二台断网设备未验。

## 15. 2026-12-25 LA08 macOS

[BKP-01-01](../READINESS-BACKUP.md#old-bkp-01-01)，本机单项目明文 Local，默认遮盖。初始只含 setup 元数据的目标接受首发。确认前分别占用配置锁及目标锁、放宽 comparison 权限、混入旧配置，均退出 1，目标逐文件不变。首发后重新生成同配置的比较材料仍拒绝，恢复原材料后复用原版。取消归档后重放旧确认退出 1，原版本未变化。以新确认发布第二版，独立进程依次选读第一、第二、第一版。 预期与实测一致，本层通过。第二台断网设备及增量导出未验，Linux 待同提交复验，正式验收受阻。

### 构建与执行

基线 866f407，文档归档前 Git 树 `e258e3f667a269c9adaf88731e58c16075861fb9`。macOS 26.5.1 arm64，Rust 1.99.1，pnpm 12.15.0，官方 Codex 0.180.0-alpha.5.1，App Server stdio 实验接口。独立临时构建目录。生产 654、测试 386 个非空新增行（含抽出的 setup 校验和合成 stdio 脚本），比原预算分别多 209、51 行。

1. 在 crates/ 运行 `LA03_CODEX=<官方可执行文件绝对路径> cargo test -p macaron-cli --test projects bind_local -- --ignored --nocapture`。[实机用例](../../../crates/macaron-cli/tests/projects.rs) 使用临时 HOME、独立 CODEX_HOME、目标和两个同名合成项目。setup 后绑定 A，用 thread/start、turn/start 和回环模型分别产生一轮，thread/read 独立对照。A 归档后预览为一问一答，B 不入选。每次 backup --project 使用新 CLI 进程，按最新确认 ID 传 --confirm ID=mask。首版为归档，第二版为活动。第三次发布加入受限本地图片，最后两线程均受限。
2. [共同断言与独立读回](../../../crates/macaron-cli/tests/projects/publication.rs) 只把目标、范围和预期引用传给新进程。重新打开 Local、读设备目录，再按 LA09 Published::open 校验清单和正文，核对 CLI 引用。两版各 2 条记录。主用例 1 通过，读回子进程 1 通过。成功后删除临时样本。此处读回仅验证 Core，未走其他查询入口。
3. 同目录 `cargo test -p macaron-cli --test projects synthetic_local -- --nocapture` 在本机另验[合成 stdio](../../../scripts/tests/publication.mjs)，自行预置独立 v2 身份及绑定，改变回答产生第二版，其余复用同组断言。1 通过，子进程 1 通过。此结果不计作 Linux。
4. 根目录 pnpm check:rust、pnpm build:rust、pnpm run test:rust、pnpm check:repo 通过。Rust 主测试 175 通过，0 失败，5 忽略（独立读回用例另由父测试启动 1 次并通过），6 个零测试目标。实机另计。探索时旧构建缓存未反映编译错误，改用独立构建目录并消除 metadata 歧义。首次实机因 roots 对象数组被拒，保留原始确认输入并提取路径后通过。远程图片探针被 turn/start 拒绝（-32600），改用隔离本地 PNG 复验。

### 按引用读回

| 来源 | 顺序 | 快照 ID | 清单 SHA-256 |
|---|---|---|---|
| 官方 | 1、3 | 458d6c13-5293-49d4-a6e7-76e5bce97813 | 7248f590f7491a753b0047148d85370228e47901ca850104f4e2a79713f7bf09 |
| 官方 | 2 | 1b3e8ba4-42bd-4ad4-9021-8ce78d25a334 | 0fd382c2b4ceec44b49753955d0044a256b2a19a9c2e99af7d62ce0089d8fdee |
| 合成 | 1、3 | ccc2f032-c740-47c5-8834-dad5604bd13a | e0c56c1c727772f554dc0ab2db5658dea9deea4eff5f7465040eac9d83c82f62 |
| 合成 | 2 | acf895c2-948c-445f-a939-7e9c9757db58 | d93a31668c0ca495afcf877ec7b0fe953abe28ab9a7f254d70abf8fe5349e506 |

## 16. 2026-12-25 LA08 原确认复验

BKP-01-01 沿用[前轮](#15-2026-12-25-la08-macos)条件、命令和预期，macOS 两种来源全部断言复验通过。原确认重发取回相同清单，错误确认及内容变化后重放均退出 1，目标不变。Linux 待同提交验证，正式验收受阻。 [复验构建、计数与两版摘要](REL-02-VERIFICATION.md#9-2026-12-25-la08-原确认复验)。

## 17. 2026-12-25 LA08 失败重试

BKP-01-01 沿用[前轮](#16-2026-12-25-la08-原确认复验)样本和断言，macOS 两种来源复验通过。第二版在明确失败后重新确认发布。Linux 同提交待复验，正式验收受阻。 [本轮构建、测试数和独立读回](REL-02-VERIFICATION.md#10-2026-12-25-la08-失败重试)。

## 18. 2026-12-25 LA08 Linux

[BKP-01-01](../READINESS-BACKUP.md#old-bkp-01-01)，据 E 回传的 4f5bed2 脱敏实测记录。预期保留两版，无变化不增加版本。首发后普通调用返回 changed=false，旧 ID、日志和目标文件未变。阶段 1 改变回答，重新确认后新版 ID 不同。独立进程按旧、新、旧顺序读取，第三次旧版 ID 和清单摘要与第一次相同。 与[macOS 同版用例](#17-2026-12-25-la08-失败重试)核对，指定断言在各自来源条件下通过。Linux 官方宿主未验证，正式验收受阻。

### 双平台版本对照

Linux 使用 4f5bed282514ede307ba4d1bf3776438876bf4c5，Git 树 4d3faecabfc7360ff622ae0506d0662c115276f3。E 用 gh api 核对 commit 与 tree，下载该提交源码包并核对解包重建的树。压缩包 SHA-256 为 2cee385170712bfa5f1c8b696176ccd60d254abc59803de414f76bb8aa5f7e47。B 本地核对 commit、tree 和远端任务分支一致。macOS [最终实机和合成复验](REL-02-VERIFICATION.md#10-2026-12-25-la08-失败重试)使用同一实现与测试，归档前的树与提交仅差证据文档。两端各自生成独立样本，核对各自写入与读回引用。

### Linux 执行与隔离

Ubuntu 24.04.5 LTS x86_64，内核 7.0.0-44-generic，Node.js 22.23.2、pnpm 12.15.0、rustc 和 Cargo 1.99.1。临时源码、CODEX_HOME、TMPDIR、Cargo target 和 Local 相互隔离。Cargo 构建、Rust 测试和 Rayon 并行度均为 2。[测试用例](../../../crates/macaron-cli/tests/projects/publication.rs)预置 v2 身份和绑定，[合成来源](../../../scripts/tests/publication.mjs)提供项目 p、线程 a/b、非空问答和合成敏感标记。默认 mask。阶段 0、1 改变回答，阶段 2、3 依次阻止部分及全部媒体。真实 CLI 调用 Core 与 Local。未在 Linux 开放 setup。

- 在临时源码根运行 `pnpm run test:rust`，退出 0。主测试 158 通过、0 失败、3 忽略。忽略项为 owned_service、official_projects、publication::reopen，后者由父用例启动，独立通过 1 项，共 159 次通过。8 个零测试目标为 App Server lib、local，CLI lib、main、setup 及三个 crate 的 Doc-tests。
- 从 crates/ 运行 `cargo test -p macaron-cli --test projects synthetic_local -- --nocapture`，退出 0，父测试和独立读回各 1 通过，各过滤 2，另计。以下四个版本各在新进程中按 V0、V1、V0 校验，核对完整清单引用，每次 2 条记录。
- 首次安装遇到 ERR_PNPM_STORE_DIR_OPEN_OPERATION_LOCK。隔离 HOME、PNPM_HOME、XDG 目录及 store，授权后重试 `pnpm install --frozen-lockfile --store-dir="$D/store" --network-concurrency=2 --child-concurrency=2` 成功，D 为临时目录。根目录 `pnpm check:repo` 退出 0，1917 个链接和格式通过。E 已清理临时源码、存储、构建和日志，原仓库干净。

| Linux 运行 | 版本 | 快照 ID | 清单 SHA-256 |
|---|---|---|---|
| 定向 | V0 | a17e82f8-424d-486c-89bd-02a62c9bc1e1 | e6aae497ad3740853f8a1195a307f5a4cdd9c779364d9e49eb660d90d4fb6bab |
| 定向 | V1 | e31ff03d-41b4-4eba-97ca-1ac671e94853 | 51ecd67db55eb3440b2bd42048573da1059e73592cc76a414788b36c4361d33b |
| 工作区 | V0 | 4e3ceeee-7aa5-4b08-ad15-f8b36e1700de | aceaa7a913ac8a32cc19fbb565c6cb2fd13f995c00870c51777d0a30affdbc73 |
| 工作区 | V1 | 1b178e37-a3ba-4323-92d5-4a36ab24bc83 | 562753ce207a9c93d6faeb9706a355eccc41ff1a4792a06d610d147768b9f116 |

分别占用配置目录锁、目标目录锁，将比较材料权限放宽至 0644，混入异常 local.json，均退出 1。释放锁、恢复 0600 并移除异常配置后核对目标与故障前逐字节一致。首发后替换比较材料退出 1，无确认项。未覆盖真实跨设备迁移、官方原生恢复及续聊。

## 19. 2026-12-25 LA08 列表整合

BKP-01-01，macOS arm64 官方隔离宿主与合成 stdio 两组样本复跑[上轮写链断言](#17-2026-12-25-la08-失败重试)。首发后无变化复用，第二版另存，旧版仍能独立读回。 预期与实测一致，本层通过。Linux 旧轮次不覆盖此次整合，待同版复验，正式验收受阻。

原分支 eef8b30 整合 LA10 主线 7caed97，归档前 Git 树 94fd6b56854a5daaa4a87795d02d3f264ea3ad84。相对 7caed97 非空生产 676 行、测试 466 行，含抽取的共用校验，较预算多 231、131 行。[实机环境、隔离样本和命令](#15-2026-12-25-la08-macos)不变。组合测试初稿借用临时快照字符串导致 E0597，改由查询闭包接收自有字符串后通过编译。

在 crates/ 指定 LA03_CODEX 运行 cargo test -p macaron-cli --test projects bind_local -- --ignored --nocapture，官方非空项目父测试、子进程各 1 通过。根目录 pnpm check:rust、pnpm build:rust、pnpm run test:rust 通过。主测试 186 通过、0 失败、5 忽略、6 个零测试目标，另有合成来源读回子进程 1 通过。包含 5 项预置配置 CLI listing 测试。

[独立新进程](../../../crates/macaron-cli/tests/projects/publication.rs)在不连接宿主的情况下用 LA10 Published::page 列出两版，创建时间非递增，两版 ID 均命中已保存引用。每版再按快照列会话，均为 1 条，按所得引用打开，更新时间与列表相同。以下两组均按第一版、第二版、第一版读回，每次 2 条记录。正式配置的组合验证在 Core 列表层，CLI 列表仍按 LA10 预置授权测试，未从存储内容推导新增权限。

| macOS 来源 | 顺序 | 快照 ID | 清单 SHA-256 |
|---|---|---|---|
| 官方 | 1、3 | 075488fe-3cea-48cb-acb8-f9144f6447aa | cdb9f3cc85598647c5aff5935691fe807131f28ba88ffb9b7b01af5e235f7295 |
| 官方 | 2 | 3f80cc4a-eb62-4995-9677-3133205836ee | bea9b35e558ed99502410e815f2bcf1d82bda4df23d74e8b01e854bfb60aad7b |
| 合成 | 1、3 | bc2327fb-2015-4ca7-a09b-92466e7ad7d2 | 8085a7c9aded588f514b2b1359aee5b5f97d74fb3efc5420347f2c5f810bb10d |
| 合成 | 2 | 2529bb7f-f7ba-4b04-9265-fcdcddd3cf43 | 3a005d317a7a4a910f27163e745aa2cf412b7e04bb277e2fcb6c6233a0d2f459 |

## 20. 2026-12-25 LA08 首发暂存

BKP-01-01，macOS 官方隔离项目与合成 stdio 沿用[列表整合轮次](#19-2026-12-25-la08-列表整合)输入与断言。首发暂存明确失败后重新确认可保存，旧版复用和两版列表均通过。 本层预期与实测一致，Linux 新版待复验，正式验收受阻。

[首发故障对照、构建、测试数与两版读回](REL-02-VERIFICATION.md#13-2026-12-25-la08-首发暂存)。

## 21. 2026-12-25 LA08 Linux 列表整合

BKP-01-01，E 回传 eced720 实测。两版 ID 不同，无变化复用首版，日志和存储不变。独立进程读回旧、新、旧，每版 2 条。 本轮指定断言通过，Linux 官方宿主未验证，不能覆盖后续返修，正式验收受阻。

被测提交 eced7200b31d91935e5c5499810436c48004ab88，Git 树 09dff1a57975aa80cc03d5b696c51497b2361b55，crates 树 eff2e3deafa39b4781187e7d48276b78ab0aaa48。E 通过 GitHub API、归档标识与解包重建核对，源码包 SHA-256 为 edd789168211c757269e3cc5e7db20c67d96c847112c99d2793c441bded7d8b1。Linux x86_64，7.0.0-44-generic，ext4，Node.js 22.23.2、pnpm 12.15.0、Rust/Cargo 1.99.1，CPU 0、1，构建与测试并行度 2。沿用[隔离、命令与样本](#18-2026-12-25-la08-linux)，项目 p、线程 a/b、回答变化与受阻图片。首次安装遇 ERR_PNPM_STORE_DIR_OPEN_OPERATION_LOCK，改临时 store 冻结安装成功。pnpm check:repo 通过 2066 个链接及格式，pnpm run test:rust 主测试 169 通过、0 失败、3 忽略，另有读回 1 通过，8 个零测试目标，忽略项和零测试目标同第 18 轮。

从 crates/ 运行 cargo test -p macaron-cli --test projects synthetic_local -- --nocapture，主测试及读回子进程各 1 通过，各过滤 2。offline snapshots=2 threads=1+1 masked=true。V0 为 5bca8acf-7136-4577-9b90-078d6f926515，清单 SHA-256 为 3f4624df45ff8d802b960a7734a86c9cc16e5ba9769632e7c3b4a3833bd7f4d9。V1 为 926bd298-6936-450a-9a7e-bacdc9d6ef4c，清单 SHA-256 为 309f27d6365e3a0c779ae2f529fd6750e7f1cbea766f7f51c65f75d821b32c20。V0 复读一致。锁占用、比较材料权限放宽或替换、混入 local.json、缺日志、外来对象和旧确认均被拒绝。E 已清理临时环境，原仓库干净。

## 22. 2026-12-25 LA08 离线核实

BKP-01-01，macOS 官方隔离宿主和合成 stdio，沿用[首发暂存轮次](#20-2026-12-25-la08-首发暂存)用例并补测独审问题。重试首发后仅有一个已发布版本，无变化复用，第二版另存。新进程按旧、新、旧读回，合成样本逐条断言回答 first、second、first。 本层预期与实测一致。Linux 新版待验，正式验收受阻。

[代码提交、故障注入、命令、计数与两版独立读回](REL-02-VERIFICATION.md#15-2026-12-25-la08-离线核实)。

## 23. 2026-12-25 LA08 连续取回

BKP-01-01，macOS 两种来源复跑[上轮断言](#22-2026-12-25-la08-离线核实)。连续取回均为原快照和清单。两版列表、旧版复读与合成回答 first、second、first 对照通过。 本层通过，Linux 新版待验，正式验收受阻。

[代码提交、输入、命令、计数和独立读回](REL-02-VERIFICATION.md#16-2026-12-25-la08-连续取回)。

### Linux c1d4bc2 历史补验

BKP-01-01，E 核对 c1d4bc2223146b917dc34c564b961c4355727052 解包树一致，合成 stdio 与真实 CLI、Core、Local 通过上轮断言。未测新增回执用途及官方宿主。[命令与读回](REL-02-VERIFICATION.md#linux-c1d4bc2-历史补验)。

## 24. 2026-12-25 LA08 回执用途

BKP-01-01，macOS 两种来源复跑[上轮断言](#23-2026-12-25-la08-连续取回)。两版并存，无变化复用，离线列表及旧、新、旧读回一致。合成正文依次为 first、second、first。 本层通过，Linux 新版待验，正式验收受阻。

[代码提交、输入、命令、计数和独立读回](REL-02-VERIFICATION.md#17-2026-12-25-la08-回执用途)。

## 25. 2026-12-25 LA08 双平台复验

BKP-01-01，6b22799，macOS 与 Linux 指定 CLI 子集通过。Linux 官方宿主、物理断网、跨设备迁移和原生续聊未验，正式验收受阻。

预期两版并存，无变化复用。两端退出 0，changed=false，ID、日志和目标字节不变。第二版 ID 不同。独立进程清空继承环境重开，列表两版各一会话，按旧、新、旧核对每版 2 条记录及清单，合成正文 first → second → first。Linux offline_two_versions 另核事件和图片摘要，拒绝伪引用、错误作用域及线程。

Linux 最后一次定向执行，E 用临时只读 Node 程序重算合成对象 SHA-256，与新进程读回核对。两版线程 a 均遮盖 1 处、跳过 0，索引来源与清单匹配，旧版复读 ID、摘要、正文一致。

| 项目 | V0 | V1 |
|---|---|---|
| 快照 | 1b27b7f4-8638-49e3-8cb2-71b06748548d | 909c73fc-208a-4016-8273-99b79e595fa3 |
| 清单字节 | 1138 | 1130 |
| 清单 | 32729dbfe0f85c670c2d55f8f9259faf9594012911037a04db80bdbc90e2ce6e | eb768c89fdb36bcb33bd45f8e6fa68207636d2c90a7ac083c78800bf6a0938fc |
| 回执 | d59e974a2ff80397b01f2528bef6c9c4b5b6a3ec687243b77dbd66ac33fba426 | 9af253cf5d1fc6b2c3179dbb4c799171a898a0a24ec34bf10cc913e0754f2974 |
| 索引 | 3b0a621cbc0d8d3b3927a4265eae08d60ada9828aa5010da58159e1a60a3be91 | 89f8ac6ade87f3c57313bc988267bdcff1c14db091a1f99da6155116d797fe6b |
| 段 | 47c83c45061f07332e28cd2dca73f0b3a028ea8ece228f213fcab4d2a1596320 | a245115954e0c6336d53ba8172c4c15bb4e89747f519b06bd741de8f8033b007 |

[双平台输入、命令、计数与独立读回](REL-02-VERIFICATION.md#18-2026-12-25-la08-双平台复验)。

## 26. 2026-12-25 LA15 文档核对

沿用[本轮版本、样本限制与核对步骤](PRJ-01-VERIFICATION.md#2-2026-12-25-la15-文档核对)。仅核对文档，产品测试 0 项，运行断言受阻。

| 场景 | 正反向预期 | 文档核对结果 | 未验证项 |
|---|---|---|---|
| [BKP-01-01](../READINESS-BACKUP.md#old-bkp-01-01) · TEST-08 | 有效版本可读，零命中不报备份成功 | 矩阵区分两版读回与连续零命中，后者要求无新 ID、无空发布、旧引用不变 | 零命中保护及正式配置 CLI 离线读取待验 |

保留 [#46 双平台发布与独立读回](#25-2026-12-25-la08-双平台复验)的原结论。[execution.rs](../../../crates/macaron-app-server/src/in_process/archive/execution.rs) 仅在发布时分派正式 setup，预置读取须通过 legacy_only。不能据发布成功推定正式配置可直接用 CLI 离线读取，待 LA17 补证。

## 27. 2026-12-25 LA16

BKP-01-01 官方空项目未发布，非空两版独立 Core 读回。 正式配置 CLI 离线读取待验。

基线 8f918e6，文档前测试树 6109c38d7b1e3302ca83a4a38419e21ee292e280。macOS arm64、Rust 1.99.1、pnpm 12.15.0、Codex 0.180.0，隔离构建目录及临时 HOME、CODEX_HOME、明文 Local，默认遮盖。仅合成内容。

- 在 crates/ 执行 `LA03_CODEX=<官方原生二进制> cargo test --locked -p macaron-cli --test projects bind_local -- --ignored --exact --nocapture`。首次 npm 启动脚本握手 TimedOut，1 失败。换原生程序后默认构建的测试清单缺子进程，改用全新 CARGO_TARGET_DIR，最终父测试和独立读回子测试各 1 通过。真实空项目预览活动和归档均 0，正式执行退出 1，无新 ID，目标不变。非空活动 1、归档 0、用户和回答各 1。旧参数实测 -32600，普通枚举命中。归档状态变化后另存第二版。
- [独立子进程](../../../crates/macaron-cli/tests/projects/publication.rs)通过已有 Core 授权重新打开发布物，按第一版、第二版、第一版核对快照 ID、manifest、每版两条记录、合成回答及遮盖，均符合预期。未验证正式 CLI 离线读取、另一台断网设备或 Linux 官方宿主。
- [TR-37](../../90-research/evidence/TR-37.md) L51-S1 原预览稳定为零，旧 capture 在已知 ID 前失败。合成 RPC 分开复演零命中、同 cwd 的空归属、错项目、拒绝授权和附属线程。先 project/list，再限定 thread/list，普通请求省略旧字段。已知 ID 冲突只读元数据，正文请求 0。未连接 SSH。未知稳定遗漏仍无法证明，预览只报观察值。
- [合成发布](../../../scripts/tests/publication.mjs)在两版后分别返回空集、遗漏原成员、空归属、附属记录。四次均未发布、未报完整、未返回新快照，逐文件核对目标含引用和发布日志字节不变。另测未知和 SSH 形式选择，均拒绝。混合媒体仍按项报告跳过。未授权或无法确认时保留基线，未实现 Default 正向判断。
- 根目录 pnpm check:rust、pnpm build:rust、pnpm run test:rust、pnpm check:repo。首次全量 40 通过、1 失败、2 忽略、3 个零测试目标，非法 JSON 请求多出提示。限定到指定项目后全部命令通过，最终含读回子进程共 190 通过、0 失败、5 忽略、6 个零测试目标。实机另计。仅核对备份执行前提示，未覆盖更早的候选选择界面。

## 28. 2026-12-25 LA16 零命中复验

BKP-01-01 预置项目双列表为零，终端和 JSON 均拒绝发布。

原审指出 21e2ee5 的预置配置要求非空授权，补查会覆盖双列表零命中或提前返回通用错误。原轮正式配置空项目结果仍有效。返修测试树 9affbfcf0a44c92befae7b2248c80fea6896ef32，环境同第 27 轮，隔离构建。

1. 在 crates/ 执行 cargo test --locked -p macaron-cli --test archive empty_lists_preserve_count_and_prior_version，1 通过。[预置 CLI 测试](../../../crates/macaron-cli/tests/archive.rs) 使用临时单项目、授权一个 ID。空仓及已有一版分别模拟元数据可读或拒绝，两种输出共八次。预期和实测均为先 project/list、活动与归档各一次 thread/list，再对授权 ID 发一次 includeTurns=false 的 thread/read，正文请求 0。退出 1，终端和 JSON 均报告观察到 0 条、覆盖未知、未发布及补查结果，无快照 ID。
2. 每次独立逐文件核对目标及 .macaron，引用、基线和日志无变化。已有版本由预置 CLI 独立进程按原快照 ID 读回首版回答。Core local_scope_before_body 补查空归属、错归属及附属线程均保留分类且无正文。正式配置的独立读回仍限 Core。
3. 根目录 pnpm check:rust、pnpm build:rust、pnpm run test:rust、pnpm check:repo 通过。含子进程 191 通过、0 失败、5 忽略、6 个零测试目标。按第 27 轮命令另跑官方 0.180.0 bind_local 与 publication::reopen 各 1 通过。其余未验项沿用原轮。

## 29. 2026-12-25 正式配置断源读回

BKP-01-01 / TEST-08。同名 A、B 两个非空项目仅绑定 A。两次发布的快照 ID 不同，关闭来源后新进程每版仅列出 A 的一条会话。 本轮限 macOS 明文 Local 单项目 CLI，整项仍受阻。补第二台设备独立选读与 Linux 官方宿主。

沿用[本轮构建、隔离样本、命令、独立对照、失败及复验计数](QRY-01-VERIFICATION.md#34-2026-12-25-正式配置断源读回)。不重复计数。

## 30. 2026-12-25 联合确认与断源复验

BKP-01-01。新进程两版读回与目标不变复验通过。[复验版本、命令、样本和计数](QRY-01-VERIFICATION.md#35-2026-12-25-联合确认与断源复验)与 QRY-01 共用，上一轮其余适用范围和缺口不变。

## 31. 2026-12-25 Local RPC v1

BKP-01-01 / TEST-08。正式绑定单项目，两版断源独立读回，无变化重试不改目标。

### 构建、命令与隔离

macOS 26.5.1 arm64，rustc 1.99.1，pnpm 12.15.0，基线 e10a67c，含本轮改动的 crates 树 `5989964a6dacd9f4f5c2486a888e708aded6947d`。[独立 TCP 客户端](../../../crates/macaron-cli/tests/projects/data_rpc.rs)按[数据会话 v1](../../20-interfaces/INTERFACE.md#local-数据会话-v1)组帧。官方 codex-cli 0.180.0 通过 stdio 协商实验能力。临时 HOME、CODEX_HOME、项目 A/B、明文 Local 目标分开，每次生成新目录并在退出时清理。用 project/create、thread/start、turn/start 与本机合成响应建立两个同名项目的非空会话。CLI setup、project list、project bind 只绑定 A，不预置阅读许可。

在 crates/ 设置隔离 CODEX_HOME 和指向官方二进制的 LA03_CODEX，运行 `cargo test --locked -p macaron-cli --test projects -- --ignored --skip publication::reopen --nocapture --test-threads=1`。5 通过、0 失败、2 过滤，含本轮独立客户端 1 项。首次直接运行全部 ignored 时 5 通过、1 失败，单独调用 publication::reopen 缺父用例提供的 LA08_SAMPLE，报 NotPresent。正确入口 bind_local 拉起该子进程读回通过。下列五项共用一次运行，不累加。共发送 75 帧，含配置连接 2 帧、握手、负例和主动丢弃响应，不含 CLI 和宿主 stdio。

### RPC 逐项断言

- BKP-01-01。独立确认默认遮盖和阅读许可。首版 `8efa60a5-e3f9-4b3a-8ebd-e70107adba48`，第二版 `79458f35-2dc5-4ac8-93e5-e430a155bec0`。重试返回原 ID、changed=false，目标逐文件字节相同。第二轮追加后两版 ID 不同。断源核对版本与会话列表，旧、新、旧均可选读。
- REL-01-01。取消并附阅读同意仍未发布、未获阅读许可。发送第二版 Confirm 即关闭连接，新连接第一项业务请求为 Batch，核实第二版。未知批次和直接重发确认均拒绝，断源再查回执相同，目标不变。恢复来源后增加带未授权本地图片的线程，一项跳过、部分发布，success=false，Batch 读回同版及 skipped=1。两条均含本地图片时 skipped=2、published=false，无版本 ID，目标不变。
- QRY-01-02。停止宿主并移走来源目录，CLI 对照另禁网、禁读来源和写目标。Snapshots 每页 1 条，Threads 仅 A。用 thread/read 独立核对工具输出和回答标记，正文含预定问句、回答、工具输出与独立 PNG 摘要，只有新版含第二轮标记。响应无敏感样本值、B 正文或图片载荷。
- QRY-03-01。旧版首段截断，在发布新版后用原游标续读，下一段起点等于上段终点，切换快照拒绝。断源按轮和条目每页 1 条，逐轮汇总与 CLI 相同，条目逐页核对 CLI 并拼接验证样本。历史命令探针先做阳性对照再删除，读后未重建。
- QRY-04-01。配置端 Backup、数据端配置令牌与错误令牌、超期握手、操作越界均断开。换连接续确认、跨项目、其他线程、未许可、替换目标、CLI 撤权及重新授权后重用旧列表和条目游标均无业务结果，仅固定错误。新首页恢复可读。对照拒绝前后目标，无越权发布。

仅验证同机原生启动方和独立环回客户端。未模拟公网断网、浏览器、第二台设备、加密或 Linux，未覆盖所有原生条目及模型输入。五项整体验收仍受阻。

### 回归与迁移核对

根目录 `pnpm run ci` 最终退出 0。Rust 209 通过、0 失败、8 忽略，服务库单测、CLI 主程序单测及三包文档测试共 5 个目标零测试。TypeScript 31 通过、0 失败，Chromium 面板 1 项跳过。首次采集退出码时 zsh 保留变量 status 使外围命令失败，改用 rc 完整重跑。另在 crates/ 设置 LA12_CLI 指向本次构建的 macaron，执行 `cargo test --locked -p macaron-app-server --test local -- --ignored`，官方配置 RPC 1 通过、0 失败。上述独立运行与默认忽略项分列。

对照基线 CLI history.rs 前 537 行及 archive/listing.rs 前 59 行与 [Core 投影](../../../crates/macaron-core/src/query/mod.rs)，原样迁移 558 个非空行，其余差异为请求借用、模块路径、可见性及列表函数命名。CLI 保留终端输出，回归覆盖遮盖、附件、分片、控制字符和分页。crates 差异 +1568/-584，排除锁文件、空行和原样迁移后生产 394 行、测试 585 行，较估算分别少 206、115 行。

## 32. 2026-12-25 RPC 许可隔离

BKP-01-01。沿用[第 31 轮](#31-2026-12-25-local-rpc-v1)的 macOS 环境、样本构造、命令及五项断言，在 79ac5ef 后的 crates 树 `62ab30f685e7af3f71a53d03ef50002a62a80dd1` 重跑。此前 75 帧验证未区分 CLI 与 RPC 许可，不能据此认定授权隔离通过。

首次返修运行 4 通过、1 失败。Core 对照内部 rpc 类型时未映射用户选择 grant，联合确认返回 failed。修正选择映射后 5 通过、0 失败，独立客户端合计 84 帧，含配置连接 2 帧。首版 `62ee51f4-1324-4bca-bc28-028a7f069547`，第二版 `289e694f-165b-4d9a-8b08-2189eac91933`。无变化、取消、部分发布、全跳过、断线查批次、断源版序与分页、图片摘要及越界负例均通过。平台及整项缺口不变。

QRY-04-01 新增对照。Both 取得明确列出本机数据 RPC 的阅读问题。另一 Publish 连接仅收到发布问题，取消后调用 Consent 断开，Both 原问题仍能授权。CLI 撤权后重授仅 CLI 许可，CLI 列表成功而 RPC 首页拒绝。Both 另发 Consent 并明确 grant 后新首页成功，重放与旧列表游标均拒绝。无来源连接及额外发布。

返修后同命令复验配置 RPC 1 通过。pnpm run ci 退出 0，Rust 209 通过、8 忽略、5 个零测试目标，TypeScript 31 通过、1 跳过，均无失败。相对基线 crates +1690/-597，原样迁移 558 行，生产 491、测试 609 个手写非空行，分别比估算少 109、91 行。

## 33. 2026-12-25 续页范围复验

BKP-01-01。[续页范围复验](QRY-03-VERIFICATION.md#27-2026-12-25-续页范围复验)同轮重跑本场景，含[原断言](BKP-01-VERIFICATION.md#rpc-逐项断言)及[许可隔离](BKP-01-VERIFICATION.md#32-2026-12-25-rpc-许可隔离)。同机子集通过，整项范围与缺口不变。

## LV01 macOS 2026-12-25

BKP-01-01 RPC 首发后无变化重试引用不变，再追加发布新版。第二轮在查批次取得新版后也重试，changed=false、新版 ID 和目标字节不变。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。
