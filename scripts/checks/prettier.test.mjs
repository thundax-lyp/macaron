import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import {
    copyFileSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';

test('apply_patch formats only edited code and supported documents', (t) => {
    const root = realpathSync(mkdtempSync(join(tmpdir(), 'macaron-hook-')));
    t.after(() => rmSync(root, { recursive: true, force: true }));
    mkdirSync(join(root, 'scripts/checks'), { recursive: true });
    mkdirSync(join(root, 'docs'));
    symlinkSync(
        realpathSync(new URL('../../node_modules', import.meta.url)),
        join(root, 'node_modules'),
        'dir',
    );
    const hook = join(root, 'scripts/checks/prettier.mjs');
    copyFileSync(new URL('./prettier.mjs', import.meta.url), hook);
    copyFileSync('.prettierignore', join(root, '.prettierignore'));
    copyFileSync('.prettierrc.json', join(root, '.prettierrc.json'));
    const sources = {
        'sample.ts': 'const n:number=1',
        'sample.css': 'body{color:red}',
        'sample.unknown': 'raw',
        'pnpm-lock.yaml': 'a:   1',
        'sample.js': 'let x=1',
        'sample.mjs': 'let y=2',
        'sample.html': '<p>Hello</p>',
        'docs/sample.md': '# Title',
        'docs/sample.json': '{"a":1}',
        'docs/sample.yaml': 'a:   1',
        'scripts/sample.json': '{"a":1}',
        'unchanged.js': 'let z=3',
    };
    for (const [name, source] of Object.entries(sources)) writeFileSync(join(root, name), source);
    const patch = Object.keys(sources)
        .filter((name) => name !== 'unchanged.js')
        .map((name) => '*** Update File: ' + name)
        .join('\n');
    const apply = (success) =>
        execFileSync(process.execPath, [hook], {
            cwd: root,
            input: JSON.stringify({
                tool_name: 'apply_patch',
                cwd: root,
                tool_input: { patch },
                tool_response: { success },
            }),
        });
    const read = (name) => readFileSync(join(root, name), 'utf8');
    apply(false);
    for (const [name, source] of Object.entries(sources)) assert.equal(read(name), source);
    apply(true);
    for (const [name, source] of Object.entries(sources)) {
        if (['unchanged.js', 'sample.unknown', 'pnpm-lock.yaml'].includes(name))
            assert.equal(read(name), source);
        else assert.notEqual(read(name), source, name);
    }
    assert.match(read('sample.ts'), /const n: number = 1/);
    assert.match(read('sample.js'), /let x = 1/);
});

test('Rust formatting uses four spaces and leaves sibling modules untouched', (t) => {
    if (spawnSync('rustfmt', ['--version']).status !== 0) return t.skip('rustfmt unavailable');
    const root = realpathSync(mkdtempSync(join(tmpdir(), 'macaron-rustfmt-')));
    t.after(() => rmSync(root, { recursive: true, force: true }));
    mkdirSync(join(root, 'scripts/checks'), { recursive: true });
    const hook = join(root, 'scripts/checks/prettier.mjs');
    copyFileSync(new URL('./prettier.mjs', import.meta.url), hook);
    const main = join(root, 'main.rs');
    const sibling = join(root, 'other.rs');
    writeFileSync(main, 'mod other;fn main(){other::run();}');
    writeFileSync(sibling, 'pub fn run(){}');
    execFileSync(process.execPath, [hook], {
        cwd: root,
        input: JSON.stringify({
            tool_name: 'apply_patch',
            cwd: root,
            tool_input: '*** Update File: main.rs',
        }),
    });
    assert.match(readFileSync(main, 'utf8'), /^    other::run\(\);$/m);
    assert.equal(readFileSync(sibling, 'utf8'), 'pub fn run(){}');
});
