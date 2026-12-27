import QuickLRU from 'quick-lru';

const VIDEO_HOSTS = new Set([
  'youtube.com',
  'www.youtube.com',
  'm.youtube.com',
  'music.youtube.com',
]);
const VIDEO_PATH = /^\/(?:shorts|live|embed)\/([^/]+)/;
const VIDEO_ID = /^[\w-]{11}$/;
const TIMESTAMP = /^(?:(\d+)h)?(?:(\d+)m)?(?:(\d+)s?)?$/;

export interface YoutubeVideo {
  id: string;
  start: number | null;
}

export interface YoutubeDetails {
  title: string;
  author: string | null;
}

function parseStart(value: string | null): number | null {
  const match = TIMESTAMP.exec(value ?? '');
  if (!match) return null;
  const [, hours = '0', minutes = '0', seconds = '0'] = match;
  const total = Number(hours) * 3600 + Number(minutes) * 60 + Number(seconds);
  return total > 0 ? total : null;
}

function videoId(url: URL): string | null {
  if (url.hostname === 'youtu.be') return url.pathname.split('/')[1] ?? null;
  if (!VIDEO_HOSTS.has(url.hostname)) return null;
  if (url.pathname === '/watch') return url.searchParams.get('v');
  return VIDEO_PATH.exec(url.pathname)?.[1] ?? null;
}

export function parseYoutubeLink(href: string): YoutubeVideo | null {
  const url = URL.parse(href);
  if (url?.protocol !== 'https:' && url?.protocol !== 'http:') return null;
  const id = videoId(url);
  if (id === null || !VIDEO_ID.test(id)) return null;
  return { id, start: parseStart(url.searchParams.get('t') ?? url.searchParams.get('start')) };
}

/** The origin must stay in `frame-src` in `csp.json` and in `electron/src/youtube.ts`. */
export function youtubePlayerUrl({ id, start }: YoutubeVideo): string {
  const url = new URL(`https://www.youtube-nocookie.com/embed/${id}`);
  url.searchParams.set('autoplay', '1');
  if (start !== null) url.searchParams.set('start', String(start));
  return url.href;
}

export function youtubeThumbnailUrl(id: string): string {
  return `https://i.ytimg.com/vi/${id}/hqdefault.jpg`;
}

const details = new QuickLRU<string, Promise<YoutubeDetails | 'unplayable' | null>>({
  maxSize: 256,
});

async function fetchDetails(id: string): Promise<YoutubeDetails | 'unplayable' | null> {
  const url = new URL('https://www.youtube.com/oembed');
  url.searchParams.set('format', 'json');
  url.searchParams.set('url', `https://www.youtube.com/watch?v=${id}`);
  const response = await fetch(url, { credentials: 'omit', referrerPolicy: 'no-referrer' });
  // Missing, private and not embeddable videos.
  if ([400, 401, 403, 404].includes(response.status)) return 'unplayable';
  if (!response.ok) throw new Error(`YouTube answered ${response.status}`);
  const body = (await response.json()) as { title?: unknown; author_name?: unknown };
  if (typeof body.title !== 'string') return null;
  return {
    title: body.title,
    author: typeof body.author_name === 'string' ? body.author_name : null,
  };
}

/** Null when YouTube could not be asked, which says nothing about the video. */
export function loadYoutubeDetails(id: string): Promise<YoutubeDetails | 'unplayable' | null> {
  const cached = details.get(id);
  if (cached) return cached;
  const promise = fetchDetails(id).catch((error: unknown) => {
    details.delete(id);
    console.warn('[hypokrates youtube embed] details unavailable', id, error);
    return null;
  });
  details.set(id, promise);
  return promise;
}
