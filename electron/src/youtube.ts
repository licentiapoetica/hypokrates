import type { Session } from 'electron';

const PLAYER_ORIGIN = 'https://www.youtube-nocookie.com';

export function isYoutubePlayer(url: string): boolean {
  return URL.parse(url)?.origin === PLAYER_ORIGIN;
}

/** The app's own scheme sends no referrer, and the player then fails with error 153. YouTube asks
    desktop apps to send their app ID as an HTTPS origin instead. */
export function identifyToYoutube(session: Session, identifier: string): void {
  session.webRequest.onBeforeSendHeaders(
    { urls: [`${PLAYER_ORIGIN}/embed/*`] },
    ({ requestHeaders }, callback) => {
      callback({ requestHeaders: { ...requestHeaders, Referer: `https://${identifier}/` } });
    }
  );
}
