# QRY-04 获准返回的历史内容验收证据

[需求](../../10-requirements/REQUIREMENTS.md#req-qry-04) · [验收分册](../READINESS-QUERY.md#qry-04) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

[LV01 本轮实测](#lv01-macos-2026-12-25)，双平台验收受阻。

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| <a id="sample-qry-04-01"></a>QRY-04-01 | macOS 正式 Local 数据 RPC v1 子集 | 通过 | [续页范围复验](#14-2026-12-25-续页范围复验)、[许可隔离复验](#13-2026-12-25-rpc-许可隔离)、[独立客户端](#12-2026-12-25-local-rpc-v1) 配置令牌、跨项目、撤权及重新授权后的旧游标均拒绝。 | 异设备、共享附件、独立模型授权和模型实际输入检查 |
| QRY-04-01 | macOS 正式 Local CLI 同机子集 | 通过 | [跨项目单答复复验](#11-2026-12-25-跨项目单答复复验) B 取消或暂缓不改变 A 的待答复。[双答复复验](#10-2026-12-25-双答复复验) 旧答复重放未取得许可，列表拒读。[联合确认与断源复验](#9-2026-12-25-联合确认与断源复验) 撤权和旧游标拒绝复验通过。[正式配置断源读回](#8-2026-12-25-正式配置断源读回) | 补独立模型授权和模型实际输入检查 |
| QRY-04-01 | macOS 配置 RPC 历史轮次 | 受阻 | [目标复验](#7-2026-12-25-la12-目标复验) 逐帧授权与方法拒绝复验通过。[LA12](#6-2026-12-25-la12) 错误令牌请求列表无响应数据。握手后改令牌、Host 或 Origin 均断开，历史方法和原文参数拒绝，授权列表未返回合成元数据标记。 | 补历史内容、模型授权与撤权缓存 |
| QRY-04-01 | Linux 单项目 Local | 受阻 | [LA09](#2-2026-12-25-la09) 本机读取子集及[拒绝响应复验](QRY-01-VERIFICATION.md#7-2026-12-25-la09-终端回答复验)通过，[列举中撤权](QRY-01-VERIFICATION.md#8-2026-12-25-la09-目录读取复验)拒绝返回。[主线复验通过](#3-2026-12-25-la09-主线复验)。[无附件线程单独撤权后拒读，另一线程仍可读](#4-2026-12-25-la09-独立撤销线程授权)。[新旧配置并存时拒读旧快照](#5-2026-12-25-la09-配置隔离) | 正式配置、RPC 跨项目及共享附件 |
| QRY-04-02 | 锁定仓库 | 受阻 | 未执行 | 补加密、缓存与索引验证 |
| <a id="sample-qry-04-03"></a>QRY-04-03 | 模型授权 | 受阻 | 未执行 | 核对模型输入和独立用户权限 |

## 2. 2026-12-25 LA09

[构建、隔离样本、命令与计数](QRY-01-VERIFICATION.md#6-2026-12-25-la09-linux-离线读取)和[QRY-04-01 正反断言](QRY-01-VERIFICATION.md#la09-qry-04-01)共用同一轮。仅预置授权和合成来源。跨项目、撤权与未知版本不返回数据，旧句柄、附件和续页复查失败，未验证 RPC 和模型入口。

## 3. 2026-12-25 LA09 主线复验

QRY-04-01，合入 875bec1 后按[原授权对照](QRY-01-VERIFICATION.md#la09-qry-04-01)复跑，授权内旧版续页保持 first，跨项目与撤权后 CLI 退出 1，无 data，stderr 为空。Core 旧句柄、附件、续页及列举中撤权均拒绝，Linux 本层通过。[构建与执行记录](BKP-02-VERIFICATION.md#12-2026-12-25-la09-必需段独立故障)共用同一轮。正式配置、RPC 和模型独立授权仍待验证。

## 4. 2026-12-25 LA09 独立撤销线程授权

[QRY-04-01](../READINESS-QUERY.md#old-qry-04-01) / TEST-27、TEST-28，Linux x86_64 Core 与 CLI 补证。[第 3 轮](#3-2026-12-25-la09-主线复验)的 CLI 样本撤销线程时同时清空图片许可，无法单独证明线程撤权。本轮在 3a0d4d9 与主线 3534608 的整合提交 0e20834 上仅调整测试，最终 crates Git 树为 `62a06c711a237053ebef9d2ea3dc4312455b4b5e`。Rust 1.99.1、pnpm 12.15.0。沿用[合成 stdio 与预置许可](QRY-01-VERIFICATION.md#6-2026-12-25-la09-linux-离线读取)，每例独立临时 HOME、CODEX_HOME、设备和明文 Local，默认遮盖，退出时回收样本。

### 逐项实测

| 方向 | 预期与操作 | 实测及判定 |
|---|---|---|
| 正向 | [offline_denials_are_indistinguishable](../../../crates/macaron-cli/tests/archive.rs) 发布 a、b 两个无附件线程，inlineImages 始终为空。移走来源，替换合成程序为启动标记脚本。新进程按发布回执的 snapshotId 读取 a | backup 和 thread read 均退出 0，第三条事件回答 first，所有记录 assets 均为空。读前后文件名与字节相同，通过 |
| 反向 | 以授权内 a 读取 unknown 作为对照。仅将 threads 从 [a,b] 改为 [b]，再读同一版 a | 两次均退出 1，JSON 完全相同，无 data、标题、回答或计数，stderr 空。撤权后同版 b 仍退出 0。配置修改后取基准，每次读后文件均不变，无启动标记，来源未重建，通过 |
| 反向 | 恢复线程许可后置空身份目录。带图片样本在 protection 中断源并确认可读，再分别更改 nativeProject、syncId 或图片许可 | 各次拒绝与相应未知版本一致，文件不变，未新增身份，通过 |
| 反向 | [Core](../../../crates/macaron-core/tests/backup.rs) 重查目录、旧句柄、附件及续页 | published_handles_recheck_policy_and_shared_assets 复用两版样本，保留原 published_rechecks_during_read_and_on_resume 的读取中撤权及损坏附件断言。撤权后均拒绝，读取中第四次复查拒绝，目录并发变化仍拒绝，通过 |

### 执行与限制

根目录设置独立临时 CODEX_HOME、CARGO_NET_OFFLINE=true、CARGO_BUILD_JOBS=2、RUST_TEST_THREADS=2。执行 `unshare -Urn pnpm run test:rust --test archive offline_denials_are_indistinguishable`。首轮配置列出 a、b，来源仅提供 a，备份提示断言失败 1 项，退出 101。来源补齐 b 后及复用配置函数后各通过 1 项。

整合提交、配置复用后、最终补充 protection 断源正向对照后三轮均执行 `pnpm check:rust`、`pnpm build:rust`、`unshare -Urn pnpm run test:rust --test archive --test backup --test projects`、`pnpm run test:rust`，均退出 0。三轮断网 archive 各 10 项通过，backup 分别 21、20、20 项通过，含 #39 五项 local_review 复核。合并上述两项 Core 用例后总数减少 1。工作区含专项分别 155、154、154 项通过，均 0 失败、2 忽略（owned_service、official_projects）。projects 仅有忽略项。App Server 库、CLI 库和二进制、macOS setup 及三个文档测试目标各 0 项。

#36 入口与 thread read 分开分派。本线未配置 LA03_CODEX，断网 `unshare -Urn codex --version` 返回 Mac VPN tunnel unavailable，退出 1，未运行真实宿主。配置复用后用本轮相同生产构建，在隔离 HOME、CODEX_HOME 和断网环境下执行 `crates/target/debug/macaron project list --json --limit 1`，PATH 前置不可执行文件，后置合成 stdio，连续两次 project/list 返回同一个项目。普通及加 --non-interactive 均退出 0，仅返回 p、same、根 /a/same 和空计数，无私有字段。加 --source archive 退出 1，无 data。仅验证 CLI 分派。正式配置、RPC 主测、真实宿主、跨用户和模型独立授权仍待验证，正式验收受阻。

## 5. 2026-12-25 LA09 配置隔离

QRY-04-01，Linux x86_64 单项目明文 Local。54ef57f 整合 988ea7a 后，最终 crates 树为 a4cf94b1d8d4b72640b63eabf52d9c7b3698cdb6。rustc 1.99.1、pnpm 12.15.0。根目录设独立临时 CODEX_HOME、CARGO_NET_OFFLINE=true、CARGO_BUILD_JOBS=2、RUST_TEST_THREADS=2。复跑由[归档用例](../../../crates/macaron-cli/tests/archive.rs)新建和回收私有 HOME、合成来源和存储。

沿用第 4 轮无附件双线程。备份退出 0，移走来源、替换合成程序，独立进程按回执读取 a 得 first。保留有效 local.json，新增权限 0600 的 setup.json，仅含 version=2 和 bound=false。预期拒绝该已知版本。仅拼接入口时运行 `unshare -Urn pnpm run test:rust --test archive offline_denials_are_indistinguishable`，标题或正文保护断言失败 1 项，退出 101。改为持锁确认 setup.json 不存在后才允许旧授权，同命令 1 项通过。最终专项中该请求退出 1，完整 JSON 与未知版本一致，无 data，stderr 为空，目录文件名和字节不变。移除新配置后只撤销 a，a 仍拒读，b 可读。空身份目录未创建身份，启动标记未出现。跨项目、图片撤权、旧句柄和续页拒绝均通过。

`pnpm check:rust`、`pnpm build:rust`、`unshare -Urn pnpm run test:rust --test archive --test backup --test setup` 均退出 0。断网 archive 9、backup 20 项通过，setup 0 项。两次 `pnpm run test:rust` 各通过 153 项（含专项），0 失败，忽略 owned_service 和 official_projects。App Server 库、CLI 库与二进制、setup 和三个文档测试目标均为零测试，projects 仅有忽略项。Linux 验证配置文件冲突时的拒读。macOS 初始化和 legacy_summary 未执行，正式授权、RPC、真实宿主和模型隔离仍待验证，验收受阻。

## 6. 2026-12-25 LA12

QRY-04-01 本层按预期通过。错误令牌请求列表无响应数据。握手后改令牌、Host 或 Origin 均断开，历史方法和原文参数拒绝，授权列表未返回合成元数据标记。正式验收仍缺历史内容、模型授权与撤权缓存。

[共用版本、隔离样本、命令、首轮失败及复验](CFG-01-VERIFICATION.md#9-2026-12-25-la12)。

## 7. 2026-12-25 LA12 目标复验

QRY-04-01 逐帧授权与方法拒绝复验通过。本层通过，前轮正式验收缺口保留。

[共用复现、构建、断言与计数](BND-01-VERIFICATION.md#16-2026-12-25-la12-目标复验)。

## 8. 2026-12-25 正式配置断源读回

QRY-04-01 / TEST-27、TEST-28。跨项目 Thread、项目过滤、原始附件、设备字段不符、配置冲突及许可权限过宽均拒读。跨进程撤权后列表、正文和续页拒绝，重新授权后正文恢复，旧列表及内容游标仍拒绝。拒绝响应无 data、results。 本轮限 macOS 明文 Local 单项目 CLI，整项仍受阻。补历史 RPC、独立模型授权和模型实际输入检查。

沿用[本轮构建、隔离样本、命令、独立对照、失败及复验计数](QRY-01-VERIFICATION.md#34-2026-12-25-正式配置断源读回)。不重复计数。

## 9. 2026-12-25 联合确认与断源复验

QRY-04-01。撤权和旧游标拒绝复验通过。[复验版本、命令、样本和计数](QRY-01-VERIFICATION.md#35-2026-12-25-联合确认与断源复验)与 QRY-01 共用，上一轮其余适用范围和缺口不变。

## 10. 2026-12-25 双答复复验

QRY-04-01。旧答复重放未取得许可，列表拒读。[本轮版本、命令、样本与复验结果](ENT-03-VERIFICATION.md#20-2026-12-25-双答复复验)共用，其他缺口不变。

## 11. 2026-12-25 跨项目单答复复验

QRY-04-01。B 单独取消和暂缓得到明确结果，A 的待答复保持不变。复用[跨项目样本、命令及结果](ENT-03-VERIFICATION.md#21-2026-12-25-跨项目单答复复验)。

## 12. 2026-12-25 Local RPC v1

QRY-04-01 / TEST-27、TEST-28。配置令牌、跨项目、撤权及重新授权后的旧游标均拒绝。 [同轮构建、复跑、失败与独立读回](BKP-01-VERIFICATION.md#31-2026-12-25-local-rpc-v1)，见[逐项断言](BKP-01-VERIFICATION.md#rpc-逐项断言)中的 QRY-04-01。仅限 macOS 明文单项目，整项仍缺异设备、共享附件、独立模型授权和模型实际输入检查。

## 13. 2026-12-25 RPC 许可隔离

QRY-04-01。按[许可隔离复验](BKP-01-VERIFICATION.md#32-2026-12-25-rpc-许可隔离)重跑本机数据会话，覆盖[本场景原断言](BKP-01-VERIFICATION.md#rpc-逐项断言)。macOS 正式 Local 子集通过，沿用前轮范围限制。

## 14. 2026-12-25 续页范围复验

QRY-04-01。[续页范围复验](QRY-03-VERIFICATION.md#27-2026-12-25-续页范围复验)同轮重跑本场景，含[原断言](BKP-01-VERIFICATION.md#rpc-逐项断言)及[许可隔离](BKP-01-VERIFICATION.md#32-2026-12-25-rpc-许可隔离)。同机子集通过，整项范围与缺口不变。

## LV01 macOS 2026-12-25

QRY-04-01 配置连接、错误令牌、跨项目和撤权旧游标拒绝，检查断连或统一错误无 result，未见 B 标记或越权发布。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。
