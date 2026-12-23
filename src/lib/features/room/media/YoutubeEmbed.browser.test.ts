import { afterEach, expect, test, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';

vi.mock('#lib/core/context.js', async () => {
  const mock = await import('#lib/core/__mocks__/context.js');
  return { useCoreClient: () => mock.core, provideCoreClient: vi.fn() };
});
vi.mock('#lib/rooms/room-list.svelte.js', async (importOriginal) => ({
  ...(await importOriginal<typeof import('#lib/rooms/room-list.svelte.js')>()),
  useRoomList: () => ({ rooms: [] }),
}));

import { core } from '#lib/core/__mocks__/context.js';
import { TIMELINE_LAYOUT_STYLE } from '#lib/features/room/timeline/timeline-layout.js';
import TimelineItemHarness from '#lib/features/room/timeline/TimelineItemHarness.test.svelte';

import { timelineItem, withRowFields } from '../../../../../tests/e2e/fixtures/timeline-items';

afterEach(async () => {
  document.body.removeAttribute('style');
  vi.unstubAllGlobals();
  await page.viewport(414, 800);
});

test.each([
  ['bubble', 360],
  ['bubble', 1280],
  ['modern', 360],
  ['modern', 1280],
  ['compact', 360],
  ['compact', 1280],
] as const)('the player is large but fits a %s timeline %i pixels wide', async (layout, width) => {
  await page.viewport(width, 800);
  document.body.style.cssText = `${TIMELINE_LAYOUT_STYLE};--timeline-bubble-width:${width < 480 ? '100%' : 'fit-content'}`;
  const title = 'A video whose title runs well past the width of a phone screen in one line';
  vi.stubGlobal(
    'fetch',
    vi.fn<typeof fetch>(() => Promise.resolve(Response.json({ title, author_name: 'A channel' })))
  );
  const url = 'https://youtu.be/aaaaaaaaaaa';
  const item = withRowFields({
    ...timelineItem('video', url),
    content: {
      kind: 'message',
      body: url,
      html: `<a href="${url}">${url}</a>`,
      msgtype: 'text',
      edited: false,
      jumbo: null,
    },
  });
  await render(TimelineItemHarness, {
    core,
    item: { item, collapsed: false, layout, encrypted: false },
  });
  await expect.element(page.getByRole('button', { name: `Play ${title}` })).toBeVisible();
  const embed = document.querySelector('.youtube-embed')?.getBoundingClientRect();
  if (!embed) throw new Error('the embed is not rendered');
  expect(embed.right).toBeLessThanOrEqual(width);
  if (width >= 1280) expect(embed.width).toBe(640);
  else expect(embed.width).toBeGreaterThan(200);
});
