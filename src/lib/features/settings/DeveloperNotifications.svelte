<script lang="ts">
  import type { NotificationView } from '#src/generated/protocol';

  import { useNotificationCenter } from '#lib/features/notifications/notifications.svelte.js';
  import { grantPermission, permissionGranted } from '#lib/features/notifications/present.js';
  import { i18n } from '#lib/i18n.js';
  import Alert from '#lib/ui/primitives/Alert.svelte';
  import Button from '#lib/ui/primitives/Button.svelte';
  import SettingsRow from '#lib/ui/primitives/SettingsRow.svelte';
  import '#lib/ui/primitives/settings-row.css';

  const notifications = useNotificationCenter();

  let sequence = $state(0);
  let failed = $state(false);

  function view(count: number): NotificationView {
    return {
      user_id: '@hypokrates:notification.test',
      room_id: '!notification:notification.test',
      event_id: `$notification-test-${String(count)}`,
      room_name: i18n.t('settings.developerNotificationsRoom'),
      room_avatar_url: null,
      is_direct: false,
      encrypted: false,
      sender: '@hypokrates:notification.test',
      sender_name: 'Hypokrates',
      sender_avatar_url: null,
      body: i18n.t('settings.developerNotificationsBody', { count }),
      emotes: [],
      mention: false,
      noisy: true,
    };
  }

  async function alert(): Promise<void> {
    sequence += 1;
    failed = false;

    try {
      if (!permissionGranted() && !(await grantPermission())) {
        failed = true;
        return;
      }
      notifications.present(view(sequence));
    } catch {
      failed = true;
    }
  }
</script>

<ul class="settings settings-rows">
  <SettingsRow
    id="send-test-notification"
    title={i18n.t('settings.developerNotificationsTitle')}
    description={i18n.t('settings.developerNotificationsDescription')}
  >
    <Button variant="secondary" size="small" onclick={() => void alert()}>
      {i18n.t('settings.developerNotificationsSend')}
    </Button>
  </SettingsRow>
</ul>
{#if failed}
  <div class="settings-form notes">
    <Alert variant="critical">{i18n.t('settings.developerNotificationsFailed')}</Alert>
  </div>
{/if}

<style>
  .notes {
    gap: var(--space-300);
  }
</style>
