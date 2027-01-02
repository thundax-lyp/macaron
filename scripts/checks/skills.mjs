import assert from 'node:assert/strict';
import { existsSync, readFileSync, readdirSync, realpathSync, statSync } from 'node:fs';
import { join, sep } from 'node:path';
import { parse } from 'yaml';

function readSkillDocument(file) {
    const content = readFileSync(file, 'utf8');
    // 同时检查正文、代码示例和省略协议的链接，允许 ../ 等相对路径。
    const external = /\b[a-z][a-z\d+.-]*:\/\/|(?<![\w./:])\/\/(?=[\w\[])/i.exec(content);
    if (external) {
        const line = content.slice(0, external.index).split('\n').length;
        assert.fail(`${file}:${line} 禁止引用外部 URL，请将必要内容整合进 Skill`);
    }
    return content;
}

function checkSkillDocuments(directory) {
    const content = readSkillDocument(join(directory, 'SKILL.md'));
    const references = join(directory, 'references');
    if (existsSync(references)) {
        for (const entry of readdirSync(references, { recursive: true, withFileTypes: true })) {
            if (entry.isFile()) readSkillDocument(join(entry.parentPath, entry.name));
        }
    }
    return content;
}

export function checkSkills(root = '.agents/skills') {
    const names = readdirSync(root, { withFileTypes: true })
        .filter((e) => e.isDirectory())
        .map((e) => e.name);
    for (const name of names) {
        const file = join(root, name, 'SKILL.md');
        const header = /^---\r?\n([\s\S]+?)\r?\n---\r?\n([\s\S]+)$/.exec(
            checkSkillDocuments(join(root, name)),
        );
        assert(header && header[2].trim(), file + ' 缺少元数据或正文');
        const meta = parse(header[1]);
        assert.equal(meta.name, name, file + ' 名称与目录不符');
        assert(typeof meta.description === 'string' && meta.description.trim(), file + ' 缺少描述');
        const config = join(root, name, 'agents/openai.yaml');
        const settings = parse(readFileSync(config, 'utf8'));
        assert.equal(settings.policy?.allow_implicit_invocation, false, name + ' 必须显式调用');
        assert(
            settings.interface?.default_prompt?.includes('$' + name),
            config + ' 缺少显式调用示例',
        );
    }
}

export function checkBundle(bundle) {
    assert.equal(bundle.source, 'plugins/macaron-session-sync');
    const skills = join(bundle.source, 'skills');
    for (const entry of readdirSync(skills, { withFileTypes: true })) {
        if (entry.isDirectory()) checkSkillDocuments(join(skills, entry.name));
    }
    const root = realpathSync(bundle.source) + sep;
    for (const entry of bundle.include) {
        const path = realpathSync(join(bundle.source, entry));
        assert(
            path.startsWith(root) && statSync(path).isFile(),
            '插件交付文件必须位于插件目录内 ' + entry,
        );
    }
}
