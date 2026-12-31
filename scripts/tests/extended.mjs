// Run from the repository root. Cargo selects the exact binaries for this build.
import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, isAbsolute, join } from 'node:path';

const args = process.argv.slice(2);
const searchBoundary = 'access::search_crosses_100_once_per_page_and_rechecks_grant';
const listOnly = args.includes('--list');
const requested = new Set();
let backend;
for (let i = 0; i < args.length; i++) {
    const arg = args[i];
    if (arg === '--list') continue;
    if (arg === '--backend' || arg.startsWith('--backend=')) {
        if (backend) throw Error('只能指定一个后端');
        backend = arg === '--backend' ? args[++i] : arg.slice('--backend='.length);
        if (!['local', 'git', 's3', 'all'].includes(backend))
            throw Error('用法: --backend local|git|s3|all');
    } else requested.add(arg);
}
const scratch = mkdtempSync(join(tmpdir(), 'macaron-extended-'));
const env = { ...process.env, CODEX_HOME: scratch };
delete env.ENT_BIN;
const results = new Map();

const linuxOnly = 'readonly_mount_rejects_preview_and_confirmation_before_writes';
const children = new Map([
    ['publication::reopen', ['publication::synthetic_local']],
    ['s3::driver', ['s3::s3_restore', 's3::s3_batch_replay', 's3::proofs::s3_remote_proofs']],
    [
        'wire_tests::physical_reader',
        ['s3::proofs::git_remote_proofs', 's3::proofs::s3_remote_proofs'],
    ],
]);
// Classify by storage behavior: several Git cases share the s3 Rust module.
const gitCases = new Set([
    'chromium',
    'git_anonymous_probe',
    'unattended',
    'media::git_media_project',
    's3::git_batch_replay',
    's3::proofs::git_remote_proofs',
]);
const browserCases = new Set(['chromium', 's3_handoff']);
function group(name) {
    name = name.replace(/^storage::/, '');
    if (gitCases.has(name) || name.startsWith('git::')) return 'git';
    if (name === 's3_handoff' || name.startsWith('s3::')) return 's3';
    return 'local';
}
function run(bin, args, cwd) {
    return spawnSync(bin, args, { env, cwd, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
}
function cargo(args, profile = ['--release']) {
    const r = run('cargo', [...args, '--locked', ...profile, '--message-format=json'], 'crates');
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
    if (listOnly) return report(name, 'listed', group(name));
    const target = artifact.target.name;
    if (browserCases.has(name) && process.platform !== 'darwin')
        return report(name, 'n/a', 'Chromium UI 仅在 macOS 验证');
    const needs = [];
    if (browserCases.has(name)) needs.push('MACARON_HEADLESS_SHELL');
    else if (
        ![
            'macaron_core',
            'macaron_runtime',
            'macaron_adapters',
            'parent',
            'credential_handoff',
        ].includes(target) &&
        name !== 'git::setup_rechecks_before_writing' &&
        name !== searchBoundary &&
        name !== linuxOnly &&
        name !== 'publication::reopen'
    )
        needs.push('LA03_CODEX');
    if (group(name) === 's3' && name !== 'storage::s3::tests::namespace')
        needs.push('MACARON_RUSTFS');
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
                  'packages/macaron-desktop/tests/lifecycle.test.ts',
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
function runExtended() {
    // The local Rust gate has already built this debug target. Keep exact-result checks.
    if (args.length === 1 && args[0] === '--precommit') {
        const target = cargo(
            ['test', '-p', 'macaron-runtime', '--test', 'backup', '--no-run'],
            [],
        ).find((a) => a.profile.test && a.target.name === 'backup');
        if (!target) throw Error('未找到 Runtime backup 测试程序');
        return execute(searchBoundary, target);
    }
    const cli = cargo(['build', '-p', 'macaron', '--bin', 'macaron']).find(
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
    env.MACARON_REL02_READER = cases.get('wire_tests::physical_reader').executable;
    env.K10_SERVER = cases.get('owned_service').executable;
    const scope = backend ?? (requested.size ? 'all' : 'local');
    const inScope = (name) => scope === 'all' || group(name) === scope;
    const direct = (name) => inScope(name) && (!requested.size || requested.has(name));
    const selected = (name) =>
        children.has(name) && name !== 'publication::reopen'
            ? children.get(name).some(direct)
            : direct(name);
    const all = new Set([...cases.keys(), linuxOnly]);
    if (all.size < 82 || cases.has(linuxOnly) !== (process.platform === 'linux'))
        throw Error('专项用例发现不完整');
    for (const name of requested) {
        if (!all.has(name)) throw Error('未知专项用例 ' + name);
        if (children.has(name) && name !== 'publication::reopen')
            throw Error('请指定父用例 ' + children.get(name).join(' 或 '));
        if (!inScope(name)) throw Error('用例不属于指定后端 ' + name);
    }
    if (![...all].some(selected)) throw Error('所选范围没有用例');
    if (process.platform !== 'linux' && selected(linuxOnly))
        report(linuxOnly, 'n/a', 'Linux 专用 bwrap 只读挂载命名空间');
    const names = [...cases.keys()].sort();
    for (const name of names) {
        if (!selected(name) || (children.has(name) && name !== 'publication::reopen')) continue;
        execute(name, cases.get(name));
    }
    for (const [child, parents] of children) {
        if (results.has(child) || !parents.some(direct)) continue;
        if (!cases.has(child)) throw Error('未找到子进程 ' + child);
        if (listOnly) {
            report(child, 'listed', parents.filter(direct).join(', '));
            continue;
        }
        const parent = parents.find((p) => results.get(p)?.status === 'passed');
        report(
            child,
            parent ? 'passed' : 'blocked',
            parent ?? '父用例未通过，无法核实子进程 ' + parents.join(', '),
        );
    }
    if ([...all].some((name) => selected(name) && !results.has(name)))
        throw Error('专项用例发现不完整');
}
try {
    runExtended();
} finally {
    rmSync(scratch, { recursive: true, force: true });
}
