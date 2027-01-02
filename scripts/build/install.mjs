import { spawnSync } from 'node:child_process';
import { chmodSync, copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const repo = resolve(import.meta.dirname, '../..');
const source = join(repo, 'packages/macaron');
const read = (path) => JSON.parse(readFileSync(join(repo, path), 'utf8'));
const bundle = read('deploy/plugin/bundle.json');
const native = read(bundle.nativeArtifact);
const pkg = read('packages/macaron/package.json');

function run(command, args, cwd) {
    const result = spawnSync(command, args, { cwd, stdio: 'inherit' });
    if (result.error || result.status !== 0) throw new Error(command + ' build failed');
}

// Stage into a new directory only. No global install or registry access.
export async function buildLocal(output) {
    const crates = dirname(join(repo, native.manifestPath));
    run('pnpm', ['--dir', source, 'run', 'build'], repo);
    run(
        'cargo',
        [
            'build',
            '--offline',
            '--package',
            native.package,
            '--profile',
            native.profile,
            ...(native.locked ? ['--locked'] : []),
        ],
        crates,
    );
    const { nativePath, probe } = await import('../../packages/macaron/dist/launcher.js');
    const binary = native.binary + (process.platform === 'win32' ? '.exe' : '');
    const target = resolve(
        crates,
        process.env.CARGO_TARGET_DIR || 'target',
        native.profile,
        binary,
    );
    if (!probe(target, bundle.cliSchemaVersions, pkg.version))
        throw new Error('Incompatible local build');
    mkdirSync(output);
    const standalone = join(output, binary);
    const npm = join(output, 'package');
    const embedded = nativePath(npm, pkg.version);
    mkdirSync(dirname(embedded), { recursive: true });
    mkdirSync(join(npm, 'dist'));
    // pnpm pack normalizes permissions for files outside bin.
    const executableFiles = [relative(npm, embedded).split(sep).join('/')];
    writeFileSync(
        join(npm, 'package.json'),
        JSON.stringify({ ...pkg, publishConfig: { ...pkg.publishConfig, executableFiles } }),
    );
    for (const file of [pkg.bin.macaron, 'dist/launcher.js']) {
        copyFileSync(join(source, file), join(npm, file));
    }
    const bin = join(npm, pkg.bin.macaron);
    chmodSync(bin, 0o755);
    copyFileSync(target, standalone);
    copyFileSync(target, embedded);
    const archive = join(resolve(output), pkg.name + '-' + pkg.version + '.tgz');
    run('pnpm', ['pack', '--pack-destination', resolve(output)], resolve(npm));
    return { standalone, npm, bin, embedded, archive };
}

// The host supplies discovery, approval and transport. Never trust an install
// receipt as proof that the command visible to the host actually changed.
export async function ensureCli(host) {
    if (host.executionAllowed === false)
        throw new Error('Execution prohibited. Check host permissions.');
    const { probe } = await import('../../packages/macaron/dist/launcher.js');
    function discover() {
        const command = host.locate();
        return command && probe(command, bundle.cliSchemaVersions, undefined, host.env)
            ? command
            : undefined;
    }
    const existing = discover();
    if (existing) return existing;
    const npm = spawnSync('npm', ['--version'], {
        env: host.env,
        timeout: 5000,
        killSignal: 'SIGKILL',
        encoding: 'utf8',
    });
    const useNpm = !npm.error && npm.status === 0 && /^\d+\.\d+\.\d+/.test(npm.stdout);
    const plan = Object.freeze(
        useNpm
            ? { channel: 'npm', package: pkg.name, version: pkg.version }
            : {
                  channel: 'GitHub Releases',
                  binary: native.binary,
                  version: pkg.version,
                  platform: process.platform,
                  arch: process.arch,
              },
    );
    if ((await host.authorize(plan)) !== true) {
        throw new Error('Installation declined. Approve a compatible CLI before continuing.');
    }
    try {
        if ((await host.install(plan, host.env)) !== true) throw new Error();
    } catch {
        throw new Error('Installation failed. Check the selected source and retry.');
    }
    const installed = discover();
    if (!installed) throw new Error('CLI recheck failed. Check the host command and protocol.');
    return installed;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
    if (!process.argv[2]) throw new Error('Usage: node scripts/build/install.mjs NEW_DIRECTORY');
    console.log(await buildLocal(resolve(process.argv[2])));
}
