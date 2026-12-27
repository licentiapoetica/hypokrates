import { afterEach, beforeEach, expect, test, vi } from 'vitest';

const { write } = vi.hoisted(() => ({
  write: vi.fn(),
}));

import { ClipboardFocusLost, copyImage } from './clipboard';

const png = new Blob([new Uint8Array([1, 2, 3])], { type: 'image/png' });
beforeEach(() => {
  vi.clearAllMocks();
  write.mockResolvedValue(undefined);
  vi.stubGlobal('navigator', { clipboard: { write } });
  vi.stubGlobal(
    'ClipboardItem',
    class {
      constructor(readonly data: Record<string, Blob | Promise<Blob>>) {}
    }
  );
});
afterEach(() => vi.unstubAllGlobals());

test('web copy passes the PNG promise to the clipboard within the user gesture', async () => {
  const pending = Promise.resolve(png);
  const copying = copyImage(pending);
  expect(write).toHaveBeenCalledOnce();
  expect(write).toHaveBeenCalledWith([expect.objectContaining({ data: { 'image/png': pending } })]);
  await copying;
});

test('Wayland reports a copy that lost focus before the write landed', async () => {
  const pending = Promise.withResolvers<undefined>();
  write.mockReturnValueOnce(pending.promise);
  const target = new EventTarget();
  vi.stubGlobal('window', target);
  vi.stubGlobal('hypokratesElectron', { wayland: true });
  const copying = copyImage(png);
  target.dispatchEvent(new Event('blur'));
  pending.resolve(undefined);
  await expect(copying).rejects.toBeInstanceOf(ClipboardFocusLost);
});

test('Wayland copies that keep focus succeed', async () => {
  vi.stubGlobal('window', new EventTarget());
  vi.stubGlobal('hypokratesElectron', { wayland: true });
  await expect(copyImage(png)).resolves.toBeUndefined();
});

test('losing focus does not fail the copy off Wayland', async () => {
  const pending = Promise.withResolvers<undefined>();
  write.mockReturnValueOnce(pending.promise);
  const target = new EventTarget();
  vi.stubGlobal('window', target);
  vi.stubGlobal('hypokratesElectron', { wayland: false });
  const copying = copyImage(png);
  target.dispatchEvent(new Event('blur'));
  pending.resolve(undefined);
  await expect(copying).resolves.toBeUndefined();
});
