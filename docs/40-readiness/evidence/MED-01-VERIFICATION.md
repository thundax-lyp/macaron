# MED-01 备份中的关联资源验收证据

[需求](../../10-requirements/REQUIREMENTS.md#7-业务需求与验收) · [验收分册](../READINESS-MEDIA.md#med-01) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

[第 15 轮](#15-2026-12-27-git-发布整合)核对 Git 发布边界。[第 14 轮](#14-2026-12-26-旧快照兼容)验证旧快照查阅和恢复边界。[第 13 轮](#13-2026-12-26-项目恢复整合)核对项目恢复的只读边界。[第 12 轮](#12-2026-12-26-跨轮定位)补测跨轮缺口和缺图定位。[第 10 轮](#10-2026-12-26-local-媒体往返)覆盖正式 Local 用户图片发布、断源读回、原位恢复及回环续聊。保留 [LV01](#lv01-macos-2026-12-25) 结论，三端验收仍受阻。

| 场景编号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|
| <a id="sample-med-01-01"></a>MED-01-01 | macOS Core 合成历史 | 受阻 | [资源读回](#7-2026-12-24-med01a-查询整合复验)离线分段重开核对 5 处归属及字节 | 补真实生成和跨端读取 |
| <a id="sample-med-01-02"></a>MED-01-02 | macOS Core 合成历史 | 受阻 | [资源读回](#7-2026-12-24-med01a-查询整合复验)合成工具与回放引用分列 6 处缺口 | 核对真实协议覆盖 |
| <a id="sample-med-01-03"></a>MED-01-03 | macOS Core 合成历史 | 受阻 | [资源读回](#7-2026-12-24-med01a-查询整合复验)确认缺失、越权与损坏分流，遮盖独立读回 | 补跨端授权与同步保护 |
| MED-01-01 | Linux Core 合成历史 | 受阻 | [内嵌媒体预览](#8-2026-12-25-la06-内嵌媒体预览)重复图片保留 5 处归属 | 联调真实来源、授权与发布 |
| MED-01-02 | Linux Core 合成历史 | 受阻 | [内嵌媒体预览](#8-2026-12-25-la06-内嵌媒体预览)工具附件逐处计数，外置与回放缺口分列 | 联调真实来源、授权与发布 |
| MED-01-03 | Linux Core 合成历史 | 受阻 | [内嵌媒体预览](#8-2026-12-25-la06-内嵌媒体预览)非法指针、错误摘要与占位声明均拒绝 | 联调真实来源、授权与发布 |
| MED-01-03 | Linux 明文 Local | 受阻 | [LA07 组合复验](#9-2026-12-25-la07-组合复验) 越权排除和换图失效通过 | 补真实来源授权和入口联调 |

## 2. 2026-12-24 B04 采集层

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | MED-01-01 Core，关联 TEST-12、图片复用与缺图标记 的部分断言，标准基线 0893a2d |
| 被测交付物 | 366106de2a80441a5802176a055a3b5669aa3e04 的 [assets](../../../crates/macaron-core/src/media/assets.rs) 和[取证场景](../../../crates/macaron-core/tests/domain/media/assets.rs)及[重开验证](../../../crates/macaron-core/tests/integration/media/assets.rs)，提交前同内容工作区 |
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
| 范围 | MED-01-01～03 Core，TEST-12、TEST-35、图片复用与缺图标记 部分断言，标准基线 3b0622a |
| 被测交付物 | 26a8c46549c243facac34d7490e47719208582ec 提交前同内容工作区，[资源接口](../../../crates/macaron-core/src/media/mod.rs)、[遮盖](../../../crates/macaron-core/src/protection/redaction.rs)、[回归](../../../crates/macaron-core/tests/domain/media/records.rs)及[离线读回](../../../crates/macaron-core/tests/integration/media/offline.rs) |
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

MED-01-01～03、BKP-02-02（TEST-12、TEST-35 的 Core 补证）。基线 `e647eaf` 加本轮 [预览模块](../../../crates/macaron-core/src/media/preview.rs) 与[四个集成测试](../../../crates/macaron-core/tests/domain/media/media_preview.rs)，测试二进制 SHA-256 为 `e0975270b9452578e491c4f81cb76bc16faed277fef4f42c5446e9c6685f61a9`。Linux x86_64，rustc 1.99.1，pnpm 12.15.0。单项目明文 Local 默认遮盖范围，直接传入已授权合成 History，使用 Memory，无原生 RPC。两线程复用 [M1 PNG](../../../crates/macaron-cli/tests/archive.rs)，工具附件为 abc 和空串。每次调用重新构造输入与内存存储。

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

## 10. 2026-12-26 Local 媒体往返

### 版本与验证条件

基线 ec381ec5370b0df642fb8fcb91847e4c7cbf7f90，Mac 开发验证。macOS 26.5.1 arm64，Node 24.19.0、pnpm 12.15.0、Rust 1.99.1，Codex CLI 0.180.0 实验接口 stdio。按 [TEST-12](../READINESS-RESTORE.md#test-12) 使用两个临时 HOME、CODEX_HOME、项目和明文 Local 库，正式 setup 与绑定，来源库由目标只读选择。回环 Responses 合成助手答复，不连接真实模型。正文路径指向无效图片，上传一张 PNG、相同内嵌图与一张随后移除的上传图。所有会话操作经官方 RPC。

### 执行与复跑

根目录设置 MACARON_HEADLESS_SHELL 为本机 Google Chrome 可执行文件，运行 `pnpm check:repo`、`pnpm run ci`。进入 crates，设置 LA03_CODEX 为 /Volumes/storage/utm-data/setup/macaron-ci/bin/codex，LA12_CLI 为 target/debug/macaron 的绝对路径。依次执行以下补测。

```sh
cargo test -p macaron-cli --test projects -- --include-ignored --skip publication::reopen --test-threads=1
cargo test -p macaron-app-server --test local official -- --ignored
cargo test -p macaron-cli --test storage_config -- --ignored --test-threads=1
cargo test -p macaron-cli --test credential_handoff chromium -- --ignored
```

初次编译因 Result 别名不明确失败，零测试，显式限定后通过。单跑 projects 的 media_roundtrip 先后各失败一次，thread/rollback 返回 -32600，改为按第二轮 ID 调 thread/revert。增加拒写检查时扁平目录夹具误读子目录报 IsADirectory，改为逐字节比较恢复记录并独立验证未授权。补证中索引先于正文，CI 在仓库检查因缺第 10 轮锚点退出 1，零测试，补齐后复跑。

本轮 debug macaron SHA-256 为 70c48790a2f6d5fc7c804b1892997c3b618e54d74996f0393af3784109597608。按 Git 新增行计算生产 365、测试 389，未计文档。最终仓库检查与 CI 退出 0。Rust 按结果行含子进程 245 通过、0 失败、13 默认忽略，App Server 库、CLI 主程序及三个文档测试目标为零测试。TypeScript App 9、Web 17、启动器 6 通过，含隔离 Chromium。补测退出 0，projects 9 通过，另两次 reopen 子进程各 1 通过，local official、storage_config 忽略项、credential_handoff chromium 各 1 通过，owned_service 由生命周期用例驱动。补测不与 CI 相加。

### 逐项实测与写入读回

| 场景 | 独立预期、操作与实测 | 判定 |
|---|---|---|
| MED-01-01、BKP-02-01 | [宿主用例](../../../crates/macaron-cli/tests/restore/media.rs)经 thread/start、两轮 turn/start、thread/fork 和 thread/revert 构造两个分支。仅显式 original 且重复提供两条 allow-image 路径时可发布。预览去重后原图 1、缺失引用 2。按合成 PNG 原始字节清点库内独立对象仅 1 份 | Mac 子集通过 |
| MED-01-02、BKP-02-02 | [Core 合成](../../../crates/macaron-core/src/backup/media_tests.rs)经原文暂存及回执重开。生成、动态工具、MCP 图片及二进制共 4 引用、2 对象，逐项核对内容、摘要与投影，错位授权和错误指针拒绝。Compacted 和 ReplaySource 各两处依赖分别列出，不能封存 | Core 子集通过 |
| MED-01-03、MED-02-03 | 无许可、硬链接、符号链接均无 404。Unix 无读权限时两条分支各拒绝 1 处，另 2 处明确缺图仍单列。损坏来源后旧确认失败。脚本化 RPC 同码不同消息、异码同消息均不能证明缺失。正文、未知 fileId、占位和冲突来源未请求读取。参数互斥见 [CLI](../../../crates/macaron-cli/tests/args.rs) | Mac 子集通过 |
| MED-02-01、MED-02-03 | 移除原图并移走来源宿主目录。目标按版本、线程与映射确认，破坏共享对象后分别拒绝，两次恢复记录均未变化、阅读失败，未收到模型请求。修复合成样本后重新执行原确认并独立 thread read，原线程 1 轮，Fork 2 轮。各 3 引用，前两图与独立输入相等，第 3 图标记 missing 且异于原图 | Mac 子集通过 |
| MED-02-02 | 每个目标另起 App Server，thread/resume 后主动续聊。逐项核对回环 input 中正文后连续三图的 image_url 与断源阅读结果完全相同，撤销轮只在 Fork 中出现 | 仅回环通过 |

### 限制与复验

三端预期见 TEST-12。未验证 Linux、Windows、九向组合、真实模型、同步回传或连续换机。生成图及工具只验证合成 Core 归档，未验证真实宿主生成和工具、压缩载荷、原生转换或界面展示。路径式 RPC 无原子句柄保证，未模拟同用户并发换入换出。未验证真实用户数据。维持三个需求部分实现、正式验收受阻。

## 11. 2026-12-26 加密整合

整合 #65 的 28324626d6d974847580561ee0ed21f60745d6cb 与第 10 轮 e53f340ecee7f178a20a9f87f96b8eebdda80b7c，合并点 f79211c875bd959b516257251ae3da2c451286fe。未改编解码、凭证库、依赖锁或单项回执。第 10 轮环境，修复后 debug macaron SHA-256 为 8e6b6b40470d812727dae417bf490623e88c56eac79cf08abef9920514fd14c5。相对 #65 按 Git 新增行统计生产 366、测试 563。

MED-01-01、MED-01-03、MED-02-01、MED-02-03、BKP-02-01，关联 [CFG-03 第 4 轮](CFG-03-VERIFICATION.md#4-2026-12-26-整合新版回执)。在 crates 运行 `cargo test --locked -p macaron-cli --test projects media_locked -- --ignored`。初次 1 失败，加密备份成功，目标已解锁但媒体单独按明文打开，恢复预览失败。改用当前配置下已附加解锁能力的同一 Local 实例后 1 通过。

[加密媒体用例](../../../crates/macaron-cli/tests/restore/media.rs)经隔离子进程调用正式 CLI 分派，复用内存凭证库及合成解锁输入。来源和目标各自绑定，官方宿主与回环响应器同第 10 轮。锁定发布失败且库字节不变。解锁后明确授权外置 PNG，原文发布并删除来源图片，移走来源宿主目录。目标加入同一加密库，物理文件未命中 PNG、对应 Base64、图片文件名和合成正文。错误恢复密钥及锁定确认均未产生恢复意图。解锁并确认恢复、阅读后 prepared 为真，独立读取的图片数据 URL 与输入一致。再次锁定拒读，库字节未变。未用真实系统凭证库，未在该加密样本单独重启续聊。重启与 404 的媒体位置由明文组核对。其他限制同第 10 轮。

根目录 `pnpm check:repo` 与 `pnpm run ci` 均退出 0。Rust 含子进程 248 通过、0 失败、17 默认忽略、5 个零测试目标同第 10 轮。TypeScript 32 通过含 Mac Chromium。按四条带 --locked 的串行命令复跑，projects 11 通过（含第 10 轮媒体往返、第 11 轮加密媒体及 #65 原有恢复），另两次 reopen 各 1 通过，encrypted::driver 由父场景逐次驱动。credential_handoff 8、storage_config 25、local official 1 通过。补测无失败或零测试，不与 CI 累加。MED-01、MED-02、BKP-02 仍为部分实现，验收受阻。

## 12. 2026-12-26 跨轮定位

MED-01-01～03、BKP-02-01～02，关联 TEST-12。独审第 1 轮 P2。上次自审与候选为 f67e05e8987e8f17cfe444ab06228e56c9c8774c，主线仍为 28324626d6d974847580561ee0ed21f60745d6cb。第 11 轮环境不变。提交前同内容 crates 树 bb82166dabc71a2789d18c1f9f6e5d45d6294889，debug macaron SHA-256 为 0477e5214728d13b8e66556b8c8af3c7d203005bd17b9a9c8e16ed2124bdee9e。相对上次候选新增生产 50 行、测试 87 行，相对主线合计生产 409、测试 650 行。

在 crates 执行 `cargo test --locked -p macaron-cli --test projects media_positions -- --ignored`。新增[隔离宿主样本](../../../crates/macaron-cli/tests/restore/media.rs)先复现 1 失败，第一处 record 为 null，预期 0。修复后 1 通过。一个项目的第一条线程连续三轮，用户图片均位于 /content/1/path。第二条线程仅有可发布的文本问答。完成合成对话后第一张不授予读取权，第二张截断为 PNG 文件头，第三张删除，原文备份仅允许后两张。

- 预览和答复 original 后的现场结果都按同一线程及相同指针定位。按输入顺序计入助手回复，mediaIssues 的 Denied、Corrupt 分别在记录 0、2，missingMedia 仅含记录 4。两次结果均未命中图片文件名或 sourceKey。预览去重资源 0，受阻 2，明确缺失 1，404 不计入原图。第二线程发布成功，问题线程跳过，部分结果退出 1。位置描述本次来源采集，不承诺被跳过线程已归档。
- 独立读回沿用第 10 轮 media_roundtrip。预览和成功发布均返回两个分支各自的记录 0、指针 /content/3/path。断源后重新授权读取及重启回环的原图、占位与分支顺序断言仍通过。
- 根目录 pnpm run ci、pnpm check:repo 退出 0。Rust 含子进程 248 通过、0 失败、18 默认忽略、5 个零测试目标同第 10 轮，TypeScript 32 通过含 Mac Chromium。第 11 轮四条串行补测退出 0，projects 12 通过、两次 reopen 各 1 通过，encrypted::driver 由父用例驱动，credential_handoff 8、storage_config 25、local official 1 通过。补测无零测试或失败，不与 CI 相加。第 10、11 轮跨端、真实模型和工具、同步及其他限制保持。正式验收仍受阻。

## 13. 2026-12-26 项目恢复整合

MED-02-01～03、RST-01-01，关联 TEST-12，回归 MED-01-01～03 与 BKP-02-01～02。第 12 轮候选 43f779817da4f6a25c272b553014d423775f35aa 通过独立复审后整合 #66 主线 4a3c87110976e3384fca648884cd69d4704d6907。沿用第 11 轮 Mac 环境及指定 Codex 0.180.0。提交前 crates 树 c072c3a0cb973b17a6d6b612c2d8f414aae8bad1，debug macaron SHA-256 为 715b2feca25a4fbd3c305f6ebe57af1dcb990b7aae0c20ed42095c15f7df32a7。相对主线新增生产 424 行、测试 782 行。

在 crates 执行 `cargo test --locked -p macaron-cli --test projects media_project -- --ignored`。两个隔离宿主，合成来源项目两个线程含相同内嵌 PNG，其中一个含回环模型触发的只读工具轮。预期后者只供查阅。整合初测 1 失败，dry-run 误退 0。项目计划改为单列 archiveOnly 并仅从唯一 restore 问题取写入确认后 1 通过。追加列表核对时，首次串行 projects 14 通过、1 失败，限定项目再跑 1 失败，均因预期列表立即显示 1 项，实际为 0。改为按 ID 验证写入，列表仅检查无额外项，单测 1 通过。

- 预览、待确认、部分执行均退出 1。只读项 prepared 为 false，无目标 ID。确认前无写入意图，确认后仅有一个目标对应的 4 个回执文件。可恢复项 prepared 为 true，association 为 verified。重启后经 thread/read 核实目标项目，活动和归档列表未发现其他目标。列表不证明隐藏线程不存在。
- 项目确认后直接查阅受限项仍退出 1。单项另授 offlineRead 后可读回相同 PNG。再次规划只读项仍为 archiveOnly，成功项为 verifyExisting，回执与来源归档文件保持不变。
- 根目录 pnpm run ci 退出 0，Rust 含子进程 249 通过、0 失败、22 默认忽略、5 个零测试目标，TypeScript 32 通过含 Mac Chromium。沿用第 11 轮串行补测，projects 另加 `--skip project_hundred`，15 通过、3 过滤，reopen 子进程两次各 1 通过，encrypted::driver 由父用例驱动。credential_handoff 8、storage_config 25、local official 1 通过。补测无零测试，不与 CI 相加。
- 在 crates 单独执行 `CARGO_TARGET_DIR=target/med01release cargo test --release --locked -p macaron-cli --test projects project_hundred -- --ignored --test-threads=1`，1 通过、17 过滤，1300.61 秒。release macaron SHA-256 为 5c90fc98dffb9f4b638a59307653095296dbe0e14e8d387779bda10eff19caf8。该轮启动于修正混合项目列表断言之前，生产代码与百线程用例未变。仅验证功能，不作性能结论。
- pnpm check:repo 通过。工具轮与用户图片共存样本未验证真实工具返回附件。第 12 轮跨端、模型和同步等限制保持，正式验收仍受阻。

## 14. 2026-12-26 旧快照兼容

MED-01-02、MED-02-01～03，关联 REL-03-01 与 TEST-12。第 13 轮 bcb4956d26ec97a2b8472c9e02ed9e93fadcc4f5 全量只读自审指出缺索引的旧媒体原文无法通过副本读取校验。第 13 轮 Mac 环境不变。修复后 crates 树 54653bbf0b7a4308b1f7c4989f59c535d4bbc849，debug macaron SHA-256 为 60a7437ae290e5ffe6204f12fcd3e2489af43aa5f715af14a21f55872b12c4c1，release 为 a2edb88b42b846c18c787623619e8e8f73437377ba0005d0c34a818c2cddf64f。相对 #66 主线新增生产 472 行、测试 878 行。

- 在 crates 用 `git archive 4a3c87110976e3384fca648884cd69d4704d6907 -- .` 导出到本克隆 target 下独立构建目录，以该目录 Cargo.toml 执行 `cargo build --locked -p macaron-cli`。旧版 SHA-256 为 eada3e76e4c2fb3433a4f1491113dfbcca4882b418cddb0fc8647cabf70b837a。设置 MED01_PREVIOUS_CLI 指向该二进制，运行第 13 轮 media_project 命令。未设置时只运行混合项目部分。
- 旧版实际发布含相同内嵌图的两条合成线程，分别生成默认快照和原文快照。修复前 1 失败，普通许可读回一致，但原文副本预览 archiveOnly 为 null。修复后单独回归 1 通过，最终合并混合项目再跑 1 通过。普通许可下旧版与新版历史 data 一致，原文未授权时两版均拒读。旧版无法为含图原文生成恢复问题，故单版本阅读许可由新版显式授予，前后两版在同一许可下独立读回 data 一致，无 resources 或图片字节。仅有阅读确认，无新线程或写入意图。共享同图的另一线程与普通入口的原文读取均被拒绝。来源库文件名与内容前后完全一致。
- `cargo test --locked -p macaron-core --lib original_tool_attachments` 1 通过。新格式校验阳性对照成功。删除 media、置空、未知 V2、空 V1、删除引用字段均在反序列化或写入计划共用的原文校验处被拒绝。此为 Core 反例，不涉及篡改宿主存储。缺索引且保留新版摘要无法通过旧记录校验。
- 根目录 pnpm run ci 通过。Rust 249 通过、0 失败、22 默认忽略、5 个零测试目标，TypeScript 32 通过含 Mac Chromium。沿用第 13 轮串行命令并设置 MED01_PREVIOUS_CLI，projects 15 通过、3 过滤，两次 reopen 各 1 通过，credential_handoff 8、storage_config 25、local official 1 通过。无零测试或失败。
- 第 13 轮 release 百线程命令 1 通过、17 过滤，用时 430.71 秒。pnpm check:repo 通过。仅覆盖 #66 明文 Local 升级样本，未验证更早版本或旧加密库升级。第 13 轮其余限制保持，正式验收仍受阻。

### 兼容范围静态核对

650dfb1bc7bb4f49a069f8550be15be03818f8b7 复审指出未合入候选 43f7798 和 bcb4956 的 media 裸数组不能读取。按 REL-03-01 的支持矩阵，本轮承诺限上述 #66 主线明文 Local 样本，不承诺迁移分支中间格式。保留拒绝行为。静态检查 [MediaIndex](../../../crates/macaron-core/src/snapshot/model.rs) 和[清单加载函数 load](../../../crates/macaron-core/src/repository/mod.rs)，裸数组不符合 V1 枚举，解码失败返回 Invalid。末版加载失败时备份准备提前返回，不推进目录。[单项验证](../../../crates/macaron-core/src/restore/mod.rs) 核对选中版本至末版，[项目发现](../../../crates/macaron-core/src/restore/project.rs) 核对来源清单，遇该格式均无法生成对应写入计划或成功回执。后续版本不受支持也可能阻止早期版本的副本验证。未对临时格式执行运行时测试。此补充只涉及文档，沿用第 14 轮被测代码树。

## 15. 2026-12-27 Git 发布整合

MED-01-01～03、MED-02-01～03、BKP-02-01～02，关联 TEST-12、REL-03-01。第 3 轮独审候选 f3b11f5dd51b9cc709dcadc8de4a4018569da65a 的远端检查和 GitHub Codex Review 已通过，因 #68 主线推进及冲突，结论不沿用到新提交。整合主线 93b56fe7b296074961074f0eb2d784eb19c65eca，保留 Git 批次对账、单项来源打开方式及媒体逐引用校验，Readiness 按行保留双方证据。

沿用第 14 轮 Mac 环境和隔离宿主，Codex 0.180.0。提交前 crates 树 d8131d2726cba65415999ff7036f9a73fd9d6d18，macaron SHA-256 分别为 debug ff803e5e135683ebb5188a902ba88db2766fd25bf9d2e1f8a2f47111151ce9f7、release dc122b37f4c4b7ea459740b418524d540e5bb793ef4c938390cfdedafab028ff。相对 #68 新增生产 479 行、测试 948 行，共 1427 行。测试比估算多 48 行，用于 Git 组合验证。仅放宽 [Git 样本](../../../crates/macaron-cli/tests/projects/git.rs) 三个辅助函数至父测试模块可见。

- 在 crates 执行 `cargo test --locked -p macaron-cli --test projects media_project -- --ignored`。独立样本、复用 Git 辅助函数、补齐授权读回后三次各 1 通过，19 过滤。最终[混合项目测试](../../../crates/macaron-cli/tests/restore/media.rs)将同一合成项目绑定到私有 file 裸仓库。两条线程内嵌同图，其中一条含回环工具轮。预览、原文确认、原确认重放附加 --allow-image 均退出 1，published 为 false、storage 为 git，分别用 git rev-parse HEAD 读回引用未动。
- 不带路径授权时首次确认成功且引用推进，重放复用同一快照并返回 changed=false，引用不再推进。两次均标识 Git，无 Local 离线授权结果。含图项只给出 offlineRead，archiveOnly 为真，newThread 为假。副本读取先拒绝，另行授权后读回正文，无原图字节或 resources 字段，无恢复写入意图，Git 引用未变。
- 根目录 `CHROME_HEADLESS=1 pnpm run ci` 退出 0。Rust 254 通过、0 失败、23 默认忽略、5 个零测试目标。TypeScript 32 通过含 Mac Chromium。第 14 轮串行补测沿用 MED01_PREVIOUS_CLI 并设置 CHROME_HEADLESS=1，projects 17 通过、3 过滤，reopen 两次各 1 通过，credential_handoff 9、storage_config 25、local official 1 通过，无失败或零测试。包括 Git 原批次中断、迟到推送和文本两版恢复，Local 混合计划、旧格式升级、缺图定位、断源回环、加密及锁定。Git 中断样本使用文本，含图样本验证正常重放，未模拟含图批次中途断连。
- 第 13 轮 release 百线程命令 1 通过、19 过滤，367.73 秒。pnpm check:repo 通过。仅覆盖 macOS 开发验证，Git 使用本机隔离仓库。未验证真实远端、其他平台及九向组合、真实模型与工具附件、同步回传和旧加密库升级。第 14 轮兼容范围不变，三项需求仍部分实现、正式验收受阻。

整合 #69 文档主线 eb8e6eb72569db9276cfa95e3ea7b2b7027ec286 时按行保留 M1 与本轮证据。#68 和 #69 的 crates 树均为 0e92db8b4372c0d263f7ab79da836ddca38d75e4，合入文档后候选 crates 树仍为上述 d8131d2，沿用 11a3c5664587af37c41b487f0fa72aaf49429e83 的开发验证。仅重新检查文档与仓库规范。本轮不计入中间阶段 6 组或最终阶段 9 组验收。

<a id="evidence-med-01-01"></a>

## MED-01-01 保存关联资源

| 现行需求号 | 旧样本号 | 适用条件 | 验收状态 | 判定依据与轮次链接 | 剩余缺口与下一步 |
|---|---|---|---|---|---|
| [MED-01-01](../../10-requirements/REQ-MEDIA.md#med-01-01) | — | macOS arm64，CLI，官方宿主 0.180.0 | 受阻 | [原图读回与两级许可](#media-permissions) 合成样本通过 | 未补 Linux、真实跨机、旧 CLI 的方向对照 |

<a id="media-permissions"></a>

### 2026-12-29 原图读回与两级许可

基线 d969df8，使用临时 CODEX_HOME、隔离的来源和目标、回环响应、合成 PNG。工作区摘要算法见 [REL-03-02](REL-03-VERIFICATION.md#legacy-refusal)。

1. 首轮断源读回返回 1，用例预期 0。目标端只确认了快照阅读，未授权来源。修正样本后，删除外置原图、断开来源宿主，目标先凭副本阅读许可单独读取得到拒绝，再显式授权来源，读回数据 URL 与原图字节编码一致。仓库文件字节未变。[media_after_source_disconnect](../../../crates/macaron-cli/tests/restore/media.rs) 在摘要 `ea583dd11013d4a331eccd17710bd0d5099da9e9b59ac41b26cb2cade97b54c5` 的扩展回归通过。
2. 同一轮 `pnpm test:extended --backend all` 中，`media::media_project` 和 `media::git_media_project` 均在共用 Local 步骤出现读取返回 1、预期 0。原样重跑复现。只改媒体样本，增加来源授权前拒绝和授权后读回对照。保持产品授权校验和重试回执断言。新摘要 `759baa973f2b20c87d55065171ecb9eeec58c75c5509b883f8bb7b9807d6fed8`，运行 `pnpm test:extended media::media_project media::git_media_project`，两项通过。Git 专项单独计，不扩大 Local 结论。

未设置 MED01_PREVIOUS_CLI，未执行该可选历史客户端分支。当前结果限指定样本，不覆盖所有图片位置、权限和损坏组合。
