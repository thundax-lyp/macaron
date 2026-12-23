import { rm } from 'node:fs/promises';

for (const name of ['macaron', 'macaron-app', 'macaron-web']) {
    const output = new URL(`../../packages/${name}/dist`, import.meta.url);
    await rm(output, { recursive: true, force: true });
}
