import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import {
    existsSync,
    readFileSync,
    renameSync,
    symlinkSync,
    unlinkSync,
    writeFileSync,
} from 'node:fs';
import { createConnection, createServer } from 'node:net';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { allocateSandbox, createSamples } from './sandbox.mjs';

const host = '127.0.0.1';
const device = 'same-device';
async function probe({ HOME, CODEX_HOME, port }) {
    for (const dir of [HOME, CODEX_HOME]) {
        const file = join(dir, 'probe');
        writeFileSync(file, String(port), { flag: 'wx' });
        assert.equal(readFileSync(file, 'utf8'), String(port));
    }
    const socket = createConnection(port, host);
    try {
        await once(socket, 'connect');
    } finally {
        socket.destroy();
    }
}
async function released({ HOME, CODEX_HOME, storagePrefix, port }) {
    for (const path of [HOME, CODEX_HOME, storagePrefix, dirname(HOME)])
        assert.equal(existsSync(path), false);
    const server = createServer();
    try {
        server.listen(port, host);
        await once(server, 'listening');
    } finally {
        server.close();
    }
}
function verify(items) {
    for (const { path, item } of items)
        assert.deepEqual(JSON.parse(readFileSync(path, 'utf8')), item);
}
async function allocate(t) {
    const box = await allocateSandbox(device);
    t.after(box.cleanup);
    return box;
}
if (process.argv[2] === '--fault') {
    const box = await allocateSandbox(device);
    process.env.HOME = box.HOME;
    process.env.CODEX_HOME = box.CODEX_HOME;
    const items = createSamples(box);
    verify(items);
    await probe(box);
    process.send(box);
    await once(process, 'message');
    assert.fail('REL-02-02 injected failure');
} else {
    for (const signal of [null, 'SIGTERM', 'SIGINT'])
        test(
            'REL-02-02 同名并发、故障退出与重复清理 ' + (signal ?? 'assert'),
            { timeout: 15000 },
            async (t) => {
                const box = await allocate(t);
                const items = createSamples(box);
                assert.deepEqual(
                    items.map(({ item }) => [item.state, item.selected, !!item.targetThreadId]),
                    [
                        ['verified', true, true],
                        ['staged', true, false],
                        ['pending', true, false],
                        ['protected', false, true],
                    ],
                );
                await probe(box);
                const child = spawn(process.execPath, [fileURLToPath(import.meta.url), '--fault'], {
                    stdio: ['ignore', 'ignore', 'pipe', 'ipc'],
                    env: { TMPDIR: process.env.TMPDIR },
                });
                t.after(() => {
                    if (child.exitCode === null) child.kill();
                });
                let error = '';
                child.stderr.on('data', (chunk) => (error += chunk));
                const closed = once(child, 'close');
                const other = await Promise.race([
                    once(child, 'message').then(([value]) => value),
                    closed.then(() => assert.fail('子进程未完成分配')),
                ]);
                assert.equal(other.device, box.device);
                for (const key of ['HOME', 'CODEX_HOME', 'port', 'storagePrefix'])
                    assert.notEqual(other[key], box[key]);
                verify(items);
                if (signal) {
                    child.kill(signal);
                    assert.deepEqual(await closed, [null, signal]);
                } else {
                    child.send('fail');
                    assert.deepEqual(await closed, [1, null]);
                    assert.match(error, /AssertionError.*REL-02-02 injected failure/);
                }
                await released(other);
                verify(items);
                await box.cleanup();
                await box.cleanup();
                await released(box);
            },
        );
    test('REL-02-02 拒绝替换根目录，清理不跟随外部链接', async (t) => {
        const [a, b] = await Promise.all([allocate(t), allocate(t)]);
        const items = createSamples(b);
        const root = dirname(a.HOME);
        const moved = root + '-moved';
        symlinkSync(b.storagePrefix, join(a.HOME, 'external'), 'dir');
        renameSync(root, moved);
        try {
            symlinkSync(b.storagePrefix, root, 'dir');
            try {
                await assert.rejects(a.cleanup(), /隔离目录已被替换/);
            } finally {
                unlinkSync(root);
            }
        } finally {
            renameSync(moved, root);
        }
        await a.cleanup();
        await a.cleanup();
        await released(a);
        assert.throws(() => createSamples(a), /隔离环境不可用/);
        assert.throws(() => createSamples({ ...b }), /未知隔离环境/);
        verify(items);
        await probe(b);
    });
}
