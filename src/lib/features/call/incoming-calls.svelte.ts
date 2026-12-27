import type { CoreEvent } from '#src/generated/protocol';
import type { CoreClient } from '#lib/core/client.svelte.js';
import { preferences } from '#lib/settings/preferences.svelte.js';
import { playSound, type NotificationSound } from '../notifications/sound';

export type IncomingCall = {
  roomId: string;
  notificationEventId: string;
  sender: string;
  senderName: string | null;
  roomName: string | null;
  ring: boolean;
  hasVideo: boolean;
  expiresAtMs: number;
};

export class IncomingCalls {
  calls = $state.raw<IncomingCall[]>([]);

  readonly #client: CoreClient;
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- timers, never rendered from
  readonly #timers = new Map<string, ReturnType<typeof setTimeout>>();
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- never rendered from
  readonly #finished = new Set<string>();
  #ringtone: Promise<NotificationSound> | undefined;
  #unsubscribe: (() => void) | undefined;

  constructor(client: CoreClient) {
    this.#client = client;
  }

  start(): () => void {
    this.#unsubscribe = this.#client.subscribeEvents((event) => {
      this.#onEvent(event);
    });
    return () => {
      this.stop();
    };
  }

  stop(): void {
    this.#unsubscribe?.();
    this.#unsubscribe = undefined;
    for (const timer of this.#timers.values()) clearTimeout(timer);
    this.#timers.clear();
    this.#finished.clear();
    this.calls = [];
    this.#syncRingtone();
  }

  accept(call: IncomingCall): void {
    this.#drop(call.notificationEventId);
  }

  async decline(call: Pick<IncomingCall, 'roomId' | 'notificationEventId'>): Promise<void> {
    if (this.#finished.has(call.notificationEventId)) return;
    this.#drop(call.notificationEventId);
    try {
      await this.#client.rpc.calls.decline({
        room_id: call.roomId,
        notification_event_id: call.notificationEventId,
      });
    } catch (error) {
      console.warn('[hypokrates call] could not decline call', error);
    }
  }

  #onEvent(event: CoreEvent): void {
    if (event.type === 'incoming_call_ended') {
      this.#drop(event.notification_event_id);
      return;
    }
    if (event.type !== 'incoming_call') return;
    if (this.#finished.has(event.notification_event_id)) return;

    const call: IncomingCall = {
      roomId: event.room_id,
      notificationEventId: event.notification_event_id,
      sender: event.sender,
      // eslint-disable-next-line no-restricted-properties -- no profile here
      senderName: event.sender_name,
      roomName: event.room_name,
      ring: event.ring,
      hasVideo: event.has_video,
      expiresAtMs: event.expires_at_ms,
    };

    const remaining = call.expiresAtMs - Date.now();
    if (remaining <= 0) return;

    this.calls = [
      call,
      ...this.calls.filter((c) => c.notificationEventId !== call.notificationEventId),
    ];
    this.#timers.set(
      call.notificationEventId,
      setTimeout(() => {
        this.#drop(call.notificationEventId);
      }, remaining)
    );
    this.#syncRingtone();
  }

  #drop(notificationEventId: string): void {
    this.#finished.add(notificationEventId);
    const timer = this.#timers.get(notificationEventId);
    if (timer !== undefined) {
      clearTimeout(timer);
      this.#timers.delete(notificationEventId);
    }
    this.calls = this.calls.filter((call) => call.notificationEventId !== notificationEventId);
    this.#syncRingtone();
  }

  #syncRingtone(): void {
    const shouldRing =
      preferences.incomingCallSound &&
      this.calls.some((call) => call.ring || preferences.ringForGroupCalls);
    if (shouldRing && !this.#ringtone) {
      const ringtone = playSound('incoming_call', { loop: true });
      this.#ringtone = ringtone;
      void ringtone.catch((error: unknown) => {
        if (this.#ringtone === ringtone) this.#ringtone = undefined;
        console.warn('[hypokrates call] could not play ringtone', error);
      });
      return;
    }
    if (!shouldRing && this.#ringtone) {
      void this.#ringtone.then(
        (sound) => {
          sound.stop();
        },
        () => {}
      );
      this.#ringtone = undefined;
    }
  }
}
