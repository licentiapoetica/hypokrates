import { isElectron } from './electron.js';
import { hostsServiceWorker } from './service-worker.js';

export function presentsInApp(): boolean {
  return typeof Notification !== 'undefined';
}

/** Electron ships no push service, so `pushManager.subscribe()` always
    rejects there (electron/electron#6697). */
export function deliversWebPush(): boolean {
  return !isElectron() && hostsServiceWorker() && 'PushManager' in globalThis;
}

export type PushPlatform = 'web' | 'desktop';

export function pushPlatform(): PushPlatform {
  return isElectron() ? 'desktop' : 'web';
}
