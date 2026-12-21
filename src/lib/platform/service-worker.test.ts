// @vitest-environment happy-dom

import { afterEach, expect, test, vi } from 'vitest';

afterEach(() => {
  vi.unstubAllGlobals();
  vi.resetModules();
});

async function load() {
  return import('./service-worker');
}

test('a page without service workers registers nothing and waits for nothing', async () => {
  vi.stubGlobal('navigator', {});

  const { activeServiceWorker, hostsServiceWorker } = await load();

  expect(hostsServiceWorker()).toBe(false);
  await expect(activeServiceWorker()).resolves.toBeUndefined();
});

test('the push path waits for the registration the layout has not made yet', async () => {
  const registration = { scope: '/' } as ServiceWorkerRegistration;
  const register = vi.fn().mockResolvedValue(registration);
  vi.stubGlobal('navigator', {
    serviceWorker: { register, ready: Promise.resolve(registration) },
  });

  const { activeServiceWorker } = await load();

  await expect(activeServiceWorker()).resolves.toBe(registration);
  expect(register).toHaveBeenCalledOnce();
});

test('a failed registration resolves rather than hanging on ready', async () => {
  const register = vi.fn().mockRejectedValue(new Error('boom'));
  vi.stubGlobal('navigator', {
    serviceWorker: { register, ready: new Promise<never>(() => undefined) },
  });

  const { activeServiceWorker } = await load();

  await expect(activeServiceWorker()).resolves.toBeUndefined();
});

test('concurrent callers share one registration', async () => {
  const registration = { scope: '/' } as ServiceWorkerRegistration;
  const register = vi.fn().mockResolvedValue(registration);
  vi.stubGlobal('navigator', {
    serviceWorker: { register, ready: Promise.resolve(registration) },
  });

  const { activeServiceWorker, registerServiceWorker } = await load();

  await Promise.all([registerServiceWorker(), activeServiceWorker(), activeServiceWorker()]);

  expect(register).toHaveBeenCalledOnce();
});
