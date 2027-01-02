import assert from 'node:assert/strict';
import test from 'node:test';
import { createAppDeploy, createWebDeploy, deployPrompt } from '../src/index.ts';
import type { DeployHost } from '../src/index.ts';

function fixture(kind: 'App' | 'Web') {
    const calls: string[] = [];
    const clipboard: string[] = [];
    const confirmations: string[] = [];
    const host: DeployHost = {
        enabled: true,
        target: 'local',
        verifiedRelease: { plugin: 'sample-sync', marketplace: 'demo' },
        confirm(entry) {
            confirmations.push(entry.url);
            return true;
        },
        open(url) {
            calls.push(url);
        },
        copy(text) {
            clipboard.push(text);
        },
    };
    const page = { origin: 'http://127.0.0.1:1234' };
    const ui = kind === 'App' ? createAppDeploy(host) : createWebDeploy(host, () => page.origin);
    return { calls, clipboard, confirmations, host, ui, page };
}

for (const kind of ['App', 'Web'] as const) {
    test(`AUT-01-01 ${kind} preview, confirm and cancel`, async () => {
        const { ui, host, calls, clipboard, confirmations } = fixture(kind);
        const initial = structuredClone(host.verifiedRelease);
        const prompt =
            '请先与我核对目标设备执行账户下的 Macaron Plugin、CLI 和本机绑定。确认可用后，引导我在 Codex Automations 中自行配置自动同步，并在执行前由我确认。';
        assert.equal(deployPrompt, prompt);
        const routes = {
            install: 'codex://plugins/install/sample-sync?marketplace=demo',
            prefill: 'codex://new?prompt=' + encodeURIComponent(prompt),
            automations: 'codex://automations',
        };
        for (const [action, url] of Object.entries(routes)) {
            const entry = ui.preview(action);
            assert.equal(entry.status, 'ready');
            assert.equal(entry.url, url);
            assert.equal(entry.prompt, prompt);
        }
        assert.deepEqual(calls, []);
        assert.deepEqual(confirmations, []);
        for (const action of Object.keys(routes)) {
            assert.equal((await ui.onClick(action)).status, 'requested');
        }
        host.confirm = () => false;
        for (const action of Object.keys(routes)) {
            assert.equal((await ui.onClick(action)).status, 'cancelled');
        }
        assert.deepEqual(confirmations, Object.values(routes));
        assert.deepEqual(calls, Object.values(routes));
        assert.deepEqual(clipboard, []);
        assert.deepEqual(host.verifiedRelease, initial);
    });
}

test(`AUT-01-02 shared deployment manual fallback and route protection`, async () => {
    const { ui, host, calls, clipboard, confirmations } = fixture('App');
    async function blocked(action: unknown, reason: string) {
        const result = await ui.onClick(action);
        assert.equal(result.status, 'blocked');
        assert.equal(result.reason, reason);
        assert.match(result.guidance, /本机.*目标设备/);
        assert.equal(result.prompt, deployPrompt);
        assert.deepEqual(clipboard, []);
    }
    host.enabled = false;
    await blocked('prefill', 'disabled');
    host.enabled = true;
    host.target = 'other';
    await blocked('automations', 'other-device');
    host.target = 'local';
    host.maxUrlLength = 'codex://new?prompt='.length + deployPrompt.length;
    await blocked('prefill', 'too-long');
    delete host.maxUrlLength;
    delete host.verifiedRelease;
    await blocked('install', 'unpublished');
    for (const id of ['..', 'x/y', 'a?token=1', 'a%23', 'x#', 'x&y', 'x\n']) {
        host.verifiedRelease = { plugin: id, marketplace: 'demo' };
        await blocked('install', 'unpublished');
        host.verifiedRelease = { plugin: 'sample', marketplace: id };
        await blocked('install', 'unpublished');
    }
    await blocked('codex://automations', 'invalid-action');
    await blocked({ action: 'prefill', schedule: 'daily', token: 'secret' }, 'invalid-action');
    assert.deepEqual(calls, []);
    assert.deepEqual(confirmations, []);
    assert.equal((await ui.copy()).status, 'copied');
    assert.deepEqual(clipboard, [deployPrompt]);
});

test(`AUT-01-02 shared deployment failures are visible and sanitized`, async () => {
    const { ui, host, clipboard, calls } = fixture('App');
    host.open = async () => {
        throw Error('secret');
    };
    host.copy = () => {
        throw Error('secret');
    };
    const result = await ui.onClick('prefill');
    const copy = await ui.copy();
    assert.equal(result.status, 'open-failed');
    assert.equal(copy.status, 'copy-failed');
    assert.doesNotMatch(JSON.stringify([result, copy]), /secret/);
    assert.equal(copy.prompt, deployPrompt);
    assert.deepEqual(clipboard, []);
    assert.deepEqual(calls, []);
});

test(`AUT-01-03 App only requests navigation without service or scheduler`, async () => {
    const { ui, host, calls } = fixture('App');
    await ui.onClick('automations');
    host.confirm = (entry) => {
        entry.url = 'https://example.invalid';
        host.enabled = false;
        return true;
    };
    assert.equal((await ui.onClick('install')).status, 'blocked');
    assert.deepEqual(calls, ['codex://automations']);
    assert.equal(host.enabled, false);
});
test('AUT-01-02 Web rejects nonlocal origins before confirmation', async () => {
    const { ui, page, calls, confirmations, clipboard } = fixture('Web');
    for (page.origin of [
        'http://192.0.2.1',
        'http://localhost.example',
        'http://remote@localhost',
        'null',
        'file://localhost',
    ]) {
        const result = await ui.onClick('prefill');
        assert.equal(result.status, 'blocked');
        assert.equal(result.reason, 'nonlocal');
    }
    await ui.copy();
    assert.deepEqual(clipboard, [deployPrompt]);
    assert.deepEqual(calls, []);
    assert.deepEqual(confirmations, []);
});

test('AUT-01-03 Web rechecks the page origin after confirmation', async () => {
    const { ui, host, page, calls } = fixture('Web');
    host.confirm = () => {
        page.origin = 'https://external.invalid';
        return true;
    };
    const result = await ui.onClick('install');
    assert.equal(result.status, 'blocked');
    assert.equal(result.reason, 'nonlocal');
    assert.deepEqual(calls, []);
});
