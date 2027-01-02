// Run from the repo root with ENT_HOST pointing to the official standalone Codex binary.
import pkg from '../../packages/macaron/package.json' with { type: 'json' };
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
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
async function exercise(bad) {
    const inputs = [];
    const server = createServer(async (req, res) => {
        let body = '';
        for await (const chunk of req) body += chunk;
        inputs.push(JSON.parse(body).input);
        const item =
            inputs.length === 1
                ? {
                      type: 'function_call',
                      name: 'exec_command',
                      call_id: 'entry',
                      arguments: JSON.stringify({ cmd, login: false, yield_time_ms: 25000 }),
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
    const plugin = (...args) => execFileSync(host, ['plugin', ...args], { cwd, env });
    plugin('marketplace', 'add', market);
    plugin('add', name + '@ent-local');
    if (task) await exercise(false);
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
