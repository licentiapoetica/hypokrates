<script lang="ts">
  import { i18n } from '#lib/i18n.js';
  import MicrophoneIcon from 'phosphor-svelte/lib/MicrophoneIcon';
  import MicrophoneSlashIcon from 'phosphor-svelte/lib/MicrophoneSlashIcon';
  import VideoCameraIcon from 'phosphor-svelte/lib/VideoCameraIcon';
  import VideoCameraSlashIcon from 'phosphor-svelte/lib/VideoCameraSlashIcon';
  import MonitorArrowUpIcon from 'phosphor-svelte/lib/MonitorArrowUpIcon';
  import HeadphonesIcon from 'phosphor-svelte/lib/HeadphonesIcon';
  import PhoneDisconnectIcon from 'phosphor-svelte/lib/PhoneDisconnectIcon';
  import GearSixIcon from 'phosphor-svelte/lib/GearSixIcon';
  import BugIcon from 'phosphor-svelte/lib/BugIcon';
  import SmileyIcon from 'phosphor-svelte/lib/SmileyIcon';
  import type { Snippet } from 'svelte';

  import IconButton from '#lib/ui/primitives/IconButton.svelte';
  import Button from '#lib/ui/primitives/Button.svelte';
  import Tooltip from '#lib/ui/primitives/Tooltip.svelte';

  import { longPress, mouseContextMenu } from '#lib/ui/long-press.svelte.js';

  import CallAudioPanel from './CallAudioPanel.svelte';
  import CallDeviceMenu from './CallDeviceMenu.svelte';
  import { supportsDeviceSelection } from './devices';
  import { shortcutHint } from './shortcut-hint';

  type AudioKind = 'audioinput' | 'audiooutput';

  interface Props {
    microphoneEnabled: boolean;
    cameraEnabled: boolean;
    screenShareEnabled: boolean;
    deafened: boolean;
    ready: boolean;
    canScreenShare: boolean;
    compact?: boolean;
    /** Compact, as one row of equally wide filled buttons. */
    fill?: boolean;
    /** Lets the microphone and deafen buttons sit apart from the rest. */
    show?: 'all' | 'audio' | 'media';
    onToggleMicrophone: () => void;
    pushToTalk?: boolean;
    onPushToTalk?: (held: boolean, source: string) => void;
    onToggleCamera: () => void;
    onToggleScreenShare: () => void;
    onToggleDeafen?: () => void;
    /** Leaves deafening to the microphone's panel, without a button of its own. */
    deafenInPanel?: boolean;
    onHangUp?: () => void;
    onSwitchDevice?: (kind: MediaDeviceKind, deviceId: string) => void;
    onOpenSettings?: (event: MouseEvent) => void;
    /** The settings link in the panels that right-clicking a compact audio button opens. */
    onOpenDeviceSettings?: (kind: AudioKind) => void;
    onOpenReactions?: (event: MouseEvent) => void;
    onReportProblem?: () => void;
    /** Replaces the start and stop labels when the button only arms sharing. */
    screenShareLabel?: string;
    action?: Snippet;
  }

  let {
    microphoneEnabled,
    cameraEnabled,
    screenShareEnabled,
    deafened,
    ready,
    canScreenShare,
    compact = false,
    fill = false,
    show = 'all',
    onToggleMicrophone,
    pushToTalk = false,
    onPushToTalk,
    onToggleCamera,
    onToggleScreenShare,
    onToggleDeafen,
    deafenInPanel = false,
    onHangUp,
    onSwitchDevice,
    onOpenSettings,
    onOpenDeviceSettings,
    onOpenReactions,
    onReportProblem,
    screenShareLabel,
    action,
  }: Props = $props();

  let size = $derived<'small' | 'large'>(compact ? 'small' : 'large');
  let neutral = $derived<'ghost' | 'secondary'>(compact && !fill ? 'ghost' : 'secondary');
  let devices = $derived(compact ? undefined : onSwitchDevice);
  const selectable = supportsDeviceSelection();
  let grouped = $derived(devices !== undefined && selectable);
  // Compact buttons have no room for a caret, so their panels open on right-click.
  let contextPanels = $derived(compact && onSwitchDevice !== undefined && selectable);
  const audioPanels = $state<Record<AudioKind, { open: boolean; anchor: HTMLElement | null }>>({
    audioinput: { open: false, anchor: null },
    audiooutput: { open: false, anchor: null },
  });
  let pending = $derived(ready ? '' : ` · ${i18n.t('call.waitingForMedia')}`);
  let micMenu = $state(false);
  let cameraMenu = $state(false);
  let talking = $state(false);
  const talkSource = $props.id();

  function setTalking(held: boolean): void {
    if (talking === held) return;
    talking = held;
    onPushToTalk?.(held, talkSource);
  }

  function audioContextMenu(kind: AudioKind) {
    if (!contextPanels) return undefined;
    return mouseContextMenu((event: MouseEvent) => {
      event.preventDefault();
      // A right-click doesn't count as a click outside, so nothing else closes an open panel.
      audioPanels[kind === 'audioinput' ? 'audiooutput' : 'audioinput'].open = false;
      const panel = audioPanels[kind];
      panel.anchor = event.currentTarget as HTMLElement;
      panel.open = !panel.open;
    });
  }

  let micLabel = $derived(i18n.t(microphoneEnabled ? 'call.microphoneOn' : 'call.microphoneOff'));
  let cameraLabel = $derived(i18n.t(cameraEnabled ? 'call.cameraOn' : 'call.cameraOff'));
  let screenLabel = $derived(
    screenShareLabel ?? i18n.t(screenShareEnabled ? 'call.screenShareOn' : 'call.screenShareOff')
  );
  let deafenLabel = $derived(i18n.t(deafened ? 'call.undeafen' : 'call.deafen'));
