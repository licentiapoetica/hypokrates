import { readFileSync } from 'node:fs';
import { expect, test } from 'vitest';

import { deepLinksIn, deepLinkSchemes } from './deep-links';

test.each([
  [
    'io.github.licentiapoetica.hypokrates',
    'stable',
    ['io.github.licentiapoetica.hypokrates', 'hypokrates', 'matrix'],
  ],
  [
    'io.github.licentiapoetica.hypokrates.sandboxed',
    'stable',
    ['io.github.licentiapoetica.hypokrates', 'hypokrates', 'matrix'],
  ],
  [
    'io.github.licentiapoetica.hypokrates.next.nightly',
    'nightly',
    ['io.github.licentiapoetica.hypokrates.next', 'matrix'],
  ],
  [
    'io.github.licentiapoetica.hypokrates.next',
    'nightly',
    ['io.github.licentiapoetica.hypokrates.next', 'matrix'],
  ],
])('%s matches the %s packaged schemes', (identifier, flavor, expected) => {
  const schemes = deepLinkSchemes(identifier);
  expect(schemes).toEqual(expected);
  const config = readFileSync(
    new URL(`../electron-builder.${flavor}.yml`, import.meta.url),
    'utf8'
  );
  const protocol = config.match(/schemes:\n((?: {6}- .+\n?)+)/)?.[1] ?? '';
  const packagedSchemes = [...protocol.matchAll(/^ {6}- (.+)$/gm)].map((match) => match[1]);
  expect(schemes).toEqual(packagedSchemes);
});

test('extracts OIDC and SSO callbacks from argv', () => {
  const callbacks = [
    'io.github.licentiapoetica.hypokrates.next:/login?code=a&state=b',
    'io.github.licentiapoetica.hypokrates.next://login?loginToken=c',
  ];
  expect(
    deepLinksIn(
      ['/opt/Hypokrates Nightly/hypokrates-nightly', '--flag', ...callbacks],
      deepLinkSchemes('io.github.licentiapoetica.hypokrates.next.nightly')
    )
  ).toEqual(callbacks);
});

test('matches schemes case-insensitively and preserves callback parameters', () => {
  const callback =
    'IO.GITHUB.LICENTIAPOETICA.HYPOKRATES.NEXT:/login?code=CaseSensitive&state=a%2Fb';
  expect(
    deepLinksIn([callback], deepLinkSchemes('io.github.licentiapoetica.hypokrates.next.nightly'))
  ).toEqual([callback]);
});

test('rejects invalid URLs and other flavors', () => {
  const argv = [
    'hypokrates://login?loginToken=a',
    'io.github.licentiapoetica.hypokrates:/login?code=b&state=c',
    'io.github.licentiapoetica.hypokrates.next:/login?code=d&state=e',
    'io.github.licentiapoetica.hypokrates.sandboxed:/login',
    'io.github.licentiapoetica.hypokrates.next.nightly:/login',
    'sable-app://app',
    'https://sable.moe',
    '--url=hypokrates://login',
    'hypokrates://[invalid',
  ];
  expect(deepLinksIn(argv, deepLinkSchemes('io.github.licentiapoetica.hypokrates'))).toEqual(
    argv.slice(0, 2)
  );
  expect(
    deepLinksIn(argv, deepLinkSchemes('io.github.licentiapoetica.hypokrates.next.nightly'))
  ).toEqual([argv[2]]);
});

test('accepts incoming Matrix URIs and permalink URLs', () => {
  const urls = [
    'matrix:u/alice:example.org',
    'https://matrix.to/#/!room:example.org/$event?via=example.org',
    'https://link.sable.moe/#/!room:example.org/$event?via=example.org',
  ];
  expect(deepLinksIn(urls, deepLinkSchemes('io.github.licentiapoetica.hypokrates'))).toEqual(urls);
  expect(
    deepLinksIn(
      [
        'https://matrix.to.evil/#/!room:example.org',
        'https://matrix.to/',
        'https://link.sable.moe.evil/#/!room:example.org',
        'https://link.sable.moe/',
      ],
      ['matrix']
    )
  ).toEqual([]);
});
