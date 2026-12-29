<script lang="ts">
  import CaretRightIcon from 'phosphor-svelte/lib/CaretRightIcon';
  import CaretUpIcon from 'phosphor-svelte/lib/CaretUpIcon';
  import CheckIcon from 'phosphor-svelte/lib/CheckIcon';
  import GearSixIcon from 'phosphor-svelte/lib/GearSixIcon';

  import { i18n } from '#lib/i18n.js';
  import { preferences, setPreference } from '#lib/settings/preferences.svelte.js';
  import ActionMenu from '#lib/ui/primitives/ActionMenu.svelte';
  import ActionMenuCheckItem from '#lib/ui/primitives/ActionMenuCheckItem.svelte';
  import IconButton from '#lib/ui/primitives/IconButton.svelte';
  import ResponsivePopover from '#lib/ui/primitives/ResponsivePopover.svelte';
  import Slider from '#lib/ui/primitives/Slider.svelte';

  import { DEVICE_PREFERENCE, listCallDevices, type CallDevice } from './devices';
  import { outputVolume, setOutputVolume } from './participant-volumes.svelte.js';

  interface Props {
    open?: boolean;
    /** Opens beside this element, in place of the panel's own caret button. */
    anchor?: HTMLElement | null;
    /** Limits the panel to the microphone or the speakers. */
    kind?: 'audioinput' | 'audiooutput';
    /** The level is only measured while on, so a muted microphone is never opened. */
    microphoneEnabled: boolean;
    deafened: boolean;
    onToggleDeafen?: () => void;
    onSwitchDevice: (kind: MediaDeviceKind, deviceId: string) => void;
    onOpenSettings?: (event: MouseEvent) => void;
  }

  let {
    open = $bindable(false),
    anchor,
    kind,
    microphoneEnabled,
    deafened,
    onToggleDeafen,
    onSwitchDevice,
    onOpenSettings,
  }: Props = $props();

  type Option = { value: string; label: string };

  const METER_BARS = 24;
  const MAX_INPUT_VOLUME = 2;
  const PROFILES = [
    { value: 'isolation', label: 'settings.voiceIsolation' },
    { value: 'suppression', label: 'call.profileNoiseSuppression' },
    { value: 'none', label: 'call.profileUnfiltered' },
  ] as const;

  let devices = $state.raw<CallDevice[]>([]);
  let level = $state(0);

  let profile = $derived(
    !preferences.noiseSuppression
      ? 'none'
      : preferences.voiceIsolation
        ? 'isolation'
        : 'suppression'
  );
  let showInput = $derived(kind !== 'audiooutput');
  let showOutput = $derived(kind !== 'audioinput');
  let measuring = $derived(open && microphoneEnabled && showInput);
  let inputDevice = $derived(preferences.audioInputDevice);

  function deviceOptions(kind: 'audioinput' | 'audiooutput'): Option[] {
    return [
      { value: '', label: i18n.t('settings.callDeviceSystemDefault') },
      ...devices
        .filter((device) => device.kind === kind && device.deviceId !== 'default')
        .map((device) => ({
          value: device.deviceId,
          label: device.label || i18n.t('settings.unnamedDevice'),
        })),
    ];
  }

  async function refresh(): Promise<void> {
    devices = (await listCallDevices()).devices;
  }

  function selectProfile(value: string): void {
    setPreference('noiseSuppression', value !== 'none');
    setPreference('voiceIsolation', value === 'isolation');
  }

  $effect(() => {
    if (open) void refresh();
  });

  $effect(() => {
    if (!measuring) return;
    const device = inputDevice;
    let cancelled = false;
    let stop: (() => void) | null = null;
    void import('./input-meter')
      .then(({ startInputMeter }) =>
        cancelled ? null : startInputMeter(device, (next) => (level = next))
      )
      .then((dispose) => {
        if (cancelled) {
          dispose?.();
          return;
        }
        stop = dispose;
        // Device names are only readable once the microphone has been allowed.
        void refresh();
      });
    return () => {
      cancelled = true;
      stop?.();
      level = 0;
    };
  });
</script>

