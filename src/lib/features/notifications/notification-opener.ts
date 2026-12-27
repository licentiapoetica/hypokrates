import type { CoreClient } from '#lib/core/client.svelte.js';

export interface NotificationTarget {
  userId: string;
  roomId: string;
  eventId: string | null;
}

type AccountSwitcher = Pick<CoreClient, 'session' | 'accounts' | 'switchAccount'>;

export async function selectNotificationAccount(
  core: AccountSwitcher,
  userId: string
): Promise<boolean> {
  const owned = core.accounts.filter((entry) => entry.user_id === userId);
  const account =
    owned.find((entry) => entry.account_id === core.session?.account_id) ??
    owned.find((entry) => !entry.needs_reauth) ??
    owned.at(0);
  if (account === undefined) return false;

  if (core.session?.account_id !== account.account_id) {
    await core.switchAccount(account.account_id);
  }
  if (core.session?.account_id !== account.account_id) {
    throw new Error('The notification account was not selected');
  }
  return true;
}

export type NotificationOpening = 'opened' | 'unknown_account' | 'switch_failed' | 'superseded';
export type NotificationOpen = (
  roomId: string,
  eventId: string | null,
  isCurrent: () => boolean
) => void | Promise<void>;

export class NotificationOpener {
  private generation = 0;
  private selecting: Promise<void> = Promise.resolve();

  constructor(private readonly core: AccountSwitcher) {}

  cancel(): void {
    this.generation += 1;
  }

  async open(target: NotificationTarget, open: NotificationOpen): Promise<NotificationOpening> {
    const generation = ++this.generation;
    const selecting = this.selecting.then(async () => {
      if (generation !== this.generation) return null;
      return (await selectNotificationAccount(this.core, target.userId)) ? this.core.session : null;
    });
    this.selecting = selecting.then(
      () => undefined,
      () => undefined
    );
    let session: AccountSwitcher['session'];
    try {
      session = await selecting;
    } catch (error) {
      if (generation !== this.generation) return 'superseded';
      console.warn('[hypokrates notifications] account not switched', error);
      return 'switch_failed';
    }
    if (generation !== this.generation) return 'superseded';
    if (session === null) return 'unknown_account';
    const isCurrent = (): boolean =>
      generation === this.generation &&
      this.core.session === session &&
      session.user_id === target.userId;
    if (!isCurrent()) return 'superseded';
    await open(target.roomId, target.eventId, isCurrent);
    return isCurrent() ? 'opened' : 'superseded';
  }
}
