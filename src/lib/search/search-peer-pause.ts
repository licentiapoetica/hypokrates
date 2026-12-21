import type { SearchPeerPause } from '#src/generated/protocol';

/** Why sharing waits. */
export function searchPeerPauseKey(pause: SearchPeerPause): string {
  switch (pause) {
    case 'offline':
      return 'settings.searchPeerPausedOffline';
    case 'metered':
      return 'settings.searchPeerPausedMeteredNetwork';
    case 'background':
      return 'settings.searchPeerPausedBackground';
  }
}
