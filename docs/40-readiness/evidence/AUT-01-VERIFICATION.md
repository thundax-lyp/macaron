# AUT-01 宿主部署结果验收证据

[需求](../../10-requirements/REQUIREMENTS.md#aut-部署与自动化) · [验收分册](../READINESS-AUTOMATION.md#aut-01) · [当前状态](../CURRENT-READINESS.md#逐项需求状态)

## 1. 当前结论

客户端适配层部分实现。下表均为 [AUT01a](#2-2026-12-24-aut01a) 合成调用记录及[编译面板复验](#3-2026-12-24-aut01a-面板复验)，最新结果见[主线复验](#4-2026-12-24-aut01a-主线复验)，正式宿主验收受阻。

| 场景编号 | 适用条件 | 验收状态 | 判定依据 | 剩余缺口与下一步 |
|---|---|---|---|---|
| <a id="sample-aut-01-01"></a>AUT-01-01 | App 主进程接口与 Web 点击处理模拟 | 受阻 | 每端确认后请求三条链接，取消无新增调用 | 接入真实界面和可信发布清单，核对 Codex 版本及授权 |
| <a id="sample-aut-01-02"></a>AUT-01-02 | 模拟来源与协议失败 | 受阻 | 禁用或跨设备时保留文本，拒绝非本机来源 | 验证浏览器、网络监听和真实剪贴板 |
| <a id="sample-aut-01-03"></a>AUT-01-03 | 无服务的客户端进程 | 受阻 | 每端仅请求一次 Automations 导航 | 关闭界面及服务，实测宿主执行与通知 |

## 2. 2026-12-24 AUT01a

### 版本与验证条件

| 项目 | 实际条件 |
|---|---|
| 范围 | AUT-01-01～03，TEST-01、TEST-31、TEST-33 客户端补证，需求基线 7a690bc |
| 被测交付物 | af09d8acb25f03ae28e144c6eca33a97e87898d6 的 [适配器](../../../packages/macaron-web/src/deploy_a.ts)和 Web 包源码、编译入口 |
| 环境 | macOS arm64，Node.js v22.23.2，pnpm 12.15.0 |
| 隔离与样本 | 临时 CODEX_HOME，无会话、凭证或存储接入。每例新建 [fixture](../../../packages/macaron-web/tests/deploy_a.test.ts)，合成发布组合 sample-sync 与 demo，仅模拟宿主已核实标识 |
| 独立对照 | 确认、打开、剪贴板三个空数组，测试侧固定完整提示词和预期 URL，发布对象取深拷贝 |

### 执行与复跑

仓库根设置临时目录，执行以下命令，结束用 rmdir 清理空目录。检查退出码均为 0。指定用例 9/9，类型检查及构建三包通过，全包 Web 16、App 9、启动器 6 共 31/31，仓库检查 12/12。构建后在测试目录将导入指向产物，经标准输入重放同组断言 9/9。各轮无失败或跳过，重复运行不累计样本。

```sh
set -eo pipefail
export CODEX_HOME=$(mktemp -d)
trap 'rmdir "$CODEX_HOME"' EXIT
pnpm --dir packages/macaron-web run test -- tests/deploy_a.test.ts
pnpm check:ts
pnpm build:ts
pnpm test:ts
pnpm check:repo
cd packages/macaron-web/tests
sed 's|../src/index.ts|../dist/index.js|g' deploy_a.test.ts | node --experimental-strip-types --input-type=module-typescript
```

### 逐项实测

| 场景与断言 | 方向 | 预期 | 实测 | 判定 | 脱敏证据定位 |
|---|---|---|---|---|---|
| AUT-01-01 | 正向 | 固定纯文本，无秘密或调度输入 | 两端逐字核对 Plugin、CLI、本机绑定和用户自行配置引导，完整编码参数与两个固定入口匹配 | 本层通过 | preview, confirm and cancel |
| AUT-01-01 | 反向 | 预览或取消不打开 | 每端预览 0 次确认和打开，三次取消后打开总数仍为 3 | 本层通过 | 同上 |
| AUT-01-02 | 反向 | 拒绝危险输入并允许手工操作 | 每端禁用、异机、编码超限、缺发布组合、14 个非法标识组合及两种非法动作共 20 次阻断，均提示目标设备。Web 另拒绝 5 个非本机或非法来源 | 本层通过 | manual fallback、Web rejects |
| AUT-01-02 | 反向 | 调用异常可见且不泄露错误内容 | 两端异步打开拒绝与同步复制异常分别返回 open-failed 与 copy-failed，保留原文 | 本层通过 | failures are visible |
| AUT-01-03 | 正反 | 无调度依赖，确认时禁用应阻断 | 各端仅记录 codex://automations，后续安装未打开，禁用状态保留 | 本层通过 | only requests navigation |

### 写入与恢复读回

直接检查注入端记录。每端依次收到 codex://plugins/install/sample-sync?marketplace=demo、codex://new?prompt= 加完整编码文本、codex://automations，确认与打开序列一致。发布对象未变，剪贴板为空。降级组确认及打开均为零，每端剪贴板独立读回 20 份原文，Web 来源组另读回 1 份。异常组两数组均空。调用只返回 requested 或 copied 等操作状态。未写持久数据，无重启读回。

### 限制与复验

2048 是适配器默认长度上限，可由宿主指定。正式接入需由可信宿主提供已发布且设备可识别的组合。未核实实际发布、Electron、浏览器协议处理或真实安装、发送、计划创建与执行。来源检查只覆盖客户端，未验证跨主机网络连接。后续按三个关联流程补验。

## 3. 2026-12-24 AUT01a 面板复验

### 版本与验证条件

被测提交 c415a35b938ac619a48de220658b50dd92547556。在[上一轮](#2-2026-12-24-aut01a)相同环境增加 [mountDeployPanel](../../../packages/macaron-web/src/deploy_panel.ts) 和 [Chromium 用例](../../../packages/macaron-web/tests/deploy_panel.test.ts)。Google Chrome for Testing 160.0.8195.19 headless shell，以临时独立 profile 和本地 HTML 加载 dist/index.js。每端新建 DOM 和独立记录，Web 注入模拟 localhost 来源，宿主确认、协议及剪贴板均模拟。

### 执行与复跑

设置 MACARON_HEADLESS_SHELL 为上述可执行文件绝对路径，按上一轮命令全量复跑。源码和产物各 9/9，三包检查和编译通过，Web 17、App 9、启动器 6 共 32/32，仓库 12/12，均退出 0，无跳过。未设变量时浏览器用例跳过。单独复跑在构建后从 packages/macaron-web 执行 `node --experimental-strip-types --test tests/deploy_panel.test.ts`，每次自动清理临时目录。

初版浏览器测试有两次非零，取样时分别停在取消反馈和空面板。改用微任务等待并预加载三个模块后连续 12 次通过。

### 逐项实测与独立读回

| 场景 | 预期与实测 | 判定 |
|---|---|---|
| AUT-01-01 | 每端从只读文本框读回提示词和页面设备说明。首次点击取消，打开 0 次。补入合成发布组合后点击三按钮，确认累计 4 次，调用序列与上一轮三条 URL 一致，页面显示已请求 | 面板层通过 |
| AUT-01-02 | 缺标识时禁用安装，禁用协议后三入口不可点，复制按钮仍可用，剪贴板回调读回完整原文。注入两个异常后分别显示复制失败和打开失败 | 面板层通过 |
| AUT-01-03 | 无服务。挂起一次导航后同一按钮及另一入口重复点击，调用记录仅从 3 增至 4，复制仍可用。卸载后完成挂起操作，容器清空、原节点文本不变，确认累计 6 次 | 仅入口层通过 |

### 限制与复验

操作使用 DOM click()。未接入正式页面或 Electron IPC，未验证真实用户激活、协议注册或宿主结果。沿用上一轮其余缺口。

## 4. 2026-12-24 AUT01a 主线复验

被测提交 9544327261b249e4b430cc1b14d9667a1ce9dc5b 整合主线 dae6899。与[面板轮次](#3-2026-12-24-aut01a-面板复验)相比 packages 无差异，环境、隔离样本和命令沿用该轮，重新设置浏览器路径并执行全部步骤。源码和编译入口各 9/9，三包类型检查与构建通过，Web 17、App 9、启动器 6 合计 32/32，仓库检查 12/12。均退出 0，失败和跳过均为 0。

- AUT-01-01 双端确认后各读回三条预期链接，取消无额外调用，发布对象未变。
- AUT-01-02 双端各 20 次降级复制与 Web 5 个来源拒绝符合预期，面板保留设备提示及失败反馈。
- AUT-01-03 无服务时各记录一次 Automations 导航，面板挂起期间重复点击仅新增一次调用，卸载后无迟到更新。

客户端层通过。未改变前两轮宿主限制，正式验收仍受阻。
