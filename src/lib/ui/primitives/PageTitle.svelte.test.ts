// @vitest-environment happy-dom

import { render } from '@testing-library/svelte';
import { expect, test } from 'vitest';

import PageTitle from './PageTitle.svelte';

test('updates the title without replacing its place in the stack', async () => {
  const room = render(PageTitle, { title: 'General' });
  const settings = render(PageTitle, { title: 'Account' });

  await room.rerender({ title: 'General (1)' });
  expect(document.title).toBe('Account - Hypokrates');

  await settings.rerender({ title: 'Appearance' });
  expect(document.title).toBe('Appearance - Hypokrates');

  settings.unmount();
  expect(document.title).toBe('General (1) - Hypokrates');
});

test('does not restore a page that unmounted below the current page', () => {
  document.title = 'Hypokrates';
  const outgoing = render(PageTitle, { title: 'Account' });
  const incoming = render(PageTitle, { title: 'Appearance' });

  outgoing.unmount();
  expect(document.title).toBe('Appearance - Hypokrates');

  incoming.unmount();
  expect(document.title).toBe('Hypokrates');
});

test('tracks pages with identical titles independently', () => {
  document.title = 'General - Hypokrates';
  const first = render(PageTitle, { title: 'Settings' });
  const second = render(PageTitle, { title: 'Settings' });

  first.unmount();
  expect(document.title).toBe('Settings - Hypokrates');

  second.unmount();
  expect(document.title).toBe('General - Hypokrates');
});
