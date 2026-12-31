# PRJ-01 项目当前版本验证证据

[需求](../../10-requirements/REQ-PROJECT.md#req-prj-01) · [分册](../READINESS-PROJECT.md#prj-01) · [判定口径](../CURRENT-READINESS.md#判定口径)

<a id="evidence-prj-01-01"></a>

## PRJ-01-01 保留未选版本

固定范围更新后 A 仍能按旧 ID 选择，原批次仍只含两个项目。见[macOS Local 项目批次与归档](PRJ-02-VERIFICATION.md#macos-项目批次-2026-12-27)。

<a id="evidence-prj-01-02"></a>

## PRJ-01-02 重新引入项目

归档的 Default 显式纳入后关联为 verified，仅覆盖同端恢复。见[macOS Local 项目批次与归档](PRJ-02-VERIFICATION.md#macos-项目批次-2026-12-27)。

<a id="evidence-prj-01-03"></a>

## PRJ-01-03 保住已存项目

相关对照见[macOS Local 项目批次与归档](PRJ-02-VERIFICATION.md#macos-项目批次-2026-12-27)。

### LA16 2026-12-25

项目缺失 合成枚举缺少已保存成员时停止发布，目标文件、设备引用和发布日志不变，不产生删除记录。 项目版本索引、移除项目与跨机同步待验。

环境、命令、原反例和读回见[同轮验证](BKP-01-VERIFICATION.md#la16-2026-12-25)。仅覆盖 macOS 本机单项目保护，整项仍受阻。

### LA16 零命中复验 2026-12-25

项目缺失 已知会话失联时旧版仍可读，未推进基线。

[同轮环境、命令和结果](BKP-01-VERIFICATION.md#la16-零命中复验-2026-12-25)。原轮未覆盖预置授权补查后的零计数反馈，本次补验该路径，其余缺口不变。

### LV01 macOS 2026-12-25

项目版本 两版各一条 A 会话，第二轮只在新版。

[同轮候选、主测入口、反例和限制](QRY-01-VERIFICATION.md#lv01-macos-2026-12-25)。仅限上述子集，[Linux 正式入口受阻](QRY-01-VERIFICATION.md#lv01-linux-2026-12-25)。
