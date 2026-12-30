# SEL-03 已授权来源集合与同步预演

[来源选择](../../10-requirements/REQUIREMENTS.md#req-sel-03) · [首次协调](../../10-requirements/REQUIREMENTS.md#req-syn-01) · [接口](../../20-interfaces/INTERFACE.md#local-来源管理与同步预演) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

macOS 明文 Local 开发验证覆盖来源管理和只读预演。正式验收受阻。预演没有执行计划，也没有创建共同版本或删除依据。

| 场景编号 | 已验证范围 | 验收状态与缺口 |
|---|---|---|
| <a id="sample-sel-03-01"></a><a id="sample-sel-03-02"></a><a id="sample-sel-03-03"></a>[SEL-03-01](../READINESS-SELECTION.md#old-sel-03-01)、[SEL-03-02](../READINESS-SELECTION.md#old-sel-03-02)、[SEL-03-03](../READINESS-SELECTION.md#old-sel-03-03) | [默认、固定与拒绝](#逐项实测) | 受阻，缺正式协调、双平台及完整业务入口 |
| <a id="sample-sel-03-04"></a><a id="sample-sel-03-05"></a>[SEL-03-04](../READINESS-SELECTION.md#old-sel-03-04)、[SEL-03-05](../READINESS-SELECTION.md#old-sel-03-05) | 新发现、排除、无来源与读取失败 | 受阻，未跑调度器和正式发布 |
| <a id="sample-sel-03-06"></a><a id="sample-sel-03-07"></a>[SEL-03-06](../READINESS-SELECTION.md#old-sel-03-06)、[SEL-03-07](../READINESS-SELECTION.md#old-sel-03-07) | 策略读回、预演撤权、数据集切换 | 受阻，未把新策略接入历史和固定快照 Restore。原有[切换证据](CFG-01-VERIFICATION.md#local-加入与切换-2026-12-26)保留 |
| <a id="sample-syn-01-01"></a>[SYN-01-01](../READINESS-SYNC.md#old-syn-01-01) | 单设备空库、首次、已备份和续写预演 | 受阻，无正式双向协调及删除验收 |

## 2. 2026-12-28 macOS Local 开发验证

### 版本与验证条件

- 基线 `ba30a074ff8e6c522f39241ef9063297f651be03` 加本轮 Rust 修改，crates Git 树为 `948f2ed0a8d675fcfcd01ab7ab3c74367f993023`。macOS 26.5.1 arm64，Cargo 1.99.1，pnpm 12.15.0，官方 Codex 0.180.0 原生程序。TEST-03、TEST-15、TEST-17、TEST-37 的局部断言。
- [专项用例](../../../crates/macaron-cli/tests/sources/authorization.rs) 经真实 CLI 配置、绑定和发布，独立 HOME、CODEX_HOME、项目根与身份。最多四台合成设备共享同一 Local 库，另有独立空库。官方 App Server stdio 开启 experimentalApi，模型使用回环合成响应。项目、线程和轮次仅经 RPC 产生和读取。业务 RPC 走受信签发的 DataServer 环回 TCP。
- 操作前后对照整个 .macaron 的路径、长度和内容摘要及 Local 仓库字节。来源管理写入另起 CLI 进程用 device list 读回，撤权另用 Policy 重开。线程集合通过 thread/list 读回。对照不读取 Codex 内部文件。

### 执行与复跑

在根目录使用临时 CODEX_HOME。LA03_CODEX 指向官方原生可执行文件。执行 pnpm check:rust、pnpm build:rust、pnpm test:rust，结束后进入 crates 执行下列命令。用例独立建库并在退出时清理临时样本。

```sh
cargo test --locked -p macaron-cli --test projects sel03 -- --ignored --test-threads=1
```

串行专项 7 通过，0 失败，0 忽略，67 项被过滤。CLI SHA-256 为 `854017aa59b53d6496fbc04eccf138c15d8445f9d55ff6789ac497e7f2d5c4da`，projects 测试程序为 `8511c4f711030d79a06fa11226bfb72965e23abc6712d6745bf6f02f68dafda9`。

### 逐项实测

| 场景 | 预期及实测 | 证据入口 |
|---|---|---|
| SEL-03-01、04 | A 授权 B、C 并排除 C，默认仅 B。随后 D 发布，待授权只列 D，预演没有 C、D 会话。纳入 C 并授权 D 后下一次默认为三台，原固定选择仍为两台 | multiple_peers |
| SEL-03-02、03 | B、C、B 去重后仅两台，指定 B 的项目不出现 C 的项目和会话。混入本机、未知、排除、未授权或重名来源退出 1。RPC 空数组、null、错误项目和确认字段均拒绝，重复 UUID 与 CLI 结果一致 | multiple_peers、service_boundaries |
| SEL-03-05 | 首次无其他来源返回 noOtherDevices，全部排除返回 allExcluded。移除 B 引用退出 1，sourceUnavailable 且 changed=0。损坏快照时未授权或排除不参与，选中后退出 1，未泄露线程 ID | single_device、multiple_peers、failed_reads_and_lock_contention |
| SEL-03-06、07 | 干跑不改配置。取消、旧问题、重放及锁竞争均不新增许可。排除后 allows 为真且 participates 为假，撤权后两者均拒绝。include 不恢复授权。换库为空，切回保留原授权 | policy_and_preview、failed_reads_and_lock_contention |
| SEL-03-03、06 | 专属 Sources 连接确认，跨连接、重放和越权方法拒绝。另启 CLI 读回授权，取消撤权保留原集合。SyncPreview 绑定单项目，Both 无权调用 | service_boundaries |
| SYN-01-01 | 双空零变化，本机一条拟发布。原文发布后观察一致一条，续写后拟更新。普通项目和 default 同选共两条，按名称收窄到普通项目。预演不包含正文，正式 sync 拒绝 | single_device、changed_and_default |
| SEL-03-06 | 在合成库显式恢复并续写，撤销来源后仅预演目标项目，来源为空，关联线程暂停 dependencyReview，changed=0 | imported_dependency |

### 限制与复验

首次两项和扩展后四项专项通过。扩展 RPC 用例时首次编译因测试连接辅助函数不可见报 E0624，修正可见性后通过。六项并行于同目录构建时五项通过，一项在启动 CLI 时报 Malformed Mach-o file，保留失败记录，不计为通过。后续将构建与专项串行，加入关联来源保护，重新核对最终产物。

本轮不验证 Git、S3、加密 Local、双平台、调度器、真实账户和正式同步。Linux 专项应使用相同业务断言。未执行其他默认忽略专项和整套跨端矩阵。授权策略接口可供 Restore 复用，既有固定快照读权限及历史入口的全链路撤权尚未覆盖。枚举不完整、缺映射、需核实关联或无共同版本不能推断删除。

### 工程检查

根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 退出 0。Rust 汇总 258 通过（含 publication::reopen 子进程 1 项），0 失败，88 忽略，App Server 库与 CLI 主程序单元目标及三个文档目标零测试。上列 7 项专项单独执行两次均通过，计数不累加。下游 pnpm check:ts、pnpm build:ts、pnpm test:ts 退出 0，31 通过，0 失败，跳过 AUT-01 Chromium 一项。pnpm check:repo 核对 3407 条本地链接和格式通过。

## 3. 2026-12-28 整合恢复预览复验

本轮结论沿用上表的条件与限制。以主线 `fdd2bed892b875b070f664ef63356fb3dd58cf0a` 整合 `cdb6738b1a8594bc9b68f22c8ab42d2623ebe0d3`，保留 RestorePreview 独立锁和分页，限制两项新方法的响应帧。被测 crates 树 `d518a8d4beb8ec664bd9448b0cb434c0906d1b3a`。CLI SHA-256 为 `8d860d1aca69494f37e3441cd6344ac7e7bf33f20dc82f6dbdb4a7ea7154db33`，projects 为 `67013a213625f23165c6ed214655554eb08e148dd1a0952086ee04a88655f71c`。

同一 macOS 环境按第 2 轮步骤复建独立样本。根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 均退出 0，259 通过（含 1 项子进程），0 失败，88 忽略，零测试目标仍为上述 5 个。pnpm check:ts、pnpm build:ts、pnpm test:ts 均退出 0，31 通过，0 失败，Chromium 跳过 1 项。进入 crates 后串行执行以下专项。

```sh
cargo test --locked -p macaron-cli --test projects -- sel03 data_rpc::independent offline::restore::project_plan --ignored --test-threads=1
```

9 通过，0 失败，0 忽略，65 过滤。第 2 轮 7 项全部重跑，实测与逐项记录一致。另两项按 [RST-01 整合前断言](RST-01-VERIFICATION.md#7-2026-12-28-分页与来源隔离复验)复验，固定快照分页拼接、默认推进后旧游标拒绝、撤权及指定副本失效不回退均通过。业务连接逐帧检查不超过 65536 字节。未单独构造超长来源管理回执和超长同步计划，不作大规模容量结论。

## 4. 2026-12-28 首轮自审返修

静态自审范围为 `fdd2bed892b875b070f664ef63356fb3dd58cf0a` 至 `931928997e7d335956f7d7258dbe645a89bc240f`。自审不通过，前轮证据未覆盖下表四项。结束审查后在相同基线的任务分支修复，重新执行开发验证。被测 crates 树为 `08f00bdb0c4ee9464325523a0eb3538e9bcd2c17`。平台、依赖、隔离和无写入对照同第 2 轮。

| 场景与发现 | 修复与实测 | 独立对照 |
|---|---|---|
| SEL-03-01、SYN-01-01 已引入的 Default 再次拟引入 | restored_default_is_not_new 在引入前看到 restore，显式映射到普通项目后目标 ID 不同。保留授权全量及单选 default 都按已保存关联暂停来源项，dependencyReview、changed=0 | 两次预演前后官方线程集合、Local 文件内容和本机配置一致 |
| SEL-03-02、SYN-01-01 移动误判为新增 | project_moves 通过 thread/metadata/update 将线程从 P 移到 Q。单选 Q 只有一个 moveNeedsBoth，不披露 P。选两端或全量只有一个 moveReview，未拆成缺失与新增 | 每轮核对项目 ID、移动项数量、暂停原因和仓库字节 |
| SEL-03-02 无关移动阻断独立项目 | project_moves 另在隔离测试库封存带 P、Q 待处理移动的目录，不改版本成员。单选 R 返回原线程 unchanged | 故障样本只验证读取，不证明产品能产生该故障。独立读回配置、原生线程集合与测试库保持不变 |
| SEL-03-05 归档暂停掩盖其他来源损坏 | archived_and_broken_in_both_orders 用同一空库的独立副本真实发布和归档两个 Default 分支，组合只读样本。完好时两个暂停，分别移去一个完成标记，两种顺序均退出 1，保留另一设备的 incompleteOrArchived 与损坏设备的 observationFailed，changed=0 | 各轮对照损坏库字节，复原标记后全部文件相同，目标线程仍为空 |

首次构造两个 Default 样本时误用动态全选，同时选中了空普通项目，备份部分发布退出 1。首次组合 8 通过、1 失败，另测归档样本 0 通过、1 失败。改用显式 default 重新建库，两项复跑通过。未改变产品备份判断。

### 返修执行与结果

根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 退出 0。Rust 汇总 259 通过（含 1 项子进程），0 失败，91 忽略，零测试目标同第 2 轮。pnpm check:ts、pnpm build:ts、pnpm test:ts 退出 0，31 通过，Chromium 跳过 1 项。进入 crates 运行下列专项，13 通过、0 失败、0 忽略、64 过滤。包含第 3 轮的全部 9 项、新增 3 项及原有 move_both。覆盖前表断言，未覆盖范围沿用第 2、3 轮。

```sh
cargo test --locked -p macaron-cli --test projects -- sel03 data_rpc::independent offline::restore::project_plan offline::restore::scope::move_both --ignored --test-threads=1
```

CLI SHA-256 为 `a7473464fa636aecb4665999adf5ee9e19f75dc6023f59c5838f4ea23e87b7d2`，projects 为 `aaa87d1151c32fced8bf4127e88c05e390faaa0747bd11ac3e06451d81fca9e7`。

## 5. 2026-12-28 项目差异与范围复验

对 `36405c9ef580560fd9c8581a6a918078e6304146` 复审确认第 4 轮四项修复，另发现只改项目资料、未绑定空项目和无关清单损坏三项问题，复审不通过。返回开发阶段后补测下表。相同主线，macOS 和隔离条件同第 2 轮。返修被测 crates 树为 `829033d32982c5c4d381c59c15b1044e0c6641f4`。

| 场景 | 正反向预期与实测 | 读回 |
|---|---|---|
| SYN-01-01 项目元数据 | project_rename 在原文备份后首次预演 changed=0。官方 project/update 只改项目名，再预演 changed=1，原因为 projectMetadataChanged | 两次预演后仓库内容、配置和线程集合不变。随后确认正式备份，快照 ID 改变且从新清单读回新名称，第三次预演 changed=0 |
| SEL-03-02、05 未选清单损坏 | isolated_manifest_and_empty_mapping 只破坏 P 的最新清单。固定 Q 的已知成员仍为 unchanged，选 P 退出 1。原生会话从 P 移到 Q 后再单选 Q，无法确认原归属项为 ownershipUnknown，changed=0 | 每次对照配置、损坏库字节，移动前另核对线程集合。还原 P 后与最初仓库逐文件一致。正式读取沿用严格目录校验 |
| SEL-03-01、02 未绑定空项目 | 还原后同时确认备份 P、Q，P 最后一个成员已移出。另一台合成设备加入该库并授权来源，固定 P 返回 threads=0、skipped=1，唯一动作 pause，原因为 mappingRequired | 预演前后仓库、配置不变，目标原生线程集合仍为空 |

### 复验命令与结果

第 4 轮根目录 Rust 与 TypeScript 检查、构建、测试命令均退出 0，Rust 259 通过（含 1 项子进程），0 失败，93 忽略，零测试目标同第 2 轮。TypeScript 31 通过，Chromium 跳过 1 项。进入 crates 执行以下命令，16 通过、0 失败、0 忽略、63 过滤。含第 4 轮全部 13 项、新增 2 项与 move_last_member_and_restore。正式验收限制不变。

```sh
cargo test --locked -p macaron-cli --test projects -- sel03 data_rpc::independent offline::restore::project_plan offline::restore::scope::move_both offline::restore::scope::move_last_member_and_restore --ignored --test-threads=1
```

CLI SHA-256 为 `9b4761a534b565be4d7bae894008af997dc7d856f7cb8c7036ad319af645b0d9`，projects 为 `b5b19864781b60938346b1d07ad861ff2c8cfa3cd49108e69399bcae49ca7790`。

## 6. 2026-12-28 原生信任整合复验

主线 `34406468c0d8b576b6e52933c318bf438200a451` 整合第 5 轮 `d456d47f2066a8637b01ff8abd36fb40b767ee1f`。共享测试入口同时保留 SEL-03 与原生信任用例。被测 crates 树 `ade8d2242ae6b0cc0c4014887c95396fed06b7bc`。环境、样本、预期、读回及验收限制见第 2～5 轮。CLI SHA-256 为 `099071f6c70114a70858065837b10d2ad33abb98f2da585cee8d6979d40d8949`，projects 为 `e1bdcf03bb1d9dd0158ee65713c4a5c6626c17c7a70795cf064808063d98e858`。

根目录 pnpm check:rust、pnpm build:rust、pnpm test:rust 和对应的 :ts 命令均退出 0。Rust 259 通过（含 1 项子进程），0 失败，96 忽略，零测试目标同第 2 轮。TypeScript 31 通过，Chromium 跳过 1 项。进入 crates 后执行下列专项。

```sh
cargo test --locked -p macaron-cli --test projects -- sel03 data_rpc::independent offline::restore::project_plan offline::restore::scope::move_both offline::restore::scope::move_last_member_and_restore offline::restore::scope::default_trust_retry offline::restore::native_trust --ignored --test-threads=1
```

18 通过、0 失败、0 忽略、64 过滤。SEL-03 的 12 项及原有 4 项回归全部重新执行，实测同前表。另核对两条原生信任路径。native_trust 未放宽原生配置。default_trust_retry 拒绝未信任的首次目标后可换安全路径继续，未提前固定目标。仍未验证正式同步，未跑全套忽略专项。

## 7. 2026-12-28 混合来源故障复验

第三轮静态自审发现 f861603 在分支不可读时遗漏其余来源的暂停原因。SEL-03 返修沿用第 6 轮环境、合成样本及全部命令，crates 树 `150b2857c8067afd8075c187088f4def14a64186`。CLI 与 projects 测试程序 SHA-256 分别为 `6c3bc7ce9809746f733ed85e55aeb4d52d03811fc350051a8d89c7b260aa8037`、`0de3f105b2553ffb0412e928c79bbf1bf10ce44d6c4a8f4c8a1fb860fa34e264`。

扩展 archived_and_broken_in_both_orders。两个已授权来源轮流缺失分支引用，另一方分别为已归档、完成标记缺失。预期并实测四次 sync --dry-run --project default 均退出 1，缺失分支的设备返回 sourceUnavailable，另一设备分别返回 incompleteOrArchived 或 observationFailed，两行均为 pause，changed=0。逐次独立比对配置和 Local 仓库文件内容均未变化，恢复故障样本后仓库与原样本一致，本机会话仍为空。

Rust 和 TypeScript 检查、构建、测试均退出 0。Rust 259 通过（含子进程 1 项），0 失败、96 忽略、5 个零测试目标。TypeScript 31 通过、0 失败、Chromium 跳过 1 项。第 6 轮串行专项 18 通过、0 失败、0 忽略、64 过滤。其余断言与限制同第 6 轮，未执行正式同步或产品验收。

## 8. 2026-12-28 显式来源与业务 RPC 复验

第四轮静态自审发现 a045cb1 在显式选择时提前拒绝分支缺失的已授权 UUID。SEL-03 沿用第 6 轮环境、命令与第 7 轮混合故障样本。初修 crates 树 `2db2a970699a65ef68e675a1fcacb7de2c8afc7b` 的常规 Rust、TS 检查构建测试通过，专项 17 通过、1 失败、64 过滤。显式 CLI 已与默认结果一致，但 archived_and_broken_in_both_orders 为 default 签发 SyncPreview 时被既有 Binding::pin 拒绝（PermissionDenied）。未放宽既有 Binding，改为仅此预演权限单独固定 Default 策略及目标。

最终 crates 树 `04ae654af6b2903405b4bb15c34e719c36711f8b`，CLI 与 projects 程序 SHA-256 分别为 `1a161225a96c709ee61b700927bcb51bffbcbc84c2f7601490eb8382a391bed5`、`4dc3918d827abb0d03950e9bc508b7fb92fbe45662618fa5d0a86e4ca728ee3e`。在 crates 运行 `cargo test --locked -p macaron-cli --test projects archived_and_broken -- --ignored --test-threads=1`，1 通过、81 过滤。重新运行第 6 轮全部命令。Rust 和 TS 检查、构建、测试退出 0，Rust 259 通过（含子进程 1）、0 失败、96 忽略、5 个零测试目标。TS 31 通过、0 失败、Chromium 跳过 1。专项 18 通过、0 失败、0 忽略、64 过滤。

预期与实测一致。四组故障各追加两次 --from 指定两个 UUID 的 CLI 调用及同一项目 SyncPreview 的 sourceDeviceIds 数组调用。CLI 退出 1，RPC success=false，data 均等于第 7 轮默认选择结果，逐设备保留 sourceUnavailable 和 incompleteOrArchived 或 observationFailed，changed=0。独立读回配置和仓库文件内容未变，官方 RPC 读回本机会话仍为空。Default 预演连接调用 Sources 被关闭，独立连接在排除一台设备后再调用预演被拒绝。限制沿用第 6 轮。相对 3440646 新增生产 1134 行（超估算 4 行）、测试 863 行，共 1997 行。

## 9. 2026-12-28 采集来源与移动复验

第五轮静态自审发现 ffd25e2 的 Default 未核对本机已有批次的来源指纹，且移动原项目单选缺少两端提示。SEL-03、SYN-01 沿用第 6 轮环境、隔离和命令。crates 树 `b3e074ca886638f11e99ab4031d5a6b60e0b434c`，CLI 与 projects 程序 SHA-256 分别为 `3370ba5b97293c6bb06027c7cc680ac07b016e19a106006a98e77e24d2825921`、`319040603f1f81bbf3c2d985042d4d5c917490c6803163029a3854044d586d5d`。

在 crates 执行 `cargo build --locked -p macaron-cli` 和 `cargo test --locked -p macaron-cli --test projects -- sel03::source_switch sel03::project_moves --ignored --test-threads=1`，2 通过、81 过滤。再执行第 6 轮全部命令。两种语言检查、构建和测试均退出 0。Rust 259 通过（含子进程 1）、0 失败、97 忽略、5 个零测试目标。TS 31 通过、0 失败、Chromium 跳过 1。串行专项 19 通过、0 失败、0 忽略、64 过滤。

- source_switch 使用两个各有一条无归属会话的合成来源。A 完成 Default 原文备份并读回 unchanged=1，保留配置和存储切换至 B 的 CODEX_HOME。按预期 CLI 退出 1，业务 RPC success=false，均只给出 sourceMismatch 暂停项，changed=0，未带任一会话 ID。切回 A 后结果恢复一致。独立读回配置、仓库内容及两侧官方会话列表均未变化。
- project_moves 将已发布会话从原项目移入新项目。原端单选按预期只提示 moveNeedsBoth，changed=0，不显示目标 ID。新端单选同样提示两端且隐藏原项目 ID。双选与全选均仅为移动会话返回一项 moveReview，独立项目仍可比较。读回配置、仓库文件与原生会话列表未变。

相对 3440646 新增生产 1198 行（超估算 68 行）、测试 910 行，共 2108 行。沿用第 6 轮限制，未执行正式同步及产品验收。

## 10. 2026-12-28 普通命令行来源提示复验

第六轮静态自审发现 a225aa1 的普通 CLI 将来源不符显示为空会话。SEL-03、SYN-01 使用第 9 轮相同样本及第 6 轮全部命令。crates 树 `ebb74ec69cb979b5d5964fe8a54701c61df19820`，CLI 和 projects 程序 SHA-256 分别为 `e80a5f1517b462f85e33c4c0ce95297acc79cdf85b7a341a4d24d8d3cf24dbb1`、`8c6bd7ba90fed11ef134720165c9b6ad1eec3d749003f5d94331453919e3f9e8`。

扩展 source_switch，切换后直接运行 `macaron sync --dry-run`。预期与实测均退出 1，标准错误为空，标准输出仅为“同步预演暂停，当前采集来源与已有批次不一致。请核对 CODEX_HOME。”未出现空范围或会话内容。JSON、RPC、切回后的正常结果、配置与 Local 文件以及两侧原生会话独立读回均同第 9 轮。

Rust 和 TS 检查、构建、测试均退出 0。Rust 259 通过（含子进程 1）、0 失败、97 忽略、5 个零测试目标。TS 31 通过、0 失败、Chromium 跳过 1。专项 19 通过、0 失败、0 忽略、64 过滤。限制同第 9 轮。相对 3440646 新增生产 1203 行（超估算 73 行）、测试 921 行，共 2124 行。

## 11. 2026-12-28 首次预演并发移动复验

第七轮静态自审发现 3301612 首次采集同一会话可能在两个项目重复拟发布。SEL-03、SYN-01 沿用第 6 轮隔离及命令。crates 树 `2f1ca7163810764002beff329f751b3d17d9c101`，CLI 与 projects 程序 SHA-256 分别为 `3a6a34eb59c16fd22c841bb69b85b4d391a2d81318d89360bacc881982be06cf`、`13740e9e36fd8d5bd0e2974fa022bb0b046235923c93a7ace03de8f5769cc99b`。

在 crates 以 `cargo test --locked -p macaron-cli --test projects -- sel03::first_move sel03::source_switch sel03::project_moves --ignored --test-threads=1` 调试合成样本。初版 2 通过、1 失败、81 过滤。单跑 first_move 换独立连接后仍 1 失败、83 过滤，目标项目开始采集后才移动触发 observationFailed。改为在第一项采集后的附件查询时由独立连接执行唯一一次 thread/metadata/update，单跑 1 通过、83 过滤。最终加入附件查询计数后执行第 6 轮全部命令。

- 首次备份前，稳定归属下 CLI 预演两个项目仅拟变更 1 项。Core 预演经官方 RPC 真实采集，在两个项目之间分别移动到所选第二项目或未选第三项目。两例按预期分别观察到 2 和 1 次附件查询，均 success=true、threads=1、skipped=1、changed=0，仅一条会话暂停 ownershipUnknown，不含第三项目的同步 ID 或原生 ID。
- 使用新连接 thread/read 确认归属只发生样本指定的移动，独立读回原生会话 ID 与归档状态、配置和仓库内容均无变化。归属复核不保证原生跨项目原子快照，正式执行仍须重查。
- Rust、TS 检查、构建、测试均退出 0。Rust 259 通过（含子进程 1）、0 失败、98 忽略、5 个零测试目标。TS 31 通过、0 失败、Chromium 跳过 1。专项 20 通过、0 失败、0 忽略、64 过滤。其余限制同第 9 轮。相对 3440646 新增生产 1231 行（超估算 101 行）、测试 1024 行，共 2255 行。

## 12. 2026-12-28 归属复核断线复验

第八轮静态自审发现 f5f4b33 未区分已观察到移动与归属读取错误。SEL-03、SYN-01 沿用第 6 轮隔离和命令，crates 树 `bdb42d4b4327cec5d853e8f706414ae0c288f294`，CLI 与 projects 程序 SHA-256 分别为 `1a5a62c7c17f8fcf6ef702216848f5a08fe4ce5e79df005327992860486ed1e0`、`d4aa9fe41db6abc323187e67995374f8782b616e9553b6134f39524e42e2663d`。

在 crates 运行 `cargo build --locked -p macaron-cli` 和 `cargo test --locked -p macaron-cli --test projects -- sel03::first_move sel03::final_owner_disconnect sel03::project_moves --ignored --test-threads=1`，3 通过、82 过滤。Unix 合成样本向官方 App Server 透传请求，在附件查询之后的定向 thread/list 复核处断开输入。真实 CLI sync --dry-run --project 指定单项目并输出 JSON，按预期退出 1，success=false、changed=0，唯一动作是该会话的 ownershipUnknown 暂停。恢复连接后再次预演退出 0、changed=1。独立读回配置、仓库文件及官方会话 ID 与归档状态均未变化。第 11 轮两种实际移动仍 success=true 且只暂停一次。

再运行第 6 轮全部命令。Rust 与 TS 检查、构建、测试均退出 0。Rust 259 通过（含子进程 1）、0 失败、99 忽略、5 个零测试目标。TS 31 通过、0 失败、Chromium 跳过 1。专项 21 通过、0 失败、0 忽略、64 过滤。沿用第 11 轮限制，断线样本仅 macOS 实测。相对 3440646 新增生产 1250 行（超估算 120 行）、测试 1077 行，共 2327 行。

## 13. 2026-12-28 恢复关联兼容与搜索整合复验

第九轮静态自审发现 2d93857 未识别旧版数组。SEL-03、SYN-01 整合 #88 基线 `a7c8cb5a0145a7b80991de0b3d8cc891ecb1818c`，沿用第 6 轮隔离。crates 树 `508042c47fc9c9e6ab7ebd3aa3471f734efa8816`，CLI 与 projects 程序 SHA-256 分别为 `f96ed8afc2b4907d2105a42ddaa444798210fcffb68ba3afd3c6ef4e9e961f60`、`0e5a7d4aff1ab54cfb6f57a47f3c45f13afe230c1c98ead4c38db508c1864603`。

进入 crates 执行 `cargo build --locked -p macaron-cli` 与 `cargo test --locked -p macaron-cli --test projects -- sel03::restored_default sel03::imported_dependency --ignored --test-threads=1`。首次 1 通过、1 失败、83 过滤，直接恢复后未观察到预期的双端暂停。保留首次恢复后原来源暂停和零拟变更的独立断言，再经官方 thread/resume 和合成续写建立可观测目标，重跑 2 通过、83 过滤。双端结果只对应续写后状态。

- restored_default_is_not_new 按已有恢复 restart 样本切换 v2 和合法旧数组，同步调整 ready，旧格式移除 handed。两者均如预期对原来源和本机新目标各给一项 dependencyReview 暂停，独立会话拟发布，全部和单选独立项目均 changed=1。未知版本、截断旧数组、ready 目标错配分别退出 1、changed=0 且 observationFailed。逐次独立读回配置、恢复记录、仓库文件及原生会话 ID 和归档状态均未变化。未将关联作为读取许可。
- 根目录 pnpm check:rust、build:rust、test:rust 及对应 TS 命令均通过。Rust 264 通过（含子进程 1）、0 失败、99 忽略、5 个零测试目标。TS 31 通过、0 失败、Chromium 跳过 1。在 crates 运行下列整合专项，23 通过、0 失败、0 忽略、62 过滤。覆盖前轮 21 项及 restart、encrypted_restart，保留 #88 的 data_rpc::independent 搜索检查。加密重启回归不代表加密来源管理验收。正式同步、跨平台与产品验收仍未执行。

```sh
cargo test --locked -p macaron-cli --test projects -- sel03 offline::restore::restart encrypted::encrypted_restart data_rpc::independent offline::restore::project_plan offline::restore::scope::move_both offline::restore::scope::move_last_member_and_restore offline::restore::scope::default_trust_retry offline::restore::native_trust --ignored --test-threads=1
```

相对 a7c8cb5 新增生产 1291 行、测试 1143 行，共 2434 行。生产超估算 161 行、总计超 34 行，保留完整的故障和整合回归。

## 14. 2026-12-28 关联回执缺失复验

第十轮静态自审发现 7c9e7fe 仅以 created 为入口，无法拒绝缺失该回执的恢复记录。SEL-03、SYN-01 使用第 13 轮样本、环境和全部命令，crates 树 `35464bb613e17f8de4864bed75bc9829bdafb979`。CLI 与 projects 程序 SHA-256 分别为 `06611c8d9c31d8fc89618383e9d4e132fa087b1210d3ddaa8a60e73fe33aeaae`、`5eb7ddda8f3b2e421d00e15c8d37ce650b3a7681cf63e7f00d20a5289958ddb2`。

restored_default_is_not_new 在合法旧数组和 v2 下分别移除 created、ready 或关联文件，六次 Default 单选预演按预期退出 1，changed=0，仅返回 observationFailed 暂停项。逐次独立读回配置、残余关联文件、Local 仓库及官方会话 ID 与归档状态均未变化，每次样本还原后比对完整关联文件。正常记录下的关联暂停和独立项目拟发布均与上轮一致。

先运行第 13 轮两项专项，2 通过、83 过滤。再执行 Rust 与 TS 检查、构建、测试，全部退出 0。Rust 264 通过（含子进程 1）、0 失败、99 忽略、5 个零测试目标。TS 31 通过、0 失败、Chromium 跳过 1。整合专项 23 通过、0 失败、0 忽略、62 过滤。限制同第 13 轮。相对 a7c8cb5 新增生产 1311 行、测试 1162 行，共 2473 行，生产超估算 181 行，总计超 73 行。

## 15. 2026-12-28 未绑定来源关联复验

第十一轮静态自审发现 e9bed82 未在本机未绑定的来源项目核对恢复关联。SEL-03、SYN-01 使用第 13 轮环境与全部命令，crates 树 `241f36697cdfcb3144144b7f31bbed4525a2fcf6`。CLI 与 projects 程序 SHA-256 分别为 `82e536041f5cfaad1a36f72170b148df36d91b06271e2395bc8f1abceddad42f`、`6a476b1308d05cc40f8e5abf3222db13f765ae79eaac57a0c87841e57b8a2aec`。

imported_dependency 在目标恢复续写后、来源撤权前，按原始同步 ID 单选未绑定的普通来源项目。预期并实测退出 0、changed=0、原会话 dependencyReview，未输出目标会话 ID。分别移除关联文件、created、ready 后退出 1、changed=0、仅一项 observationFailed。逐次独立读回配置、关联文件、Local 仓库与原生会话 ID 和归档状态无变化。还原文件后结果与故障前相同，撤权后单选目标仍暂停。

两项专项 2 通过、83 过滤。Rust 与 TS 检查、构建、测试全部退出 0。Rust 264 通过（含子进程 1）、0 失败、99 忽略、5 个零测试目标。TS 31 通过、0 失败、Chromium 跳过 1。整合专项 23 通过、0 失败、0 忽略、62 过滤。限制同第 13 轮。相对 a7c8cb5 新增生产 1313 行、测试 1202 行，共 2515 行，生产超估算 183 行，总计超 115 行。

## 16. 2026-12-28 损坏引用撤权复验

第十二轮静态自审发现 98b71d6 因设备发现失败不能撤销本机已保存的授权。SEL-03、SYN-01 使用第 13 轮隔离和整合命令，crates 树 `ace0f2deefe304fd942ad42ac8c6d095cea3b5fd`，CLI 和 projects 程序 SHA-256 分别为 `737f4f318eee5bde54f7ed9fd12ccdedc13ce62f727590dd66683e7303ce40dc`、`cf8bdbc0add783540cdb6bf2181829630828138072d84a520bb32d1ded1980ab`。

在 crates 执行 `cargo build --locked -p macaron-cli` 和 `cargo test --locked -p macaron-cli --test projects -- sel03::revoke_with_broken_ref sel03::service_boundaries sel03::policy_and_preview --ignored --test-threads=1`，3 通过、83 过滤。

- A 已授权 B，同库另有 C。损坏 B 的设备引用，CLI 和业务 RPC 各执行一轮。均拒绝新增 C、撤销未知 UUID、撤销 B 同时新增 C，配置读回不变。纯撤权预演 localPolicyOnly=true、available=null。RPC 新问题取代 CLI 旧问题，旧确认失败后独立加载策略仍允许 B。第一轮 RPC 取消后以 CLI 重新确认撤权，第二轮 RPC 原连接确认撤权。均返回空授权集合且独立加载 Policy 确认 B 不再获准，损坏仓库未被改动。
- 两轮修复引用后均用新 CLI 进程 device list 读回空授权，默认预演无其他参与设备，B 待授权，显式 --from B 退出 1。原生会话列表及仓库内容与故障前一致。未放宽数据集、身份、确认通道、时效、并发和写后读回检查。
- 第 13 轮整合命令复跑通过，覆盖旧数组与 v2、残缺回执、未绑定项目、混合故障、授权变更及共享入口。Rust 和 TS 检查、构建、测试均退出 0。Rust 264 通过（含子进程 1）、0 失败、100 忽略、5 个零测试目标。TS 31 通过、0 失败、Chromium 跳过 1。整合专项 24 通过、0 失败、0 忽略、62 过滤。限制同第 13 轮。相对 a7c8cb5 新增生产 1334 行、测试 1294 行，共 2628 行，分别超估算 204、24、228 行。

## 17. 2026-12-28 混合引用损坏复验

第十三轮静态自审发现 6dfd6cc 在引用损坏时整体发现失败，未逐一核对已选 UUID。SEL-03、SYN-01 沿用第 13 轮隔离与整合命令，crates 树 `42ce92a385047a2f70622a17fb30d33441bf59ab`，CLI 与 projects 程序 SHA-256 分别为 `66e545dbd8227b584e5d21942fd49ce8df837bae9f1b08e403415e5c0ffde32d`、`fe3e6604494792c74dae154d14ff1b1b2cf6f2f08116fccf91c24704489bd4d8`。

在 crates 执行 `cargo build --locked -p macaron-cli` 和 `cargo test --locked -p macaron-cli --test projects -- sel03::archived_and_broken sel03::revoke_with_broken_ref sel03::multiple_peers --ignored --test-threads=1`，3 通过、83 过滤。再加入单选对照，运行第 13 轮整合命令。两个来源轮流缺失或损坏引用，另一方已归档或缺少完成标记。八组默认 CLI、显式 CLI 和业务 RPC 按预期分别退出 1 或 success=false，changed=0，同时返回 sourceUnavailable 与 incompleteOrArchived 或 observationFailed。引用损坏时 sourceReason=discoveryIncomplete，显式单选可读归档来源仍仅列该设备，不泄露损坏设备 ID。配置、仓库内容和原生会话列表独立读回不变。

Rust、TS 检查、构建和测试均退出 0。Rust 264 通过（含子进程 1）、0 失败、100 忽略、5 个零测试目标。TS 31 通过、0 失败、Chromium 跳过 1。整合专项 24 通过、0 失败、0 忽略、62 过滤。限制同第 13 轮。相对 a7c8cb5 新增生产 1343 行、测试 1308 行，共 2651 行，分别超估算 213、38、251 行。

## 18. 2026-12-28 连续登记与独立包整合复验

SEL-03、SYN-01 整合 #89 基线 `712a608443dff5f49220431baf7145ec274a385f`，保留其 SEL-02、BKP-01、RST-03 和搜索记录。沿用第 13 轮 macOS 环境、合成样本、隔离及基础命令，crates 树 `319a24305cc15b0cb126237a8d263ce1ab3b92a1`。CLI 及 projects 程序 SHA-256 分别为 `0c6a7faf9614a3686b2fed4f9e05736a0009007d70ec5ae79a0ba382eb3e2316` 和 `52bce814c82109241c8a38b1c8a04d7c854d619e1d88f328c8417dc02f4ee3b1`。

在 crates 运行 `cargo build --locked -p macaron-cli` 和 `cargo test --locked -p macaron-cli --test projects -- sel03::restored_default sel03::imported_dependency sel03::pack_registry --ignored --test-threads=1`。首轮和加入新版同库交接后各 3 通过。构造登记机制引入前的独立包时，测试误用固定 received 路径，2 通过、1 失败（NotFound）、84 过滤，改为查找合成数据集的实际接收目录后 3 通过、84 过滤。

- 同库恢复按 #89 分别移除 scope、series、local，或移除整组 restore 文件。混存样本将关联改成旧数组并替换 ready、移除 handed，再移除 series 和 scope 但保留 local。上述情况均如预期使来源 Default 单选退出 1、changed=0、observationFailed，独立项目仍退出 0、changed=1。移除旧版原本没有的全部新增记录后，合法旧数组与正常 v2 均对来源和续写目标提示 dependencyReview。第 13 轮畸形记录改用受影响的 Default 断言，保留拒绝预演检查。能核实故障归属时按会话隔离。
- 独立包使用旧版意图和相应摘要回执。混有新登记时拒绝，隔离 scope、series 和接收归档后合法旧记录正常暂停。还原样本，再将同一会话后续版本从配置内 Local 恢复，两版共存时源会话正常暂停。逐个移除包交接文件、移除整组、再移除对应 series 仅留接收清单，均按预期退出 1、changed=0，另一会话仍返回 mappingRequired。测试在每次调用前后递归比对本机配置、登记与接收文件内容，并独立读回仓库和官方原生会话列表。预演没有修复或写回记录。
- 根目录 pnpm check:rust、build:rust、test:rust 及对应 TS 命令退出 0。Rust 265 通过（含子进程 1）、0 失败、101 忽略、5 个零测试目标。TS 31 通过、0 失败、Chromium 跳过 1。下列 debug 专项 32 通过、0 失败、0 忽略、55 过滤。含 #89 的 12 个直接回归，保留原断言。未复跑 release。未验证整个登记、交接及接收归档同时丢失后的识别，不核验外部源正文，不覆盖正式同步和跨平台产品验收。

```sh
cargo test --locked -p macaron-cli --test projects -- sel03 offline::restore::single::single_pack_versions offline::restore::retry_pinned_version_after_publication offline::restore::trusted_git_restore_chain offline::restore::restore_chain offline::restore::media_project offline::restore::scope::batch_and_single_package_share_target offline::restore::encrypted::encrypted_project_plan offline::restore::restart encrypted::encrypted_restart data_rpc::independent offline::restore::project_plan offline::restore::scope::move_both offline::restore::scope::move_last_member_and_restore offline::restore::scope::default_trust_retry offline::restore::native_trust --ignored --test-threads=1
```

相对 712a608 新增生产 1590 行、测试 1528 行，共 3118 行，分别超估算 460、258、718 行。保留旧格式、混合来源及新增登记回归。

## 19. 2026-12-28 创建回执类型故障隔离

第十四轮静态自审发现 707bb86 的 created 非字符串会阻断其他会话。SEL-03、SYN-01 沿用第 18 轮环境和全部命令。crates 树 `d1aa4c59b5a5f97c57ed70694edffe2cb5d91fca`，CLI 和 projects 程序 SHA-256 分别为 `7baefc79b6be6608ae898bbbd65a5f84968227d5eeff5a59746a3d32064ac234`、`4ca73a8c2ea3031c8773d57d1584f6d82e9254adfe3e0d8041aa224aade8e085`。

同库与独立包分别将 created 内容改为 null、空对象、空数组、false、数字和非法 JSON。十二次按预期拒绝损坏会话，退出 1、changed=0、observationFailed。同库另一项目单选仍退出 0 且 changed=1。独立包同项目另一会话仍显示 mappingRequired。逐次比对本机配置含登记和接收文件、仓库文件、官方原生会话列表，预演均未修改。恢复样本后原有正常与缺失回执断言仍通过。

三项专项 3 通过、0 失败、84 过滤。Rust 和 TS 检查、构建、测试全部退出 0。Rust 265 通过（含子进程 1）、0 失败、101 忽略、5 个零测试目标。TS 31 通过、0 失败、Chromium 跳过 1。整合专项 32 通过、0 失败、0 忽略、55 过滤，覆盖 #89 原断言。限制同第 18 轮。相对 712a608 新增生产 1607 行、测试 1541 行，共 3148 行，分别超估算 477、271、748 行。

## 20. 2026-12-28 回执目标冲突对照

第十五轮静态自审发现 f2f4e67 的 ready 冲突会影响独立会话。SEL-03、SYN-01 使用第 18 轮隔离和命令。初修因引用局部值报 E0515，编译退出 101，执行 0 测试。修正后临时 crates 树 `667147780bbf407b741e8404ceb5cd8192fe8d1f`，CLI 和 projects SHA-256 为 `595316c2d87accc40736dca2280f19d0aba2ef773eda5bfd3f52c0eb53e46953`、`4a5056bec2668e3d3eb571bb7a876857a40ee87a30a4236ccea36fc0c986646b`。三项专项 3 通过、84 过滤。Rust 和 TS 检查、构建、测试通过，Rust 265 通过、0 失败、101 忽略、5 个零测试目标，TS 31 通过、0 失败、1 跳过。整合专项 32 通过、0 失败、55 过滤。同库与包各自篡改 ready 和 created，错误未扩散到独立会话。该实现按范围裁决收缩，未作为交付版本，以下一轮复验为准。

## 21. 2026-12-28 最小关联判断复验

SEL-03、SYN-01 按范围裁决移除预演对版本链、代次之间的轮次前缀及恢复资格的判断，删除冲突目标推断。复用 Restore 的来源身份、回执、登记比对与接收清单身份读取，只保留按会话查找本机证据所需的索引。关联明确时暂停，证据损坏或无法确认时暂停并报读取失败。无关联才继续原有差异判断。保留全部安全回归。未给 Restore 增加读写入口。

被测 crates 树 `dce1924eb78786b582339bfa004eec97f680583b`，CLI 与 projects SHA-256 为 `01349748cb0d7a9f15cdcedc36ab0602b357653822d4b43102fadaf5b8fba2dd`、`480bef8ca0c1aa21b7a91c1b34aa3e776c92e65ad9def8ac2ba13e06685b8e17`。macOS 隔离环境、样本及命令同第 18 轮。三项定向 3 通过、0 失败、84 过滤。Rust 和 TS 检查、构建、测试均退出 0。Rust 265 通过（含子进程 1）、0 失败、101 忽略、5 个零测试目标，TS 31 通过、0 失败、Chromium 跳过 1。整合专项 32 通过、0 失败、0 忽略、55 过滤。

同库与独立包分别让 ready 或 created 指向独立会话。四组预期与实测均为受损来源退出 1、changed=0、observationFailed。同库独立项目仍退出 0、changed=1，独立包同项目另一会话仍是 mappingRequired。逐次独立读回配置、登记、仓库和原生会话列表不变。第 18、19 轮故障、合法旧格式与 #89 原有断言均通过。未验证所有证据同时丢失，未执行正式同步、跨平台或产品验收，本轮未跑 release。

相对 712a608 新增生产 1525 行、测试 1559 行，共 3084 行，分别超估算 395、289、684 行。与第 20 轮临时树相比，来源关联查找从 321 行收至 203 行，含共享身份判断的生产新增行数减少 103，测试未删减。

## 22. 2026-12-28 首轮独审返修与组合故障

首轮独审在 3f45e0a 发现采集来源不符会覆盖已知的设备故障，Readiness 汇总未随 SYN-01 更新。[SEL-03-05](../READINESS-SELECTION.md#old-sel-03-05) 复验沿用第 18 轮 macOS、隔离环境和整合命令。crates 树 `63a45228ec7c03102557d20f24b3d696c9610545`，CLI、projects SHA-256 分别为 `ce5f2921f4e149c7fc3b9e2b72e07a9a872f32f6e32977d0956a32ce0d6eeb72`、`0344193d6ace87abf99c3a6421e2cd1ea621ababafdeea36c41275fd88ca90c5`。

在 crates 执行 `cargo build --locked -p macaron-cli` 和 `cargo test --locked -p macaron-cli --test projects -- sel03::source_switch sel03::archived_and_broken --ignored --test-threads=1`。先后两种直接加入已发布仓库的样本在构造备份确认时未取得题目，各 2 通过、1 失败、85 过滤。单跑 source_switch_with_unavailable_peer 定位，0 通过、1 失败、87 过滤。改用同一空数据集的两个合成副本分别备份后汇集设备引用与不可变对象，3 通过、0 失败、85 过滤。

- A 已有本机 Default 批次并授权 B，切换 A 的 CODEX_HOME 至另一个有合成会话的临时目录，同时删除或损坏 B 的引用。默认和显式 UUID 各测两种故障。普通 CLI 和 JSON 均退出 1，普通输出同时提示采集不符与 B 读取失败，SyncPreview 返回 success=false 且与 CLI 的 data 一致。四组均 changed=0、skipped=2，只有 sourceMismatch 和 B 的 sourceUnavailable。输出未披露会话和未选项目 ID。以禁止连接的回调复核 Core，四次均未触发采集。
- 单独切回原采集目录，只剩 B 的读取失败。单独还原引用，只剩来源不符。两项恢复后与健康预演结果一致。逐次比对本机配置，独立读回 Local 仓库文件内容、A 原目录、替换目录及 B 的官方会话 ID 和归档状态，均无预演写入。
- 第 18 轮整合命令复跑，Rust 与 TS 检查、构建、测试均退出 0。Rust 265 通过（含子进程 1）、0 失败、102 忽略、5 个零测试目标。TS 31 通过、0 失败、Chromium 跳过 1。专项 33 通过、0 失败、0 忽略、55 过滤。按 Readiness 逐项复核 12 项待实现、41 项部分实现，全部 53 项验收受阻。限制同第 18 轮。

本轮相对独审版本生产新增 9 行、删除 1 行，测试新增 126 行。相对 712a608 累计新增生产 1533 行、测试 1685 行，共 3218 行，超总估算 818 行。

<a id="evidence-sel-03-06"></a>

## SEL-03-06 首次授权来源

| 现行需求号 | 旧样本号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|---|
| [SEL-03-06](../../10-requirements/REQ-SELECTION.md#sel-03-06) | — | macOS arm64，Local，CLI | 受阻 | [加入后来源授权](#join-authorization) 通过 | 本轮未验 Linux 和真实双机 |

<a id="join-authorization"></a>

### 2026-12-29 加入后来源授权

在 d969df8 的未提交工作区，使用隔离 CODEX_HOME、合成会话和官方宿主 0.180.0。摘要算法见 [REL-03-02](REL-03-VERIFICATION.md#legacy-refusal)。[重启用例](../../../crates/macaron-cli/tests/restore/restart.rs) 在全量专项首次执行失败，调试版复现。加入同一数据集后已有副本阅读许可，未授权发布设备，读取退出 1，原测试预期 0。

保留加入前的独立外部副本读取、旧答复失效、切换与重开断言。加入后先确认仅有阅读许可时拒读，再对预演返回的来源设备显式执行 `setup --authorize-device` 并确认保存。新进程读回所选副本，重新加入后仍能读取，重复恢复复用同一目标。工作区摘要 `277feeadc043c29e9c3c724bac00b08081804bf487ead1c5c99f03e7857e2bad`，调试版和 `pnpm test:extended restart::restart` 对应用例均通过。另见[媒体读取对照](MED-01-VERIFICATION.md#evidence-med-01-01)。

<a id="source-query-regression"></a>

### 2026-12-29 来源授权、首轮同步与跨项目查询回归整理

工程验证（REQ=NONE），不改变需求判定。基线 7bbb7d38389886c31f627db223e2424f415e47f7，提交前 `git diff --cached --binary -- crates` 的 SHA-256 为 `a4ce9a0504393eaa05a854fc2578b3022f3bced48253bc98b90554e6360e445f`。macOS arm64，临时 CODEX_HOME，LA03_CODEX 指向官方 0.180.0 原生程序，合成会话与临时 Local 库。

`pnpm test:extended --list` 发现全部 38 项。用 `pnpm test:extended` 传入 `offline::restore::` 下四个模块的完整用例名，覆盖 [authorization](../../../crates/macaron-cli/tests/sources/authorization.rs) 及其[故障](../../../crates/macaron-cli/tests/sources/failures.rs)和[选择](../../../crates/macaron-cli/tests/sources/selection.rs)子模块共 18 项、[initial](../../../crates/macaron-cli/tests/sync/initial.rs) 11 项、[candidates](../../../crates/macaron-cli/tests/sync/candidates.rs) 4 项、[cross_project](../../../crates/macaron-cli/tests/query/cross_project.rs) 5 项。追加同前缀 restart 和 media_project，两项均验证先拒读、授权后可读。历史命令保留当时名称。

首轮 39 通过、1 失败。final_owner_disconnect 在 failures.rs 的 changed 等于 0 断言失败，两次单项重试同样失败。未改代码，直接执行同一 release 测试程序单项通过，随后用 `pnpm test:extended offline::restore::authorization::failures::final_owner_disconnect` 通过（5223 ms），命中 ownershipUnknown 暂停且状态和存储未变。临时空 Shell 脚本两次启动分别耗时 8.921 秒和 0.005 秒，未证实延迟与失败的因果关系。

`pnpm check:rust`、`pnpm build:rust` 通过。`pnpm test:rust` 首轮在 archive 失败 24 项，退出 101，含零测试目标。两线程全量重跑在 `cancel`、`clean_backup` 失败后按调度中止（130）。退出提示后日志另有 `copy_search_navigation_preserves_control_characters`、`corrupt_index_and_segment` 两项失败。以上四项均在下列复验集合中。

逐项核对 archive 首轮 FAILED 与定向复验 ok 记录，两份名单完全一致。以下命令中的 24 项均由失败转为通过，另有 2 项被过滤，耗时 19.47 秒。未确认首轮失败原因。未完成本地全量、其他平台及远端后端验证。

```sh
cd crates
cargo test --locked -p macaron-cli --test archive -- --exact \
  cancel \
  clean_backup \
  copy_search_navigation_preserves_control_characters \
  corrupt_index_and_segment \
  degraded_index \
  denied_only_keeps_previous_snapshot \
  empty_lists_preserve_count_and_prior_version \
  folded_terms_keep_original_offsets \
  legacy_list_and_unchanged_retry \
  list_time_boundaries_and_empty_results \
  listing::list_pages_keep_original_versions \
  listing::open_dash_prefixed_ids \
  listing::snapshot_list_after_skipped_first_backup \
  listing::snapshot_list_skips_unrelated_manifests_but_requires_catalog \
  listing::threads_sort_by_update_before_id_across_pages \
  missing_or_truncated_segment_with_intact_index \
  navigate_offline_by_lists_only \
  offline_denials_are_indistinguishable \
  offline_media_boundaries \
  offline_pages \
  offline_versions \
  snapshot_search_timeline \
  snapshot_search_unknown_and_paging \
  source_time_alone_does_not_publish \
  --test-threads=4
```

<a id="evidence-sel-03-08"></a>

## SEL-03-08 撤权后仅恢复重新确认的来源读取范围

| 现行需求号 | 旧样本号 | 适用条件 | 开发状态 | 验证状态 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|---|---|---|
| [SEL-03-08](../../10-requirements/REQ-SELECTION.md#sel-03-08) | — | macOS Local | 已实现 | 已有实测 | — | [TEST-03](../READINESS-SELECTION.md#test-03) [第一轮](#sel-03-08-b1)、[迁移返修](#sel-03-08-b2)、[版本回读](#sel-03-08-b3) | Linux 待验证，未执行正式验收 |

<a id="sel-03-08-b1"></a>

### 2026-12-31 第一轮 · 同一设备缩小重授范围

基线 `9d712762dfcef0d0171f9c9a45a3973fead6556a`，被测 `git diff --binary -- crates` SHA-256 为 `7b49e573c52612dc04e2e0c1125649acd1d69d1d0d50242d30008f54d45b91b2`。macOS 26.5.1 arm64，Rust 1.99.1、Node.js 24.19.0、pnpm 12.15.0。每次重跑创建独立临时 HOME、CODEX_HOME、项目根与明文 Local 库。LA03_CODEX 指向官方 0.180.0，合成会话经 stdio App Server RPC 建立，数据 RPC 用独立环回端口与新连接。项目映射用 Core Settings 确认，设备与阅读许可经产品入口建立。重启指新 CLI 进程及重新签发的数据服务，未重启操作系统。

| TEST-03 断言及用例 | 预期 | 写入和独立读回 |
|---|---|---|
| [archived_sources](../../../crates/macaron-cli/tests/query/cross_project.rs) 两项目缩至一个 | CLI 与数据 RPC 只读 X，Y 不可见 | A 发布 X、Y 各一条，B 经 setup、项目 grant 和 Consent 授权。两端检索各取一条并留游标，补发 X 新版，断开宿主。撤权再授权 A，旧项目答复与取消均未开放读取。只确认 X 的 CLI 许可时，RPC 检索及 Threads 仍拒绝。再经 Consent 确认 X，新进程与新连接的 items、coverage 与只选 X 的清单相同，共一条。CLI thread read 和 RPC Threads 对 X 返回预定线程，对 Y 分别退出 1 且无 data、返回 false。两端旧游标均拒绝，库文件未变。 |
| [both_devices](../../../crates/macaron-cli/tests/query/cross_project.rs) 同名及未撤权来源 | 不按名称继承，保留另一 UUID 的许可 | 同名 C 独立发布，setup 后未批准项目时直读失败。分别确认 B、C，再撤销 B 并重授设备。C 在撤销前后仍能读取，RPC 直读 C 返回两条，B 返回 false。 |
| [restart](../../../crates/macaron-cli/tests/restore/restart.rs) 单快照 | 仅设备重授仍拒绝，不增加原生目标 | 同库已交接版本撤权和重授后分别退出 1。新预览 readGranted=false，单答 grant 退出 1，另起进程按原副本和快照读取成功。宿主线程集合、交接记录和副本未变，重复恢复复用原目标。 |
| [exchange_preserves_local_main](../../../crates/macaron-cli/tests/sync/divergence.rs) 侧支 | 排除保留阅读，重授逐版生效 | 排除后旧版本可读。两轮撤销后同设备重授仍拒读，逐版只答 grant 后恢复。断开外部副本后重新读取三版，旧版不含后续内容，本机主线独立。 |

**复跑与结果。** 根目录使用隔离 CODEX_HOME、LA03_CODEX 及 RUST_TEST_THREADS=1。每次专项由 fixture 新建数据后释放临时目录，无须接触实际会话。先用 `pnpm test:extended --list` 枚举（执行 0 项）。开发中从 crates 运行 `cargo test -p macaron-cli --test projects -- --ignored archived_sources both_devices exchange_preserves_local_main --test-threads=2`，初版 3/3。补充重授时换代、独立来源与普通快照断言后，以相同入口选取 `restart::restart archived_sources both_devices`，3/3。以下最终构建结果单独计数。

- `pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 均退出 0。默认 285 通过、0 失败、132 忽略。CLI main 和 Web Server lib 单测、四个 crate 的文档测试共 6 个目标零测试。另执行提交前专项 access::search_crosses_100_once_per_page_and_rechecks_grant，1/1。
- 针对受影响的来源管理、跨项目检索、数据 RPC、首轮同步、恢复与阅读路径，运行以下命令。仅核对 macOS Local 开发样本，未执行全量专项、跨平台矩阵、远端存储或正式验收。

```sh
pnpm test:extended authorization::policy_and_preview authorization::service_boundaries \
  authorization::multiple_peers authorization::failures::revoke_with_broken_ref \
  authorization::selection::imported_dependency cross_project::archived_sources \
  cross_project::both_devices cross_project::capture_gap \
  cross_project::fixed_without_unrelated_source cross_project::long_page \
  cross_project::oversized_consent data_rpc::independent \
  divergence::exchange_preserves_local_main initial::initial_masked_and_revoked \
  initial::initial_images media::media_project \
  offline::other_project_cancel offline::two_versions \
  restart::restart restart::retry_pinned_version_after_publication
```

定向专项退出 0，20 项通过，无失败、受阻或零执行。四个主断言用例按上表顺序耗时 4630、2100、12694、17662 ms。仓库检查使用 `pnpm check:repo`。本轮生产代码 +132/−20 行，测试 +111/−1 行，含单快照许可，未超原预算。

<a id="sel-03-08-b2"></a>

### 2026-12-31 第二轮 · 清除已移走副本的过期许可

首轮 `e51934b05e15c03b224ddcfd5a4212c577d2f1d1` 静态自审发现 P2。副本目录迁移后，新路径指纹与旧许可不符，原路径也无法再生成撤销问题。返修保留旧路径的独立撤销入口，过期状态显示 readGranted=false。未改变恢复意图、原生确认或授权代次的计算。沿用第一轮基线与环境，`git diff --binary 9d71276 -- crates` SHA-256 为 `2f770d389d8ab576de2fa074db376cfa6a2ec4809e550af2fefce95e67f9105b`。相对基线生产 +134/−21，测试 +161/−1。

[restart::restart](../../../crates/macaron-cli/tests/restore/restart.rs) 增加独立设备 D，绑定同库项目，只对外部副本答 grant，另起进程读取成功。撤权、迁移目录并重授设备后，新路径拒读。移走宿主目录，原路径预览 readGranted=false，单答 revoke 退出 0。恢复宿主后新路径仍拒读，另行 grant 后读回成功。宿主线程集合不变，无恢复意图文件。预期与实际一致。其余项目和 RPC 授权逻辑未变，沿用第一轮证据，并复跑双项目、同名、单快照、媒体和侧支对照。

从 crates 运行 `cargo test -p macaron-cli --test projects -- --ignored restart::restart exchange_preserves_local_main --test-threads=2`，2/2。

根目录 `pnpm check:rust`、`pnpm build:rust`、`RUST_TEST_THREADS=1 pnpm test:rust` 均退出 0。默认 285 通过、132 忽略，6 个零测试目标同第一轮，提交前专项 1/1。运行 `pnpm test:extended restart::restart restart::retry_pinned_version_after_publication divergence::exchange_preserves_local_main media::media_project cross_project::archived_sources cross_project::both_devices`，6/6，零失败，restart::restart 耗时 10680 ms。仓库结构、链接与格式用 `pnpm check:repo` 核对。开发状态和验收边界同上。

<a id="sel-03-08-b3"></a>

### 2026-12-31 第三轮 · TEST-03 被测版本回读

首次独审从 GitHub compare 补丁重构的差异文本未复得原摘要。本轮在 macOS 使用 Git 2.50.1（Apple Git-155），直接从提交对象读取。远端 main `90452da8634ee9d982955998b7bd240a6e5085fa` 与第二轮 HEAD 的共同祖先仍为下列 base。两轮差异摘要均与各自开发验证记录逐字相同，未发现被测源码差异。独审可直接核对每个提交根树下的 crates 子树，避免依赖补丁文本格式。

| 轮次 | 被测提交 | crates 树对象 | 相对共同祖先的差异 SHA-256 |
|---|---|---|---|
| [第一轮](#sel-03-08-b1) | `e51934b05e15c03b224ddcfd5a4212c577d2f1d1` | `c9d38b14e1385bc5ebe6cb9d632d840adb338c4d` | `7b49e573c52612dc04e2e0c1125649acd1d69d1d0d50242d30008f54d45b91b2` |
| [第二轮](#sel-03-08-b2) | `8fadb4894d481c9589e162fc017189f5046fa437` | `0c936e648041204d6dd04c688309b9564aa10c2d` | `2f770d389d8ab576de2fa074db376cfa6a2ec4809e550af2fefce95e67f9105b` |

```sh
base=9d712762dfcef0d0171f9c9a45a3973fead6556a
for rev in e51934b05e15c03b224ddcfd5a4212c577d2f1d1 8fadb4894d481c9589e162fc017189f5046fa437; do
    git rev-parse "${rev}:crates"
    git ls-tree "$rev" crates
    git diff --binary "$base" "$rev" -- crates | shasum -a 256
done
```

两种树读取结果一致，命令退出 0。本轮仅补文档，执行 `pnpm check:repo`，产品测试新增执行 0 项。沿用前两轮各自构建的实测结果，开发状态已实现，验证状态已有实测，Linux 待验证，正式验收未判定。
