/// <reference types="node" />
import { spawn, type ChildProcess } from 'node:child_process';
import { once } from 'node:events';
import { setTimeout as delay } from 'node:timers/promises';

interface WindowHandle {
    once(event: 'closed', listener: () => void): unknown;
    isDestroyed(): boolean;
}

interface Options {
    executable: string;
    env?: NodeJS.ProcessEnv;
    args?: readonly string[];
    // Resolve only after the private endpoint has authenticated this instance.
    ready(child: ChildProcess, signal: AbortSignal): Promise<void>;
    disconnect(): void;
    quit(): void;
    report(error: unknown): void;
    startupMs?: number;
}

export function createLifecycle(options: Options) {
    const windows = new Set<WindowHandle>();
    const active = new Set<Promise<unknown>>();
    const interrupted = new Set<(error: Error) => void>();
    const controller = new AbortController();
    let child: ChildProcess | undefined;
    let exited: Promise<void> | undefined;
    let started: Promise<void> | undefined;
    let stopping: Promise<void> | undefined;
    let terminating = false;
    let finished = false;

    async function launch() {
        const server = spawn(options.executable, options.args ?? [], {
            stdio: ['pipe', 'ignore', 'ignore'],
            windowsHide: true,
            // Keep the stdin pipe and process handle, but avoid the Windows kill-on-close job.
            // On host death the service must drain active writes before exiting.
            detached: process.platform === 'win32',
            env: { ...(options.env ?? process.env), MACARON_APP_PARENT: 'stdin' },
        });
        child = server;
        const spawned = once(server, 'spawn');
        server.on('error', (error) => {
            if (server.pid && !terminating) fail(error);
        });
        exited = new Promise<void>((resolve) => {
            server.once('exit', (code, signal) => {
                resolve();
                if (!terminating) {
                    const error = new Error(
                        `Sync App Server exited: ${code ?? signal}; result unknown, do not retry`,
                    );
                    for (const reject of interrupted) reject(error);
                    if (stopping) options.report(error);
                    else fail(error);
                }
            });
        });
        await spawned;
        const signal = AbortSignal.any([
            controller.signal,
            AbortSignal.timeout(options.startupMs ?? 15000),
        ]);
        signal.throwIfAborted();
        await Promise.race([
            new Promise<never>((_, reject) =>
                signal.addEventListener('abort', () => reject(signal.reason), { once: true }),
            ),
            options.ready(server, signal),
        ]);
    }

    function fail(error: unknown) {
        if (stopping) return;
        void close().catch(options.report);
        options.report(error);
    }

    async function drain() {
        controller.abort();
        await Promise.allSettled([...active]);
        try {
            await options.disconnect();
        } catch (error) {
            options.report(error);
        }
        terminating = true;
        if (child?.pid && exited && child.exitCode === null && child.signalCode === null) {
            child.stdin?.end();
            const timer = new AbortController();
            try {
                await Promise.race([exited, delay(2000, undefined, { signal: timer.signal })]);
            } finally {
                timer.abort();
            }
            if (child.exitCode === null && child.signalCode === null) {
                if (!child.kill('SIGKILL') && child.exitCode === null && child.signalCode === null)
                    throw new Error('Cannot stop owned Sync App Server');
                await exited;
            }
        }
        finished = true;
        options.quit();
    }

    function close() {
        return (stopping ??= Promise.resolve().then(drain));
    }

    function track(window: WindowHandle) {
        if (stopping || window.isDestroyed()) throw new Error('Window unavailable');
        if (!windows.has(window)) {
            windows.add(window);
            window.once('closed', () => {
                if (windows.delete(window) && windows.size === 0)
                    void close().catch(options.report);
            });
        }
        return (started ??= launch().catch((error) => {
            fail(error);
            throw error;
        }));
    }

    // Every bridge operation must settle only after completion or confirmed safe cancellation.
    function request<T>(operation: () => Promise<T>): Promise<T> {
        if (!started || stopping) return Promise.reject(new Error('App unavailable'));
        const task = started.then(() => {
            if (stopping) throw new Error('App closing');
            return new Promise<T>((resolve, reject) => {
                interrupted.add(reject);
                task.then(
                    () => interrupted.delete(reject),
                    () => interrupted.delete(reject),
                );
                operation().then(resolve, reject);
            });
        });
        active.add(task);
        const release = () => active.delete(task);
        task.then(release, release);
        return task;
    }

    return { track, request, close, canQuit: () => finished };
}
