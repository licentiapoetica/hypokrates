import { contextBridge, ipcRenderer, type IpcRendererEvent } from 'electron';
import type {
  PickedFile,
  PickFilesRequest,
  SaveFileRequest,
  ThemeFileSnapshot,
} from '../../src/lib/platform/file-dialog-types';
import type { ScreenAudioListing } from '../../src/lib/platform/screen-audio-types';
import type {
  DesktopCallShortcut,
  DesktopCallShortcutEvent,
} from '../../src/lib/platform/call-shortcut-types';

interface ScreenShareCandidate {
  id: string;
  name: string;
  thumbnail: string;
}

type ScreenSharePick = (sources: ScreenShareCandidate[]) => Promise<string | null>;

let screenSharePick: ScreenSharePick | null = null;

contextBridge.exposeInMainWorld(
  '__HYPOKRATES_AUTO_UPDATE__',
  !process.argv.includes('--hypokrates-disable-auto-update')
);

ipcRenderer.on(
  'hypokrates-pick-screen',
  (_event, request: number, sources: ScreenShareCandidate[]) => {
    const pick = screenSharePick ?? (() => Promise.resolve(null));
    void pick(sources)
      .catch(() => null)
      .then((id) => {
        ipcRenderer.send('hypokrates-screen-picked', request, id);
      });
  }
);

