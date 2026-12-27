import { electronBridge } from './electron';

export function isDesktopAuthClient(): boolean {
  return !!electronBridge();
}

export async function openSystemAuthUrl(url: string): Promise<void> {
  const electron = electronBridge();
  if (!electron) throw new Error('System browser fallback requires a desktop app');
  if (!['https:', 'http:'].includes(new URL(url).protocol)) {
    throw new Error('Authentication requires an HTTP or HTTPS URL');
  }
  await electron.openAuthInSystemBrowser(url);
}

export async function startAuthLoopback(): Promise<string> {
  const electron = electronBridge();
  if (!electron) throw new Error('Loopback redirects require a desktop app');
  return electron.startAuthLoopback();
}

export async function closeAuthLoopback(): Promise<void> {
  await electronBridge()?.closeAuthLoopback();
}

export interface ExternalAuthWindow {
  window?: Window;
  navigate: (url: string) => Promise<void>;
  close: () => void | Promise<void>;
}

export function openExternalAuthWindow(name: string): ExternalAuthWindow | null {
  if (electronBridge()) {
    return {
      navigate: openSystemAuthUrl,
      close: () => {},
    };
  }
  const popup = window.open('about:blank', name, 'popup,width=520,height=720');
  if (!popup) return null;

  return {
    window: popup,
    navigate: (url) => {
      popup.location.replace(url);
      return Promise.resolve();
    },
    close: () => {
      popup.close();
    },
  };
}

export async function openExternalAuthUrl(url: string): Promise<void> {
  const browser = openExternalAuthWindow(`hypokrates-auth-${crypto.randomUUID()}`);
  if (!browser) throw new Error('Authentication popup was blocked');
  try {
    await browser.navigate(url);
  } catch (error) {
    await browser.close();
    throw error;
  }
}
