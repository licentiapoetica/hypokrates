import { afterEach, expect, test, vi } from 'vitest';

import { loadYoutubeDetails, parseYoutubeLink, youtubePlayerUrl } from './youtube';

afterEach(() => {
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

test.each([
  ['https://www.youtube.com/watch?v=aaaaaaaaaaa', null],
  ['https://m.youtube.com/watch?list=x&v=aaaaaaaaaaa&t=1m5s', 65],
  ['https://music.youtube.com/watch?v=aaaaaaaaaaa', null],
  ['https://youtu.be/aaaaaaaaaaa?si=x&t=42', 42],
  ['https://youtube.com/shorts/aaaaaaaaaaa', null],
  ['https://www.youtube.com/live/aaaaaaaaaaa?start=7', 7],
])('reads the video from %s', (url, start) => {
  expect(parseYoutubeLink(url)).toEqual({ id: 'aaaaaaaaaaa', start });
});

test.each([
  'https://www.youtube.com/@channel',
  'https://www.youtube.com/watch?v=short',
  'https://youtu.be/',
  'https://youtube.com.evil.test/watch?v=aaaaaaaaaaa',
  'ftp://youtu.be/aaaaaaaaaaa',
  'not a link',
])('ignores %s', (url) => {
  expect(parseYoutubeLink(url)).toBeNull();
});

test('the player starts at the linked time', () => {
  expect(youtubePlayerUrl({ id: 'aaaaaaaaaaa', start: 42 })).toBe(
    'https://www.youtube-nocookie.com/embed/aaaaaaaaaaa?autoplay=1&start=42'
  );
});

test('a video YouTube refuses to embed is unplayable, a failed request is retried', async () => {
  vi.spyOn(console, 'warn').mockImplementation(() => {});
  const fetch = vi
    .fn<typeof globalThis.fetch>()
    .mockResolvedValueOnce(new Response(null, { status: 401 }))
    .mockRejectedValueOnce(new TypeError('offline'))
    .mockResolvedValueOnce(Response.json({ title: 'A video', author_name: 'A channel' }));
  vi.stubGlobal('fetch', fetch);
  expect(await loadYoutubeDetails('bbbbbbbbbbb')).toBe('unplayable');
  expect(await loadYoutubeDetails('ccccccccccc')).toBeNull();
  const details = { title: 'A video', author: 'A channel' };
  expect(await loadYoutubeDetails('ccccccccccc')).toEqual(details);
  expect(await loadYoutubeDetails('ccccccccccc')).toEqual(details);
  expect(fetch).toHaveBeenCalledTimes(3);
});
