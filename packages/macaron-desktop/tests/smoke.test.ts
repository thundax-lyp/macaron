import assert from 'node:assert/strict';
import test from 'node:test';

test('macaron-desktop loads its TypeScript entry point', async () => {
    const entry: object = await import('../src/index.ts');
    assert.equal(Object.prototype.toString.call(entry), '[object Module]');
});
