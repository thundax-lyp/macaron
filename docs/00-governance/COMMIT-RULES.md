# 提交规则

本规则适用于仓库的每一次提交，包括首次提交、追加提交、返修和纯文档提交。提交者、派工方式、风险等级和 Skill 调用方式均不改变适用范围。授权见 [AGENTS.md](../../AGENTS.md#git-分支与授权)，远端交付见 [PR 规则](PR-RULES.md)。

## 授权与边界

- 获准提交后只暂存本轮授权内容，同一文件混有其他修改时按变更块核对。无法安全分离时先说明冲突。
- 每次提交只表达一个能独立说明和验证的目标。配套测试、配置、契约和文档随行为变更提交。能独立验证和回滚的目标分开提交。
- 不带入无关格式化、编辑器文件、构建产物、真实会话、本机配置或凭证。

## 仓库 Skill 的授权

人类用户显式调用 [macaron-task-master](../../.agents/skills/macaron-task-master/SKILL.md#调用与授权) 启动调度时，仅在已授权任务和线路内下放 Git 操作。MASTER 可下放本任务的同步、建分支、小步提交、快进推送、建 PR、请求中文 Codex Review、处理意见、按[合并与收口](PR-RULES.md#合并与收口)自主合并及清理本任务已合并分支权限，无需逐次确认。禁止强推、改写历史、发布、删除未合并或他人分支。Reviewer 无写权限。检查、状态、引用与编辑均不授权派发或提交。派单时明确是否下放合并权限。仅获准的主责 Worker 可自主合并本任务分支到 main，MASTER 事后核销。暂停、撤权、换人或任务范围变化时先停止并核实授权，接管不自动扩大原权限。

仅用户显式调用 [macaron-codex-comment-fix](../../.agents/skills/macaron-codex-comment-fix/SKILL.md#调用与授权) 才按该流程授权在当前任务分支提交本次已验证修复，正文逐条记录[评论来源](../../.agents/skills/macaron-codex-comment-fix/SKILL.md#commit-追踪)。仅在符合[PR 规则](PR-RULES.md#审阅与评论处理)时快进推送。更窄的用户指令优先。普通审阅不附带提交或推送权限。

## 提交说明与检查

每次提交均须核对标题、暂存内容并按变更范围执行基础检查。只读 Codex Review 按 [PR 自审](PR-RULES.md#pr-自审)的交付轮次执行，中间提交不单独触发自审。

标题使用 `Type(scope/module): <行为变化或工程结果>`。类型限 `Feat`、`Fix`、`Docs`、`Test`、`Refactor`、`Build`、`Chore`、`Revert`、`CI`，保留大小写。冒号后一个空格，描述非空，默认中文。

提交前确认工作目录、任务分支、授权范围，核对 `git status --short`、`git diff --cached` 和 `git diff --cached --check`。按变更范围执行下表检查，跨模块变更取并集。记录未完成或失败的验证，不声称已通过。

| 变更         | 基础检查                                                                                         |
| ------------ | ------------------------------------------------------------------------------------------------ |
| Rust         | 根目录执行 `pnpm check:rust`、`pnpm build:rust`、`pnpm test:rust`（含[本地提交前专项](VERIFICATION-RULES.md#本地与-ci-测试分层)）                                |
| TypeScript   | 按需运行 `pnpm install --frozen-lockfile`，执行 `pnpm check:ts`、`pnpm build:ts`、`pnpm test:ts` |
| Plugin       | 解析清单、核对 Skill 路径及 CLI 调用约定，涉及宿主行为时补做隔离验证                             |
| 仓库协作技能 | 执行 `pnpm check:repo`，核对调用策略、链接及发布隔离                                             |
| 文档与治理   | 核对目录索引、相对链接、锚点、场景编号及规则一致性                                               |

行为变更按[验证规则](VERIFICATION-RULES.md)补做适用场景。提交后核对生成的提交与剩余变更。

## 自动检查

[标题校验脚本](../../scripts/checks/policy.mjs) 从本文的类型清单和 Scope 登记表读取允许值。保留清单与表格结构，修改规则后运行 `pnpm check:repo`，并用下方命令校验实际候选标题或提交范围。本地可在提交前检查候选标题，也可检查两个完整 SHA 之间新增的提交。

```sh
pnpm check:commit --title 'CI(repo/ci): 增加提交检查'
pnpm check:commit --range "$(git rev-parse origin/main)..$(git rev-parse HEAD)"
```

PR 检查 base 到来源 HEAD 的新增提交，排除 GitHub 临时合并结果。主分支推送检查 before 到 after 的新增提交，首次推送检查全部可达历史。仅多父提交的标准合并标题前缀 `Merge pull request #数字 `、`Merge branch `、`Merge remote-tracking branch ` 例外。无法读取提交范围时检查失败。提交范围是否符合授权以及变更是否可独立交付仍由审阅者核实。

## Scope 登记

每个标题只选一组 scope/module。跨模块的同一行为选主责模块，在正文或 PR 说明联动范围。新增独立工程时同步登记，内部包沿用所属工程。路径见[工程布局](ARCHITECTURE.md#工程布局)。

| Scope      | Module                 | 适用范围                                                   |
| ---------- | ---------------------- | ---------------------------------------------------------- |
| `crates`   | `macaron`              | 原生程序与装配 |
| `crates`   | `macaron-runtime`      | 用例与执行复核 |
| `crates`   | `macaron-adapters`     | 外部能力实现 |
| `crates`   | `macaron-core`         | 核心业务、存储与原生适配                                   |
| `crates`   | `macaron-cli`          | 原生 CLI 与命令测试                                        |
| `crates`   | `macaron-app-server`   | 本机服务与 JSON-RPC                                        |
| `crates`   | `macaron-web-server`   | Web 托管与浏览器接入                                       |
| `packages` | `macaron`              | Node.js 启动封装                                           |
| `packages` | `macaron-web`          | 浏览器页面                                                 |
| `packages` | `macaron-desktop`      | Electron 桌面客户端                                         |
| `plugins`  | `macaron-session-sync` | 插件清单与 Skill                                           |
| `deploy`   | `plugin`               | `deploy/plugin/` 插件打包清单和分发配置                    |
| `deploy`   | `native`               | `deploy/native/` 原生程序构建参数和平台产物配置            |
| `docs`     | `requirements`         | 需求与用户验收                                             |
| `docs`     | `interfaces`           | 接口契约                                                   |
| `docs`     | `design`               | 产品、架构与数据设计                                       |
| `docs`     | `readiness`            | 测试计划、证据与交付状态                                   |
| `docs`     | `research`             | 前期技术调研、原型方案和专项证据                           |
| `repo`     | `governance`           | AGENTS、工程约束、`.agents/skills/` 仓库协作技能与 PR 模板 |
| `repo`     | `ci`                   | 工作流、仓库检查与自动化脚本                               |
| `repo`     | `workspace`            | 根目录说明、许可证、工作区及共享工具链配置                 |

示例包括 `Fix(crates/macaron-cli): 修复恢复参数解析` 和 `Docs(repo/governance): 明确提交与合并授权边界`。
