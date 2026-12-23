# Session Sync 当前状态

当前为工程初始化阶段，产品未发布。下表按能力区分实现与验证。

| 范围 | 实现 | 验证 | 依据及限制 |
|---|---|---|---|
| Rust Workspace 与 CLI 基础命令 | 已实现 | 通过 | [CLI 测试](../../crates/macaron-cli/tests/cli.rs)仅覆盖帮助、版本和未知命令 |
| CLI 业务命令及 JSON | 未实现 | 未执行 | [入口代码](../../crates/macaron-cli/src/main.rs)未实现[目标契约](../20-interfaces/INTERFACE.md#cli-命令树) |
| Sync Core、Codex Provider、Snapshot 与三种存储 | 未实现 | 未执行 | [Core](../../crates/macaron-core/src/lib.rs) 仅有占位模块。尚无正式产品跨设备恢复或续聊证据 |
| Sync App Server | 未实现 | 未执行 | [服务模块](../../crates/macaron-app-server/src/lib.rs) 占位。[业务契约](../20-interfaces/INTERFACE.md#sync-app-server-业务契约)已定义，具体方法和协议细节待 CLI 与 Core 原型验证后冻结。21 项 RPC 主测均未执行 |
| npm 启动器、App 与 Web | 未实现 | 未执行 | 已有 [pnpm 工作区](../../pnpm-workspace.yaml) 与 TypeScript 构建配置，入口占位 |
| Plugin | 部分实现 | 未执行 | [打包清单](../../deploy/plugin/bundle.json)与开发 Skill，未验收宿主安装、调用或市场分发 |

交付清单为内部配置草案，尚无自动打包或发布流程。

## 验证记录

- Darwin arm64，macaron-cli 0.1.0-dev，Cargo 1.99.1。在 crates/ 执行 `cargo test --locked --offline -p macaron-cli`，长选项帮助与版本返回成功，未知命令退出 2，符合预期。集成测试 2 项通过，单元测试 0 项。
- 同一环境，Node.js 22.23.2、pnpm 12.15.0。根目录执行 `pnpm run ci`，工程检查及构建通过。检查脚本测试 11 项通过，三个 TypeScript 包均为零测试。结果仅覆盖本地开发骨架。
- [现有 CI](../../.github/workflows/checks.yml) 由 PR、main 推送和手动触发，范围见[工程检查](../00-governance/PR-RULES.md#ci-检查)。每日构建和业务回归属于[目标策略](COMPATIBILITY-TESTS.md#执行分层与发布判定)，尚未接入。没有远端运行证据。
- [用户验收](../10-requirements/ACCEPTANCE.md)与[验收矩阵](ACCEPTANCE-MATRIX.md)中的业务验证未执行，Core 和 Sync App Server 尚无业务通过证据。优先验证纯 RPC 下的目标定位、注入异常恢复、真实续聊和三端归档链。下表列出正式入口仍须复验的条件。取证见[验证规则](../00-governance/VERIFICATION-RULES.md)。

## 原型证据与产品验收缺口

以下为独立原型或宿主样本的观察。对应的[集成测试](INTEGRATION-TESTS.md)均待使用产品执行。

| 已观察到的行为 | 产品仍须验证 |
|---|---|
| [多根工作区](../90-research/evidence/TR-08.md)中目录与根列表可分别变化 | TEST-04 重开不传覆盖参数，分别核对根列表和实际工具落点 |
| [稳定采集](../90-research/evidence/TR-11.md)仅覆盖已知基版和可控单写入者 | TEST-22 验证无法确认时保留现状，不传播删除 |
| [注入恢复](../90-research/evidence/TR-24.md)可区分已记回执和结果未知 | TEST-13、TEST-34 核对中断后补关联、暂停及确认另建副本 |
| [Desktop 手动首轮](../90-research/evidence/TR-28.md)返回了来源随机串，[多跳样本](../90-research/evidence/TR-29.md)受授权和预算限制 | TEST-12、TEST-16 分开验收重启后直接打开、首轮继承、三端历史及资源 |
| [原生搜索](../90-research/evidence/TR-35.md)可能漏项 | TEST-27 对照已授权归档正文，核对已知缺口 |
| [真实调度](../90-research/evidence/TR-36.md)使用合成命令传回部分完成 | TEST-32、TEST-33 换用正式 CLI，核对退出码、逐项结果、通知与成功时间 |
