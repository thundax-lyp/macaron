// Node runs source tests directly. The compiled browser entry loads the emitted JS.
export type * from './client.js';
const extension = import.meta.url.endsWith('.ts') ? 'ts' : 'js';
export const { createClient, resolveRoute, authorized }: typeof import('./client.js') =
    await import(`./client.${extension}`);
