// Isolated stdio fixture. Only the test's phase and root are supplied.
import { readFileSync } from 'node:fs';
import { createInterface } from 'node:readline';
const { step, path } = JSON.parse(readFileSync(process.env.CODEX_HOME + '/sample.json'));
const rows = (step < 2 ? ['a'] : ['a', 'b']).map((id) => ({
    id,
    projectId: 'p',
    source: 'cli',
    updatedAt: 7,
    status: { type: 'idle' },
    turns: [],
    historyMode: 'paginated',
}));
if (step === 5) rows.length = 0;
if (step === 6) rows.shift();
if (step === 7) rows[0].projectId = null;
if (step === 8) rows[0].attachedToThreadId = 'parent';
const page = (data) => ({ data, nextCursor: null });
for await (const line of createInterface({ input: process.stdin })) {
    const { id, method, params } = JSON.parse(line);
    if (method === 'initialized') continue;
    const content = [
        {
            type: 'text',
            text: step === 4 && params?.threadId === 'b' ? 'plain' : 'password=SYNTHETIC',
        },
    ];
    if ((params?.threadId === 'b' && step === 2) || step === 3)
        content.push({ type: 'localImage', path: path + '/blocked.png' });
    const items = [
        { type: 'userMessage', id: 'u', content },
        { type: 'agentMessage', id: 'v', text: step === 0 ? 'first' : 'second' },
    ];
    const result = {
        initialize: { userAgent: 'sample/0.180.0' },
        'project/list': page([{ id: 'p', name: 'sample', updatedAt: 1, roots: [{ path }] }]),
        'thread/list': page(params?.archived ? [] : rows),
        'thread/read': { thread: rows.find((r) => r.id === params?.threadId) },
        'thread/attachment/list': page([]),
        'thread/turns/list': page([{ id: 't', status: 'completed', items }]),
        'thread/items/list': page(items.map((item) => ({ item, turnId: 't' }))),
    }[method];
    if (!result) process.exit(1);
    console.log(JSON.stringify({ id, result }));
}
