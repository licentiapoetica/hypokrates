import type { Transport } from './index';
import { createElectronTransport } from './electron';
import { isElectron } from '#lib/platform/electron.js';
import { createWebTransport, prewarmWebWorker } from './web';

export function createTransport(): Transport {
  return isElectron() ? createElectronTransport() : createWebTransport();
}

export function prewarmTransport(): void {
  if (!isElectron()) prewarmWebWorker();
}
