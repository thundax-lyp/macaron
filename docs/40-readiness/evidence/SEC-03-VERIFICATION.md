# SEC-03 原文与遮盖表示开发验证

[需求](../../10-requirements/REQUIREMENTS.md#req-sec-03) · [验收矩阵](../ACCEPTANCE-MATRIX.md#sec-03) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

[Mac 开发断言](#2-2026-12-27-mac-开发验证)通过，正式验收受阻。覆盖 Local Backup、单会话导出和用于交叉核验的读取、恢复。SEC-03-01、Sync、Skill、真实凭证库和跨实机不在本轮。沿用 [SEL-02 第 4～5 轮](SEL-02-VERIFICATION.md#4-2026-12-27-跨入口去重)的旧包及恢复边界、[CFG-03](CFG-03-VERIFICATION.md)的加密 Local 前提。

| 场景 | 环境 | 验收 | 判定依据 | 剩余缺口 |
|---|---|---|---|---|
| SEC-01-01、SEC-01-02 | Mac Core、CLI | 受阻 | 字节、提示、取消与范围失效 | 三端及 Skill 输出 |
| SEC-02-01～04 | Mac Local | 受阻 | 两种存储读回、遮盖包拒写 | 跨端继承历史、Sync |
| SEC-03-02～04 | Mac CLI | 受阻 | 两种顺序及独立目标确认 | Sync、Skill 和三端正式验收 |
| SEC-03-05 | Mac CLI | 受阻 | 默认选同版原文，风险仍阻断模型。指定遮盖及新版仅遮盖均跳过 | [RST-04 第 7 轮](RST-04-VERIFICATION.md#7-2026-12-26-m1-正式验收)要求的可供模型使用的完整原文与实际遮盖表示对照仍缺 |
| CFG-03-02 | Mac 隔离目标 | 受阻 | 独立凭证、断源续聊及损坏拒写 | 异机实测及独立安全评审 |

## 2. 2026-12-27 Mac 开发验证

### 版本与验证条件

- TEST-02、TEST-07、TEST-09。基线 6dffcd75707b8abfbc1a3e4cd20c71b40631d4ea。相对基线的 git diff --binary -- crates scripts/tests/credential.mjs 摘要 SHA-256 为 ed1d5437609f1fd80ccfebfcc42a0508874c8bfcaa4e0085696770f7fc8f6d2d，debug macaron SHA-256 为 9e76f57406ad896e268fe9d9fbbf6b49e59aa6d4b7b71274a7658eec4fff4695。生产新增 393 行，测试新增 424 行。
- macOS 26.5.1 arm64，Rust 1.99.1、Node 24.19.0、pnpm 12.15.0。官方 Codex 0.180.0 stdio App Server，回环合成应答。每组重建临时 HOME、CODEX_HOME、绑定项目与仓库。明文走实际 CLI，加密走同一 CLI dispatch 的测试子进程，替换桌面输入和系统凭证库。Chromium 用独立用户目录和模拟钥匙串。未访问个人会话。
- 三端业务预期一致。仅在 Mac 实测浏览器。Linux、Windows 和正式跨端组合待验。未把同一 Mac 的两套宿主算作异机。

### 执行与复跑

根目录执行以下命令。项目测试自动清理隔离根。仅保留计数及脱敏断言。

~~~sh
export LA03_CODEX=/Volumes/storage/utm-data/setup/macaron-ci/bin/codex
export PATH="$(dirname "$LA03_CODEX"):$PATH"
export MACARON_HEADLESS_SHELL="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
export CODEX_HOME="$(mktemp -d)"
pnpm check:repo
pnpm run ci
export LA12_CLI="$PWD/crates/target/debug/macaron"
cd crates
cargo test --locked -p macaron-cli --test projects -- representation_ single_pack encrypted_restart encrypted_project_plan offline::restore::project_plan --include-ignored --test-threads=1
cargo test --locked -p macaron-cli --test credential_handoff encrypted_page -- --ignored
~~~

四条检查均退出 0。CI Rust 汇总 259 通过（含 publication::reopen 子进程 1），32 忽略，0 失败。App Server lib、CLI main 和三包 doc-tests 各 0 测试。TS 启动器 6、App 9、Web 17 通过，0 失败。专项 projects 8 通过、19 过滤，encrypted_page 1 通过、9 过滤。加密 driver 仅按操作作为子进程核对状态与 JSON。专项与 CI 不累加。

开发初测各有 1 项失败。字节测试的临时根不是规范路径，Local 返回 Denied，规范化后单跑 1 通过。独立包注入后立即列表为 0，原断言要求 1，改为按 ID 重连、续聊、重启后查列表，单跑 1 通过。早期 CI 外层 zsh 赋值只读变量报错，专项过滤参数位置错误曾未启动测试，以上最终命令重新取证。

### 逐项实测

| 场景 | 操作与预期 | 实测与定位 |
|---|---|---|
| SEC-01-01、SEC-02-01、SEC-02-02 | 问答、命令和工具结果共 4 条，解码后只替换命中区间 | [representation_wire_offsets](../../../crates/macaron-core/src/vault_tests.rs) 两种 Local 分别读取原文和遮盖，命中 0 和 5。ASCII、中文、转义各替换 3、6、6 字节，段长、序号 0～3、逐字节对照及消息来源摘要相符，降级 0。原文可进入候选检查，遮盖不可进入 |
| SEC-01-02 | 未知依赖隔离，修改内容后确认失效 | [Core 复核](../../../crates/macaron-core/tests/backup.rs) 命中密码类 6、令牌类 1，未知项 1 跳过，独立项 1 保留。[有效历史](../../../crates/macaron-core/tests/backup/effective.rs) 校验继承前缀、损坏与原始片段。CLI 增加一轮后旧确认退出 1，仓库文件不变 |
| SEC-02-03、SEC-02-04 | 遮盖版可查但不得注入 | [single_pack_mask](../../../crates/macaron-cli/tests/projects/single.rs) 本机追加前后拒写，空白目标保持空，配置及回执对照未变。加密包仅查询，风险串缺失，遮盖数 1，恢复无确认 |
| SEC-03-02、SEC-03-04 | 无授权、取消、变更输出路径均不发布 | [representation_orders 与 representation_sealed](../../../crates/macaron-cli/tests/projects/encrypted.rs) 取消及重放后文件逐字节一致。解锁只得到预览，原值未出现在确认中。更换目标后两条路径均无文件，原路径重新按已确认内容导出，仓库不变 |
| SEC-03-03 | 两种顺序各交替两轮，不往返移动引用 | 明文每组 2 个不同 snapshotId，之后共 8 次复用均返回请求的原 ID，published=false，逐次比对整个仓库一致。加密库补齐原文后再请求 mask，取回先前同版 ID，文件不变 |
| SEC-03-05 | 默认、指定遮盖和追加后仅有遮盖分别判断 | 两组默认均选原文且 decision=risk，指定遮盖均为 queryOnly，新版只有遮盖时选新版且 queryOnly。目标列表与恢复意图均为空。没有用阅读许可推断模型权限 |
| CFG-03-02 | 包独立于源库，损坏和错误凭证拒绝 | 三个加密包逐个核对落盘摘要和密文无合成标记。仓库恢复密钥均不能解包，包恢复密钥可验证，包密码可读。末字节翻转后 verify 和 restore 拒绝。独立 [Chromium](../../../crates/macaron-cli/tests/credential_handoff.rs) 复核创建提示、另存确认、输入与取消，原仓库创建和记住流程通过 |

### 写入与恢复读回

移走源仓库和源宿主，独立目标按包读取干净原文、遮盖和风险原文。损坏包、遮盖包及确认后的风险原文均未产生目标线程。干净包显式恢复后以返回 ID 经 thread/resume 续聊，回环请求中原前缀 1 次、风险串 0 次。重启列表包含该活动 ID。旧明文包的图片、版本顺序和跨入口回执由 single_pack_versions 复验。未重建原生旧轮。

同版识别限同一 Local 目录末尾相邻的完整项目快照，首次补齐另一表示仍产生一代。项目级部分覆盖、遮盖媒体包、加密包跨实机媒体、其他发布后端及同步回源均未作通过结论。独立包不接受无法确认完整依赖的原文，风险解除与模型授权不在本次交付范围。
