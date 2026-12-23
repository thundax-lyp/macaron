import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { parseArgs } from 'node:util';
import { pathToFileURL } from 'node:url';

const read = (path) => readFileSync(new URL('../../' + path, import.meta.url), 'utf8');
const rules = read('docs/00-governance/COMMIT-RULES.md');
const types = Array.from(
    rules.match(/类型限 ([^，]+)/u)?.[1].matchAll(/`([A-Za-z]+)`/g) ?? [],
    (m) => m[1],
);
const registry = rules.split(/^## Scope 登记\s*$/m)[1]?.split(/^## /m)[0] ?? '';
export const scopes = Array.from(
    registry.matchAll(/^\|[ \t]*`([a-z][a-z0-9-]*)`[ \t]*\|[ \t]*`([a-z][a-z0-9-]*)`[ \t]*\|/gm),
    (m) => m[1] + '/' + m[2],
);
const sections = (text) => [...text.matchAll(/^##[ \t]+([^\r\n]+)\r?$/gm)];
const required = sections(read('.github/pull_request_template.md')).map((m) => m[1].trim());
if (!types.length || !scopes.length || !required.length || new Set(scopes).size !== scopes.length)
    throw Error('无法读取提交类型、唯一 Scope 登记或 PR 模板');

export function checkTitle(title) {
    const m = /^([A-Za-z]+)\(([a-z0-9-]+\/[a-z0-9-]+)\): \S[^\r\n\u2028\u2029]*$/u.exec(title);
    if (!m || title !== title.trim())
        throw Error(
            '标题格式应为 Type(scope/module): 描述，例如 Fix(crates/macaron-cli): 修复参数解析',
        );
    if (!types.includes(m[1])) throw Error('Type 必须是 ' + types.join('、'));
    if (!scopes.includes(m[2])) throw Error('scope/module 未在 COMMIT-RULES.md 登记');
}

export function checkPR(pr) {
    checkTitle(pr.title);
    const body = (pr.body ?? '').replace(/<!--[\s\S]*?-->/g, '').replace(/\r\n/g, '\n');
    const headings = sections(body);
    for (const name of required) {
        const i = headings.findIndex((h) => h[1].trim() === name);
        if (
            i < 0 ||
            !body.slice(headings[i].index + headings[i][0].length, headings[i + 1]?.index).trim()
        )
            throw Error('PR 缺少正文，请填写「' + name + '」');
    }
}

export function git(args, cwd) {
    return execFileSync('git', args, { cwd, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
}

export function checkCommits(range, cwd) {
    if (!/^(?:[a-f0-9]{40}\.\.)?[a-f0-9]{40}$/.test(range)) throw Error('提交范围必须使用完整 SHA');
    const log = git(['log', '--format=%H%x00%P%x00%B', '-z', range, '--'], cwd).split('\0');
    const errors = [];
    for (let i = 0; i < log.length - 1; i += 3) {
        const [sha, parents, msg] = log.slice(i, i + 3);
        const title = msg.split(/\r?\n/, 1)[0];
        if (
            parents.includes(' ') &&
            /^Merge (pull request #\d+ |branch |remote-tracking branch )/.test(title)
        )
            continue;
        try {
            checkTitle(title);
        } catch (e) {
            errors.push(sha.slice(0, 12) + ' ' + e.message);
        }
    }
    if (errors.length) throw Error(errors.join('\n'));
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
    const { values } = parseArgs({
        options: { title: { type: 'string' }, range: { type: 'string' }, pr: { type: 'string' } },
    });
    if (Object.keys(values).length !== 1) throw Error('指定 --title、--range 或 --pr 其中一项');
    if (values.title !== undefined) checkTitle(values.title);
    if (values.range !== undefined) checkCommits(values.range);
    if (values.pr !== undefined) checkPR(JSON.parse(readFileSync(values.pr, 'utf8')).pull_request);
}
