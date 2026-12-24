// Node runs source tests directly. The compiled browser entry loads the emitted JS.
export type * from './client.js';
const extension = import.meta.url.endsWith('.ts') ? 'ts' : 'js';
export const { createClient, resolveRoute, authorized }: typeof import('./client.js') =
    await import(`./client.${extension}`);

export type * from './deploy_a.js';
export const { createAppDeploy, createWebDeploy, deployPrompt }: typeof import('./deploy_a.js') =
    await import(`./deploy_a.${extension}`);
export const { mountDeployPanel }: typeof import('./deploy_panel.js') = await import(
    `./deploy_panel.${extension}`
);
