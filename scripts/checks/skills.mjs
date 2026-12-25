import assert from 'node:assert/strict';
import { existsSync, readFileSync, readdirSync, realpathSync, statSync } from 'node:fs';
import { join, sep } from 'node:path';
import { parse } from 'yaml';

const fix = 'macaron-codex-comment-fix';
const required = [fix, 'macaron-pr-review', 'macaron-task-master', 'macaron-lessons'];

export function checkSkills(root = '.agents/skills') {
    const names = readdirSync(root, { withFileTypes: true })
        .filter((e) => e.isDirectory())
        .map((e) => e.name);
    for (const name of required) assert(names.includes(name), '缺少仓库 Skill ' + name);
    for (const name of names) {
        const file = join(root, name, 'SKILL.md');
        const header = /^---\r?\n([\s\S]+?)\r?\n---\r?\n([\s\S]+)$/.exec(
            readFileSync(file, 'utf8'),
        );
        assert(header && header[2].trim(), file + ' 缺少元数据或正文');
        const meta = parse(header[1]);
        assert.equal(meta.name, name, file + ' 名称与目录不符');
        assert(typeof meta.description === 'string' && meta.description.trim(), file + ' 缺少描述');
        if (name === 'macaron-pr-review') {
            for (const resource of [
                'scripts/collect-review-context.mjs',
                ...[
                    'coverage-and-output',
                    'review-checks',
                    'review-dimensions',
                    'evidence-matrix',
                ].map((n) => 'references/' + n + '.md'),
            ]) {
                assert(readFileSync(join(root, name, resource), 'utf8').trim(), resource + ' 为空');
            }
        }
        const config = join(root, name, 'agents/openai.yaml');
        if (!required.includes(name) && !existsSync(config)) continue;
        const settings = parse(readFileSync(config, 'utf8'));
        if (required.includes(name)) {
            assert.equal(settings.policy?.allow_implicit_invocation, false, name + ' 必须显式调用');
            assert(
                settings.interface?.default_prompt?.includes('$' + name),
                config + ' 缺少显式调用示例',
            );
        }
    }
}

export function checkBundle(bundle) {
    assert.equal(bundle.source, 'plugins/macaron-session-sync');
    const root = realpathSync(bundle.source) + sep;
    for (const entry of bundle.include) {
        const path = realpathSync(join(bundle.source, entry));
        assert(
            path.startsWith(root) && statSync(path).isFile(),
            '插件交付文件必须位于插件目录内 ' + entry,
        );
    }
}
