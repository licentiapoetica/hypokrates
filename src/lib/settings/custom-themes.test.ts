// @vitest-environment happy-dom

import { afterEach, expect, test, vi } from 'vitest';

const themeFiles = vi.hoisted(() => ({
  watchesThemeFiles: vi.fn(() => true),
  readThemeFile: vi.fn(),
}));
vi.mock('#lib/platform/theme-files.js', () => themeFiles);

import {
  customThemes,
  hydrateCatalogThemes,
  installCustomTheme,
  installCustomTweak,
  linkThemeFile,
  removeCustomTheme,
  removeCustomTweak,
  replaceCustomThemes,
  updateCatalogThemes,
  watchThemeFiles,
} from './custom-themes.svelte.js';

afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  replaceCustomThemes({
    themes: [],
    tweaks: [],
    lightThemeId: null,
    darkThemeId: null,
    enabledTweakIds: [],
  });
  localStorage.clear();
});

test('removing the selected theme falls back to the built-in one', () => {
  installCustomTheme({ id: 'night', name: 'Night', kind: 'dark', css: '/* @hypokrates-theme */' });
  expect(customThemes.darkThemeId).toBe('night');

  removeCustomTheme('night');

  expect(customThemes.themes).toEqual([]);
  expect(customThemes.darkThemeId).toBeNull();
  expect(localStorage.getItem('hypokrates-custom-themes')).not.toContain('night');
});

test('installing a theme without activation preserves the current selection', () => {
  installCustomTheme(
    { id: 'night', name: 'Night', kind: 'dark', css: '/* @hypokrates-theme */' },
    false
  );

  expect(customThemes.themes.map((theme) => theme.id)).toEqual(['night']);
  expect(customThemes.darkThemeId).toBeNull();
});

test('removing a tweak also disables it', () => {
  installCustomTweak({ id: 'round', name: 'Round', css: '/* @hypokrates-tweak */' });
  expect(customThemes.enabledTweakIds).toEqual(['round']);

  removeCustomTweak('round');

  expect(customThemes.tweaks).toEqual([]);
  expect(customThemes.enabledTweakIds).toEqual([]);
});

const CATALOG_THEME = 'https://themes.example/main/themes/night.css';

function holdEmptyCatalogTheme(): void {
  replaceCustomThemes({
    themes: [{ id: 'night', name: 'Night', kind: 'dark', css: '', source: CATALOG_THEME }],
    tweaks: [],
    lightThemeId: null,
    darkThemeId: 'night',
    enabledTweakIds: [],
  });
}

test('a catalog theme synced without css is refetched and persisted', async () => {
  const fetchMock = vi.fn(() => Promise.resolve(new Response('/* @hypokrates-theme */')));
  vi.stubGlobal('fetch', fetchMock);
  holdEmptyCatalogTheme();

  await Promise.all([hydrateCatalogThemes(), hydrateCatalogThemes()]);

  expect(fetchMock).toHaveBeenCalledTimes(1);
  expect(customThemes.themes[0]?.css).toBe('/* @hypokrates-theme */');
  expect(localStorage.getItem('hypokrates-custom-themes')).toContain('@hypokrates-theme');
});

test('a failed catalog fetch is retried by the next hydration', async () => {
  const fetchMock = vi
    .fn<() => Promise<Response>>()
    .mockRejectedValueOnce(new Error('offline'))
    .mockResolvedValueOnce(new Response('/* @hypokrates-theme */'));
  vi.stubGlobal('fetch', fetchMock);
  vi.spyOn(console, 'debug').mockImplementation(() => undefined);
  holdEmptyCatalogTheme();

  await hydrateCatalogThemes();
  expect(customThemes.themes[0]?.css).toBe('');

  await hydrateCatalogThemes();
  expect(customThemes.themes[0]?.css).toBe('/* @hypokrates-theme */');
});

