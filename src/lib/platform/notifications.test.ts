// @vitest-environment happy-dom

import { afterEach, expect, test, vi } from 'vitest';

import { deliversWebPush, presentsInApp, pushPlatform } from './notifications';

afterEach(() => {
  vi.unstubAllGlobals();
});

test('a page with the Notification API presents in app', () => {
  // happy-dom has no Notification of its own.
  vi.stubGlobal('Notification', { permission: 'granted' });

  expect(presentsInApp()).toBe(true);
});

test('a browser without the Notification API presents nothing', () => {
  vi.stubGlobal('Notification', undefined);

  expect(presentsInApp()).toBe(false);
});

// Subscribing to the undefined `navigator.serviceWorker` is what crashed iOS.
test('a webview without a service worker takes no web push', () => {
  vi.stubGlobal('navigator', {});
  expect(deliversWebPush()).toBe(false);

  vi.stubGlobal('navigator', { serviceWorker: {} });
  vi.stubGlobal('PushManager', function PushManager() {});
  expect(deliversWebPush()).toBe(true);
});

test('Electron takes no web push even with the APIs present', () => {
  vi.stubGlobal('navigator', { serviceWorker: {} });
  vi.stubGlobal('PushManager', function PushManager() {});
  vi.stubGlobal('hypokratesElectron', {});

  expect(deliversWebPush()).toBe(false);
  expect(pushPlatform()).toBe('desktop');
});
