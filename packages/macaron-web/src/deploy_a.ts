export const deployPrompt =
    '请先与我核对目标设备执行账户下的 Macaron Plugin、CLI 和本机绑定。' +
    '确认可用后，引导我在 Codex Automations 中自行配置自动同步，并在执行前由我确认。';

export type DeployAction = 'install' | 'prefill' | 'automations';
type Block =
    | 'invalid-action'
    | 'other-device'
    | 'disabled'
    | 'unpublished'
    | 'too-long'
    | 'nonlocal';
type Preview = {
    prompt: string;
    guidance: string;
} & ({ status: 'ready'; url: string } | { status: 'blocked'; reason: Block });

export type DeployResult =
    | Exclude<Preview, { status: 'ready' }>
    | {
          status: 'cancelled' | 'requested' | 'copied' | 'open-failed' | 'copy-failed';
          prompt: string;
          guidance: string;
      };

export interface DeployHost {
    enabled: boolean;
    target: 'local' | 'other';
    maxUrlLength?: number;
    // Host-owned release metadata only. Never populate from IPC, query strings or bundle source.
    verifiedRelease?: { plugin: string; marketplace: string };
    confirm: (preview: Extract<Preview, { status: 'ready' }>) => boolean;
    copy: (text: string) => void | Promise<void>;
    open: (url: string) => void | Promise<void>;
}

const manual = {
    prompt: deployPrompt,
    guidance:
        '链接仅唤起本机 Codex。可复制提示词到目标设备手动粘贴，在 Codex 内确认安装或发送并核对结果。',
};

function installUrl(release: DeployHost['verifiedRelease']) {
    if (!release) return;
    const { plugin, marketplace } = release;
    const valid = (id: string) => typeof id === 'string' && /^[a-zA-Z0-9][a-zA-Z0-9_-]*$/.test(id);
    if (valid(plugin) && valid(marketplace)) {
        return `codex://plugins/install/${plugin}?marketplace=${marketplace}`;
    }
}

function adapter(host: DeployHost, local: () => boolean) {
    function preview(action: unknown): Preview {
        const blocked = (reason: Block): Preview => ({ ...manual, status: 'blocked', reason });
        if (!local()) return blocked('nonlocal');
        if (host.target !== 'local') return blocked('other-device');
        if (host.enabled !== true) return blocked('disabled');
        let url: string;
        switch (action) {
            case 'install': {
                const install = installUrl(host.verifiedRelease);
                if (!install) return blocked('unpublished');
                url = install;
                break;
            }
            case 'prefill':
                url = 'codex://new?prompt=' + encodeURIComponent(deployPrompt);
                break;
            case 'automations':
                url = 'codex://automations';
                break;
            default:
                return blocked('invalid-action');
        }
        const limit = host.maxUrlLength ?? 2048;
        if (!Number.isSafeInteger(limit) || url.length > limit) return blocked('too-long');
        return { ...manual, status: 'ready', url };
    }

    async function copy(): Promise<DeployResult> {
        try {
            await host.copy(deployPrompt);
            return { ...manual, status: 'copied' };
        } catch {
            return { ...manual, status: 'copy-failed' };
        }
    }

    // Keep confirmation and protocol invocation in the same browser activation.
    async function onClick(action: unknown): Promise<DeployResult> {
        try {
            const entry = preview(action);
            if (entry.status === 'blocked') return entry;
            const url = entry.url;
            if (host.confirm(entry) !== true) return { ...manual, status: 'cancelled' };
            const current = preview(action);
            if (current.status === 'blocked') return current;
            if (current.url !== url) return { ...manual, status: 'cancelled' };
            await host.open(url);
            return { ...manual, status: 'requested' };
        } catch {
            return { ...manual, status: 'open-failed' };
        }
    }
    return { preview, copy, onClick };
}

// Construct in the main process. IPC supplies only the action, never a URL or policy.
export function createAppDeploy(host: DeployHost) {
    return adapter(host, () => true);
}

// Bind onClick to a user gesture. Read the live page origin, never a URL parameter.
export function createWebDeploy(host: DeployHost, origin = () => location.origin) {
    return adapter(host, () => {
        try {
            const value = origin();
            const parsed = new URL(value);
            return (
                parsed.origin === value &&
                ['http:', 'https:'].includes(parsed.protocol) &&
                ['127.0.0.1', '[::1]', 'localhost'].includes(parsed.hostname)
            );
        } catch {
            return false;
        }
    });
}
