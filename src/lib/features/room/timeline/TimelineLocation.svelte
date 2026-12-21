<script lang="ts">
  import MapPinIcon from 'phosphor-svelte/lib/MapPinIcon';

  import { i18n } from '#lib/i18n.js';

  interface Props {
    body: string;
    latitude: number | null;
    longitude: number | null;
  }

  let { body, latitude, longitude }: Props = $props();
  let valid = $derived(
    latitude !== null &&
      longitude !== null &&
      Number.isFinite(latitude) &&
      Number.isFinite(longitude) &&
      Math.abs(latitude) <= 90 &&
      Math.abs(longitude) <= 180
  );
  let href = $derived(valid ? `geo:${latitude},${longitude}` : undefined);
  let coordinates = $derived(
    !valid || latitude === null || longitude === null
      ? null
      : `${latitude.toFixed(5)}, ${longitude.toFixed(5)}`
  );
  let label = $derived(body.trim() || i18n.t('timeline.locationFallback'));
</script>

<div class="location">
  <a
    class="summary"
    {href}
    target="_blank"
    rel="external noopener noreferrer"
    aria-disabled={!valid || undefined}
  >
    <MapPinIcon class="pin" size={20} aria-hidden="true" />
    <span class="text">
      <span class="label">{label}</span>
      {#if coordinates}<span class="coordinates">{coordinates}</span>{/if}
    </span>
  </a>
</div>

<style>
  .location {
    background: var(--surface-container);
    border: var(--border-width) solid var(--surface-container-line);
    border-radius: var(--radius);
    color: var(--surface-on-container);
    display: flex;
    flex-direction: column;
    gap: var(--space-200);
    max-width: min(var(--timeline-media-max), 100%);
    padding: var(--space-200) var(--space-300);
  }

  .summary {
    align-items: center;
    color: inherit;
    display: flex;
    gap: var(--space-200);
    text-decoration: none;
  }

  .summary:hover {
    text-decoration: underline;
  }

  .summary :global(.pin) {
    color: var(--primary-main);
    flex: none;
  }

  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .label {
    overflow-wrap: anywhere;
  }

  .coordinates {
    color: var(--surface-var-on-container);
    font-size: var(--font-size-small);
    font-variant-numeric: tabular-nums;
  }
</style>
