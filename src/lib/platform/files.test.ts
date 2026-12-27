import { afterEach, expect, test, vi } from 'vitest';

import {
  filtersFor,
  mimeFromName,
  pickFiles,
  saveUrl,
  saveFile,
  savesNatively,
  shareFile,
  sharesNatively,
  withResolvedMime,
} from './files';
import type { ElectronBridge } from './electron';

afterEach(() => {
  vi.unstubAllGlobals();
});

function stubElectron(bridge: Partial<ElectronBridge>): void {
  vi.stubGlobal('hypokratesElectron', bridge satisfies Partial<ElectronBridge>);
}

test.each([
  ['darwin', true],
  ['win32', false],
  ['linux', false],
] as const)('Electron native sharing on %s is %s', (platform, supported) => {
  stubElectron({ platform });
  expect(sharesNatively()).toBe(supported);
});

test('Electron passes file bytes to its native share bridge', async () => {
  const share = vi.fn().mockResolvedValue(undefined);
  stubElectron({ platform: 'darwin', shareFile: share });
  vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response(new Uint8Array([1, 2, 3]))));

  await expect(shareFile('blob:wave', 'wave.png')).resolves.toBe('saved');
  expect(share).toHaveBeenCalledWith({ name: 'wave.png', bytes: new Uint8Array([1, 2, 3]) });
});

test('Electron share failures are reported as failures', async () => {
  stubElectron({ platform: 'darwin', shareFile: vi.fn().mockRejectedValue(new Error('failed')) });
  vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response(new Uint8Array([1]))));
  await expect(shareFile('blob:wave', 'wave.png')).resolves.toBe('failed');
});

test('the media type comes from the extension, which the path does not carry', () => {
  expect(mimeFromName('holiday.PNG')).toBe('image/png');
  expect(mimeFromName('clip.mov')).toBe('video/quicktime');
});

test('an archive and an animated png carry the type their handler needs', () => {
  expect(mimeFromName('hypokrates-emotes-1.zip')).toBe('application/zip');
  expect(mimeFromName('wave.apng')).toBe('image/apng');
});

test('native files use maintained MIME mappings beyond the media formats', () => {
  expect(mimeFromName('notes.md')).toBe('text/markdown');
  expect(mimeFromName('app.webmanifest')).toBe('application/manifest+json');
  expect(mimeFromName('voice.opus')).toBe('audio/opus');
});

test('an unknown or absent extension falls back to a generic type', () => {
  expect(mimeFromName('archive.zzz')).toBe('application/octet-stream');
  expect(mimeFromName('README')).toBe('application/octet-stream');
  expect(mimeFromName('png')).toBe('application/octet-stream');
});

test.each(['', 'application/octet-stream', 'application/ogg'])(
  'an ogg file reported as %j resolves to audio/ogg',
  (type) => {
    const file = new File([new Uint8Array(1)], 'memo.ogg', { type });
    expect(withResolvedMime(file).type).toBe('audio/ogg');
  }
);

test.each([
  ['main.ts', 'video/mp2t'],
  ['main.ts', 'video/vnd.dlna.mpeg-tts'],
  ['module.mts', 'video/mp2t'],
])('a TypeScript file named %s reported as %j is sent as source', (name, type) => {
  const file = new File([new Uint8Array(1)], name, { type });
  expect(withResolvedMime(file).type).toBe('application/typescript');
});

test('a file with a trustworthy type is left untouched', () => {
  const file = new File([new Uint8Array(1)], 'memo.ogg', { type: 'video/ogg' });
  expect(withResolvedMime(file)).toBe(file);
  const unknown = new File([new Uint8Array(1)], 'blob.zzz', { type: '' });
  expect(withResolvedMime(unknown)).toBe(unknown);
});

test('a wildcard accept expands to every extension of that type', () => {
  const filters = filtersFor('image/*');
  expect(filters).toHaveLength(1);
  expect(filters?.[0].extensions).toContain('png');
  expect(filters?.[0].extensions).toContain('webp');
  expect(filters?.[0].extensions).not.toContain('mp4');
});

test('an exact accept matches only that type', () => {
  expect(filtersFor('application/pdf')?.[0].extensions).toEqual(['pdf']);
});

