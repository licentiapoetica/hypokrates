import { goto } from '$app/navigation';
import { resolve } from '$app/paths';

import { reportTarget } from '#lib/deployment/links.js';
import { describePlatform } from '#lib/platform/diagnostics.js';
import { roomPathParamFromId } from '#lib/rooms/room-list.svelte.js';

export interface ProblemReport {
  room: string;
  description: string;
}

export const pendingReport = $state<{ current: ProblemReport | null }>({ current: null });

export async function reportProblem(details = ''): Promise<void> {
  const target = reportTarget();
  if (target === null) return;
  if (target.kind === 'url') {
    window.open(target.url, '_blank', 'noopener,noreferrer');
    return;
  }
  const version = `v${import.meta.env.VITE_APP_VERSION ?? 'dev'}`;
  const environment = `Hypokrates ${version} on ${await describePlatform()}`;
  pendingReport.current = {
    room: target.room,
    description: [environment, details].filter(Boolean).join('\n\n'),
  };
  await goto(resolve('/(app)/to/[...permalink]', { permalink: roomPathParamFromId(target.room) }));
}
