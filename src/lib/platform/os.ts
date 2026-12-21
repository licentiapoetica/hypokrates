/** iPadOS reports a Mac user agent, so touch support tells the two apart. */
export function hasIosUserAgent(): boolean {
  if (typeof navigator === 'undefined') return false;
  const agent = navigator.userAgent;
  return (
    /iPhone|iPad|iPod/.test(agent) || (/Macintosh/.test(agent) && navigator.maxTouchPoints > 1)
  );
}

export function supportsKeyboardShortcuts(): boolean {
  return typeof matchMedia !== 'function' || matchMedia('(any-pointer: fine)').matches;
}

export function supportsTouch(): boolean {
  return typeof matchMedia === 'function' && matchMedia('(any-pointer: coarse)').matches;
}
