import { expect, test } from 'vitest';

import { parseShellAction, shellActionUrl } from './shell-action-types';

test('round-trips every action through its url', () => {
  for (const action of [
    { kind: 'settings' },
    { kind: 'search' },
    { kind: 'account', accountId: 'a b/c%d' },
  ] as const) {
    expect(
      parseShellAction(shellActionUrl('io.github.licentiapoetica.hypokrates.next', action))
    ).toEqual(action);
  }
});

test('ignores links that are not shell actions', () => {
  expect(parseShellAction('matrix:r/room:example.org')).toBeNull();
  expect(parseShellAction('https://action/settings')).toBeNull();
  expect(parseShellAction('io.github.licentiapoetica.hypokrates.next://action/unknown')).toBeNull();
  expect(
    parseShellAction('io.github.licentiapoetica.hypokrates.next://action/settings/extra')
  ).toBeNull();
  expect(parseShellAction('io.github.licentiapoetica.hypokrates.next://action/account')).toBeNull();
  expect(
    parseShellAction('io.github.licentiapoetica.hypokrates.next://action/account/%E0%A4%A')
  ).toBeNull();
  expect(parseShellAction('not a url')).toBeNull();
});
