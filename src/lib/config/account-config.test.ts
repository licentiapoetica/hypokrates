import { expect, test } from 'vitest';
import { accountConfigUrl, mergeAccountConfig, parseAccountConfig } from './account-config.js';
import { parseRuntimeConfig } from './runtime-config.js';

test('uses the Matrix domain origin, preserving ports', () => {
  expect(accountConfigUrl('example.org:8448')).toBe(
    'https://example.org:8448/.well-known/hypokrates'
  );
  expect(accountConfigUrl('https://example.org/api/')).toBe(
    'https://example.org/.well-known/hypokrates'
  );
  expect(accountConfigUrl('http://example.org')).toBeNull();
  expect(accountConfigUrl('https://user:pass@example.org')).toBeNull();
});

test('filters account fields and resolves asset URLs', () => {
  expect(
    parseAccountConfig(
      {
        branding: { logoUrl: '/logo.svg', themeUrl: 'theme.json', darkThemeUrl: '/dark.json' },
        settingsLocked: {
          hour24Clock: true,
          pushGatewayUrl: 'https://push.example.org',
          closeToTray: true,
        },
        disableAccountSwitcher: true,
        pushNotificationDetails: {},
      },
      'https://example.org/.well-known/hypokrates'
    )
  ).toEqual({
    branding: {
      logoUrl: 'https://example.org/logo.svg',
      themeUrl: 'https://example.org/.well-known/theme.json',
      darkThemeUrl: 'https://example.org/dark.json',
    },
    settingsLocked: { hour24Clock: true },
  });
});

test('preserves omitted fields and accepts false overrides', () => {
  const base = parseRuntimeConfig({
    branding: { appName: 'Local' },
    hideCommunityLinks: true,
    auth: { disableRegistration: true },
    settingsLocked: { urlPreviews: false },
  });
  const account = parseAccountConfig(
    {
      branding: { appName: 42 },
      hideCommunityLinks: false,
      auth: { disableRegistration: false },
      settingsLocked: { urlPreviews: true },
    },
    'https://example.org/.well-known/hypokrates'
  );
  const merged = mergeAccountConfig(base, account);
  expect(merged.branding.appName).toBe('Local');
  expect(merged.hideCommunityLinks).toBe(false);
  expect(merged.auth.disableRegistration).toBe(true);
  expect(merged.settingsLocked.urlPreviews).toBe(false);
  expect(parseAccountConfig([], 'https://example.org')).toBeNull();
});

test('an account theme replaces the deployment light and dark themes', () => {
  const base = parseRuntimeConfig({
    branding: { lightThemeUrl: '/light.hypokrates.css', darkThemeUrl: '/dark.hypokrates.css' },
  });
  const source = 'https://example.org/.well-known/hypokrates';
  const themed = mergeAccountConfig(
    base,
    parseAccountConfig({ branding: { themeUrl: '/a.css' } }, source)
  );
  expect(themed.branding).toMatchObject({
    themeUrl: 'https://example.org/a.css',
    lightThemeUrl: null,
    darkThemeUrl: null,
  });
  const unthemed = mergeAccountConfig(
    base,
    parseAccountConfig({ branding: { appName: 'A' } }, source)
  );
  expect(unthemed.branding.darkThemeUrl).toBe('/dark.hypokrates.css');
});