</script>

<svelte:window onblur={() => setTalking(false)} />
<svelte:document
  onvisibilitychange={() => {
    if (document.hidden) setTalking(false);
  }}
/>

{#snippet control(
  tip: string,
  button: Snippet<[Record<string, unknown>]>,
  menu?: Snippet,
  onHold?: () => void,
  tone?: 'neutral' | 'danger' | 'primary'
)}
  <div
    class={['control', grouped && menu && 'group']}
    data-tone={grouped && menu ? tone : undefined}
    {@attach longPress({ enabled: () => onHold !== undefined, onPress: () => onHold?.() })}
  >
    <Tooltip label={tip} side={compact && !fill && show !== 'audio' ? 'right' : 'top'}>
      {#snippet trigger({ props })}{@render button(props)}{/snippet}
    </Tooltip>
    {#if grouped && menu}<span class="divider" aria-hidden="true"></span>{/if}
    {@render menu?.()}
  </div>
{/snippet}

{#snippet contextPanel(kind: AudioKind)}
  {#if contextPanels && onSwitchDevice}
    <CallAudioPanel
      bind:open={audioPanels[kind].open}
      anchor={audioPanels[kind].anchor}
      {kind}
      {microphoneEnabled}
      {deafened}
      {onToggleDeafen}
      {onSwitchDevice}
      onOpenSettings={onOpenDeviceSettings ? () => onOpenDeviceSettings(kind) : undefined}
    />
  {/if}
{/snippet}

<div class={['controls', { compact, fill }]}>
  {#if pushToTalk && onPushToTalk}
    {#snippet talkButton(props: Record<string, unknown>)}
      <Button
        {...props}
        {@attach () => () => setTalking(false)}
        class="talk"
        size={compact ? 'icon' : 'medium'}
        variant={talking ? 'primary' : 'secondary'}
        disabled={!ready || !microphoneEnabled}
        aria-pressed={talking}
        onpointerdown={(event) => {
          if (event.button !== 0) return;
          event.preventDefault();
          event.currentTarget.setPointerCapture(event.pointerId);
          setTalking(true);
        }}
        onpointerup={() => setTalking(false)}
        onpointercancel={() => setTalking(false)}
        onlostpointercapture={() => setTalking(false)}
        oncontextmenu={(event) => event.preventDefault()}
        onkeydown={(event) => {
          // eslint-disable-next-line no-restricted-syntax -- not a text input
          if (event.key !== ' ' && event.key !== 'Enter') return;
          event.preventDefault();
          setTalking(true);
        }}
        onkeyup={(event) => {
          // eslint-disable-next-line no-restricted-syntax -- not a text input
          if (event.key !== ' ' && event.key !== 'Enter') return;
          event.preventDefault();
          setTalking(false);
        }}
        onblur={() => setTalking(false)}
      >
        <MicrophoneIcon aria-hidden="true" />
        <span class={compact ? 'screen-reader-only' : undefined}>{i18n.t('call.pushToTalk')}</span>
      </Button>
    {/snippet}
    {@render control(`${i18n.t('call.pushToTalk')}${shortcutHint('call.pushToTalk')}`, talkButton)}
  {/if}
  {#if show !== 'media'}
    {#snippet micButton(props: Record<string, unknown>)}
      <IconButton
        {...props}
        variant={grouped ? 'ghost' : microphoneEnabled ? neutral : 'danger'}
        {size}
        class={{ 'panel-open': audioPanels.audioinput.open }}
        label={micLabel}
        aria-disabled={ready ? undefined : 'true'}
        onclick={ready ? onToggleMicrophone : undefined}
        oncontextmenu={audioContextMenu('audioinput')}
      >
        {#if microphoneEnabled}
          <MicrophoneIcon />
        {:else}
          <MicrophoneSlashIcon weight="fill" />
        {/if}
      </IconButton>
    {/snippet}
    {#snippet micMenuSnippet()}
      {#if devices}
        <CallAudioPanel
          bind:open={micMenu}
          {microphoneEnabled}
          {deafened}
          {onToggleDeafen}
          onSwitchDevice={devices}
          {onOpenSettings}
        />
      {/if}
    {/snippet}
    {@render control(
      `${micLabel}${shortcutHint('call.toggleMute')}${pending}`,
      micButton,
      micMenuSnippet,
      devices ? () => (micMenu = true) : undefined,
      microphoneEnabled ? 'neutral' : 'danger'
    )}
    {@render contextPanel('audioinput')}

    {#if onToggleDeafen && !deafenInPanel}
      {#snippet deafenButton(props: Record<string, unknown>)}
        <IconButton
          {...props}
          variant={deafened ? 'danger' : neutral}
          {size}
          class={{ 'panel-open': audioPanels.audiooutput.open }}
          label={deafenLabel}
          onclick={onToggleDeafen}
          oncontextmenu={audioContextMenu('audiooutput')}
        >
          <HeadphonesIcon weight={deafened ? 'fill' : 'regular'} />
        </IconButton>
      {/snippet}
      {@render control(`${deafenLabel}${shortcutHint('call.toggleDeafen')}`, deafenButton)}
      {@render contextPanel('audiooutput')}
    {/if}
  {/if}

  {#if show !== 'audio'}
    {#snippet cameraButton(props: Record<string, unknown>)}
      <IconButton
        {...props}
        variant={grouped ? 'ghost' : cameraEnabled ? 'primary' : neutral}
        {size}
        label={cameraLabel}
        aria-disabled={ready ? undefined : 'true'}
        onclick={ready ? onToggleCamera : undefined}
      >
        {#if cameraEnabled}
          <VideoCameraIcon weight="fill" />
        {:else}
          <VideoCameraSlashIcon />
        {/if}
      </IconButton>
    {/snippet}
    {#snippet cameraMenuSnippet()}
      {#if devices}
        <CallDeviceMenu
          bind:open={cameraMenu}
          kinds={['videoinput']}
          label={i18n.t('call.cameraDevices')}
          onSelect={devices}
        />
      {/if}
    {/snippet}
    {@render control(
      `${cameraLabel}${shortcutHint('call.toggleCamera')}${pending}`,
      cameraButton,
      cameraMenuSnippet,
      devices ? () => (cameraMenu = true) : undefined,
      cameraEnabled ? 'primary' : 'neutral'
    )}
  {/if}

  {#if canScreenShare}
    {#snippet screenButton(props: Record<string, unknown>)}
      <IconButton
        {...props}
        variant={screenShareEnabled ? 'primary' : neutral}
        {size}
        label={screenLabel}
        aria-pressed={screenShareLabel ? screenShareEnabled : undefined}
        aria-disabled={ready ? undefined : 'true'}
        onclick={ready ? onToggleScreenShare : undefined}
      >
        <MonitorArrowUpIcon weight={screenShareEnabled ? 'fill' : 'regular'} />
      </IconButton>
    {/snippet}
    {@render control(
      `${screenLabel}${shortcutHint('call.toggleScreenShare')}${pending}`,
      screenButton
    )}
  {/if}

  {#if onOpenReactions}
    {#snippet reactionsButton(props: Record<string, unknown>)}
      <IconButton
        {...props}
        variant={neutral}
        {size}
        label={i18n.t('call.reactions')}
        aria-disabled={ready ? undefined : 'true'}
        onclick={ready ? onOpenReactions : undefined}
      >
        <SmileyIcon />
      </IconButton>
    {/snippet}
    {@render control(i18n.t('call.reactions'), reactionsButton)}
  {/if}

  {#if onReportProblem}
    {#snippet reportButton(props: Record<string, unknown>)}
      <IconButton
        {...props}
        variant={neutral}
        {size}
        label={i18n.t('call.reportProblem')}
        onclick={onReportProblem}
      >
        <BugIcon />
      </IconButton>
    {/snippet}
    {@render control(i18n.t('call.reportProblem'), reportButton)}
  {/if}

  {#if onOpenSettings}
    {#snippet settingsButton(props: Record<string, unknown>)}
      <IconButton
        {...props}
        variant={neutral}
        {size}
        label={i18n.t('call.settings')}
        onclick={onOpenSettings}
      >
        <GearSixIcon />
      </IconButton>
    {/snippet}
    {@render control(i18n.t('call.settings'), settingsButton)}
  {/if}

  {#snippet hangUpButton(props: Record<string, unknown>)}
    <IconButton
      {...props}
      class="hang-up"
      variant="danger"
      {size}
      label={i18n.t('call.hangUp')}
      onclick={onHangUp}
    >
      <PhoneDisconnectIcon weight="fill" />
    </IconButton>
  {/snippet}
  {#if action}
    <div class="control action">{@render action()}</div>
  {:else if onHangUp}
    {@render control(`${i18n.t('call.hangUp')}${shortcutHint('call.hangUp')}`, hangUpButton)}
  {/if}
</div>

<style>
  .controls :global(.talk) {
    touch-action: none;
    -webkit-touch-callout: none;
    user-select: none;
  }

  .controls {
    align-items: center;
    display: flex;
    gap: var(--space-200);
    justify-content: center;
  }

  .controls:not(.compact) {
    --radius-outer: var(--radii-500);
    --radius-padding: var(--space-150);
    --radius-inner: max(0px, calc(var(--radius-outer) - var(--radius-padding)));

    backdrop-filter: blur(0.75rem);
    background: color-mix(in srgb, var(--bg-container) 88%, transparent);
    border: var(--border-width) solid var(--bg-container-line);
    border-radius: var(--radius-outer);
    box-shadow: var(--shadow-float);
    padding: var(--radius-padding);
  }

  .control {
    align-items: center;
    display: flex;
    gap: var(--space-050);
  }

  .controls :global(.btn[aria-disabled='true']) {
    cursor: progress;
    opacity: 1;
    pointer-events: auto;
  }

  .controls:not(.compact) :global(.icon-button:not(.device-caret)) {
    --button-icon-size: var(--size-x400);
  }

  .group {
    --radius-outer: var(--radius-inner);
    --radius-padding: var(--space-050);
    --tone: var(--sec-container);
    --tone-line: var(--sec-container-line);
    --ghost-hover: var(--sec-container-hover);
    --ghost-active: var(--sec-container-active);

    background: var(--tone);
    border: var(--border-width) solid var(--tone-line);
    border-radius: var(--radius-outer);
    box-sizing: border-box;
    color: var(--sec-on-container);
    gap: 0;
    padding: var(--radius-padding);
  }

  .group[data-tone='danger'] {
    --tone: var(--crit-container);
    --tone-line: var(--crit-container-line);
    --ghost-hover: var(--crit-container-hover);
    --ghost-active: var(--crit-container-active);

    border-color: var(--crit-main);
    color: var(--crit-on-container);
  }

  .group[data-tone='primary'] {
    --tone: var(--primary-main);
    --tone-line: var(--primary-main-line);
    --ghost-hover: var(--primary-main-hover);
    --ghost-active: var(--primary-main-active);

    color: var(--primary-on-main);
  }

  .controls :global(.icon-button) {
    border-radius: var(--radius-inner);
  }

  .controls :global(.icon-button.panel-open) {
    background: var(--button-container-hover);
  }

  .controls:not(.compact) .group :global(.btn) {
    --button-height: calc(
      var(--control-height-large) - var(--space-050) * 2 - var(--border-width) * 2
    );

    border-radius: max(0px, calc(var(--radius-outer) - var(--radius-padding)));
  }

  .divider {
    align-self: stretch;
    background: var(--tone-line);
    flex: none;
    inline-size: var(--border-width);
    margin: var(--space-150) var(--space-050);
  }

  .controls :global(.hang-up) {
    --button-container: var(--crit-main);
    --button-container-hover: var(--crit-main-hover);
    --button-container-active: var(--crit-main-active);
    --button-line: var(--crit-main-line);
    --button-on-container: var(--crit-on-main);

    min-width: var(--button-height);
  }

  .controls :global(.btn-danger:not(.hang-up)) {
    box-shadow: inset 0 0 0 var(--border-width) var(--crit-main);
  }

  .controls:not(.compact) .action {
    margin-inline-start: var(--space-200);
  }

  .controls:not(.compact) :global(.hang-up) {
    margin-inline-start: var(--space-200);
    width: calc(var(--button-height) * 1.5);
  }

  @container call-dock (width < 34rem) {
    .controls:not(.compact) {
      box-sizing: border-box;
      flex-wrap: wrap;
      gap: var(--space-100);
      max-inline-size: 100%;
    }

    .controls:not(.compact) :global(.device-caret),
    .divider {
      display: none;
    }

    .controls:not(.compact) :global(.hang-up) {
      margin-inline-start: var(--space-100);
      width: calc(var(--button-height) * 1.3);
    }

    .controls:not(.compact) .action {
      flex: 1 1 100%;
      margin-inline-start: 0;
    }

    .controls:not(.compact) .action :global(.btn) {
      inline-size: 100%;
    }
  }

  .controls :global(.btn:not(.icon-button)) {
    white-space: nowrap;
  }

  .controls.compact {
    gap: var(--space-100);
    justify-content: flex-start;
  }

  .controls.fill {
    display: grid;
    gap: var(--space-200);
    grid-auto-columns: minmax(0, 1fr);
    grid-auto-flow: column;
  }

  .controls.fill :global(.btn) {
    --button-height: var(--avatar-size-300);
    --button-icon-size: var(--size-x400);

    border-color: transparent;
    border-radius: var(--radius);
    box-shadow: none;
    inline-size: 100%;
  }

  .controls.fill :global(.btn-secondary) {
    --button-container: var(--surface-container-active);
    --button-container-hover: var(--surface-container-line);
    --button-container-active: var(--surface-container-line);
    --button-on-container: var(--surface-on-container);
  }

  @supports not (color: color-mix(in srgb, black, white)) {
    .controls:not(.compact) {
      background: var(--surface-container);
    }
  }
</style>
