<script lang="ts">
  import PlayIcon from 'phosphor-svelte/lib/PlayIcon';

  import type { UrlPreviewView } from '#src/generated/protocol';

  import { i18n } from '#lib/i18n.js';
  import { preferences } from '#lib/settings/preferences.svelte.js';

  import LinkPreviewCard from './LinkPreviewCard.svelte';
  import { hasRoomMediaPreviews, useRoomMediaPreviews } from './room-media-previews.svelte.js';
  import {
    loadYoutubeDetails,
    youtubePlayerUrl,
    youtubeThumbnailUrl,
    type YoutubeDetails,
    type YoutubeVideo,
  } from './youtube';

  interface Props {
    url: string;
    video: YoutubeVideo;
    encrypted: boolean | null;
    bundled?: UrlPreviewView | null;
  }

  let { url, video, encrypted, bundled = null }: Props = $props();
  const roomMedia = hasRoomMediaPreviews() ? useRoomMediaPreviews() : null;
  let id = $derived(video.id);
  let details = $state<YoutubeDetails | 'unplayable' | null>(null);
  let playing = $state(false);

  // Asking YouTube tells it which video this device was shown, so encrypted rooms opt in.
  let contactsYoutube = $derived(encrypted === false || preferences.encryptedYoutubeDetails);
  let thumbnail = $derived(
    contactsYoutube && !(roomMedia?.hidden ?? false) ? youtubeThumbnailUrl(id) : null
  );
  let known = $derived(details === 'unplayable' ? null : details);
  let title = $derived(known?.title ?? bundled?.title ?? url);

  $effect(() => {
    if (!contactsYoutube) {
      details = null;
      return;
    }
    let cancelled = false;
    void loadYoutubeDetails(id).then((result) => {
      if (!cancelled) details = result;
    });
    return () => {
      cancelled = true;
    };
  });
</script>

{#if details === 'unplayable' && !playing}
  <LinkPreviewCard {url} {encrypted} {bundled} />
{:else}
  <div class={['youtube-embed', { compact: preferences.compactEmbeds && !playing }]}>
    <a class="youtube-header" href={url} target="_blank" rel="external noopener noreferrer">
      <span class="youtube-site" dir="auto">{known?.author ?? 'YouTube'}</span>
      <span class="youtube-title" dir="auto" {title}>{title}</span>
    </a>
    <div class="youtube-player">
      {#if playing}
        <!-- YouTube refuses to play without a referrer. The sandbox keeps it from navigating the app. -->
        <iframe
          src={youtubePlayerUrl(video)}
          {title}
          allow="autoplay; encrypted-media; fullscreen; picture-in-picture"
          sandbox="allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox allow-presentation"
          referrerpolicy="strict-origin-when-cross-origin"
          allowfullscreen
        ></iframe>
      {:else}
        <button
          type="button"
          class="youtube-poster"
          aria-label={i18n.t('timeline.playVideo', { name: title })}
          onclick={() => (playing = true)}
        >
          {#if thumbnail}
            <img src={thumbnail} alt="" loading="lazy" referrerpolicy="no-referrer" />
          {/if}
          <span class="youtube-play" aria-hidden="true"><PlayIcon /></span>
        </button>
      {/if}
    </div>
  </div>
{/if}

<style>
  .youtube-embed {
    background: var(--surface-container);
    border: var(--border-width) solid var(--surface-container-line);
    border-radius: var(--radius);
    color: var(--surface-on-container);
    display: flex;
    flex-direction: column;
    margin-top: var(--space-100);
    max-width: 100%;
    overflow: hidden;
    width: 40rem;
  }

  .youtube-header {
    color: inherit;
    display: flex;
    flex-direction: column;
    gap: var(--space-100);
    padding: var(--space-200) var(--space-250);
    text-decoration: none;
  }

  .youtube-site {
    color: var(--surface-var-on-container);
    font-size: var(--font-size-small);
    text-transform: uppercase;
  }

  .youtube-title {
    font-weight: var(--font-weight-medium);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .youtube-header:hover .youtube-title {
    text-decoration: underline;
  }

  .youtube-player {
    aspect-ratio: 16 / 9;
    background: var(--surface-var-container);
    position: relative;
    width: 100%;
  }

  .youtube-player iframe,
  .youtube-poster {
    border: 0;
    height: 100%;
    inset: 0;
    position: absolute;
    width: 100%;
  }

  .youtube-poster {
    background: none;
    cursor: pointer;
    padding: 0;
  }

  .youtube-poster img {
    display: block;
    height: 100%;
    object-fit: cover;
    width: 100%;
  }

  .youtube-play {
    align-items: center;
    background: var(--surface-container);
    border-radius: 50%;
    box-shadow: var(--shadow-float);
    color: var(--surface-on-container);
    display: flex;
    /* stylelint-disable-next-line csstools/use-logical -- centred, so the same in both directions */
    left: 50%;
    padding: var(--space-200);
    position: absolute;
    top: 50%;
    transform: translate(-50%, -50%);
  }

  .youtube-play :global(svg) {
    height: var(--icon-size-medium);
    width: var(--icon-size-medium);
  }

  .compact .youtube-play {
    padding: var(--space-100);
  }

  .youtube-poster:hover .youtube-play,
  .youtube-poster:focus-visible .youtube-play {
    background: var(--primary-main);
    color: var(--primary-on-main);
  }

  .youtube-embed.compact {
    align-items: center;
    flex-direction: row-reverse;
    width: var(--timeline-media-max);
  }

  .compact .youtube-header {
    flex: 1;
    min-width: 0;
  }

  .compact .youtube-player {
    aspect-ratio: 16 / 9;
    border-radius: var(--radius);
    flex: 0 0 8rem;
    margin: var(--space-200);
    overflow: hidden;
  }
</style>
