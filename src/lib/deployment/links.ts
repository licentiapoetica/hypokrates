import type { RuntimeConfig } from '#lib/config/runtime-config.js';

import { deployment } from './deployment.js';

export type PolicyLink = { text: string; url: string };

export type ReportTarget = { kind: 'room'; room: string } | { kind: 'url'; url: string };

export function communityFeatures(config: RuntimeConfig = deployment()): boolean {
  return !config.hideCommunityLinks;
}

export function sourceUrl(config: RuntimeConfig = deployment()): string | null {
  return config.links.source;
}

export function supportRoom(config: RuntimeConfig = deployment()): string | null {
  return config.links.supportRoom;
}

export function privacyUrl(config: RuntimeConfig = deployment()): string | null {
  return config.links.privacy;
}

export function helpUrl(config: RuntimeConfig = deployment()): string | null {
  return config.links.help;
}

export function bugReportUrl(config: RuntimeConfig = deployment()): string | null {
  return config.links.bugReport;
}

export function reportTarget(config: RuntimeConfig = deployment()): ReportTarget | null {
  const room = supportRoom(config);
  if (room !== null) return { kind: 'room', room };
  const url = bugReportUrl(config);
  return url === null ? null : { kind: 'url', url };
}

export function termsLinks(config: RuntimeConfig = deployment()): readonly PolicyLink[] {
  return config.links.terms;
}
