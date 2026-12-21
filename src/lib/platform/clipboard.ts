import { electronBridge } from './electron.js';

/** Wayland drops clipboard writes from a window that no longer has focus. */
export class ClipboardFocusLost extends Error {}

export async function copyImage(png: Blob | Promise<Blob>): Promise<void> {
  const write = navigator.clipboard.write([new ClipboardItem({ 'image/png': png })]);
  if (!electronBridge()?.wayland) return write;
  const focus = { lost: false };
  const blur = (): void => {
    focus.lost = true;
  };
  window.addEventListener('blur', blur);
  try {
    await write;
  } finally {
    window.removeEventListener('blur', blur);
  }
  if (focus.lost) throw new ClipboardFocusLost('Hypokrates lost focus before the image was copied');
}

export async function copyText(text: string): Promise<void> {
  await navigator.clipboard.writeText(text);
}
