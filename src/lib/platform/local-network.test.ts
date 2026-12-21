import { afterEach, expect, test, vi } from 'vitest';

import {
  isLocalNetworkHost,
  LocalNetworkBlockedError,
  localNetworkDenied,
  withLocalNetworkAccess,
} from './local-network';

afterEach(() => {
  vi.unstubAllGlobals();
});

test('a denial under any permission name counts', async () => {
  const query = vi.fn(({ name }: { name: string }) =>
    name === 'local-network-access'
      ? Promise.resolve({ state: 'denied' })
      : Promise.reject(new TypeError(`unknown permission ${name}`))
  );
  vi.stubGlobal('navigator', { permissions: { query } });

  expect(await localNetworkDenied()).toBe(true);
});

test('a browser without the permission reports nothing denied', async () => {
  vi.stubGlobal('navigator', {
    permissions: { query: () => Promise.reject(new TypeError('unknown permission')) },
  });
  expect(await localNetworkDenied()).toBe(false);

  vi.stubGlobal('navigator', {});
  expect(await localNetworkDenied()).toBe(false);
});

test.each([
  ['192.168.1.20', true],
  ['10.0.0.5', true],
  ['172.16.0.1', true],
  ['172.32.0.1', false],
  ['127.0.0.1', true],
  ['169.254.1.1', true],
  ['[::1]', true],
  ['[fd00::1]', true],
  ['localhost', true],
  ['sfu.local', true],
  ['sfu.example.org', false],
  ['8.8.8.8', false],
])('%s is local network: %s', (host, expected) => {
  expect(isLocalNetworkHost(host)).toBe(expected);
});

test('a failed connect to a private call server probes the origin and retries once when granted', async () => {
  const fetchMock = vi.fn().mockResolvedValue({});
  vi.stubGlobal('fetch', fetchMock);
  const connect = vi.fn().mockRejectedValueOnce(new Error('connect')).mockResolvedValue(undefined);

  await withLocalNetworkAccess('wss://192.168.1.20:7880', connect);

  expect(fetchMock).toHaveBeenCalledWith(new URL('https://192.168.1.20:7880'), {
    mode: 'no-cors',
  });
  expect(connect).toHaveBeenCalledTimes(2);
});

test('a private call server that stays blocked reports the local network', async () => {
  vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('blocked')));
  const connect = vi.fn().mockRejectedValue(new Error('connect'));

  await expect(withLocalNetworkAccess('wss://sfu.local', connect)).rejects.toEqual(
    new LocalNetworkBlockedError('sfu.local')
  );
  expect(connect).toHaveBeenCalledOnce();
});

test('a public call server is never probed', async () => {
  const fetchMock = vi.fn();
  vi.stubGlobal('fetch', fetchMock);
  const failure = new Error('connect');
  const connect = vi.fn().mockRejectedValue(failure);

  await expect(withLocalNetworkAccess('wss://sfu.example.org', connect)).rejects.toBe(failure);
  expect(fetchMock).not.toHaveBeenCalled();
  expect(connect).toHaveBeenCalledOnce();
});
