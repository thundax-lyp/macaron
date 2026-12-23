import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { execFileSync } from 'node:child_process';
import { checkTitle, checkPR, scopes } from './policy.mjs';
import { checkBundle, checkSkills } from './skills.mjs';
import { cpSync } from 'node:fs';
import { inspect, select } from './ci-scope.mjs';

const title = 'CI(repo/ci): 校验提交范围';
const template = readFileSync('.github/pull_request_template.md', 'utf8');
const body = template.replace(/<!--.*?-->/g, '已核验');
test('registered titles', () => {
    for (const scope of scopes) checkTitle('Fix(' + scope + '): 修复');
    checkTitle('Docs(docs/research): 记录原生恢复验证依据');
    checkTitle(title);
});
test('invalid type, scope, whitespace and multiline titles', () => {
    for (const t of [
        title.toLowerCase(),
        'CI(repo/xx): x',
        'CI(repo/ci): ',
        'CI(repo/ci):x',
        'CI(repo/ci):  x',
        title + ' ',
        title + '\nnew',
    ])
        assert.throws(() => checkTitle(t));
});
test('PR template requires content outside comments', () => {
    checkPR({ title, body: body.replaceAll('\n', '\r\n') });
    for (const b of [
        null,
        template,
        body.replace('已核验', ''),
        body.replace('## 影响范围', '## 无'),
    ])
        assert.throws(() => checkPR({ title, body: b }));
    assert.throws(() => checkPR({ title: 'invalid', body }));
});
test('scope unions and conservative fallback', () => {
    assert.deepEqual(select(['docs/x.md']), { rust: false, ts: false });
    assert.deepEqual(select(['crates/a', 'README.md']), { rust: true, ts: false });
    assert.deepEqual(select(['packages/b']), { rust: false, ts: true });
    for (const paths of [
        [],
        ['crates/a', 'packages/b'],
        ['plugins/a'],
        ['.github/workflows/checks.yml'],
        ['new'],
    ])
        assert.deepEqual(select(paths), { rust: true, ts: true });
});

test('isolated Git history: first push, merge result, invalid intermediate commit', (t) => {
    const dir = mkdtempSync(join(tmpdir(), 'macaron-ci-'));
    t.after(() => rmSync(dir, { recursive: true, force: true }));
    // Never inherit the caller's Git index, directory, hooks or credentials.
    const run = (...args) =>
        execFileSync(
            'git',
            [
                '-c',
                'user.name=Test',
                '-c',
                'user.email=test@example.invalid',
                '-c',
                'core.hooksPath=/dev/null',
                ...args,
            ],
            {
                cwd: dir,
                encoding: 'utf8',
                env: { PATH: process.env.PATH, HOME: dir, GIT_CONFIG_NOSYSTEM: '1' },
            },
        ).trim();
    run('init', '-q', '-b', 'main');
    const commit = (file, msg) => {
        writeFileSync(join(dir, file), msg);
        run('add', file);
        run('commit', '-qm', msg);
        return run('rev-parse', 'HEAD');
    };
    const base = commit('README.md', title);
    assert.deepEqual(inspect({ before: '0'.repeat(40), after: base }, dir), {
        rust: true,
        ts: true,
    });
    run('checkout', '-qb', 'feature');
    mkdirSync(join(dir, 'crates'));
    const head = commit('crates/Cargo.toml', 'Build(repo/workspace): update');
    run('checkout', '-q', 'main');
    run('merge', '--no-ff', '-qm', "Merge branch 'feature'", 'feature');
    const after = run('rev-parse', 'HEAD');
    const pr = { title, body, base: { sha: base }, head: { sha: head } };
    for (const event of [{ before: base, after }, { pull_request: pr }])
        assert.deepEqual(inspect(event, dir), { rust: true, ts: false });
    commit('bad', 'invalid');
    const last = commit('good', title);
    assert.throws(() => inspect({ before: after, after: last }, dir), /标题格式/);
    assert.throws(() => inspect({ pull_request: { ...pr, head: { sha: last } } }, dir), /标题格式/);
    assert.throws(() => inspect({ before: '--help', after: last }, dir), /SHA/);
});

test('Skill documents run governance checks, executable changes run both workspaces', () => {
    const md = '.agents/skills/macaron-pr-review/SKILL.md';
    const policy = '.agents/skills/macaron-codex-comment-fix/agents/openai.yaml';
    assert.deepEqual(select([md, policy]), { rust: false, ts: false });
    assert.deepEqual(select([md, 'packages/macaron/src/index.ts']), { rust: false, ts: true });
    assert.deepEqual(select(['.agents/skills/x/scripts/run.mjs']), { rust: true, ts: true });
});
test('missing Skill, wrong name and implicit comment handling fail checks', (t) => {
    const root = mkdtempSync(join(tmpdir(), 'macaron-skills-'));
    t.after(() => rmSync(root, { recursive: true, force: true }));
    assert.throws(() => checkSkills(root), /缺少仓库 Skill/);
    cpSync('.agents/skills', root, { recursive: true });
    checkSkills(root);
    const file = join(root, 'macaron-pr-review/SKILL.md');
    const original = readFileSync(file, 'utf8');
    writeFileSync(file, original.replace('name: macaron-pr-review', 'name: wrong'));
    assert.throws(() => checkSkills(root), /名称与目录不符/);
    writeFileSync(file, original);
    const config = join(root, 'macaron-codex-comment-fix/agents/openai.yaml');
    writeFileSync(
        config,
        readFileSync(config, 'utf8').replace(
            'allow_implicit_invocation: false',
            'allow_implicit_invocation: true',
        ),
    );
    assert.throws(() => checkSkills(root), /必须显式调用/);
});
test('repository Skills cannot be bundled in the user plugin', () => {
    const bundle = JSON.parse(readFileSync('deploy/plugin/bundle.json', 'utf8'));
    checkBundle(bundle);
    bundle.include.push('../../.agents/skills/macaron-pr-review/SKILL.md');
    assert.throws(() => checkBundle(bundle), /插件交付文件/);
});
