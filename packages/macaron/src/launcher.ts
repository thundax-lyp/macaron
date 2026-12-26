import { spawn, spawnSync } from 'node:child_process';
import { join } from 'node:path';
import process from 'node:process';

export function nativePath(
    root: string,
    version: string,
    platform: string = process.platform,
    arch: string = process.arch,
) {
    if (
        !/^[\w.+-]+$/.test(version) ||
        !/^\d+\.\d+\.\d+/.test(version) ||
        !/^[a-z0-9]+$/.test(platform) ||
        !/^[a-z0-9]+$/.test(arch)
    ) {
        throw new Error('Invalid platform or package version');
    }
    return join(
        root,
        'native',
        version,
        platform + '-' + arch,
        platform === 'win32' ? 'macaron.exe' : 'macaron',
    );
}

export function probe(
    command: string,
    schemas: readonly number[],
    expectedVersion?: string,
    env: NodeJS.ProcessEnv = process.env,
) {
    const result = spawnSync(command, ['--version', '--json'], {
        env,
        encoding: 'utf8',
        windowsHide: true,
        timeout: 5000,
        killSignal: 'SIGKILL',
        maxBuffer: 65536,
    });
    if (result.error || result.status !== 0 || !result.stdout) return false;
    try {
        const reply = JSON.parse(result.stdout);
        const version = reply?.data?.version;
        return (
            reply?.success === true &&
            schemas.includes(reply.schemaVersion) &&
            typeof version === 'string' &&
            /^\d+\.\d+\.\d+(?:[-+][\w.+-]+)?$/.test(version) &&
            (expectedVersion === undefined || version === expectedVersion)
        );
    } catch {
        return false;
    }
}

export async function launch(root: string, version: string, args: string[]) {
    const file = nativePath(root, version);
    if (!probe(file, [1], version)) {
        throw new Error(
            'Missing or incompatible native macaron ' +
                version +
                '. Reinstall the matching platform package.',
        );
    }
    return new Promise<number>((resolve, reject) => {
        const child = spawn(file, args, { stdio: 'inherit', windowsHide: true });
        const handlers = (['SIGINT', 'SIGTERM', 'SIGHUP'] as const).map((signal) => {
            const forward = () => child.kill(signal);
            process.on(signal, forward);
            return () => process.off(signal, forward);
        });
        const cleanup = () => handlers.forEach((remove) => remove());
        child.once('error', (error) => {
            cleanup();
            reject(error);
        });
        child.once('exit', (code, signal) => {
            cleanup();
            if (signal) process.kill(process.pid, signal);
            resolve(code ?? 1);
        });
    });
}
