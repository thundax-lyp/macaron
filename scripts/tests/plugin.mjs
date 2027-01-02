import { createHash } from 'node:crypto';
// Run from the repo root with ENT_HOST pointing to the official standalone Codex binary.
import pkg from '../../packages/macaron/package.json' with { type: 'json' };
import assert from 'node:assert/strict';
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { once } from 'node:events';

const host = fs.realpathSync(process.env.ENT_HOST);
const root = fs.mkdtempSync(join(fs.realpathSync(tmpdir()), 'ent-'));
const bin = join(root, '安装 目录');
const env = {
    HOME: join(root, 'project', 'home'),
    CODEX_HOME: join(root, 'codex'),
    PATH: bin + ':/usr/bin:/bin',
    SHELL: '/bin/sh',
};
const task = process.argv[2] === '--test-32' ? process.argv.slice(3) : null;
const cwd = task ? task[0] : join(root, 'project');
if (task) {
    env.HOME = join(cwd, 'b/home');
    env.CODEX_HOME = join(cwd, 'b/host');
    env.PATH = join(host, '..') + ':/usr/bin:/bin';
}
const market = join(root, 'market');
const name = 'session-sync';
const skill = 'skills/session-sync/SKILL.md';
const source = 'plugins/macaron-session-sync';
const text = fs.readFileSync(join(source, skill), 'utf8');
const block = text.split('```sh\n')[1].split('\n```')[0];
const shellQuote = (s) => "'" + s.replaceAll("'", "'\\''") + "'";
const scheduled = text.split('```sh\n')[2].split('\n```')[0];
// Interpose only on delivery after the real CLI exited. The competing
// invocation completes while the original host is still waiting for its result.
const inject = task && !['current', 'mismatch'].includes(task[2]);
const delivery = inject
    ? `
invoke() (
    if [ "$2" != sync ]; then actual "$@"; exit $?; fi
    echo launch >&2
    code=0
    notice=$(actual "$@") || code=$?
    if [ ${shellQuote(task[2])} = misdirected ]; then
        [ "$code" = 1 ] || exit 90
        echo "$notice" | /usr/bin/jq -ce 'select(.data.pending | length > 0) | .run.id="other"' || exit 91
        exit 1
    fi
    if [ ${shellQuote(task[2])} = stale ]; then
        [ "$code" = 1 ] || exit 90
        exit 1
    fi
    [ "$code" = 0 ] || exit 90
    case ${shellQuote(task[2])} in
        drop) exit 0 ;;
        broken) echo '{'; exit 0 ;;
        contradiction) echo "$notice"; exit 1 ;;
        reverse) echo "$notice" | /usr/bin/jq -c '.success=false'; exit 0 ;;
        schema) echo "$notice" | /usr/bin/jq -c '.schemaVersion=2'; exit 0 ;;
        wrong) echo "$notice" | /usr/bin/jq -c '.run.id="wrong"'; exit 0 ;;
        overlap)
            other=$(/usr/bin/uuidgen | /usr/bin/tr A-F a-f)
            actual "$1" sync --project "$4" --from "$6" --non-interactive --run-id "$other" >/dev/null || exit 91
            echo "other=$other" >&2
            echo "$notice" ;;
    esac
)
`
    : 'invoke() ( actual "$@" )\n';
const cmd = task
    ? '/bin/sh -c ' +
      shellQuote('actual() (\n' + block + '\n)\n' + delivery + scheduled) +
      ' skill ' +
      [
          task[1],
          String(process.getuid() + Number(task[2] === 'mismatch')),
          env.HOME,
          env.CODEX_HOME,
          ...task.slice(3),
      ]
          .map(shellQuote)
          .join(' ')
    : '/bin/sh -c ' + shellQuote(block) + " skill '' setup";
