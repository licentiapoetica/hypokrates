<script lang="ts">
  import { i18n } from '#lib/i18n.js';
  import PhoneDisconnectIcon from 'phosphor-svelte/lib/PhoneDisconnectIcon';
  import WaveformIcon from 'phosphor-svelte/lib/WaveformIcon';
  import IconButton from '#lib/ui/primitives/IconButton.svelte';
  import Tooltip from '#lib/ui/primitives/Tooltip.svelte';

  import CallControls from './CallControls.svelte';
  import type { CallSession } from './call-session.svelte.js';
  import { callStatusKey } from './call-status';
  import { shortcutHint } from './shortcut-hint';

  interface Props {
    session: CallSession;
    roomName: string;
    spaceName?: string | null;
    collapsed?: boolean;
    /** The microphone and deafen buttons are shown beside the account instead. */
    audioElsewhere?: boolean;
    onReturn: () => void;
  }

  let {
    session,
    roomName,
    spaceName = null,
    collapsed = false,
    audioElsewhere = false,
    onReturn,
  }: Props = $props();

  let live = $derived(
    session.lifecycle === 'active' &&
      session.mediaReady &&
      session.transport.connection === 'connected'
  );
  let reconnecting = $derived(session.transport.connection === 'reconnecting');
  let statusLabel = $derived(
    i18n.t(
      callStatusKey({
        lifecycle: session.lifecycle,
        connection: session.transport.connection,
        mediaReady: session.mediaReady,
      })
    )
  );

  function hangUp(): void {
    void session.leave();
  }
</script>

