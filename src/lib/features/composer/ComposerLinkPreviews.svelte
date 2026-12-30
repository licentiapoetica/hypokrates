<script lang="ts">
  import type { ComponentProps } from 'svelte';

  import { i18n } from '#lib/i18n.js';

  import ComposerLinkPreview from './ComposerLinkPreview.svelte';

  type Props = Omit<ComponentProps<typeof ComposerLinkPreview>, 'url'> & {
    urls: readonly string[];
  };

  let { urls, ...rest }: Props = $props();
</script>

<ul class="previews" aria-label={i18n.t('composer.linkPreviews')}>
  {#each urls as url (url)}
    <ComposerLinkPreview {url} {...rest} />
  {/each}
</ul>

<style>
  .previews {
    border-bottom: var(--border-width) solid var(--surface-container-line);
    color: var(--surface-var-on-container);
    display: flex;
    flex-direction: column;
    font-size: var(--font-size-small);
    gap: var(--space-100);
    list-style: none;
    margin: 0 var(--space-150);
    padding: var(--space-100) 0;
  }
</style>
