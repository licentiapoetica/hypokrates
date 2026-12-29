<script lang="ts">
  import { showSettingsOver } from '#lib/features/settings/settings-navigation.js';

  import CallControls from './CallControls.svelte';
  import type { CallSession } from './call-session.svelte.js';

  interface Props {
    session: CallSession;
  }

  let { session }: Props = $props();
</script>

<CallControls
  compact
  show="audio"
  microphoneEnabled={session.microphoneOn}
  cameraEnabled={false}
  screenShareEnabled={false}
  deafened={session.deafened}
  ready={!session.active || (session.mediaReady && session.lifecycle === 'active')}
  canScreenShare={false}
  onToggleMicrophone={() => void session.toggleMicrophone()}
  onToggleCamera={() => {}}
  onToggleScreenShare={() => {}}
  onToggleDeafen={() => session.setDeafened(!session.deafened)}
  onSwitchDevice={(kind, deviceId) => void session.switchDevice(kind, deviceId)}
  onOpenDeviceSettings={(kind) =>
    showSettingsOver('calls', kind === 'audioinput' ? 'call-input-device' : 'call-output-device')}
/>