<section class={['call-bar', { collapsed, live, reconnecting }]} aria-label={i18n.t('call.title')}>
  <div class="head">
    <Tooltip label={roomName} disabled={!collapsed}>
      {#snippet trigger({ props })}
        <button
          {...props}
          class="call-room"
          type="button"
          aria-label={collapsed ? `${statusLabel}, ${roomName}` : undefined}
          onclick={onReturn}
        >
          <span class="signal" aria-hidden="true"><WaveformIcon weight="bold" /></span>
          {#if !collapsed}
            <span class="text">
              <span class="status">{statusLabel}</span>
              <span class="room">{spaceName ? `${roomName} / ${spaceName}` : roomName}</span>
            </span>
          {/if}
        </button>
      {/snippet}
    </Tooltip>
    {#if !collapsed}
      <Tooltip label={`${i18n.t('call.hangUp')}${shortcutHint('call.hangUp')}`} side="top">
        {#snippet trigger({ props })}
          <IconButton
            {...props}
            class="leave"
            variant="danger"
            label={i18n.t('call.hangUp')}
            onclick={hangUp}
          >
            <PhoneDisconnectIcon weight="fill" />
          </IconButton>
        {/snippet}
      </Tooltip>
    {/if}
  </div>
  <span class="screen-reader-only" role="status">{statusLabel}</span>
  <CallControls
    compact
    fill={!collapsed}
    show={audioElsewhere && !collapsed ? 'media' : 'all'}
    microphoneEnabled={session.microphoneEnabled && !session.deafened}
    pushToTalk={session.inputMode === 'push-to-talk'}
    onPushToTalk={(held, source) => void session.setTalking(held, source)}
    cameraEnabled={session.transport.cameraEnabled}
    screenShareEnabled={session.transport.screenShareEnabled}
    deafened={session.deafened}
    ready={session.mediaReady && session.lifecycle === 'active'}
    canScreenShare={session.canScreenShare}
    onToggleMicrophone={() => void session.toggleMicrophone()}
    onToggleCamera={() => void session.setCameraEnabled(!session.transport.cameraEnabled)}
    onToggleScreenShare={() => void session.toggleScreenShare()}
    onToggleDeafen={() => session.setDeafened(!session.deafened)}
    onHangUp={collapsed ? hangUp : undefined}
  />
</section>

<style>
  .call-bar {
    --call-bar-tone: var(--surface-on-container);
    --ghost-hover: var(--surface-container-hover);
    --ghost-active: var(--surface-container-active);

    background: var(--surface-container);
    border-inline-end: var(--border-width) solid var(--surface-container-line);
    border-top: var(--border-width) solid var(--surface-container-line);
    box-sizing: border-box;
    color: var(--surface-on-container);
    display: grid;
    gap: var(--space-200);
    padding: var(--space-200) var(--space-300) var(--space-300);
  }

  .head {
    align-items: center;
    display: flex;
    gap: var(--space-100);
    min-width: 0;
  }

  .call-room {
    align-items: center;
    background: transparent;
    border: 0;
    border-radius: var(--radius);
    color: inherit;
    cursor: pointer;
    display: flex;
    flex: 1;
    font: inherit;
    gap: var(--space-200);
    margin-inline-start: calc(-1 * var(--space-100));
    min-width: 0;
    padding: var(--space-100);
    text-align: start;
  }

  .call-bar.live {
    --call-bar-tone: var(--success-main);
  }

  .call-bar.reconnecting {
    --call-bar-tone: var(--warn-main);
  }

  .call-bar.collapsed {
    --ghost-hover: var(--bg-container-hover);
    --ghost-active: var(--bg-container-active);

    background: var(--bg-container);
    border-inline-end-color: var(--bg-container-line);
    border-top-color: var(--bg-container-line);
    color: var(--bg-on-container);
    gap: var(--space-050);
    padding: var(--space-100);
  }

  .call-room:hover,
  .call-room:focus-visible {
    background: var(--ghost-hover);
  }

  .call-room:focus-visible {
    outline: var(--focus-ring-width) solid var(--focus-ring);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  .signal {
    align-items: center;
    background: color-mix(in srgb, var(--call-bar-tone) 16%, transparent);
    block-size: var(--avatar-size-300);
    border-radius: var(--radius);
    color: var(--call-bar-tone);
    display: flex;
    flex: none;
    inline-size: var(--avatar-size-300);
    justify-content: center;
  }

  .signal :global(svg) {
    height: var(--icon-size-medium);
    width: var(--icon-size-medium);
  }

  .text {
    display: grid;
    flex: 1;
    min-width: 0;
  }

  .status {
    color: var(--call-bar-tone);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-bold);
  }

  .room {
    color: var(--surface-var-on-container);
    font-size: var(--font-size-small);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .head :global(.leave) {
    --button-height: var(--avatar-size-300);

    border-color: transparent;
    flex: none;
  }

  .collapsed .call-room {
    flex-direction: column;
    gap: var(--space-050);
    margin-inline-start: 0;
  }

  .collapsed .signal {
    background: transparent;
    block-size: auto;
    inline-size: auto;
  }

  .collapsed :global(.controls) {
    display: grid;
    gap: var(--space-200);
    grid-template-columns: repeat(2, var(--avatar-size-400));
    justify-content: center;
  }

  .collapsed :global(.controls .btn) {
    --button-height: var(--avatar-size-400);
    --button-icon-size: var(--size-x400);

    border-radius: var(--radius);
  }

  .collapsed :global(.controls .btn-ghost) {
    --button-line: var(--bg-container-line);
  }

  .collapsed :global(.control:last-child) {
    border-top: var(--border-width) solid var(--bg-container-line);
    grid-column: 1 / -1;
    padding-top: var(--space-200);
  }

  .collapsed :global(.hang-up) {
    width: 100%;
  }

  .call-bar:not(.live, .reconnecting) .signal :global(svg) {
    animation: call-pending calc(var(--duration-slow) * 4) var(--motion-easing-standard) infinite;
  }

  @supports not (color: color-mix(in srgb, black, white)) {
    .signal {
      background: var(--bg-container);
    }
  }

  @keyframes call-pending {
    50% {
      opacity: 0.4;
    }
  }
</style>
