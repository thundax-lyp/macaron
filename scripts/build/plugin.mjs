// Release engineering supplies the reviewed manifest digest independently.
// Never resolve a package or infer authority from a project configuration.
import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import bundle from '../../deploy/plugin/bundle.json' with { type: 'json' };

const [manifest, expected, output] = process.argv.slice(2);
if (!manifest || !expected || !output)
    throw Error('Usage: pnpm build:plugin RELEASE_JSON TRUSTED_SHA256 NEW_DIRECTORY');
const bytes = readFileSync(manifest);
if (createHash('sha256').update(bytes).digest('hex') !== expected)
    throw Error('Unverified release metadata');
const pins = JSON.parse(bytes);
const fields = {
    release: /^[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?$/,
    platform: /^(Darwin|Linux)-(arm64|x86_64)$/,
    package: /^[a-z0-9][a-z0-9._-]{0,213}$/,
    npm_sha: /^[a-f0-9]{64}$/,
    native_sha: /^[a-f0-9]{64}$/,
};
if (Object.keys(pins).length !== Object.keys(fields).length)
    throw Error('Unexpected release fields');
const skill = 'skills/session-sync/SKILL.md';
const files = new Map(
    bundle.include.map((path) => [path, readFileSync(join(bundle.source, path), 'utf8')]),
);
let text = files.get(skill);
for (const [field, pattern] of Object.entries(fields)) {
    const value = pins[field];
    if (typeof value !== 'string' || !pattern.test(value))
        throw Error('Invalid release field: ' + field);
    const marker = new RegExp('^' + field + "=''$", 'gm');
    if (text.match(marker)?.length !== 1) throw Error('Missing or ambiguous pin: ' + field);
    text = text.replace(marker, field + "='" + value + "'");
}
files.set(skill, text);
mkdirSync(output);
for (const [path, content] of files) {
    const dest = join(output, path);
    mkdirSync(dirname(dest), { recursive: true });
    writeFileSync(dest, content, { flag: 'wx' });
}
