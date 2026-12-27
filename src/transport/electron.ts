import { on } from 'svelte/events';

import type { Transport } from './index';
import { createWebTransport, type CoreConnection } from './web';
import { resetWebStorage } from '#lib/platform/session-storage.js';

function openNativeCore(): CoreConnection {
  const { port1, port2 } = new MessageChannel();
  window.postMessage('hypokrates-core-connect', window.location.origin, [port2]);

  return {
    port: port1,
    onFailure(handler) {
      const release = on(window, 'message', (event) => {
        if (event.source !== window) return;
        const exit = (event.data as { hypokratesCoreExit?: unknown } | null)?.hypokratesCoreExit;
        if (typeof exit !== 'string') return;
        release();
        handler(exit);
      });
    },
    retire() {},
    copiesBuffers: true,
  };
}

export function createElectronTransport(): Transport {
  const transport = createWebTransport(openNativeCore, 'hypokrates-media');

  return {
    ...transport,

    async resetCaches(accountIds) {
      try {
        await transport.call('session.reset_local_cache', {});
        await resetWebStorage(accountIds);
      } catch (error) {
        console.error('[hypokrates transport] the local caches were not fully cleared', error);
      }
    },

    deleteAccountStore() {
      return Promise.resolve();
    },
  };
}
