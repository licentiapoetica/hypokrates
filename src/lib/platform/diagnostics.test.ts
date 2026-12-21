import { describe, expect, it } from 'vitest';

import { issueEnvironment, webDeviceLabel, webPlatformLabel } from './diagnostics.js';

const MAC_FIREFOX =
  'Mozilla/5.0 (Macintosh; Intel Mac OS X 10.15; rv:142.0) Gecko/20100101 Firefox/142.0';
const ANDROID_CHROME =
  'Mozilla/5.0 (Linux; Android 15; Pixel 9) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Mobile Safari/537.36';

describe('webPlatformLabel', () => {
  it('omits the architecture when there are no client hints', () => {
    expect(webPlatformLabel(MAC_FIREFOX, undefined)).toBe('macOS');
  });

  it('reports the architecture when client hints provide one', () => {
    expect(webPlatformLabel(MAC_FIREFOX, 'arm 64-bit')).toBe('macOS (arm 64-bit)');
  });

  it('matches Android before Linux', () => {
    expect(webPlatformLabel(ANDROID_CHROME, undefined)).toBe('Android');
  });

  it('falls back on an unrecognised user agent', () => {
    expect(webPlatformLabel('Mozilla/5.0 (Unknown)', undefined)).toBe('unknown');
  });
});

describe('webDeviceLabel', () => {
  it('names the browser and its system', () => {
    expect(webDeviceLabel(MAC_FIREFOX)).toBe('Firefox for macOS');
    expect(webDeviceLabel(ANDROID_CHROME)).toBe('Chrome for Android');
  });

  it('falls back to Web for an unknown agent', () => {
    expect(webDeviceLabel('Mozilla/5.0 (Unknown)')).toBe('Web');
  });
});

describe('issueEnvironment', () => {
  it('names the OS, browser and Hypokrates version', () => {
    const info = issueEnvironment('linux 6.9 (x86_64)').split('\n');
    expect(info[0]).toBe('- OS: linux 6.9 (x86_64)');
    expect(info[1]).toBe(`- Browser: ${navigator.userAgent}`);
    expect(info[2]).toMatch(/^- Hypokrates: v/);
  });

  it('adds the homeserver last', () => {
    const info = issueEnvironment('linux', 'example.org').split('\n');
    expect(info.slice(3)).toEqual(['- Homeserver: example.org']);
  });
});
