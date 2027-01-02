import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { once } from 'node:events';
import {
    chmodSync,
    copyFileSync,
    mkdirSync,
    mkdtempSync,
    rmSync,
    writeFileSync,
    existsSync,
    readFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import test from 'node:test';
// Importing the public entry must not start a CLI process.
import '../src/index.ts';
import { nativePath } from '../src/launcher.ts';

const version = '0.1.0-dev';
const reply = { success: true, schemaVersion: 1, data: { version } };
const windows = process.platform === 'win32';
const options = { timeout: 30000 };

// Windows CreateProcess needs a real executable, not a shebang script.
function compileStub(root: string) {
    const exe = join(root, 'fixture.exe');
    const build = spawnSync('rustc', ['--edition=2021', '-', '-o', exe], {
        cwd: root,
        encoding: 'utf8',
        input: String.raw`
use std::{env, fs, io, process, thread, time::Duration};
fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    if args == ["--version", "--json"] {
        println!("{}", env::var("PROBE_OUTPUT").unwrap());
        process::exit(env::var("PROBE_STATUS").unwrap().parse().unwrap());
    }
    fs::write(env::var("marker").unwrap(), process::id().to_string()).unwrap();
    if args.first().map(String::as_str) == Some("wait") {
        println!("ready");
        thread::sleep(Duration::from_secs(8));
        process::exit(99);
    }
    eprintln!("diagnostic");
    println!("{}", args.join("\0"));
    io::copy(&mut io::stdin(), &mut io::stdout()).unwrap();
    process::exit(23);
}
`,
    });
    assert.equal(build.status, 0, build.error?.message ?? build.stderr);
    return exe;
}

function fixture(t) {
    const root = mkdtempSync(join(tmpdir(), 'macaron launcher '));
    t.after(() => rmSync(root, { recursive: true, force: true }));
    const entry = join(root, 'src/index.ts');
    mkdirSync(dirname(entry));
    for (const file of ['index.ts', 'launcher.ts']) {
        copyFileSync(join(import.meta.dirname, '../src', file), join(root, 'src', file));
    }
    writeFileSync(join(root, 'package.json'), JSON.stringify({ type: 'module', version }));
    const file = nativePath(root, version);
    mkdirSync(dirname(file), { recursive: true });
    const marker = join(root, 'business');
    const env = { ...process.env, CODEX_HOME: root, HOME: root, marker };
    const exe = windows ? compileStub(root) : undefined;
    function stub(output = JSON.stringify(reply), status = 0) {
        if (exe) {
            Object.assign(env, { PROBE_OUTPUT: output, PROBE_STATUS: String(status) });
            copyFileSync(exe, file);
            return;
        }
        writeFileSync(
            file,
            `#!${process.execPath}
import { writeFileSync } from 'node:fs';
const args = process.argv.slice(2);
if (JSON.stringify(args) === '["--version","--json"]') {
    console.log(${JSON.stringify(output)});
    process.exitCode = ${status};
} else {
    writeFileSync(process.env.marker,'called');
    if (args[0] === 'wait') {
        process.on('SIGINT', () => process.exit(31));
        setTimeout(() => process.exit(99), 8000);
        console.log('ready');
    } else {
        console.error('diagnostic');
        process.stdin.pipe(process.stdout);
        console.log(JSON.stringify(args));
        process.exitCode = 23;
    }
}`,
            { mode: 0o755 },
        );
    }
    const command = ['--experimental-strip-types', '--disable-warning=ExperimentalWarning', entry];
    const run = (...args) =>
        spawnSync(process.execPath, [...command, ...args], {
            env,
            cwd: root,
            encoding: 'utf8',
            input: 'stdin',
            timeout: 10000,
        });
    return { root, file, marker, stub, run, command, env };
}

test('select by OS, architecture and version', () => {
    assert.equal(
        nativePath('pkg', version, 'win32', 'x64'),
        join('pkg', 'native', version, 'win32-x64', 'macaron.exe'),
    );
    assert.equal(
        nativePath('pkg', version, 'linux', 'arm64'),
        join('pkg', 'native', version, 'linux-arm64', 'macaron'),
    );
    assert.throws(() => nativePath('pkg', '../'));
});

test('preserve argv, streams and exit code without a shell', options, (t) => {
    const f = fixture(t);
    f.stub();
    const args = ['two words', '', '$(touch injected)', '; touch injected', '"', '*', '中文'];
    const result = f.run(...args);
    assert.equal(result.status, 23, result.stderr);
    assert.equal(result.stdout, (windows ? args.join('\0') : JSON.stringify(args)) + '\nstdin');
    assert.equal(result.stderr, 'diagnostic\n');
    assert.equal(existsSync(join(f.root, 'injected')), false);
});

test('refuse missing, wrong version, malformed, failed and inaccessible probes', options, (t) => {
    const f = fixture(t);
    function refused() {
        const r = f.run('setup');
        assert.equal(r.status, 1);
        assert.match(r.stderr, /Reinstall/);
        assert.equal(existsSync(f.marker), false);
    }
    refused();
    for (const bad of [
        { ...reply, data: { version: '1.0.0' } },
        { ...reply, success: false },
        { ...reply, schemaVersion: 2 },
        null,
    ]) {
        f.stub(JSON.stringify(bad));
        refused();
    }
    f.stub('not json');
    refused();
    f.stub(undefined, 2);
    refused();
    f.stub();
    if (windows) writeFileSync(f.file, 'invalid executable');
    else chmodSync(f.file, 0o644);
    refused();
});

for (const signal of ['SIGINT', 'SIGTERM'])
    test((windows ? 'reap child on forced ' : 'forward ') + signal, options, async (t) => {
        const f = fixture(t);
        f.stub();
        const child = spawn(process.execPath, [...f.command, 'wait'], { env: f.env });
        t.after(() => child.kill('SIGKILL'));
        const exit = once(child, 'exit');
        const ready = await Promise.race([once(child.stdout, 'data'), exit]);
        assert.equal(String(ready[0]), 'ready\n');
        if (windows) {
            // TerminateProcess cannot be intercepted. The launcher's job must reap the CLI.
            const pid = Number(readFileSync(f.marker, 'utf8'));
            assert.ok(Number.isSafeInteger(pid) && pid > 1);
            process.kill(pid, 0);
            assert.ok(child.kill(signal));
            assert.deepEqual(await exit, [null, signal]);
            for (let i = 0; i < 100; i++) {
                try {
                    process.kill(pid, 0);
                } catch (error) {
                    assert.equal(error.code, 'ESRCH');
                    return;
                }
                await new Promise((resolve) => setTimeout(resolve, 20));
            }
            assert.fail('native CLI outlived launcher');
        }
        child.kill(signal);
        assert.deepEqual(await exit, signal === 'SIGINT' ? [31, null] : [null, signal]);
    });
