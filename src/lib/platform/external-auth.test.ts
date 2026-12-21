import { beforeEach, describe, expect, test, vi } from 'vitest';

const native = vi.hoisted(() => ({
  electronBridge: vi.fn(),
}));

vi.mock('./electron', () => ({ electronBridge: native.electronBridge }));

import { openExternalAuthUrl, openExternalAuthWindow, openSystemAuthUrl } from './external-auth';

beforeEach(() => {
  vi.clearAllMocks();
  native.electronBridge.mockReturnValue(undefined);
});

describe('authentication browsers', () => {
  test('opens the Electron system browser through its bridge', async () => {
    const openAuthInSystemBrowser = vi.fn().mockResolvedValue(undefined);
    native.electronBridge.mockReturnValue({ openAuthInSystemBrowser });
    await openSystemAuthUrl('https://auth.example.org/authorize');
    expect(openAuthInSystemBrowser).toHaveBeenCalledExactlyOnceWith(
      'https://auth.example.org/authorize'
    );
  });

  test.each(['file:///etc/passwd', 'javascript:alert(1)'])(
    'rejects system auth URL %s',
    async (url) => {
      const openAuthInSystemBrowser = vi.fn();
      native.electronBridge.mockReturnValue({ openAuthInSystemBrowser });
      await expect(openSystemAuthUrl(url)).rejects.toThrow('HTTP');
      expect(openAuthInSystemBrowser).not.toHaveBeenCalled();
    }
  );

  test('reserves a web popup synchronously and closes it after cross-origin navigation', async () => {
    const popup = { location: { replace: vi.fn() }, close: vi.fn() };
    const open = vi.fn(() => popup);
    vi.stubGlobal('window', { open });
    try {
      const browser = openExternalAuthWindow('approval');
      expect(open).toHaveBeenCalledExactlyOnceWith(
        'about:blank',
        'approval',
        'popup,width=520,height=720'
      );
      await browser?.navigate('https://auth.example.org/device');
      expect(popup.location.replace).toHaveBeenCalledWith('https://auth.example.org/device');
      await browser?.close();
      expect(popup.close).toHaveBeenCalledOnce();
    } finally {
      vi.unstubAllGlobals();
    }
  });

  test('reports blocked popups', async () => {
    vi.stubGlobal('window', { open: () => null });
    try {
      expect(openExternalAuthWindow('approval')).toBeNull();
      await expect(openExternalAuthUrl('https://auth.example.org/device')).rejects.toThrow(
        'blocked'
      );
    } finally {
      vi.unstubAllGlobals();
    }
  });

  test('opens Electron pages in the system browser', async () => {
    const bridge = { openAuthInSystemBrowser: vi.fn().mockResolvedValue(undefined) };
    native.electronBridge.mockReturnValue(bridge);
    const browser = openExternalAuthWindow('approval');
    if (!browser) throw new Error('Browser was not created');
    await expect(browser.navigate('https://auth.example.org/device')).resolves.toBeUndefined();
    expect(bridge.openAuthInSystemBrowser).toHaveBeenCalledExactlyOnceWith(
      'https://auth.example.org/device'
    );
    await browser.close();
  });
});
