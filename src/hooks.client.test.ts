// @vitest-environment happy-dom

import { afterEach, expect, test, vi } from 'vitest';

const updatedCheck = vi.hoisted(() => vi.fn<() => Promise<boolean>>());
vi.mock('$app/state', () => ({ updated: { check: updatedCheck } }));
vi.mock('#src/transport', () => ({
  CoreError: class CoreError extends Error {},
}));
vi.mock('#lib/model/model.js', () => ({
  loadModel: vi.fn(() => Promise.resolve()),
  ModelAssetError: class ModelAssetError extends Error {},
}));

afterEach(() => {
  vi.unstubAllEnvs();
  vi.unstubAllGlobals();
  sessionStorage.clear();
  vi.restoreAllMocks();
  vi.resetModules();
});

test('reloads on a global stale-import rejection only when the build is stale', async () => {
  const reload = vi.fn();
  vi.stubGlobal('location', { reload });
  vi.spyOn(Date, 'now').mockReturnValue(1_000_000);
  updatedCheck.mockResolvedValueOnce(false).mockResolvedValueOnce(true);

  await import('./hooks.client.js');
  const dispatch = (): void => {
    window.dispatchEvent(
      Object.assign(new Event('unhandledrejection', { cancelable: true }), {
        reason: new Error('Failed to fetch dynamically imported module'),
      })
    );
  };

  dispatch();
  await vi.waitFor(() => {
    expect(updatedCheck).toHaveBeenCalledOnce();
  });
  expect(reload).not.toHaveBeenCalled();

  dispatch();
  await vi.waitFor(() => {
    expect(reload).toHaveBeenCalledOnce();
  });
});

test('a model that fails to load is reported without stopping the app from starting', async () => {
  const failure = new Error('Load failed');
  const { loadModel } = await import('#lib/model/model.js');
  vi.mocked(loadModel).mockRejectedValueOnce(failure);
  const reported = vi.spyOn(console, 'error').mockImplementation(() => undefined);

  const { init } = await import('./hooks.client.js');

  await expect(init()).resolves.toBeUndefined();
  expect(reported).toHaveBeenCalledWith(expect.any(String), failure);
});

test('a failed compatibility import does not skip model initialization', async () => {
  const failure = new Error('Compatibility import failed');
  const compatibility = await import('#lib/platform/browser-compat.js');
  vi.spyOn(compatibility, 'installBrowserCompatibility').mockRejectedValueOnce(failure);
  const { loadModel } = await import('#lib/model/model.js');
  vi.mocked(loadModel).mockClear();
  const reported = vi.spyOn(console, 'error').mockImplementation(() => undefined);

  const { init } = await import('./hooks.client.js');

  await expect(init()).resolves.toBeUndefined();
  expect(loadModel).toHaveBeenCalledOnce();
  expect(reported).toHaveBeenCalledWith(expect.any(String), failure);
});
