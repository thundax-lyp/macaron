import { readFileSync, appendFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { checkCommits, checkPR, git } from './policy.mjs';

export function select(paths) {
    let rust = false,
        ts = false;
    for (const p of paths) {
        if (
            /^docs\/.*\.md$/.test(p) ||
            /^\.agents\/skills\/[^/]+\/(?:(?:references\/)?[^/]+\.md|agents\/openai\.yaml)$/.test(
                p,
            ) ||
            ['README.md', 'AGENTS.md', '.github/pull_request_template.md'].includes(p)
        )
            continue;
        if (p.startsWith('crates/')) rust = true;
        else if (p.startsWith('packages/')) ts = true;
        else return { rust: true, ts: true };
    }
    return paths.length ? { rust, ts } : { rust: true, ts: true };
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
    const scope = inspect(JSON.parse(readFileSync(process.env.GITHUB_EVENT_PATH, 'utf8')));
    console.log('提交和 PR 规范检查通过', scope);
    for (const [k, v] of Object.entries(scope))
        appendFileSync(process.env.GITHUB_OUTPUT, k + '=' + v + '\n');
}
