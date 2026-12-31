# ENT-03 已确认的操作决定验证证据

[需求](../../10-requirements/REQ-ENTRY.md#req-ent-03) · [分册](../READINESS-ENTRY.md#ent-03) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-ent-03-01"></a>

## ENT-03-01 采用明确决定

### F09 原记录 2026-12-24

[PR #8](https://github.com/thundax-lyp/macaron/pull/8) 的 `be0d1d0211207c2f7cf0539b7493b4c2cbd3e00d` 记录专项 4/4、Rust 集成 13/13、仓库检查 12/12，未测实际监听。

### K10 补录 2026-12-24

#### 版本与验证条件

答复处理 授权前置补证，关联 TEST-01、TEST-20、TEST-22、TEST-24。被测代码和矩阵版本 `702736ef5553881e2fd924780ef764ce83401c03`。[Session::dispatch](../../../crates/macaron-app-server/src/session.rs) 和[测试](../../../crates/macaron-app-server/tests/session.rs)与原提交无差异。rustc 1.99.1，隔离 CODEX_HOME，合成服务与配置会话、内存探针，无真实凭证或原生 RPC。

#### 复跑

在 crates 执行 `cargo test --locked -p macaron-app-server --test session`，退出 0，4 通过、0 失败。每轮重建探针，分别改变来源、会话或操作，独立读回调用数和操作向量。退出释放内存，复跑使用新的临时目录。

#### 逐项实测

| 答复处理 断言 | 方向 | 预期 | 实测及定位 | 本层判定 |
|---|---|---|---|---|
| 授权派发 | 正向 | 每次只调用一次 | dispatches_each_authorized_request_once 中 Decide 和 SaveConfig 各执行两次，计数依次 1、2，向量逐项匹配 | 通过 |
| 来源与授权 | 反向 | 拒绝且不触及业务 | rejected 辅助检查覆盖非环回、错误 Host、5 种 Origin、2 种令牌、5 组范围或授权错误。14 组各两次均仅 Denied，调用 0，保护向量仍为单项 SaveConfig | 通过 |
| 会话初始化 | 反向 | 无效配置拒绝 | refuses_invalid_session_setup 中非环回监听、零端口、空白令牌均失败 | 通过 |

#### 限制与复验

仅检查授权，没有业务写入和重启。实际监听与重复头处理待接入。答复处理 尚缺四入口同一决定、候选变化、暂缓及无人值守的业务读回，交互确认 与 历史查找 未测。

### K10 集成复验 2026-12-24

被测代码 `ea61566dbcec0556498668d7d790eef40e7266ad` 合入主线 `c6a8803` 的 CLI、Core 和 Cargo.lock 变化。按[补录轮次](#k10-补录-2026-12-24)的环境、样本和命令复跑，4/4。合法操作逐次调用，14 组拒绝各两次，业务调用数保持 0，保护向量未变。本层通过，正式验收缺口不变。

### LA07 组合复验 2026-12-25

Linux 单项目明文 Local，答复处理 等长换值须重确认、版本复用免确认通过。构建、样本、命令、独立读回和限制见[组合复验](SEC-01-VERIFICATION.md#la07-组合复验-2026-12-25)。正式验收仍受阻。

<a id="5-2026-12-25-la02"></a>

### LA02 2026-12-25

答复处理 仅 macOS CLI 明文 Local 层通过。取消、换目录与并发答复不会重复提交。版本、隔离方式、命令、断言及独立读回见 [CFG-01 同轮](CFG-01-VERIFICATION.md#la02-2026-12-25)。正式验收受阻。补四入口一致性、Skill 与无人值守。

<a id="6-2026-12-25-la02-复验"></a>

### LA02 复验 2026-12-25

答复处理 仅 macOS CLI 明文 Local 层通过。空目录替换后重新提问，旧答复不写入。复现、构建、命令及读回见 [CFG-01 同轮](CFG-01-VERIFICATION.md#la02-复验-2026-12-25)。前轮正式验收缺口保留。

### LA02 主线整合 2026-12-25

答复处理 在 macOS 明文 Local 组合中复验，候选变化重问与遮盖复核分别通过。见 [CFG-01 同轮实测](CFG-01-VERIFICATION.md#la02-主线整合-2026-12-25)。各入口独立验证，正式验收缺口不变。

### LA04 2026-12-25

答复处理 · TEST-01、TEST-20 · CLI 与 Core 补证。预期与实测一致，确认后保存一次，暂缓、目录替换、锁冲突与重复答复均未成功提交。缺四入口一致性及无人值守联验，正式验收受阻。

[同轮构建、样本与独立读回](BND-01-VERIFICATION.md#la04-2026-12-25)。首次提问退出 1，cancel 和同路径替换后旧答复均退出 1，身份目录逐文件不变。持有配置目录独占锁时退出 1，释放后有效答复退出 0，重放退出 1。同一项目重查返回原 ID。

### LA04 复验 2026-12-25

答复处理 同前轮条件与缺口。959a1ab 自审在隔离 Core 复现失败，暂缓 A 或提问 B 后重放 A 仍保存绑定。修复后在配置锁内管理一次性待确认项。基于 959a1ab 的 debug macaron SHA-256 为 cb566b9a6ef3f7f61bcb5377faf0946609bc265a4a0f8bfe9f9580e8433e249f。按[同轮命令与环境](BND-01-VERIFICATION.md#la04-2026-12-25)先复跑修复，再更新人读暂缓命令复跑。两次官方测试各 2/2，检查及构建通过，Rust 各 164 通过、0 失败、3 忽略、6 个零用例目标。bind_local 对两条重放均预期并实测退出 1，另起进程分别读回 bound=false 和 bindings=[]。有效确认后只读回一条绑定。

### LA04 离线暂缓 2026-12-25

答复处理 在 3f4a46d 复审发现来源失联时暂缓提前失败，恢复后旧答复仍能绑定。修复将匹配答复的暂缓置于连接前，仅需私有配置锁。基于该提交的 debug macaron SHA-256 为 8b5c33cef4382eb8af80f582eee95c314334fbf7848e852c85fb54d269d31ac1。沿用[同轮命令与环境](BND-01-VERIFICATION.md#la04-2026-12-25)，官方测试 2/2，检查与构建通过，Rust 164 通过、0 失败、3 忽略、6 个零用例目标。

CLI 在 PATH 为空、CODEX_HOME 指向不存在目录时提交 cancel，退出 1 并提示已暂缓，未创建目录。Core 另测移走空来源后暂缓。两者恢复原来源重放 bind 均拒绝，另起进程读回 bound=false。目录与确认、项目选择 同轮断言仍通过，正式验收缺口同前。

### LA04 候选恢复 2026-12-25

答复处理 同前轮条件与缺口。#42 独审第一轮 P1 及 GitHub 5052187505 指出旧实现先核验候选再消费答复，拒绝后恢复原候选可重放。03bb273 工作树的修复在配置锁内先核对并消费答复，再枚举和校验。debug macaron SHA-256 为 535414dfde7562e605d2b1ae87b76f582116335fd3efa3fddd5d44b6285719ab。按[LA04](BND-01-VERIFICATION.md#la04-2026-12-25)先验证 CLI，再加入 Core 回归重跑，两轮官方各 2/2，检查及构建通过，工作区各 169 通过、0 失败、3 忽略、6 个零用例目标。

CLI 传错根或不存在 ID 后用原参数重放均退出 1。Core 在原目录保留时传空根、另一已有根，另测来源移走，三种情况恢复后原答复均被拒绝。每次独立 setup --json 读回空绑定，身份及仓库目录逐文件不变。未能取得配置锁时未消费，释放后重试仍成功。未修改官方项目根，候选变化由 Core 直接注入。

### LA04 改选失败 2026-12-25

答复处理 在 2d0e027 自审复现不带答复改选 B 失败后 A 的旧答复仍生效。修复将新选择的失效处理提前至枚举前，范围复核不走该路径。debug macaron SHA-256 为 983d7a0dc9efcc10a1c95c8cc27b00f860b63b915523ff1d363577ead9246500。沿用「LA04 候选恢复」条件，官方 2/2，Rust 检查、构建通过，工作区 169 通过、0 失败、3 忽略、6 个零用例目标。bind_local 对 B 传 A 的根退出 1，重放 A 退出 1，重开 bindings=[]。目录与确认 与 项目选择 同轮对照不变，正式验收仍受阻。

### LA12 2026-12-25

答复处理 本层按预期通过。配置与绑定跨连接答复均拒绝。零时限配置拒绝且目标仍空，绑定暂缓和重放均未额外提交。正式验收仍缺四入口决定与实际五分钟等待。

[共用版本、隔离样本、命令、首轮失败及复验](CFG-01-VERIFICATION.md#la12-2026-12-25)。

### LA12 目标复验 2026-12-25

答复处理 越目标请求未消费原确认。本层通过，前轮正式验收缺口保留。

[共用复现、构建、断言与计数](BND-01-VERIFICATION.md#la12-目标复验-2026-12-25)。

### 正式配置断源读回 2026-12-25

答复处理 / TEST-01、TEST-20、TEST-22、TEST-24。仅 mask 完成发布且仍拒读。双确认取得许可，取消、暂缓、无人值守缺确认、过期和撤权后重放均未新增许可。独立许可变更的 published 为 false。 本轮限 macOS 明文 Local 单项目 CLI，整项仍受阻。补四入口决定对照及 Skill 授权。

沿用[正式配置断源读回](QRY-01-VERIFICATION.md#正式配置断源读回-2026-12-25)。不重复计数。

### 联合确认与断源复验 2026-12-25

答复处理。按终端提示顺序双确认成功。[复验版本、命令、样本和计数](QRY-01-VERIFICATION.md#联合确认与断源复验-2026-12-25)与 QRY-01 共用，上一轮其余适用范围和缺口不变。

### 双答复复验 2026-12-25

答复处理。发布取消或暂缓优先，两种顺序共 12 组通过。[实机用例](../../../crates/macaron-cli/tests/projects/offline.rs)沿用[正式配置双版本样本、环境及复跑命令](QRY-01-VERIFICATION.md#正式配置断源读回-2026-12-25)。本轮 macOS 同机明文 Local CLI 补证不代替 RPC 或四入口验收。

在 993c03d526563ba4b42ca95ca23ba07df7e9096e 增加回归断言，首轮 1 项失败，双取消时 published 缺失。修复构建在该提交上替换三个文件，Git blob 分别为 formal.rs `d44724fa50cc5da4b1d0a8c888e89d829ef93cb6`、Core offline.rs `acc7afb025e00343355254e26b305c65b19dbd80`、测试 offline.rs `09de6451d6ba5e85f4ddc58e0850a241eabe9b68`。

每组从新问题取 ID，发布 cancel、defer 与阅读 cancel、defer、grant 交叉，分别按正序和逆序提交。预期及实测均为退出 1、明确取消或暂缓、success=false、published=false、offlineRead=unchanged，无新问题。检查本机 pending 已清空且 granted=false，原双答复和单独重放阅读同意均失败，新进程列表拒读，目标目录内容逐字节不变。之后按终端提示双确认并断源读两版仍通过。官方宿主 2 项通过，独立读回子测试 1 项通过，失败 0。12 组为单项内的参数组合。

根目录 `pnpm run ci` 通过。Rust 208 通过、0 失败、6 忽略，6 个零测试结果不计作业务通过。复核 `pnpm test:ts`，31 通过、0 失败、1 跳过。

<a id="evidence-ent-03-02"></a>

## ENT-03-02 废止过期决定

### 跨项目单答复复验 2026-12-25

答复处理。返修自审发现单独取消 B 时若阅读问题属于 A，9ee1a4c 返回通用错误。新增独立样本首轮 1 项失败，published 缺失。沿用[双答复复验](#双答复复验-2026-12-25)环境，9ee1a4ca29bbc356537ccd03c8ec98fe71a7c514 加 Core offline.rs（Git blob d073fed1b89b8878fed6f281034b65f2b478c53c）和测试 offline.rs（368d7d0df6aa044a94c16e674778d8041d26ae0d）。在 crates/ 执行 `cargo test --locked -p macaron-cli --test projects -- bind_local offline:: --ignored --nocapture --test-threads=1`。官方宿主 3 项通过、0 失败，另有独立读回子测试 1 项通过。

独立样本绑定 A、B，A 留有阅读问题，B 仅收到发布问题。B 单独答复 cancel、defer 均退出 1，提示分别匹配，published=false、offlineRead=unchanged。目标文件和 A 的许可状态字节不变，列表仍拒读。另一个样本仍仅绑定 A，12 组联合答复与断源双版本复验通过。范围和剩余缺口不变。

根目录 `pnpm run ci` 通过。Rust 208 通过、0 失败、7 忽略、6 个零测试结果。新增的忽略用例已在上述实机命令单独执行。TypeScript 该样本未改动，前轮复核 31 通过、1 跳过。

### LV01 macOS 2026-12-25

答复处理 仅保存时拒读，单独授权后跨进程可读，撤权后旧游标失效。回拨未授权待答时间模拟过期，答复失败。CLI 授权未开放 RPC。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。

<a id="evidence-ent-03-03"></a>

## ENT-03-03 暂缓决定

[Release 条件](ENGINEERING-VERIFICATION.md#local-1231)下，[initial::initial_missing_and_restore](../../../crates/macaron-cli/tests/sync/initial.rs)在来源变化的缺项场景答复 defer，返回 deferred，再次预览仍指向同一 recoverThreadId。未覆盖其他冲突的暂缓决定。
