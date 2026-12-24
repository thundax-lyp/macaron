# MED-01 备份中的关联资源验收证据

[需求](../../10-requirements/REQUIREMENTS.md#7-业务需求与验收) · [验收矩阵](../ACCEPTANCE-MATRIX.md#med-01) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| MED-01-01 | macOS Core 合成历史 | 受阻 | [B04 主线复验](#3-2026-12-24-b04-主线复验)七个位置和四份内容通过 | 联调真实授权来源、正式快照和离线查看 |
| MED-01-02、MED-01-03 | 工具与缺失处理 | 受阻 | 本轮仅补证部分工具资源、读取缺口及替代资格 | 补齐 Compacted、ReplaySource、占位与非法引用验证 |

## 2. 2026-12-24 B04 采集层

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | MED-01-01 Core，关联 TEST-12、UT-10 的部分断言，标准基线 0893a2d |
| 被测交付物 | 366106de2a80441a5802176a055a3b5669aa3e04 的 [assets](../../../crates/macaron-core/src/assets.rs) 和[集成测试](../../../crates/macaron-core/tests/assets.rs)，提交前同内容工作区 |
| 环境 | macOS arm64，Rust 1.99.1，pnpm 12.15.0，image 0.25.10，Memory 和 Local |
| 原生接入 | 未连接原生服务。Uploads 替身只授权线程 A、来源 src、合成上传 ok.png。真实源宿主、内部路径排除和 fs/readFile 仍需 Provider 实现 |
| 隔离与样本 | 临时空 CODEX_HOME、独立空存储、内存图片库。mixed 构造 A、B 同形历史，每线程两轮四条目，跨轮复用条目名 u |
| 独立对照 | 上传为 3×2 PNG，内嵌、生成、动态工具、MCP 图片共用 2×2 PNG，另有 document 字节及明确存在的空附件。按位置重建预期字节并计算摘要 |

### 执行与复跑

1. 根目录以 mktemp -d 建立并导出临时 CODEX_HOME。在 crates 运行 `cargo test --locked -p macaron-core --test assets`，4 通过、0 失败。运行 `cargo clippy --locked -p macaron-core --all-targets -- -D warnings` 和 `cargo fmt --all -- --check`，均退出 0。
2. 根目录运行 `pnpm test:rust`，59 通过、0 失败、7 个零测试目标，1 个 owned_service 由 TypeScript 生命周期测试启动，本轮忽略。运行 `pnpm check:repo`，12 通过、0 失败，命令均退出 0。
3. 测试断言失败由 Cargo 返回非零。Local 夹具析构清理独占临时目录，Memory 和来源随作用域释放。用 rmdir 移除空 CODEX_HOME，重新建空目录可复跑。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| MED-01-01 归属与去重 | 正向 | 文本占位置 0，外置和内嵌分别在 1、2，生成和工具保留独立位置 | 7 个位置从 location 反序列化，重复两次仍为 4 个对象，每次仅外读 1 次 | 本层通过 | repeat_and_separate_threads |
| MED-01-01 授权 | 反向 | B 不得借 A 的同路径或同内容获取外置图 | B 返回 Denied，外读 0 次。正文路径和工具 localImage 未触发读取 | 本层通过 | repeat_and_separate_threads、classify_and_protect |
| MED-01-01 来源和内容 | 反向 | 仅明确不存在可替代，其他缺口分列 | ConfirmedAbsent 单独返回 Eligible404，无原图引用。拒绝、不可用、4097 像素宽、超过 16 MiB、未知格式、GIF、截断 PNG、MIME 错配、空图、缺字段、来源键和轮次冲突均阻断对应位置或历史 | 本层通过 | classify_and_protect |
| MED-01-01 归档缺损 | 反向 | 归档读取失败无替代资格 | 缺对象、错摘要、拒读分别为 Archive(Missing)、DigestMismatch、Archive(Denied) | 本层通过 | archive_damage_never_qualifies_for_404 |

### 写入与恢复读回

| 操作与目标别名 | 请求结果与完成通知 | 退出或中断位置 | 重启前读回 | 重启后独立读回 | 重试与副作用 |
|---|---|---|---|---|---|
| reopen_without_library 写 Local | 同步写入并核对引用 | 释放合成来源、历史和存储句柄，保留引用 | 按对象键校验摘要 | 同进程重新打开 Local，7 处字节和摘要一致，5 处图片可解码，空附件长度 0 | 无来源回读，未重启宿主 |
| classify_and_protect 保护对照 | 拒绝采集 | 未发布引用 | Memory 仅余原有 1 个对象，unselected 字节与 base 版本和指向未变 | 内存对照不涉及重启 | 未生成 404，未传播删除 |

### 限制与复验

本轮只测合成 PNG 和工具附件，未逐格式验证 JPEG、WebP。解码器设置单边 4096 像素及 64 MiB 分配限制。未覆盖真实 RPC、完整工具协议、404 生成、分段封存、产品入口、宿主重启和原生恢复。接通授权来源后需重测位置归属和离线读回。

## 3. 2026-12-24 B04 主线复验

### 版本与验证条件

合入 main 6d2b3375b673935e9dd3e4389fb8d445eb82a408 后，被测提交 505943cd54cbf966eb8cdc1ca7567b6121bda24c。Core 保留 assets、segments 和 versions_a 注册。与[采集层首轮](#2-2026-12-24-b04-采集层)相比，主线新增凭证、分段和版本模块，采集实现与样本未变。沿用首轮环境、隔离、授权替身及预期字节，未连接真实服务。

### 执行与复跑

按首轮步骤重建临时 CODEX_HOME 并清理。crates 下 `cargo test --locked -p macaron-core --test assets` 4 通过，Core Clippy 拒绝警告检查通过。根目录 `pnpm test:rust` 70 通过、0 失败，owned_service 忽略，7 个零测试目标。编辑共享文档期间 `pnpm check:repo` 首次因本轮锚点尚未写入退出 1，补齐后重跑 12 通过、0 失败。

### 逐项实测与写入读回

| 场景与断言 | 实测结果 | 判定 |
|---|---|---|
| MED-01-01 repeat_and_separate_threads | A 两次各 7 处引用，4 个对象。B 同路径拒绝且未外读 | 本层通过 |
| MED-01-01 reopen_without_library | 来源释放后重开 Local，5 处图片及 2 处非图片附件字节、摘要一致，含零字节附件 | 本层通过 |
| MED-01-01 classify_and_protect | 首轮缺失、拒绝、不可用、格式、大小和来源对照全部复现。仅确认缺失可替代，保护对象和基线未变 | 本层通过 |
| MED-01-01 archive_damage_never_qualifies_for_404 | 归档缺失、摘要错误及拒绝均未取得替代资格 | 本层通过 |

### 限制与复验

本轮未将媒体接入正式分段组装，首轮限制仍适用。MED-01 整体验收受阻。
