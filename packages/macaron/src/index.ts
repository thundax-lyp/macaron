#!/usr/bin/env node
import { readFileSync, realpathSync } from 'node:fs';
import { join } from 'node:path';
import process from 'node:process';
import { launch } from './launcher.ts';

if (process.argv[1] && realpathSync(process.argv[1]) === import.meta.filename) {
    const root = join(import.meta.dirname, '..');
    const { version } = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8'));
    try {
        const code = await launch(root, version, process.argv.slice(2));
        process.exit(code);
    } catch (error) {
        process.stderr.write('macaron: ' + String(error) + '\n');
        process.exit(1);
    }
}
