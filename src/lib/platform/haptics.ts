export function hapticFeedback(style: 'light' | 'medium' = 'light'): void {
  try {
    if (typeof navigator !== 'undefined' && typeof navigator.vibrate === 'function') {
      navigator.vibrate(style === 'medium' ? 20 : 10);
    }
  } catch {
    return;
  }
}
