// @vitest-environment happy-dom

import { render, screen } from '@testing-library/svelte';
import { userEvent } from '@testing-library/user-event';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';

vi.mock('#lib/core/context.js');

import { core } from '#lib/core/__mocks__/context.js';

import CoreHealthBanner from './CoreHealthBanner.svelte';

const health = Object.assign(core, {
  crashed: null,
  superseded: false,
  storageInterrupted: false,
  unresponsive: false,
  localNetworkBlocked: null,
  sync: { state: 'offline' },
  retrySync: vi.fn(() => Promise.resolve()),
});

beforeEach(() => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
});

afterEach(() => {
  vi.useRealTimers();
  Object.assign(health, {
    sync: { state: 'offline' },
    tasks: [],
  });
  vi.clearAllMocks();
});

test('the banner says the app is offline and can retry', async () => {
  const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  render(CoreHealthBanner);
  await vi.advanceTimersByTimeAsync(5000);

  expect(screen.getByRole('alert')).toHaveTextContent('Offline. Check your network connection.');

  await user.click(screen.getByRole('button', { name: 'Retry' }));
  expect(health.retrySync).toHaveBeenCalledOnce();
});

test('a sync without responses says it is connecting after five seconds', async () => {
  Object.assign(health, { sync: { state: 'syncing' }, accountLocked: false });
  render(CoreHealthBanner);
  await vi.advanceTimersByTimeAsync(4000);
  expect(screen.queryByRole('alert')).toBeNull();

  await vi.advanceTimersByTimeAsync(1000);
  expect(screen.getByRole('alert')).toHaveTextContent('Connecting…');
});

test('a first sync listed in the alert list does not also read as connecting', async () => {
  Object.assign(health, {
    sync: { state: 'syncing' },
    accountLocked: false,
    tasks: [{ id: 1, kind: { type: 'first_sync' }, failure: null }],
  });
  render(CoreHealthBanner);
  await vi.advanceTimersByTimeAsync(5000);
  expect(screen.queryByRole('alert')).toBeNull();
});
