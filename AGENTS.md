# macaron AI Agent 协作约定

开始前核对工作目录、任务范围和已有变更，保留用户及其他任务的修改。默认使用中文沟通，保留命令、标识和错误原文。

## 文档路由

按任务读取下列约束与分类索引。

### 工程约束

- [整体架构约束](docs/00-governance/ARCHITECTURE.md) · 工程布局、基础技术栈、包职责、依赖方向和安全边界。
- [文档规则](docs/00-governance/DOCUMENT-RULES.md) · 阅读入口、命名和维护范围。
- [验证规则](docs/00-governance/VERIFICATION-RULES.md) · 测试隔离、取证与结论。
- [提交规则](docs/00-governance/COMMIT-RULES.md) · 核对授权、标题和模块登记。
- [评审规则](docs/00-governance/REVIEW-RULES.md) · 判断问题等级和覆盖范围。
- [PR 规则](docs/00-governance/PR-RULES.md) · 交付和合并前核对分支、验证与审阅要求。
- [任务编排规则](docs/00-governance/TODO-RULES.md) · 需求映射、任务格式、Worker 注册与环境匹配。
- [macaron-ddd-review](.agents/skills/macaron-ddd-review/SKILL.md) · 仅人类显式调用 `$macaron-ddd-review` 时执行。
- [macaron-task-master](.agents/skills/macaron-task-master/SKILL.md) · 仅人类显式调用 `$macaron-task-master`。检查、状态与正式启动的权限分开。

### 分类索引

- [需求索引](docs/10-requirements/INDEX.md) · 用户行为、业务规则与验收标准。
- [接口索引](docs/20-interfaces/INDEX.md) · CLI、插件、JSON-RPC 与原生接入契约。
- [设计索引](docs/30-designs/INDEX.md) · 总体设计和专项技术设计。
- [Readiness 索引](docs/40-readiness/INDEX.md) · 实现状态、测试方案、证据缺口。

### 前期准备工作

- [技术调研索引](docs/90-research/INDEX.md) · 仅在技术预研、原型验证或追溯决策依据时读取。日常开发、测试和评审默认跳过。

## Git 分支与授权

- 已初始化 Git 的工作区在编辑前核对当前任务分支。禁止创建 Git worktree，禁止直接在 `main` 上修改或提交。默认任务分支前缀为 `codex/`。
- 创建分支、提交、推送、创建 PR、对外评论、发起审查、合并、发布和改写历史均须在用户明确授权范围内执行。一次授权可涵盖多项明确操作。“上传到 Git”仅授权推送，不包含创建 PR 或合并。远端写入后回读确认。
- 用户显式调用仓库 Skill 时，授权以[提交边界](docs/00-governance/COMMIT-RULES.md#仓库-skill-的授权)和[PR 规则](docs/00-governance/PR-RULES.md#审阅与评论处理)为限。更窄的用户指令优先。

## Codex Review

按 [PR 审阅与评论处理](docs/00-governance/PR-RULES.md#审阅与评论处理)核对当前 HEAD 的审查结论与未解决意见。

## 开发边界

- Macaron 尚未发布。开发以现行需求为准，无需兼容已废弃的设计或开发期间产生的旧数据。除非用户明确要求，不为此保留旧实现、增加迁移逻辑或编写兼容性测试。
- 工程实现或模块调整前先核对整体架构约束。
- 仅经官方 Codex App Server RPC 访问会话，禁止直接访问内部持久化数据，不预先 Fork Codex。遵守[原生接入原则](docs/00-governance/ARCHITECTURE.md#codex-集成基本原则强制)。
- 文档修改按文档规则和分类索引原位更新项目快照，替换失效定义并保留约束及证据。验证任务按验证规则和场景编号取证。
- 使用隔离的临时 CODEX_HOME、合成会话和测试存储。避免接触用户真实会话及凭证。禁止把密钥或原始会话写入仓库、日志和验收资料。

## 测试与部署脚本（强制）

- 禁止为测试脚本、检查脚本和验收脚本单独编写测试用例。直接执行脚本，核对退出状态、输出和实际结果。保留验证产品行为的功能、回归和验收测试。
- 插件打包配置放在 `deploy/plugin/`，原生产物配置放在 `deploy/native/`。通用可执行脚本按职责放在 `scripts/build/`、`scripts/checks/`、`scripts/tests/` 或 `scripts/deploy/`。本机专用部署、准备和检查脚本放在 Git 忽略的 `local-env/scripts/`，入口见 `local-env/ENVIRONMENTS.md`。`local/` 保留给其他本地用途。不得将凭证或生成的二进制文件提交到配置目录。
- 测试编排、环境准备、部署和回滚脚本仅用 Shell（`.sh`）或 Node.js ES 模块（`.mjs`）。禁止通过改扩展名、内嵌其他语言脚本或增加包装脚本绕过此约束。Rust 和 TypeScript 测试框架直接运行的用例沿用各自语言。

## 检查与交接

- 在仓库根目录使用 `package.json` 指定版本的 pnpm 编排任务。按需执行 `pnpm install --frozen-lockfile`。Node.js 依赖仅维护 `pnpm-lock.yaml`，禁止混用 npm 或 Yarn。
- CI 入口见[PR 规则](docs/00-governance/PR-RULES.md#ci-检查)。仅检查仓库规范用 `pnpm check:repo`。提交前按[自动检查](docs/00-governance/COMMIT-RULES.md#自动检查)校验标题。
- 全量验证运行 `pnpm run ci`。按语言验证使用对应的 `:rust` 或 `:ts` 后缀。零测试须明确报告。
- Cargo Workspace、Cargo.lock 和 rust-toolchain.toml 统一放在 `crates/`。直接运行 Cargo 时先进入该目录，确保 rustup 应用项目工具链。不得在根目录另建 Cargo 工作区。
- 文档改动检查相对链接、锚点及场景编号。按[验证规则](docs/00-governance/VERIFICATION-RULES.md)报告实际运行结果和未验证项。
