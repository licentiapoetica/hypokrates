import { commandErrorCode } from './command-error';
import { TransportDisconnectError } from './call-transport';

type Attribute = string | number | boolean;
type Attributes = Record<string, Attribute>;

const safeErrorNames = new Set([
  'AbortError',
  'Error',
  'NotAllowedError',
  'NotFoundError',
  'NotReadableError',
  'OperationError',
  'TimeoutError',
  'TypeError',
]);

const expectedDeviceErrors = new Set(['AbortError', 'NotAllowedError', 'NotFoundError']);

export const isExpectedDeviceError = (name: string): boolean => expectedDeviceErrors.has(name);

const safeCodes = new Set([
  'busy',
  'cancelled',
  'connect_failed',
  'disconnected',
  'failed',
  'invalid_request',
  'media_failed',
  'no_call_focus',
  'not_logged_in',
  'own-key-failed',
  'own-key-timeout',
  'permission_denied',
  'transport-not-connected',
  'unavailable',
  'unexpected',
]);

export const safeCallCode = (code: string): string => (safeCodes.has(code) ? code : 'unknown');

const safeMessages = new Map([
  ['e2ee-unsupported', 'code.e2ee-unsupported'],
  ['key-import-failed', 'code.key-import-failed'],
  ['native-transport-skipped', 'code.native-transport-skipped'],
  ['own-key-failed', 'code.own-key-failed'],
  ['own-key-timeout', 'code.own-key-timeout'],
  ['signaling-error', 'code.signaling-error'],
  ['transport-not-connected', 'code.transport-not-connected'],
]);

const errorCategory = (error: unknown): string => {
  if (error instanceof TransportDisconnectError) return `disconnect.${error.reason}`;
  if (error && typeof error === 'object') {
    const code = 'code' in error && typeof error.code === 'string' ? error.code : undefined;
    if (code && safeCodes.has(code)) return `code.${code}`;

    const detail = 'detail' in error && typeof error.detail === 'object' && error.detail;
    const detailCode =
      detail && 'code' in detail && typeof detail.code === 'string' ? detail.code : undefined;
    if (detailCode) return `code.${detailCode}`;
  }
  if (error instanceof Error) {
    const messageCategory = safeMessages.get(error.message);
    if (messageCategory) return messageCategory;
    if (safeErrorNames.has(error.name)) return `error.${error.name}`;
  }
  return 'error.unknown';
};

const logIdOf = (error: unknown): string | undefined => {
  if (!error || typeof error !== 'object' || !('detail' in error)) return undefined;
  const detail = error.detail;
  return detail &&
    typeof detail === 'object' &&
    'log_id' in detail &&
    typeof detail.log_id === 'string'
    ? detail.log_id
    : undefined;
};

const httpOf = (error: unknown): { status?: number; errcode?: string } => {
  if (!error || typeof error !== 'object' || !('detail' in error)) return {};
  const detail = error.detail as {
    report?: { http?: { status: unknown; errcode: unknown } | null };
  };
  const http = detail.report?.http;
  return {
    status: typeof http?.status === 'number' ? http.status : undefined,
    errcode: typeof http?.errcode === 'string' ? http.errcode : undefined,
  };
};

export type CallFailureDetail = {
  stage: string;
  cause: string;
  httpStatus?: number;
  httpErrcode?: string;
  logId?: string;
};

export type CallTimelineEntry = {
  at: number;
  stage: string;
  outcome: 'pending' | 'ok' | 'failed' | 'event' | 'error';
  ms?: number;
  stalled?: boolean;
  cause?: string;
  data?: Attributes;
};

const TIMELINE_LIMIT = 100;
const STALL_MS = 20_000;

export class CallTelemetry {
  readonly attemptId: string;
  readonly #failedStages = new WeakMap<object, string>();
  #failureDetail: CallFailureDetail | undefined;
  readonly #startedAt = Date.now();
  readonly #timeline: (CallTimelineEntry & { startedAt: number })[] = [];

  constructor() {
    this.attemptId = crypto.randomUUID();
  }

  async step<T>(stage: string, action: () => Promise<T>): Promise<T> {
    const entry = this.#record({ stage, outcome: 'pending' });
    const stall = setTimeout(() => {
      entry.stalled = true;
    }, STALL_MS);
    try {
      const result = await action();
      entry.outcome = 'ok';
      return result;
    } catch (error) {
      entry.outcome = 'failed';
      this.failure(stage, error);
      throw error;
    } finally {
      clearTimeout(stall);
      entry.ms = Date.now() - entry.startedAt;
    }
  }

  get timeline(): CallTimelineEntry[] {
    const now = Date.now();
    return this.#timeline.map(({ startedAt, ...entry }) =>
      entry.outcome === 'pending' ? { ...entry, ms: now - startedAt } : entry
    );
  }

  #record(entry: Omit<CallTimelineEntry, 'at'>): CallTimelineEntry & { startedAt: number } {
    const startedAt = Date.now();
    const recorded = { ...entry, at: startedAt - this.#startedAt, startedAt };
    this.#timeline.push(recorded);
    if (this.#timeline.length > TIMELINE_LIMIT) this.#timeline.shift();
    return recorded;
  }

  event(stage: string, attributes: Attributes = {}): void {
    this.#record({ stage, outcome: 'event', data: attributes });
  }

  failure(stage: string, error: unknown): void {
    if (error && typeof error === 'object') {
      if (this.#failedStages.has(error)) return;
      this.#failedStages.set(error, stage);
    }
    this.#record({ stage, outcome: 'error', cause: errorCategory(error) });
  }

  /** The call could not be joined or ended abnormally. Keeps the first real cause. */
  terminal(stage: string, error: unknown): void {
    this.failure(stage, error);
    const failedStage =
      (error !== null && typeof error === 'object' ? this.#failedStages.get(error) : undefined) ??
      stage;
    const http = httpOf(error);
    this.#failureDetail ??= {
      stage: failedStage,
      cause: commandErrorCode(error) ?? errorCategory(error),
      httpStatus: http.status,
      httpErrcode: http.errcode,
      logId: logIdOf(error),
    };
  }

  get failureDetail(): CallFailureDetail | undefined {
    return this.#failureDetail;
  }
}
