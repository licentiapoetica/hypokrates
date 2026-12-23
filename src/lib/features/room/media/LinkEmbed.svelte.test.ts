// @vitest-environment happy-dom

import { render, screen } from '@testing-library/svelte';
import { userEvent } from '@testing-library/user-event';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';

vi.mock('#lib/core/context.js');
vi.mock('#lib/config/runtime-config.js', () => ({
  runtimeConfig: () => Promise.resolve({ embeds: { serviceUrl: null } }),
}));

import { preferences } from '#lib/settings/preferences.svelte.js';

import LinkEmbed from './LinkEmbed.svelte';
import { previewWhitelistEntry } from './link-preview.js';

declare const window: Window & { happyDOM: { settings: { disableIframePageLoading: boolean } } };
window.happyDOM.settings.disableIframePageLoading = true;

const fetch = vi.fn<typeof globalThis.fetch>();

beforeEach(() => {
  fetch.mockImplementation(() =>
    Promise.resolve(Response.json({ title: 'A video', author_name: 'A channel' }))
  );
  vi.stubGlobal('fetch', fetch);
});

afterEach(() => {
  preferences.youtubeEmbeds = true;
  preferences.encryptedYoutubeDetails = false;
  preferences.urlPreviews = false;
  fetch.mockReset();
  vi.unstubAllGlobals();
});

test('shows the title and loads the player only on play', async () => {
  const url = 'https://youtu.be/aaaaaaaaaaa?t=42';
  const { container } = render(LinkEmbed, { url, encrypted: false });
  const play = await screen.findByRole('button', { name: 'Play A video' });
  expect(screen.getByRole('link', { name: 'A channel A video' })).toHaveAttribute('href', url);
  expect(play.querySelector('img')).toHaveAttribute(
    'src',
    'https://i.ytimg.com/vi/aaaaaaaaaaa/hqdefault.jpg'
  );
  expect(container.querySelector('iframe')).toBeNull();

  await userEvent.click(play);
  expect(container.querySelector('iframe')).toHaveAttribute(
    'src',
    'https://www.youtube-nocookie.com/embed/aaaaaaaaaaa?autoplay=1&start=42'
  );
});

test.each([true, null])(
  'asks YouTube nothing before play when encrypted is %s',
  async (encrypted) => {
    const url = 'https://youtu.be/ddddddddddd';
    const { container } = render(LinkEmbed, { url, encrypted });
    const play = await screen.findByRole('button', { name: `Play ${url}` });
    expect(fetch).not.toHaveBeenCalled();
    expect(container.querySelector('img')).toBeNull();
    await userEvent.click(play);
    expect(container.querySelector('iframe')).not.toBeNull();
  }
);

test('encrypted rooms load the title and thumbnail once opted in', async () => {
  preferences.encryptedYoutubeDetails = true;
  const { container } = render(LinkEmbed, { url: 'https://youtu.be/eeeeeeeeeee', encrypted: true });
  await screen.findByRole('button', { name: 'Play A video' });
  expect(container.querySelector('img')).not.toBeNull();
});

test('a video that cannot be embedded falls back to the plain preview', async () => {
  preferences.urlPreviews = true;
  fetch.mockResolvedValue(new Response(null, { status: 401 }));
  const url = 'https://youtu.be/fffffffffff';
  render(LinkEmbed, {
    url,
    encrypted: false,
    bundled: { ...previewWhitelistEntry(url), title: 'From the server' },
  });
  await vi.waitFor(() => {
    expect(screen.queryByRole('button')).toBeNull();
  });
  expect(screen.getByRole('link', { name: 'From the server' })).toBeInTheDocument();
});

test('turning embeds off contacts nobody', () => {
  preferences.youtubeEmbeds = false;
  render(LinkEmbed, { url: 'https://youtu.be/ggggggggggg', encrypted: false });
  expect(screen.queryByRole('button')).toBeNull();
  expect(fetch).not.toHaveBeenCalled();
});
