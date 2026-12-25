# 验收证据索引

按需求编号查阅产品实测记录。当前结论见[逐项需求状态](../CURRENT-READINESS.md#逐项需求状态)，归档方式见[验证规则](../../00-governance/VERIFICATION-RULES.md#验收证据归档)，新增记录使用[证据模板](TEMPLATE.md)。

## 业务需求

- [ENT-01 可用的产品入口](ENT-01-VERIFICATION.md#4-2026-12-24-k10-集成复验) · ENT-01-03 客户端层及 [ENT-01-02 安装与 ENT-01-03 启动器](ENT-01-VERIFICATION.md#6-2026-12-24-k11-主线复验)、[ENT-01-03 本机服务](ENT-01-VERIFICATION.md#7-2026-12-24-k13-本机服务)本层通过，正式验收受阻。 [ENT-01-01 B16](ENT-01-VERIFICATION.md#8-2026-12-24-b16-本地命令)原生 CLI 独立备份与查阅，核对成功、部分完成和用法错误，缺真实 Skill、恢复与同步。 [B16 返修复验](ENT-01-VERIFICATION.md#9-2026-12-24-b16-返修复验)伪终端取消明确未发布，退出 1。
- [ENT-02 任务结果与退出状态](ENT-02-VERIFICATION.md#4-2026-12-24-f06-集成复验) · [CLI 能力与未发布结果](ENT-02-VERIFICATION.md#9-2026-12-24-cli-能力与未发布结果)、ENT-02-03 入口层及 [ENT-02-01 受控生命周期](ENT-02-VERIFICATION.md#8-2026-12-24-k10-集成复验)通过，正式验收受阻。 · [LA01 本机预览](ENT-02-VERIFICATION.md#12-2026-12-25-la01-acl-复验)
- [ENT-03 已确认的操作决定](ENT-03-VERIFICATION.md#4-2026-12-24-k10-集成复验) · ENT-03-01 授权层通过，正式验收受阻。 [LA07 ENT-03-01 组合复验](SEC-01-VERIFICATION.md#13-2026-12-25-la07-组合复验)覆盖候选变化、取消、暂缓及版本复用免确认。 · [LA02 ENT-03-01](ENT-03-VERIFICATION.md#8-2026-12-25-la02) 取消、换目录与并发答复不会重复提交 · [复验](ENT-03-VERIFICATION.md#9-2026-12-25-la02-复验) 空目录替换后重新提问，旧答复不写入 · [LA02 主线整合](ENT-03-VERIFICATION.md#10-2026-12-25-la02-主线整合) · [ENT-03-01 LA04](ENT-03-VERIFICATION.md#11-2026-12-25-la04)及[确认失效复验](ENT-03-VERIFICATION.md#12-2026-12-25-la04-复验)及[离线暂缓](ENT-03-VERIFICATION.md#13-2026-12-25-la04-离线暂缓) 确认后保存一次，暂缓、目录替换、锁冲突与重复答复均未成功提交
- [CFG-01 已验证的存储配置](CFG-01-VERIFICATION.md) · CFG-01-02 Core 内存存储，正式验收受阻 · [LA01 本机预览](CFG-01-VERIFICATION.md#5-2026-12-25-la01-acl-复验) · [LA02 CFG-01-02](CFG-01-VERIFICATION.md#6-2026-12-25-la02) 确认空目标后建立明文仓库，拒绝覆盖并可重开 · [复验](CFG-01-VERIFICATION.md#7-2026-12-25-la02-复验) 拒绝缺失来源与配置目录的大小写别名 · [LA02 主线整合](CFG-01-VERIFICATION.md#8-2026-12-25-la02-主线整合)
- [CFG-02 本机凭证交付结果](CFG-02-VERIFICATION.md#3-2026-12-24-k06-主线复验) · CFG-02-01～04 临时服务层通过，正式验收受阻。
- [DEV-01 设备身份与来源记录](DEV-01-VERIFICATION.md#3-2026-12-24-f07-主线复验) · DEV-01-01 Core 身份层通过，真实发布与恢复验收受阻。 · [LA02 DEV-01-03](DEV-01-VERIFICATION.md#4-2026-12-25-la02) 新进程重开 UUID 与独立读取的身份一致 · [复验](DEV-01-VERIFICATION.md#5-2026-12-25-la02-复验) 合入组合复验设备 UUID 稳定 · [LA02 主线整合](DEV-01-VERIFICATION.md#6-2026-12-25-la02-主线整合)
- [PRJ-04 本机组织偏好](PRJ-04-VERIFICATION.md#8-2026-12-24-b07-风险复核整合) · PRJ-04-01 Core 补证通过，正式验收受阻。
- [BND-01 已确认的项目关联](BND-01-VERIFICATION.md#8-2026-12-24-b07-风险复核整合) · BND-01-01 Core 补证通过，正式验收受阻。 [BND-01-03 LA03](BND-01-VERIFICATION.md#10-2026-12-25-la03-主线整合) 同 Remote 三个同名项目按原生 ID 和根区分，分页与官方列表一致，见[开发版接口](../../20-interfaces/INTERFACE.md#session-sync-调用边界)。 · [BND-01-02 LA04](BND-01-VERIFICATION.md#11-2026-12-25-la04)及[确认失效复验](BND-01-VERIFICATION.md#12-2026-12-25-la04-复验) 缺目录不创建，重开仅列选中映射，替换来源或根后拒绝复用
- [SEL-01-02 LA03](SEL-01-VERIFICATION.md#3-2026-12-25-la03-主线整合) 新增 C 后 A、B 列表旧游标失效，刷新显示三个候选，交互与无人值守枚举均不写选择，正式验收受阻。 · [SEL-01-04 LA04](SEL-01-VERIFICATION.md#4-2026-12-25-la04)及[确认失效复验](SEL-01-VERIFICATION.md#5-2026-12-25-la04-复验) 错根、多根、未知 ID 和项目混选均拒绝，未选项目不变
- [BKP-01 独立可读的备份版本](BKP-01-VERIFICATION.md#11-2026-12-24-b08-元数据遮盖复验) · [CLI 全跳过保护](BKP-01-VERIFICATION.md#14-2026-12-24-cli-全跳过保护)。B08 PR #32，第 11 轮复验（代码 `3c45ce3`），main 基线 `a88215e`。BKP-01-01 Linux Core 转义元数据等字节遮盖、两版同机副本离线读回与仅供查询标记通过。原沙盒 `test:ci` 失败。MASTER 在 Linux SSH 环境对本轮代码提交前的同一工作树运行 `pnpm run ci`，退出 0。真实入口与跨设备验收受阻。 [BKP-01-01 B16](BKP-01-VERIFICATION.md#12-2026-12-24-b16-本地命令)单项目两版独立发布、重复不写、部分完成与离线读回，缺真实来源和第二台断网设备。 [B16 返修复验](BKP-01-VERIFICATION.md#13-2026-12-24-b16-返修复验)取消后仓库文件及设备引用不变。
- [BKP-02 备份完整性结论](BKP-02-VERIFICATION.md#5-2026-12-24-f03-空附件复验) · BKP-02-01 Core 合成快照引用层及[分段与问答索引](BKP-02-VERIFICATION.md#10-2026-12-24-b03-主线复验)通过，[BKP-02-02 采集前置层](BKP-02-VERIFICATION.md#7-2026-12-24-b01-主线复验)合成复验通过，正式验收受阻。 [Linux Core 预览](BKP-02-VERIFICATION.md#11-2026-12-25-la06-内嵌媒体预览)8 处引用去重为 3 份内容，独立摘要一致。
- [SYN-04 主会话与侧边历史](SYN-04-VERIFICATION.md#4-2026-12-24-b13-主线复验) · SYN-04-05 Core 判定通过，真实双端验收受阻。
- [QRY-01 离线归档项目](QRY-01-VERIFICATION.md#3-2026-12-24-b09-身份复验) · QRY-01-02 Core 本地读取通过，正式验收受阻。 [QRY-01-02 B16](QRY-01-VERIFICATION.md#4-2026-12-24-b16-本地命令)断源重开独立终端和 JSON 选读两版对话、操作与附件引用，缺真实授权解锁、无 Codex 环境断网 RPC 验证。 [B16 返修复验](QRY-01-VERIFICATION.md#5-2026-12-24-b16-返修复验)派生索引缺失时提示降级，必需段缺失和越权均拒绝。
- [MED-01 备份中的关联资源](MED-01-VERIFICATION.md#7-2026-12-24-med01a-查询整合复验) · MED-01-01～03 合成图片离线读取、逐引用缺口与缺失标记，真实来源及正式验收受阻。 [Linux Core 预览](MED-01-VERIFICATION.md#8-2026-12-25-la06-内嵌媒体预览)5 处图片与 3 处工具附件归属、8 处缺口及非法引用拒绝。 [LA07 MED-01-03 组合复验](SEC-01-VERIFICATION.md#13-2026-12-25-la07-组合复验)覆盖内嵌及外置图片越权排除与换图失效。
- [MED-02 会话中的可用附件](MED-02-VERIFICATION.md#5-2026-12-24-k07-历史判定整合复验) · MED-02-01 合成映射与隔离目标复验通过，正式验收受阻。
- [SEC-01 敏感风险摘要](SEC-01-VERIFICATION.md#10-2026-12-24-sec01a-遮盖规则整合复验) · SEC-01-01、SEC-01-02 公开接口复验通过，正式验收受阻。 [LA07 SEC-01-01、SEC-01-02 组合复验](SEC-01-VERIFICATION.md#13-2026-12-25-la07-组合复验)覆盖风险摘要、独立项继续及旧答复失效。
- [SEC-02 仅供查询的遮盖副本](SEC-02-VERIFICATION.md#9-2026-12-24-b06-发布日志整合复验) · SEC-02-01、SEC-02-03 完整历史副本层与模拟拒绝通过，正式验收受阻。 [LA07 SEC-02-01、SEC-02-02 组合复验](SEC-01-VERIFICATION.md#13-2026-12-25-la07-组合复验)覆盖复用版本用途、正文、消息索引、命令输出与 JSON 转义字节对照。
- [REL-02 中断后的最终结果](REL-02-VERIFICATION.md) · [REL-02-01 发布日志复验](REL-02-VERIFICATION.md#7-2026-12-24-f08-媒体恢复整合复验)、REL-02-02 隔离测试设施，正式验收受阻
- [REL-03 版本支持范围](REL-03-VERIFICATION.md#4-2026-12-24-b03-主线复验) · REL-03-01 合成判定层通过，跨版本实机验收受阻。 [REL-03-01 LA03](REL-03-VERIFICATION.md#6-2026-12-25-la03-主线整合) 跳过无执行位或启动被拒的候选，握手失败不切换宿主，旧宿主拒绝，实验能力缺失、未知结构、重复 ID、跨来源游标和两次读取漂移均不返回部分结果。
- [MNT-01 环境检查报告](MNT-01-VERIFICATION.md) · MNT-01-01 Unix Provider、[MNT-01-01 与 MNT-01-02 的 doctor 静态复验](MNT-01-VERIFICATION.md#5-2026-12-24-mnt01a-握手复验)，正式验收受阻
- [AUT-01 宿主部署结果](AUT-01-VERIFICATION.md#4-2026-12-24-aut01a-主线复验) · AUT-01-01～03 客户端适配和编译面板模拟通过，真实宿主验收受阻。

无独立业务编号的检查见[工程验证记录](../CURRENT-READINESS.md#验证记录)。
