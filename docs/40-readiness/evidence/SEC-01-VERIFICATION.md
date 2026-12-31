# SEC-01 敏感风险摘要验证证据

[需求](../../10-requirements/REQ-SECURITY.md#req-sec-01) · [分册](../READINESS-SECURITY.md#sec-01) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-sec-01-01"></a>

## SEC-01-01 显示风险

相关对照见[风险计数与取消零写入](BKP-02-VERIFICATION.md#有效历史-2026-12-26)。

### B05 扫描层 2026-12-24

#### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | 基线 4bc6ba0 的 风险提示，TEST-02、TEST-07 的 Core 补证，未执行 RPC 主测 |
| 被测交付物 | macaron-core 0.1.0-dev，effea3c3300e86ee126cc9c6d1f64e8c115a6a7f 对应源码与测试 |
| 环境 | macOS 26.5.1 arm64，rustc 1.99.1，Node 22.23.2，pnpm 12.15.0 |
| 隔离与样本 | 临时 CODEX_HOME，内存构造一轮五项 History 和分页副本、一份已封装文本依赖，另设异常输入和临时目录。扫描未连接原生服务 |
| 独立对照 | 按位置手算。问题 2 个 API Key、回答 1 个令牌、命令 1 次密码赋值、输出 1 个私钥标记、两项工具结果各含 API Key 或令牌 1 个、分页附加字段 1 次密码赋值。依赖四类各 1 次 |

#### 执行与复跑

从仓库根目录用 mktemp -d 创建空目录并导出为 CODEX_HOME，退出后用 rmdir 清理。执行以下命令，均退出 0。[合成用例](../../../crates/macaron-runtime/tests/domain/protection/risk.rs)及[取消写入验证](../../../crates/macaron-runtime/tests/integration/protection/risk.rs)每次重建输入，断言失败使测试非零退出，模拟存储用后删除。

```sh
(cd crates && cargo test --locked -p macaron-core --test risk)
pnpm check:rust
pnpm build:rust
pnpm test:rust
pnpm check:repo
```

定向 6 项通过。工作区含定向用例共 47 项通过、0 失败、1 忽略，4 个单元测试目标和 3 个文档测试目标各 0 项。仓库检查脚本 12 项通过。

#### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| 风险提示 分类 | 正向 | 按上述手算且不重复统计分页副本 | API Key 4、令牌 3、私钥标记 2、密码 3。重复扫描相同，仅展示位置 0，摘要调试串无样本标志 | 本层通过 | occurrences |
| 风险提示 不可检查 | 反向 | 不读取被拒对象，校验失败不回退，空范围提示缺失 | 拒绝、未知、缺失、完整性异常各 1，非文本 2，命中和展示均空，错误摘要无原值 | 本层通过 | gaps |
| 风险提示 内容边界 | 双向 | 不拼接跨项片段，不采信冲突副本，未知仍标明缺口 | 副本不一致、未知、缺失、媒体各 1，命中 0。另组元数据、轮次错误和未知项文本共 3 次密码赋值，未知 1 | 本层通过 | incomplete、nested_text_and_unknown_parts |
| 风险提示 反例 | 双向 | 比较、占位、短前缀、公钥和结束标记不计入 | 五组反例均 0，Unicode 与引号样本密码 2，独立前缀令牌 1 | 本层通过 | boundaries |

#### 写入与恢复读回

风险提示 的 simulated_cancel 在模拟调用方选择明文或加密标志前共用扫描器，两次均报密码 1。取消后分别重新打开目标和基线，字节均与各自预设初值相同，目录仍为两项。放行模拟分支作阳性对照，读回基线已变化。未进行实际加密、业务发布或重启。

#### 限制与复验

规则只覆盖部分前缀、标记和赋值语法，未命中不能证明安全。调用方须提供完整授权清单和展示权限。未做 OCR、语义分析、原文修改或遮盖。待 Backup、独立导出和 Sync 接入后分别复验两种真实仓库、确认失效、取消及失败保护，并检查用户提示、日志和 Skill 输出。

### B05 主线复验 2026-12-24

风险提示 的 Core 补证使用合并主线 623c608 后的 0ee489622bb9102b0e2f399c71be3c0d28a43b19。核对 local 与 risk 均已注册。扫描器、样本及依赖不变，沿用[B05 扫描层](#b05-扫描层-2026-12-24)，重新创建临时 CODEX_HOME 和模拟存储。

| 断言 | 本轮实测 | 判定 |
|---|---|---|
| 分类与脱敏 | API Key 4、令牌 3、私钥标记 2、密码 3，仅展示位置 0。重复执行一致，调试输出未见样本标志 | 本层通过 |
| 缺口与边界 | 拒绝、未知、缺失、完整性异常各 1，非文本 2。冲突副本及跨项片段 0 命中，五组反例 0 命中，嵌套组密码 3、未知 1 | 本层通过 |
| 模拟取消 | 两种模式各命中密码 1，取消后独立读回目标与基线均未变化，目录仍为两项，放行对照基线变化 | 本层通过 |

定向 6 项通过。Rust 检查、构建通过，工作区 55 项通过、0 失败、1 忽略，7 个目标各 0 项。仓库检查脚本 12 项通过。临时目录已清理。主线新增本地存储未接入模拟调用，首轮限制仍适用，正式验收受阻。

### SEC01a 独立领域验证 2026-12-24

#### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | 风险提示、依赖不明，Core 补证，关联 TEST-02、TEST-07，未运行 RPC 流程 |
| 被测交付物 | 284d81c1905038d050d63b7e6114e2e88db4800e，基于 98fb93a，集成测试按路径加载 review_a，沿用公开 risk 扫描器 |
| 环境 | macOS arm64，rustc 1.99.1，独立临时 CODEX_HOME，本地临时模拟存储，未接入原生宿主 |
| 隔离与样本 | 问答、命令、工具各一项合成标志，另有八项依赖图及同类别同数量的两个不同文本版本。每组写入测试初始仅有一个受保护基线文件 |
| 独立对照 | 用预设字节核对基线，重开目录计数并按位置读文件，与固定遮盖字节或重新确认的第二版比对 |

#### 命令与实测

在 crates 执行 `cargo test --locked -p macaron-core --test review_a`，连续两轮各 4 项通过，0 失败、0 忽略。`cargo clippy --locked -p macaron-core --test review_a -- -D warnings` 和 `cargo fmt --all -- --check` 通过。

| 场景与用例 | 预期 | 实测 |
|---|---|---|
| 风险提示 before_write | 明文及加密均先提示，取消或等待时无写入 | 交互、自动两种模式各覆盖两类目标。四类各 1，受限位置未展示，Notice 调试文本无样本标志。取消与暂停状态分开 |
| 依赖不明 mask_dependencies | 排除不可证项及依赖方，独立项继续 | 两次均为 Partial，仅位置 3 可写。不可证遮盖 1、依赖阻断 4（含缺失与环）、残留风险 1、未检查 1。仅取前三项时 Paused |
| 依赖不明 stale_confirmation | 等计数换值也必须重新确认 | 原文、表示、目标、保护方式、模式分别变化均返回 Changed，错误无样本标志。重新扫描密码 1，重新确认后 Ready |
| 依赖不明 invalid_scope | 拒绝无效计划 | 空清单返回 EmptyScope。该样本未断言重复标识，原记录误报，见「SEC01a 重复标识补验」更正 |

根目录 pnpm 12.15.0 执行 `pnpm check:rust`、`pnpm build:rust` 通过，`pnpm test:rust` 复跑 74 项通过、0 失败、1 忽略、7 个目标各 0 项。`pnpm check:repo` 12 项通过。

#### 写入与恢复读回

取消及暂停前后目录均仅有基线。部分可写时重复应用后目录均为两项，新增文件每次重开均为八个星号，源样本未改。五种授权失效均无新增，重新确认后只新增第二版。各组基线重开字节一致，测试目录随用例清理。

#### 限制与复验

Partial 表示部分可发布，未证明持久化成功。遮盖及依赖证明由调用方提供，未验证真实转换器、加密、日志或 Skill。待公开注册后复跑，再由 Backup、独立导出和 Sync 接入 RPC 验证真实写入与取消。正式验收受阻。

### SEC01a 公开接口复验 2026-12-24

风险提示、依赖不明 在 `3e9b59e6adf5779d5c3b8f0e75de9aedf96e4436` 通过 Core 补证。注册 `macaron_core::review_a` 后移除测试的路径加载，沿用[独立轮次](#sec01a-独立领域验证-2026-12-24)的环境、样本、预期与读回方式，重新建立临时目录。

| 用例 | 公开入口实测 |
|---|---|
| before_write | 两种目标与两种模式均返回四类各 1，调试输出无样本标志，取消及暂停后目录仅有原基线 |
| mask_dependencies | 两次均跳过 7 项，仅写入位置 3，读回八个星号，受保护基线不变。无独立项时暂停 |
| stale_confirmation、invalid_scope | 五种变化均撤销授权，目录无新增，重新确认后读回第二版。空清单被拒绝。该样本未断言重复标识，原记录误报，见「SEC01a 重复标识补验」更正 |

在 crates 运行 `cargo test --locked -p macaron-core --test review_a` 两轮各 4 项通过，0 失败、0 忽略。`cargo clippy --workspace --locked --all-targets -- -D warnings` 通过。根目录 `pnpm check:rust`、`pnpm build:rust` 通过，`pnpm test:rust` 74 项通过、0 失败、1 忽略，7 个目标各 0 项。`pnpm check:repo` 12 项通过。临时目录已清理。真实转换、业务发布、RPC、日志与 Skill 仍待联调，正式验收受阻。

### SEC01a 重复标识补验 2026-12-24

#### 版本与验证条件

风险提示、依赖不明 的 Core 补证使用 `707b04b109ec3fd1959a7ab58877b2820212b920`，已合入主线 `4510578` 的设备身份模块和依赖。核对 `284d81c` 和 `3e9b59e` 的测试源码后确认两轮 invalid_scope 均只检查空清单，已更正第 4、5 轮的重复标识误报。保留原轮次的其他判定。

沿用[SEC01a 独立领域验证](#sec01a-独立领域验证-2026-12-24)的 macOS arm64 环境、隔离方式与样本，通过[SEC01a 公开接口复验](#sec01a-公开接口复验-2026-12-24)的公开入口执行。新增两项相同 identity 的合成计划与独立临时目标，预期拒绝整个计划且受保护对象不变。

#### 命令与实测

在 crates 执行 `cargo test --locked -p macaron-core --test review_a` 两轮各 4 项通过，0 失败、0 忽略。`cargo clippy --workspace --locked --all-targets -- -D warnings` 通过。根目录 `pnpm check:rust`、`pnpm build:rust` 通过，`pnpm test:rust` 79 项通过、0 失败、1 忽略，7 个目标各 0 项。`pnpm check:repo` 12 项通过。

| 场景 | 实测与独立读回 |
|---|---|
| 风险提示 | 两种目标和模式均四类各 1，调试输出无样本标志，取消、暂停后仅有原基线 |
| 依赖不明 | [invalid_scope](../../../crates/macaron-runtime/tests/integration/protection/review.rs) 断言空清单返回 EmptyScope、重复标识返回 InvalidIdentity。重开目标目录仅 1 项，基线字节等于预设值 |
| 依赖不明 | 五种计划变化均拒绝旧确认，重新确认后读回第二版。遮盖组两次均跳过 7 项，独立位置 3 读回八个星号，全阻断时暂停 |

临时目录已清理。模拟存储只验证领域输出与测试调用方的行为。实际转换、加密、业务发布、RPC、日志和 Skill 仍待联调，正式验收受阻。

### SEC01a 遮盖规则整合复验 2026-12-24

风险提示、依赖不明 在 `62bcc1b8f7c1d718f4e2baa9704747d579b1da0d` 通过 Core 补证。合入主线 `c304bce` 后确认 redaction、risk、journal、media_restore、lineage、identity 和 review_a 均已注册，依赖与锁文件同主线。沿用[SEC01a 重复标识补验](#sec01a-重复标识补验-2026-12-24)的样本、命令、环境与预期，重新创建临时 CODEX_HOME 和模拟目标。

| 场景 | 实测与独立读回 |
|---|---|
| 风险提示 | 明文与加密标志、交互与自动模式均四类各 1，提示调试文本无样本标志。取消、暂停后仅有原基线 |
| 依赖不明 | 相同标识两项返回 InvalidIdentity，重开目录仅 1 项且基线字节不变。五种变化均须重新确认，确认后读回第二版。遮盖组两次均跳过 7 项，仅位置 3 读回八个星号，无独立项时暂停 |

合并提交标题误写为附件恢复，实际合入 B06 遮盖模块与 risk 扫描器变更。另在 crates 执行 `cargo test --locked -p macaron-core --test risk --test redaction`，两组各 6 项通过，0 失败、0 忽略。未联调转换器与 review_a。

review_a 定向两轮各 4 项通过、0 失败、0 忽略。工作区 Clippy、Rust 检查和构建通过，工作区 101 项通过、0 失败、1 忽略，6 个目标各 0 项。仓库检查 12 项通过。临时目录已清理。真实转换、加密、业务发布、RPC、日志与 Skill 待联调，正式验收受阻。

### LA07 本地遮盖复核 2026-12-25

#### 版本与验证条件

- [确认契约](../../20-interfaces/INTERFACE.md#确认与再次调用)与矩阵按基线 `e647eaf0435e97170602aeff7afb29651783a428`。被测构建为该基线加 `crates/macaron-core` Git 子树 `c8ba4aab0cf57b94f9db7ce404fbed0f78f648e7`。SEC-01、ENT-03 为 RPC 前的 Core 补证，SEC-02、MED-01 为 Core 子集，涉及 TEST-01、02、07、12。
- Linux x86_64，rustc/Cargo 1.99.1、Node 22.23.2、pnpm 12.15.0，并行度 2。临时 CODEX_HOME，独立临时设备目录与空 Local 目标。每例重新生成设备及操作 ID，使用 M1 结构合成一个项目、1～2 条会话。内嵌 PNG 沿用 [CLI 样本](../../../crates/macaron/tests/archive.rs)，外置图片以受控 Uploads 返回。未访问宿主。
- [复跑用例](../../../crates/macaron-runtime/tests/backup.rs) 以下省略 `local_review_` 前缀。每次运行自动创建并释放临时测试目录。测试先固定预期类别、星号个数、候选位置及目标文件对照，再核对预览、写入参数和独立打开的存储。

#### 执行与复跑

1. 在 crates 下运行 `cargo test --locked -p macaron-core --test backup local_review`。新增接口前编译失败，扩展用例时误用 degraded 方法，改读字段后 4 项通过，补内嵌与版本对照后 5 项通过。两次编译失败均未执行测试。
2. 根目录首次 `pnpm check:rust` 因 large_enum_variant 失败。将预览装箱并复验。最终 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust` 均退出 0。38 组共 142 项通过、0 失败，5 个新增用例及转义用例均通过。owned_service 由 TS 生命周期测试启动，本轮忽略 1 项。App Server 库、CLI 库与二进制及三个包的文档测试共 6 组零测试。
3. 检查测试标准输出和错误输出，4 个独立的合成标记均未出现。预览与结果的 Debug 文本、每次 Local.put 前的字节及写后文件均检查 7 个标记。检查范围限本层，未采集正式入口日志。

#### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| 风险提示 | 正向 | 提示类别、数量、未检查范围及遮盖后果 | 密码 6、令牌 1、未知 1。提示不可逆、仅供查询，预览与结果无标记 | 本层通过 | checks_bytes_and_skips_unknown_dependency |
| 风险提示 | 反向 | 取消、暂缓、无效答复及原文请求不写入 | 取消和暂缓分别返回 Cancelled、Paused，空答复、重复、冲突、未知值和原文策略均拒绝，目标为空 | 本层通过 | requires_exactly_one_supported_choice |
| 依赖不明 | 反向 | 未知依赖不回退原文，独立项继续 | 位置 1 跳过，仅位置 0 为候选且仅查询，部分完成码 1 | 本层通过 | checks_bytes_and_skips_unknown_dependency |
| 遮盖副本 | 正向 | 问答正文、派生索引、工具记录一致遮盖 | 两条问答的预期遮盖字符串各出现两次，命令参数 7 星，工具输出 15 星，读回无索引降级 | 本层通过 | checks_bytes_and_skips_unknown_dependency |
| 序列化区间 | 正向 | 按 JSON 序列化区间替换 | ASCII 3 星、双汉字 6 星、反斜杠样本 4 星，独立原始 JSON 单个 Unicode 转义 6 星 | 本层通过 | 同上与 [complete_escapes](../../../crates/macaron-runtime/src/protection/redaction.rs) |
| 缺图与拒绝 | 反向 | 越权附件不得进入候选，同路径换图失效 | 拒绝源读取时读次数 0。拒绝外置或内嵌许可时无候选、无 ID。2×3 改 3×2 后须新确认 | 本层通过 | rechecks_each_image_grant_and_digest、inline_and_catalog_change |
| 答复处理、依赖不明 | 反向 | 旧答复不得批准变化的内容或范围 | 等长敏感值、项目根、目标、数据集、同步 ID、显式策略、已有版本变化均返回新问题，目标无额外写入 | 本层通过 | recomputes_masked_input_and_target、inline_and_catalog_change |

#### 写入与限制

匹配答复返回一次性结果时目标仍为空。修改来源项目标题后消费结果，写前检查与写后扫描均未发现替换标记。重新打开 Local，独立解析授权记录，读回一个版本、遮盖标志及遮盖后的工具输出。未重启进程。调用方须重新采集并保持授权至提交，确认 ID 不授予数据权限。操作 UUID 每次新建，绑定已发布版本和候选内容。仅覆盖明文单项目，缺 LA08 正式 CLI 确认及成品读回、RPC、Skill、真实宿主、加密、导出、压缩和继承等证据，业务验收仍受阻。

<a id="evidence-sec-01-02"></a>

## SEC-01-02 取消保存

相关对照见[取消原文发布及新版仅查询对照](SEC-03-VERIFICATION.md#plain-storage)。

### LA07 版本复用复验 2026-12-25

基于 `27a21f0927931f72ad6dee2731b1c355591f4969`，被测 macaron-core 子树 `038418d02bc37d2648447d5e7f874ed3cb4e0362`。沿用[LA07 本地遮盖复核](#la07-本地遮盖复核-2026-12-25)的契约、Linux 环境、隔离方式、六个场景和独立预期。仅调整 Core 复用判断与预览，新增 [roots_are_snapshot_only](../../../crates/macaron-runtime/tests/backup.rs) 双向对照。

在 crates 运行 `cargo test --locked -p macaron-core --test backup roots_are_snapshot_only`，修复前 1 项失败（复用时仍有确认 ID 和选项，退出 101）。修复后去掉用例过滤，18 项通过。根目录 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust` 均退出 0。38 组 142 项通过、0 失败、1 忽略，6 组零测试，忽略项和空目标同「LA07 本地遮盖复核」。测试标准输出及错误输出中 4 个合成标记均为 0 次。

| 场景 | 操作与预期 | 实测及独立读回 |
|---|---|---|
| 风险提示、遮盖副本、答复处理 | 仅根路径新增敏感串，提示风险但沿用未遮盖版本 | 命中 1，预览仅查询列表为空，无确认 ID 或选项。发布返回第一版，文件逐字节不变 |
| 依赖不明、遮盖副本、答复处理 | 增加会话轮次应要求确认，随后仅移除根路径敏感串应保留旧用途 | 新内容有确认 ID，位置 0 仅查询。发布后再改根路径，命中 0，仍为仅查询，无 ID 或选项。复用第二版，文件不变。重开 Local 读两版回执，遮盖依次为否、是 |
| 风险提示、依赖不明、遮盖副本、序列化区间、缺图与拒绝、答复处理 | 重跑「LA07 本地遮盖复核」全部正反例 | 密码 6、令牌 1、未知 1，跳过位置 1。写前字节、索引、工具输出和读回断言通过，转义对照 3、6、6 星。越权图片无候选，换图及等长换值均使旧答复失效 |

本层通过。未重启进程，正式 CLI 成品读回、入口日志及其余缺口同「LA07 本地遮盖复核」，业务验收仍受阻。

### LA07 组合复验 2026-12-25

被测构建为 `127d3d9` 合入 `875bec1` 后的 crates 子树 `7789c67be0e427c317e2edaecde7b91ee1572b89`。新增首次配置与媒体预览模块，确认路径仍独立重算候选。沿用[LA07 本地遮盖复核](#la07-本地遮盖复核-2026-12-25)合成项目、临时 Local、独立字节对照和[LA07 版本复用复验](#la07-版本复用复验-2026-12-25)版本复用样本。

Linux x86_64、rustc 1.99.1、pnpm 12.15.0。新建临时 CODEX_HOME，CARGO_BUILD_JOBS 与 RUST_TEST_THREADS 均为 2。根目录依次运行 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust`，均退出 0。40 组 146 项通过，0 失败，1 项 owned_service 留给 TS 生命周期测试。7 组零测试为「LA07 本地遮盖复核」的 6 组及仅 macOS 启用的 CLI setup。合并标准输出和错误输出，检索 4 个合成标记均为 0 次。

| 场景 | 预期 | 实测 |
|---|---|---|
| 风险提示、依赖不明 | 告警并跳过未知依赖，取消不写入 | 密码 6、令牌 1、未知 1，跳过位置 1，独立项可继续，取消后目标为空 |
| 遮盖副本、序列化区间 | 正文、索引和工具记录按序列化字节遮盖 | 命令参数 7 星、输出 15 星，转义对照 3、6、6 星。写前和落盘检查 7 个标记均未命中，重开 Local 读回遮盖回执和工具输出 |
| 缺图与拒绝 | 按图片逐项复核授权与内容 | 内嵌和外置越权均无候选，换图使旧确认失效。[媒体预览](../../../crates/macaron-runtime/tests/domain/media/media_preview.rs)另有 4 项通过 |
| 答复处理 | 变化须重确认，复用不改写 | 等长换值返回新问题，复用无确认 ID，文件逐字节不变，重开两版回执依次为未遮盖、已遮盖 |

[备份测试](../../../crates/macaron-runtime/tests/backup.rs)的五项 local_review 及 roots_are_snapshot_only、[转义测试](../../../crates/macaron-runtime/src/protection/redaction.rs)均通过。仅验证 Linux 明文单项目 Core，未串联正式 CLI 和真实宿主，未重启进程。「LA07 本地遮盖复核」其余缺口仍在，正式验收受阻。

### LV01 macOS 2026-12-25

风险提示 核对明文和遮盖提示，取消或延后未发布，目标不变。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。

<a id="evidence-sec-01-03"></a>

## SEC-01-03 保护秘密

[Debug 条件](ENGINEERING-VERIFICATION.md#local-1231)下，[manual_url_is_public_but_cannot_authorize](../../../crates/macaron-web-server/tests/credential.rs)核实手动 URL 不能授权，实例授权不同，首页与 credential.js 响应为 no-store。[no_channel_and_expiry](../../../crates/macaron/tests/credential_handoff.rs) 核对 URL 无授权值及原绑定保留。未覆盖全部日志、持久化与模型请求。
