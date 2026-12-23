import { dialog, systemPreferences, type BrowserWindow, type Session } from 'electron';
import { readFileSync } from 'node:fs';

import { writeJson } from './persistence';
import { isYoutubePlayer } from './youtube';

const LOCAL_NETWORK = new Set(['local-network', 'local-network-access', 'loopback-network']);

const GRANTED = new Set([
  'clipboard-sanitized-write',
  'display-capture',
  'fullscreen',
  ...LOCAL_NETWORK,
  'notifications',
  'persistent-storage',
  'screen-wake-lock',
  'speaker-selection',
]);

const PROMPTS: Record<string, string> = {
  microphone: 'Hypokrates wants to use your microphone.',
  camera: 'Hypokrates wants to use your camera.',
};

const systemAsks = process.platform === 'darwin';

function readGrants(path: string): string[] {
  try {
    return (JSON.parse(readFileSync(path, 'utf8')) as unknown[]).filter(
      (kind): kind is string => typeof kind === 'string' && kind in PROMPTS
    );
  } catch {
    return [];
  }
}

function kindsOf(permission: string, mediaTypes: readonly string[] = []): string[] | null {
  if (permission !== 'media' || mediaTypes.length === 0) return null;
  if (mediaTypes.some((type) => type !== 'audio' && type !== 'video')) return null;
  return mediaTypes.map((type) => (type === 'audio' ? 'microphone' : 'camera'));
}

async function askSystem(kinds: string[]): Promise<boolean> {
  for (const kind of kinds) {
    if (kind !== 'microphone' && kind !== 'camera') continue;
    if (!(await systemPreferences.askForMediaAccess(kind))) return false;
  }
  return true;
}

export function enforcePermissions(
  session: Session,
  grantsPath: string,
  isAppUrl: (url: string | undefined) => boolean,
  window: () => BrowserWindow | null
): void {
  const grants = new Set(readGrants(grantsPath));
  const granted = (kinds: string[]) => kinds.every((kind) => grants.has(kind));

  async function confirm(kinds: string[]): Promise<boolean> {
    const parent = window();
    const options = {
      type: 'question' as const,
      message:
        kinds.length === 1
          ? PROMPTS[kinds[0]]
          : 'Hypokrates wants to use your microphone and camera.',
      buttons: ['Allow', 'Deny'],
      defaultId: 0,
      cancelId: 1,
    };
    const { response } = await (parent
      ? dialog.showMessageBox(parent, options)
      : dialog.showMessageBox(options));
    if (response !== 0) return false;
    for (const kind of kinds) grants.add(kind);
    await writeJson(grantsPath, [...grants].sort());
    return true;
  }

  session.setPermissionRequestHandler((contents, permission, callback, details) => {
    if (permission === 'fullscreen' && isYoutubePlayer(details.requestingUrl)) {
      callback(isAppUrl(contents.getURL()) && !details.isMainFrame);
      return;
    }
    const securityOrigin = 'securityOrigin' in details ? details.securityOrigin : undefined;
    if (
      !isAppUrl(contents.getURL()) ||
      !isAppUrl(details.requestingUrl) ||
      (securityOrigin && !isAppUrl(securityOrigin))
    ) {
      callback(false);
      return;
    }
    if (GRANTED.has(permission)) {
      callback(true);
      return;
    }
    // Electron 44 reports display capture as media with no device types.
    // The display-media handler still requires a source selection.
    if (permission === 'media' && 'mediaTypes' in details && details.mediaTypes?.length === 0) {
      callback(true);
      return;
    }
    const kinds = kindsOf(permission, 'mediaTypes' in details ? details.mediaTypes : undefined);
    if (!kinds) {
      callback(false);
      return;
    }
    if (systemAsks) {
      void askSystem(kinds).then(callback, () => {
        callback(false);
      });
      return;
    }
    if (granted(kinds)) {
      callback(true);
      return;
    }
    void confirm(kinds).then(
      (allowed) => {
        callback(allowed && !contents.isDestroyed() && isAppUrl(contents.getURL()));
      },
      () => {
        callback(false);
      }
    );
  });

  session.setPermissionCheckHandler((contents, permission, requestingOrigin, details) => {
    if (details.embeddingOrigin && !isAppUrl(details.embeddingOrigin)) return false;
    if (contents && !isAppUrl(contents.getURL())) return false;
    const source = details.requestingUrl ?? details.securityOrigin ?? requestingOrigin;
    if (permission === 'fullscreen' && isYoutubePlayer(source))
      return !details.isMainFrame && isYoutubePlayer(requestingOrigin);
    if (!isAppUrl(source) || !isAppUrl(requestingOrigin)) return false;
    if (details.securityOrigin && !isAppUrl(details.securityOrigin)) return false;
    if (GRANTED.has(permission)) return true;
    const mediaTypes =
      details.mediaType && details.mediaType !== 'unknown' ? [details.mediaType] : [];
    return kindsOf(permission, mediaTypes) !== null;
  });
}
