import assert from 'node:assert/strict';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { basename, dirname, join } from 'node:path';
import { checkBundle, checkSkills } from './skills.mjs';
import { scopes } from './policy.mjs';

const read = (p) => readFileSync(p, 'utf8');
const json = (p) => JSON.parse(read(p));
const files = (dir) =>
    readdirSync(dir, { recursive: true, withFileTypes: true })
        .filter((e) => e.isFile())
        .map((e) => join(e.parentPath, e.name));
for (const dir of ['crates', 'plugins', 'packages']) {
    for (const name of readdirSync(dir, { withFileTypes: true })
        .filter((e) => e.isDirectory() && e.name.startsWith('macaron'))
        .map((e) => e.name)) {
        assert(scopes.includes(dir + '/' + name), '请登记模块 ' + dir + '/' + name);
    }
}
for (const file of files('scripts'))
    if (basename(file) !== '.gitkeep') assert(/\.(mjs|sh)$/.test(file), '脚本扩展名不合规 ' + file);
for (const name of [
    'package-lock.json',
    'yarn.lock',
    'Cargo.lock',
    'Cargo.toml',
    'docs/00-governance/INDEX.md',
])
    assert(!existsSync(name), '不应存在 ' + name);
const bundle = json('deploy/plugin/bundle.json');
checkSkills();
checkBundle(bundle);
const manifest = json(join(bundle.source, '.codex-plugin/plugin.json'));
assert.equal(manifest.name, 'session-sync');
assert.equal(manifest.interface.displayName, 'Macaron Session Sync');
const skill = join(bundle.source, manifest.skills, manifest.name, 'SKILL.md');
assert.match(read(skill), /^---\r?\nname: session-sync\r?\ndescription: .+\r?\n---/u);
for (const p of ['.codex-plugin/plugin.json', 'skills/session-sync/SKILL.md'])
    assert(bundle.include.includes(p), p);
const native = json(bundle.nativeArtifact);
const cargo = read(join(dirname(native.manifestPath), native.package, 'Cargo.toml'));
assert(read(native.manifestPath).includes('"' + native.package + '"'));
assert(cargo.includes('name = "' + native.binary + '"'));
assert.equal(native.binary, 'macaron');
assert.equal(native.locked, true);
let count = 0;
const docs = [...files('docs'), ...files('.agents/skills')].filter((p) => p.endsWith('.md'));
for (const p of files('docs').filter((p) => /\.md$/i.test(p))) {
    const name = basename(p);
    assert.match(name, /^[A-Z][A-Z0-9]*(?:-[A-Z0-9]+)*\.md$/, '文档命名不合规 ' + p);
    assert.doesNotMatch(
        name,
        /^(?:MACARON|SESSION-SYNC)-|-(?:V\d+(?:-\d+)*|\d{4}-\d{2}-\d{2})\.md$/,
        '文档名含工程前缀、版本或日期 ' + p,
    );
}
for (const p of ['README.md', 'AGENTS.md', '.github/pull_request_template.md', ...docs]) {
    const text = read(p);
    const ids = [...text.matchAll(/^(?:\| |## )([A-Z]+-\d+)(?: \|| )/gm)].map((m) => m[1]);
    assert.equal(new Set(ids).size, ids.length, '重复场景编号 ' + p);
    for (const [, link] of text.matchAll(/\]\(([^)\n]+)\)/g)) {
        if (/^[a-z]+:/i.test(link)) continue;
        const [file, id] = link.split('#');
        const dest = file ? join(dirname(p), file) : p;
        assert(existsSync(dest), p + ' 无效链接 ' + link);
        assert(!dest.endsWith('README.md'), p + ' 不应链接到 README');
        if (id) {
            const src = read(dest);
            const anchors = [...src.matchAll(/^#+ (.+)$/gm)].map(([, h]) =>
                h
                    .toLowerCase()
                    .replace(/[^\p{L}\p{N}_ -]/gu, '')
                    .replaceAll(' ', '-'),
            );
            assert(
                anchors.includes(id) || src.includes('id="' + id + '"'),
                p + ' 未找到锚点 ' + link,
            );
        }
        count++;
    }
}
console.log('工程结构、仓库 Skill、插件清单与交付引用通过。已检查本地链接 ' + count);
