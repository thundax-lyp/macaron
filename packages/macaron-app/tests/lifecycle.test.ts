import { createInterface } from 'node:readline';
import assert from 'node:assert/strict';
import { spawn, type ChildProcess } from 'node:child_process';
import { EventEmitter, once } from 'node:events';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test, { type TestContext } from 'node:test';
import { registerLifecycle } from '../src/index.ts';
import { createLifecycle } from '../src/lifecycle.ts';

class Window extends EventEmitter {
    isDestroyed() {
        return false;
    }
}
function gone(child: ChildProcess) {
    assert.throws(() => process.kill(child.pid!, 0), { code: 'ESRCH' });
}
function fixture(
    t: TestContext,
    executable = process.execPath,
    rejectReady = false,
    sharedHome?: string,
) {
    const home = sharedHome ?? mkdtempSync(join(tmpdir(), 'k10-app-'));
    if (!sharedHome) t.after(() => rmSync(home, { recursive: true, force: true }));
    const app = new EventEmitter();
    const events: string[] = [];
    const errors: unknown[] = [];
    const children: ChildProcess[] = [];
    const report = (error: unknown) => errors.push(error);
    const life = createLifecycle({
        executable,
        env: { CODEX_HOME: home },
        args: ['-e', 'process.stdin.resume()'],
        async ready(child) {
            children.push(child);
            if (rejectReady) throw new Error('Handshake failed');
        },
        disconnect: () => events.push('disconnect'),
        quit() {
            app.emit('before-quit', { preventDefault: () => events.push('blocked') });
            children.forEach(gone);
            events.push('quit');
        },
        report,
    });
    registerLifecycle(app, life, report);
    t.after(async () => {
        for (const child of children) {
            if (child.exitCode === null && child.signalCode === null) {
                const exit = once(child, 'exit');
                child.kill('SIGKILL');
                await exit;
            }
        }
    });
    return { app, life, events, errors, children };
}

async function independentWeb(t: TestContext) {
    const home = mkdtempSync(join(tmpdir(), 'k10-'));
    const plan = join(home, 'automation.json');
    writeFileSync(plan, '{"enabled":true}');
    const web = spawn(
        process.execPath,
        [
            '-e',
            `
        const server = require('node:http').createServer((_, res) => res.end('live'));
        server.listen(0, '127.0.0.1', () => console.log(server.address().port));
    `,
        ],
        { env: { CODEX_HOME: home } },
    );
    t.after(async () => {
        if (web.exitCode === null && web.signalCode === null) {
            const exit = once(web, 'exit');
            web.kill('SIGKILL');
            await exit;
        }
        rmSync(home, { recursive: true, force: true });
    });
    const [port] = await once(web.stdout, 'data');
    return {
        home,
        probe: async () => {
            const response = await fetch('http://127.0.0.1:' + Number(port));
            assert.equal(await response.text(), 'live');
            assert.equal(readFileSync(plan, 'utf8'), '{"enabled":true}');
        },
    };
}

for (const writing of [false, true]) {
    test(`last window closes, writing=${writing}`, { timeout: 10000 }, async (t) => {
        const { home, probe } = await independentWeb(t);
        await probe();
        const { app, life, events, errors, children } = fixture(t, process.execPath, false, home);
        const first = new Window();
        const last = new Window();
        assert.equal(children.length, 0);
        await Promise.all([life.track(first), life.track(last), life.track(last)]);
        assert.equal(children.length, 1);
        first.emit('closed');
        assert.equal(await life.request(async () => 1), 1);
        const gate = Promise.withResolvers<void>();
        const pending = writing
            ? life.request(async () => {
                  await gate.promise;
                  events.push('written');
              })
            : undefined;
        await Promise.resolve();
        last.emit('closed');
        const denied = life.request(async () => events.push('unexpected'));
        app.emit('window-all-closed');
        app.emit('before-quit', { preventDefault: () => events.push('blocked') });
        try {
            await assert.rejects(denied, /unavailable/);
            assert.throws(() => life.track(new Window()), /unavailable/);
            if (writing) {
                process.kill(children[0].pid!, 0);
                assert.deepEqual(events, ['blocked']);
            }
        } finally {
            gate.resolve();
        }
        await pending;
        assert.equal(life.close(), life.close());
        await life.close();
        gone(children[0]);
        assert.deepEqual(events, [
            'blocked',
            ...(writing ? ['written'] : []),
            'disconnect',
            'quit',
        ]);
        assert.deepEqual(errors, []);
        await probe();
    });
}
test('missing binary fails closed', async (t) => {
    const { life, events, errors } = fixture(t, join(tmpdir(), 'missing-k10', 'server'));
    await assert.rejects(life.track(new Window()), { code: 'ENOENT' });
    await life.close();
    assert.equal(errors.length, 1);
    assert.deepEqual(events, ['disconnect', 'quit']);
});
test('failed handshake reaps spawned process', async (t) => {
    const { life, children, errors } = fixture(t, process.execPath, true);
    await assert.rejects(life.track(new Window()), /Handshake failed/);
    await life.close();
    gone(children[0]);
    assert.equal(errors.length, 1);
});
for (const closing of [false, true]) {
    test(`unexpected exit interrupts pending write, closing=${closing}`, async (t) => {
        const { life, children, errors, events } = fixture(t);
        const window = new Window();
        await life.track(window);
        let calls = 0;
        const pending = life.request(async () => {
            calls++;
            return new Promise<void>(() => {});
        });
        await Promise.resolve();
        if (closing) window.emit('closed');
        children[0].kill();
        await assert.rejects(pending, /result unknown, do not retry/);
        await assert.rejects(
            life.request(async () => 1),
            /unavailable/,
        );
        await life.close();
        assert.equal(calls, 1);
        assert.deepEqual(events, ['disconnect', 'quit']);
        assert.equal(errors.length, 1);
    });
}

