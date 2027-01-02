use super::TREE;

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
fn guide(prefix: &str) {
    println!("下列命令以 ./macaron 为前缀。尖括号替换为实际值，路径含空格请加引号。参数表列出可解析选项，可用范围见说明。");
    if matches!(
        prefix,
        "" | "setup" | "project" | "project list" | "project bind"
    ) {
        let mkdir = if cfg!(windows) {
            "（本地 NTFS，当前用户独占并继承权限）"
        } else {
            "mkdir -m 700 <目录>"
        };
        println!("首次使用（同机单项目，需 PATH 中的 codex 支持实验接口，已有项目、唯一根目录和非空会话）
  1 Local 明文存储，请自行保护，遮盖仍可能遗漏敏感信息。另建私有空目录 {mkdir}
    setup --storage local --path <绝对路径>
    核对后在原命令追加 --confirm <ID>=save。setup --json 查看状态。
    或用专用 Git 仓库，HTTPS 先用同目标 --credentials 验证授权，禁止在 URL 中写凭证。
    setup --storage git --repository <https://地址或file:///私有目录.git> [--branch main]
    或用 S3 专用桶或前缀。先用 --credentials 在本机页面输入访问键 ID 和密钥（以冒号分隔），再用同一目标配置仓库。
    setup --storage s3 --bucket <桶> --region <区域> [--endpoint <地址>] [--prefix <专用前缀>] [--credentials]
  2 project list 按根目录核对原生 ID，再执行 project bind <原生ID> <已有根目录>
    核对后追加 --confirm <ID>=bind，取输出的同步 ID 用于 backup --project <同步ID>。");
    }
    if matches!(prefix, "" | "backup") {
        println!(
            "备份与许可（backup --help）
  backup 省略 --project 动态选择本机已绑定项目和确证无归属的 default。重复 --project 固定选择多个项目。
  backup --project <同步ID> 默认遮盖，核对范围、风险和跳过项后重跑原命令
    仅备份追加 --confirm <发布ID>=mask，不改变已有阅读许可
    正式配置保留明文用 --redaction original，再追加 --confirm <发布ID>=original，注意泄露风险
    同时授权离线阅读再追加 --confirm <阅读ID>=grant。两项同次提交，阅读答复五分钟有效
    正式 Local 原文备份可重复 --allow-image <绝对路径>，仅授权本次匹配的用户图片，确认时重复提供。
    单独管理用 backup --project <同步ID> --offline-read grant 或 revoke，按提示确认，不发布
  仅采集获准的内嵌图片，可能漏采。部分成功请核对逐项结果，不能据此判断删除或保证可恢复。"
        );
    }
    if prefix.is_empty() || prefix.starts_with("snapshot") || prefix.starts_with("thread") {
        println!(
            "已授权后可断源重启（保留 HOME 与仓库）
  snapshot list 按时间选择所需快照，包括旧版。翻页保留条件追加 --cursor <游标>
  thread list --snapshot <快照ID>
  thread read <会话ID> --snapshot <同一快照ID>
  thread turns <会话ID> --snapshot <同一快照ID>
  thread items <会话ID> <轮次ID> --snapshot <同一快照ID>。附件仅展示引用，不执行历史操作。"
        );
    }
    println!("分层帮助用 <命令> --help。退出 0 成功，1 待确认、部分完成或失败，2 参数错误。--json 结果读 stdout，诊断见 stderr。--non-interactive 不代答。");
}

pub(super) fn show(prefix: &str) {
    println!("Macaron Session Sync\nUsage: macaron {prefix} [options]\n-h --help   -V --version   --non-interactive");
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    guide(prefix);
    for &(cmd, usage, options) in TREE.iter().filter(|l| l.0.starts_with(prefix)) {
        print!("  {cmd} {usage}");
        for opt in options.split_whitespace() {
            print!(" --{opt}")
        }
        if cmd != "server" {
            print!(" --json")
        }
        println!();
        let capability = match cmd {
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            "diff" => "diff --project <同步ID> [--from <设备UUID>] [--limit 1..100] [--cursor <游标>] 只读逐会话差异",
            "status" => "status --offline --limit 1..100 [--cursor <游标>] 查看同次观察的分类明细，失效后重新查询。",
            "init" => "init [--project <本机同步ID>] [--from <设备UUID>] [--dry-run] 核对初始关系，按提示追加 --confirm <ID>=initialize 或 =cancel。完成后执行 sync。",
            "sync" => "无需确认时自动初始化，提示 INIT_REQUIRED 时先执行 init。sync --dry-run [--project <同步ID>] [--from <设备UUID>]，可重复指定。正式 sync --project <本机同步ID> 按提示分别确认接收及原文发布。--recover-thread <缺项ID> 仅限单项目正式同步，单独核对补回或暂缓。单项目单来源 --non-interactive --json 可附 --run-id <小写 UUIDv4> 关联本次摘要。正式移动同步须显式指定两次 --project，单机核对本机项目，有来源时核对来源两项目及既有映射。",
            "device list" => "device list 查看 Local 来源 UUID、授权和排除状态。setup --authorize-device / --revoke-device / --exclude-device / --include-device 后接 UUID。",
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            "setup" => "组织偏好用 setup --project <同步ID> [--include-pins true|false] [--include-groups true|false]，省略保留，默认关闭。未配置时可用 setup --json 或 setup --storage local --path <directory> --dry-run",
            "repair" => "指定 --project <原生项目ID>，首次 --register --thread <原生ID>。重绑时 --thread 传本机逻辑ID。先 --dry-run，移除后追加 --confirm <ID>=register、rebind 或 cancel。",
            "inspect" => "指定 --project <原生项目ID> [--thread <本机逻辑ID>] 复验已登记映射。",
            "doctor" => "默认静态检查，--trusted-codex 仅接受受信程序绝对路径，未探测项报告未知",
            #[cfg(any(unix, windows))]
            "project list" => "默认本机候选项目。已授权 Local 历史项目用 --from 设备UUID、--snapshot 快照ID 或 --source archive，支持 --limit 和 --cursor",
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            "project archive" | "project unarchive" => "Local 项目需先完整备份，核实无变化后确认归档状态。原文中的本地图片须在预览和确认时逐一重传 --allow-image <绝对路径>。恢复时使用 --include-archived 显式纳入。",
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            "project bind" => "project bind <原生 ID> <已有根目录>... 或重复 --map <来源根> <目标根>，首次指定全部根，按提示确认，setup --json 查看绑定",
            #[cfg(any(unix, windows))]
            "backup" => "独立包 backup --thread <id> --snapshot <id> --output <绝对路径> --redaction original|mask，离线 verify --source <包>。Local 动态全部，backup --project <sync-id> 可重复指定以固定范围，Default 使用 default。Git 和 S3 限单项目，仅 Local 可用 --offline-read grant|revoke，默认 mask，正式配置可选 --redaction original",
            #[cfg(any(unix,windows))]
            "verify" => "verify --source <绝对路径>，离线核对单会话包或旧纯文本包的格式、覆盖和 SHA-256。请用可信来源比对摘要。",
            #[cfg(any(unix, windows))]
            "restore" => "restore --candidates --dry-run [--project <同步ID>]... [--from <设备UUID>]... 只读汇总 Local 候选。restore --snapshot <id> --thread <id> [--replica <只读仓库目录>] [--map <同步ID> <来源根> <目标根>]... [--dry-run]。已准备后沿用单会话参数，加 --continuation <目标线程ID>/<用户提问轮次ID> 只读核对续聊，不自动发问。先预览，移除 --dry-run 后按提示分别确认恢复与阅读。正式快照新建前，按目标 cwd 的 config/read 核对 model、model_provider 和显式 model_context_window。在私有 ~/.macaron/context-budget.json 填写 model、provider、window，以及经核实的 token 上界 reserve、tokensPerByte、tokensPerImage（Unix 权限 0600）。按预留量、注入 JSON 字节和图片数计算，capacity.upperBound 不得超过 capacity.limit。无可靠预算时保留归档并暂停创建，复核已有回执无需预算。项目使用 restore [--project <同步ID>]... [--include-archived] [--from <设备ID>] [--replica <目录>] [--snapshot <版本>]，默认最新，部分跳过退出 1。独立包使用 restore --source <文件>，已发布单会话包可加 --map <同步ID> <来源根> <目标根>。",
            #[cfg(any(unix, windows))]
            "snapshot list" => "已授权单项目 Local：按创建时间列出可读快照，仅本机，项目用 sync-id",
            #[cfg(any(unix, windows))]
            "thread search" | "thread occurrences" => "Local search 默认查已授权项目，可重复 --project 和 --from 设备UUID，或用 --snapshot 固定快照。occurrences 要求 --snapshot。忽略大小写搜索问答，连字符开头的关键词放在所有选项后，用 -- 分隔，--since 含起点，--until 不含终点。用 occurrences 的 turnCursor 另查 turns，不带时间条件",
            #[cfg(any(unix, windows))]
            "thread list" => "已授权单项目 Local：必须指定 --snapshot，按标题子串和更新时间筛选，项目用 sync-id",
            #[cfg(any(unix, windows))]
            "thread analyze" => "summarize 或 answer，重复 --material 提供含 dataset、project、source、thread、snapshot、page 的 JSON。仅限可信终端本人确认，按顺序向禁用工具的临时会话发送一轮遮盖文本并显示回答，可能收费。",
            "thread create" => "仅显式 --confirm model=send 后，从标准输入读取一行非敏感文本，新建会话并调用当前模型。输出首轮回执及独立核对摘要。--model-timeout 指定首轮总等待秒数（1 至 3600，默认 600）。结果不明请勿重发。",
            "thread trust-origin" => "从标准输入读取原设备回执，传独立受信渠道核对的摘要并加 --confirm origin=trust。不得信任仓库声明。",
            "thread read" => "单会话明文包：thread read <thread-id> --source <文件>。已授权 Local（可加 --dataset=数据集 --project=同步ID --from 设备UUID）：thread read <thread-id> --snapshot <snapshot-id> [--compare <另一快照ID>]，可重复 --compare 核对同一来源的共同前缀。以 - 开头的会话 ID 放在所有选项之后，用 -- 分隔",
            #[cfg(any(unix, windows))]
            "thread turns" => "已授权 Local（可加 --dataset=数据集 --project=同步ID --from 设备UUID）：thread turns <thread-id> --snapshot <snapshot-id>，由近及远",
            #[cfg(any(unix, windows))]
            "thread items" => "已授权 Local（可加 --dataset=数据集 --project=同步ID --from 设备UUID）：thread items <thread-id> <turn-id> --snapshot <snapshot-id>，仅展示附件引用",
            _ => "仅支持参数解析，尚未接通业务处理",
        };
        println!("    {capability}");
    }
}