test('native filters include MIME aliases and deduplicate explicit extensions', () => {
  const extensions = filtersFor('image/jpeg,.JPG,.camera')?.[0].extensions;
  expect(extensions).toEqual(['jpg', 'jpeg', 'jpe', 'camera']);
  expect(filtersFor('.pdf')?.[0].extensions).toEqual(['pdf']);
});

test('accepting anything leaves the dialog unfiltered', () => {
  expect(filtersFor('*/*')).toBeUndefined();
  expect(filtersFor('*')).toBeUndefined();
  expect(filtersFor('')).toBeUndefined();
});

test('an accept naming nothing known leaves the dialog unfiltered', () => {
  expect(filtersFor('application/x-nonesuch')).toBeUndefined();
});

test('a browser saves a url through a download link', async () => {
  const link = { click: vi.fn(), href: '', download: '' };
  vi.stubGlobal('document', { createElement: () => link });

  await expect(saveUrl('blob:clip', 'clip.mp4')).resolves.toBe('saved');

  expect(link).toMatchObject({ href: 'blob:clip', download: 'clip.mp4' });
  expect(link.click).toHaveBeenCalledOnce();
});

test('Electron saves natively, having a dialog of its own', () => {
  expect(savesNatively()).toBe(false);

  stubElectron({});

  expect(savesNatively()).toBe(true);
});

test('Electron opens the native dialog and hands back the files', async () => {
  const pick = vi
    .fn<ElectronBridge['pickFiles']>()
    .mockResolvedValue([{ name: 'photo.jpg', bytes: new Uint8Array([1, 2, 3]) }]);
  stubElectron({ pickFiles: pick });

  const files = await pickFiles('image/*');

  expect(pick).toHaveBeenCalledOnce();
  const request = pick.mock.calls[0][0];
  expect(request.multiple).toBe(true);
  expect(request.filters.flatMap((filter) => filter.extensions)).toContain('jpg');
  expect(files?.map(({ name, type }) => ({ name, type }))).toEqual([
    { name: 'photo.jpg', type: 'image/jpeg' },
  ]);
});

test('a cancelled Electron dialog leaves the caller without files', async () => {
  stubElectron({ pickFiles: vi.fn().mockResolvedValue([]) });

  expect(await pickFiles('image/*')).toEqual([]);
});

test('a refused Electron pick reports the failure rather than throwing', async () => {
  stubElectron({ pickFiles: vi.fn().mockRejectedValue(new Error('no dialog')) });
  const onFailure = vi.fn();

  await expect(pickFiles('image/*', onFailure)).resolves.toEqual([]);
  expect(onFailure).toHaveBeenCalled();
});

test.each([
  ['wave.png', 'image/png', filtersFor('image/png')],
  ['modpack.mrpack', 'application/octet-stream', []],
  ['modpack.mrpack', 'application/zip', []],
] as const)('Electron saves %s (%s) through the native dialog', async (name, type, filters) => {
  const save = vi.fn().mockResolvedValue({ path: '/tmp/download' });
  stubElectron({ saveFile: save });
  const response = new Response('attachment', { headers: { 'Content-Type': type } });
  vi.stubGlobal('fetch', vi.fn().mockResolvedValue(response));

  await expect(saveFile('blob:attachment', name)).resolves.toBe('saved');
  expect(save).toHaveBeenCalledWith(expect.objectContaining({ name, filters, askLocation: true }));
});

test('a cancelled Electron save is not reported as a failure', async () => {
  stubElectron({ saveFile: vi.fn().mockResolvedValue(null) });
  vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response(new Uint8Array([1]))));

  await expect(saveFile('blob:wave', 'wave.png')).resolves.toBe('cancelled');
});

test('an Electron download skips the dialog when it is not asked about', async () => {
  const save = vi.fn().mockResolvedValue({ path: '/dl/wave.png' });
  stubElectron({ saveFile: save });
  vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response(new Uint8Array([1, 2, 3]))));

  await expect(saveFile('blob:wave', 'wave.png', false)).resolves.toBe('saved');

  expect(save).toHaveBeenCalledWith(expect.objectContaining({ askLocation: false }));
});
