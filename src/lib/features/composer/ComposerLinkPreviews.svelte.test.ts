// @vitest-environment happy-dom

import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';

vi.mock('#lib/core/context.js');

import { previewWhitelistEntry } from '#lib/features/room/media/link-preview.js';
import { preferences } from '#lib/settings/preferences.svelte.js';

import ComposerLinkPreviews from './ComposerLinkPreviews.svelte';

const fetch = vi.fn<typeof globalThis.fetch>();

beforeEach(() => {
  fetch.mockImplementation(() =>
    Promise.resolve(Response.json({ title: 'A video', author_name: 'A channel' }))
  );
  vi.stubGlobal('fetch', fetch);
});

afterEach(() => {
  preferences.youtubeEmbeds = true;
  fetch.mockReset();
  vi.unstubAllGlobals();
});

test('each link can be dismissed on its own', async () => {
  const onDismiss = vi.fn();
  render(ComposerLinkPreviews, {
    urls: ['https://a.example/', 'https://b.example/'],
    encrypted: false,
    onDismiss,
  });

  await userEvent.click(screen.getByRole('button', { name: /b\.example/ }));
  expect(onDismiss).toHaveBeenCalledExactlyOnceWith('https://b.example/');
});

test('a loaded preview shows its site and title', async () => {
  const url = 'https://a.example/';
  render(ComposerLinkPreviews, {
    urls: [url],
    encrypted: false,
    onDismiss: vi.fn(),
    loadLinkPreview: () =>
      Promise.resolve({ ...previewWhitelistEntry(url), title: 'A page', site_name: 'A site' }),
  });

  expect(await screen.findByText('A page')).toBeInTheDocument();
  expect(screen.getByText('A site')).toBeInTheDocument();
  expect(fetch).not.toHaveBeenCalled();
});

test('a YouTube link shows its title and thumbnail when the homeserver has no preview', async () => {
  const { container } = render(ComposerLinkPreviews, {
    urls: ['https://youtu.be/hhhhhhhhhhh'],
    encrypted: false,
    onDismiss: vi.fn(),
    loadLinkPreview: () => Promise.resolve(null),
  });

  expect(await screen.findByText('A video')).toBeInTheDocument();
  expect(screen.getByText('A channel')).toBeInTheDocument();
  expect(container.querySelector('img')).toHaveAttribute(
    'src',
    'https://i.ytimg.com/vi/hhhhhhhhhhh/hqdefault.jpg'
  );
});

test.each([
  { encrypted: true, embeds: true },
  { encrypted: null, embeds: true },
  { encrypted: false, embeds: false },
])(
  'asks YouTube nothing with encrypted $encrypted and embeds $embeds',
  async ({ encrypted, embeds }) => {
    preferences.youtubeEmbeds = embeds;
    const url = 'https://youtu.be/iiiiiiiiiii';
    const loadLinkPreview = vi.fn(() => Promise.resolve(null));
    const { container } = render(ComposerLinkPreviews, {
      urls: [url],
      encrypted,
      onDismiss: vi.fn(),
      loadLinkPreview,
    });

    await vi.waitFor(() => {
      expect(loadLinkPreview).toHaveBeenCalledWith(url);
    });
    expect(screen.getByText(url)).toBeInTheDocument();
    expect(fetch).not.toHaveBeenCalled();
    expect(container.querySelector('img')).toBeNull();
  }
);
