# CFG-03 加密 Local 仓库开发验证

[需求](../../10-requirements/REQUIREMENTS.md#req-cfg-03) · [验收矩阵](../ACCEPTANCE-MATRIX.md#cfg-03) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

仅 macOS 开发断言通过。正式验收受阻。前置范围按 [RST-04 第 3～6 轮](RST-04-VERIFICATION.md#3-2026-12-26-阅读权限复验)与 [CFG-02 第 6 轮](CFG-02-VERIFICATION.md#6-2026-12-26-默认绑定独立读回)核对。加密仓库沿用单线程恢复、回执、冻结和重试，未开放其他恢复入口。

| 场景 | 环境 | 验收 | [本轮开发证据](#2-2026-12-26-mac-cli) | 缺口 |
|---|---|---|---|---|
| CFG-03-01 | Mac Local | 受阻 | 新密码和恢复密钥分别加入两个副本并续聊，内存库非交互读 | 三端系统库跨重启、Sync |
| CFG-03-02 | Mac Local | 受阻 | 错误凭证、损坏密文拒绝，仓库扫描无样本命中 | 独立加密导出及安全评审 |
| CFG-03-03 | Mac Local | 受阻 | 只改头，旧密码拒绝，恢复密钥与已记住的主密钥仍有效 | 另一实机、远端撤权和旧副本 |
| CFG-02-01 | Mac Chromium | 受阻 | 临时页面创建及记住密码解锁所得主密钥，实际头验证与内存凭证读回 | 原生提示及独立系统凭证库 |
| QRY-04-02 | Mac Core、CLI | 受阻 | 旧句柄、列表、附件、续页拒读，冻结仍可撤销本机许可 | 独立模型权限和多入口验收 |

## 2. 2026-12-26 Mac CLI

### 版本与隔离

- TEST-02、TEST-10。基线 b36b5ef2d42afa3c660af4570a442672781f5a4c，含 fed3a4c7450e33b5b1f483c906e8db2bca10eddb。相对基线的 git diff --binary 限 crates 和 scripts/tests/credential.mjs，SHA-256 为 6b8af22619710b2325559c09912382d05bca09d6fd4f271601175f222e1dc717。debug macaron SHA-256 为 e29821fe600bb7657365a1394c4b25e162b6f39a583a2eb86765f93983b80087。
- macOS 26.5.1 arm64，Rust 1.99.1，pnpm 12.15.0。指定 Codex 0.180.0，经官方 stdio App Server 实验 RPC。三套临时 HOME、CODEX_HOME、单根项目和独立 Local，合成应答端点。仅通过 RPC 创建、读取、恢复和续聊。测试结束销毁临时根。
- [隔离宿主](../../../crates/macaron-cli/tests/projects/encrypted.rs)以测试子进程调用正式 CLI 分派入口，替换桌面输入和系统库。明文初始化、官方宿主回归和配置状态另用实际二进制。[Chromium](../../../crates/macaron-cli/tests/credential_handoff.rs)用独立浏览器目录、模拟钥匙串及管道交接，实际启动临时页面，Core 使用真实加密验证器和内存凭证库。没有使用个人系统库。

### 执行与复跑

根目录使用下列环境，先运行 pnpm check:repo 和 pnpm run ci。补测串行运行，单列结果，不与 CI 重复相加。

```sh
export LA03_CODEX=/Volumes/storage/utm-data/setup/macaron-ci/bin/codex
export PATH="$(dirname "$LA03_CODEX"):$PATH"
export MACARON_HEADLESS_SHELL="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
export LA12_CLI="$PWD/crates/target/debug/macaron"
cd crates
cargo test --locked -p macaron-cli --test projects -- --include-ignored --skip publication::reopen --skip encrypted::driver --test-threads=1
cargo test --locked -p macaron-cli --test credential_handoff -- --include-ignored --test-threads=1
cargo test --locked -p macaron-cli --test storage_config -- --include-ignored --test-threads=1
cargo test --locked -p macaron-app-server --test local official -- --ignored
```

四条命令退出 0。projects 主进程 8 通过，reopen 两次各 1 通过，driver 仅由加密场景按操作启动并核对退出码和 JSON。credential_handoff 8 通过，storage_config 25 通过，official 1 通过。补测无失败、无零测试命令。其他平台本轮未运行。

### 逐项实测

| 场景 | 预期与独立读回 | 实测 |
|---|---|---|
| CFG-02-01、CFG-03-01 | 创建页未勾选另存不能提交，正式凭证页重复使用授权拒绝，关闭后读回 | Chromium 先拒绝再成功，页面关闭且无控制台或前端持久存储命中。CLI 读出 encrypted=true，记住后内存库一项，撤销后为空，仓库和本机配置树字节不变 |
| CFG-03-01 | 两个默认遮盖版本，后一版含内嵌 PNG。移动来源目录，分别用新密码和恢复密钥加入独立副本，绑定新项目后恢复首版 | 两端授权读回原文。重启 thread/read 和 thread/resume 核对项目和新线程，turn/start 后合成端点收到原消息和续聊消息各一次。副本逐文件不变 |
| CFG-03-02 | 未另存、错误密码加入不得改变配置及目录。确认恢复前替换密码或翻转密文字节，拒绝且无新增恢复意图 | 两端拒绝，恢复原字节后同一确认可用。独立扫描物理文件名与内容，快照、线程和同步标识、项目路径、合成正文、图片原字节与 Base64、密码和恢复密钥均未命中。仅覆盖样本，未证明访问模式隐私 |
| CFG-03-03 | 恢复密钥改密后对照仓库前后字节及新进程解锁结果 | 只有一个文件变化。旧密码失败，新密码和恢复密钥分别可读。已保存主密钥改密前后均可非交互读取。关闭后列表失败，非交互备份拒绝且仓库不变 |
| QRY-04-02 | 先成功读取图片引用并保留句柄和续页，再撤销自动解锁 | 旧句柄、同一图片槽、列表、续页全部拒绝，外层丢弃渲染结果。两台目标删除测试回执 ready 模拟冻结，锁定后只撤销阅读，重新解锁仍拒读。旧恢复确认重放仍冻结，意图文件不变 |
| CFG-03-02、CFG-02-01 | [Core 3 项](../../../crates/macaron-core/src/vault_tests.rs)验证授权范围、封装版本、密文复用及认证 | 本机目录、目标目录身份、设备和数据集独立分域。重复写不改密文，异名、异库、截断和损坏拒绝，未知版本和封装损坏拒绝 |

### 开发过程与限制

初次 thread/resume 返回 -32600，补齐隔离目标的合成提供方配置后通过。首次 Chromium 在测试 HOME 创建浏览器目录，使配置确认失效，改为独立目录后通过。格式检查、重复模块导入及新增测试借用编译错误已修复。加密选型与边界见[数据模型第 5 节](../../30-designs/DATA-MODEL-DESIGN.md#5-加密仓库与密钥封装)。未验证大仓库性能、断电、旧头回滚、真实系统凭证跨进程保持、Linux 或 Windows。远端撤权和加密独立导出留待下游。

### 最终检查

根目录 pnpm check:repo、pnpm run ci 均退出 0。Rust 按结果行含子进程统计 241 通过、0 失败、14 默认忽略，5 个零测试目标（App Server 库、CLI 主程序和三个文档测试）。TypeScript App 9、Web 17、启动器 6，共 32 通过、0 失败，含 Mac Chromium。单独执行 cargo test -p macaron-core --lib vault::tests 3 通过，CLI args 4 通过。按相对基线非空新增行统计，生产 829、测试 595，未计锁文件和文档。
