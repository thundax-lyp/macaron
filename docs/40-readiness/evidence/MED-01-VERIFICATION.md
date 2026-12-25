# MED-01 备份中的关联资源验收证据

[需求](../../10-requirements/REQUIREMENTS.md#7-业务需求与验收) · [验收矩阵](../ACCEPTANCE-MATRIX.md#med-01) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

[LV01 本轮实测](#lv01-macos-2026-12-25)，双平台验收受阻。

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| MED-01-01 | macOS Core 合成历史 | 受阻 | [资源读回](#7-2026-12-24-med01a-查询整合复验)离线分段重开核对 5 处归属及字节 | 联调正式发布与查看 |
| MED-01-02 | macOS Core 合成历史 | 受阻 | [资源读回](#7-2026-12-24-med01a-查询整合复验)合成工具与回放引用分列 6 处缺口 | 核对真实协议覆盖 |
| MED-01-03 | macOS Core 合成历史 | 受阻 | [资源读回](#7-2026-12-24-med01a-查询整合复验)确认缺失、越权与损坏分流，遮盖独立读回 | 联调宿主授权和同步保护 |
| MED-01-01 | Linux Core 合成历史 | 受阻 | [内嵌媒体预览](#8-2026-12-25-la06-内嵌媒体预览)重复图片保留 5 处归属 | 联调真实来源、授权与发布 |
| MED-01-02 | Linux Core 合成历史 | 受阻 | [内嵌媒体预览](#8-2026-12-25-la06-内嵌媒体预览)工具附件逐处计数，外置与回放缺口分列 | 联调真实来源、授权与发布 |
| MED-01-03 | Linux Core 合成历史 | 受阻 | [内嵌媒体预览](#8-2026-12-25-la06-内嵌媒体预览)非法指针、错误摘要与占位声明均拒绝 | 联调真实来源、授权与发布 |
| MED-01-03 | Linux 明文 Local | 受阻 | [LA07 组合复验](#9-2026-12-25-la07-组合复验) 越权排除和换图失效通过 | 补真实来源授权和入口联调 |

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

## 4. 2026-12-24 MED01a 资源读回

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | MED-01-01～03 Core，TEST-12、TEST-35、UT-10 部分断言，标准基线 3b0622a |
| 被测交付物 | 26a8c46549c243facac34d7490e47719208582ec 提交前同内容工作区，[资源接口](../../../crates/macaron-core/src/media_a.rs)、[遮盖](../../../crates/macaron-core/src/redaction.rs)、[回归](../../../crates/macaron-core/tests/media_a.rs) |
| 环境 | macOS arm64，Rust 1.99.1，pnpm 12.15.0，锁定依赖，Local 与 Memory，无原生服务 |
| 隔离与样本 | 临时空 CODEX_HOME，独占临时目录、合成线程 A，授权替身只允许指定路径，工具和回放引用不外读 |
| 独立对照 | mixed 的 4 条记录对应 5 个位置，预期为同一 3×2 PNG。missing 预置 keep 对象，另一存储在同键注入错误字节 |

### 执行与复跑

1. 在 crates 导出由 mktemp -d 创建的 CODEX_HOME。首轮基于 c304bce，执行 `cargo test --locked -p macaron-core --test media_a`，3 通过，mask 返回 Unsupported，退出 101。生成图未列入非问答类型，导致问答索引降级。整合 3b0622a 后在 segments::project 补列 imageGeneration，增加缺失图遮盖与索引断言。
2. 重跑同命令 5 通过。`cargo test --locked -p macaron-core --test segments --test redaction` 分别 5、6 通过。`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings` 通过。`cargo test --workspace --locked` 106 通过、0 失败，6 个空目标，另 1 个目标仅含由 TypeScript 启动的 owned_service，本轮忽略。
3. 每轮退出用 rmdir 清理空 CODEX_HOME，Local 夹具析构清理目录，重新建空目录可复跑。断言失败返回非零。根目录 `pnpm check:repo` 12 通过，0 失败。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| MED-01-01 混合图片 | 正向 | 去重且按位置读回，生成图不进问答 | 上传、内嵌、生成、动态及 MCP 图片共 1 个对象，5 处逐字节一致，生成图投影为空且无降级 | 本层通过 | offline、mask |
| MED-01-02 引用覆盖 | 反向 | 缺失逐条列出 | Compacted 与 ReplaySource 各 2 条 references，动态及 MCP 各 1 条，6 处按顺序返回位置，无完整采集许可 | 本层通过 | gaps |
| MED-01-03 来源确认缺失 | 正向 | 仅明确不存在生成标记 | missing 为真，404 图格式 PNG，引用摘要与实际占位字节一致，导出遮盖 1 处后占位字节不变 | 本层通过 | missing、marked_copy |
| MED-01-03 非法来源与归档 | 反向 | 拒绝共享越权、未知占位、非法指针和损坏 | 同摘要跨位置 Denied，未知占位和前导零指针 UnknownSource，未授权路径 Denied，错字节 DigestMismatch | 本层通过 | offline、missing |
| MED-01-03 遮盖依赖 | 双向 | 仅完整授权图片通过，不回退 | 未提供许可时批次退出码 1，错误许可与工具文本附件均 Unsupported。合规图片保留，密码值变为三星，恢复候选返回 QueryOnly | 本层通过 | mask |

### 写入与恢复读回

| 操作 | 写入与独立读回 | 重试与保护 |
|---|---|---|
| offline | 同步写入分段、投影、索引和图片，释放来源与 Local 句柄后按索引重开，再按位置和独立授权核对 | 同目录执行两轮，五处均相同 |
| mask | 仅将返回的图片、遮盖分段、索引和回执写入另一空 Memory，按回执摘要 reopen 后查询文字并读图 | 未调用原生写入，缺许可不产生副本 |
| missing | 原有 keep 和占位共 2 个对象，独立取回 keep 内容不变 | 拒绝项无资源授权，不产生删除操作，未运行同步协调器 |

### 限制与复验

许可由可信采集在进程内生成，离线对照保留独立授权清单。未验证跨进程授权封存、真实工具与压缩回放协议、原生路径授权、宿主重启、CLI、发布及删除同步。未做图片 OCR 或语义识别，不能据此认定图片无敏感信息。接入真实来源及存储后需按 TEST-12、TEST-35 复验，产品验收受阻。

## 5. 2026-12-24 MED01a 主线复验

被测版本 3dfe1b3c3df4200e2d165c18ecb0d9521410c326，整合 a6ed196 的 binding、preferences_a 与对应证据，锁文件不变。沿用[第 4 轮](#4-2026-12-24-med01a-资源读回)的环境、隔离、命令、预期与清理步骤。专项 5 通过，segments 5、redaction 6 通过，格式与 Clippy 通过。工作区 111 通过、0 失败，6 个空目标，owned_service 单独忽略。仓库检查 12 通过。

| 场景 | 复验与独立读回 | 判定 |
|---|---|---|
| MED-01-01 | offline 两轮重开 Local，五处同图字节一致，生成图不进入问答。mask 仍只有一份图片 | 本层通过 |
| MED-01-02 | gaps 顺序返回六个未覆盖位置，无法取得完整许可 | 合成协议通过 |
| MED-01-03 | missing、marked_copy 核对占位摘要和遮盖读回，拒绝未知占位、错摘要、非法位置与越权，keep 不变。mask 从独立 Memory 读回遮盖文本及图片，拒绝恢复及未核附件 | 本层通过 |

真实来源、正式发布、同步保护及跨设备验证仍受阻，沿用第 4 轮限制。

## 6. 2026-12-24 MED01a 引用复验

### 版本与验证条件

主线 a6ed196，被测 95ff309f0786a4ea9f981935381a98dbe8618a2e。沿用[第 4 轮](#4-2026-12-24-med01a-资源读回)的环境、样本、隔离和清理步骤。新增双缺图、普通生成图与占位同键、内嵌值替换和归档转恢复准备。缺失标记按独立授权 Expected.missing 保存，位置统一为 Position，原引用字符串摘要由 Grant 绑定。

### 执行与复跑

初次增加 unknown_receipt 时专项 5 通过、1 失败，退出 101，两处缺图只返回一个缺口。共享写入及读回缓存后，在 crates 重跑 `cargo test --locked -p macaron-core --test media_a` 7 通过，`cargo test --locked -p macaron-core --test media_restore --test assets --test segments --test redaction` 分别 4、4、5、6 通过。第 4 轮格式、Clippy 命令通过，工作区 113 通过、0 失败，6 个空目标，owned_service 忽略。根目录 `pnpm check:repo` 12 通过。

### 逐项实测与独立读回

| 场景与断言 | 实测与保护对照 | 判定 |
|---|---|---|
| MED-01-01 offline、mask | 两轮重开 Local，5 处按原授权读取同图。保持授权和引用对象不变，改写内嵌 URL 为非法字符串或错误数据均返回 DigestMismatch。遮盖后另一 Memory 仍可查询图片，拒绝恢复 | 本层通过 |
| MED-01-02 gaps | 6 处缺口按位置保留，无完整许可 | 合成协议通过 |
| MED-01-03 unknown_receipt、marker_collision | Memory 首次写入后丢回执，独立计数 1 个对象，两处均为 Archive(Unknown)，无授权或完整许可。若再次 put 相同字节会成功，断言可检出重写。普通对象与占位同键也保留两处失败 | 本层通过 |
| MED-01-03 missing、marked_copy | collect 产出直接进入 media_restore::prepare，missing 为真，原位置和完整 PNG 数据 URL 一致。非法指针与独立授权不符时返回 Denied，未知占位与坏摘要继续拒绝，keep 不变，导出保留占位字节 | 本层通过 |

本轮只到恢复准备，未注入真实目标。独立授权清单仍由可信调用方保管，沿用第 4 轮其余限制及复验要求。

## 7. 2026-12-24 MED01a 查询整合复验

被测版本 257d00aad7babaac4c0fda101c97ad227527edf3 整合主线 eab7286 的 reader 及对应证据，未改锁或资源实现。按[第 6 轮](#6-2026-12-24-med01a-引用复验)相同条件、隔离样本和命令重跑并清理。media_a 7、media_restore 4、assets 4、segments 5、redaction 6 通过。工作区 116 通过、0 失败、6 个空目标，owned_service 单独忽略。格式、Clippy、仓库检查（12 项）通过。

| 场景 | 复验与独立读回 | 判定 |
|---|---|---|
| MED-01-01 | 两次重开 Local，核对 5 处字节，替换内嵌值后拒绝。独立 Memory 遮盖副本仅查询，图片可读 | 本层通过 |
| MED-01-02 | 两类工具和两类合成回放记录逐引用列出 6 处缺口 | 合成协议通过 |
| MED-01-03 | 同键丢失回执保留两处失败，未授权和损坏无替代，保护对象不变。确认缺失的 PNG 可直接按原位准备恢复，保留标记 | 本层通过 |

本轮未联调正式查询入口、跨进程授权与真实恢复，沿用第 6 轮限制。正式验收受阻。

## 8. 2026-12-25 LA06 内嵌媒体预览

### 版本与验证条件

MED-01-01～03、BKP-02-02（TEST-12、TEST-35 的 Core 补证）。基线 `e647eaf` 加本轮 [预览模块](../../../crates/macaron-core/src/media_preview.rs) 与[四个集成测试](../../../crates/macaron-core/tests/media_preview.rs)，测试二进制 SHA-256 为 `e0975270b9452578e491c4f81cb76bc16faed277fef4f42c5446e9c6685f61a9`。Linux x86_64，rustc 1.99.1，pnpm 12.15.0。单项目明文 Local 默认遮盖范围，直接传入已授权合成 History，使用 Memory，无原生 RPC。两线程复用 [M1 PNG](../../../crates/macaron-cli/tests/archive.rs)，工具附件为 abc 和空串。每次调用重新构造输入与内存存储。

### 执行与复跑

根目录设置临时独立 CODEX_HOME、CARGO_BUILD_JOBS=2 和 RUST_TEST_THREADS=2。依次执行 `pnpm check:rust`、`pnpm build:rust`、`pnpm run test:rust`，退出均为 0。工作区 141 通过、0 失败、1 忽略（owned_service 留给生命周期测试）。App Server 库、CLI 库和主程序的单测以及三个包的文档测试均为 0。

取本次 Cargo 输出的 media_preview 可执行文件为 BIN，TRACE 指向隔离临时文件。执行 `strace -f -qq -e trace=%file,%network -o "$TRACE" "$BIN" --test-threads=2`，退出 0，4 项复跑通过，不重复计数。检查全部 15 条记录，只有启动和运行库、终端等环境探测，未访问两个 la06-forbidden 路径，无网络调用或文件写打开。跟踪文件由观测工具生成，预览无持久化目标。

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测与用例定位 | 判定 |
|---|---|---|---|---|
| MED-01-01 重复图片 | 正向 | 用户两处、生成与两类工具各一处 | repeated_content 核对 5 个位置及来源键，同一份 68 字节 PNG | 本层通过 |
| MED-01-02 工具引用 | 正向 | 重复附件两处，空附件一处 | repeated_content 保留 3 个独立指针，长度 3、3、0 | 本层通过 |
| MED-01-02 混合缺口 | 反向 | 仅保留正常图，逐处报告其余依赖 | external_and_invalid 保留 1 处，拒绝本地路径、不支持远程 URL、未知占位、仅 URI、损坏附件及回放与压缩引用 3 处，共 8 处缺口 | 本层通过 |
| MED-01-03 非法引用 | 反向 | 相同内容不得放宽归属或接受坏摘要 | a_shared_digest 改摘要首字节得 DigestMismatch，前导零、文本指针、跨线程与来源键替换均 UnknownSource。duplicate_identity 拒绝重复线程和不一致的事件封装 | 本层通过 |
| BKP-02-02 内容复用 | 正向 | 按输入独立解码并用 Sha256 计算三份摘要 | repeated_content 的 8 处归属对应 3 份内容，长度及摘要全部相等。PNG 另经 base64 -d 和 sha256sum 核对为 `431ced6916a2a21a156e38701afe55bbd7f88969fbbfc56d7fe099d47f265460` | 本层通过 |

### 限制与复验

本轮只验证内存预览，不签发许可。未验 Sync App Server 预览、真实来源、遮盖发布、离线查看、压缩还原或继承位置。LA07 重验许可和字节，LA08 串联采集与引用闭包后再验。正式验收受阻。

## 9. 2026-12-25 LA07 组合复验

Linux 单项目明文 Local，MED-01-03 越权图片排除和换图失效通过。构建、样本、命令、独立读回和限制见[组合复验](SEC-01-VERIFICATION.md#13-2026-12-25-la07-组合复验)。正式验收仍受阻。

## LV01 macOS 2026-12-25

MED-01-01 A 条目图片引用匹配独立 PNG 摘要，未输出内嵌原图。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。
