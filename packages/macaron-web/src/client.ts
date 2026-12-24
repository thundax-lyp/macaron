// Local operation keys determine permissions. Only the adapter chooses wire names.
const pages = {
    configuration: ['testStorage', 'previewConfig', 'saveConfig', 'cancelConfig'],
    projects: ['preferences', 'updatePreferences', 'candidates', 'bind', 'createDirectory'],
    restore: ['previewRestore'],
    conflicts: ['versions', 'decide'],
    history: ['search', 'readPage'],
    diagnostics: ['taskResult', 'environment', 'difference', 'capacity'],
} as const;
export type Route = keyof typeof pages;
export type Operation = (typeof pages)[Route][number];
export type Methods = Readonly<Record<Operation, string>>;
export type Authorization = {
    scope: 'configuration' | 'service';
    grants: readonly Operation[];
};

export function resolveRoute(path: string): Route | undefined {
    return Object.hasOwn(pages, path) ? (path as Route) : undefined;
}

export function authorized(auth: Authorization, route: string, operation: Operation): boolean {
    const page = resolveRoute(route);
    return (
        page !== undefined &&
        (auth.scope === 'service' ||
            (auth.scope === 'configuration' && page === 'configuration')) &&
        pages[page].some((key) => key === operation) &&
        auth.grants.includes(operation)
    );
}

export interface RpcRequest {
    jsonrpc: '2.0';
    id: number;
    method: string;
    params: Record<string, unknown>;
}
export type Transport = (request: RpcRequest) => Promise<unknown>;

export interface Verification {
    archiveVerified?: boolean;
    contextStatus: 'notRequested' | 'preparing' | 'prepared' | 'unknown' | 'blocked';
    listed?: boolean;
    opened?: boolean;
    contextVerified?: boolean;
}
export interface ItemResult {
    operationId: string;
    logicalThreadId: string;
    sourceRevision: string;
    targetThreadId?: string;
    outcome: 'success' | 'partial' | 'rejected' | 'failed' | 'unknown' | 'pending';
    reasonCode?: string;
    verification: Verification;
}

// The adapter owns capability-specific payloads. A response alone proves no task outcome.
export interface Response {
    kind: 'response';
    route: Route;
    operation: Operation;
    id: number;
    result: unknown;
}
export type Reply = Response | { kind: 'denied' | 'disconnected' | 'rpcError' | 'invalidResponse' };
export interface ClientState {
    connection: 'connected' | 'disconnected';
    lastResponse?: Response;
}

export function createClient(send: Transport, methods: Methods, auth: Authorization) {
    let id = 0;
    let connected = true;
    let lastResponse: Response | undefined;
    const pending = new Set<() => void>();

    function disconnect() {
        connected = false;
        for (const finish of pending) finish();
        pending.clear();
    }

    async function request(
        path: string,
        operation: Operation,
        params: RpcRequest['params'],
    ): Promise<Reply> {
        const route = resolveRoute(path);
        if (!route || !authorized(auth, route, operation)) return { kind: 'denied' };
        if (!connected) return { kind: 'disconnected' };
        const method = methods[operation];
        if (typeof method !== 'string' || !method.trim()) return { kind: 'denied' };
        const current = ++id;
        let reply: unknown;
        let finish!: () => void;
        const closed = new Promise<void>((resolve) => {
            finish = resolve;
        });
        pending.add(finish);
        try {
            reply = await Promise.race([
                closed,
                send({ jsonrpc: '2.0', id: current, method, params }),
            ]);
        } catch {
            disconnect();
            return { kind: 'disconnected' };
        } finally {
            pending.delete(finish);
        }
        if (!connected) return { kind: 'disconnected' };
        if (
            !reply ||
            typeof reply !== 'object' ||
            !('jsonrpc' in reply) ||
            reply.jsonrpc !== '2.0' ||
            !('id' in reply) ||
            reply.id !== current
        )
            return { kind: 'invalidResponse' };
        if ('error' in reply) return { kind: 'rpcError' };
        if (!('result' in reply) || reply.result === undefined) return { kind: 'invalidResponse' };
        const response: Response = {
            kind: 'response',
            route,
            operation,
            id: current,
            result: reply.result,
        };
        if (!lastResponse || current > lastResponse.id) lastResponse = structuredClone(response);
        return response;
    }

    return {
        request,
        disconnect,
        state(): ClientState {
            return {
                connection: connected ? 'connected' : 'disconnected',
                lastResponse: structuredClone(lastResponse),
            };
        },
    };
}
