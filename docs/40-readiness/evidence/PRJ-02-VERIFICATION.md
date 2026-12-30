# PRJ-02 Default 会话集合验收证据

[需求](../../10-requirements/REQUIREMENTS.md#req-prj-02) · [验收分册](../READINESS-PROJECT.md#prj-02) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

[Mac CLI 开发复验](#5-2026-12-27-macos-项目批次)已核对动态全部、多项目、无归属与恢复。[第 6 轮](#6-2026-12-27-macos-补证)补验混合扫描、历史路径和独立包拒绝。[第 7 轮](#7-2026-12-27-macos-首轮独审返修)补验首批恢复、旧目录单侧移动与归档副本阅读。[第 8 轮](#8-2026-12-27-macos-同版批次整合)核对同版表示和批次选版。[第 9 轮](#9-2026-12-27-macos-首项目变化复验)验证首批重试首项目变化。[第 10 轮](#10-2026-12-27-macos-首批失败后固定单选)验证首批失败后改选普通单项目及多根整合。[第 11 轮](#11-2026-12-27-macos-同设备-default-恢复)补验同设备恢复及移动拒绝。[第 12 轮](#12-2026-12-27-macos-归档图片重授)补验归档图片重授。[第 13 轮](#13-2026-12-27-macos-同设备项目入口)补验同设备项目入口。[第 14 轮](#14-2026-12-27-macos-移空后的归档状态)补验移空后归档。保留 [LV01](#lv01-macos-2026-12-25) 的受阻结论，正式三端未验。

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| <a id="sample-prj-02-01"></a>PRJ-02-01 | 本机单项目范围 | 受阻 | [零命中复验](#4-2026-12-25-la16-零命中复验) PRJ-02-01 空归属与错误归属保留冲突原因，不转入 Default。[LA16](#3-2026-12-25-la16) PRJ-02-01 同路径下原生项目为空或不符，正文请求为零，未按路径绑定或划入 Default。 | [第 5 轮](#5-2026-12-27-macos-项目批次) 已补正向归类，稳定漏扫与权限撤销待验 |
| <a id="sample-prj-02-02"></a>PRJ-02-02 | 正式 Local CLI | 受阻 | [第 5 轮](#5-2026-12-27-macos-项目批次) 新设备绑定、重用及按版查询 | 跨端映射、其他入口待验 |
| <a id="sample-prj-02-03"></a>PRJ-02-03 | 正式 Local CLI | 受阻 | [第 5 轮](#5-2026-12-27-macos-项目批次) 归档、跳过及显式纳入 | 跨设备状态和同步待验 |

## 2. 2026-12-25 LA15 文档核对

沿用[本轮版本、样本限制与核对步骤](PRJ-01-VERIFICATION.md#2-2026-12-25-la15-文档核对)。仅核对文档，产品测试 0 项，运行断言受阻。

| 场景 | 正反向预期 | 文档核对结果 | 未验证项 |
|---|---|---|---|
| [PRJ-02-01](../READINESS-PROJECT.md#old-prj-02-01) · TEST-05 | 只接纳确认无归属者，冲突、权限不足或过滤不改归 Default | 矩阵区分确认无归属与孤立空值、零命中，计划对照源和 Default 成员 | Default 归类与绑定待实现 |

## 3. 2026-12-25 LA16

PRJ-02-01 同路径下原生项目为空或不符，正文请求为零，未按路径绑定或划入 Default。 Default 正向归类与绑定待实现。

环境、命令、原反例和读回见[同轮验证](BKP-01-VERIFICATION.md#27-2026-12-25-la16)。仅覆盖 macOS 本机单项目保护，整项仍受阻。

## 4. 2026-12-25 LA16 零命中复验

PRJ-02-01 空归属与错误归属保留冲突原因，不转入 Default。

[同轮环境、命令和结果](BKP-01-VERIFICATION.md#28-2026-12-25-la16-零命中复验)。原轮未覆盖预置授权补查后的零计数反馈，本次补验该路径，其余缺口不变。

## LV01 macOS 2026-12-25

PRJ-02-01 Core local_scope_before_body 对同路径空归属及错误归属拒绝，未推入 Default。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。

## 5. 2026-12-27 macOS 项目批次

### 版本与验证条件

- PRJ-02 按动态全部或固定项目备份并恢复 Default。范围为 SEL-01-01～04、PRJ-01-01～03、PRJ-02-01～03、PRJ-03-01～03 的本机 CLI 开发断言，对照 [TEST-05、06、17、24](../INDEX.md#历史场景) 和[矩阵](../READINESS-PROJECT.md#prj-02)。其他入口、双向同步和真实用户历史未测。
- 基线 264f35e924b8c99921f61a95d032384b60c09ec9 含 #66、#67、#68、#70。首提交 c42f29554c42e7195c00cbc2e86e400f7e55cd10，随后整合 #71 的 6dffcd75707b8abfbc1a3e4cd20c71b40631d4ea。整合提交 9ed2246de746021914d44511cc20cd79fb7f5aa0，crates 树 24c5900d586d65dc69eee55c3cec1f71b76df83a，调试 macaron SHA-256 为 c06c933a8eb1dddd8b20c11c62ef13d1b0b7952e7a71921089def40b8a321747。沿用 [RST-01 第 5 轮](RST-01-VERIFICATION.md#5-2026-12-26-加密-local-整合复验) 项目计划、混合中断与冻结规则。
- macOS 26.5.1 arm64、Rust 1.99.1、Node 24.19.0、pnpm 12.15.0。指定 LA03_CODEX=/Volumes/storage/utm-data/setup/macaron-ci/bin/codex 0.180.0，专项 PATH 首项为该目录，LA12_CLI 指向当前克隆 crates/target/debug/macaron。MACARON_HEADLESS_SHELL 使用本机 Google Chrome，MACARON_RUSTFS 使用与 [CFG-01](CFG-01-VERIFICATION.md#s3-隔离服务-2026-12-27) 同摘要的临时程序。每组独立临时 CODEX_HOME，测试创建私有 HOME、项目根和仓库，使用合成会话、回环模型及临时端口，复跑重新生成，测试结束释放样本。
- 在隔离环境用指定 codex 执行 `app-server generate-json-schema --experimental --out <临时目录>`。ThreadListParams 明确区分省略项目与显式 null 筛选无归属，ThreadReadResponse 将 projectId 列为必需的规范归属字段。通过官方 stdio 初始化 experimentalApi，使用 project/list、thread/list、thread/read 和历史分页。仅显式筛选命中及多次同 ID 读回一致才归入 Default。枚举完整性未知。
- [专项用例](../../../crates/macaron-cli/tests/project/scope.rs) 的 manifests 按清单引用摘要独立查找并解码不可变对象，current 另开 Local 读设备引用和目录，files 对照全部仓库文件。目标归属由新建宿主连接 thread/read 独立核对。未访问宿主内部持久化。

### 逐项实测

| 场景 | 操作、预期和独立读回 | 本轮判定 |
|---|---|---|
| SEL-01-01～04 | dynamic_and_fixed 先保存 A，固定 A、B、B 命中 2 条，全量含无归属共 3 条。新增绑定 C 后提交旧全量答复，刷新显示 4 条但未写入，固定旧答复仍只更新 B。混入 all、未知 ID 退出 1，空值退出 2，仓库字节不变。project list 的 scopeWarning 含本机服务、SSH、附属线程、遗漏和删除限制 | CLI 样本通过。无真实 SSH 挂载、自动化和 RPC 全量入口验证 |
| PRJ-01-01～02 | 随后新全量只生成 C 和 default 两版，A 仍可按旧 ID 选择。固定先前批次只见 2 个项目。无变化重跑 changed=false，仓库不变。move_both 对照两侧项目版本计数与设备引用 | 项目版本增量通过。单会话局部版本、业务时间独立推进及跨设备 Sync 未验 |
| PRJ-01-03、PRJ-02-01 | removed_project_is_a_gap 调用 project/delete 使绑定失联。缺口退出 1，引用及文件不变。新增独立无归属后仅该条进入 Default，旧项目清单逐项不变，代次仅加 1。dynamic_and_fixed 中同名普通项目与无归属分开，源 thread/read 仍为显式空值。[三态用例](../../../crates/macaron-core/src/provider/capture.rs) 另验字段缺失、孤立空值、保留标识及错误归属 | 宿主正向及受控反向通过。不能据此排除稳定漏扫，失联项目中原有成员去向未核实则保留 |
| PRJ-02-02 | default_binding_and_restore_set 对普通项目和 default 分别绑定两个目标。缩小范围套用组合答复退出 1，恢复意图为空。按原计划恢复，两个目标关联均 verified，读回项目 ID 和 cwd 与各自绑定一致。Default 不再传映射重试 reused=true。dynamic_and_fixed 单独授权后按项目及版本列出无归属线程 | Mac 同端新设备样本通过。未证明原生旧轮重建、修改默认绑定或跨系统路径行为 |
| PRJ-02-03 | archive_default 只新增 Default 的 archived 版本，不含普通项目成员。默认恢复未写意图，另选普通项目只返回其同步 ID。显式纳入后 verified，重跑备份无变化，解档清单不再标记归档 | 已验证 CLI 归档筛选，未验证跨设备归档同步 |
| PRJ-03-01～03 | move_both 用 thread/metadata/update 将 T 从 A 移至 B。单选 A 或 B 均不发布，文件不变。独立续写后退出 1 且 published=true，A 仍有 T。补选两侧后一次设备代次同时新增两份项目版本，T 同 ID 只属 B。重新读取旧清单仍只属 A。move_last_member_and_restore 另验最后一条移出、原批次重放、目标项目与 cwd，复验两条均复用 | Mac 通过。移动样本的 cwd 已在目标根内，未验证旧目标原地改绑和跨端移动 |
| #71 交界 | batch_and_single_package_share_target 从双项目明文原文批次导出一条普通项目版本。verify 后分别先正式恢复、先独立包恢复。对向入口都复用相同目标 ID，association=verified，正式意图及源仓库不变，目标项目读回正确。[原有独立包用例](../../../crates/macaron-cli/tests/backup/package.rs) 另核对调用次数及续写冻结 | 普通项目两种顺序通过。独立包沿用 #71 的 64 位十六进制项目标识限制，未扩展到保留标识 default |

### 执行与复跑

前期 2 项宿主样本中 1 项失败，单侧移出导致比较范围缩小，未变化项也请求发布。保留旧成员参与覆盖比较后 2/2。增加跨项目旧意图检查和离线查询时 4 项中 3 项失败，改用被检查版本生成意图键并补齐查询的 --snapshot 后 5/5，随后 6/6。首轮 CI 在 Rust 49 通过、1 失败、2 忽略时中止，CLI 帮助断言 1 项失败，恢复命令示例后首提交全量 CI 退出 0（Rust 256 通过、34 忽略，TypeScript 32 通过，零测试组同下）。首轮宿主集 24 通过、0 失败，最终结论使用整合后复验。编译阶段的借用、临时值及 Clippy 告警均已修正。

整合 #71 时保留原独立包处理、目标关联和两组用例注册，合并 CLI 帮助及映射复核。根目录 `pnpm check:repo`、`pnpm run ci`。crates 目录执行以下专项，单独计数。

```sh
cargo test --locked -p macaron-cli --test projects scope:: -- --ignored --test-threads=1
cargo test --locked -p macaron-core --lib single_pack
cargo test --locked -p macaron-core --lib s3:: -- --include-ignored --test-threads=1
cargo test --locked -p macaron-app-server --test local official -- --ignored
cargo test --locked -p macaron-cli --test projects -- --include-ignored --skip publication::reopen --skip ::driver --skip project_hundred --test-threads=1
```

整合版检查退出 0。Rust 按结果行含子进程 259 通过、0 失败、37 默认忽略。5 组零测试为 App Server 库、CLI 主程序和三个 doc-tests。TypeScript App 9、Web 17、启动器 6 通过，0 失败、0 跳过，含 Mac Chromium。专项依次 7、2、3、1、28 通过，均 0 失败，过滤 25、26、25、1、4。前 7 项是在范围提示、移空重试和汇总错误处理调整前执行，最终宿主集含全部 7 项及调整后断言。完整宿主集耗时 179.69 秒，reopen 子进程另两次各 1 通过，driver 由父用例启动，project_hundred 未重跑。覆盖正式配置与历史读取、加密 Local、媒体、Git、RustFS、项目混合跳过、独立包和两种去重顺序。三态用例在 CI 中通过。各组有重叠，不相加。

### 范围、规模和回退

原估算生产 1100 行、测试 800 行。按相对 #71 的 git diff --numstat 统计 Rust 新增 2140 行、删除 214 行。新增中 CLI 测试及注册 558 行，capture.rs 内联测试 28 行，测试共 586 行（少 214），生产 1554 行（多 454），合计比估算多 240 行。差额包括目录迁移与历史校验、单次条件发布、三态分类和跨入口恢复。按 Provider、目录与计划、恢复、CLI 与宿主用例分组审阅。回退须先停止写入并保留仓库、设备身份及日志，未升级目录可回退旧程序。写入批次目录后旧写入器不兼容，不能直接降级覆盖，应保持兼容读取版本或在独立副本核对升级前备份。

仅为 Mac 开发验证。Linux、Windows 期望与 Mac 相同，正式三端验收未执行。未验证强制中断每个 CAS 窗口、首批准备残留自动恢复、动态撤权或百线程容量。本轮不改变四项需求的整体验收状态。

## 6. 2026-12-27 macOS 补证

### 被测版本与边界

首次静态自审覆盖 #71 至 1128f77c52a18bcc28dfe4de2c647407844a36e5，结论待补证。返回开发阶段，仅改 [scope.rs](../../../crates/macaron-cli/tests/project/scope.rs) 和验证文档。被测提交 51c7f813a65bbba5f3ab50500907b808831c8abc，crates 树 0e0f0866ede80c5f204968a6edf971552712bfa3。环境、隔离、真实入口与独立读回沿用[第 5 轮](#5-2026-12-27-macos-项目批次)。本轮在 macOS 执行，Linux 和 Windows 预期相同，正式三端验收仍受阻。

### 预期与实测

| 场景 | 预期 | 实际读回 |
|---|---|---|
| SEL-01-01～03、PRJ-01-01～02 | 最新恢复重新枚举，旧确认不扩张，项目分别计时 | project_time_and_frozen_restore 首次保存 A、B，随后依次追加 A、B 轮次并各自保存。每次新增一个不同 snapshot，created_at_ms 严格晚于该项目上一版，设备引用加一，另一项目目录含版本引用逐值不变。无变化重跑目录与设备引用不变。新设备预览含两项最新版本。加入并保存 C 后旧答复退出 1，恢复意图不变，新任务列 3 项，指定首批只返回当时 A、B 两个原快照 |
| PRJ-01-03、PRJ-02-01 | 同批疑项不得转入 Default 或覆盖历史 | mixed_scan_failures 在官方宿主和 Core 之间对四个已有项目分别注入列表损坏、普通列表孤立 null、过滤至空、thread/read 权限错误。按同步 ID 读回 Malformed、WrongIdentity、missingOrMoved、Unavailable。整批 success=false、published=true，设备引用加一，四份旧目录逐值相同且旧清单仍含各自原成员。仅普通同名 Default 与明确无归属集合新增版本，四个疑项均不在新清单。源端直接 thread/read 仍分别为普通项目 ID 和显式 null。权限错误按读取不可用报告，未细分操作系统错误，故障均为注入，未模拟真实撤权 |
| PRJ-02-02 | 保持来源历史和目标绑定 | default_binding_and_restore_set 采用 original，清单 original.cwd 为来源根。目标重启后按 Default 重试复用相同逻辑 ID、目标 ID，再在本机绑定路径 resume 并写入合成新轮。重新连接读回同一目标 ID、项目、本机 cwd 和新增内容。源清单和仓库文件未变。逻辑关联依据正式回执与目标 ID，未把新轮同步回源 |
| PRJ-02-01～02、#71 | 保留 ID 不支持独立包时拒绝且无写入 | default_package_refused 先独立核实同根同名普通项目与无归属成员，再固定 Default 原文版，分别用该成员、同名项目成员请求导出。两次均退出 1，提示“独立包不可用”，无确认、无输出文件，仓库及测试 HOME 下 .macaron 文件逐字节不变。普通项目仍执行双向复用，Default 正式恢复保持可用 |

SEL-01-04、PRJ-02-03、PRJ-03-01～03 沿用第 5 轮断言并在本轮宿主集复跑。双向 Sync、自动化、真实 SSH、单会话局部版本与扩展 #71 包格式均在本次开发范围外。完整枚举、真实权限变化、旧目标改绑及其他入口仍缺产品验收。

### 过程与回退

首次补测 6 通过、3 失败。目标缺少回环模型配置、空项目触发部分发布、原机无可确认恢复项。改用隔离模型、有成员项目和独立目标。一次 Cargo 过滤参数错误未运行测试。随后 8 通过、2 失败，配置目录含子目录，过期确认拒绝时不返回新预览。改为递归核对设置并独立请求新预览，定向复跑 2 通过、0 失败、33 过滤。

执行第 5 轮最后一条宿主集命令，31 通过、0 失败、4 过滤，186.54 秒，含全部 10 项 scope 用例，reopen 子进程另两次各 1 通过，过滤原因同上。调试 CLI 摘要与第 5 轮一致。根目录 `pnpm run ci` 退出 0，Rust 结果行含子进程 259 通过、0 失败、40 忽略，零测试组同第 5 轮。TypeScript App 9、Web 17、启动器 6 通过，0 失败、0 跳过。被测提交 `pnpm check:repo` 检查 3083 个本地链接及格式通过。仅追加本轮证据、索引和 Readiness 后再次执行仓库检查，3090 个本地链接及格式通过，核对本任务 13 个场景编号，Readiness 仍为 16 项待实现、37 项部分实现，全部 53 项受阻。

相对 #71，Rust 新增 2443 行、删除 214 行。生产 1554 行，比 1100 多 454，测试 889 行（含 28 行内联测试），比 800 多 89，总计比 1900 多 543。本轮补充仅涉及测试和文证，按用例单独审阅，可单独回退补测提交。生产回退限制见第 5 轮。

## 7. 2026-12-27 macOS 首轮独审返修

### 范围与被测版本

基线 6dffcd75707b8abfbc1a3e4cd20c71b40631d4ea，独审版本 bd9b36542df8599c7f327edc7cc47b3d523d0bae，返修被测提交 bc47a5f7082a069d5b706e95d46f681ede7e73ab，crates 树 2b9d5262b63a2d68d0c638035f2eb77824623284，CLI 调试版 SHA-256 为 4b409ccbc7f224ded04e6182998c71348d82f9590c8f3680a51947ed70d25af8。沿用[第 5 轮](#5-2026-12-27-macos-项目批次)的 Mac、指定 0.180.0 官方宿主、回环响应、隔离环境和独立读回方式。新增[专项用例](../../../crates/macaron-cli/tests/project/scope.rs)在 Linux、Windows 预期一致，未执行正式三端验收。

### 逐项验证

| 场景 | 预期与样本 | 实测与独立读回 |
|---|---|---|
| SEL-01-01～03、PRJ-01-01、PRJ-02-01 | first_batch_interrupted 分别以动态全部、固定 Default、固定普通项目加 Default 首次发布，验证未提交不可见和受控重试 | 使用真实 CLI 预览，在 Core 接入的隔离宿主最终成员复核时注入断连。动态全部保留 Failed。另两组在合成 Macaron 文件上截取 LocalPrepared 日志前缀，分别保留项目对象、完整待提交目录。无设备引用及首次封闭标记，旧快照申请恢复均未返回可选版本。外来文件、认证码错误时无确认，日志不变。恢复样本后旧答复失效，日志为准备、失败，存储文件不变。重新确认后追加准备、提交意图、已发布。另开 Local 读设备引用代次 1，唯一批次和回执，旧快照不在新目录且不可恢复，成员归属符合所选范围，无变化重跑不推进 |
| PRJ-01-01、PRJ-01-03 | first_batch_uncertain 不得把引用丢失当作未提交 | 合成首批已实际提交，在测试仓库移去设备引用并将日志保留至 Intent，重发退出 1，无确认，日志仍为准备、提交意图，仓库逐字节不变 |
| PRJ-03-01～03 | legacy_move_keeps_unrelated_update 以普通单项目 A 保存 T、U，移动 T 至 B 并续写 U | 首次引用解码为旧单项目目录。只选 A 重新确认后退出 1 且 published=true，代次加一，仍只含 A。T 的 content、business、original、info 与旧版相同，U 的 business 改变。双选后引用只加一，两版清单独立读回 T 只在 B，U 只在 A。旧版可读，重试无变化 |
| PRJ-02-02～03 | archive_preserves_replica_grant 分别对普通项目和 Default 授予指定版本副本阅读，再归档来源 | 授权前读取被拒，授权后可读。归档后原版本读取结果逐值相同，默认恢复仅提供撤销阅读，未新增恢复意图。显式纳入后关联 verified，独立 thread/read 读回目标项目。再次默认恢复仍无恢复选项，撤销后读取被拒。来源仓库文件与归档后相同 |

### 运行记录与限制

在 crates 目录运行 `cargo test --locked -p macaron-cli --test projects -- scope::legacy_move scope::archive_preserves --ignored --test-threads=1` 及将过滤器换成 `scope::first_batch` 的专项。两次各 2 通过、0 失败，分别过滤 35 和 37 项。用例编写时借用检查错误已修正。首次全量 CI 在 Clippy 的多余单元值处停止，产品测试 0 项，单独复查又发现两处固定分块告警。修正后 CI 在 publication::synthetic_local 发现原单项目缺少成员时提示未保留原原因，Rust 结果行累计 79 通过、1 失败、41 忽略，未运行 TypeScript 测试。恢复提示后全量复跑。

根目录 `pnpm run ci` 复跑退出 0，Rust 含子进程 259 通过、0 失败、44 忽略，5 组零测试同第 5 轮。TypeScript App 9、Web 17、启动器 6 通过，0 失败、0 跳过。宿主集沿用第 5 轮最后一条命令。前三轮运行与构建或其他轮次有重叠，各过滤 4 项。首次 34 通过、1 失败（S3 RPC 和代理超时），二次 33 通过、2 失败（S3 同样超时，项目时间用例清理临时目录时报 DirectoryNotEmpty），三次 33 通过、2 失败（加密重启 RPC 超时、media_locked 文本字段为空）。无法确定重叠与失败的因果关系。最终在返修提交单独串行复跑，35 通过、0 失败、4 过滤，179.70 秒，含 14 项范围用例及 Git、S3、加密 Local。各轮 reopen 子进程另两次各 1 通过，过滤原因同第 5 轮。各组不累加。更新本轮证据及 Readiness 后，根目录 `pnpm check:repo` 检查 3099 个本地链接及格式通过。

相对 #71 的 Rust 新增 3050 行、删除 221 行。测试 1237 行（CLI 1207、内联 30），比估算 800 多 437。生产 1813 行，比估算 1100 多 713。合计比 1900 多 1150，返修差额主要为首批证明及故障注入。分别按 a13c742 旧目录、9ba9c83 阅读、bc47a5f 首批恢复审阅。

本轮用合成持久化前缀模拟进程中断，未实测断电、文件系统撕裂、所有 CAS 时序或真实撤权。只有可核实的 Local 首批准备阶段允许重新确认。准备证明缺失、日志截断、意图已进入提交阶段且缺少引用时均不得自动重发。已有历史日志不改写，新增准备记录仅由支持该记录的版本读取。回退须停止写入，保留设备身份、完整仓库、日志和暂存对象，使用支持批次目录及该日志格式的兼容版本，不可直接用旧写入器。未扩大第 6 轮所列验收范围。

## 8. 2026-12-27 macOS 同版批次整合

### 环境与版本

第 7 轮返修及文证提交 80f4358a55fe0f5f4ef1c4199eb1d5128a0e6984 与 #72 的 c9506228de7feaedfd2baf183e3bc372f043141b 整合为 590eca48ebf9a507c84e4f20fb91cae4dce9d289，crates 树 4cee4063b93c82c6ac5b47d126637f661f2905d9。调试 CLI SHA-256 为 1981ba183e77e437aaa4bd2225300052b2eb13753e636b3366fa23148db96365。沿用[第 5 轮](#5-2026-12-27-macos-项目批次)隔离条件与独立读回方式。开发验证限 Mac，Linux、Windows 预期一致。对照 [SEC-03 第 3 轮](SEC-03-VERIFICATION.md#3-2026-12-27-同版及断源补证) 的单项目结果，补测批次发布和恢复交界，不改变其正式验收结论。

### 预期与独立读回

- SEL-01-01～03、PRJ-01-01～02、PRJ-02-01～02 与 SEC-03-05 交界。新增 [batch_representation_orders](../../../crates/macaron-cli/tests/project/batch_retry.rs)。普通项目和 Default 同批，Default 的标题含合成风险，正文安全。动态全部发布 original，固定双选发布 mask。两种先后顺序各建独立来源和目标。应复用请求的同版表示，批次固定实际版本，默认恢复优先合格原文。
- 两组均按摘要解码各项目清单，Default 成员 ID 与业务摘要相同，标题在原文保留，在遮盖版替换为 15 个星号。原文证明只在 original。逐项读回 publication、encrypted、maskedCount、queryOnly 和 originalVerified，遮盖数分别 0 和 1。两策略重复请求均 changed=false，reusedSnapshot 分别匹配两份清单，仓库文件未变。
- 只续写普通项目，按先发布的策略重新备份。设备引用加一，只有普通项目产生新版本。独立读取批次 covered 与批次 ID，Default 对应相邻的前一份表示，按批次恢复预览使用相同快照。显式指定遮盖快照或其批次均 queryOnly，无确认、无目标和恢复意图。
- 默认恢复两组均选原文，确认后逻辑 ID 一致、关联 verified。重启目标宿主，按导入 ID 在绑定路径续写，回环请求仅含一次安全正文，不含风险标题或遮盖串。随后来源新增正文只发 mask，业务摘要变化。默认选中新版，已有异版回执先触发 relationshipUnknown，无确认，目标仍为同一条，恢复意图文件未变。未改取旧原文。
- PRJ-01-03、PRJ-02-03、PRJ-03-01～03、SEL-01-04 沿用第 5～7 轮断言，重跑首批失败恢复、归档阅读许可、旧目录单侧移动、双选归属、混合异常和历史范围。故障由隔离夹具构造，不能代替实机断电或权限撤销。

### 命令、结果与缺口

在 crates 执行 `cargo test --locked -p macaron-cli --test projects -- scope::batch_representation_orders --ignored --test-threads=1`。首次 0 通过、1 失败、43 过滤，误期望已有目标的新版仍先判 queryOnly。核对已有恢复意图检查顺序后，改为检查新版无原文证明、relationshipUnknown、无写入与不回退，复跑 1 通过、0 失败、43 过滤。保留空白目标对指定遮盖版的 queryOnly 断言。增加逐项响应字段校验后随宿主集复跑。

根目录 `pnpm run ci` 退出 0，Rust 含子进程 261 通过、0 失败、49 忽略，5 组零测试同第 5 轮。TypeScript App 9、Web 17、启动器 6 通过，0 失败、0 跳过。随后在 crates 串行执行第 5 轮最后一条宿主集命令，40 通过、0 失败、4 过滤，251.20 秒，含全部 15 项范围用例及 #72 单项目、加密与独立包回归。reopen 子进程另两次各 1 通过，过滤原因同第 5 轮。`cargo test --locked -p macaron-cli --test credential_handoff encrypted_page -- --ignored` 另有 1 通过、0 失败、9 过滤。各组有重叠，不累加。更新证据与 Readiness 后，根目录 `pnpm check:repo` 检查 3143 个本地链接及格式通过，53 项状态仍为 16 项待实现、37 项部分实现，正式验收均受阻。

相对 #72，Rust 新增 3260 行、删除 238 行。测试 1389 行（CLI 1359、内联 30），比估算 800 多 589。生产 1871 行，比估算 1100 多 771。共超出 1900 行估算 1360 行。按第 7 轮三项返修及本次批次、恢复选版分别审阅。回退仍受第 7 轮目录和日志兼容性限制。单项目多根授权不在本轮范围，未验证双向同步、自动化、真实 SSH、单会话局部版本、Default 独立包和三端正式验收。

## 9. 2026-12-27 macOS 首项目变化复验

### 版本与条件

第二轮独审版本 240bcf45a387a450bd30ca06222b6fc76ece68dd，main c9506228de7feaedfd2baf183e3bc372f043141b。返修版本 ac2c49d2a928e53450200bb0787d95eae4d1f62a，crates 树 e21968536959522cb031e09b65678cacc19b40ad，CLI 调试版 SHA-256 为 e6224fe7a55c9c3cfdffa0bc8f4eec057f41f77106cd1bc7c8e3a5a87b3ece3e。沿用[第 5 轮](#5-2026-12-27-macos-项目批次)和[第 7 轮](#7-2026-12-27-macos-首轮独审返修)的 Mac 隔离条件、0.180.0 官方宿主、合成样本及最终扫描断连注入。Linux、Windows 预期相同，未执行正式三端验收。

### 场景与读回

- SEL-01-01、SEL-01-03、PRJ-01-03、PRJ-02-01、PRJ-03-02。首次动态全部有普通项目 A 和 Default，A 排序在前。预期准备失败后旧答复失效，下一次重新选择当前项目，不让 A 的旧发布意图限制新计划。使用[真实绑定与 CLI](../../../crates/macaron-cli/tests/project/batch_retry.rs)，暂存后在 Core 的最终 RPC 复核处注入断连。
- retry_removed_first。通过 project/delete 移除 A，独立 thread/read 读回 A 的原成员项目字段已被宿主清空。新预览仍报 A 缺口，只有此前独立无归属的会话入选。用新确认再次注入失败，另取确认后退出 1 且 published=true，目录标记部分完成。日志为两组准备、失败，再追加准备、提交意图、已发布。独立解码新清单只见原无归属成员，A 的原成员未被改归 Default。已核实但未发布的旧项目成员只用于移动重核，来源持续失联时该项继续暂停。
- retry_new_first。失败后新建并绑定普通项目，依据实际同步 ID 取得比 A 更靠前的 C。新计划包含 A、Default 及每个新增项目，旧答复不可发布。重新确认退出 0，首项目为 C，各会话各有唯一预期归属。日志为准备、失败，再追加准备、提交意图、已发布。移除合成仓库中成功重试的意图后，再次请求退出 1，无确认，仓库文件不变。
- 两组均逐字节核对旧答复未改仓库。重新打开 Local，设备引用代次均为 1，批次、回执各一条，ID 与发布回报相同。新目录指向首个项目首版的独立重试意图，读回与原意图不同。按未发布清单逐一申请旧版恢复，移除组 3 个、新增组 2 个均未进入可恢复选择，当前目录无这些快照 ID。无变化重发 changed=false，设备引用、目录和仓库字节不变。

### 执行与复跑

在 crates 用 `cargo test --locked -p macaron-cli --test projects -- scope::retry_ --ignored --test-threads=1` 复现，0 通过、2 失败、44 过滤。新增首项目时新确认退出 1，移除首项目时错误选中 2 条。增加源端归属读回后单跑移除组仍失败，0 通过、1 失败、45 过滤。修正编译时局部变量作用域后，增加过滤词 `scope::first_batch` 同跑，4 通过、0 失败、42 过滤。补充连续失败和成功意图缺失后再跑 4 通过、0 失败、42 过滤。最后扩展到遍历所有失败尝试的旧快照，随完整宿主集复验。

首次完整宿主集 41 通过、1 失败、4 过滤，archive_default 在清理临时目录时收到 DirectoryNotEmpty。仅在本组隔离目录清理时对此错误最多重试 10 次，间隔 50 毫秒，持续错误仍失败。调整前后根目录 `pnpm run ci` 均退出 0。每次 Rust 含子进程 261 通过、0 失败、51 忽略，5 组零测试同第 5 轮。TypeScript App 9、Web 17、启动器 6 通过，0 失败、0 跳过。随后按第 5 轮最后一条宿主集命令单独串行复验，42 通过、0 失败、4 过滤，239.68 秒，含全部 17 项范围测试。两轮 reopen 子进程另各两次 1 通过，过滤原因同第 5 轮。各组重叠，不累加。更新本轮证据、索引及 Readiness 后，根目录 `pnpm check:repo` 检查 3152 个本地链接及格式通过，53 项仍为 16 项待实现、37 项部分实现，全部受阻。

相对 #72，Rust 新增 3483 行、删除 238 行。生产 1915 行，比估算 1100 多 815，测试 1568 行（CLI 1538、内联 30），比估算 800 多 768，合计超过 1900 行估算 1583 行。新增范围限首批重试、目录读取和对应测试。沿用第 7 轮的回退约束。已写入重试快照或待重核成员的目录须用兼容版本读取，不删除旧暂存证明，不将原写入器直接用于新目录。其他缺口见第 8 轮。

## 10. 2026-12-27 macOS 首批失败后固定单选

### 版本与条件

第三轮独审版本 7690208e4fec0d5a977fab95c339ac1a6653e7e7。修复 a1720283808b27a83f574071f61c519eb3b867e7，整合 #73 主线 e534e05e80c9047228d7a9e30a30480b7557cb7a 后被测提交 63c7295e28721f44576a7bea86b361d0d1d5317e，crates 树 c3580772d2a2b1325343338be3fa465a4663f691，CLI 调试版 SHA-256 为 306d8daa8214cb1a96d62e4506144e1e1d38472c3bb4e1370d49d96ba92e2129。沿用[第 5 轮](#5-2026-12-27-macos-项目批次)的 macOS 隔离环境、官方 0.180.0 宿主和[第 7 轮](#7-2026-12-27-macos-首轮独审返修)的最终扫描断连注入。仅在合成 Local 仓库与应用日志构造中断，未模拟真实断电。三端预期相同，本轮仅为 Mac CLI 开发验证。

### 场景与独立读回

- SEL-01-02、SEL-01-03、PRJ-01-01。[retry_fixed_after_dynamic](../../../crates/macaron-cli/tests/project/batch_retry.rs) 按实际同步 ID 排序。动态全部准备 A、B 后最终复核失败，分别保留失败日志、仅保留准备记录。临时移走合成仓库的暂存文件，两组均拒绝固定 B，无确认，仓库和日志字节不变。复原后旧答复未发布，新预览 fixed、selected=1，仅 B。重新确认后独立解码设备引用代次 1，目录只有 B，唯一批次只覆盖 B，回执唯一且对应该批次。清单中 B 成员归属唯一，A 未入选。两组各两个旧暂存快照均不能恢复。日志依次为准备、失败、准备、提交意图、已发布。无变化重发 changed=false，目录、引用和仓库字节不变。
- SEL-01-01～03、PRJ-02-01。retry_switch_batch_scope 分别从动态全部转固定双选、固定双选转 Default、Default 转动态全部。旧答复均失效，新确认分别发布 2、1、3 个项目，逐条读回成员归属。各组代次 1，批次与回执各一，无变化重试不推进。first_batch_uncertain 保留提交意图并移走设备引用，单选、多选、Default、动态全部均退出 1，无确认，日志与仓库逐字节不变。publication::synthetic_local 继续覆盖旧单项目首次失败恢复。
- PRJ-02-01～02、PRJ-03-03。multi_root_and_default 将名为 Default 的双根普通项目与无归属项同批保存。分别写遮盖与原文，原文重试不推进。普通离线许可逐项目授予，另一项目拒读，列表仅有该项目遮盖快照，成员正确，撤权后拒读。两根映射与 Default 独立目标共同预览，删掉一个映射再提交旧答复未写恢复意图。完整确认后经 thread/read 读回普通成员位于映射后的第二个根，Default 成员位于单独绑定项目，源仓库不变。多根契约另见 [BND-03](BND-03-VERIFICATION.md)。

### 执行与失败记录

在 crates 运行 `cargo test --locked -p macaron-cli --test projects -- scope::retry_fixed_after_dynamic publication::synthetic_local --include-ignored --test-threads=1`。修复前 1 通过、1 失败、45 过滤，旧答复拒绝时 published 缺失。改为检查未发布，单跑新增用例 0 通过、1 失败、46 过滤，复现 B 新预览 scope 为空。修复后及补充缺证拒绝后各 2 通过、0 失败、45 过滤。整合前 crates 树 df4677d8de158e8d9fbbf98644782d7cf6326bd6 的 pnpm run ci 通过，Rust 261 通过、52 忽略、5 组零测试，TypeScript 32 通过。第 5 轮最后一条宿主命令 43 通过、0 失败、4 过滤。再加入 scope::retry_switch_batch_scope、scope::first_batch_uncertain 两个过滤词跑专项，4 通过、0 失败、44 过滤。每次含 synthetic_local 的专项另有 reopen 子进程 1 通过，完整宿主集另有两次。

整合时修正 Rust 语法与测试类型错误。宿主集加过滤词 scope::default_binding、scope::archive_default、scope::dynamic_and_fixed、root_mapping，6 通过、0 失败、45 过滤。单跑 scope::multi_root_and_default 首次 0 通过、1 失败、51 过滤，仅原文时普通许可不能列快照。增加同版遮盖并在切换授权前撤销旧许可，1 通过、0 失败、51 过滤。补充遮盖快照 ID 和跨项目拒读断言后随完整宿主集复验。各轮重叠不累加。

整合后根目录 `pnpm run ci` 退出 0。Rust 含子进程 262 通过、0 失败、57 忽略，5 组零测试同第 5 轮。TypeScript App 9、Web 17、启动器 6 通过，0 失败、0 跳过，含 Chromium。按第 5 轮最后一条宿主命令串行执行，48 通过、0 失败、4 过滤，298.51 秒，含全部 20 项范围测试。另有 reopen 子进程两次各 1 通过。过滤原因同第 5 轮。

相对 #73，Rust 新增 3833 行、删除 232 行。生产 1952 行，比估算 1100 多 852，测试 1881 行（CLI 1851、内联 30），比估算 800 多 1081，合计超过 1900 行估算 1933 行。可分别复核日志分派、批次逐根授权、恢复映射及专项测试。回退沿用第 7、9 轮限制，不删除暂存证明，不用旧写入器处理新目录。正式三端、双向同步、自动化、真实 SSH、单会话局部版本和 Default 独立包扩展未覆盖。其他缺口同第 8 轮。

更新证据、索引与 Readiness 后，根目录 `pnpm check:repo` 核对 3181 个本地链接及格式通过。主线整合后共 53 项，15 项待实现、38 项部分实现，全部受阻。

## 11. 2026-12-27 macOS 同设备 Default 恢复

### 场景与读回

[PR #74 审阅意见](https://github.com/thundax-lyp/macaron/pull/74#discussion_r5062363456) 对应 fe45fe023d453374e9d368117d514c7c44694353，修复后被测提交 4fd785a0ec0b6525d34aa264c8ce5ae9164a2d44，crates 树 5d8308aed6e0dad679c0153133cd7edf643120e0，CLI SHA-256 为 165cf0c98012560320536a2efcf1c8aba7b76b85c36c0b6579927603f3bc4f19。沿用[第 10 轮](#10-2026-12-27-macos-首批失败后固定单选)环境。补充 PRJ-02-01、PRJ-02-02 的同设备回归，三端预期相同，未替代新设备或三端正式验收。

- [same_device_default](../../../crates/macaron-cli/tests/project/default_project.rs) 在发布设备按快照和会话 ID 恢复已确认的 Default 原文，选择已绑定项目。预期按官方 RPC 正向筛选再复核源归属。实测关联 verified，目标 ID 与源不同。唯一创建记录指向返回的目标。不再提供映射重试，reused=true、目标 ID 不变、恢复文件逐字节不变。重新连接 thread/read 读回目标项目和 cwd 正确，源 projectId 仍明确为空。按目标 ID 续写后重启，活动列表唯一成员即该目标，归档列表为空。源仓库字节不变。
- same_device_default_moved 在预览后通过 thread/metadata/update 将源会话移入目标项目，独立 thread/read 确认最新归属。提交旧确认退出 1，无恢复意图，仓库不变，活动列表只有移入的源会话。普通项目继续严格比较原生项目 ID。

### 验证与边界

在 crates 运行 `cargo test --locked -p macaron-cli --test projects -- scope::same_device_default --include-ignored --test-threads=1`。修复前 0 通过、1 失败、52 过滤，取得预览后确认退出 1。修复后首次 0 通过、1 失败、52 过滤，已能恢复和复用，但续写前活动列表为 0。保留该发现，改为先按 ID 和创建记录核对，再续写、重启、枚举，1 通过、0 失败、52 过滤。补移动拒绝后 2 通过、0 失败、52 过滤。未证明新建后立即可列出。

整理筛选条件后根目录 `pnpm run ci` 退出 0，Rust 含子进程 262 通过、0 失败、59 忽略，5 组零测试同第 5 轮。TypeScript App 9、Web 17、启动器 6 通过，0 失败、0 跳过。按第 5 轮最后一条宿主命令串行复跑，50 通过、0 失败、4 过滤，265.45 秒，含 22 项范围测试，另有 reopen 子进程两次各 1 通过。重叠结果不累加。

相对 #73，Rust 新增 4001 行、删除 232 行。生产 1982 行，超估算 882，测试 2019 行（CLI 1989、内联 30），超估算 1219，合计超估算 2101 行。增量限同设备恢复复核、Provider 筛选和对应测试，无新存储格式。回退本轮会重新阻断同设备 Default 恢复，保留既有目标和关联，其他限制沿用第 10 轮。

更新 Readiness 和证据索引后，根目录 `pnpm check:repo` 核对 3186 个本地链接与格式通过，53 项统计及受阻状态不变。

## 12. 2026-12-27 macOS 归档图片重授

### 版本与条件

[PR #74 第二项 P2](https://github.com/thundax-lyp/macaron/pull/74#discussion_r5062421918) 对应 8242950447c703f00e3550de4617d3697501ed81。被测提交 85843f0a7ef555e3176163bc269a2cbb314b0c73，crates 树 c233ea428d38409353bae01b7d65844f3552a8d3，CLI SHA-256 为 4dacbe2a014b44541770e749302a7f49de10d327f3b9fe12db5f5c10dc3babf0。沿用[第 10 轮](#10-2026-12-27-macos-首批失败后固定单选)的隔离 Mac 和 Codex 0.180.0 宿主。PRJ-02-03、PRJ-01-01 的 Local 项目归档状态补验，三端预期相同，未替代正式验收。

### 验证与读回

- [archive_local_images](../../../crates/macaron-cli/tests/project/archive.rs) 先备份遮盖项目 Y，再保存 X 的完整原文。X 的一个合成会话含两个不同路径、内容相同的私有 PNG。依次执行 project archive 和 project unarchive，预览和确认分别传入两次 --allow-image。实测每次设备引用代次加一，独立解码仅 X 新增版本，归档标记先设后消，原文和媒体索引与初版一致。X 版本数依次为 2、3，Y 目录不变，旧清单仍可读。
- 两向均测试不传路径、只给一条、额外未入索引路径、用于遮盖项目 Y、确认前改写及删除图片。均退出 1，设备引用、目录和仓库文件不变。另在 Core 的官方 RPC 传输层拦截 fs/readFile 注入断连。授权齐全时命中并拒写，漏项、额外路径和 Y 均未发起图片 RPC。不继承上次授权，不授予额外路径或自动升级遮盖版。
- 在 crates 运行 `cargo test --locked -p macaron-cli --test projects -- scope::archive_local_images --include-ignored --test-threads=1`。修复前 0 通过、1 失败、54 过滤，含授权参数的归档预览退出 2。修复后及补入断连后分别 1 通过、0 失败、54 过滤。根目录 `pnpm run ci` 退出 0，Rust 262 通过、0 失败、60 忽略，5 组零测试同第 5 轮。TypeScript App 9、Web 17、启动器 6 通过，0 失败、0 跳过。按第 5 轮最后一条宿主命令串行执行，51 通过、0 失败、4 过滤，247.70 秒，含全部 23 项范围测试，另有 reopen 子进程两次各 1 通过。重叠不累加。

相对 #73，Rust 新增 4255 行、删除 235 行。生产 2079 行，超估算 979，测试 2176 行（CLI 2146、内联 30），超估算 1376，合计超估算 2355 行。按 CLI 参数、批次与图片读取约束、宿主测试分别复核。回退本轮会再次阻止含本地图片的状态变更，未新增存储格式或持久授权。本轮未单独组合加密仓库、Default 与图片重授，未模拟真实断电，其他限制同第 10、11 轮。

更新 Readiness 和证据索引后，根目录 `pnpm check:repo` 核对 3192 个本地链接及格式通过。53 项统计与受阻状态不变。

## 13. 2026-12-27 macOS 同设备项目入口

[PR #74 第三项 P2](https://github.com/thundax-lyp/macaron/pull/74#discussion_r5062481188) 对应 44f5df13b8d18081e224c72cfe5cbe3c3be6d81d。被测提交 0e48b62308d144f88500081089dab49b6693c80a，crates 树 d705fcdb440eb783819759866f93c8f06db25e20，CLI SHA-256 为 daa0171ffe9624d13ea69b2b94e1315732a07aed4e657112ba2a3693b59c4a8c。沿用[第 11 轮](#11-2026-12-27-macos-同设备-default-恢复)的官方 0.180.0 隔离宿主和样本。PRJ-02-01、PRJ-02-02、PRJ-03-03 补充同设备项目入口，三端预期相同，正式三端未验。

### 场景与读回

- [same_device_default_project 和 same_device_default](../../../crates/macaron-cli/tests/project/default_project.rs) 分别先执行 `restore --project default --map default=<已绑定根目录>` 和指定快照与会话的恢复。项目先行时预览为 prepare。两组分别确认后均关联 verified，再走项目与单条入口均复用该目标，恢复文件相同，仅一条创建记录。独立 thread/read 确认目标项目、cwd、源明确空归属。续写并重启后目标活动列表仅该 ID，归档列表为空，源仓库字节不变。
- same_device_default_moved 将源移入目标项目，项目入口报 relationshipUnknown。same_device_project_moved_elsewhere 在项目预览后将无归属和普通项目成员移入第三项目，RPC 核对新归属。旧确认不能写入，重新预览 Default 报 missingOrUnverifiedSource，普通项目仍报 localMissing。均无恢复确认及恢复意图，源仓库不变。

### 执行与边界

在 crates 执行 `cargo test --locked -p macaron-cli --test projects -- scope::same_device_ --include-ignored --test-threads=1`。修复前 1 通过、3 失败、53 过滤，项目先行得到 localMissing，单条先行后项目入口无确认，另有样本提前绑定空项目使动态备份部分完成。将第三项目绑定移到备份后，修复源归属判断，再补目标同 ID 拒绝，各跑一次，均 4 通过、0 失败、53 过滤。

根目录 `pnpm run ci` 退出 0，Rust 262 通过、0 失败、62 忽略，5 组零测试同第 5 轮。TypeScript App 9、Web 17、启动器 6 通过，0 失败、0 跳过。按第 5 轮最后一条宿主命令串行复验，53 通过、0 失败、4 过滤，251.05 秒，含 25 项范围测试，另有 reopen 子进程两次各 1 通过。重叠不累加。

相对 #73，Rust 新增 4335 行、删除 237 行。生产 2097 行，超估算 997，测试 2238 行（CLI 2208、内联 30），超估算 1438，合计超估算 2435 行。增量限项目恢复成员判断、对应测试与文证。回退本轮会再次阻断同设备 Default 项目入口，保留既有映射和恢复记录，其他限制同第 10～12 轮。

更新 Readiness 和索引后，根目录 `pnpm check:repo` 检查 3198 个本地链接及格式通过，53 项统计及受阻状态不变。

## 14. 2026-12-27 macOS 移空后的归档状态

[PR #74 第四项 P2](https://github.com/thundax-lyp/macaron/pull/74#discussion_r5062530318) 对应 bf13b080540779770ad77a8a0abca6d7af1cbae6。被测提交 46ebbce6634aacda78d69d18613326134b375928，crates 树 3ba818c23abd17776f4ce997abb26b6c6008f947，CLI SHA-256 为 94ffcafde04b11073ee3364e4e6979eedec9358f0a8c7f5fa9935e0978e8727c。沿用[第 10 轮](#10-2026-12-27-macos-首批失败后固定单选)隔离环境、官方 0.180.0 宿主与最终扫描故障注入。PRJ-01-01、PRJ-02-03、PRJ-03-01～02 补充移空后显式归档、取消归档与恢复预览。三端预期相同，正式三端未验。

### 样本与独立读回

- [empty_archive](../../../crates/macaron-cli/tests/project/archive.rs) 分别使用遮盖普通项目和原文 Default。未备份的空项目不能归档。备份后将唯一成员移到另一已绑定项目，仅选来源归档拒绝，仓库字节不变。双选备份后解码两侧清单，移出侧为空，原成员仅在接收侧。临时移走合成仓库中的空清单，归档无确认且未改写仓库，随后复原。通用 Backup、Sync 零成员日志意图均返回 InvalidIntent。
- 两组分别执行 project archive、project unarchive。预览 selected 与 members 都为 0。取消后旧确认不可发布。最终 RPC 复核断连时日志追加提交意图与失败，设备引用及目录未推进。仅在隔离副本的应用日志去掉末条失败帧模拟结果未知，继续拒绝确认，日志、仓库字节不变。还原失败记录后旧答复不能发布，取得不同的新确认才成功。
- 每次仅推进一个代次，读回一条状态版本，目标项目版本数依次为 3、4，成员仍为空，归档状态先设后消，批次覆盖及回执 ID 匹配，接收项目目录不变。重复答复返回同批次，重复设置与双选备份无变化。单独备份空项目无确认。归档后默认恢复预览退出 1，取消后退出 0，显式纳入两次均报告 empty。重复操作后日志与仓库字节不变，前两版清单不变。

### 验证与限制

在 crates 执行 `cargo test --locked -p macaron-cli --test projects -- scope::empty_archive --include-ignored --test-threads=1`。修复前 0 通过、1 失败、57 过滤，零成员预览无确认。修复后首跑及增加原文、缺件、失败与未知结果后复跑各 1 通过、0 失败、57 过滤。

根目录 `pnpm run ci` 退出 0，Rust 262 通过、0 失败、63 忽略，5 组零测试同第 5 轮。TypeScript App 9、Web 17、启动器 6 通过，0 失败、0 跳过。按第 5 轮最后一条宿主命令串行复验，54 通过、0 失败、4 过滤，257.18 秒，含 26 项范围测试，另有 reopen 子进程两次各 1 通过。重叠不累加。

相对 #73，Rust 新增 4605 行、删除 239 行。生产 2203 行，超估算 1103，测试 2402 行（CLI 2372、内联 30），超估算 1602，合计超估算 2705 行。可按目录与成员范围、Local 专用日志身份、恢复筛选及专项回归复核。回退会再次阻断移空后的状态变更，须保留已有日志与快照，不将未确认的枚举缺失当作移空。本轮未模拟真实断电或稳定漏扫，其他限制沿用第 10～13 轮。

更新 Readiness 和索引后，根目录 `pnpm check:repo` 检查 3205 个本地链接及格式通过，53 项统计及受阻状态不变。

## 项目范围与独立包回归拆分

2026-12-29，REQ=NONE。仅整理现有 CLI 回归，保留旧父模块。基线 `7bbb7d38389886c31f627db223e2424f415e47f7`，被测 crates 树 `1b9b0cb33040547cc6e441159e7fd7703ffea88b`。macOS arm64，pnpm 12.15.0，LA03_CODEX 指向官方 0.180.0 原生宿主。隔离 CODEX_HOME、临时 Local、合成项目和会话，模型请求使用回环服务。

- 对照迁移前后 55 个顶层函数，除辅助函数可见性外，函数体及测试属性一致。release 的 projects 测试程序用 `--list` 读回 33 项，项目范围 28 项、独立包 5 项，无遗漏或重复。
- 首次误将常规用例 single_pack_legacy 传给专项入口，报未知专项用例，执行 0 项。改用 `pnpm test:extended` 传入 `offline::restore::scope::` 和 `offline::restore::single::` 下全部 32 个 ignored 完整名称，32 通过，0 失败，0 阻塞。
- [同机恢复](../../../crates/macaron-cli/tests/project/default_project.rs)和[移动](../../../crates/macaron-cli/tests/project/movement.rs)按预期读回宿主线程与项目归属，移走后拒绝恢复，未留下写入意图。[批次重试](../../../crates/macaron-cli/tests/project/batch_retry.rs)覆盖中断、切换范围及两种发布顺序，缺失原文时目标线程返回 queryOnly、prepared=false，无确认。
- [独立包导出](../../../crates/macaron-cli/tests/backup/package.rs)确认提示包含“接收者可直接读取”。[交叉导入](../../../crates/macaron-cli/tests/restore/import.rs)按两种顺序核对正式恢复和独立包复用目标，读回线程 ID 与创建、注入次数。未执行 Linux、Windows 或正式三端验收，不改变需求状态。
- 同一 release 测试程序执行 `--exact offline::restore::single::single_pack_legacy`，1 通过、106 过滤。迁移范围共 33 项通过。根目录 `pnpm check:rust` 和 `pnpm build:rust` 通过。`pnpm test:rust` 按调度要求在 web 测试目标中止，退出 130，已结束的目标合计 14 通过、0 失败、2 忽略。全量结果待 GitHub CI。
