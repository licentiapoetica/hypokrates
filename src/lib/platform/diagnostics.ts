import { isElectron } from './electron.js';

export interface DiagnosticsSystemInfo {
  appVersion: string;
  platform: string;
  osVersion: string;
  userAgent: string;
}

export function collectSystemInfo(): DiagnosticsSystemInfo {
  return {
    appVersion: import.meta.env.VITE_APP_VERSION ?? '',
    platform: isElectron() ? 'desktop' : 'web',
    osVersion: '',
    userAgent: navigator.userAgent,
  };
}

const WEB_OS_NAMES: readonly (readonly [RegExp, string])[] = [
  [/Android/, 'Android'],
  [/iPhone|iPad|iPod/, 'iOS'],
  [/Macintosh|Mac OS X/, 'macOS'],
  [/Windows/, 'Windows'],
  [/CrOS/, 'ChromeOS'],
  [/Linux|X11/, 'Linux'],
];

const WEB_BROWSER_NAMES: readonly (readonly [RegExp, string])[] = [
  [/Edg\//, 'Edge'],
  [/OPR\//, 'Opera'],
  [/Firefox\/|FxiOS\//, 'Firefox'],
  [/Chrome\/|CriOS\//, 'Chrome'],
  [/Safari\//, 'Safari'],
];

function webOsName(userAgent: string): string | undefined {
  return WEB_OS_NAMES.find(([pattern]) => pattern.test(userAgent))?.[1];
}

export function webDeviceLabel(userAgent: string): string {
  const os = webOsName(userAgent);
  const browser = WEB_BROWSER_NAMES.find(([pattern]) => pattern.test(userAgent))?.[1];
  if (browser && os) return `${browser} for ${os}`;
  return browser ?? os ?? 'Web';
}

interface HighEntropyValues {
  architecture?: string;
  bitness?: string;
}

async function webArchitecture(): Promise<string | undefined> {
  const data = (
    navigator as Navigator & {
      userAgentData?: { getHighEntropyValues: (hints: string[]) => Promise<HighEntropyValues> };
    }
  ).userAgentData;
  if (!data) return undefined;

  const values = await data
    .getHighEntropyValues(['architecture', 'bitness'])
    .catch((error: unknown) => {
      console.debug('[hypokrates diagnostics] architecture unavailable', error);
      return undefined;
    });
  if (!values?.architecture) return undefined;
  return values.bitness ? `${values.architecture} ${values.bitness}-bit` : values.architecture;
}

export function webPlatformLabel(userAgent: string, architecture: string | undefined): string {
  const name = webOsName(userAgent) ?? 'unknown';
  return architecture === undefined ? name : `${name} (${architecture})`;
}

export async function describePlatform(): Promise<string> {
  return webPlatformLabel(navigator.userAgent, await webArchitecture());
}

export function issueEnvironment(platform: string, homeserver = ''): string {
  const userAgent = typeof navigator === 'undefined' ? 'unknown' : navigator.userAgent;
  const version = `v${import.meta.env.VITE_APP_VERSION ?? 'dev'}`;
  const lines = [`- OS: ${platform}`, `- Browser: ${userAgent}`, `- Hypokrates: ${version}`];
  if (homeserver) lines.push(`- Homeserver: ${homeserver}`);
  return lines.join('\n');
}

export function devicePlatformLabel(): string {
  if (isElectron()) return webOsName(navigator.userAgent) ?? 'Desktop';
  return webDeviceLabel(navigator.userAgent);
}

export function issuePlatform(): string {
  return isElectron() ? devicePlatformLabel() : 'Web';
}
