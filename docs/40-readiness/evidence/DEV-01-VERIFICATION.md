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

[备份准备](../../../crates/macaron-runtime/src/backup/preparation.rs) 将本次设备写入快照 origin，[仓库校验](../../../crates/macaron-runtime/src/repository/mod.rs) 要求其匹配发布设备。[恢复链](../../../crates/macaron-runtime/src/restore/chain.rs) 从 inherited 或所选来源版本建立逐轮定位。[查询投影](../../../crates/macaron-runtime/src/query/search.rs) 的 sources 表示命中版本所在设备。以上字段均不能独立证明原始设备。未找到在原始来源证据缺失时明确显示未知并与中转设备区分的正式路径。未以可选字段解码作为展示证据。

[实现版本与验证条件](ENGINEERING-VERIFICATION.md#local-entry-1231)。
