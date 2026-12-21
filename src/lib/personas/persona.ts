import type { TimelineItemView } from '#src/generated/protocol';

export function senderDisplayName(
  item: Pick<TimelineItemView, 'per_message_profile' | 'sender_name' | 'sender'>
): string | null {
  // eslint-disable-next-line no-restricted-properties -- resolves it
  return item.per_message_profile?.display_name ?? item.sender_name ?? item.sender;
}
