import type { PushHistoryEntry } from '#lib/notifications/push-history.js';
import { clearPushHistory, pushHistory } from '#lib/notifications/room-names.js';

export async function loadPushHistory(): Promise<PushHistoryEntry[]> {
  return [...(await pushHistory())].reverse();
}

export async function forgetPushHistory(): Promise<void> {
  await clearPushHistory();
}
