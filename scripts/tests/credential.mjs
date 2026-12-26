// CFG-02 isolated Chromium. Only the Rust fixture passes synthetic inputs via stdin.
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { setTimeout as delay } from 'node:timers/promises';
import { join } from 'node:path';

const [url, grant, action, value] = JSON.parse(
    await Array.fromAsync(process.stdin.setEncoding('utf8')).then((parts) => parts.join('')),
);
const chrome = spawn(
    process.env.MACARON_HEADLESS_SHELL,
    [
        '--headless',
        '--use-mock-keychain',
        '--no-proxy-server',
        '--disable-features=HttpsFirstBalancedModeAutoEnable,PasswordManagerOnboarding',
        '--no-first-run',
        '--disable-background-networking',
        '--disable-sync',
        '--remote-debugging-pipe',
        '--user-data-dir=' + join(process.env.HOME, 'profile'),
    ],
    { stdio: ['ignore', 'ignore', 'ignore', 'pipe', 'pipe'] },
);
const timer = setTimeout(() => chrome.kill('SIGKILL'), 15000);
const pending = new Map();
let seq = 0,
    tail = '',
    sessionId,
    confirmations = 0,
    logged = false;
function call(method, params = {}) {
    const id = ++seq;
    return new Promise((resolve, reject) => {
        pending.set(id, { resolve, reject });
        chrome.stdio[3].write(JSON.stringify({ method, params, id, sessionId }) + '\0');
    });
}
chrome.stdio[4].setEncoding('utf8').on('data', (data) => {
    const frames = (tail + data).split('\0');
    tail = frames.pop();
    for (const frame of frames) {
        const msg = JSON.parse(frame);
        if (msg.method === 'Page.javascriptDialogOpening') {
            confirmations++;
            void call('Page.handleJavaScriptDialog', { accept: true });
        }
        if (msg.method === 'Runtime.consoleAPICalled') logged = true;
        const waiter = pending.get(msg.id);
        if (waiter) {
            pending.delete(msg.id);
            if (msg.error) waiter.reject(Error('protocol'));
            else waiter.resolve(msg.result);
        }
    }
});
async function evaluate(expression) {
    const result = await call('Runtime.evaluate', {
        expression,
        returnByValue: true,
        awaitPromise: true,
    });
    if (result.exceptionDetails) throw Error('page');
    return result.result.value;
}
async function until(expression) {
    for (let n = 0; n < 200; n++) {
        if (await evaluate(expression)) return;
        await delay(25);
    }
    throw Error('timeout');
}
try {
    const { targetId } = await call('Target.createTarget', { url: 'about:blank' });
    ({ sessionId } = await call('Target.attachToTarget', { targetId, flatten: true }));
    await call('Page.enable');
    await call('Runtime.enable');
    await call('Page.navigate', { url });
    await until('document.readyState==="complete" && document.querySelector("input")!==null');
    await evaluate(
        'document.querySelector("input").value=' +
            JSON.stringify(grant) +
            ';document.querySelector("button").click()',
    );
    await until('!document.querySelectorAll("button")[1].hidden');
    if (
        !(await evaluate(
            `(async()=> (await fetch('/authorize',{method:'POST',headers:{Authorization:'Bearer '+${JSON.stringify(grant)},'X-Session':'a'.repeat(64),'X-Target':document.getElementById('target').textContent}})).status===403)()`,
        ))
    )
        throw Error('grant');
    if (
        action === 'revoke' &&
        !(await evaluate(
            'document.querySelector("label").hidden && document.querySelector("#reuse").hidden',
        ))
    )
        throw Error('scope');
    const pack = action === 'pack' || action === 'packCancel';
    const cancel = action === 'cancel' || action === 'packCancel';
    if (
        pack &&
        !(await evaluate(
            'document.querySelector("button").textContent==="创建独立加密包" && document.body.innerText.includes("不会更改仓库凭证")',
        ))
    )
        throw Error('package scope');
    if (action === 'create' || pack) {
        await evaluate(`document.querySelector("input").value=${JSON.stringify(value)};
            document.querySelector('section input[type=password]').value=${JSON.stringify(value)};
            document.querySelector("button").click()`);
        await until('document.querySelector("[role=status]").textContent.includes("另存确认")');
        await evaluate('document.querySelector("section input[type=checkbox]").click()');
    }
    await evaluate(
        'document.querySelector("input").value=' +
            JSON.stringify(value) +
            ';document.querySelectorAll("button")[' +
            (cancel
                ? 1
                : pack || action === 'create' || action === 'remember'
                  ? 0
                  : ['update', 'cancel', 'reuse', 'revoke'].indexOf(action)) +
            '].click()',
    );
    await until(
        'document.querySelector("[role=status]").textContent.includes("' +
            (cancel ? '已取消' : '已提交') +
            '")',
    );
    if (
        logged ||
        confirmations !== (cancel ? 0 : 1) ||
        !(await evaluate(
            `!localStorage.length && !sessionStorage.length && !document.cookie && !document.querySelector('input').value && !document.body.innerText.includes(${JSON.stringify(value)}) && !document.body.innerText.includes(${JSON.stringify(grant)})`,
        ))
    )
        throw Error('privacy');
    process.exitCode = 0;
} catch {
    process.exitCode = 1;
} finally {
    if (chrome.exitCode === null && !chrome.signalCode) {
        const closed = once(chrome, 'exit');
        chrome.kill();
        await closed;
    }
    clearTimeout(timer);
}
