<script lang="ts">
  import { mediaViewerState } from '#lib/ui/media/media-viewer-state.svelte.ts';
  import MediaViewer from '#lib/ui/media/MediaViewer.svelte';
  import TooltipProvider from '#lib/ui/primitives/TooltipProvider.svelte';
  import AccountSwitcher from './AccountSwitcher.svelte';

  let { inVoice = false }: { inVoice?: boolean } = $props();
</script>

<TooltipProvider>
  <AccountSwitcher mode="desktop" {inVoice} />
  {#if mediaViewerState.eventId}
    <MediaViewer />
  {/if}
</TooltipProvider>
