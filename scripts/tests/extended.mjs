// Run from the repository root. Cargo selects the exact binaries for this build.
import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, isAbsolute, join } from 'node:path';

const scratch = mkdtempSync(join(tmpdir(), 'macaron-extended-'));
const env = { ...process.env, CODEX_HOME: scratch };
delete env.ENT_BIN;
const results = new Map();
const prefix = 'offline::restore::';
const linuxOnly = 'readonly_mount_rejects_preview_and_confirmation_before_writes';
const children = new Map([
    ['publication::reopen', ['publication::synthetic_local']],
    [
        prefix + 'encrypted::driver',
        [prefix + 'encrypted::encrypted_restart', prefix + 'encrypted::sealed_default_batch'],
    ],
    [prefix + 's3::driver', [prefix + 's3::s3_restore', prefix + 's3::s3_sealed_batches']],
    [
        'vault::tests::physical_reader',
        [prefix + 's3::proofs::git_remote_proofs', prefix + 's3::proofs::s3_remote_proofs'],
    ],
]);
function run(bin, args, cwd) {
    return spawnSync(bin, args, { env, cwd, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
}
function cargo(args) {
    const r = run('cargo', [...args, '--locked', '--release', '--message-format=json'], 'crates');
    if (r.status !== 0) throw Error(r.error?.message ?? r.stderr + ' Cargo build failed');
    return r.stdout
        .trim()
        .split(/\r?\n/)
        .map((line) => JSON.parse(line))
        .filter((x) => x.executable);
}
function report(name, status, reason, ms = 0) {
    const result = { platform: process.platform, name, status, reason, ms };
    results.set(name, result);
    console.log(JSON.stringify(result));
    if (status === 'failed' || status === 'blocked') process.exitCode = 1;
}
function available(key) {
    const path = env[key];
    return path && isAbsolute(path) && statSync(path, { throwIfNoEntry: false })?.isFile();
}
function execute(name, artifact) {
    const target = artifact.target.name;
    if (target === 'credential_handoff' && process.platform !== 'darwin')
        return report(name, 'n/a', 'Chromium UI 仅在 macOS 验证');
    const needs = [];
    if (target === 'credential_handoff') needs.push('MACARON_HEADLESS_SHELL');
    else if (
        !['macaron_core', 'parent'].includes(target) &&
        name !== linuxOnly &&
        name !== 'publication::reopen'
    )
        needs.push('LA03_CODEX');
    if (/(^s3::|::s3_|^s3_handoff)/.test(name)) needs.push('MACARON_RUSTFS');
    const missing = needs.filter((k) => !available(k));
    if (missing.length) return report(name, 'blocked', '缺少可用的绝对路径 ' + missing.join(', '));
    const start = Date.now();
    const ts = name === 'owned_service';
    const actual = name === 'publication::reopen' ? 'publication::synthetic_local' : name;
    const args = ['--exact', actual, ...(actual === name ? ['--ignored'] : [])];
    const title = 'host termination releases only its own service after write';
    const r = ts
        ? run(
              process.execPath,
              [
                  '--experimental-strip-types',
                  '--test',
                  '--test-reporter=tap',
                  '--test-name-pattern=' + title,
                  'packages/macaron-app/tests/lifecycle.test.ts',
              ],
              '.',
          )
        : run(artifact.executable, args, dirname(artifact.manifest_path));
    const lines = (r.stdout ?? '').split(/\r?\n/);
    const passed =
        r.status === 0 &&
        (ts
            ? lines.some((l) => /^ok \d+ - /.test(l) && l.endsWith(title))
            : lines.includes('test ' + actual + ' ... ok'));
    const location = lines.join('\n').match(/panicked at ([\w./\\-]+:\d+:\d+)/)?.[1];
    const reason = passed
        ? ts
            ? title
            : actual
        : (r.error?.code ?? location ?? r.signal ?? 'exit=' + r.status + '，未确认目标通过');
    report(
        name,
        passed ? 'passed' : r.error || r.status === 0 ? 'blocked' : 'failed',
        reason,
        Date.now() - start,
    );
}
try {
    const cli = cargo(['build', '-p', 'macaron-cli', '--bin', 'macaron']).find(
        (a) => a.target.name === 'macaron',
    );
    env.LA12_CLI = cli.executable;
    const cases = new Map();
    for (const artifact of cargo(['test', '--workspace', '--no-run'])) {
        if (!artifact.profile.test) continue;
        const list = run(
            artifact.executable,
            ['--ignored', '--list'],
            dirname(artifact.manifest_path),
        );
        if (list.status !== 0) throw Error('无法枚举 ' + artifact.target.name);
        for (const line of list.stdout.split(/\r?\n/)) {
            if (!line.endsWith(': test')) continue;
            const name = line.slice(0, -6);
            if (cases.has(name)) throw Error('重复测试名 ' + name);
            cases.set(name, artifact);
        }
    }
    env.MACARON_REL02_READER = cases.get('vault::tests::physical_reader').executable;
    env.K10_SERVER = cases.get('owned_service').executable;
    const requested = new Set(process.argv.slice(2));
    const selected = (name) => !requested.size || requested.has(name);
    const all = new Set([...cases.keys(), linuxOnly]);
    if (all.size < 72 || cases.has(linuxOnly) !== (process.platform === 'linux'))
        throw Error('专项用例发现不完整');
    for (const name of requested) {
        if (!all.has(name)) throw Error('未知专项用例 ' + name);
        if (children.has(name) && name !== 'publication::reopen')
            throw Error('请指定父用例 ' + children.get(name).join(' 或 '));
    }
    if (process.platform !== 'linux' && selected(linuxOnly))
        report(linuxOnly, 'n/a', 'Linux 专用 bwrap 只读挂载命名空间');
    const names = [...cases.keys()].sort();
    for (const name of names) {
        if (!selected(name) || (children.has(name) && name !== 'publication::reopen')) continue;
        execute(name, cases.get(name));
    }
    for (const [child, parents] of children) {
        if (!cases.has(child) || results.has(child) || !parents.some(selected)) continue;
        const parent = parents.find((p) => results.get(p)?.status === 'passed');
        report(
            child,
            parent ? 'passed' : 'blocked',
            parent ?? '父用例未通过，无法核实子进程 ' + parents.join(', '),
        );
    }
    if ([...all].some((name) => selected(name) && !results.has(name)))
        throw Error('专项用例发现不完整');
} finally {
    rmSync(scratch, { recursive: true, force: true });
}
