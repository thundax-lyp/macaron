# macaron PR Review Coverage and Output

## Review snapshot

把关闭审查时确认的 snapshot 写入报告。记录仓库及 PR 编号（如有）、完整 `base_sha`、`merge_base`、`head`、`diff_hash` 和 changed-file 数量，供下一轮重新生成同一基线的 diff。

## Changed-file ledger

以 `collect-review-context.mjs context` 返回的 committed changed-file 集为唯一计数基线。rename 计一条。每个文件必须有一个终态：

- `reviewed`：已结合 diff、上下文、调用点和测试完成审查。
- `mechanical`：读完 diff 后确认是无独立行为的机械变化，并记录依据。
- `not-applicable`：读完 diff 后确认不影响已识别系统承诺，并记录原因。
- `deferred`：缺少上下文或尚未完成审查，并记录具体缺口。

`mechanical` 和 `not-applicable` 不是免审标签。测试、配置、迁移、脚本和文档同样必须计入。模块分类来自脚本，主要包括：

- Rust、TS、插件和部署按实际子目录分类，例如 `crates/macaron-core`、`packages/macaron-web`、`plugins/macaron-session-sync`、`deploy/native`。
- 文档按 `docs/<分类目录>`，其余使用 `workspace`、`agent-skills`、`ci`、`tooling`、`other`。
- 跨模块重命名仅计入目标模块，保留 old_module，两个模块均可筛选该差异。

逐文件覆盖记录直接写入报告，每个 changed file 一行，包含仓库相对路径、模块、终态，以及可供复审核验的检查依据。rename 在同一行保留旧路径和新路径。每个模块的终态数量之和必须等于该模块 total；所有模块 total 必须等于当前 snapshot 的 changed-file 总数。复审沿用的条目标明上次评审 head 和证据仍适用的依据。

## 测试用例检查

每轮按 [可验证性](../../../../docs/00-governance/REVIEW-RULES.md#9-可验证性)和 [用例新增与清理](../../../../docs/00-governance/VERIFICATION-RULES.md#用例新增与清理)核对受影响用例。逐例定位到文件及名称或场景号。参数化用例可列明覆盖的样本范围和例外。漏审或无法确认的项同步标记到对应覆盖记录为 `deferred`。仅当无相关变更时填写“不适用”及理由。

## Contract-surface ledger

每条 surface 记录：

- 对应系统承诺；
- 主风险模型或专项检查；
- changed-file anchor；
- producer/adapter 范围；
- 需要校验时的首个真实 validator；
- 最终 consumer/sink 或明确终点；
- fallback、历史数据、持久化、迁移、等价路径、测试和文档中的负空间；
- `reviewed`、`not-applicable` 或 `deferred` 及理由。

必须满足：每条系统承诺、每个主风险模型和每个实际触发的强制专项检查至少映射一个 surface。适用的 validator 缺失，或无法确认 consumer/sink 或明确终点时必须标记 `deferred`。

任何缺失条目、数量不守恒、缺失映射或 deferred 都表示 coverage incomplete。只有两个 ledger 闭合且无 deferred 时，才能输出 `No actionable findings.`。

## Findings format

Findings 放在前面，按优先级排序：

```md
### [P0/P1/P2/P3] 简短、可执行的标题

- 文件：`<repo-relative-path>`
- 行号：最小 changed range
- 问题：具体错误及根因。
- 触发：能够从代码证明的场景或调用路径。
- 当前影响：说明属于 runtime、正式契约、验证结果还是仅未来设计，并给出用户、数据、权限、性能或维护后果。
- 最小修复：能够消除上述触发条件并保持必要边界的最小改动。
- 范围上限：本 finding 不要求实现、重构或引入的相邻能力。
- 证据：可复现路径、测试或命令。依赖项目专属规则时附生效文件及最小相关行段。
```

`最小修复` 只定义修复边界，不替作者设计完整实现。若删除或收窄即可消除触发条件，不得建议新增机制。`范围上限` 必须点名最容易被顺带扩张的相邻能力；没有相邻扩张风险时写 `无`。

## Final output

```md
## Review snapshot

- 仓库 / PR：<repository> / <PR 或不适用>
- Base / merge base：`<base_sha>` / `<merge_base>`
- Head / diff hash：`<head>` / `<diff_hash>`
- Changed files：N

## Coverage ledger

### Changed files

- `<module>` — total: N; reviewed: N; mechanical: N; not-applicable: N; deferred: N
- Total — diff files: N; ledger files: N

| 仓库相对路径                        | 模块       | 终态       | 检查依据或具体缺口             |
| ----------------------------------- | ---------- | ---------- | ------------------------------ |
| `<path>` 或 `<old_path>` → `<path>` | `<module>` | `<status>` | <契约、调用点、验证证据或缺口> |

### Contract surfaces

- `reviewed` — <commitment / risk / check> — anchor `<file>`; validator `<location or not-applicable>`; consumer/sink `<location>`
- `deferred` — <mapping> — <missing evidence or endpoint>

### 测试用例检查

- 范围（新增、修改、共享变更影响及删除）或不适用理由
- 逐项静态结果（用例位置、对照用例、主测层、独有或接替断言、结论）
- 遗漏项及原因（无遗漏写“无”）

### Validation gaps

- <None, or every deferred/missing item and material unrun validation.>

## Review summary

- 本次审查范围：
- 我理解的 PR 目标：
- 系统承诺：
- 主风险模型：
- Coverage 状态：complete / incomplete
- Validation 状态：verified / partial / not-run / blocked
- 是否建议合并：是 / 修复后合并 / 补齐审查后再决定 / 不建议合并
- 合并阻塞项及依据：<受影响的当前承诺、运行风险或所缺的必要验证，没有时写无>
- P0 / P1 / P2 / P3 数量：
- 最高风险领域：
- 最主要风险：
```

Coverage complete 且无 finding 时先输出：`No actionable findings.`。没有 confirmed finding 但 coverage incomplete 时先输出：`No confirmed findings, but review coverage is incomplete.`。
