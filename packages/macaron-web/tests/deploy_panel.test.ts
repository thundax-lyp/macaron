import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { mkdtemp, cp, writeFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { promisify } from 'node:util';
import { pathToFileURL } from 'node:url';
import test from 'node:test';

const shell = process.env.MACARON_HEADLESS_SHELL;
test('AUT-01 compiled panel in isolated Chromium', { skip: !shell }, async () => {
    const dir = await mkdtemp(join(tmpdir(), 'deploy-panel-'));
    try {
        await cp('dist', join(dir, 'dist'), { recursive: true });
        const page = join(dir, 'index.html');
        await writeFile(
            page,
            `<link rel="modulepreload" href="./dist/client.js"><link rel="modulepreload" href="./dist/deploy_a.js"><link rel="modulepreload" href="./dist/deploy_panel.js"><main></main><script type="module">
import {mountDeployPanel, createWebDeploy, createAppDeploy, deployPrompt} from './dist/index.js';
const root = document.querySelector('main');
const check = value => { if (!value) throw Error('failed'); };
const tick = async () => { await Promise.resolve(); await Promise.resolve(); };
for (const kind of ['App','Web']) {
    const calls = [], copies = [], confirmed = [];
    let finish;
    const host = {
        enabled:true, target:'local',
        confirm: entry => {confirmed.push(entry.url); return confirmed.length > 1;},
        open: url => calls.push(url), copy: text => copies.push(text),
    };
    const adapter = kind === 'App' ? createAppDeploy(host) : createWebDeploy(host,()=> 'http://localhost');
    const panel = mountDeployPanel(root,adapter);
    const [copy,install,prefill,manage] = root.querySelectorAll('button');
    const click = async btn => { btn.click(); await tick(); };
    check(root.querySelector('textarea').value === deployPrompt && root.textContent.includes('目标设备'));
    check(install.disabled && root.textContent.includes('可信发布'));
    await click(prefill);
    check(!calls.length && root.textContent.includes('已取消'));
    host.verifiedRelease = {plugin:'sample',marketplace:'demo'};
    panel.refresh();
    for (const btn of [install,prefill,manage]) await click(btn);
    check(calls.join('|') === ['codex://plugins/install/sample?marketplace=demo',
        'codex://new?prompt='+encodeURIComponent(deployPrompt),'codex://automations'].join('|'));
    check(confirmed.length === 4 && root.textContent.includes('已请求'));
    host.enabled = false;
    panel.refresh();
    check(install.disabled && prefill.disabled && manage.disabled && !copy.disabled);
    await click(copy);
    check(copies[0] === deployPrompt && root.textContent.includes('已复制'));
    host.enabled = true;
    host.open = host.copy = () => {throw Error('secret')};
    panel.refresh();
    await click(copy);
    await click(manage);
    check(root.textContent.includes('复制失败') && root.textContent.includes('打开失败'));
    host.open = url => new Promise(resolve => {finish = resolve; calls.push(url)});
    manage.click(); manage.click(); install.click();
    check(!copy.disabled && calls.length === 4);
    const section = root.firstChild, before = section.textContent;
    panel.unmount(); finish(); await tick(); await click(copy);
    check(!root.firstChild && section.textContent === before && confirmed.length === 6);
}
root.textContent = 'passed';
</script>`,
        );
        const { stdout } = await promisify(execFile)(
            shell!,
            [
                '--headless',
                '--allow-file-access-from-files',
                '--user-data-dir=' + join(dir, 'profile'),
                '--virtual-time-budget=3000',
                '--dump-dom',
                pathToFileURL(page).href,
            ],
            { timeout: 15000 },
        );
        assert.match(stdout, /<main>passed<\/main>/);
    } finally {
        await rm(dir, { recursive: true, force: true });
    }
});
