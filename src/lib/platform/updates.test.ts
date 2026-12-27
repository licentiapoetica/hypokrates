// @vitest-environment happy-dom

import { afterEach, beforeEach, expect, test, vi } from 'vitest';

beforeEach(() => {
  vi.stubEnv('VITE_APP_VERSION', '1.2.3');
  vi.stubEnv('VITE_UPDATE_FEED', 'https://updates.example/download');
});

afterEach(() => {
  vi.unstubAllEnvs();
  vi.unstubAllGlobals();
  vi.resetModules();
});

async function load() {
  return import('./updates');
}

test.each([
  ['1.2.3', '1.2.4', true],
  ['1.2.3', '1.2.3', false],
  ['1.2.3-nightly.261102101830.g1f8e484fbccb', '1.2.3-nightly.261102225045.g31a82d40d5f4', true],
  ['1.2.3', null, false],
])('a packaged desktop build on %s compares against %s', async (current, latest, newer) => {
  vi.stubEnv('VITE_APP_VERSION', current);
  vi.stubGlobal('hypokratesElectron', { latestVersion: () => Promise.resolve(latest) });

  const { checkForPackagedUpdate } = await load();

  await expect(checkForPackagedUpdate()).resolves.toBe(newer ? latest : null);
});

test.each([
  ['linux', false, true],
  ['darwin', false, false],
  ['win32', true, true],
])('desktop checks on %s with self updates %s are %s', async (platform, automatic, supported) => {
  vi.stubGlobal('hypokratesElectron', { platform });
  vi.stubGlobal('__HYPOKRATES_AUTO_UPDATE__', automatic);

  const { supportsDesktopUpdateChecks } = await load();

  expect(supportsDesktopUpdateChecks()).toBe(supported);
});