test(
    'host termination releases only its own service after write',
    { timeout: 10000 },
    async (t) => {
        const { home, probe } = await independentWeb(t);
        const service = `
        const fs = require('node:fs');
        setTimeout(()=>process.exit(1),8000).unref();
        if (process.env.MACARON_APP_PARENT !== 'stdin') process.exit(1);
        fs.writeFileSync('ready', String(process.pid));
        process.stdin.resume().on('end', () => fs.writeFileSync('completed', 'done'));
    `;
        const host = spawn(
            process.execPath,
            [
                '--experimental-strip-types',
                '--input-type=module',
                '-e',
                `
        import {createLifecycle} from ${JSON.stringify(new URL('../src/lifecycle.ts', import.meta.url).href)};
        import {EventEmitter} from 'node:events';
        const life = createLifecycle({
            executable: process.env.SERVER || process.execPath,
            args: process.env.SERVER ? ['--ignored','--exact','owned_service'] : ['-e',${JSON.stringify(service)}],
            async ready(child){console.log(child.pid)}, disconnect(){},quit(){},report(){process.exit(1)}
        });
        await life.track(Object.assign(new EventEmitter(),{isDestroyed:()=>false}));
    `,
            ],
            {
                cwd: home,
                env: { CODEX_HOME: home, K10_SERVICE_HOME: home, SERVER: process.env.K10_SERVER },
            },
        );
        t.after(() => {
            host.kill();
        });
        const [data] = await once(createInterface({ input: host.stdout }), 'line', {
            signal: AbortSignal.timeout(5000),
        });
        const pid = Number(data);
        assert.ok(Number.isSafeInteger(pid) && pid > 1);
        const waitFor = async (check: () => void) => {
            for (let i = 0; i < 200; i++) {
                try {
                    return check();
                } catch {
                    await new Promise((r) => setTimeout(r, 20));
                }
            }
            check();
        };
        await waitFor(() => assert.equal(readFileSync(join(home, 'ready'), 'utf8'), String(pid)));
        const exit = once(host, 'exit');
        host.kill('SIGKILL');
        await exit;
        await waitFor(() => {
            try {
                process.kill(pid, 0);
            } catch (error) {
                assert.equal((error as NodeJS.ErrnoException).code, 'ESRCH');
                return;
            }
            // Container PID 1 may leave a terminated orphan awaiting reaping.
            assert.equal(process.platform, 'linux');
            assert.ok(isZombie(readFileSync(`/proc/${pid}/stat`, 'utf8')));
        });
        assert.equal(readFileSync(join(home, 'completed'), 'utf8'), 'done');
        await probe();
    },
);

function isZombie(stat: string) {
    // comm may itself contain spaces and closing parentheses.
    const end = stat.lastIndexOf(')');
    return end > 0 && stat.slice(end + 1).startsWith(' Z ');
}

test('Linux orphan state distinguishes exited from sleeping or running', () => {
    assert.equal(isZombie('123 (service) Z 1 0'), true);
    assert.equal(isZombie('123 (service) S 1 0'), false);
    assert.equal(isZombie('123 (fake) Z name) R 1 0'), false);
});
