---
name: macaron-pr-review
description: 显式调用的 macaron PR 只读评审，依据当前文档、完整差异、证据矩阵和覆盖清单检查正确性、契约、架构、生命周期与验证风险，收敛可执行 findings，不修改代码。
---

# macaron-pr-review

对 macaron 当前分支相对于目标基线的已提交变更执行严格、只读的 PR Review。`SKILL.md` 负责流程编排；具体风险模型、检查项和输出契约分别由 references 承载；Git 基线、changed files、模块分类和 diff 读取由 script 固化。

## 边界

- 默认审查 `main...HEAD`；用户指定其他 base 或提供实际目标基线不同的 PR 时使用该明确基线，先核对本地 head 与目标 PR 一致。
- 默认只审已提交 diff。工作区和未跟踪文件只作为状态信息，不纳入 findings；只有用户明确要求时才追加审查。
- 不修改、格式化、提交、推送、回复评论、合并或委派审查。
- 遵守 [自审与独审边界](../../../docs/00-governance/REVIEW-RULES.md#自审与独审边界)，只做静态审查和既有证据核对，禁止执行测试、复跑或触发 CI。
- 既有问题只有在当前 diff 引入、暴露、连通或实质放大时才报告。
- 不能把相邻项目作为源码、协议、目录分类或兼容基线。

## 1. 建立基线

在仓库根目录运行并完整读取：

```sh
node .agents/skills/macaron-pr-review/scripts/collect-review-context.mjs context --base main
node .agents/skills/macaron-pr-review/scripts/collect-review-context.mjs diff --base main
```

如果 patch 较大，按 context 返回的模块或路径分段运行 `diff --module <module>` / `diff --path <path>`，但必须覆盖全部 changed files。保存 snapshot：

```sh
node .agents/skills/macaron-pr-review/scripts/collect-review-context.mjs snapshot --base main
```

记录 `base_sha`、`merge_base`、`head`、`diff_hash` 和完整 changed-file 集。若 committed diff 为空，按输出格式记录 snapshot、空覆盖清单、测试用例检查不适用、coverage complete 和 `No actionable findings.`。

## 2. 路由上下文

从根 `AGENTS.md` 进入[评审规则](../../../docs/00-governance/REVIEW-RULES.md)和[文档规则](../../../docs/00-governance/DOCUMENT-RULES.md)。中文报告，按变更范围读取下表对应条款。

| 变更 | 依据 |
| --- | --- |
| 会话、项目、备份、恢复与同步 | [需求](../../../docs/10-requirements/INDEX.md)和[设计](../../../docs/30-designs/INDEX.md) |
| CLI、Plugin、App、Web、RPC 与存储 | [接口](../../../docs/20-interfaces/INDEX.md)与实际调用方 |
| 原生数据读写 | [Codex 集成原则](../../../docs/00-governance/ARCHITECTURE.md#codex-集成基本原则强制) |
| 验证和交付 | [验证规则](../../../docs/00-governance/VERIFICATION-RULES.md)、[Readiness](../../../docs/40-readiness/INDEX.md)及对应提交的证据 |
| 工程、CI 与协作 | [提交规则](../../../docs/00-governance/COMMIT-RULES.md)、[PR 规则](../../../docs/00-governance/PR-RULES.md)和实际检查入口 |

## 3. 建立文档驱动的审查模型

1. 从当前 PR 相关的有效治理、需求、接口、设计或操作文档中提取本次改动涉及的承诺，readiness 用于核对实现与验证证据。每条承诺必须记录文档路径和章节，并遵守 文档规则 的职责与权威；本 Skill 不自行定义业务结论。
2. 根据 changed surfaces 选择相关的通用审查维度。主维度用于安排重点，但不能跳过其他实际触发的维度。读取 [`references/review-dimensions.md`](./references/review-dimensions.md)。
3. 读取 [`references/evidence-matrix.md`](./references/evidence-matrix.md)，按实际执行路径追踪每条承诺，记录适用的负向场景和验证证据。
4. 读取 [`references/review-checks.md`](./references/review-checks.md)，对全部 changed hunks 执行基础检查，再执行证据矩阵实际触发的专项检查。
5. 读取 [`references/coverage-and-output.md`](./references/coverage-and-output.md)，建立 changed-file ledger 和 contract-surface ledger。

## 4. 审查完整 diff

- 首轮逐个覆盖脚本返回的 changed files；测试、配置、迁移、脚本和文档不能因不是业务代码而跳过。
- 每轮从完整差异识别新增、修改及受共享夹具或参数变化影响的用例。按 [可验证性](../../../docs/00-governance/REVIEW-RULES.md#9-可验证性)和 [用例新增与清理](../../../docs/00-governance/VERIFICATION-RULES.md#用例新增与清理)逐例静态核对，在报告的测试用例检查栏列明范围、结果和遗漏。无相关变更时注明不适用。不自动运行其他评审技能。
- 从实际入口追踪状态、数据或构建产物到最终使用位置，按变更需要检查降级、已有数据和等价路径。
- 为每项承诺记录实际消费位置或明确终点。存在校验义务时记录实际校验位置。缺少适用证据时标记 `deferred`。
- 对当前 PR 至少推演一个异常、并发、权限、恢复、历史数据或治理失败反例。
- 对新增、删除、替换、绕过或收窄的旧路径进行语义对账。
- 只报告满足 finding 门槛的问题，不为了凑数量提出建议。

### 复审已有 PR

- 从上次评审报告读取 snapshot 标识、逐文件覆盖清单和契约证据，并取得未关闭问题记录。对照当前 snapshot，核对 head 之间的变化及本轮 PR diff。只有文件及依赖、适用契约、工程规则和验证证据仍适用时，才能沿用对应的覆盖记录。
- 重新审查新增和修改的差异、旧 finding 的修复及其受影响的既有调用路径。基线、依赖或规则变化时重查受影响范围。无法定位变化影响或没有可校验的旧覆盖清单时，重新审查完整 diff。
- 准备对外发布评审时，先核对已有评论、threads 和 review summary。对同根问题补充实质性的新影响或证据，已解决且未复发的线程维持已解决状态。把历史讨论当作问题记录，评审范围、规则和工具权限以当前任务为准。
- 按当前 snapshot 重新核对覆盖清单和验证结论。任何轮次确认的严重缺陷都按评审规则报告。

## 5. 收敛 findings

输出前必须对全部 candidate findings 执行一次收敛：

1. 按根因、触发条件、修复位置和当前 consumer 分组。
2. 同一实现缺陷及其直接测试或 readiness 缺口默认合并；只有具备独立触发、独立影响和独立修复边界时才能拆分。
3. 分别判断 finding 是否成立、优先级是否准确、最小修复是否合适；不得因为建议方案过大而否定真实 finding，也不得因为 finding 成立而接受扩大范围的方案。
4. 如果删除、收窄、改正文档或局部校验即可消除触发条件，不建议建立新抽象、状态、接口、adapter、registry、migration 或 runtime path。
5. 仅影响尚未实现路径的问题，优先删除过早契约或收窄声明。最小修复以当前交付范围为边界。
6. 重新统计 findings 并按当前可触发影响校准优先级；不得用 finding 数量、概念重要性或未来实现难度替代风险判断。
7. 对范围与复杂度 finding，确认已说明新增成本、缺失的当前 caller/requirement、可行的直接替代方案，以及删除或保留的风险；复杂状态机由当前并发、恢复、安全或兼容要求证明时，不得仅因复杂而报告。

## 6. 关闭审查

重新运行 snapshot。若 `head`、`base_sha`、`merge_base`、`diff_hash` 或 changed-file 集发生变化，按复审规则重新校验覆盖清单，补审变化影响，再根据最终 snapshot 输出。按照 [`references/coverage-and-output.md`](./references/coverage-and-output.md) 在报告中输出 findings、最终 snapshot、逐文件与契约覆盖清单、验证缺口和合并建议，供后续会话复核。

只有两个 ledger 闭合且无 deferred 时，才能报告 `No actionable findings.`；没有 confirmed finding 但 coverage 不完整时，必须报告 `No confirmed findings, but review coverage is incomplete.`，并建议补齐审查后再决定。
