import { afterEach, expect, test, vi } from 'vitest';

import { type NotificationTarget, NotificationOpener } from './notification-opener';

afterEach(() => {
  vi.restoreAllMocks();
});

type Client = ConstructorParameters<typeof NotificationOpener>[0];

function core(accountId = 'account-me') {
  const sendMessage = vi.fn().mockResolvedValue(undefined);
  const markRead = vi.fn().mockResolvedValue(undefined);
  const switchAccount = vi.fn();
  const accounts: { account_id: string; user_id: string; needs_reauth?: boolean }[] = [
    { account_id: 'account-me', user_id: '@me:example.org' },
    { account_id: 'account-other', user_id: '@other:example.org' },
  ];
  const client = {
    session: accounts.find((account) => account.account_id === accountId),
    accounts,
    rpc: { messages: { send: sendMessage }, timeline: { markRead } },
    switchAccount,
  } as unknown as Client;
  switchAccount.mockImplementation((selectedId: string) => {
    client.session = accounts.find(
      (account) => account.account_id === selectedId
    ) as Client['session'];
    return Promise.resolve();
  });

  return { client, accounts, sendMessage, markRead, switchAccount };
}

function target(overrides: Partial<NotificationTarget> = {}): NotificationTarget {
  return {
    userId: '@me:example.org',
    roomId: '!room:example.org',
    eventId: '$event:example.org',
    ...overrides,
  };
}

test('opening an inactive account notification switches before navigating', async () => {
  const { client, switchAccount } = core();
  const open = vi.fn();

  await expect(
    new NotificationOpener(client).open(target({ userId: '@other:example.org' }), open)
  ).resolves.toBe('opened');

  expect(switchAccount).toHaveBeenCalledWith('account-other');
  expect(open).toHaveBeenCalledWith(
    '!room:example.org',
    '$event:example.org',
    expect.any(Function)
  );
  expect(switchAccount).toHaveBeenCalledBefore(open);
});

test('a notification for the active account opens without switching when a stale sign-in shares its user', async () => {
  const { client, accounts, switchAccount } = core();
  accounts.unshift({ account_id: 'account-stale', user_id: '@me:example.org', needs_reauth: true });
  const open = vi.fn();

  await expect(new NotificationOpener(client).open(target(), open)).resolves.toBe('opened');

  expect(switchAccount).not.toHaveBeenCalled();
  expect(open).toHaveBeenCalled();
});

test('a notification for an inactive account skips a stale sign-in of the same user', async () => {
  const { client, accounts, switchAccount } = core();
  accounts.unshift({
    account_id: 'account-stale',
    user_id: '@other:example.org',
    needs_reauth: true,
  });
  const open = vi.fn();

  await expect(
    new NotificationOpener(client).open(target({ userId: '@other:example.org' }), open)
  ).resolves.toBe('opened');

  expect(switchAccount).toHaveBeenCalledWith('account-other');
});

test('a notification whose account cannot be switched to stays on the current room', async () => {
  const { client, switchAccount } = core();
  switchAccount.mockRejectedValue(new Error('failed'));
  vi.spyOn(console, 'warn').mockImplementation(() => undefined);
  const open = vi.fn();

  await expect(
    new NotificationOpener(client).open(target({ userId: '@other:example.org' }), open)
  ).resolves.toBe('switch_failed');

  expect(open).not.toHaveBeenCalled();
});

test('a notification for an account that is gone opens nothing', async () => {
  const { client, switchAccount } = core();
  const open = vi.fn();

  await expect(
    new NotificationOpener(client).open(target({ userId: '@gone:example.org' }), open)
  ).resolves.toBe('unknown_account');

  expect(switchAccount).not.toHaveBeenCalled();
  expect(open).not.toHaveBeenCalled();
});

test('a switch that returns without selecting the account does not open a room', async () => {
  const { client, switchAccount } = core();
  switchAccount.mockResolvedValue(undefined);
  const open = vi.fn();

  await expect(
    new NotificationOpener(client).open(target({ userId: '@other:example.org' }), open)
  ).resolves.toBe('switch_failed');
  expect(open).not.toHaveBeenCalled();
});

test('a newer tap supersedes an older room lookup', async () => {
  const { client } = core();
  const opener = new NotificationOpener(client);
  const started = Promise.withResolvers<undefined>();
  const listed = Promise.withResolvers<undefined>();
  const navigated: string[] = [];
  const older = opener.open(
    target({ roomId: '!older:example.org' }),
    async (roomId, _eventId, isCurrent) => {
      started.resolve(undefined);
      await listed.promise;
      if (isCurrent()) navigated.push(roomId);
    }
  );
  await started.promise;
  await opener.open(target({ roomId: '!newer:example.org' }), (roomId, _eventId, isCurrent) => {
    if (isCurrent()) navigated.push(roomId);
  });
  listed.resolve(undefined);

  await expect(older).resolves.toBe('superseded');
  expect(navigated).toEqual(['!newer:example.org']);
});

test('a tap for the current account waits for an older account switch before selecting it', async () => {
  const { client, switchAccount } = core();
  const opener = new NotificationOpener(client);
  const started = Promise.withResolvers<undefined>();
  const switched = Promise.withResolvers<undefined>();
  switchAccount.mockImplementation(async (accountId: string) => {
    if (accountId === 'account-other') {
      started.resolve(undefined);
      await switched.promise;
    }
    client.session = client.accounts.find(
      (account) => account.account_id === accountId
    ) as Client['session'];
  });
  const openOld = vi.fn();
  const openNew = vi.fn();
  const older = opener.open(target({ userId: '@other:example.org' }), openOld);
  await started.promise;
  const newer = opener.open(target(), openNew);
  expect(switchAccount).toHaveBeenCalledTimes(1);
  switched.resolve(undefined);

  await expect(older).resolves.toBe('superseded');
  await expect(newer).resolves.toBe('opened');
  expect(switchAccount.mock.calls).toEqual([['account-other'], ['account-me']]);
  expect(openOld).not.toHaveBeenCalled();
  expect(openNew).toHaveBeenCalledOnce();
  expect(client.session?.account_id).toBe('account-me');
});

test.each(['cancel', 'account change'] as const)(
  '%s invalidates an in-flight room lookup',
  async (reason) => {
    const { client } = core();
    const opener = new NotificationOpener(client);
    const started = Promise.withResolvers<undefined>();
    const listed = Promise.withResolvers<undefined>();
    const navigate = vi.fn();
    const opening = opener.open(target(), async (_roomId, _eventId, isCurrent) => {
      started.resolve(undefined);
      await listed.promise;
      if (isCurrent()) navigate();
    });
    await started.promise;
    if (reason === 'cancel') opener.cancel();
    else client.session = client.accounts[1] as Client['session'];
    listed.resolve(undefined);

    await expect(opening).resolves.toBe('superseded');
    expect(navigate).not.toHaveBeenCalled();
  }
);

test('a failed older switch does not stop a newer tap from selecting its account', async () => {
  const { client, switchAccount } = core();
  const opener = new NotificationOpener(client);
  const started = Promise.withResolvers<undefined>();
  const switched = Promise.withResolvers<undefined>();
  switchAccount.mockImplementationOnce(async () => {
    started.resolve(undefined);
    await switched.promise;
    throw new Error('switch failed');
  });
  const open = vi.fn();
  const older = opener.open(target({ userId: '@other:example.org' }), vi.fn());
  await started.promise;
  const newer = opener.open(target(), open);
  switched.resolve(undefined);

  await expect(older).resolves.toBe('superseded');
  await expect(newer).resolves.toBe('opened');
  expect(open).toHaveBeenCalledOnce();
});