test('an installed catalog theme is refreshed from the catalog and persisted', async () => {
  const fetchMock = vi.fn(() => Promise.resolve(new Response('/* @hypokrates-theme new */')));
  vi.stubGlobal('fetch', fetchMock);
  replaceCustomThemes({
    themes: [
      {
        id: 'night',
        name: 'Night',
        kind: 'dark',
        css: '/* @hypokrates-theme old */',
        source: CATALOG_THEME,
      },
    ],
    tweaks: [],
    lightThemeId: null,
    darkThemeId: 'night',
    enabledTweakIds: [],
  });

  await updateCatalogThemes();

  expect(fetchMock).toHaveBeenCalledWith(
    CATALOG_THEME,
    expect.objectContaining({ cache: 'no-cache' })
  );
  expect(customThemes.themes[0]?.css).toBe('/* @hypokrates-theme new */');
  expect(localStorage.getItem('hypokrates-custom-themes')).toContain('new');

  await updateCatalogThemes();
  expect(fetchMock).toHaveBeenCalledTimes(1);
});

test('a failed refresh keeps the installed css and is retried at once', async () => {
  vi.useFakeTimers({ toFake: ['Date'] });
  vi.setSystemTime(Date.now() + 7 * 60 * 60_000);
  const fetchMock = vi
    .fn<() => Promise<Response>>()
    .mockRejectedValueOnce(new Error('offline'))
    .mockResolvedValueOnce(new Response('/* @hypokrates-theme new */'));
  vi.stubGlobal('fetch', fetchMock);
  vi.spyOn(console, 'debug').mockImplementation(() => undefined);
  replaceCustomThemes({
    themes: [],
    tweaks: [
      { id: 'round', name: 'Round', css: '/* tweak old */', source: CATALOG_THEME },
      { id: 'mine', name: 'Mine', css: '/* local */' },
    ],
    lightThemeId: null,
    darkThemeId: null,
    enabledTweakIds: [],
  });

  try {
    await updateCatalogThemes();
    expect(customThemes.tweaks[0]?.css).toBe('/* tweak old */');

    await updateCatalogThemes();
    expect(customThemes.tweaks[0]?.css).toBe('/* @hypokrates-theme new */');
    expect(customThemes.tweaks[1]?.css).toBe('/* local */');
    expect(fetchMock).toHaveBeenCalledTimes(2);
  } finally {
    vi.useRealTimers();
  }
});

const night = '/* @hypokrates-theme\nname: Night\nkind: dark\n*/ :root { --bg: #000; }';
const dusk = '/* @hypokrates-theme\nname: Dusk\nkind: dark\n*/ :root { --bg: #111; }';

async function poll(): Promise<void> {
  await vi.advanceTimersByTimeAsync(1000);
}

function watch(): () => void {
  vi.useFakeTimers();
  return watchThemeFiles();
}

test('a linked theme file reloads when it changes on disk', async () => {
  installCustomTheme({ id: 'night', name: 'Night', kind: 'dark', css: night });
  linkThemeFile('night', { path: '/home/me/night.hypokrates.css', modified: 1, css: night });
  themeFiles.readThemeFile.mockResolvedValueOnce({ path: '', modified: 2, css: dusk });
  const stop = watch();

  await poll();
  expect(themeFiles.readThemeFile).toHaveBeenCalledWith('/home/me/night.hypokrates.css', 1);
  expect(customThemes.themes[0]).toMatchObject({ id: 'night', name: 'Dusk', css: dusk });
  expect(customThemes.darkThemeId).toBe('night');

  await poll();
  expect(themeFiles.readThemeFile).toHaveBeenLastCalledWith('/home/me/night.hypokrates.css', 2);
  stop();
});

test('a linked file that turns into another kind of theme is ignored', async () => {
  installCustomTheme({ id: 'night', name: 'Night', kind: 'dark', css: night });
  linkThemeFile('night', { path: '/home/me/night.hypokrates.css', modified: 1, css: night });
  themeFiles.readThemeFile.mockResolvedValueOnce({
    path: '',
    modified: 2,
    css: night.replace('kind: dark', 'kind: light'),
  });
  const stop = watch();

  await poll();
  expect(customThemes.themes[0].css).toBe(night);
  stop();
});

test('removing a linked theme stops watching its file', async () => {
  installCustomTheme({ id: 'night', name: 'Night', kind: 'dark', css: night });
  linkThemeFile('night', { path: '/home/me/night.hypokrates.css', modified: 1, css: night });
  removeCustomTheme('night');
  const stop = watch();

  await poll();
  expect(themeFiles.readThemeFile).not.toHaveBeenCalled();
  stop();
});
