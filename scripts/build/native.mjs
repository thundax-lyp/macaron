import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';

if (process.platform !== 'darwin' || !process.argv[2])
    throw Error('macOS: pnpm build:native <existing output directory>');
const cfg = JSON.parse(readFileSync('deploy/native/artifact.json', 'utf8'));
const out = mkdtempSync(join(resolve(process.argv[2]), 'candidate-'));
const cwd = dirname(resolve(cfg.manifestPath));
const args = [
    'build',
    '--manifest-path',
    resolve(cfg.manifestPath),
    '-p',
    cfg.package,
    '--bin',
    cfg.binary,
    '--profile',
    cfg.profile,
    '--message-format=json',
];
if (cfg.locked) args.push('--locked');
const log = execFileSync('cargo', args, {
    cwd,
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'inherit'],
    maxBuffer: 32 * 1024 * 1024,
});
const artifact = log
    .trim()
    .split('\n')
    .map((line) => JSON.parse(line))
    .find((row) => row.executable && row.target.name === cfg.binary);
const bin = join(out, cfg.binary);
copyFileSync(artifact.executable, bin);
const arch = execFileSync('/usr/bin/lipo', ['-archs', bin], { encoding: 'utf8' }).trim();
const version = execFileSync(bin, ['--version', '--json'], { encoding: 'utf8' });
writeFileSync(join(out, 'version.json'), version);
const archive = cfg.binary + '-' + JSON.parse(version).data.version + '-darwin-' + arch + '.tar.gz';
execFileSync('/usr/bin/tar', ['-czf', archive, cfg.binary, 'version.json'], {
    cwd: out,
    env: { COPYFILE_DISABLE: '1' },
});
writeFileSync(
    join(out, archive + '.sha256'),
    execFileSync('/usr/bin/shasum', ['-a', '256', archive], { cwd: out }),
);
console.log(join(out, archive));
