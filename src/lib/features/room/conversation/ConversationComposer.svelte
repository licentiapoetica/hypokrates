<script lang="ts">
  import type { ComponentProps } from 'svelte';

  import RoomComposer from '#lib/features/composer/RoomComposer.svelte';

  import type { Conversation } from './conversation.svelte.js';

  type ComposerProps = ComponentProps<typeof RoomComposer>;

  type Props = Omit<
    ComposerProps,
    | 'onSend'
    | 'onSendBotCommand'
    | 'onSendAttachment'
    | 'onSendGallery'
    | 'onSendSticker'
    | 'onCreatePoll'
    | 'onTyping'
    | 'onQuickReact'
    | 'context'
    | 'restoredContext'
    | 'onCancelContext'
    | 'onToggleSilentReply'
    | 'dismissedPreviews'
    | 'onDismissPreview'
    | 'loadLinkPreview'
    | 'publicRoom'
  > & {
    conversation: Conversation;
    onSend?: ComposerProps['onSend'];
  };

  let { conversation, onSend = conversation.sendMessage, ...rest }: Props = $props();

  let composer = $state<RoomComposer>();

  export function insertMention(userId: string, name: string): void {
    composer?.insertMention(userId, name);
  }
</script>

<RoomComposer
  bind:this={composer}
  {...rest}
  {onSend}
  onSendBotCommand={conversation.sendBotCommand}
  onSendAttachment={conversation.sendAttachment}
  onSendGallery={conversation.sendGallery}
  onSendSticker={conversation.sendSticker}
  onCreatePoll={conversation.createPoll}
  onTyping={conversation.setTyping}
  onQuickReact={conversation.quickReact}
  context={conversation.inlineEdit ? null : conversation.context}
  restoredContext={conversation.restored}
  onCancelContext={conversation.clearContext}
  onToggleSilentReply={conversation.toggleSilentReply}
  dismissedPreviews={conversation.dismissedPreviews}
  onDismissPreview={conversation.dismissPreview}
  loadLinkPreview={conversation.loadLinkPreview}
  publicRoom={conversation.publicRoom}
/>
