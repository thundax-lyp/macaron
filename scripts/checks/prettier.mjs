import { execFileSync } from 'node:child_process';
import { readFile, realpath, stat, writeFile } from 'node:fs/promises';
import { dirname, isAbsolute, relative, resolve, sep } from 'node:path';
import { text } from 'node:stream/consumers';
import { fileURLToPath } from 'node:url';

const root = await realpath(resolve(dirname(fileURLToPath(import.meta.url)), '../..'));
const input = JSON.parse(await text(process.stdin));
const patch =
    typeof input.tool_input === 'string'
        ? input.tool_input
        : (input.tool_input?.command ?? input.tool_input?.patch);

if (
    input.tool_name === 'apply_patch' &&
    typeof patch === 'string' &&
    input.tool_response?.success !== false
) {
    const changes = patch.matchAll(/^\*\*\* (?:Add File|Update File|Move to): (.+)$/gm);
    const files = new Set();

    for (const [, name] of changes) {
        const path = resolve(input.cwd ?? root, name.trimEnd());
        const localName = relative(root, path);
        if (isAbsolute(localName) || localName.startsWith(`..${sep}`)) continue;
        if (
            localName
                .split(sep)
                .some((part) =>
                    ['.git', 'dist', 'target', 'local', 'node_modules', 'vendor'].includes(part),
                )
        )
            continue;
        const resolved = await realpath(path).catch((error) => {
            if (error.code === 'ENOENT') return null;
            throw error;
        });
        if (resolved !== path || !(await stat(path)).isFile()) continue;
        files.add(path);
    }

    // A partially edited file must not prevent formatting its siblings.
    const errors = [];
    if (files.size > 0) {
        const prettier = await import('prettier').catch((error) => {
            if (error.code !== 'ERR_MODULE_NOT_FOUND') throw error;
            console.log(
                JSON.stringify({
                    systemMessage:
                        'Run pnpm install --frozen-lockfile to enable the macaron Prettier hook.',
                }),
            );
            return null;
        });
        for (const filepath of files) {
            try {
                const rust = filepath.endsWith('.rs');
                if (prettier) {
                    const info = await prettier.getFileInfo(filepath, {
                        ignorePath: resolve(root, '.prettierignore'),
                    });
                    if (info.ignored || (!rust && !info.inferredParser)) continue;
                } else if (!rust) continue;
                const original = await readFile(filepath, 'utf8');
                // Format via stdin so rustfmt cannot rewrite sibling modules.
                const formatted = rust
                    ? execFileSync(
                          'rustfmt',
                          ['--edition', '2021', '--config', 'skip_children=true'],
                          {
                              cwd: dirname(filepath),
                              input: original,
                              encoding: 'utf8',
                              maxBuffer: 16 * 1024 * 1024,
                          },
                      )
                    : await prettier.format(original, {
                          ...(await prettier.resolveConfig(filepath)),
                          filepath,
                      });
                if (formatted !== original && (await readFile(filepath, 'utf8')) === original)
                    await writeFile(filepath, formatted);
            } catch (error) {
                const message =
                    error.code === 'ENOENT' && error.path === 'rustfmt'
                        ? 'rustfmt is missing from PATH. Install the workspace Rust toolchain with rustfmt.'
                        : error.message;
                errors.push(new Error(`${relative(root, filepath)}: ${message}`));
            }
        }
    }
    if (errors.length) {
        console.error(errors.map((error) => error.message).join('\n'));
        process.exitCode = 1;
    }
}
