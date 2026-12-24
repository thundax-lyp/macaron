import { randomUUID } from 'node:crypto';
import { once } from 'node:events';
import { lstatSync, mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:net';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const owners = new WeakMap();
const active = new Set();
// exit 阶段只能同步回收目录，进程退出会关闭监听套接字。
function cleanupAll() {
    for (const remove of active) {
        try {
            remove();
        } catch {
            console.error('隔离目录清理失败，请核对目录归属');
            process.exitCode ||= 1;
        }
    }
}
// 仅接管默认终止行为，已有宿主处理器自行决定是否退出。
const signals = ['SIGINT', 'SIGTERM'];
function terminate(signal) {
    if (process.listenerCount(signal) > 1) return;
    cleanupAll();
    process.off(signal, terminate);
    process.kill(process.pid, signal);
}

// 设备名只作为标签。端口保持占用，启动测试服务前调用 releasePort()。
export async function allocateSandbox(device) {
    const root = mkdtempSync(join(realpathSync(tmpdir()), 'macaron-'));
    const identity = lstatSync(root, { bigint: true });
    const HOME = join(root, 'home');
    const CODEX_HOME = join(HOME, '.codex');
    const storagePrefix = join(root, 'storage');
    const server = createServer((socket) => socket.destroy());
    let released;
    function releasePort() {
        return (released ??= new Promise((resolve, reject) => {
            if (!server.listening) return resolve();
            server.close((error) => (error ? reject(error) : resolve()));
        }));
    }
    function checkOwner() {
        const current = lstatSync(root, { bigint: true, throwIfNoEntry: false });
        if (
            current &&
            (!current.isDirectory() || current.dev !== identity.dev || current.ino !== identity.ino)
        )
            throw new Error('隔离目录已被替换');
        return current;
    }
    function remove() {
        if (!active.has(remove)) return;
        if (checkOwner()) rmSync(root, { recursive: true });
        active.delete(remove);
        if (!active.size) {
            process.off('exit', cleanupAll);
            for (const signal of signals) process.off(signal, terminate);
        }
    }
    async function cleanup() {
        try {
            await releasePort();
        } finally {
            remove();
        }
    }
    if (!active.size) {
        process.on('exit', cleanupAll);
        for (const signal of signals)
            if (!process.listenerCount(signal)) process.on(signal, terminate);
    }
    active.add(remove);
    try {
        mkdirSync(HOME);
        mkdirSync(CODEX_HOME);
        mkdirSync(storagePrefix);
        server.listen(0, '127.0.0.1');
        await once(server, 'listening');
        server.unref();
        const box = Object.freeze({
            device,
            HOME,
            CODEX_HOME,
            storagePrefix,
            port: server.address().port,
            releasePort,
            cleanup,
        });
        const storage = lstatSync(storagePrefix, { bigint: true });
        owners.set(box, () => {
            if (!active.has(remove) || !checkOwner()) throw new Error('隔离环境不可用');
            const dir = lstatSync(storagePrefix, { bigint: true });
            if (!dir.isDirectory() || dir.dev !== storage.dev || dir.ino !== storage.ino)
                throw new Error('存储目录已被替换');
        });
        return box;
    } catch (error) {
        await cleanup();
        throw error;
    }
}

// 每批独立保存合成来源和中断时的目标状态，不写入 Codex 目录。
export function createSamples(box) {
    const check = owners.get(box);
    if (!check) throw new Error('未知隔离环境');
    check();
    const { storagePrefix } = box;
    const directory = mkdtempSync(join(storagePrefix, 'batch-'));
    const batch = randomUUID();
    const items = ['verified', 'staged', 'pending', 'protected'].map((state) => {
        const id = batch + '-' + state;
        const item = {
            operationId: 'op-' + id,
            logicalThreadId: 'logical-' + id,
            sourceRevision: 'v1',
            targetThreadId: state === 'verified' || state === 'protected' ? 'native-' + id : null,
            selected: state !== 'protected',
            state,
        };
        const path = join(directory, state + '.json');
        writeFileSync(path, JSON.stringify(item), { flag: 'wx' });
        return { path, item };
    });
    return items;
}
