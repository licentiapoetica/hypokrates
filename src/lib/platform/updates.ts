import parseVersion from 'semver/functions/parse.js';

import { electronBridge } from './electron.js';
import { isNativeMobile } from './os.js';

export interface AvailableUpdate {
  version: string;
  notes: string | undefined;
  /** Downloads and stages the update; `relaunchApp` is what applies it. */
  install: (onProgress: (percent: number) => void) => Promise<void>;
}

type UpdateListener = (update: AvailableUpdate) => void;
const listeners = new Set<UpdateListener>();

export function subscribeToUpdates(listener: UpdateListener): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** Native builds only look for updates when the build names its own release feed. */
export function hasUpdateFeed(): boolean {
  return Boolean(import.meta.env.VITE_UPDATE_FEED);
}

export function supportsAutoUpdate(): boolean {
  return (
    hasUpdateFeed() && updatePlatform() === 'desktop' && window.__SABLE_AUTO_UPDATE__ !== false
  );
}

export function supportsDesktopUpdateChecks(): boolean {
  if (!hasUpdateFeed()) return false;
  const platform = electronBridge()?.platform;
  return supportsAutoUpdate() || platform === 'linux' || platform === 'freebsd';
}

export function updatePlatform(): 'desktop' | 'mobile' | 'web' {
  if (electronBridge()) return 'desktop';
  return isNativeMobile() ? 'mobile' : 'web';
}

function isNewerVersion(candidate: string, current: string): boolean {
  const latest = parseVersion(candidate);
  const installed = parseVersion(current);
  return latest !== null && installed !== null && latest.compare(installed) > 0;
}

export async function checkForMobileUpdate(): Promise<boolean> {
  const current = import.meta.env.VITE_APP_VERSION;
  const feed = import.meta.env.VITE_UPDATE_FEED;
  if (!feed || !current || current === 'dev') return false;

  const response = await fetch(`${feed}/latest/latest.json`, { cache: 'no-store' });
  if (!response.ok) throw new Error(`Update manifest request failed: ${response.status}`);
  const manifest: unknown = await response.json();
  const latest =
    typeof manifest === 'object' && manifest !== null && 'version' in manifest
      ? manifest.version
      : undefined;
  return typeof latest === 'string' && isNewerVersion(latest, current);
}

export async function checkForPackagedUpdate(): Promise<string | null> {
  if (!hasUpdateFeed()) return null;
  const current = import.meta.env.VITE_APP_VERSION;
  const latest = await electronBridge()?.latestVersion();
  return current && latest && isNewerVersion(latest, current) ? latest : null;
}

export async function checkForUpdate(): Promise<AvailableUpdate | null> {
  if (!supportsAutoUpdate()) return null;

  const electron = electronBridge();
  if (!electron) return null;
  const found = await electron.checkForUpdate();
  if (!found) return null;
  const available: AvailableUpdate = {
    ...found,
    install: (onProgress) => electron.downloadUpdate(onProgress),
  };
  for (const listener of listeners) listener(available);
  return available;
}

export async function relaunchApp(): Promise<void> {
  await electronBridge()?.installUpdate();
}
