# 给下一轮 Agent 的审核记录

默认在对话中输出一个 YAML 代码块。字段名固定，判断用简短中文，源码符号原样保留。让只拿到这份记录和对应版本的 Agent 能定位对象、复核判断、继续调查。用户指定其他格式时保留相同信息。

## 示例

以下为虚构的局部静态审核。示例展示同一组证据如何支持一个结论，同时留下另一个尚未解决的问题。实际输出只写本轮证据。

```yaml
schema: ddd-review/v1
scope:
  target: "退款预览与执行的取价路径"
  revision: "示例快照 A"
  mode: focused
  basis: static
  coverage: partial
  unchecked: ["支付端最终核价", "批量退款入口"]
insight: "订单行保留成交价有必要。执行请求携带现价，但尚不能据此认定实际少退。"
subjects:
  S1:
    members: ["OrderLine.unitPrice"]
    role: domain.value
    responsibility: "保留成交时的单价"
    evidence: [E1, E2]
  S2:
    members: ["RefundService.preview", "RefundService.execute"]
    role: application.service
    responsibility: "计算预览金额并发起退款"
    evidence: [E2, E3]
    leakage_check:
      coverage: partial
      paths:
        - at: "RefundService.preview 与 RefundService.execute 的取价分支"
          finding: "应用分别选择成交价和现价。最终金额由谁决定尚未查清。"
          evidence: [E2, E3]
          assessment: DDD-002
      unchecked: ["支付端最终核价", "批量退款入口"]
evidence:
  E1: {at: "order.ts:28 OrderLine.create", fact: "创建时复制商品单价，后续调价只写商品记录"}
  E2: {at: "refund.ts:12 RefundService.preview", fact: "预览从订单行读取成交价"}
  E3: {at: "refund.ts:35 RefundService.execute", fact: "付款请求同时传递当前报价和订单标识"}
assessments:
  - id: DDD-001
    subjects: [S1, S2]
    question: "订单行的单价是否可以直接用商品报价替代？"
    verdict: supported
    conclusion: "当前预览需要保留成交时点的价格。"
    evidence: [E1, E2]
    challenge: "成交后商品从 100 降至 80。只读当前报价无法重建原预览金额。"
  - id: DDD-002
    subjects: [S2]
    question: "预览与实际退款金额会不同吗？"
    verdict: unknown
    conclusion: "已证实两条路径取价不同，实际支付金额待核实。"
    evidence: [E2, E3]
    challenge: "支付端可能按订单标识重新核价。"
    missing: "支付端最终金额的取值契约"
next:
  - ref: DDD-002
    inspect: "从 refund.ts:35 的支付调用追到最终金额赋值点"
    decide: "若按成交价重算，排除该差额风险。若直接采用现价，核对退款约定后裁定。"
```

## 字段约定

- `scope` 标明审核对象、实际版本、模式、证据类型和覆盖。版本未知用 null。涉及工作区变化时标明未提交范围；增量附基线。覆盖使用 full、partial 或 sampled，未审项放入 unchecked。
- `insight` 写最影响判断的一句话。没有实质发现时说明哪项保护有效，或哪些条件尚不能确认。
- `subjects` 记录成员、实际角色、责任和证据引用。按角色写清领域事实与约束、应用承诺与中断点、基础设施映射与保证。混合职责拆到成员或分支。角色未明用 unknown 并列 candidates 和 missing。全量审核可合并同责成员，保留名称。
- 应用服务及混合职责中的编排片段必须在对应 subject 下提供 `leakage_check`。coverage 表示该对象在本轮范围内的检查覆盖，使用 full、partial 或 sampled。paths 逐条给出位置 at、决定归属 finding 和证据引用 evidence。有独立判断时用 assessment 关联编号。未查路径列入 unchecked 并同步到 scope。完全受阻时用 partial、空 paths 和具体缺口。无应用职责的对象省略此字段。
- `evidence` 只写可定位事实。优先使用文件、符号与行号，文档用章节，已有实测用证据编号和版本。标明不同于 scope 的证据来源与版本。推断留给 assessments。
- `assessments` 按影响排序，同一根因合并。verdict 仅用 supported（证据支持现状）、conditional（注明 condition）、contradicted（注明 trigger 和 impact）、unknown（注明 missing）。challenge 写最强反例或替代解释及核实结果。仅对已证实问题按需补充最小调整和项目定级。
- `next` 按优先级记录待查位置和什么结果会改变结论。未审范围可用 scope 作 ref。无后续项用空列表。只记录可复核的事实、判断和行动，不输出调查流水或内部推理。

## 复查与交付前核对

沿用历史判断编号。新编号按根因分配，跨轮用稳定编号和原触发条件匹配。复查时在对应条目补充 prior_revision 与 change，区分持续、已静态消除、复发、未查和要求变化。未查项沿用上次证据版本并明确标记。没有可比基线时不判断趋势。

检查所有引用在本份记录中可解析，复查入口无需依赖“上文”。区分模型允许、静态可达和实际发生。没有材料的集合用空映射或空列表，保留缺口，不为填满模板虚构发现。不要在代码块外重复整份报告。
