// @vitest-environment happy-dom

import { afterEach, expect, test, vi } from 'vitest';

import { hasIosUserAgent } from './os';

afterEach(() => {
  vi.restoreAllMocks();
});

test.each([
  ['Mozilla/5.0 (iPhone; CPU iPhone OS 18_7 like Mac OS X) AppleWebKit/605.1.15', true],
  ['Mozilla/5.0 (Linux; Android 15; Pixel 9) AppleWebKit/537.36 Chrome/140.0', false],
])('%s is iOS: %s', (agent, expected) => {
  vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue(agent);
  expect(hasIosUserAgent()).toBe(expected);
});