contextBridge.exposeInMainWorld('hypokratesElectron', {
  setCallShortcuts: (bindings: DesktopCallShortcut[]) =>
    ipcRenderer.invoke('hypokrates-call-shortcuts', bindings) as Promise<void>,
  onCallShortcut: (callback: (event: DesktopCallShortcutEvent) => void) => {
    const listener = (_event: IpcRendererEvent, value: DesktopCallShortcutEvent) => {
      callback(value);
    };
    ipcRenderer.on('hypokrates-call-shortcut', listener);
    return () => {
      ipcRenderer.removeListener('hypokrates-call-shortcut', listener);
    };
  },
  platform: process.platform,
  systemVersion: process.getSystemVersion(),
  screenAudioAvailable: process.argv.includes('--hypokrates-screen-audio'),
  autostartAvailable: process.argv.includes('--hypokrates-autostart'),
  wayland: process.argv.includes('--hypokrates-wayland'),
  setBadge: (count: number, overlay: string | null) =>
    ipcRenderer.invoke('hypokrates-badge', count, overlay) as Promise<void>,
  setTaskbarProgress: (progress: number, mode: 'normal' | 'error') => {
    ipcRenderer.send('hypokrates-taskbar-progress', progress, mode);
  },
  keepDisplayAwake: (on: boolean) => {
    ipcRenderer.send('hypokrates-keep-display-awake', on);
  },
  setTrayCall: (call: 'quiet' | 'speaking' | null) => {
    ipcRenderer.send('hypokrates-tray-call', call);
  },
  onCaptureApps: (callback: (running: boolean) => void) => {
    const listener = (_event: IpcRendererEvent, running: boolean) => {
      callback(running);
    };
    ipcRenderer.on('hypokrates-capture-apps', listener);
    ipcRenderer.send('hypokrates-capture-apps-watch', true);
    return () => {
      ipcRenderer.removeListener('hypokrates-capture-apps', listener);
      ipcRenderer.send('hypokrates-capture-apps-watch', false);
    };
  },
  setShellMenu: (entries: unknown) =>
    ipcRenderer.invoke('hypokrates-shell-menu', entries) as Promise<void>,
  requestAttention: () => {
    ipcRenderer.send('hypokrates-request-attention');
  },
  clearWebCaches: () => ipcRenderer.invoke('hypokrates-clear-web-caches') as Promise<void>,
  dataDir: () => ipcRenderer.invoke('hypokrates-data-dir') as Promise<string | null>,
  systemTimeFormat: () => ipcRenderer.invoke('hypokrates-system-time-format') as Promise<unknown>,
  onSystemTimeFormatChanged: (callback: () => void) => {
    const listener = () => {
      callback();
    };
    ipcRenderer.on('hypokrates-system-time-format-changed', listener);
    return () => {
      ipcRenderer.removeListener('hypokrates-system-time-format-changed', listener);
    };
  },
  applyWindowSettings: (settings: unknown) =>
    ipcRenderer.invoke('hypokrates-apply-window-settings', settings) as Promise<{
      trayAvailable: boolean;
    } | null>,
  minimizeWindow: () => {
    ipcRenderer.send('hypokrates-window-minimize');
  },
  showWindow: () => {
    ipcRenderer.send('hypokrates-window-show');
  },
  toggleMaximizeWindow: () => {
    ipcRenderer.send('hypokrates-window-toggle-maximize');
  },
  closeWindow: () => {
    ipcRenderer.send('hypokrates-window-close');
  },
  isWindowMaximized: () => ipcRenderer.invoke('hypokrates-window-is-maximized') as Promise<boolean>,
  onWindowHiddenToTray: (callback: () => void) => {
    const listener = () => {
      callback();
    };
    ipcRenderer.on('hypokrates-window-hidden-to-tray', listener);
    return () => {
      ipcRenderer.removeListener('hypokrates-window-hidden-to-tray', listener);
    };
  },
  onWindowMaximized: (callback: (maximized: boolean) => void) => {
    const listener = (_event: IpcRendererEvent, maximized: boolean) => {
      callback(maximized);
    };
    ipcRenderer.on('hypokrates-window-maximized', listener);
    return () => {
      ipcRenderer.removeListener('hypokrates-window-maximized', listener);
    };
  },
  applySettings: (settings: unknown) => {
    ipcRenderer.send('hypokrates-apply-settings', settings);
  },
  takeDeepLinks: () => ipcRenderer.invoke('hypokrates-take-deep-links') as Promise<string[]>,
  openAuthInSystemBrowser: (url: string) =>
    ipcRenderer.invoke('hypokrates-auth-external', url) as Promise<void>,
  startAuthLoopback: () => ipcRenderer.invoke('hypokrates-auth-loopback-start') as Promise<string>,
  closeAuthLoopback: () => ipcRenderer.invoke('hypokrates-auth-loopback-close') as Promise<void>,
  onDeepLinks: (callback: (urls: string[]) => void) => {
    const listener = (_event: IpcRendererEvent, urls: string[]) => {
      callback(urls);
    };
    ipcRenderer.on('hypokrates-deep-links', listener);
    ipcRenderer.send('hypokrates-deep-links-listening');
    return () => {
      ipcRenderer.removeListener('hypokrates-deep-links', listener);
    };
  },
  screenAudioApps: () =>
    ipcRenderer.invoke('hypokrates-screen-audio-apps') as Promise<ScreenAudioListing>,
  startScreenAudio: (selection: unknown) =>
    ipcRenderer.invoke('hypokrates-screen-audio-start', selection) as Promise<string>,
  startScreenAudioStream: (selection: unknown) =>
    ipcRenderer.invoke('hypokrates-screen-audio-stream-start', selection) as Promise<void>,
  onScreenAudioFrames: (callback: (data: ArrayBuffer) => void) => {
    const listener = (_event: IpcRendererEvent, data: Uint8Array) => {
      callback(new Uint8Array(data).buffer);
    };
    ipcRenderer.on('hypokrates-screen-audio-frames', listener);
    return () => {
      ipcRenderer.removeListener('hypokrates-screen-audio-frames', listener);
    };
  },
  stopScreenAudio: () => ipcRenderer.invoke('hypokrates-screen-audio-stop') as Promise<void>,
  unmuteScreenAudio: () => ipcRenderer.invoke('hypokrates-screen-audio-unmute') as Promise<void>,
  pickFiles: (request: PickFilesRequest) =>
    ipcRenderer.invoke('hypokrates-pick-files', request) as Promise<PickedFile[] | null>,
  pickThemeFiles: () =>
    ipcRenderer.invoke('hypokrates-pick-theme-files') as Promise<ThemeFileSnapshot[]>,
  readThemeFile: (path: string, since: number | null) =>
    ipcRenderer.invoke(
      'hypokrates-read-theme-file',
      path,
      since
    ) as Promise<ThemeFileSnapshot | null>,
  saveFile: (request: SaveFileRequest) =>
    ipcRenderer.invoke('hypokrates-save-file', request) as Promise<{ path: string } | null>,
  shareFile: (request: PickedFile) =>
    ipcRenderer.invoke('hypokrates-share-file', request) as Promise<void>,
  openAppLink: (url: string) =>
    ipcRenderer.invoke('hypokrates-open-app-link', url) as Promise<void>,
  checkForUpdate: () =>
    ipcRenderer.invoke('hypokrates-update-check') as Promise<{
      version: string;
      notes: string | undefined;
    } | null>,
  latestVersion: () =>
    ipcRenderer.invoke('hypokrates-update-latest-version') as Promise<string | null>,
  downloadUpdate: async (onProgress: (percent: number) => void) => {
    const listener = (_event: IpcRendererEvent, percent: number) => {
      onProgress(percent);
    };
    ipcRenderer.on('hypokrates-update-progress', listener);
    try {
      await ipcRenderer.invoke('hypokrates-update-download');
    } finally {
      ipcRenderer.removeListener('hypokrates-update-progress', listener);
    }
  },
  installUpdate: () => ipcRenderer.invoke('hypokrates-update-install') as Promise<void>,
  onScreenSharePick: (pick: ScreenSharePick) => {
    screenSharePick = pick;
    return () => {
      if (screenSharePick === pick) screenSharePick = null;
    };
  },
});

window.addEventListener('message', (event) => {
  if (event.source !== window || event.data !== 'hypokrates-core-connect') return;
  if (event.ports.length !== 1) return;
  ipcRenderer.postMessage('hypokrates-core-connect', null, [...event.ports]);
});

ipcRenderer.on('hypokrates-core-exit', (_event, message: string) => {
  window.postMessage({ hypokratesCoreExit: message }, window.location.origin);
});
