import { afterEach, expect, test, vi } from 'vitest';
import type { WorkerMessage } from './protocol';

const { setPanicHandler, init } = vi.hoisted(() => ({
  setPanicHandler: vi.fn<(callback: (message: string) => void) => void>(),
  init: vi.fn(() => Promise.resolve({ memory: new WebAssembly.Memory({ initial: 1 }) })),
}));
vi.mock('#src/generated/wasm/hypokrates_wasm.js', () => ({
  default: init,
  HypokratesCore: class {
    subscribeEvents() {}
  },
  setPanicHandler,
  setLogHandler: vi.fn(),
  setLogCapture: vi.fn(),
  setLogFilter: vi.fn(),
}));
vi.mock('#lib/platform/session-storage.js', () => ({}));
vi.mock('./store-ownership', () => ({ claimStore: () => Promise.resolve() }));
vi.mock('./adaptive-fetch', () => ({ installFirefoxFetchLimit: vi.fn() }));
vi.mock('./request-deadline', () => ({ installRequestDeadline: vi.fn() }));

afterEach(() => {
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
  vi.useRealTimers();
});

test('the Rust panic callback captures wasm frames synchronously inside the worker', async () => {
  vi.useFakeTimers();
  const worker = Object.assign(new EventTarget(), {
    location: new URL('https://hypokrates.test/core.worker.js'),
    close: vi.fn(),
    onconnect: null as ((event: { ports: MessagePort[] }) => void) | null,
  });
  vi.stubGlobal('self', worker);
  const compile = vi.spyOn(WebAssembly, 'compileStreaming');
  vi.stubGlobal('fetch', vi.fn());
  await import('./core.worker');
  await vi.waitFor(() => {
    expect(setPanicHandler).toHaveBeenCalledOnce();
  });
  const postMessage = vi.fn();
  worker.onconnect?.({ ports: [{ postMessage, start: vi.fn() } as unknown as MessagePort] });

  const callback = setPanicHandler.mock.calls[0][0];
  // A wasm import keeps the panic callback on a real wasm stack.
  const caller = new WebAssembly.Instance(
    new WebAssembly.Module(
      new Uint8Array([
        0, 97, 115, 109, 1, 0, 0, 0, 1, 4, 1, 96, 0, 0, 2, 7, 1, 1, 109, 1, 102, 0, 0, 3, 2, 1, 0,
        7, 7, 1, 3, 114, 117, 110, 0, 1, 10, 6, 1, 4, 0, 16, 0, 11,
      ])
    ),
    {
      m: {
        f: () => {
          callback('Rust panic');
        },
      },
    }
  );
  (caller.exports.run as () => void)();

  const [{ panic }] = postMessage.mock.calls[0] as [Extract<WorkerMessage, { panic: unknown }>];
  expect(panic.message).toBe('Rust panic');
  expect(panic.stack).toContain('wasm-function[1]');
  expect(init).toHaveBeenCalledExactlyOnceWith();
  expect(compile).not.toHaveBeenCalled();
  expect(fetch).not.toHaveBeenCalled();
});
