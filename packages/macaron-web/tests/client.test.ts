import assert from 'node:assert/strict';
import test from 'node:test';
import { createClient, resolveRoute } from '../src/index.ts';
import type { Authorization, Operation, RpcRequest, Methods, ItemResult } from '../src/index.ts';

const methods: Methods = {
    testStorage: 'storage.test',
    previewConfig: 'config.preview',
    saveConfig: 'config.commit',
    cancelConfig: 'config.cancel',
    preferences: 'prefs.get',
    updatePreferences: 'prefs.put',
    candidates: 'project.list',
    bind: 'project.bind',
    createDirectory: 'directory.create',
    previewRestore: 'restore.plan',
    versions: 'version.list',
    decide: 'version.select',
    search: 'archive.search',
    readPage: 'archive.page',
    taskResult: 'task.get',
    environment: 'env.get',
    difference: 'sync.diff',
    capacity: 'storage.size',
};
const grants = Object.keys(methods) as Operation[];
const item: ItemResult = {
    operationId: 'op',
    logicalThreadId: 'selected',
    sourceRevision: 'v2',
    outcome: 'partial',
    reasonCode: 'context_pending',
    verification: { contextStatus: 'preparing', listed: true, opened: false },
};
function fixture(auth: Authorization = { scope: 'service', grants }) {
    const records = { selected: 'v1', protected: 'v1' };
    const calls: RpcRequest[] = [];
    const client = createClient(
        async (request) => {
            calls.push(structuredClone(request));
            const { id, method, params } = request;
            if (method === 'version.select') {
                for (const key of params.selected as (keyof typeof records)[]) records[key] = 'v2';
            }
            if (method === 'env.get') return { jsonrpc: '2.0', id, error: { message: 'secret' } };
            if (method === 'storage.size') return { jsonrpc: '2.0', id: 0, result: 'secret' };
            if (method === 'project.bind') throw Error('secret');
            return { jsonrpc: '2.0', id, result: structuredClone(item) };
        },
        methods,
        auth,
    );
    return { client, calls, records };
}

test('ENT-01-03 routes dispatch once and preserve explicit selection', async () => {
    const { client, calls, records } = fixture();
    const cases: [string, Operation, string][] = [
        ['configuration', 'testStorage', 'storage.test'],
        ['projects', 'candidates', 'project.list'],
        ['restore', 'previewRestore', 'restore.plan'],
        ['history', 'readPage', 'archive.page'],
        ['diagnostics', 'taskResult', 'task.get'],
        ['conflicts', 'decide', 'version.select'],
    ];
    for (const [i, [route, operation, method]] of cases.entries()) {
        const params = { selected: ['selected'], revision: 'v2' };
        const id = i + 1;
        assert.equal(resolveRoute(route), route);
        assert.deepEqual(await client.request(route, operation, structuredClone(params)), {
            kind: 'response',
            route,
            operation,
            id,
            result: item,
        });
        assert.equal(calls.length, id);
        assert.deepEqual(calls[i], { jsonrpc: '2.0', id, method, params });
        assert.deepEqual(records, {
            selected: operation === 'decide' ? 'v2' : 'v1',
            protected: 'v1',
        });
    }
});

test('denied writes, unknown routes and mismatched operations never reach transport', async () => {
    const { client, calls } = fixture({ scope: 'service', grants: ['candidates', 'bind'] });
    for (const path of ['missing', 'constructor', '__proto__', 'history'])
        assert.deepEqual(await client.request(path, 'bind', {}), { kind: 'denied' });
    assert.deepEqual(await client.request('projects', 'createDirectory', {}), { kind: 'denied' });
    assert.deepEqual(calls, []);
});

test('temporary authorization remains configuration-only even with excess grants', async () => {
    const { client, calls } = fixture({ scope: 'configuration', grants });
    assert.equal((await client.request('configuration', 'saveConfig', {})).kind, 'response');
    for (const [route, op] of [
        ['conflicts', 'decide'],
        ['restore', 'previewRestore'],
    ] as const)
        assert.deepEqual(await client.request(route, op, {}), { kind: 'denied' });
    assert.equal(calls.length, 1);
});

test('redacted errors and invalid responses preserve the last observation', async () => {
    const { client } = fixture();
    const previous = await client.request('diagnostics', 'taskResult', {});
    assert.deepEqual(await client.request('diagnostics', 'environment', {}), { kind: 'rpcError' });
    assert.deepEqual(await client.request('diagnostics', 'capacity', {}), {
        kind: 'invalidResponse',
    });
    assert.deepEqual(client.state(), { connection: 'connected', lastResponse: previous });
});

test('lost write replies freeze the connection without replay', async () => {
    const { client, calls } = fixture();
    const previous = await client.request('diagnostics', 'taskResult', {});
    for (let i = 0; i < 2; i++) {
        assert.deepEqual(await client.request('projects', 'bind', {}), { kind: 'disconnected' });
        assert.deepEqual(client.state(), { connection: 'disconnected', lastResponse: previous });
    }
    assert.equal(calls.filter((c) => c.method === 'project.bind').length, 1);
});

test('late responses cannot replace the last observation after disconnect', async () => {
    const { client } = fixture();
    const pending = client.request('projects', 'candidates', {});
    client.disconnect();
    assert.deepEqual(await pending, { kind: 'disconnected' });
    assert.equal(client.state().lastResponse, undefined);
});

test('disconnect settles outstanding writes even without a transport response', async () => {
    const client = createClient(() => new Promise(() => {}), methods, { scope: 'service', grants });
    const pending = client.request('projects', 'bind', {});
    client.disconnect();
    assert.deepEqual(await pending, { kind: 'disconnected' });
    assert.equal(client.state().lastResponse, undefined);
});
