<script lang="ts">
  import SpeakerHighIcon from 'phosphor-svelte/lib/SpeakerHighIcon';

  import { useCoreClient } from '#lib/core/context.js';
  import { byName } from '#lib/features/call/participant-keys.js';
  import { i18n } from '#lib/i18n.js';
  import Avatar from '#lib/ui/primitives/Avatar.svelte';

  const MAX_FACES = 6;

  interface Props {
    name: string;
    participants: readonly string[];
  }

  let { name, participants }: Props = $props();
  const core = useCoreClient();
  let faces = $derived(
    byName(participants, (userId) => core.profile(userId)?.display_name).slice(0, MAX_FACES)
  );
  let overflow = $derived(participants.length - faces.length);
</script>

<span class="space-voice">
  <strong>{name}</strong>
  <span
    class="voice"
    role="img"
    aria-label={i18n.t('nav.voiceLive', { count: participants.length })}
  >
    <SpeakerHighIcon aria-hidden="true" weight="fill" />
    {#each faces as userId (userId)}
      {@const profile = core.profile(userId)}
      <Avatar
        class="voice-face"
        src={profile?.avatar_url ?? null}
        name={profile?.display_name ?? userId}
        id={userId}
      />
    {/each}
    {#if overflow > 0}<span>+{overflow}</span>{/if}
  </span>
</span>

<style>
  .space-voice {
    display: grid;
    gap: var(--space-150);
  }

  strong {
    font-size: var(--font-size-label);
  }

  .voice {
    align-items: center;
    color: var(--surface-var-on-container);
    display: flex;
    gap: var(--space-100);
  }

  .voice > :global(svg) {
    flex: none;
    height: var(--size-x200);
    margin-inline-end: var(--space-050);
    width: var(--size-x200);
  }

  .voice :global(.avatar-root.voice-face) {
    --avatar-size: 1.5rem;

    flex: none;
  }
</style>
