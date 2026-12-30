# CFG-01 已验证的存储配置验收证据

[需求](../../10-requirements/REQUIREMENTS.md#cfg-配置与凭证) · [验收分册](../READINESS-CONFIGURATION.md#cfg-01) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

[Local 加入与切换](#local-加入与切换-2026-12-26) 为 macOS 开发验证，另见[配置锁竞争复验](#配置锁竞争复验-2026-12-26)。三端正式验收受阻。历史轮次见 [LV01](#lv01-macos-2026-12-25)。另见[Linux 挂载与权限复验](#linux-挂载与权限复验-2026-12-26)。

| 场景编号 | 适用条件 | 本层验证 | 正式验收 | 判定依据 | 剩余缺口与下一步 |
|---|---|---|---|---|---|
| <a id="sample-cfg-01-01"></a><a id="sample-cfg-01-02"></a><a id="sample-cfg-02-03"></a><a id="sample-bkp-01-01"></a><a id="sample-rel-02-01"></a><a id="sample-rel-02-05"></a>CFG-01-01～02、CFG-02-03、BKP-01-01、REL-02-01、REL-02-05 | macOS S3 CLI 和 Core | 已测子项通过 | 受阻 | [S3 隔离服务](#s3-隔离服务-2026-12-27)与[探测和正式批次复验](#s3-探测与正式批次复验-2026-12-27) | 系统库、加密、其他服务与三端组合待验 |
| CFG-01-01～02、CFG-02-03、BKP-01-01、REL-02-01、REL-02-05 | Mac Git CLI、Core | 已测子项通过 | 受阻 | [Git 专用仓库](#git-专用仓库-2026-12-26)和[批次与匿名探测复验](#git-批次与匿名探测复验-2026-12-26) | 远端认证、加密组合与跨端验收 |
| <a id="sample-dev-01-01"></a><a id="sample-dev-01-03"></a><a id="sample-dev-01-04"></a><a id="sample-dev-01-05"></a><a id="sample-sel-03-07"></a>CFG-01-01～02、DEV-01-01、DEV-01-03～05、SEL-03-07 | macOS CLI Local | 已测子项通过 | 受阻 | [加入与切换](#local-加入与切换-2026-12-26) | 加密、跨机来源授权与恢复及三端正式验证待补 |
| CFG-01-02 | macOS 本机 RPC | 通过 | 受阻 | [目标复验](#10-2026-12-25-la12-目标复验) 启动目标与已保存目标不一致时拒绝，原配置不变。[LA12](#9-2026-12-25-la12) 空目标经确认初始化，CLI 读回同一数据集。未知目录拒绝，原文件不变。 | 补加密加入、其他存储与正式入口 |
| CFG-01-02 | Core 内存存储 | 通过 | 受阻 | [F05 实测](#逐项实测) | 补真实后端、空目标确认、解锁加入、拒绝降级与零上传验证 |
| CFG-01-02 | macOS CLI，TEST-01 | 通过 | 受阻 | [LA01 ACL 复验](#5-2026-12-25-la01-acl-复验) 空目录返回候选，非空、扩展 ACL、仅追加、锁冲突、权限和路径异常拒绝 | 缺 RPC、实际加密库，明文提交见 LA02 |
| CFG-01-02 | macOS CLI Local | 通过 | 受阻 | [LA02](#6-2026-12-25-la02) 确认空目标后建立明文仓库，拒绝覆盖并可重开。[复验](#7-2026-12-25-la02-复验) 拒绝缺失来源与配置目录的大小写别名。[主线整合](#8-2026-12-25-la02-主线整合) 初始化与重开通过 | 补 RPC、加密仓库加入与其他后端 |

## 2. 2026-12-24 F05

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | CFG-01-02，TEST-01，RPC 产品流程的补证，按 d098851 矩阵归档 |
| 被测交付物 | [a5ca9af098d06c6cd7860fc88d177e3ef95439dd](https://github.com/thundax-lyp/macaron/blob/a5ca9af098d06c6cd7860fc88d177e3ef95439dd/crates/macaron-core/tests/storage.rs)，本轮实测，提交前对应代码，见 [PR #11](https://github.com/thundax-lyp/macaron/pull/11) |
| 环境与接入 | Darwin arm64，Cargo 1.99.1，pnpm 12.15.0。无原生连接 |
| 隔离与样本 | 临时 CODEX_HOME，每次新建 Memory。空实例及 encrypted、unknown 各一个单键样本，另用 next 和独立 Archive 修订 |
| 独立对照 | 预置 protected 字节、对象数 1、无 head。两个写者先读同一版本，按固定顺序提交 |

### 执行与复跑

在 crates/ 连跑两次 `cargo test --locked -p macaron-core --test storage`，每次 3 通过、0 失败、0 忽略。根目录 `pnpm check:repo` 12/12、`pnpm run ci` 均退出 0。测试结束释放内存并移除临时目录。复跑从新实例开始。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 本层判定 | 证据定位 |
|---|---|---|---|---|---|
| CFG-01-02 空探测与去重 | 正向 | 空与非空可区分 | 空实例 0 对象、head 缺失。两类非空均返回 false，未知目标缺标记，重复写后仍各 1 对象 | 通过 | cfg_01_02_probe |
| CFG-01-02 权限及覆盖 | 反向 | 失败不能解释为空 | 读拒绝为 Denied，拒写为 Denied，条件能力缺失为 Unsupported，异内容 Conflict。head 仍缺失，原字节不变 | 通过 | cfg_01_02_probe |
| CFG-01-02 条件更新 | 正反向 | 仅一方成功 | 悬空目标 Missing。建引用后首写成功，旧版本和重复创建均 Conflict，读回 v2 指向 next | 通过 | competing_snapshots_and_lost_receipt |
| CFG-01-02 回执丢失 | 反向 | 冻结原操作 | 修改后注入 Unknown，第二次调用未进入写闭包。旧 Storage 发布也返回未知，异内容被拒绝 | 通过 | legacy_revision_uses_immutable_object 及竞争用例 |

### 写入与恢复读回

head 返回未知后经 read_ref 读回 v3，get 分别读回 protected 和 next。旧接口和对象接口均读回 [1]。同进程核对，无重启或跨进程去重证据。

### 限制与复验

仅覆盖Core 内存存储。补真实后端、空目标确认、解锁加入、拒绝降级与零上传验证。其余子场景未在本轮验证。

## 3. 2026-12-25 LA01

### 版本与验证条件

CFG-01-02，TEST-01，基线 e647eaf，开发构建 429e64a，macOS 26.5.1 arm64，Rust 1.99.1，pnpm 12.15.0。四组独立临时样本，每组使用空 HOME、独立 CODEX_HOME 和本机目标，初始权限 0700。清空子进程环境后指定隔离路径，不启动宿主或 RPC。

### 执行与复跑

根目录执行 pnpm check:rust、pnpm build:rust、pnpm run test:rust 均成功。工作区 141 通过、0 失败，owned_service 由生命周期套件另行驱动，本次忽略。App Server 库、CLI 库与主程序及三个文档测试目标均为零测试。[进程测试](../../../crates/macaron-cli/tests/setup.rs) 4/4 通过。初编译的 Request 引用错误已修复。

### 逐项实测

预期仅空目标可用。setup --storage local --path <目标> --encrypted false --dry-run 及追加 --json 均退出 0，返回空目录候选，默认 mask，提示推荐加密和明文风险。持有排他锁、0300、0500、0755、未知文件、模拟锁定元数据、符号链接、父级跳转、来源或 HOME 重合、目标缺失及来源链接均退出 1。

### 写入与恢复读回

预期无持久变化。各次进程调用前后独立遍历隔离树，对比路径、权限、链接目标及可读文件内容，均一致。0300 目录只比较目录自身。成功预览前后再次执行 setup --json，完整响应相同。

### 限制与复验

缺 RPC、实际加密库、提交与重探测。仅验证本机候选，能力依据 Local 声明、挂载类型、访问检查和实际目录锁，未试写或模拟不支持条件发布的挂载。非空统一拒绝，未识别真实加密格式。正式验收受阻。

## 4. 2026-12-25 LA01 复验

### 版本与验证条件

CFG-01-02，TEST-01。沿用[首轮](#3-2026-12-25-la01)环境与四组隔离样本，增加第五组独立空目录。ca46053 加目录标志检查及回归用例，开发版 macaron SHA-256 为 `1ba3925274bc032b277acd381d1f71773ba3bedf08d8121f40caf9fd765e6cef`。

### 执行与复跑

首轮自审发现 0700 目标设置 uappnd 后错误返回 0，同目录替换失败 EPERM。现读取目录描述符的仅追加与不可变标志。根目录 pnpm check:rust、pnpm build:rust、pnpm run test:rust 通过。142 通过、0 失败，首轮相同的 1 项忽略和 6 个零测试目标。

### 逐项实测与独立读回

[setup 进程测试](../../../crates/macaron-cli/tests/setup.rs) 5/5 通过。chflags uappnd 后期望拒绝，实测退出 1 并提示条件发布能力不足。chflags nouappnd 后同一目录文本与 JSON 预览均恢复退出 0。前后目录树对照无变化，首轮摘要比较及六种非法调用退出 2 均复验通过。仅验证本机 CLI，首轮正式验收缺口不变。

## 5. 2026-12-25 LA01 ACL 复验

### 版本与验证条件

CFG-01-02，TEST-01。[前轮](#4-2026-12-25-la01-复验)环境和五组隔离样本，另加独立 ACL 样本。8fa5255 加 Darwin ACL 检查及测试，开发版 macaron SHA-256 为 `c863dc8915dc8f352740f3ac4918be491c65a0b0580fec1b5d4a778bafb1e0e4`。

### 执行与复跑

前轮自审发现 0700 目标附加 everyone deny delete_child 后仍退出 0，独立替换失败 EACCES。现只读查询目标目录描述符，拒绝扩展 ACL。根目录 pnpm check:rust、pnpm build:rust、pnpm run test:rust 通过。143 通过、0 失败，仍为 owned_service 忽略及 6 个零测试目标。

### 逐项实测与独立读回

[进程测试](../../../crates/macaron-cli/tests/setup.rs) 6/6 通过。chmod +a "everyone deny delete_child" 后按预期退出 1，提示条件发布能力不足。chmod -N 后同目录文本与 JSON 预览退出 0。目录树、摘要对照和非法调用退出 2 均通过。未区分允许发布的 ACL，含扩展 ACL 的目标统一拒绝。仅本机 CLI，正式验收缺口不变。

## 6. 2026-12-25 LA02

### 版本与验证条件

macOS 26.5.1 arm64，Rust 1.99.1，pnpm 12.15.0。e9592f3 加本轮 Rust 差异，debug macaron SHA-256 为 `fdfa8e787dba3373f7f6d15026de0ae9595d30a51bea4aac16b72b74243d8ddd`。TEST-01、TEST-03、TEST-20 的 CLI 补证。每例使用独立临时 HOME、CODEX_HOME 与 Local，初始为空，旧版另造单项目配置。不启动原生服务。

### 执行与独立读回

根目录执行 pnpm check:rust、pnpm build:rust、pnpm run test:rust 均退出 0。150 通过，0 失败，owned_service 忽略，6 个目标零测试。[setup 进程与故障用例](../../../crates/macaron-cli/tests/setup.rs) 13/13 通过。

| 场景 | 操作和预期 | 实测 |
|---|---|---|
| CFG-01-02 | setup --storage local --path 目标 --encrypted false --json 取得问题，以原参数加 --confirm 答复保存，预期无会话上传 | 保存退出 0。独立 Local 读 repository 版本 1，目标仅引用与明文数据集对象 2 文件，来源仍空，目录 0700、文件 0600。旧预置只读，权限放宽拒绝 |
| CFG-01-02 | 比较材料创建失败、模拟配置尚未发布、损坏比较材料或同路径复制仓库，预期不覆盖 | 注入失败后身份保留、目标不变。将配置改回 pending 模拟提交前，摘要和预览退出 1。还原配置后可重开。损坏、复制均拒绝，失败前后树对照一致 |
| DEV-01-03 | 新进程 setup --json 和同目标重入应沿用身份 | 两次结果与保存结果一致，bound=false，UUID 与 Device::open 一致 |
| ENT-03-01 | 取消、锁竞争、原路径换空目录、插入未知文件应不写，两进程并发应只提交一次 | 拒绝退出 1，树中路径、权限和字节不变。并发退出码 0 和 1，重放失败，新进程可读 |

仅验证协作写入、稳定祖先下的本机明文配置。未做断电、真实崩溃、完整五分钟等待或自动恢复。未接通项目绑定、云端、加密加入、RPC、真实会话发布和跨入口验收。

## 7. 2026-12-25 LA02 复验

### 版本与复现

沿用第 6 轮 macOS、依赖和隔离条件。原构建 d9b2b15 分两例复现。空 HOME 下设 CODEX_HOME 为 HOME/.MACARON，原命令取得问题后保存退出 0，来源实际出现，目标新增两文件。另例取得问题后移走目标并同名新建 0700 空目录，旧答复退出 1、目标仍空，但缺 confirmations。前轮未断言这两项。

### 返修验证与独立读回

d9b2b15 加本轮 setup 差异的 debug macaron SHA-256 为 `cccb18b254b73548fe0b116486cefb764436dc6715774e2fc9c0d85219b87b65`。另将 git merge-tree 生成的 875bec1 与 d9b2b15 拟合并树导出，覆盖同两份 Rust 改动，组合构建 SHA-256 为 `102d3c5df032845f0a061e862dece6fdab07286e6241c77faa0fefdccbf696d5`。分别在两份工程根运行 pnpm check:rust、pnpm build:rust、pnpm run test:rust，均退出 0。分支 152 通过，组合 156 通过，均 0 失败、1 忽略（owned_service）、6 个零测试目标。[setup](../../../crates/macaron-cli/tests/setup.rs) 均 15/15 通过。

- CFG-01-02 同一大小写别名在请求、预览、携带其他来源的确认时均退出 1，无确认项。来源仍不存在，独立对比 HOME 与目标树无变化。保守拒绝 HOME 下不存在且名称含非 ASCII 字符的直接子目录。
- ENT-03-01 同名换空目录后退出 1、success=false，返回不同 ID、明文提示和保存选项。旧答复不写入，取消与非法目标均无新问题。用新 ID 明确保存才成功，新进程摘要已配置，旧目录保持空。
- DEV-01-03 第 6 轮重开与 Device::open 对照再次通过。仅本机 CLI 层，未扩展第 6 轮验收范围。

## 8. 2026-12-25 LA02 主线整合

### 组合与命令

7c0425b 合入 3534608（含 #36、#39），macOS 26.5.1 arm64，Rust 1.99.1，pnpm 12.15.0，debug macaron SHA-256 为 `94b783c7ce71069d732d1d1acb0e514ac34d180da7e3356529ebc9f39bf5a9d0`。隔离临时 CODEX_HOME，沿用第 6、7 轮合成 Local 样本。根目录 pnpm check:rust、pnpm build:rust、pnpm run test:rust 退出 0。163 通过、0 失败，owned_service 与 official_projects 默认忽略，6 个零测试目标。后者另跑如下。

### 预期与独立读回

- CFG-01-02、DEV-01-03、ENT-03-01 的 setup 15/15。预期并实测来源别名拒绝无写入，换目录须重新确认，并发仅一次成功，中断保留现场。新进程摘要、Device UUID、独立仓库引用与权限一致，空来源未新增内容，目标只有两文件。
- #36 的 [项目枚举样本](BND-01-VERIFICATION.md#9-2026-12-25-la03)单独使用官方 0.180.0-alpha.5.1。crates/ 下 LA03_CODEX 指向该二进制，cargo test -p macaron-cli --test projects -- --ignored 1/1。两种 PATH 遮挡模式下各建三个同名合成项目，分页与独立 project/list 对照一致，旧游标拒绝。
- #39 的 [遮盖复核](SEC-01-VERIFICATION.md#13-2026-12-25-la07-组合复验)相关 Core backup 18/18，包含内容和目标重验、图片授权、取消及版本复用。CLI archive 6/6，覆盖预置备份与离线读取。capture 5/5、args 3/3、doctor_a 4/4。

仅复验同一构建下的独立入口。未将新配置接入项目绑定或真实会话发布。前轮断电、真实崩溃及正式验收缺口保留。

## 9. 2026-12-25 LA12

CFG-01-02 本层按预期通过。空目标经确认初始化，CLI 读回同一数据集。未知目录拒绝，原文件不变。正式验收仍缺加密加入、其他存储与正式入口。

基线 e60abf8，代码与测试树 a315536fed5d3e7ac395bf179aea9debd66f0a24。macOS 26.5.1 arm64，Rust 1.99.1，pnpm 12.15.0。私有临时 HOME、CODEX_HOME、目标与两个同名项目根分离。应用内官方 0.180.0-alpha.5.1 经 stdio initialize 开启实验能力，project/create 建样，project/list 枚举。无真实会话。独立 TCP 客户端调用 [Local 服务](../../../crates/macaron-app-server/src/local.rs)，另启 debug macaron setup --json 核对配置、设备、绑定与根。

[用例](../../../crates/macaron-app-server/tests/local.rs)首轮 1 通过、1 失败，初始化文件数误期望 1。核对 Local::initialize_empty 写入元数据对象和 repository 引用，修正预期为 2 并核对引用。绑定前后逐文件比对，无新增发布。pnpm check:rust、pnpm build:rust 通过，pnpm run test:rust 170 通过、0 失败、4 忽略、6 个零测试目标。crates/ 内 LA03_CODEX 指向上述宿主，LA12_CLI 指向本次构建，cargo test -p macaron-app-server --test local -- --include-ignored 2 通过、0 失败。受信启动方提供地址和令牌，未联调 GUI、启动器或其他后端。

## 10. 2026-12-25 LA12 目标复验

CFG-01-02 启动目标与已保存目标不一致时拒绝，原配置不变。本层通过，前轮正式验收缺口保留。

[共用复现、构建、断言与计数](BND-01-VERIFICATION.md#16-2026-12-25-la12-目标复验)。

## LV01 macOS 2026-12-25

CFG-01-02 空目标经确认初始化，配置 RPC 错误目标拒绝，CLI 重读无变化。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。

## Linux 挂载与权限复验 2026-12-26

CFG-01-02，基线 27ea938 加工作区修复。Ubuntu 24.04.5 ARM64 Docker，OverlayFS，独立 HOME、CODEX_HOME、空 Local 目标。修复前只读目标预览误报成功，确认保存后留下 comparison、identity 和 pending。此次仅验证新初始化，不清理历史残留。

- 在 crates 运行 `cargo test --offline --locked -p macaron-cli --test setup -- --include-ignored`，16 项通过。[只读挂载回归](../../../crates/macaron-cli/tests/setup.rs)需 bwrap，普通 CI 默认忽略。分别只读绑定 HOME 或目标，测试预览、请求确认和提交此前在可写环境获取的有效确认。六次均退出 1，提示只读，不返回确认，目录树不变。恢复可写后初始化及重开成功。HOME、.macaron、目标各设 0750 均指出对应目录及 0700 要求，不回显路径。
- 运行 pnpm build:native，Linux ARM64 包 SHA-256 为 `3eda22bfd92cd79cf8855ad95cd841c847d4aaae2dca21888e6634591d3e3bb6`。独立校验并解包，版本 JSON 一致。用解包 CLI 重做六次只读拒绝、0750 HOME 拒绝和可写重开。按[解包运行方法](QRY-01-VERIFICATION.md#解包运行与回归范围)复跑官方 Codex 0.180.0 合成会话，配置服务 1 项、项目组 5 项通过，数据 RPC 86 帧。
- Docker 根目录 pnpm run ci 通过。Rust 209 通过、9 忽略、5 个零测试目标。TypeScript 31 通过，隔离 Chromium 1 项跳过。macOS setup 17 项通过。未模拟校验后并发重新挂载，未验 Linux x86_64，不改变 LV01 状态。

## Local 加入与切换 2026-12-26

开发验证关联 TEST-01、TEST-03、TEST-37，限 Local 明文配置。基线 d858d52cd8c74834e0f3687a81af74b3b9de9132，基线到首轮 e6a31690588cfb80faadfa5b098c6e10b5ec7f82的 git diff --binary 限 crates 的 SHA-256 为 6f18c2c6e77df1bdb9cb6d11eb818feb8d552a0717244e9897aff346788af14e。生产新增 256 行、删除 61 行，测试新增 505 行。macOS 26.5.1 arm64，Rust 1.99.1、Node 24.19.0、pnpm 12.15.0。每例独立临时 HOME、CODEX_HOME、项目及仓库。官方 Codex 0.180.0 通过 stdio RPC 创建合成项目和会话，模型响应来自本机回环样本。

### 命令与结果

根目录 pnpm install --frozen-lockfile、pnpm check:repo 和 pnpm run ci 通过。Rust 按结果行含子进程统计 222 通过、0 失败、9 忽略，另有 5 个零测试目标。TypeScript 32/32，含 Chromium，无跳过。宿主补测单独列示，不与 CI 相加。LA03_CODEX 指定 /Volumes/storage/utm-data/setup/macaron-ci/bin/codex，PATH 优先使用该目录，MACARON_HEADLESS_SHELL 指向本机 Google Chrome 可执行文件。宿主补测从 crates 执行以下命令。

- `cargo test --locked -p macaron-cli --test storage_config -- --include-ignored --test-threads=1` 25/25，含 [切换与身份](../../../crates/macaron-cli/tests/setup/switch.rs) 及[真实发布读回](../../../crates/macaron-cli/tests/setup/host.rs)。
- `cargo test --locked -p macaron-cli --test projects -- --ignored --skip publication::reopen --test-threads=1` 主用例 5/5，父用例另启独立读回 1/1。
- LA12_CLI 指向本轮 target/debug/macaron，执行 `cargo test --locked -p macaron-app-server --test local -- --ignored --exact official` 通过 1/1。
- 初次指定不存在的 setup 测试目标，未执行。改用 storage_config 后原 18 项通过。新增用例首跑 22 通过、1 失败，通用无路径断言误拒合法绑定根，改为对照受支持的绑定摘要。首次 projects 直接运行全部忽略项时 5 通过、1 失败，单独启动的子进程缺 LA08_SAMPLE。按上述父用例入口复跑通过。

### 场景与独立读回

| 场景 | 预期与实测 |
|---|---|
| CFG-01-01～02 | 空目标仅确认后初始化。预览、取消、未知非空、只读权限、锁冲突及加密标记均未误写。逐项撤去内存适配器读、写或条件发布能力后拒绝，独立统计对象为零。已知明文库经确认加入，未改变原仓库。 |
| DEV-01-01、DEV-01-03～05 | 同主机不同安装同名但 UUID 与引用名不同。改名重开 UUID 不变，重装后新号与两旧号均不同。指定旧身份被拒。独立打开 Local 读取原引用和对象，加入前后目录树一致。 |
| SEL-03-07 | 临时预览 B 读出其 UUID。取消、损坏候选密钥和准备后校验失败，重启仍读 A。两进程确认不同目标仅一方提交。A→B→A→B 各自绑定同一项目并授权，原读取句柄在 B 拒绝。实际发布后新进程 snapshot list 逐库读回对应快照，B 发布未改 A 的日志及仓库。 |

未验证 Linux、Windows、新旧版本升级、三种后端的 Skill 问答、凭证页、加密解锁、来源历史临时读取、旧设备重新授权及恢复后首次发布。识别仓库元数据不保证可发布到已有来源仓库。原有单项目发布限制保留。以上不作为三端正式验收。

## 配置锁竞争复验 2026-12-26

CFG-01-02、SEL-03-07，沿用上轮 macOS 环境与隔离样本。首轮 e6a3169 在 Ubuntu 24.04 上两次 storage_config 均为 21 通过、1 失败、2 忽略。[首次](https://github.com/thundax-lyp/macaron/actions/runs/51956112288/job/160638805159) 来源移回后旧绑定答复仍可使用。[第二次](https://github.com/thundax-lyp/macaron/actions/runs/51956112288/job/160639551211) 首次失败项通过，切到 B 后申请离线许可返回 None。两次必需门禁均失败。

原取消测试只断言返回错误。锁不可用与已取消都满足该断言，但只有后者会移除 bind.pending。该断言、锁获取和取消逻辑与基线相同。临时诊断在来源离线时持有配置锁，取消返回目录锁错误，原确认项内容不变。释放锁并恢复来源后可提交旧答复。对照组在释放锁后先成功取消，独立检查待确认文件消失，恢复来源后旧答复被拒。两条路径分别用 cargo test --locked -p macaron-cli --test storage_config -- --exact replaced_root_or_source_invalidates_saved_selection 执行，各 1/1。移除诊断后原用例单跑 1/1。

两个用例都在其他线程启动 CLI 的测试进程内连续获取非阻塞锁。Unix 下复制的文件描述符仍能持锁，原描述符关闭后立即重取可能失败。新增对照显式复制描述符并关闭原件，分别复现取消未生效和离线许可返回 None。原 CI 未记录锁持有者，无法追溯确认是否由并发启动继承。两条直接调用 Core 的用例改在独立测试进程执行，保留真实并发确认和所有原有业务断言，增加取消结果与文件读回。未改生产逻辑或重试业务请求。

相对 d858d52 的 git diff --binary 限 crates 摘要为 4d6bcd63afdefe388c3536690ad5f6c441679fed96aabb7f1891b9ff8df0aaf6。本次新增测试 55 行，删除 1 行。

返修后在 crates 执行 cargo test --locked -p macaron-cli --test storage_config -- --test-threads=12 连续 10 轮，每轮 24 通过、0 失败、1 个宿主用例另测。按上轮命令执行指定宿主补测，storage_config 25/25、projects 5/5、读回子进程 1/1、App Server 1/1。根目录 pnpm check:repo 和 pnpm run ci 通过，Rust 结果行共 222 通过、0 失败、9 忽略、5 个零测试目标，TypeScript 32/32 含 Chromium。独立测试进程由父用例校验，不重复计数。以上为本机开发复验，不能代替新提交的 GitHub CI。

## Git 专用仓库 2026-12-26

### 版本与验证条件

CFG-01、CFG-02、BKP-01、REL-02 的 macOS 开发补证。前置核对 [RST-04 第 3～6 轮](RST-04-VERIFICATION.md#3-2026-12-26-阅读权限复验)、[CFG-02 第 6 轮](CFG-02-VERIFICATION.md#6-2026-12-26-默认绑定独立读回)和 [CFG-03 整合复验](CFG-03-VERIFICATION.md#4-2026-12-26-整合新版回执)。基线 28324626d6d974847580561ee0ed21f60745d6cb，基线到 7e43c3faf864b58d4d6ff5aa27c1b8c7358cda77 的 `git diff --binary` 限 crates 摘要为 e13b8e6e66c9c78840684ec1fe4a437b6c95d0b9ed02393a9e51c29fcb8d229b。生产与测试新增或修改非空行分别 859、417。debug macaron SHA-256 为 5f7467f24baaf555a69a0e9d6bfa2d96ef9a7df54d01e0640838c928357206bb。

macOS 26.5.1 arm64，Git 2.50.1，Rust 1.99.1，Node 24.19.0，pnpm 12.15.0。每次新建私有临时 HOME、CODEX_HOME、项目及合成 bare 仓库。来源和两个目标分别创建原生项目及设备，用正式 CLI 配置 Local 后切换至 Git。官方 Codex 0.180.0 经 stdio RPC 调用，模型服务使用回环样本。浏览器使用独立配置和内存凭证库。产品测试不连接项目远端、个人仓库或真实系统凭证库。

### 执行与复跑

PATH 首项设为 /Volumes/storage/utm-data/setup/macaron-ci/bin，LA03_CODEX 指向该目录 codex，LA12_CLI 指向本克隆 crates/target/debug/macaron，MACARON_HEADLESS_SHELL 指向 Google Chrome。根目录执行 `pnpm build:rust` 后在 crates 执行以下命令。父用例启动私有子进程，临时目录随用例释放。

```sh
cargo test -p macaron-core --lib git::tests -- --test-threads=1
cargo test -p macaron-cli --test args
cargo test --locked -p macaron-cli --test projects -- --include-ignored --skip publication::reopen --skip encrypted::driver --test-threads=1
cargo test --locked -p macaron-app-server --test local official -- --ignored
cargo test --locked -p macaron-cli --test storage_config -- --include-ignored --test-threads=1
cargo test --locked -p macaron-cli --test credential_handoff -- --include-ignored --test-threads=1
```

### 逐项实测与独立读回

| 场景 | 样本及预期 | 本轮实测 |
|---|---|---|
| CFG-01-01～02、TEST-01 | [参数](../../../crates/macaron-cli/tests/args.rs)与[正式 CLI](../../../crates/macaron-cli/tests/projects/git.rs)仅接受明确的私有本机仓库，预览不写入，已有数据集加入不继承设备 | file 本机绝对路径通过，网络主机、UNC、父级穿越、用户信息、查询和片段拒绝。预览及 dry-run 后 for-each-ref 为空。确认前改为 0500 或插入陌生提交均退出 1，无本机配置，前者仍无引用，后者保留原唯一提交。成功初始化和两次加入由新进程 setup 读回同一数据集、不同于来源的设备 ID |
| CFG-01-01、CFG-02-03 | [临时页及非交互](../../../crates/macaron-cli/tests/credential_handoff.rs)在端口关闭后调用 Git 验证器，凭证维护不发布 | 隔离 Chromium 向临时页提交合成值。回环 git http-backend 仅对正确 Bearer 授权开放空仓读取，错误或匿名被拒绝。更新、取消、复用、撤销后分别读到新值、新值、新值和空。服务端零引用，默认 Local 绑定不变。无授权非交互 HTTP setup 退出 1，组合凭证页退出 2，目标无连接且目录树不变 |
| BKP-01-01、TEST-08 | [两版恢复](../../../crates/macaron-cli/tests/projects/git.rs)每批一次提交，重复确认复用，断开来源后指定版本续聊 | 首次初始化后连续备份两次，每次重放同一确认返回原快照且 changed 为 false。独立 rev-list 计数 2、3，ls-tree 与 show 读回设备引用版本 1、2。移走来源目录，两台目标各用新克隆，缺映射拒绝，映射后分别恢复 2、4 条消息。重启后 thread/read 属于目标项目，旧轮为空。thread/resume 和新增轮次的模型请求分别包含第一轮或前两轮问答，随后是新输入。恢复前后分支尖端不变 |
| REL-02-01、REL-02-05、TEST-07、TEST-34 | [Core 竞争与回执](../../../crates/macaron-core/src/storage/git_tests.rs)同一父提交准备两批，第二批过期拒绝，丢弃成功响应后只查证 | A 推送后 B 的旧候选被拒绝，裸库尖端未变，树仅含 A 设备。B 重读重算后推送并丢弃进程响应，按提交独立查证成功。新客户端读回 A、B 引用均为 1，内容各自匹配，分支仅 3 个提交，父提交为 A。查证过期候选返回未知，不增加提交。分支被删后旧计划无法重建，LFS 指针拒绝且保留初始化提交 |

### 调试与边界

Core 最初两次各 2 通过、1 失败。客户端钩子拒绝时可能没有 porcelain 拒绝行，结果误判未知。增加专用克隆内的拒绝标记并在核对远端后区分拒绝与未知，重跑 3 通过。参数 4 通过。首次宿主串行补测仅排除 reopen，11 通过、1 失败，独立启动 encrypted::driver 缺父进程的 VAULT_ARGS，报 NotPresent。改按加密 Local 的父子进程分工复跑。

本轮只覆盖 Mac 同机开发样本。HTTP 验证限合成空仓读取，实际发布使用 file 本机 bare 仓库。未验证公网 HTTPS、真实系统库、服务端授权策略、真实断网、原生历史重建、LFS 实体传输、加密组合、三端九组与其他产品入口。竞争和响应丢失在 Core 适配器层注入，未替代完整进程崩溃与重启矩阵。正式验收仍受阻。

### 本轮检查

修正后补测均退出 0。projects 主进程 11 通过，reopen 两个子进程各 1 通过，driver 由 encrypted_restart 启动。official 1、storage_config 25、credential_handoff 8 通过，无失败或零测试补测命令。复验包括 Local 重启续聊、原文拒写、冻结撤权、固定版本重试及临时页。

根目录 pnpm run ci 通过。Rust 结果行含子进程 247 通过、0 失败、16 默认忽略。5 个零测试目标为 App Server 库、CLI 主程序及三个包的文档测试。TypeScript 32 通过、0 失败，含隔离 Chromium 和生命周期场景驱动的 owned_service。补测与 CI 不合计。文档更新后另执行 pnpm check:repo。

## Git 批次与匿名探测复验 2026-12-26

### 范围和环境

按独审第 1 轮 P1、P2 复验，原候选 7e43c3faf864b58d4d6ff5aa27c1b8c7358cda77，整合 #66 的 4a3c87110976e3384fca648884cd69d4704d6907。主线到本轮的 `git diff --binary` 限 crates 的 SHA-256 为 c60bfba166324b8cb7b77fb4b7497a42d287dda1aff6d8ce49be9b08628534f2。生产和测试分别 975、573 个新增或修改的非空行。补充 Git 回执显示前的 debug macaron SHA-256 为 aeafcb84bd71cbc97c10c00121fe447a694d006ead1c94fd603c13e19d59a6fa。环境、隔离、版本与前轮相同。

### 逐项实测和独立读回

- CFG-01-01、CFG-02-03、TEST-01。新建五个隔离 [Git HTTP 探测](../../../crates/macaron-cli/tests/credential_handoff.rs)样本，内存凭证库各有旧值。带新凭证读取成功后匿名请求分别返回 503、连接中断、200、401、403。预期仅后两种允许更新。实测前三种拒绝且读回旧值，后两种读回新值，每个裸库独立列举均为零引用。错误、无授权、临时页关闭及撤销继续沿用前轮对照。
- REL-02-01、REL-02-05、TEST-07、TEST-34。[正式 CLI](../../../crates/macaron-cli/tests/projects/git.rs) 首批持久记录写入后移走专用 bare 仓库，预期无法确认不得重发。实测原确认退出 1 并报告回执未确认。离线重试没有新确认项，日志字节不变。另用独立 bare 仓库在同一路径提供完全相同的树和不同的提交，重试仍暂停，日志和该分支不变。恢复原端点后读回初始树及提交，旧确认只返回新计划，日志追加拒绝，独立计数仍为 1，无设备引用。使用新确认只发布一批。第二批成功后去掉本机最后一个完成记录模拟进程中断。重跑同一确认复用快照，changed 为 false，无重复提交。故障注入点分别位于推送前和本机回执写入边界，不模拟真实网络拥塞。
- CFG-01-02、BKP-01-01、TEST-08。沿用前轮独立设备加入、断源、按两个版本恢复及 RPC 续聊断言。#66 的 [项目恢复](RST-01-VERIFICATION.md#5-2026-12-26-加密-local-整合复验)仍走 Local，Git 目标按快照和单线程恢复。没有扩展 Git 项目批量恢复契约。

### 执行与限制

在 crates 执行 `cargo test --locked -p macaron-cli --test credential_handoff git_anonymous_probe`、`cargo test --locked -p macaron-cli --test credential_handoff chromium -- --ignored` 和 `cargo test --locked -p macaron-cli --test projects git_restore -- --ignored`，分别 1 通过。首次 pnpm check:rust 因 journal.rs 的 clippy::unused_unit 退出 101，去掉多余表达式后通过。

旧 Git 日志没有原始父提交依据时不推断未发布。恢复时仍无法连接或远端已变且找不到原批次，继续停写。正式三端、真实网络与系统凭证库等未测范围同前轮。

### 整合与复跑记录

首轮 pnpm run ci 的 Rust 249 通过、0 失败，TypeScript 31 通过、1 失败。AUT-01 的 Chrome 导出 DOM 已包含 passed，退出报 Teardown watchdog expired。单跑 pnpm --filter macaron-web run test 同样 16 通过、1 失败。保留本机 Chrome 路径，增加 CHROME_HEADLESS=1 后单跑 17 通过，全量 CI 通过。初次 projects 补测与调试构建并行，12 通过、1 失败，Local restart 在启动 CLI 时报 No such file or directory，未单独确认原因。随后将匿名判定收紧为仅接受单一明确状态，复跑 git_anonymous_probe 1 通过，并串行执行完整 CI 与 debug 补测。

在 crates 执行 `cargo test --locked -p macaron-cli --test projects -- --include-ignored --skip publication::reopen --skip encrypted::driver --skip project_hundred --test-threads=1`，主套件 13 通过、0 失败，含 Local restart 与项目恢复，另有 reopen 子进程各 1 通过共两次。随后 official 在 local.rs:225 解包 None，0 通过、1 失败，原因未确认，该次串行命令中止。

最终采用独立 CARGO_TARGET_DIR，debug macaron SHA-256 为 6d1364ba61fcc2978b0e700fcd711c5b7bc78dc537825aab784d7299584c21ce。在 crates 执行以下补测，均 0 失败。补测与 CI 有重叠，不累加。

- `cargo test --locked -p macaron-cli --test projects git_restore -- --ignored` 1 通过。独立核对两次发布、回执复用、两版恢复及续聊。首次和复用均标识 Git，终端不提示 Local 离线阅读。
- `cargo test --locked -p macaron-cli --test credential_handoff -- --include-ignored --test-threads=1` 9 通过，含 Chromium。
- `cargo test --locked -p macaron-app-server --test local official -- --ignored` 1 通过、1 被过滤。
- `cargo test --locked -p macaron-cli --test storage_config -- --include-ignored --test-threads=1` 25 通过。

最终 `CHROME_HEADLESS=1 pnpm run ci` 退出 0，Rust 249 通过、0 失败、19 默认忽略，App Server lib、CLI main 和三个 doc-tests 共 5 个零测试目标。TypeScript 9、17、6 共 32 通过、0 失败，包含 Chromium AUT-01。

12 月 27 日结束的 #66 Local 专项在 crates 执行 `CARGO_TARGET_DIR=target/cfg01-release cargo test --release --locked -p macaron-cli --test projects project_hundred -- --ignored --test-threads=1`，1 通过、0 失败、15 被过滤，1364.16 秒。release macaron SHA-256 为 b2b179a26c507291b4c3cf486508255e1ffd0f425ff3a7668031d3c35048d0d9，构建早于冗余 unit 清理、匿名多状态收紧、Git 文案与用例补充。实测指定旧版 100 条首次准备 99 条，重试仅补缺失的 1 条，另有已续写 21 轮的目标保持冻结，通过 RPC 枚举和读回核对。此项仅证明 Local 项目回归。pnpm check:repo 通过。

## Git 迟到发布复验 2026-12-27

### 范围与样本

独审第 2 轮 P1，REL-02-01、REL-02-05、BKP-01-01，关联 TEST-07、TEST-34。原候选 6a46b08a194f1f700f504c8ca29fdc94c12eae3c，main 4a3c87110976e3384fca648884cd69d4704d6907。相对 main 的 `git diff --binary origin/main -- crates` SHA-256 为 7eb8242f7b8ae44024e5ea75ca62da30459fa6b2c48f1ba412c0d9fd1bcf8805，生产 1011、测试 655 个新增或修改的非空行。macOS、临时 CODEX_HOME、Codex 0.180.0 官方 RPC、合成会话与隔离 Chromium 同前轮。最终 debug macaron SHA-256 为 5a4b6634139be237cfe8bf335a8b626e005394b2e34c200fe7fdbd82bd839388。

### 预期、实测与独立读回

[git_restore](../../../crates/macaron-cli/tests/projects/git.rs) 使用两个私有 bare 仓库。一库暂存真实 CLI 产生的单父候选，另一库保留原父提交。去掉测试日志的末条成功帧模拟中断，切回仅含父提交的目标。隔离推送进程用临时 pre-receive 钩子暂停真实 receive-pack。只对测试接收进程指定钩子，产品仍拒绝带自定义钩子的本机目标。没有强推或重置分支。

- 推送前断开端点仅留准备帧 6。原父提交与定位记录复核后旧确认不能重发，新确认生成新批次。同树异提交保持停写。
- 推送启动前已同步帧 5。接收端读到候选提交、尚未更新引用时，新进程用原确认重试，预期暂停且不记拒绝。实测退出 1，无新确认项，日志字节不变。独立 rev-parse 和 rev-list 仍见原父提交、仅 1 个提交，ls-tree 仅有 repository 目录。
- 放行后读回 main 为原候选，main^ 为原父提交。重放原确认复用原快照，changed 为 false，日志仅追加一个 129 字节成功帧 4。后续第二批正常发布。两次独立读回提交数分别为 2、3，设备引用版本分别为 1、2，断源后两个目标分别按版恢复并核对续聊。并发拒绝与保留其他设备引用由 CI 的 competing_push_and_lost_reply 覆盖。
- 没有模拟真实公网掉线或杀死生产进程。帧 5 同步后即使尚未启动子进程便中断，缺少终止依据时也保守停写。旧版独立帧 5 同样处理。前轮仅凭父提交排除在途请求的结论由本轮修正。其余未验范围同前轮，未重复执行 Local 百条专项。

### 命令与结果

`CHROME_HEADLESS=1 pnpm run ci` 退出 0，Rust 249 通过、0 失败、19 默认忽略，App Server lib、CLI main 与三个 doc-tests 共 5 个零测试目标。TypeScript 32 通过、0 失败（9、17、6），含 AUT-01 Chromium。独立目标目录执行补测，与 CI 不累加。

在 crates 执行下列补测。首次及收紧准备帧异常状态检查后各一轮，结果相同，各项均 0 失败。pnpm check:repo 和提交标题检查通过。

- `cargo test --locked -p macaron-cli --test projects git_restore -- --ignored` 1 通过、15 被过滤。
- `cargo test --locked -p macaron-cli --test credential_handoff -- --include-ignored --test-threads=1` 9 通过。
- `cargo test --locked -p macaron-app-server --test local official -- --ignored` 1 通过、1 被过滤。
- `cargo test --locked -p macaron-cli --test storage_config -- --include-ignored --test-threads=1` 25 通过。

## S3 隔离服务 2026-12-27

### 版本与条件

Mac CLI 开发验证，关联 [TEST-01](../READINESS-ENTRY.md#test-01)、TEST-07、TEST-34。基线 31d1c61286d0b36642879589d1f104a4099a3f93 含 #62、#63、#65、#68、#69 和 #67。相对基线的 `git diff --binary HEAD -- crates` SHA-256 为 6a8ce67b7210a15d1875a1fa09f1caf13400c298158d9b7a600fec22fc555adc。新增生产 867 行含清单、测试 728 行，另计 Cargo.lock。debug macaron SHA-256 为 a01b396d7b8afc3011ac3177063017489e0f72cac757313dca5cdd18dc431144，projects 测试程序为 9782cdf636117c955b7cfb3dc055fd3c0e06e20938e7082e67b0104197aa885e。

macOS 26.5.1 arm64，Rust 1.99.1、Node 24.19.0、pnpm 12.15.0、Chrome 159.0.8154.113、curl 8.7.1。MinIO 镜像不可用，改用本机 RustFS 1.0.7，程序 SHA-256 为 05646b53bc37cc8d0c418158859cfd42a12cfbc2f2bf0588edc1612c506094ef。启动预检只见 127.0.0.1 监听，未授权请求返回 403。每个样本使用[独立临时服务](../../../crates/tests/s3_service.rs)、动态回环端口、临时桶、合成访问键、私有 HOME 和临时 CODEX_HOME，无真实云账号。官方宿主只经 stdio RPC 使用合成会话。

### 场景与独立读回

| 断言 | 操作与预期 | 实测 |
|---|---|---|
| CFG-01-01～02 | [Core](../../../crates/macaron-core/src/storage/s3_tests.rs) 区分缺桶、无权、空桶、未知内容，拒绝穿越及不支持条件写的目标 | 缺桶和错误授权分别返回不存在与拒绝。空前缀下加入未知文件后拒绝，HEAD 仍为 404。移走合成文件后初始化。回环转发器对条件探测返回 501，未进入提交回调，直连服务列桶仍为空。不同前缀 dev/a、dev/ab 的相邻哨兵在两版恢复后仍为原状态及字节 |
| CFG-02-03、CFG-01-01 | [凭证交接](../../../crates/macaron-cli/tests/credential_handoff.rs) 先保存 Local 默认配置，独立进程和 Chromium 页面交接合成凭证 | 错误凭证验证失败。更新、取消、复用、撤销分别核对内存库，页面关闭后才验证。每次经新 CLI 进程及本机配置、身份文件复核默认绑定不变。列桶为零。另在 CLI dispatch 子进程用缺凭证和错误凭证执行非交互 setup，均退出 1，分别报告缺少授权与拒绝 |
| BKP-01-01 | [官方宿主](../../../crates/macaron-cli/tests/projects/s3.rs) 在同一线程追加两轮并依次备份，断开来源后各用新设备加入并恢复一版 | 两个不同快照。curl 独立取 HEAD、清单和设备引用，版本依次为 1、2。来源目录改名后，两组新 HOME 读回相同数据集、不同设备。未映射时拒绝，映射后预览分别为 2、4 条消息，确认恢复成功。重启后 thread/read 核对目标项目及新线程，原生旧轮为空。resume 后新增一轮，合成服务收到的上下文分别只有首轮和前两轮，顺序和新输入均匹配。两次恢复未移动 HEAD |
| REL-02-01、REL-02-05 | 对真实服务转发请求并断开第二次对象上传，另在清单上传完毕、提交前中止，竞争更新同一设备引用 | 两次中断均未改变原 HEAD，新视图无候选引用。两客户端从同一父版本开始，胜者先提交，落后者条件写拒绝。独立 GET 与胜者 HEAD 相同，重新打开引用只读到胜者对象 |
| REL-02-01、REL-02-05 | 服务接受 HEAD 后抛弃 HTTP 200 响应。另模拟本地最终回执未落盘 | 回环转发器观察到初始化与发布各一次 HEAD PUT。直连服务查到版本 1 和预期对象。CLI 两版均重放原确认，第二版先移除合成 Macaron 日志末尾成功帧。新子进程复用原快照，changed 为 false，HEAD 不变。预览和重放附加 Local 专属图片路径均拒绝，published 为 false |

### 命令与结果

根目录设置 PATH 首项为 /Volumes/storage/utm-data/setup/macaron-ci/bin，LA03_CODEX 指向其中的 codex 0.180.0，LA12_CLI 指向 crates/target/debug/macaron，MACARON_HEADLESS_SHELL 指向本机 Chrome，MACARON_RUSTFS 指向上述临时程序。每条命令另设临时 CODEX_HOME。进入 crates 后执行以下命令。

- `cargo test --locked -p macaron-core --lib s3:: -- --include-ignored --test-threads=1` 最终 3 通过、22 过滤。首次编译发现条件探测闭包引用生命周期错误，修正后通过。末次仅追加未知非空桶断言，以下 CLI 和凭证样本沿用相同产品代码。
- `cargo test --locked -p macaron-cli --test credential_handoff -- --include-ignored --test-threads=1` 10 通过，含 S3 临时页及默认绑定对照。
- `cargo test --locked -p macaron-cli --test projects s3_restore -- --ignored --test-threads=1` 1 通过、21 过滤。首次测试宏构造失败，修正后误将非交互与确认合用，实测退出 2。拆开缺凭证非交互路径与交互确认后通过。CLI 子进程直接调用正式 dispatch，仅将系统凭证库替换为内存库，凭证通过匿名管道交接。
- `cargo test --locked -p macaron-cli --test projects -- --include-ignored --skip publication::reopen --skip ::driver --skip project_hundred --test-threads=1` 18 通过、4 过滤，覆盖 Git、Local、加密、媒体和 S3。reopen 子进程两次各 1 通过，两个 driver 由对应父用例驱动。未重跑独立百线程容量样本。
- 根目录 `pnpm run ci` 退出 0，含 Rust 格式、检查、Clippy、构建与测试。Rust 255 通过、0 失败、28 默认忽略，5 个零测试目标。TypeScript 32 通过、0 失败，含隔离 Chromium。上述补跑单列，不累加。

### 限制与复验

仅 macOS → macOS 两个独立目标的本机开发样本。Linux、Windows 尚未执行，Chromium UI 仅 Mac 适用。中间六组与最终九组正式组合未验。未使用真实用户数据、真实系统凭证条目或云账号。未验 Skill、业务 RPC、其他 S3 实现、生产 TLS 端点、真实模型及断电恢复。开发版只接明文、单对象上传及指定版本恢复，未验证加密 S3、分片、双向同步或跨设备回源。故障转发器只改变指定请求或响应，数据由真实服务存储。条件探测不能证明任意服务都满足原子写和一致读取要求。

## S3 探测与正式批次复验 2026-12-27

### 版本与问题复现

沿用[首轮](#s3-隔离服务-2026-12-27)的隔离环境、宿主、工具、业务场景和限制。针对首轮独审指出的探测响应丢失及三组证据缺口，先在 191f66002f504a320efed63c5cb601ae6325d592 增加反例。首次探测 PUT 已收到服务的 200，代理丢弃响应后直连 LIST 仍非空，wire_faults 失败 1 项。第二版发布后重新提交第一版确认，CLI 退出 1，s3_restore 失败 1 项。首轮只覆盖同一版本的重放，不能据此推断已有更新版本时的行为。

修正探测查证、条件删除及旧批次回执。相对 191f660 的 `git diff --binary HEAD -- crates` SHA-256 为 a0b36b2ac3baa529323be85971c9d09fc0ec6deef3e2199d16a91a9989f6ee9c，相对 31d1c61286d0b36642879589d1f104a4099a3f93 的同范围摘要为 43de82df7ebe3a5655b666b1af69a51403508069b28fe29dcf7cc7e830cfe056。相对主线新增生产 911 行、测试 1007 行，另计锁文件。debug macaron SHA-256 为 be68ec47d01df6515bc9866212f902163afa54db640ed98f029d03f28fdd1b19，projects 为 362b9885d2fbcd4da683ec43c21ea7d33682d0deb5787aeb8bfe8eba02fb5454。

### 故障注入与读回

[回环代理](../../../crates/tests/s3_proxy.rs)在内存转发签名请求。下表用 A1、A2、B1、B2 代指四个独立快照 ID。A 为正常发布端，B 为竞争端。读回使用独立 curl 请求、未经过代理的客户端、Macaron 自有日志及官方宿主 RPC。

| 场景与预期 | 操作与实测 |
|---|---|
| CFG-01-02 首次写成功但响应丢失，清理仅限本次探测 | [wire_faults](../../../crates/macaron-core/src/storage/s3_tests.rs) 丢弃首个探测 PUT 的 HTTP 200。本次未发布，独立 GET HEAD 返回 404，直连 LIST 的桶、前缀和零条目检查通过。同一前缀再次连接并初始化成功，HEAD 可读。相邻前缀的哨兵状态与字节不变。探测 DELETE 均携带 If-Match |
| CFG-01-02 不能确认归属时保留现场 | 另一次丢弃首次 200，并在回读时返回异于本次随机内容的对象。返回可能残留错误，未发 DELETE。直连 LIST 探测子前缀为 1 项，原 HEAD 和相邻哨兵不变。测试结束随隔离实例销毁 |
| REL-02-05 上传中断及候选不可见 | [正式 CLI 样本](../../../crates/macaron-cli/tests/projects/s3.rs) 在 A1 后加入 B。B1 第二个对象 PUT 在转发前断开。CLI 退出 1，日志失败帧导出 B1，HEAD 仍指向 A1。B 重新预览并单独确认生成 B2，B2 与 B1 不同。B2 清单已写、HEAD PUT 尚未转发时，独立读取候选清单，发现 B2 对应设备的第 1 代完成记录，已发布 HEAD 仍未变 |
| REL-02-01、REL-02-05 竞争与响应丢失 | 暂停 B2 时发布 A2。RustFS 返回 200，代理丢弃该响应。A 读回核实成功，CLI 退出 0。放行 B2 后实收 412，CLI 退出 1，日志拒绝帧的 ID 等于此前待发帧的 B2。HEAD 与 A2 胜出时逐字节相同，独立读取发布清单只有 A1、A2 两条完成记录，代次、设备、快照及清单摘要与各次回执一致，设备引用版本从 1 前进到 2 |
| BKP-01-01、REL-02-05 恢复边界 | 独立观察端在 B1 中断后、B2 暂停时分别请求对应 ID，竞争结束后再次请求两个 ID。四次映射恢复均退出 1，无确认和目标线程。每次另起宿主枚举活动及归档线程，两者均为空。断开来源后分别从两个新设备恢复 A1、A2，重启和合成请求的上下文顺序断言与首轮一致 |
| REL-02-01、REL-02-05 已有新版时查证旧批次 | 按首轮方式移除 A2 最后成功帧后重放 A2，返回同一 ID。随后重放 A1，退出 0，返回 A1 且 changed 为 false。前后日志、HEAD 和设备引用字节不变。代理在 A 端累计只见 3 次 HEAD PUT，分别为初始化、A1 和 A2 |

### 命令与边界

沿用首轮环境变量。曾因跨模块调用私有测试方法导致编译失败，改用观察端的官方 thread/list 直接检查活动及归档线程。进入 crates 执行 `cargo test --locked -p macaron-cli --test projects s3_restore -- --ignored --test-threads=1`，最终 1 通过、21 过滤。该用例及 Core 故障样本三端业务预期一致，当前仅 macOS 开发复验。

复跑首轮列出的 projects 串行命令，18 通过、4 过滤，另有 reopen 子进程两次各 1 通过。相同过滤原因，未跑百线程容量。credential_handoff 全量补跑 10 通过，覆盖 CFG-02-03 及临时页回归。Core s3:: 补跑 3 通过、22 过滤。根目录 `pnpm run ci` 退出 0，Rust 255 通过、0 失败、28 默认忽略、5 个零测试目标，TypeScript 32 通过、0 失败，含隔离 Chromium。专项补跑不计入 CI 数量。

CFG-01-01～02、CFG-02-03、BKP-01-01、REL-02-01 和 REL-02-05 本轮所测子项通过。正式验收仍受阻，未扩大到其他系统、云服务或个人凭证库。探测归属不明样本由代理替换回读内容，未模拟生产存储故障或证明所有 S3 服务的条件删除语义。
