import { afterEach, expect, test, vi } from 'vitest';

import { parseRuntimeConfig } from '#lib/config/runtime-config.js';

import { appName, pageTitle } from './brand.js';
import { communityFeatures, privacyUrl, reportTarget, sourceUrl, supportRoom } from './links.js';
import { deviceDisplayName, oauthClientName, registrationEnabled } from './policy.js';

const build = vi.hoisted(() => ({ nightly: false }));
vi.mock('#lib/platform/build-channel.js', () => ({ isNightlyBuild: () => build.nightly }));
vi.mock('#lib/platform/diagnostics.js', () => ({ devicePlatformLabel: () => 'Android' }));

afterEach(() => {
  build.nightly = false;
  vi.clearAllMocks();
});

const hypokrates = parseRuntimeConfig({});
const acme = parseRuntimeConfig({
  branding: { appName: 'Acme' },
  links: { privacy: 'https://acme.example/privacy', supportRoom: '#help:acme.example' },
  hideCommunityLinks: true,
  auth: { disableRegistration: true },
});

test('an unbranded deployment is Hypokrates and links nowhere', () => {
  expect(appName(hypokrates)).toBe('Hypokrates');
  expect(pageTitle('Settings', hypokrates)).toBe('Settings - Hypokrates');
  expect(pageTitle('', hypokrates)).toBe('Hypokrates');
  expect(deviceDisplayName(hypokrates)).toBe('Hypokrates on Android');
  expect(privacyUrl(hypokrates)).toBeNull();
  expect(registrationEnabled(hypokrates)).toBe(true);
});

test('a branded deployment names itself everywhere', () => {
  expect(pageTitle('Settings', acme)).toBe('Settings - Acme');
  expect(pageTitle('Acme', acme)).toBe('Acme');
  expect(deviceDisplayName(acme)).toBe('Acme on Android');
  expect(oauthClientName(acme)).toBe('Acme');
  expect(privacyUrl(acme)).toBe('https://acme.example/privacy');
  expect(registrationEnabled(acme)).toBe(false);
});

test('hiding community links keeps the deployment support room', () => {
  expect(communityFeatures(acme)).toBe(false);
  expect(communityFeatures(hypokrates)).toBe(true);
  expect(sourceUrl(acme)).toBeNull();
  expect(supportRoom(acme)).toBe('#help:acme.example');
  expect(supportRoom(hypokrates)).toBeNull();
});

test('a problem is reported in the support room, else at the bug report link, else nowhere', () => {
  const bugReport = 'https://acme.example/bugs';
  expect(reportTarget(hypokrates)).toBeNull();
  expect(reportTarget(acme)).toEqual({ kind: 'room', room: '#help:acme.example' });
  expect(
    reportTarget(parseRuntimeConfig({ links: { supportRoom: '#help:acme.example', bugReport } }))
  ).toEqual({ kind: 'room', room: '#help:acme.example' });
  expect(reportTarget(parseRuntimeConfig({ links: { bugReport } }))).toEqual({
    kind: 'url',
    url: bugReport,
  });
});

test('a nightly build says so in the device name', () => {
  build.nightly = true;
  expect(deviceDisplayName(hypokrates)).toBe('Hypokrates (Nightly) on Android');
  expect(oauthClientName(hypokrates)).toBe('Hypokrates (Nightly)');
});
