import { electronBridge } from './electron.js';
import { externalLinkRequest } from './external-link-request.svelte.js';
import { isOpenableProtocol, isWebProtocol } from './link-schemes.js';
import { isTrustedHost, misleadingLinkText } from './trusted-domains.js';
import { preferences } from '#lib/settings/preferences.svelte.js';

/** Hands a link the user confirmed to whichever app the OS has registered for its scheme. */
export async function openAppLink(url: string): Promise<void> {
  const electron = electronBridge();
  if (electron) await electron.openAppLink(url);
  else window.location.assign(url);
}

export function followExternalLink(event: MouseEvent, anchor: HTMLAnchorElement): void {
  if (anchor.target !== '_blank' || event.button > 1) return;
  const protocol = anchor.protocol;
  if (protocol === 'matrix:' || anchor.origin === location.origin) return;

  if (!isWebProtocol(protocol)) {
    event.preventDefault();
    if (isOpenableProtocol(protocol)) externalLinkRequest.ask(anchor.href);
    return;
  }
  const href = anchor.href;
  const claimedHost = misleadingLinkText(anchor.textContent, href);
  const untrusted =
    preferences.confirmExternalLinks &&
    !isTrustedHost(preferences.trustedLinkDomains, anchor.hostname);
  if (claimedHost !== null || untrusted) {
    event.preventDefault();
    externalLinkRequest.ask(href, claimedHost);
  }
}