const calls = join(cwd, 'calls');
async function installation(kind) {
    const npm = kind === 'npm';
    const base = join(cwd, 'fixture');
    const archive = join(cwd, 'fixture.tgz');
    const alt = join(cwd, 'other.tgz');
    const file = npm ? 'package/dist/index.js' : 'macaron';
    const version = pkg.version;
    fs.mkdirSync(join(base, 'package/dist'), { recursive: true });
    fs.writeFileSync(
        join(base, 'package/package.json'),
        JSON.stringify({ name: 'fixture-cli', version }),
    );
    fs.writeFileSync(
        join(base, file),
        '#!/bin/sh\necho "$*" >> ' +
            shellQuote(calls) +
            '\n' +
            (kind === 'wrong'
                ? 'echo \'{"success":true,"schemaVersion":1,"data":{"version":"9.9.9"}}\''
                : 'exec ' + shellQuote(fs.realpathSync('crates/target/debug/macaron')) + ' "$@"'),
        { mode: 0o700 },
    );
    execFileSync('/usr/bin/tar', ['-czf', archive, '-C', base, npm ? 'package' : file]);
    fs.copyFileSync(join(base, file), join(base, npm ? 'macaron' : 'package/dist/index.js'));
    execFileSync('/usr/bin/tar', ['-czf', alt, '-C', base, npm ? 'macaron' : 'package']);
    const bytes = fs.readFileSync(archive);
    const hash = createHash('sha256').update(bytes).digest('hex');
    let downloads = 0;
    const registry = createServer((req, res) => {
        if (req.url === '/fixture-cli') {
            res.setHeader('content-type', 'application/json');
            res.end(
                JSON.stringify({
                    name: 'fixture-cli',
                    versions: {
                        [version]: {
                            name: 'fixture-cli',
                            version,
                            dist: {
                                tarball: url + 'fixture.tgz',
                                shasum: createHash('sha1').update(bytes).digest('hex'),
                            },
                        },
                    },
                }),
            );
        } else if (req.url === '/fixture.tgz') {
            downloads++;
            res.end(bytes);
        } else {
            res.writeHead(404);
            res.end();
        }
    });
    registry.listen(0, '127.0.0.1');
    await once(registry, 'listening');
    const url = 'http://127.0.0.1:' + registry.address().port + '/';
    const config = join(env.HOME, '.npmrc');
    fs.writeFileSync(config, 'registry=' + url + '\n');
    if (npm) {
        fs.symlinkSync(process.execPath, join(bin, 'node'));
        fs.symlinkSync(fs.realpathSync(join(process.execPath, '../npm')), join(bin, 'npm'));
    } else
        fs.writeFileSync(
            join(bin, 'gh'),
            '#!/bin/sh\n[ "$*" = "release download v' +
                version +
                ' --repo github.com/thundax-lyp/macaron --pattern macaron-' +
                version +
                '-darwin-arm64.tar.gz" ] || exit 99\necho download >> ' +
                shellQuote(calls) +
                '\n/bin/cp ' +
                shellQuote(archive) +
                ' "$7"\n',
            { mode: 0o700 },
        );
    const original = text.split('```bash\n')[1].split('\n```')[0];
    assert.equal(spawnSync('/bin/sh', ['-c', original, 'skill', 'plan'], { cwd, env }).status, 78);
    const select = original.match(/^select_asset\(\) \{[\s\S]*?^\}/m)[0];
    const asset = select + '\nrelease=$1; platform=$2; select_asset Linux "$3"; echo "$archive"';
    for (const [machine, arch] of [
        ['aarch64', 'arm64'],
        ['x86_64', 'x86_64'],
    ]) {
        const result = execFileSync(
            '/bin/sh',
            ['-c', asset, 'skill', version, 'Linux-' + arch, machine],
            { cwd, env, encoding: 'utf8' },
        );
        assert.equal(result.trim(), 'macaron-' + version + '-linux-' + arch + '.tar.gz');
    }
    assert.equal(
        spawnSync('/bin/sh', ['-c', asset, 'skill', version, 'Linux-x86_64', 'aarch64'], {
            cwd,
            env,
        }).status,
        78,
    );
    const otherHash = createHash('sha256').update(fs.readFileSync(alt)).digest('hex');
    const pins = {
        release: version,
        platform: 'Darwin-arm64',
        package: 'fixture-cli',
        npm_sha: npm ? hash : otherHash,
        native_sha: npm ? otherHash : hash,
    };
    const manifest = join(root, 'release.json');
    fs.writeFileSync(manifest, JSON.stringify(pins));
    const fingerprint = createHash('sha256').update(JSON.stringify(pins)).digest('hex');
    fs.mkdirSync(join(market, 'plugins'), { recursive: true });
    execFileSync('pnpm', ['run', 'build:plugin', manifest, fingerprint, join(market, source)]);
    const pinned = fs.readFileSync(join(market, source, skill), 'utf8');
    for (const [key, value] of Object.entries(pins))
        assert.ok(pinned.includes(key + "='" + value + "'"));
    const install = pinned.split('```bash\n')[1].split('\n```')[0];
    const dir = env.HOME + '/.macaron-cli-' + version + '-' + hash;
    const target = join(dir, file);
    let unexpected = 0;
    const other = createServer((req, res) => {
        unexpected++;
        res.writeHead(404);
        res.end();
    });
    other.listen(0, '127.0.0.1');
    await once(other, 'listening');
    const plan =
        (npm
            ? 'npm fixture-cli ' + createHash('sha256').update(url).digest('hex')
            : 'native github.com/thundax-lyp/macaron') +
        ' ' +
        version +
        ' Darwin-arm64 ' +
        hash +
        ' ' +
        target;
    const run = '/bin/sh -c ' + shellQuote(install) + ' skill ';
    const launch =
        'MACARON_REQUIRED_VERSION=' +
        version +
        ' /bin/sh -c ' +
        shellQuote(block) +
        ' skill ' +
        shellQuote(target) +
        ' setup';
    const commands = [
        run + 'plan',
        run + 'decline',
        run + 'approve ' + (npm ? shellQuote(plan) : 'stale'),
        run + 'plan',
        run + 'approve ' + shellQuote(plan),
        launch,
    ];
    if (kind !== 'wrong') commands.push(launch);
    const snapshot = () => [
        fs.readdirSync(bin),
        fs.readdirSync(env.HOME).filter((x) => x.startsWith('.macaron-cli')),
        fs.readFileSync(config, 'utf8'),
        fs.existsSync(calls),
        downloads,
    ];
    const before = snapshot();
    return {
        commands,
        registry,
        other,
        advance(n) {
            if (n === 3) {
                this.cancelled = snapshot();
                if (npm)
                    fs.writeFileSync(
                        config,
                        'registry=http://127.0.0.1:' + other.address().port + '/\n',
                    );
            }
            if (n === 4) {
                this.afterStale = snapshot();
                if (npm) fs.writeFileSync(config, before[2]);
            }
        },
        check(inputs) {
            assert.ok(inputs[0].some((x) => x.content?.[0]?.text?.includes(install)));
            const outputs = inputs
                .at(-1)
                .filter((x) => x.type === 'function_call_output')
                .map((x) => x.output);
            assert.equal(outputs.length, commands.length);
            for (const [i, out] of outputs.entries()) {
                assert.match(
                    out,
                    i === 1 || i === 2 || (kind === 'wrong' && i === 5) ? /code 78/ : /code 0/,
                    out,
                );
                if (i === 0 || i === 3) assert.ok(out.includes(plan));
                if (i >= 5 && kind !== 'wrong') {
                    assert.ok(out.includes('macaron ' + version));
                    assert.match(out, /"configured":false/);
                }
            }
            assert.deepEqual(this.cancelled, before);
            assert.equal(unexpected, 0);
            assert.deepEqual(this.afterStale, [
                before[0],
                before[1],
                npm ? 'registry=http://127.0.0.1:' + other.address().port + '/\n' : before[2],
                false,
                0,
            ]);
            assert.equal(fs.readFileSync(config, 'utf8'), before[2]);
            assert.deepEqual(fs.readFileSync(target), fs.readFileSync(join(base, file)));
            assert.equal(downloads, Number(npm));
            assert.deepEqual(fs.readFileSync(calls, 'utf8').trim().split('\n'), [
                ...(npm ? [] : ['download']),
                '--version --json',
                ...(kind === 'wrong' ? [] : ['setup --json', '--version --json', 'setup --json']),
            ]);
            console.log(
                'TEST-01',
                kind,
                'passed',
                'skill-sha256',
                createHash('sha256').update(pinned).digest('hex'),
            );
        },
    };
}
async function exercise(bad, fixture) {
    const inputs = [];
    const server = createServer(async (req, res) => {
        let body = '';
        for await (const chunk of req) body += chunk;
        inputs.push(JSON.parse(body).input);
        fixture?.advance(inputs.length);
        const item =
            inputs.length <= (fixture?.commands.length ?? 1)
                ? {
                      type: 'function_call',
                      name: 'exec_command',
                      call_id: 'entry' + inputs.length,
                      arguments: JSON.stringify({
                          cmd: fixture?.commands[inputs.length - 1] ?? cmd,
                          login: false,
                          yield_time_ms: 25000,
                      }),
                  }
                : {
                      type: 'message',
                      id: 'm',
                      role: 'assistant',
                      content: [{ type: 'output_text', text: 'done' }],
                  };
        res.writeHead(200, { 'Content-Type': 'text/event-stream' });
        for (const event of [
            { type: 'response.created', response: { id: 'r' } },
            { type: 'response.output_item.done', item },
            { type: 'response.completed', response: { id: 'r', status: 'completed', output: [] } },
        ])
            res.write('event: ' + event.type + '\ndata: ' + JSON.stringify(event) + '\n\n');
        res.end();
    });
    server.listen(0, '127.0.0.1');
    await once(server, 'listening');
    try {
        const config =
            'model_providers.fixture={name="fixture",base_url="http://127.0.0.1:' +
            server.address().port +
            '/v1",wire_api="responses"}';
        const child = spawn(
            host,
            [
                'exec',
                '--ephemeral',
                '--skip-git-repo-check',
                '--sandbox',
                'workspace-write',
                ...(fixture ? ['-c', 'sandbox_workspace_write.network_access=true'] : []),
                '-c',
                'model_provider="fixture"',
                '-c',
                config,
                '-m',
                'fixture-model',
                task
                    ? '$session-sync:session-sync Run the approved unattended sync'
                    : '$session-sync:session-sync Check configuration summary only',
            ],
            { cwd, env, timeout: 30000, stdio: 'ignore' },
        );
        const [code] = await once(child, 'exit');
        assert.equal(code, 0);
        const output = inputs.at(-1)?.find((x) => x.type === 'function_call_output')?.output;
        assert.ok(inputs[0].some((x) => x.content?.[0]?.text?.includes(block)));
        if (fixture) return fixture.check(inputs);
        if (task) {
            assert.ok(inputs[0].some((x) => x.content?.[0]?.text?.includes(scheduled)));
            assert.equal(inputs.length, 2);
            const code = Number(output.match(/code (\d+)/)?.[1]);
            const row = output.split('\n').find((line) => line.startsWith('{'));
            if (code === 78) {
                assert.ok(!row && !output.includes('macaron ' + pkg.version));
                console.log(JSON.stringify({ code }));
                return;
            }
            assert.ok(row, 'no CLI report, exit ' + code);
            if (inject) assert.equal(output.match(/launch/g)?.length, 1);
            const other = output.match(/other=([a-f0-9-]+)/)?.[1];
            console.log(JSON.stringify({ code, report: JSON.parse(row), other }));
            return;
        }
        assert.match(output, bad ? /code 78/ : /code 0/);
        if (!bad) {
            assert.ok(output.includes('macaron ' + pkg.version + '\n'));
            assert.match(output, /"configured":false/);
            assert.match(output, /"success":true/);
        }
        const seen = fs.readFileSync(calls, 'utf8').trim().split('\n');
        const file = join(bin, 'macaron');
        assert.deepEqual(seen, [
            file + ' --version --json',
            ...(bad ? [] : [file + ' setup --json']),
        ]);
    } finally {
        server.close();
    }
}
try {
    for (const dir of [bin, env.HOME, env.CODEX_HOME, join(market, '.agents/plugins')])
        fs.mkdirSync(dir, { recursive: true, mode: 0o700 });
    if (process.argv[2] !== '--install')
        fs.cpSync(source, join(market, source), { recursive: true });
    fs.writeFileSync(
        join(market, '.agents/plugins/marketplace.json'),
        JSON.stringify({
            name: 'ent-local',
            plugins: [
                {
                    name,
                    source: { source: 'local', path: './' + source },
                    policy: { installation: 'AVAILABLE', authentication: 'ON_INSTALL' },
                    category: 'Productivity',
                },
            ],
        }),
    );
    const fixture = process.argv[2] === '--install' ? await installation(process.argv[3]) : null;
    const plugin = (...args) => execFileSync(host, ['plugin', ...args], { cwd, env });
    plugin('marketplace', 'add', market);
    plugin('add', name + '@ent-local');
    if (fixture) {
        try {
            await exercise(false, fixture);
        } finally {
            fixture.registry.close();
            fixture.other.close();
        }
    } else if (task) await exercise(false);
    else
        for (const bad of [false, true]) {
            fs.rmSync(calls, { force: true });
            const action = bad
                ? 'echo \'{"schemaVersion":2,"success":true,"data":{"version":"1.0.0"}}\''
                : 'exec ' + shellQuote(fs.realpathSync('crates/target/debug/macaron')) + ' "$@"';
            fs.writeFileSync(
                join(bin, 'macaron'),
                '#!/bin/sh\necho "$0 $*" >> ' + shellQuote(calls) + '\n' + action + '\n',
                { mode: 0o700 },
            );
            await exercise(bad);
            console.log(bad ? 'TEST-38 passed' : 'TEST-01 passed');
        }
} finally {
    fs.rmSync(root, { recursive: true, force: true });
}
