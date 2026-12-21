const permissionNames = ['local-network', 'loopback-network', 'local-network-access'];

export class LocalNetworkBlockedError extends Error {
  override readonly name = 'LocalNetworkBlockedError';

  constructor(readonly host: string) {
    super(host);
  }
}

const privateRanges = [
  /^10\./,
  /^127\./,
  /^169\.254\./,
  /^172\.(1[6-9]|2\d|3[01])\./,
  /^192\.168\./,
  /^\[(::1|f[cd][0-9a-f]{2}:.*|fe[89ab][0-9a-f]:.*)\]$/i,
];

export function isLocalNetworkHost(hostname: string): boolean {
  const host = hostname.toLowerCase();
  return (
    host === 'localhost' ||
    host.endsWith('.localhost') ||
    host.endsWith('.local') ||
    privateRanges.some((range) => range.test(host))
  );
}

export async function localNetworkDenied(): Promise<boolean> {
  const permissions = globalThis.navigator.permissions as Permissions | undefined;
  if (permissions === undefined) return false;
  for (const name of permissionNames) {
    try {
      const status = await permissions.query({ name } as unknown as PermissionDescriptor);
      if (status.state === 'denied') return true;
    } catch {
      continue;
    }
  }
  return false;
}

export async function withLocalNetworkAccess(
  serviceUrl: string,
  connect: () => Promise<void>
): Promise<void> {
  try {
    await connect();
  } catch (error) {
    const origin = new URL(serviceUrl.replace(/^ws/, 'http'));
    if (!isLocalNetworkHost(origin.hostname)) throw error;
    try {
      await fetch(origin, { mode: 'no-cors' });
    } catch {
      throw new LocalNetworkBlockedError(origin.hostname);
    }
    await connect();
  }
}
