import { imageMime as sniffImageMime } from '#lib/media-signatures.js';
import { appMime } from '#lib/mime.js';

import { electronBridge } from './electron.js';
import type { FileFilter } from './file-dialog-types.js';

export type SaveOutcome = 'saved' | 'cancelled' | 'failed';

/** Electron saves through its native dialog, over IPC. */
export function savesNatively(): boolean {
  return electronBridge() !== undefined;
}

export function capturesFromCamera(): boolean {
  return typeof matchMedia === 'function' && matchMedia('(pointer: coarse)').matches;
}

export async function saveFile(
  url: string,
  filename: string,
  askLocation = true
): Promise<SaveOutcome> {
  try {
    const blob = await (await fetch(url)).blob();
    const bytes = new Uint8Array(await blob.arrayBuffer());
    const mime =
      [mimeFromName(filename), blob.type, sniffImageMime(bytes) ?? ''].find(
        (candidate) => candidate !== '' && candidate !== 'application/octet-stream'
      ) ?? 'application/octet-stream';
    const safeName = safeFileName(filename);
    const name = /\.[^.]+$/u.test(safeName) ? safeName : withExtension(safeName, mime);

    const electron = electronBridge();
    if (!electron) return 'failed';
    const saved = await electron.saveFile({
      name,
      bytes,
      filters: mimeFromName(name) === 'application/octet-stream' ? [] : (filtersFor(mime) ?? []),
      askLocation,
    });
    return saved === null ? 'cancelled' : 'saved';
  } catch (error) {
    console.debug('[hypokrates files] save failed', error);
    return 'failed';
  }
}

export async function saveUrl(
  url: string,
  filename: string,
  askLocation = true
): Promise<SaveOutcome> {
  if (savesNatively()) return saveFile(url, filename, askLocation);

  const link = document.createElement('a');
  link.href = url;
  link.download = filename;
  link.click();
  return 'saved';
}

export async function saveBytes(
  bytes: Uint8Array<ArrayBuffer>,
  filename: string,
  mime: string,
  askLocation = true
): Promise<SaveOutcome> {
  const url = URL.createObjectURL(new Blob([bytes], { type: mime }));
  try {
    return await saveUrl(url, filename, askLocation);
  } finally {
    URL.revokeObjectURL(url);
  }
}

export function sharesNatively(): boolean {
  return electronBridge()?.platform === 'darwin';
}

export function sharesLinks(): boolean {
  return typeof navigator.share === 'function';
}

export async function shareLink(url: string): Promise<void> {
  await navigator.share({ url });
}

export async function shareFile(url: string, filename: string): Promise<SaveOutcome> {
  try {
    const electron = electronBridge();
    if (!electron) return 'failed';
    const name = filename.split(/[\\/]/).pop() || 'attachment';
    const bytes = new Uint8Array(await (await fetch(url)).arrayBuffer());
    await electron.shareFile({ name, bytes });
    return 'saved';
  } catch (error) {
    console.debug('[hypokrates files] share failed', error);
    return 'failed';
  }
}

/** The native picker hands back a path, which carries no media type. */
function safeFileName(name: string): string {
  return name.replace(/[\\/:*?"<>|]/gu, '_').trim() || 'file';
}

function withExtension(filename: string, mimeType: string): string {
  if (mimeFromName(filename) === mimeType) return filename;
  const extension = appMime.getExtension(mimeType);
  return extension ? `${filename}.${extension}` : filename;
}

export function mimeFromName(name: string): string {
  return (name.includes('.') ? appMime.getType(name) : null) ?? 'application/octet-stream';
}

const AMBIGUOUS_MIMES = new Set(['', 'application/octet-stream', 'application/ogg']);

function typeScriptNamedVideo(file: File): boolean {
  return file.type.startsWith('video/') && /\.m?ts$/i.test(file.name);
}

export function withResolvedMime(file: File): File {
  if (!AMBIGUOUS_MIMES.has(file.type) && !typeScriptNamedVideo(file)) return file;
  const mime = mimeFromName(file.name);
  if (mime === 'application/octet-stream') return file;
  return new File([file], file.name, { type: mime, lastModified: file.lastModified });
}

/** `null` when the caller should fall back to `<input type="file">`. */
export async function pickFiles(
  accept: string,
  onFailure?: (error: unknown) => void
): Promise<File[] | null> {
  const electron = electronBridge();
  if (electron) {
    try {
      const picked = await electron.pickFiles({
        filters: filtersFor(accept) ?? [],
        multiple: true,
      });
      if (picked === null) return [];
      return picked.map(({ name, bytes }) => new File([bytes], name, { type: mimeFromName(name) }));
    } catch (error) {
      console.debug('[hypokrates files] native pick failed', error);
      onFailure?.(error);
      return [];
    }
  }

  return null;
}

const WILDCARD_EXTENSIONS: Record<string, string[]> = {
  audio: ['mp3', 'm4a', 'aac', 'ogg', 'oga', 'opus', 'flac', 'wav', 'weba'],
  image: ['png', 'jpg', 'jpeg', 'gif', 'webp', 'avif', 'apng', 'heic', 'heif', 'svg'],
  video: ['mp4', 'm4v', 'mov', 'webm', 'mkv', 'ogv', '3gp'],
};

/** Maps an `accept` attribute onto the extension lists the native dialog wants. */
export function filtersFor(accept: string): FileFilter[] | undefined {
  const wanted = accept
    .split(',')
    .map((entry) => entry.trim().toLowerCase())
    .filter(Boolean);
  if (wanted.length === 0 || wanted.includes('*/*') || wanted.includes('*')) return undefined;

  const extensions = new Set<string>();
  for (const entry of wanted) {
    if (entry.startsWith('.') && entry.length > 1) {
      extensions.add(entry.slice(1));
      continue;
    }
    const wildcard = entry.endsWith('/*') ? WILDCARD_EXTENSIONS[entry.slice(0, -2)] : undefined;
    for (const extension of wildcard ?? appMime.getAllExtensions(entry) ?? []) {
      extensions.add(extension);
    }
  }

  return extensions.size > 0 ? [{ name: 'Supported', extensions: [...extensions] }] : undefined;
}
