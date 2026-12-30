# REL-03 版本支持范围验收证据

[需求](../../10-requirements/REQUIREMENTS.md#7-业务需求与验收) · [验收分册](../READINESS-RELIABILITY.md#rel-03) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

[93e6d2d 三种存储复验](REL-02-VERIFICATION.md#19-2026-12-27-三种存储批次复验)覆盖 macOS 开发子集。此前见 [LV01 实测](#lv01-macos-2026-12-25)，双平台验收受阻。

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| <a id="sample-rel-03-01"></a>REL-03-01 | Mac CLI 和 Core 开发验证 | 受阻 | [93e6d2d 三种存储复验](REL-02-VERIFICATION.md#19-2026-12-27-三种存储批次复验)。旧记录按原格式读取，未知仓库拒绝覆盖 | 真实跨版本恢复与三端持久基线仍待验 |
| REL-03-01 | Core 合成版本与方法证据 | 受阻 | [B03](#2-2026-12-24-b03) 判定层通过，[投影复验](#3-2026-12-24-b03-投影复验)结果相同，见[主线复验](#4-2026-12-24-b03-主线复验) | 在真实新旧宿主核对方法、恢复与基线 |
| REL-03-01 | macOS CLI 本机候选 | 受阻 | [LA03](#5-2026-12-25-la03)及[主线整合](#6-2026-12-25-la03-主线整合) 旧宿主拒绝，实验能力缺失、未知结构、重复 ID、跨来源游标和两次读取漂移均不返回部分结果 | 未验证跨版本恢复和持久基线 |

## 2. 2026-12-24 B03

### 版本与验证条件

REL-03-01，TEST-38。Core 主测 `53cf05a`，Darwin arm64、Memory。隔离、命令、工具链与清理见[同轮记录](BKP-02-VERIFICATION.md#8-2026-12-24-b03)。[versions_a](../../../crates/macaron-core/tests/domain/snapshot/versions.rs) 专项 1 项通过，工作区复跑通过，0 失败。无真实宿主，方法能力由样本独立输入。

### 逐项实测与独立读回

| REL-03-01 输入 | 组数 | 预期与实测一致 |
|---|---|---|
| 格式 1 无编码号 | 1 | ReadOnly，旧段原字节返回，错误起点及误作新索引均 Index |
| 旧版混用新编码、新版缺编码、未知格式或编码 | 4 | Reject |
| 格式 2 编码 1，仅握手、缺任一方法证据或客户端关闭任一方法 | 5 | ReadOnly |
| 两个开关和两项方法证据齐备 | 1 | Candidate，仍需来源、目标及授权检查 |

11 组各自从存储读取旧段与基线哨兵，逐字节与初始常量相同，对象数保持 2。未迁移或回写。合成段与内存哨兵不能证明旧客户端实机行为、完整跨版本 Snapshot 恢复、续聊或生产基线保护。

## 3. 2026-12-24 B03 投影复验

REL-03-01，TEST-38。格式 2 增加投影描述符后，在 `7cd94b7` 原环境复跑[上述 11 组](#2-2026-12-24-b03)判定与独立读回，专项 1 项通过，旧段与保护哨兵不变。命令、隔离及工作区结果见[同轮证据](BKP-02-VERIFICATION.md#9-2026-12-24-b03-投影复验)。实机跨版本恢复仍受阻。

## 4. 2026-12-24 B03 主线复验

REL-03-01，TEST-38。被测 `4b7ca78` 整合主线风险扫描，版本判定逻辑未变。[同轮环境、命令及结果](BKP-02-VERIFICATION.md#10-2026-12-24-b03-主线复验)。重测[第二轮矩阵](#2-2026-12-24-b03)，专项 1 项通过，0 失败。旧段原样只读 1 组，拒绝 4 组，能力不足只读 5 组，候选 1 组。每组独立读取 2 个对象，旧段与基线哨兵字节均不变。方法证据仍为模拟输入，跨版本实机恢复受阻。

## 5. 2026-12-25 LA03

[REL-03-01](../READINESS-RELIABILITY.md#old-rel-03-01) · TEST-38 · CLI 补证。预期及实测一致，旧宿主拒绝，实验能力缺失、未知结构、重复 ID、跨来源游标和两次读取漂移均不返回部分结果。未验证跨版本恢复和持久基线，正式验收受阻。

[同轮构建、环境、样本、命令及失败复验](BND-01-VERIFICATION.md#9-2026-12-25-la03)。隔离 CODEX_HOME 下用 0.161.0 执行 project list --json 返回受限、退出 1。0.180.0-alpha.5.1 实机通过。Rust capture 集成测试两例覆盖合成分页、请求白名单及异常响应，未协商实验接口时只有握手两帧。

### LA03 无人值守复验

2026-12-25，自审发现公共选项 --non-interactive 被误判为外部来源。修正后以代码与测试树 65b63017026136720900a9608e549dd146d7de42 沿用本轮环境、样本与命令。实机 1 通过，附加该选项前后 JSON 首页与游标一致，三页对照、来源拒绝和漂移检查均通过。pnpm check:rust、pnpm build:rust 通过，pnpm run test:rust 139 通过、0 失败、2 忽略、6 个零测试目标。原验收缺口不变。

### LA03 接口快照复核

2026-12-25，独审第 1 轮补齐[开发版接口说明](../../20-interfaces/INTERFACE.md#macaron-session-sync-调用边界)。代码与测试仍为 3b5f1b6，同环境同命令复验，官方隔离项目列表测试 1 通过，Rust 工作区 139 通过、0 失败、2 忽略、6 个零测试目标。未扩大候选枚举的验证范围，原缺口保留。

## 6. 2026-12-25 LA03 主线整合

REL-03-01 沿用上一轮样本与预期。在 a786a5f 合入 main e9592f3 的树 6d0a192e8194c86dc3c0a70625b034c60a0cf689 上复验。[共同环境、命令与结果](BND-01-VERIFICATION.md#10-2026-12-25-la03-主线整合)。合成异常响应和未协商能力拒绝测试通过，实机项目枚举未请求正文。 两条 CLI 路径独立验证，未验证配置落盘或后续任务执行，正式验收仍受阻。

### LA03 PATH 执行位复验

2026-12-25，[PR 36 意见](https://github.com/thundax-lyp/macaron/pull/36#discussion_r5051938247)。沿用主线整合轮的隔离环境与断言，PATH 前置无执行位的同名普通文件，后置官方 0.180.0-alpha.5.1。cacb379 加回归样本后首页受限，实机测试 1 失败。项目列表按执行位过滤后，树 4ff58b5cd07cbecb8cadb303532cc2135f00f8c9 在 crates/ 复跑 cargo test -p macaron-cli --test projects -- --ignored，1 通过，三页与官方对照一致，旧游标仍拒绝。pnpm check:rust、pnpm build:rust 通过，pnpm run test:rust 145 通过、0 失败、2 忽略、6 个零测试目标。未覆盖执行位存在但 ACL 拒绝执行的情形。正式验收仍受阻。

### LA03 启动权限复验

2026-12-25，独审第 4 轮。主线整合轮同环境，普通用户拥有 PATH 前置 codex 文件，后置官方 0.180.0-alpha.5.1。ba49c4d 加回归样本后 0644 通过，0645 在首页失败（实机用例 1 失败）。树 1d7a85c685647cc05f92e62e90548cef022940b7 保留原候选过滤，仅在创建进程返回 PermissionDenied 时继续查找。crates/ 下 cargo test -p macaron-cli --test projects -- --ignored 1 通过，两组分别核对三页、请求白名单及旧游标拒绝。改以前置可启动的 /usr/bin/true 模拟握手中断，两组均返回受限，未改用后置宿主。pnpm check:rust、pnpm build:rust 通过，pnpm run test:rust 145 通过、0 失败、2 忽略、6 个零测试目标。未单独验证扩展 ACL。原正式验收缺口保留。

## LV01 macOS 2026-12-25

REL-03-01 Core versions_a 旧格式只读，未知格式拒绝，哨兵不变。未做真实旧客户端迁移。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。

<a id="evidence-rel-03-02"></a>

## REL-03-02 拒绝不兼容写入

2026-12-29 macOS arm64，基于 d969df8 的未提交工作区，按下方历史记录同一口径计算的 200 个 Rust 文件清单 SHA-256 为 `743a058175cf94dcc537b52117b363842c199d07b739d04790f89cbf79971bc7`。隔离 CODEX_HOME 下运行 `pnpm run ci`，以下两项通过。

- `switch::incomplete_capabilities_and_unknown_header_are_not_empty` 验证未知仓库版本不能当作空目标初始化。
- `damage::unknown_package_is_never_imported_or_rewritten` 验证无效包不能校验通过、恢复或读取，原件不变。

仅覆盖本机合成样本，不证明真实跨版本或其他平台通过。

## 历史验证记录（已退出验收）

开发期间未产生需兼容的加密数据。以下仅保留当时的验证事实和其他证据引用的摘要算法，不作为现行需求、迁移计划或通过依据。

| 现行需求号 | 旧样本号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|---|
| [REL-03-02](../../10-requirements/REQ-RELIABILITY.md#rel-03-02) | — | macOS arm64，Local CLI | 受阻 | [旧格式拒写](#legacy-refusal) 两个合成样本通过 | 已退出，不再补验 |

<a id="legacy-refusal"></a>

### 2026-12-29 旧格式拒写

在 d969df8 的未提交工作区运行 `pnpm run ci`。Rust 输入清单 SHA-256 为 `ea583dd11013d4a331eccd17710bd0d5099da9e9b59ac41b26cb2cade97b54c5`。按仓库根目录相对路径、C 排序，对 crates 下当前 Git 跟踪及未忽略的 200 个 Rust 源文件、Cargo.toml、Cargo.lock、rust-toolchain.toml 逐文件运行 `shasum -a 256`，再对清单求同一摘要。使用临时 CODEX_HOME 和合成文件，无需真实账户或历史数据。

- [仓库识别](../../../crates/macaron-cli/tests/setup/switch.rs) `switch::incomplete_capabilities_and_locked_header_are_not_empty` 通过。用匹配数据集的旧加密标记和有效引用模拟非空库。探测得到 Locked，配置预演退出 1，提示旧加密仓库。对照预演前后的配置、目标及备选目录，路径、权限和文件字节一致。
- [独立包](../../../crates/macaron-cli/tests/archive.rs) `damage::legacy_sealed_package_is_never_imported_or_rewritten` 通过。向旧包标识附加合成字节。验证、恢复、读取会话都退出 1。每次递归比对样本目录中的文件路径和字节，原件未变，未新增明文文件。

此次只验证旧格式标识的拒绝路径。未尝试迁移或解密，未据此判断完整旧库可读、可迁移或其他后端通过。
