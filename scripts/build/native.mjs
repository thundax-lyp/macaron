import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';

if (!['darwin', 'linux'].includes(process.platform) || !process.argv[2])
    throw Error('macOS/Linux: pnpm build:native <existing output directory>');

// Identify the executable itself, even when the host supports emulation.
function linuxArch(path) {
    const elf = readFileSync(path);
    if (elf.length < 64 || elf.readUInt32BE(0) !== 0x7f454c46 || elf[4] !== 2 || elf[5] !== 1)
        throw Error('Expected a little-endian ELF64 executable');
    const machine = elf.readUInt16LE(18);
    if (machine === 183) return 'arm64';
    if (machine === 62) return 'x86_64';
    throw Error('Unsupported ELF architecture: ' + machine);
}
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
const arch =
    process.platform === 'linux'
        ? linuxArch(bin)
        : execFileSync('/usr/bin/lipo', ['-archs', bin], { encoding: 'utf8' }).trim();
const version = execFileSync(bin, ['--version', '--json'], { encoding: 'utf8' });
writeFileSync(join(out, 'version.json'), version);
const archive =
    [cfg.binary, JSON.parse(version).data.version, process.platform, arch].join('-') + '.tar.gz';
execFileSync('/usr/bin/tar', ['-czf', archive, cfg.binary, 'version.json'], {
    cwd: out,
    env: { COPYFILE_DISABLE: '1', PATH: '/usr/bin:/bin' },
});
const digest = createHash('sha256')
    .update(readFileSync(join(out, archive)))
    .digest('hex');
writeFileSync(join(out, archive + '.sha256'), digest + '  ' + archive + '\n');
console.log(join(out, archive));
