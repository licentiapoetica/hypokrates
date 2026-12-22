<script lang="ts">
  import EyeSlashIcon from 'phosphor-svelte/lib/EyeSlashIcon';
  import { i18n } from '#lib/i18n.js';
  import Tooltip from '#lib/ui/primitives/Tooltip.svelte';

  interface Props {
    reason?: string | null;
    name?: string;
    onreveal: () => void;
  }

  let { reason = null, name = '', onreveal }: Props = $props();
  const reasonId = $props.id();
  let label = $derived(
    name ? i18n.t('timeline.revealImage', { name }) : i18n.t('timeline.revealImageUnnamed')
  );

  function stopPress(event: PointerEvent): void {
    event.stopPropagation();
  }
</script>

<Tooltip label={reason ? `${reason} — ${label}` : label} multiline={!!reason}>
  {#snippet trigger({ props })}
    <div class="media-image-spoiler-container">
      <button
        {...props}
        type="button"
        class="media-image-spoiler"
        aria-label={label}
        aria-describedby={reasonId}
        onclick={(event) => {
          event.preventDefault();
          event.stopPropagation();
          onreveal();
        }}
        onpointerdown={stopPress}
        onpointermove={stopPress}
        onpointerup={stopPress}
      >
        <span class="media-image-spoiler-chip">
          <EyeSlashIcon aria-hidden="true" />
          <span class="media-image-spoiler-copy">
            <span id={reasonId}>{reason || i18n.t('composer.spoiler')}</span>
            <span class="media-image-spoiler-hint">{i18n.t('timeline.revealImageUnnamed')}</span>
          </span>
        </span>
      </button>
    </div>
  {/snippet}
</Tooltip>

<style>
  .media-image-spoiler-container {
    container-type: size;
    inset: 0;
    pointer-events: none;
    position: absolute;
  }

  .media-image-spoiler {
    align-items: center;
    background: none;
    border: 0;
    color: var(--media-on-scrim);
    cursor: pointer;
    display: flex;
    font: inherit;
    inset: 0;
    justify-content: center;
    padding: var(--space-100);
    pointer-events: auto;
    position: absolute;
  }

  .media-image-spoiler-chip {
    align-items: center;
    background: var(--media-scrim);
    border-radius: var(--radius-pill);
    box-shadow: var(--shadow-float);
    display: flex;
    font-size: var(--font-size-small);
    gap: var(--space-100);
    max-width: calc(100% - var(--space-200));
    padding: var(--space-200) var(--space-300);
    text-align: start;
  }

  .media-image-spoiler-chip :global(svg) {
    flex: none;
    height: var(--icon-size-medium);
    width: var(--icon-size-medium);
  }

  .media-image-spoiler-copy {
    display: flex;
    flex-direction: column;
    gap: var(--space-050);
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .media-image-spoiler-copy > span:first-child {
    -webkit-box-orient: vertical;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
  }

  .media-image-spoiler-hint {
    font-size: var(--font-size-x-small);
  }

  @container (height < 5.5rem) {
    .media-image-spoiler-hint {
      display: none;
    }

    .media-image-spoiler .media-image-spoiler-chip {
      padding-block: var(--space-100);
    }

    .media-image-spoiler-copy > span:first-child {
      -webkit-line-clamp: 1;
      line-clamp: 1;
    }
  }

  @container (height < 3.25rem) or (width < 6rem) {
    .media-image-spoiler-copy {
      display: none;
    }

    .media-image-spoiler .media-image-spoiler-chip {
      padding: var(--space-050);
    }

    .media-image-spoiler .media-image-spoiler-chip :global(svg) {
      height: min(var(--icon-size-medium), 100cqmin - 3 * var(--space-100));
      width: min(var(--icon-size-medium), 100cqmin - 3 * var(--space-100));
    }
  }

  @container (height < 2rem) {
    .media-image-spoiler,
    .media-image-spoiler .media-image-spoiler-chip {
      padding: 0;
    }

    .media-image-spoiler .media-image-spoiler-chip :global(svg) {
      height: min(var(--icon-size-medium), 100cqmin);
      width: min(var(--icon-size-medium), 100cqmin);
    }
  }

  .media-image-spoiler:focus-visible {
    outline: var(--focus-ring-width) solid var(--focus-ring);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }
</style>
