import { execFileSync } from 'node:child_process';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../../../', import.meta.url));
function run(cmd, args, cwd = root) {
    return execFileSync(cmd, args, { cwd, encoding: 'utf8', maxBuffer: 32 * 1024 * 1024 }).trim();
}
const git = (...args) => run('git', args);
const head = git('rev-parse', 'HEAD');
const [base] = process.argv.slice(2);
if (process.argv.length > 3 || (base !== undefined && !/^[a-f0-9]{40}$/.test(base))) {
    throw new Error('可选参数必须为完整基线 SHA');
}
if (base) git('merge-base', '--is-ancestor', base, head);

function dependencies() {
    const { packages } = JSON.parse(
        run(
            'cargo',
            ['metadata', '--offline', '--locked', '--no-deps', '--format-version', '1'],
            resolve(root, 'crates'),
        ),
    );
    const local = new Map(packages.map((p) => [resolve(dirname(p.manifest_path)), p.name]));
    const edges = [];
    const graph = new Map(packages.map((p) => [p.name, new Set()]));
    for (const p of packages) {
        for (const d of p.dependencies) {
            const to = d.path && local.get(resolve(d.path));
            if (!to) continue;
            const kind = d.kind ?? 'normal';
            edges.push({
                from: p.name,
                to,
                kind,
                target: d.target,
                alias: d.rename,
                optional: d.optional,
            });
            if (kind === 'normal') graph.get(p.name).add(to);
        }
    }
    const active = new Set(),
        done = new Set(),
        cycles = [];
    function visit(name) {
        if (active.has(name)) {
            const chain = [...active];
            cycles.push([...chain.slice(chain.indexOf(name)), name]);
            return;
        }
        if (done.has(name)) return;
        active.add(name);
        for (const next of graph.get(name)) visit(next);
        active.delete(name);
        done.add(name);
    }
    for (const name of graph.keys()) visit(name);
    return { members: [...graph.keys()], edges, cycles };
}

function history() {
    const range = base ? base + '..' + head : head;
    const raw = git(
        'log',
        '--no-merges',
        '--no-renames',
        '--no-ext-diff',
        '--format=%x00%H',
        '--name-only',
        '-z',
        ...(base ? [] : ['-n', '200']),
        range,
        '--',
    );
    const commits = raw.split(/\0(?=[0-9a-f]{40}\0)/).filter(Boolean);
    const counts = new Map(),
        pairs = new Map();
    let large = 0,
        sampled = 0;
    for (const commit of commits) {
        const [sha, ...names] = commit.split('\0');
        const files = names
            .map((n) => n.replace(/^\n/, ''))
            .filter(
                (n) =>
                    /^(crates|packages)\/[^/]+\/src\/.+\.(?:rs|[cm]?[jt]sx?|vue)$/.test(n) &&
                    !/(?:\/tests?\/|\/tests?\.rs$|_tests\.rs$|\.(test|spec)\.)/.test(n),
            )
            .sort();
        if (files.length > 30) {
            large++;
            continue;
        }
        if (!files.length) continue;
        sampled++;
        for (const [i, a] of files.entries()) {
            counts.set(a, (counts.get(a) ?? 0) + 1);
            for (const b of files.slice(i + 1)) {
                if (a.split('/')[1] === b.split('/')[1] && a.split('/')[0] === b.split('/')[0])
                    continue;
                const key = JSON.stringify([a, b]);
                if (!pairs.has(key)) pairs.set(key, { files: [a, b], together: 0, examples: [] });
                const pair = pairs.get(key);
                pair.together++;
                if (pair.examples.length < 2) pair.examples.push(sha);
            }
        }
    }
    const coupling = [...pairs.values()]
        .filter((p) => p.together >= 3)
        .sort((a, b) => b.together - a.together)
        .slice(0, 10)
        .map((p) => ({ ...p, totals: p.files.map((f) => counts.get(f)) }));
    return {
        range,
        limit: base ? null : 200,
        shallow: git('rev-parse', '--is-shallow-repository') === 'true',
        commits: commits.length,
        sampled,
        large,
        hotspots: [...counts].sort((a, b) => b[1] - a[1]).slice(0, 10),
        coupling,
    };
}

const report = { head, errors: [] };
for (const collect of [dependencies, history]) {
    try {
        report[collect.name] = collect();
    } catch {
        report.errors.push(collect.name);
        process.exitCode = 1;
    }
}
if (git('rev-parse', 'HEAD') !== head) {
    report.errors.push('HEAD changed');
    process.exitCode = 1;
}
console.log(JSON.stringify(report, null, 2));
