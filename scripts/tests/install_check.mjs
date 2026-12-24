import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import {
    copyFileSync,
    existsSync,
    mkdtempSync,
    readFileSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { buildLocal, ensureCli } from '../build/install.mjs';

const root = mkdtempSync(join(tmpdir(), 'macaron install '));
const version = ['--version', '--json'];
const read = (path) => readFileSync(path, 'utf8');
function execute(file, env) {
    const result = spawnSync(file, version, { env, encoding: 'utf8', timeout: 10000 });
    assert.equal(result.status, 0, result.error?.message ?? result.stderr);
    return JSON.parse(result.stdout);
}
function script(path, body) {
    writeFileSync(path, '#!' + process.execPath + '\n' + body, { mode: 0o755 });
}

async function reuseCompatible(channel) {
    const dir = mkdtempSync(join(root, 'reuse '));
    const env = { HOME: dir, CODEX_HOME: dir, PATH: dir };
    const cli = join(dir, 'macaron');
    const flag = join(dir, 'npm-called');
    const compatible = { success: true, schemaVersion: 1, data: { version: '0.2.0' } };
    script(cli, 'console.log(' + JSON.stringify(JSON.stringify(compatible)) + ')');
    if (channel === 'npm') {
        script(
            join(dir, 'npm'),
            "require('node:fs').writeFileSync(" + JSON.stringify(flag) + ",'1')",
        );
    }
    const host = {
        env,
        locate: () => 'macaron',
        authorize: () => assert.fail('unexpected approval'),
        install: () => assert.fail('unexpected installation'),
    };
    const before = read(cli);
    for (let i = 0; i < 2; i++) {
        const selected = await ensureCli(host);
        assert.equal(selected, 'macaron');
        assert.deepEqual(execute(selected, env), compatible);
    }
    assert.equal(read(cli), before);
    assert.equal(existsSync(flag), false);
    console.log(channel, 'compatible reuse twice');
}

async function exercise(build, channel, mode) {
    const dir = mkdtempSync(join(root, 'host '));
    const bin = join(dir, 'macaron');
    const npmrc = join(dir, '.npmrc');
    const config = join(dir, 'config');
    const protectedFile = join(dir, 'other-cli');
    const registry = 'registry=https://example.invalid/';
    const env = { HOME: dir, CODEX_HOME: dir, PATH: dir, NPM_CONFIG_USERCONFIG: npmrc };
    writeFileSync(npmrc, registry);
    writeFileSync(config, 'configured');
    writeFileSync(protectedFile, 'keep');
    symlinkSync(process.execPath, join(dir, 'node'));
    if (channel === 'npm') script(join(dir, 'npm'), "console.log('10.1.0')");
    const old = join(dir, 'old');
    script(
        old,
        `console.log(JSON.stringify({success:true,schemaVersion:2,data:{version:'0.1.0-dev'}}))`,
    );
    let visible = mode === 'missing' ? undefined : old;
    let installs = 0,
        approvals = 0,
        business = 0;
    const host = {
        env,
        locate: () => visible,
        authorize(plan) {
            approvals++;
            assert.equal(plan.channel, channel);
            return mode !== 'deny';
        },
        install(plan, environment) {
            installs++;
            assert.equal(approvals, 1);
            assert.equal(environment, env);
            if (mode === 'fail') return false;
            if (mode === 'throw') throw new Error('transport');
            if (plan.channel === 'npm') {
                assert.equal(read(environment.NPM_CONFIG_USERCONFIG), registry);
                const pkg = join(dir, 'package');
                const unpack = spawnSync('tar', ['-xzf', build.archive, '-C', dir]);
                assert.equal(unpack.status, 0);
                symlinkSync(
                    join(pkg, JSON.parse(read(join(pkg, 'package.json'))).bin.macaron),
                    bin,
                );
            } else {
                copyFileSync(build.standalone, bin);
            }
            if (mode !== 'shadow') visible = bin;
            return true;
        },
    };
    async function call() {
        const file = await ensureCli(host);
        business++;
        assert.equal(file, bin);
        assert.equal(execute(file, env).data.version, '0.1.0-dev');
    }
    const reason = {
        deny: /declined/,
        fail: /Installation failed/,
        throw: /Installation failed/,
        shadow: /recheck failed/,
    }[mode];
    if (reason) await assert.rejects(call, reason);
    else {
        await call();
        await call();
    }
    assert.equal(business, reason ? 0 : 2);
    assert.equal(approvals, 1);
    assert.equal(installs, mode === 'deny' ? 0 : 1);
    assert.equal(existsSync(bin), !reason || mode === 'shadow');
    if (existsSync(bin)) assert.equal(execute(bin, env).schemaVersion, 1);
    assert.equal(read(npmrc), registry);
    assert.equal(read(config), 'configured');
    assert.equal(read(protectedFile), 'keep');
    assert.equal(execute(old, env).schemaVersion, 2);
    console.log(channel, mode, { approvals, installs, business });
}

try {
    process.env.CODEX_HOME = root;
    const build = await buildLocal(join(root, 'stage'));
    await assert.rejects(ensureCli({ executionAllowed: false }), /prohibited/);
    const direct = execute(build.standalone, { CODEX_HOME: root, HOME: root, PATH: '' });
    assert.deepEqual(direct, { schemaVersion: 1, success: true, data: { version: '0.1.0-dev' } });
    assert.deepEqual(readFileSync(build.standalone), readFileSync(build.embedded));
    if (process.platform === 'win32')
        throw new Error('Unix bin and signal checks require a Unix host');
    assert.deepEqual(execute(build.bin, { ...process.env, HOME: root }), direct);
    for (const args of [['--help'], ['--version', '--bad', '--json']]) {
        const run = (file) => {
            const { status, stdout, stderr } = spawnSync(file, args, {
                encoding: 'utf8',
                timeout: 10000,
            });
            return { status, stdout, stderr };
        };
        const expected = run(build.standalone);
        assert.equal(expected.status, args.length === 1 ? 0 : 2);
        assert.deepEqual(run(build.bin), expected);
    }
    for (const channel of ['npm', 'GitHub Releases']) {
        await reuseCompatible(channel);
        for (const mode of ['missing', 'incompatible', 'deny', 'fail', 'throw', 'shadow']) {
            await exercise(build, channel, mode);
        }
    }
} finally {
    rmSync(root, { recursive: true, force: true });
}
