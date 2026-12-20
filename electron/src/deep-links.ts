// Keep callback schemes aligned with the builder configs and nativeRedirectUri.
export function deepLinkSchemes(identifier: string): string[] {
  return identifier === 'io.github.licentiapoetica.hypokrates' ||
    identifier === 'io.github.licentiapoetica.hypokrates.sandboxed'
    ? ['io.github.licentiapoetica.hypokrates', 'hypokrates', 'matrix']
    : ['io.github.licentiapoetica.hypokrates.next', 'matrix'];
}

export function deepLinksIn(argv: string[], schemes: string[]): string[] {
  return argv.filter((arg) => {
    try {
      const url = new URL(arg);
      return (
        schemes.includes(url.protocol.slice(0, -1)) ||
        (url.protocol === 'https:' &&
          ['link.sable.moe', 'matrix.to'].includes(url.host) &&
          url.hash.startsWith('#/'))
      );
    } catch {
      return false;
    }
  });
}
