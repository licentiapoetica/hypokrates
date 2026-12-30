<script lang="ts">
  import XIcon from 'phosphor-svelte/lib/XIcon';

  import { imageMimeFromUrl } from '#lib/features/room/media/link-preview.js';
  import {
    hasRoomMediaPreviews,
    useRoomMediaPreviews,
  } from '#lib/features/room/media/room-media-previews.svelte.js';
  import {
    loadYoutubeDetails,
    parseYoutubeLink,
    youtubeThumbnailUrl,
    type YoutubeDetails,
  } from '#lib/features/room/media/youtube.js';
  import { i18n } from '#lib/i18n.js';
  import { preferences } from '#lib/settings/preferences.svelte.js';
  import MediaImage from '#lib/ui/MediaImage.svelte';
  import IconButton from '#lib/ui/primitives/IconButton.svelte';
  import Spinner from '#lib/ui/primitives/Spinner.svelte';
  import type { UrlPreviewView } from '#src/generated/protocol';

  const LOADING_DELAY_MS = 200;

  interface Props {
    url: string;
    encrypted: boolean | null;
    onDismiss: (url: string) => void;
    loadLinkPreview?: (url: string) => Promise<UrlPreviewView | null>;
  }

  let { url, encrypted, onDismiss, loadLinkPreview }: Props = $props();
  const roomMedia = hasRoomMediaPreviews() ? useRoomMediaPreviews() : null;

  let loading = $state(false);
  let preview = $state.raw<UrlPreviewView | null>(null);
  let details = $state.raw<YoutubeDetails | null>(null);

  // The same rule as the embed in the timeline: encrypted rooms opt in to asking YouTube.
  let videoId = $derived(
    preferences.youtubeEmbeds && (encrypted === false || preferences.encryptedYoutubeDetails)
      ? (parseYoutubeLink(url)?.id ?? null)
      : null
  );
  let mediaHidden = $derived(roomMedia?.hidden ?? false);
  let site = $derived(details ? (details.author ?? 'YouTube') : (preview?.site_name ?? null));
  let title = $derived(details?.title ?? preview?.title ?? preview?.description ?? null);

  $effect(() => {
    const wanted = url;
    const video = videoId;
    let active = true;
    preview = null;
    details = null;
    const timer = setTimeout(() => (loading = true), LOADING_DELAY_MS);
    const requests = [
      loadLinkPreview?.(wanted).then((result) => {
        if (active) preview = result;
      }),
      video === null
        ? undefined
        : loadYoutubeDetails(video).then((result) => {
            if (active) details = result === 'unplayable' ? null : result;
          }),
    ];
    void Promise.allSettled(requests).then(() => {
      if (!active) return;
      clearTimeout(timer);
      loading = false;
    });
    return () => {
      active = false;
      clearTimeout(timer);
      loading = false;
    };
  });
</script>

<li class="preview">
  {#if !mediaHidden && details && videoId !== null}
    <img
      class="preview-thumbnail"
      src={youtubeThumbnailUrl(videoId)}
      alt=""
      referrerpolicy="no-referrer"
    />
  {:else if !mediaHidden && preview?.image}
    <span class="preview-thumbnail">
      <MediaImage
        class="composer-link-preview-image"
        source={preview.image}
        alt=""
        width={80}
        height={48}
        intrinsicWidth={preview.image_width}
        intrinsicHeight={preview.image_height}
        mime={preview.image_mime ?? imageMimeFromUrl(url)}
      />
    </span>
  {/if}
  <span class="preview-text">
    {#if site}<span class="preview-line" dir="auto">{site}</span>{/if}
    {#if title}<span class="preview-line preview-title" dir="auto" {title}>{title}</span>{/if}
    <span class="preview-line">{url}</span>
  </span>
  <span class="preview-status" role="status">
    {#if loading}
      <Spinner small />
      {i18n.t('composer.loadingLinkPreview')}
    {/if}
  </span>
  <IconButton
    size="small"
    variant="ghost"
    label={i18n.t('composer.skipLinkPreview', { url })}
    onclick={() => onDismiss(url)}
  >
    <XIcon />
  </IconButton>
</li>

<style>
  .preview {
    align-items: center;
    display: flex;
    gap: var(--space-200);
    min-width: 0;
  }

  .preview-thumbnail {
    border-radius: var(--radius);
    flex: 0 0 5rem;
    height: 3rem;
    object-fit: cover;
    overflow: hidden;
    width: 5rem;
  }

  .preview-thumbnail :global(.composer-link-preview-image) {
    display: block;
    height: 100%;
    object-fit: cover;
    width: 100%;
  }

  .preview-text {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
  }

  .preview-line {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .preview-title {
    color: var(--surface-on-container);
    font-weight: var(--font-weight-medium);
  }

  .preview-status:not(:empty) {
    align-items: center;
    display: inline-flex;
    gap: var(--space-100);
  }

  .preview-status:empty {
    position: absolute;
  }
</style>
