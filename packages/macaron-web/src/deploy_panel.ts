import type { createAppDeploy, DeployAction, DeployResult } from './deploy_a.js';

type Adapter = ReturnType<typeof createAppDeploy>;
const actions: Record<DeployAction, string> = {
    install: '安装 Plugin',
    prefill: '预填自动同步提示词',
    automations: '打开 Automations',
};
const reasons = {
    'invalid-action': '未知入口',
    'other-device': '目标在其他设备',
    disabled: '协议唤起已禁用',
    unpublished: '缺少可信发布标识',
    'too-long': '链接过长',
    nonlocal: '仅支持本机 Web',
};
const feedback = {
    cancelled: '已取消打开。',
    requested: '已请求打开，请在本机 Codex 核对结果。若未打开，请复制提示词。',
    copied: '已复制提示词，请在目标设备手动粘贴。',
    'open-failed': '打开失败，请复制提示词。',
    'copy-failed': '复制失败，请选中上方提示词手动复制。',
};

export function mountDeployPanel(root: HTMLElement, adapter: Adapter) {
    const doc = root.ownerDocument;
    const section = doc.createElement('section');
    let mounted = true;
    const cleanup: (() => void)[] = [];

    function add<K extends keyof HTMLElementTagNameMap>(tag: K, text: string) {
        const node = doc.createElement(tag);
        node.textContent = text;
        section.append(node);
        return node;
    }

    const { prompt, guidance } = adapter.preview('prefill');
    add('h2', '部署到 Codex');
    add('p', guidance);
    const preview = add('textarea', prompt);
    preview.readOnly = true;
    preview.rows = 5;
    preview.setAttribute('aria-label', '自动同步提示词预览');

    function button(label: string, click: () => void) {
        const control = add('button', label);
        control.type = 'button';
        control.addEventListener('click', click);
        cleanup.push(() => control.removeEventListener('click', click));
        return control;
    }

    const copy = button('复制提示词', () => void run('copy'));
    const copyStatus = add('p', '');
    copyStatus.setAttribute('role', 'status');
    const controls = (Object.keys(actions) as DeployAction[]).map((action) => ({
        action,
        control: button(actions[action], () => void run(action)),
        hint: add('span', ''),
    }));
    const status = add('p', '');
    status.setAttribute('role', 'status');
    let opening = false;
    let copying = false;

    function refresh() {
        if (!mounted) return;
        copy.disabled = copying;
        for (const { action, control, hint } of controls) {
            const entry = adapter.preview(action);
            control.disabled = opening || entry.status === 'blocked';
            hint.textContent = entry.status === 'blocked' ? reasons[entry.reason] : '';
        }
    }

    async function run(action: DeployAction | 'copy') {
        const isCopy = action === 'copy';
        if (!mounted || (isCopy ? copying : opening)) return;
        const output = isCopy ? copyStatus : status;
        if (isCopy) copying = true;
        else opening = true;
        output.textContent = isCopy ? '正在复制…' : '正在请求打开…';
        refresh();
        try {
            const result: DeployResult = await (isCopy ? adapter.copy() : adapter.onClick(action));
            if (mounted) {
                output.textContent =
                    result.status === 'blocked' ? reasons[result.reason] : feedback[result.status];
            }
        } catch {
            if (mounted) output.textContent = feedback[isCopy ? 'copy-failed' : 'open-failed'];
        } finally {
            if (isCopy) copying = false;
            else opening = false;
            refresh();
        }
    }

    refresh();
    root.append(section);
    return {
        refresh,
        unmount() {
            mounted = false;
            for (const remove of cleanup) remove();
            section.remove();
        },
    };
}