{#snippet choice(
  title: string,
  options: readonly Option[],
  selected: string,
  onSelect: (value: string) => void
)}
  <ActionMenu label={title} side="right" align="start" sideOffset={8} class="call-audio-options">
    {#snippet trigger({ props })}
      <button {...props} type="button" class="row">
        <span class="text">
          <span>{title}</span>
          <span class="current">
            {options.find((option) => option.value === selected)?.label ??
              i18n.t('settings.unnamedDevice')}
          </span>
        </span>
        <CaretRightIcon class="chevron" aria-hidden="true" weight="bold" />
      </button>
    {/snippet}
    {#each options as option (option.value)}
      <ActionMenuCheckItem
        checked={option.value === selected}
        label={option.label}
        onSelect={() => onSelect(option.value)}
      />
    {/each}
  </ActionMenu>
{/snippet}

{#snippet volume(title: string, value: number, max: number, onInput: (value: number) => void)}
  <div class="field">
    <p>
      <span>{title}</span>
      <span class="current">{Math.round(value * 100)}%</span>
    </p>
    <Slider min={0} {max} step={0.01} label={title} {value} oninput={onInput} />
  </div>
{/snippet}

{#snippet caret({ props }: { props: Record<string, unknown> })}
  <IconButton
    {...props}
    variant="ghost"
    size="small"
    class="device-caret"
    label={i18n.t('call.audioOptions')}
  >
    <CaretUpIcon weight="bold" />
  </IconButton>
{/snippet}

<ResponsivePopover
  bind:open
  {anchor}
  trigger={anchor === undefined ? caret : undefined}
  side="top"
  align="start"
  sideOffset={12}
  collisionPadding={8}
  class="call-audio-panel"
  label={i18n.t('call.audioOptions')}
  closeLabel={i18n.t('common.dismiss')}
>
  <div class="panel">
    {#if showInput}
      {@render choice(
        i18n.t('call.inputDevice'),
        deviceOptions('audioinput'),
        preferences[DEVICE_PREFERENCE.audioinput],
        (value) => onSwitchDevice('audioinput', value)
      )}
      {@render choice(
        i18n.t('call.inputProfile'),
        PROFILES.map(({ value, label }) => ({ value, label: i18n.t(label) })),
        profile,
        selectProfile
      )}
    {/if}
    {#if showOutput}
      {@render choice(
        i18n.t('call.outputDevice'),
        deviceOptions('audiooutput'),
        preferences[DEVICE_PREFERENCE.audiooutput],
        (value) => onSwitchDevice('audiooutput', value)
      )}
    {/if}

    <hr />

    {#if showInput}
      {@render volume(
        i18n.t('call.inputVolume'),
        preferences.microphoneVolume,
        MAX_INPUT_VOLUME,
        (value) => setPreference('microphoneVolume', value)
      )}
      <div class="field">
        <p>{i18n.t('settings.callMicTestLevel')}</p>
        <div
          class="meter"
          role="meter"
          aria-label={i18n.t('settings.callMicTestLevel')}
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={Math.min(Math.round(level * 100), 100)}
        >
          {#each { length: METER_BARS }, index (index)}
            <span class={{ lit: level * METER_BARS > index }}></span>
          {/each}
        </div>
      </div>
    {/if}
    {#if showOutput}
      {@render volume(i18n.t('settings.callOutputVolume'), outputVolume(), 1, setOutputVolume)}
    {/if}

    <hr />

    {#if showOutput && onToggleDeafen}
      <button
        type="button"
        class="row"
        role="checkbox"
        aria-checked={deafened}
        onclick={onToggleDeafen}
      >
        <span class="text">{i18n.t('call.deafen')}</span>
        <span class={['box', { checked: deafened }]}>
          {#if deafened}<CheckIcon aria-hidden="true" weight="bold" />{/if}
        </span>
      </button>
    {/if}
    {#if onOpenSettings}
      <button
        type="button"
        class="row"
        onclick={(event) => {
          open = false;
          onOpenSettings(event);
        }}
      >
        <GearSixIcon aria-hidden="true" weight="fill" />
        <span class="text">{i18n.t('call.voiceSettings')}</span>
      </button>
    {/if}
  </div>
</ResponsivePopover>

<style>
  :global(.responsive-popover.call-audio-panel) {
    background: var(--surface-container);
    border: var(--border-width) solid var(--surface-container-line);
    border-radius: var(--radii-400);
    color: var(--surface-on-container);
    max-height: var(--bits-floating-available-height, 100dvh);
    overflow-y: auto;
    width: min(17rem, calc(100vw - 2rem));
  }

  :global(.menu-surface.call-audio-options) {
    max-width: min(20rem, calc(100vw - 2rem));
  }

  .panel {
    display: grid;
    font-size: var(--font-size-label);
    grid-template-columns: minmax(0, 1fr);
    padding: var(--space-200);
  }

  .row {
    align-items: center;
    background: transparent;
    border: 0;
    border-radius: var(--radius);
    color: inherit;
    cursor: pointer;
    display: flex;
    font: inherit;
    gap: var(--space-200);
    min-height: var(--control-height-400);
    padding: var(--space-150) var(--space-200);
    text-align: start;
  }

  .row:hover,
  .row[data-state='open'] {
    background: var(--surface-container-hover);
  }

  .row:focus-visible {
    outline: var(--focus-ring-width) solid var(--focus-ring);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  .row > :global(svg) {
    flex: none;
    height: var(--size-x200);
    width: var(--size-x200);
  }

  .row > :global(svg.chevron) {
    height: var(--size-x50);
    width: var(--size-x50);
  }

  .text {
    display: grid;
    flex: 1;
    min-width: 0;
  }

  .current {
    color: var(--surface-var-on-container);
    font-size: var(--font-size-small);
    overflow-wrap: anywhere;
  }

  hr {
    background: var(--surface-container-line);
    block-size: var(--border-width);
    border: 0;
    margin: var(--space-200);
  }

  .field {
    display: grid;
    gap: var(--space-100);
    padding: var(--space-100) var(--space-200);
  }

  .field p {
    align-items: baseline;
    display: flex;
    justify-content: space-between;
    margin: 0;
  }

  .field p .current {
    font-variant-numeric: tabular-nums;
  }

  .meter {
    display: flex;
    gap: var(--space-100);
    padding-block: var(--space-100);
  }

  .meter span {
    background: var(--surface-container-line);
    block-size: var(--space-400);
    border-radius: var(--radii-pill);
    flex: 1;
  }

  .meter span.lit {
    background: var(--success-main);
  }

  .box {
    align-items: center;
    block-size: var(--size-x300);
    border: var(--border-width-300) solid var(--surface-var-on-container);
    border-radius: var(--radii-300);
    box-sizing: border-box;
    display: flex;
    flex: none;
    inline-size: var(--size-x300);
    justify-content: center;
  }

  .box.checked {
    background: var(--primary-main);
    border-color: var(--primary-main);
    color: var(--primary-on-main);
  }

  .box :global(svg) {
    height: var(--size-x50);
    width: var(--size-x50);
  }
</style>
