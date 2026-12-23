import type { Session } from 'electron';
import { expect, test, vi } from 'vitest';

import { identifyToYoutube, isYoutubePlayer } from './youtube';

test('the player gets the app ID as its referrer', () => {
  const onBeforeSendHeaders = vi.fn();
  identifyToYoutube({ webRequest: { onBeforeSendHeaders } } as unknown as Session, 'org.test.app');
  const [filter, listener] = onBeforeSendHeaders.mock.calls[0] as [
    { urls: string[] },
    (details: object, callback: (response: object) => void) => void,
  ];
  expect(filter.urls).toEqual(['https://www.youtube-nocookie.com/embed/*']);
  const callback = vi.fn();
  listener({ requestHeaders: { Accept: 'text/html' } }, callback);
  expect(callback).toHaveBeenCalledWith({
    requestHeaders: { Accept: 'text/html', Referer: 'https://org.test.app/' },
  });
});

test.each([
  ['https://www.youtube-nocookie.com/embed/aaaaaaaaaaa', true],
  ['https://www.youtube-nocookie.com.evil.test/', false],
  ['http://www.youtube-nocookie.com/', false],
  ['', false],
])('recognises the player at %j: %s', (url, expected) => {
  expect(isYoutubePlayer(url)).toBe(expected);
});
