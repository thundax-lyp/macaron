# MNT-02 同步状态与差异

[需求](../../10-requirements/REQ-MAINTENANCE.md#req-mnt-02) · [验收分册](../READINESS-MAINTENANCE.md#mnt-02) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

<a id="evidence-mnt-02-02"></a>

## MNT-02-02 重启后查看最近一次正式任务结果

| 现行需求号 | 旧样本号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
| --- | --- | --- | --- | --- | --- |
| [MNT-02-02](../../10-requirements/REQ-MAINTENANCE.md#mnt-02-02) | [旧 MNT-02-03](../READINESS-MAINTENANCE.md#old-mnt-02-03) | macOS Local，进程内服务和 CLI | — | [TEST-30](../READINESS-MAINTENANCE.md#test-30) 的[重启读回](#mnt-02-02-restart-20261230) | 开发验证，正式验收另行安排 |

<a id="mnt-02-02-restart-20261230"></a>

### 2026-12-30 最近失败与上次成功

#### 版本与验证条件

2026-12-30 CST，基线 63208ea34c6341c19b237daf2206b0d4f7469cd3 加本线差异。生产 +266/-6，测试 +119/-3。macOS 26.5.1 arm64，rustc 1.99.1，pnpm 12.15.0，Node 24.24.0，官方原生 Codex 0.180.0 stdio experimentalApi。隔离 HOME、CODEX_HOME、Local 存储、合成项目及会话，回环 Responses 仅生成样本。未进行正式验收，不证明真实模型、其他平台、远端状态或分类。所有 Rust 测试 RUST_TEST_THREADS=1，未改接收时限和断言强度。

最终构建 SHA-256

- 2a0828ea8e358dec27bf42e70550522f5574f35c93b7a6cbbdd44f165ffc5b89  target/debug/macaron
- 575fb91c969038ce481a352079814189179cd2047a18b48db79b6734b59b0b50  target/debug/deps/projects-ad2a7f185b6df90a
- 442b0421f6263e6445099862badcf43968169fe8aee453481059c0e97f1428d9  基线 CLI

#### 执行与复跑

[定向用例](../../../crates/macaron-cli/tests/projects/recent.rs) 将 LA03_CODEX 指向原生程序，在 crates/ 下执行 `cargo test --locked -p macaron-cli --test projects -- recent::latest_formal_result_survives_restart --ignored --exact`。每轮一项。首次 cargo check 因 chrono 无 serde 支持失败，改为存毫秒、读回 RFC3339。17:45:12–17:46:24 通过。增加同操作、隔离错置、确认和同步断言后 17:47:03–17:47:52 失败，无变化备份直接成功。新增合成轮次触发真实待确认，17:48:00–17:48:36 通过，首测至通过 204 秒。最终构建 18:14:06–18:14:30 通过 1，过滤 111。

#### 实测与独立读回

对照正式原文备份回执 threadId 和 snapshotId，使用无效确认使真实成员和无关 UUID 恢复失败。独立读取本机记录，核对操作、失败标志和成员，仅真实成员出现在 pending，其余为 null。重启 CLI 连查两次，去掉 checkedAt 后结果一致且文件字节不变，lastBackupAt 保持，lastRestoreAt 未推进。无关 ID、快照 ID、正文标记、确认值和 HOME 均未泄露。无关项目备份失败，等待确认不覆盖。分别替换隔离 setup.json 的 device 或 dataset，查无原结果，故意错放文件查询失败，还原后读回原结果。同步失败后仍保留备份时间。真实宿主启动数、超时数及首帧未观测。

#### 回归与失败复查

根目录 pnpm check:rust、pnpm build:rust 两轮通过，分别为 17:48:43–17:50:04、17:50:04–17:50:11 和 18:00:29–18:01:25、18:01:26–18:01:30。RUST_TEST_THREADS=1 pnpm test:rust 首轮 17:50:11–17:57:31 57 通过 1 失败 6 忽略 1 零目标，doctor 旧断言仍要求 status 不可用。按首次安装契约改查 configured=false 和无写入，17:57:50–18:00:29 执行 cargo test --locked -p macaron-cli --test doctor -- first_install_and_invalid_arguments --exact 通过。第二轮 18:01:30–18:08:40 74 通过 1 失败 116 忽略 1 零目标，publication::synthetic_local 在 publication.rs:171 取不到确认。18:08:52–18:09:39、18:09:51–18:10:15 执行 cargo test --locked -p macaron-cli --test projects -- publication::synthetic_local --exact 各失败 1，首次 prompt。直接 Node 合成宿主对照首帧 50/44 ms，不能代表 CLI 启动。git archive 导出本克隆基线，在隔离 crates/ 执行 cargo build --locked -p macaron-cli --bin macaron。相同 projects 二进制、独立 TMPDIR、ENT_BIN 选择 CLI 执行 publication::synthetic_local --exact，18:13:00–18:13:24 基线同点失败，18:13:24–18:14:01 候选含 reopen 子进程通过。未判断为超时，原因未定。

最终在独立 TMPDIR 设置 MACARON_ARCHIVE_TIMING=1，18:14:30–18:16:13 pnpm test:rust 通过 277（含 reopen 子进程），0 失败 126 忽略，CLI main、Web 库和四个 doc 目标零测试。另 precommit 通过 1。回归首轮至通过 26 分 02 秒，含失败等待。首次定向至回归通过 31 分 01 秒。archive 49 份 timing，按 PID start 到 frame 配对 87/87，超时 0/87。前两次不同样本宿主首帧 0.692、0.050 ms，从所在样本最近 CLI 起 1687.374、8.196 ms。无同版并发基线，不推断提速。

pnpm check:repo 首次失败，既有 packages/macaron-app 仅含忽略的 dist 和 node_modules。暂移至本线隔离位置后通过 5459 个本地链接和格式检查，已原样放回。
