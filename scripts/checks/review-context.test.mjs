import test from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
const collector = resolve('.agents/skills/macaron-pr-review/scripts/collect-review-context.mjs');

function fixture(t) {
    const cwd = mkdtempSync(join(tmpdir(), 'macaron-review-'));
    t.after(() => rmSync(cwd, { recursive: true, force: true }));
    const run = (cmd, ...args) => execFileSync(cmd, args, { cwd, encoding: 'utf8', stdio: 'pipe' });
    const git = (...args) =>
        run(
            'git',
            '-c',
            'user.name=Fixture',
            '-c',
            'user.email=test@example.invalid',
            '-c',
            'commit.gpgsign=false',
            '-c',
            'core.hooksPath=/dev/null',
            ...args,
        );
    const read = (...args) => run(process.execPath, collector, ...args);
    const write = (p, v) => writeFileSync(join(cwd, p), v);
    git('init', '-q', '-b', 'main');
    mkdirSync(join(cwd, 'crates/macaron-core'), { recursive: true });
    write('crates/macaron-core/old file', 'unique content');
    write('README.md', 'before');
    write('removed', 'remove');
    git('add', '.');
    git('commit', '-qm', 'base');
    return { git, read, write, cwd };
}

test('review isolates committed changes and preserves both modules of a rename', (t) => {
    const { git, read, write, cwd } = fixture(t);
    assert.equal(JSON.parse(read('snapshot')).changed_file_count, 0);
    const base = git('rev-parse', 'HEAD').trim();
    git('branch', 'feature');
    write('main-only', 'other');
    git('add', '.');
    git('commit', '-qm', 'advance');
    git('checkout', '-q', 'feature');
    mkdirSync(join(cwd, 'packages/macaron'), { recursive: true });
    git('mv', 'crates/macaron-core/old file', 'packages/macaron/new file');
    git('rm', 'removed');
    write('README.md', 'after');
    write('added', 'added');
    git('add', '.');
    git('commit', '-qm', 'change');
    const snapshot = JSON.parse(read('snapshot'));
    write('untracked', 'local');
    write('README.md', 'dirty');
    const context = JSON.parse(read('context'));
    assert.deepEqual(context.snapshot, snapshot);
    assert.equal(snapshot.merge_base, base);
    assert.equal(context.worktree_changes.length, 2);
    assert.deepEqual(
        context.commits.map((c) => c.subject),
        ['change'],
    );
    assert.deepEqual(snapshot.changed_files.map((f) => f.status).sort(), [
        'added',
        'deleted',
        'modified',
        'renamed',
    ]);
    assert.equal(
        context.modules.reduce((n, m) => n + m.changed_files, 0),
        4,
    );
    for (const mod of ['crates/macaron-core', 'packages/macaron']) {
        const diff = read('diff', '--module', mod);
        assert.match(diff, /rename from crates\/macaron-core\/old file/);
        assert.match(diff, /rename to packages\/macaron\/new file/);
        assert.doesNotMatch(diff, /README/);
    }
    assert.match(read('diff', '--path', 'README.md'), /\+after/);
    assert.doesNotMatch(read('diff'), /dirty|untracked|main-only/);
});

test('review rejects invalid bases, traversal and ambiguous filters', (t) => {
    const { read } = fixture(t);
    for (const args of [
        ['--base', 'missing'],
        ['--path', '../outside'],
        ['--module', 'unknown'],
        ['--module', 'workspace', '--path', 'README.md'],
    ]) {
        assert.throws(() => read('diff', ...args), { status: 2 });
    }
});
