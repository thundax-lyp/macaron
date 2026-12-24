import { spawnSync } from 'node:child_process';

const files = process.argv.slice(2);
if (files[0] === '--') files.shift();
if (!files.length) files.push('tests/**/*.test.ts');

const result = spawnSync(
    process.execPath,
    ['--experimental-strip-types', '--test', '--', ...files],
    {
        stdio: 'inherit',
    },
);
if (result.error) throw result.error;
process.exitCode = result.status ?? 1;
