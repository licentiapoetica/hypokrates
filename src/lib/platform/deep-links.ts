import { electronBridge } from './electron';

export function deliversDeepLinks(): boolean {
  return electronBridge() !== undefined;
}

export function subscribeDeepLinks(onUrls: (urls: string[]) => void): Promise<() => void> {
  return Promise.resolve(electronBridge()?.onDeepLinks(onUrls) ?? (() => {}));
}

async function launchDeepLinks(): Promise<string[]> {
  return (await electronBridge()?.takeDeepLinks()) ?? [];
}

let launchLinks: Promise<string[]> | undefined;

// Login and permalink handlers share the launch queue without consuming each other's links.
export async function currentDeepLinks(
  accepts: (url: string) => boolean = () => true
): Promise<string[]> {
  launchLinks ??= launchDeepLinks();
  const pending = await launchLinks;
  const accepted = pending.filter(accepts);
  const remaining = pending.filter((url) => !accepts(url));
  pending.splice(0, pending.length, ...remaining);
  return accepted;
}
