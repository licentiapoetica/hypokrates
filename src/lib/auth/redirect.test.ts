import { afterEach, describe, expect, test, vi } from 'vitest';

import {
  callbackChannelName,
  createRedirectUri,
  redirectLoginType,
  scrubbedCallbackPath,
  nativeRedirectUri,
} from './redirect';

describe('redirect authentication', () => {
  test('classifies only complete OAuth and SSO responses', () => {
    expect(redirectLoginType('https://next.hypokrates.example/login?code=code&state=state')).toBe(
      'oidc'
    );
    expect(
      redirectLoginType('https://next.hypokrates.example/login?error=denied&state=state')
    ).toBe('oidc');
    expect(redirectLoginType('https://next.hypokrates.example/login?loginToken=token')).toBe('sso');
    expect(redirectLoginType('https://next.hypokrates.example/login?code=code')).toBeNull();
    expect(redirectLoginType('https://next.hypokrates.example/login?state=state')).toBeNull();
    expect(redirectLoginType('https://next.hypokrates.example/login?loginToken=')).toBeNull();
    expect(
      redirectLoginType('https://next.hypokrates.example/login?loginToken=one&loginToken=two')
    ).toBeNull();
    expect(
      redirectLoginType('https://next.hypokrates.example/login?code=code&error=denied&state=state')
    ).toBeNull();
    expect(redirectLoginType('not a URL')).toBeNull();
  });

  test('reads an MSC2964 fragment response', () => {
    expect(redirectLoginType('https://next.hypokrates.example/login#code=code&state=state')).toBe(
      'oidc'
    );
    expect(
      redirectLoginType('https://next.hypokrates.example/login#error=denied&state=state')
    ).toBe('oidc');
    expect(redirectLoginType('https://next.hypokrates.example/login#code=code')).toBeNull();
    expect(
      redirectLoginType('https://next.hypokrates.example/login?iss=server#code=code&state=state')
    ).toBe('oidc');
    expect(
      redirectLoginType('https://next.hypokrates.example/login?code=code&state=state#section')
    ).toBe('oidc');
  });

  test('adds a correlation value only to legacy SSO', () => {
    expect(createRedirectUri('sso', 'https://next.hypokrates.example/login', 'nonce')).toBe(
      'https://next.hypokrates.example/login?hypokrates_sso_state=nonce'
    );
    expect(createRedirectUri('oidc', 'https://next.hypokrates.example/login', 'nonce')).toBe(
      'https://next.hypokrates.example/login'
    );
    expect(createRedirectUri('oidc', 'io.github.licentiapoetica.hypokrates:/login', 'nonce')).toBe(
      'io.github.licentiapoetica.hypokrates:/login'
    );
  });

  describe('native callback URI forms', () => {
    afterEach(() => vi.unstubAllGlobals());

    test('stable keeps the v1 schemes', () => {
      vi.stubGlobal('__HYPOKRATES_STABLE__', true);
      expect(nativeRedirectUri('oidc')).toBe('io.github.licentiapoetica.hypokrates:/login');
      expect(nativeRedirectUri('sso')).toBe('hypokrates://login');
    });

    test('nightly and development use their own scheme', () => {
      vi.stubGlobal('__HYPOKRATES_STABLE__', false);
      expect(nativeRedirectUri('oidc')).toBe('io.github.licentiapoetica.hypokrates.next:/login');
      expect(nativeRedirectUri('sso')).toBe('io.github.licentiapoetica.hypokrates.next://login');
    });

    test.each([true, false])(
      'Electron uses the schemes its package registers (stable=%s)',
      (stable) => {
        vi.stubGlobal('__HYPOKRATES_STABLE__', stable);
        vi.stubGlobal('hypokratesElectron', {});
        expect(nativeRedirectUri('oidc')).toBe(
          stable
            ? 'io.github.licentiapoetica.hypokrates:/login'
            : 'io.github.licentiapoetica.hypokrates.next:/login'
        );
        expect(nativeRedirectUri('sso')).toBe(
          stable ? 'hypokrates://login' : 'io.github.licentiapoetica.hypokrates.next://login'
        );
      }
    );
  });

  test('uses protocol state to isolate callback channels', () => {
    expect(
      callbackChannelName('https://next.hypokrates.example/login?code=code&state=oauth', 'popup')
    ).toBe('hypokrates-auth-callback:oauth');
    expect(
      callbackChannelName('https://next.hypokrates.example/login#code=code&state=oauth', 'popup')
    ).toBe('hypokrates-auth-callback:oauth');
    expect(
      callbackChannelName(
        'https://next.hypokrates.example/login?hypokrates_sso_state=sso&loginToken=token',
        'popup'
      )
    ).toBe('hypokrates-auth-callback:sso');
  });

  test('removes credentials from the callback location', () => {
    expect(
      scrubbedCallbackPath('https://next.hypokrates.example/login?code=code&state=state#section')
    ).toBe('/login#section');
    expect(scrubbedCallbackPath('https://next.hypokrates.example/login?loginToken=token')).toBe(
      '/login'
    );
    expect(
      scrubbedCallbackPath('https://next.hypokrates.example/login#code=code&state=state')
    ).toBe('/login');
  });
});
