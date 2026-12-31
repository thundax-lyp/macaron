import { readFileSync, appendFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { checkCommits, checkPR, git } from './policy.mjs';

// Include runtime consumers as well as Cargo dependencies. Unknown paths fail open to full coverage.
const consumers = {
    'crates/macaron-core': [
        'crates/macaron-runtime',
        'crates/macaron-adapters',
        'crates/macaron-app-server',
    ],
    'crates/macaron-runtime': ['crates/macaron-app-server', 'crates/macaron'],
    'crates/macaron-adapters': [
        'crates/macaron',
        'crates/macaron-runtime',
        'crates/macaron-app-server',
    ],
    'crates/macaron-cli': ['crates/macaron'],
    'crates/macaron-app-server': [
        'crates/macaron-cli',
        'crates/macaron-web-server',
        'packages/macaron-desktop',
    ],
    'crates/macaron-web-server': ['crates/macaron', 'packages/macaron-web'],
    'crates/macaron': ['packages/macaron'],
};
const packages = ['macaron', 'macaron-desktop', 'macaron-web'];

export function select(paths) {
    const affected = new Set();
    function include(name) {
        if (affected.has(name)) return;
        affected.add(name);
        for (const consumer of consumers[name] ?? []) include(consumer);
    }
    const full = { rust: 'all', ts: 'all' };
    if (!paths.length) return full;
    for (const p of paths) {
        if (
            /^docs\/.*\.md$/.test(p) ||
            /^\.agents\/skills\/[^/]+\/(?:(?:references\/)?[^/]+\.md|agents\/openai\.yaml)$/.test(
                p,
            ) ||
            ['README.md', 'AGENTS.md', '.github/pull_request_template.md'].includes(p)
        )
            continue;
        const [root, name, file] = p.split('/');
        const key = root + '/' + name;
        if (root === 'crates' && file && Object.hasOwn(consumers, key) && file !== 'Cargo.toml')
            include(key);
        else if (root === 'packages' && file && packages.includes(name) && file !== 'package.json')
            include(key);
        else return full;
    }
    return {
        rust:
            Object.keys(consumers)
                .filter((name) => affected.has(name))
                .map((name) => name.slice('crates/'.length))
                .join(' ') || 'none',
        ts: packages.filter((name) => affected.has('packages/' + name)).join(' ') || 'none',
    };
}

export function inspect(event, cwd) {
    const pr = event.pull_request;
    if (pr) checkPR(pr);
    const base = pr ? pr.base.sha : event.before;
    const head = pr ? pr.head.sha : event.after;
    if (![base, head].every((s) => /^[a-f0-9]{40}$/.test(s)))
        throw Error('缺少有效的 Git 事件 SHA');
    const firstPush = !pr && /^0+$/.test(base);
    checkCommits(firstPush ? head : base + '..' + head, cwd);
    // PR 工程检查针对 GitHub 的合并结果，标题检查只覆盖来源分支提交。
    if (firstPush) return select([]);
    const files = git(
        ['diff', '--no-renames', '--name-only', '-z', base, pr ? 'HEAD' : head, '--'],
        cwd,
    );
    return select(files.split('\0').filter(Boolean));
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
    const scope =
        process.env.GITHUB_EVENT_NAME === 'workflow_dispatch'
            ? select([])
            : inspect(JSON.parse(readFileSync(process.env.GITHUB_EVENT_PATH, 'utf8')));
    console.log('本轮检查范围', scope);
    for (const [k, v] of Object.entries(scope))
        appendFileSync(process.env.GITHUB_OUTPUT, k + '=' + v + '\n');
}
