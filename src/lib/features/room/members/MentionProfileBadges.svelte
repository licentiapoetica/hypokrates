<script lang="ts">
  import type { PronounView } from '#src/generated/protocol';

  import PronounPill from '#lib/ui/primitives/PronounPill.svelte';

  interface Props {
    pronouns: readonly PronounView[];
  }

  let { pronouns }: Props = $props();
</script>

{#if pronouns.length > 0}
  <PronounPill class="profile-pronoun-pill" {pronouns} showAll />
{/if}

<style>
  :global(.profile-pronoun-pill) {
    --pronoun-pill-ground: var(--profile-pronoun-ground, var(--profile-panel-ground));

    color: var(--profile-text-muted);
  }
</style>
