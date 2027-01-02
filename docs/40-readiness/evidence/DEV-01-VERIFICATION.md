# DEV-01 设备身份与来源记录验证证据

[需求](../../10-requirements/REQ-DEVICE.md#req-dev-01) · [分册](../READINESS-DEVICE.md#dev-01) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-dev-01-01"></a>

## DEV-01-01 保持设备身份

相关对照见[Core 设备标识与分支隔离](ENT-02-VERIFICATION.md#checks-device)。

### F07 身份层 2026-12-24

#### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | 身份与来源 主测层，TEST-03、TEST-31，验收矩阵基线 dae6899 |
| 被测交付物 | cc668d7eebb1284ce145a1f7df1e94297e39e99c 提交前相同源码，macaron-core 0.1.0-dev |
| 环境 | Darwin arm64，Cargo 1.99.1，pnpm 12.15.0，Local 私有目录，无原生 RPC |
| 隔离与样本 | 临时 CODEX_HOME，A、B 两个独立目录注入 same，独立仓库，数据集 one、two，业务整数 1、2 |
| 独立对照 | 三个设备引用版本均为 1，A 的基线 source、next，状态 local、separate，B 的基线 target。逐次重新打开 Local 读取引用与对象 |

#### 执行与复跑

1. 根目录设置临时空 CODEX_HOME。在 crates 执行 `cargo test --locked -p macaron-core --test identity`，5 通过。首次 `pnpm check:rust` 因导入排序退出 1，按工作区格式修正，重跑专项 5 通过。
2. 根目录 `pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust`、`pnpm check:repo` 均退出 0。Rust 27 组共 75 通过，7 组零测试。仓库检查 12 通过。
3. [测试样本](../../../crates/macaron-runtime/tests/integration/identity.rs) 每次创建新目录，断言失败由 Cargo 非零退出。Temp 析构清理存储，命令结束用 rmdir 清理临时主目录。

#### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| 身份与来源 同名与切换 | 正向 | 同名不同身份，各引用独立 | UUID 不同，三个引用均可重新读取，基线与状态符合对照 | 本层通过 | separate_refs_and_simulated_restore |
| 身份与来源 改名 | 正向 | 仅业务变化生成来源 | 1→1 返回 None，历史仍为 same，1→2 捕获 new，UUID 相同，缺字段返回 None | 本层通过 | rename_only_and_business_change |
| 身份与来源 首次竞争 | 反向 | 仅一个生效，失落不认领旧对象 | 8 路同时见空后读到同一 UUID，删除指针后生成新 UUID，旧句柄 Stale | 本层通过 | concurrent_creation_and_loss |
| 身份与来源 损坏 | 反向 | 停止且不覆盖 | 对象篡改、缺失均 Corrupt，指针损坏返回 Storage(Unknown)，原指针字节未改 | 本层通过 | damage_never_triggers_reinitialization |
| 身份与来源 写失败 | 反向 | 不切换身份 | 两次暂存中断均 Storage(Unknown) | 本层通过 | interrupted_writes_protect_current_identity |

#### 写入与恢复读回

| 操作与目标别名 | 请求结果与完成通知 | 退出或中断位置 | 重启前读回 | 重启后独立读回 | 重试与副作用 |
|---|---|---|---|---|---|
| A 改名 | 同步成功 | 正常返回 | new | 重开仍为 new，重复初始化不调用主机名提供者 | 旧句柄与空白名均被拒绝 |
| 初始化、改名故障 | 结果未知 | 暂存文件半写 | 无成功回执 | 新句柄分别读到空存储、原身份 | 无自动重试 |
| B 模拟选读 A | 解码成功 | 止于来源读取 | 来源为 A | 重开 B 身份不变，基线 target，引用内容 B，A 另一引用 A2 | 无恢复或发布请求 |

#### 限制与复验

重开指新存储句柄，未重启系统。仅在可信私有目录和协作写入下验证，竞争落败对象可能残留。历史 Source 无本机身份构造入口，未测试外部请求。未采集真实主机名，未运行 CLI、跨版本升级、实际发布与恢复、成功时间持久化或真实设备授权。接通后按矩阵补验。

### F07 主线复验 2026-12-24

被测提交 `104a204bc568cd5b0e8a564b45818a39f55fff3b` 整合 origin/main `98fb93a` 的部署面板与文档。Core、锁文件和样本未变，沿用[F07 身份层](#f07-身份层-2026-12-24)环境、隔离步骤和对照。

身份与来源 在 crates 重跑 `cargo test --locked -p macaron-core --test identity`，5 通过、0 失败。8 路首次初始化收敛到同一身份，改名后历史仍为 same。重新读取三个引用版本均为 1，模拟选读后 B 基线仍为 target。对象损坏与暂存中断均保留原指针或原身份。根目录 `pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust` 均成功，27 组中 75 通过、7 组零测试。首轮未覆盖项不变，正式验收受阻。

### LA02 2026-12-25

身份初始化 仅 macOS CLI 明文 Local 层通过。新进程重开 UUID 与独立读取的身份一致。版本、隔离方式、命令、断言及独立读回见 [CFG-01 同轮](CFG-01-VERIFICATION.md#la02-2026-12-25)。正式验收受阻。补升级、重装与来源授权。

### LA02 复验 2026-12-25

身份初始化 仅 macOS CLI 明文 Local 层通过。合入组合复验设备 UUID 稳定。复现、构建、命令及读回见 [CFG-01 同轮](CFG-01-VERIFICATION.md#la02-复验-2026-12-25)。前轮正式验收缺口保留。

<a id="evidence-dev-01-02"></a>

## DEV-01-02 标明来源

同名设备的引用分离，改名后历史保留原名，业务变化捕获新名。未验证 Web 中转。见[共用对照](#evidence-dev-01-01)。

<a id="evidence-dev-01-03"></a>

## DEV-01-03 重装身份

相关对照见[Core 设备标识与分支隔离](ENT-02-VERIFICATION.md#checks-device)。

### LA02 主线整合 2026-12-25

身份初始化 在 macOS 明文 Local 组合中复验，独立读取 UUID 一致。见 [CFG-01 同轮实测](CFG-01-VERIFICATION.md#la02-主线整合-2026-12-25)。各入口独立验证，正式验收缺口不变。

### LV01 macOS 2026-12-25

身份初始化 新进程和绑定前后设备与仓库标识一致。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。

<a id="evidence-dev-01-04"></a>

## DEV-01-04 防止身份接管

丢失身份后重新生成，旧句柄拒写，未模拟系统重装。见[Core 设备标识与分支隔离](ENT-02-VERIFICATION.md#checks-device)。

<a id="evidence-dev-01-05"></a>

## DEV-01-05 未知来源

[需求断言](../../10-requirements/REQ-DEVICE.md#dev-01-05) · [分册状态](../READINESS-DEVICE.md#dev-01-05) · [TEST-03](../READINESS-SELECTION.md#test-03)

### 验证条件

- 2027-01-02，macOS Local。本分支 `1b41fff323fceb7ce164d2f479e925f080782152` 含 [PR #169 首轮等待返修](https://github.com/thundax-lyp/macaron/pull/169#discussion_r5121790532)，整合 main `57a1c2f18966706be1aa71020ff8ae204a7c63d1` 并修复侧支来源初始化，Debug macaron SHA-256 `d015fba5dfdac8a7d9a7f0e3363d95127f11594288a08879081cb37e35ba4593`。Node 24.19.0、pnpm 12.15.0、Rust 1.99.1、Codex CLI 0.180.0。
- [连续恢复与回执](../../../crates/macaron/tests/restore/chain.rs)使用同一台 Mac 的三个独立 HOME、CODEX_HOME、项目和存储。官方 App Server RPC、随机回环端口和合成模型。LA03_CODEX 指向上述宿主，ENT_BIN 指向上述构建，RUST_TEST_THREADS=1。在 crates 下执行 `cargo test --locked -p macaron --test projects -- --exact chain::first_turn_timeout chain::creation_receipt chain::restore_chain chain::trusted_origin initial::ownership::ownership_choice_local initial::ownership::ownership_choice_peer initial::ownership::ownership_choice_stale_local initial::ownership::ownership_choice_stale_peer initial::movement::moved_append_original initial::movement::moved_append_two candidates::independent_sync divergence::publish_sides divergence::exchange_preserves_local_main --ignored`，13 通过、0 失败、0 忽略、207 过滤，退出 0。

### 验证结果

| TEST-03 场景 | 预期 | 实测与独立读回 | 判定 |
| --- | --- | --- | --- |
| first_turn_timeout 模型静默 | 短时静默不中断首轮，超出总期限不重发 | 回环模型延迟 17 秒响应。期限 60 秒时取得首轮回执，期限 2 秒时在 15 秒内结束且无回执。两组各观察到一次模型请求 | 符合 |
| creation_receipt 同连接探测 | 核对真实产生事件和完整内容 | turn/start 响应与同线程 turn/started、turn/completed 轮次 ID 一致。完成通知 1 项，thread/read 为 2 项。重启后读到相同项目、线程、首轮 ID 和完整轮次，至读响应未重放产生通知，线程及轮次无 deviceId | 符合 |
| restore_chain 直存与两跳转存 | 无证不能标 A 或 B | A 直存，B 续聊后转存，C 恢复。独立核对 B 设备引用和清单 origin.deviceId 为 B，继承轮定位 A。两跳预览和另起进程 thread read 分别显示保存者 A、B，JSON 和人读均标未知 | 符合 |
| trusted_origin 主动创建 | 无确认或敏感输入不发起首轮 | 缺确认及合成口令输入均失败，前后宿主线程清单相同。显式确认后用标准输入新建，回执设备与 A 私有配置相符 | 符合 |
| trusted_origin 补证 | 同一 B 快照补证后可标 A | B 恢复 A 会话并新增一轮后另存。C 恢复后独立重开，未导入及篡改设备但沿用原摘要均为 unknown。使用 A 进程输出的独立摘要和回执明确导入，重开 thread read 的 originalSource 和人读均为 A。再次 restore --dry-run 仍为保存者 B、原始来源 A。逐次核对 snapshotId 不变，sources 只有 B | 符合 |
| trusted_origin 错配与冲突 | 仅摘要自洽不能证明内容，冲突时降级 | B 导入另行确认但内容摘要错误的回执，重开 A 版仍为 unknown。C 已有真回执，再导入该冲突回执失败，同一 B 版回到 unknown | 符合 |
| trusted_origin 遮盖范围 | 仅后续轮遮盖仍能证明首轮，首轮被遮盖则未知 | 通过[合成模型](../../../crates/macaron/tests/support/official.rs)分别让第二轮输入或首轮回复出现合成风险值。导入各自的真实首轮回执，保存遮盖版，单独授权离线阅读后重开。两版 redacted 均为 true 且不含风险值，前者仍显示 A，后者为 unknown | 符合 |

### 开发检查

整合保留了 [PRJ-03-04](PRJ-03-VERIFICATION.md#evidence-prj-03-04) 在恢复链中显式传递父版本的处理。上列 13 项包含表中 4 个测试及[归属选择回归](../../../crates/macaron/tests/sync/initial/ownership.rs) 4 项，分别验证本地与对端归属选择、两种过期确认拒写。另复跑 [AUT-02-02](AUT-02-VERIFICATION.md#evidence-aut-02-02) 的单条与批量移动续写、分叉时独立同步 3 项，待办归属与独立结果断言均通过。整合 [SYN-04-04](SYN-04-VERIFICATION.md#evidence-syn-04-04) 后首次 check:rust 因 read_side 缺 History.origin 报 E0063。改为授权后按侧支版本与自身内容核验。复跑[侧支发布与交换](../../../crates/macaron/tests/sync/divergence.rs) 2 项通过，独立读取无回执的主版本与两个侧支版本，三者来源均未知。合并后按分册 268 行验证状态复算为已有实测 231、待补证 33（待实现 26、部分实现 7）、通过 3、受阻 1。复跑不替代原有证据与正式验收。

根目录 `pnpm check:repo`、`pnpm run check:rust`、`pnpm run build:rust`、`RUST_TEST_THREADS=1 pnpm run test:rust` 均退出 0。默认顶层 356 通过、0 失败、234 忽略，另有 publication 子进程 1 通过及提交前跨页检索专项 1 通过。macaron 主程序、macaron-web-server 库单测和六库文档测试均为零。未改 TypeScript。相对上述 main，含主动首轮、回执导入及宿主探测的扩展范围按 git diff --numstat 计生产 +488/-29、测试 +437/-17。

首轮实现只返回未知，未满足补证断言。返修阶段首次采集缺少已列出线程的依据，宿主适配器拒绝读取。补入限定新线程 ID 的正式清单核对后通过上述专项。未放宽采集要求。

### 限制与未覆盖范围

独立摘要的真实性由用户经可信渠道核实。测试直接从原设备进程取得，未验证物理渠道。仅明确发起的普通 Local 项目首轮支持导出，[内容核对](../../../crates/macaron-runtime/src/session/origin.rs)只证明会话首轮，不证明后续轮次也由该设备产生。独立包自检不加载私有回执，缺证和冲突均保持未知。未使用真实模型，未验 Web、真实多机、其他平台、远端后端或 DEV-01-02 全部追溯场景，未作正式验收。
