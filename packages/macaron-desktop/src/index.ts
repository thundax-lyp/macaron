import type { createLifecycle } from './lifecycle.js';

interface App {
    on(event: 'before-quit', listener: (event: { preventDefault(): void }) => void): unknown;
    on(event: 'window-all-closed', listener: () => void): unknown;
}

/**
 * Main process, before creating windows:
 * const life = createLifecycle({ executable, ready, disconnect: client.disconnect,
 *     quit: () => app.quit(), report });
 * registerLifecycle(app, life, report);
 * await life.track(new BrowserWindow());
 * // Inside the controlled IPC handler, await the final write result:
 * return life.request(() => writeAndWaitForCompletion(input));
 */
export function registerLifecycle(
    app: App,
    life: ReturnType<typeof createLifecycle>,
    report: (error: unknown) => void,
) {
    const stop = () => void life.close().catch(report);
    app.on('window-all-closed', stop);
    app.on('before-quit', (event) => {
        if (!life.canQuit()) {
            event.preventDefault();
            stop();
        }
    });
}
