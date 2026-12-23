<script lang="ts">
  import type { UrlPreviewView } from '#src/generated/protocol';

  import { preferences } from '#lib/settings/preferences.svelte.js';

  import LinkPreviewCard from './LinkPreviewCard.svelte';
  import { parseYoutubeLink } from './youtube';
  import YoutubeEmbed from './YoutubeEmbed.svelte';

  interface Props {
    url: string;
    encrypted: boolean | null;
    bundled?: UrlPreviewView | null;
  }

  let { url, encrypted, bundled = null }: Props = $props();
  let video = $derived(preferences.youtubeEmbeds ? parseYoutubeLink(url) : null);
</script>

{#if video}
  {#key url}
    <YoutubeEmbed {url} {video} {encrypted} {bundled} />
  {/key}
{:else}
  <LinkPreviewCard {url} {encrypted} {bundled} />
{/if}
