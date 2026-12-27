import { app, Menu, nativeImage, Tray, type BrowserWindow, type NativeImage } from 'electron';

// Enough for the largest tray, and small enough to redraw each time someone starts talking.
const MAX_ICON_SIZE = 64;

/** Null outside a call. */
export type TrayCallState = 'quiet' | 'speaking' | null;

// Electron bitmaps use BGRA.
const UNREAD_COLOR = [45, 45, 224];
const CALL_COLORS = { quiet: [84, 120, 58], speaking: [90, 240, 0] };

function drawDisc(
  bitmap: Buffer,
  width: number,
  [centerX, centerY, radius]: [number, number, number],
  color: number[]
): void {
  for (let offset = 0; offset < bitmap.length; offset += 4) {
    const x = (offset / 4) % width;
    const y = Math.floor(offset / 4 / width);
    const distance = Math.hypot(x + 0.5 - centerX, y + 0.5 - centerY);
    const cover = Math.min(Math.max(radius - distance + 0.5, 0), 1);
    if (cover === 0) continue;
    [...color, 255].forEach((value, channel) => {
      const under = bitmap[offset + channel];
      bitmap[offset + channel] = Math.round(under + (value - under) * cover);
    });
  }
}

/** In a call the app icon makes way for a disc, so the voice indicator reads at tray size. */
function drawIcon(base: NativeImage, unread: boolean, call: TrayCallState): NativeImage {
  if (!unread && !call) return base;
  const { width, height } = base.getSize();
  const size = Math.min(width, height);
  const bitmap = call ? Buffer.alloc(width * height * 4) : base.toBitmap();
  if (call) drawDisc(bitmap, width, [width / 2, height / 2, size * 0.44], CALL_COLORS[call]);
  if (unread) {
    const radius = size * 0.2;
    const dot: [number, number, number] = [
      width - radius - width * 0.04,
      height - radius - height * 0.04,
      radius,
    ];
    drawDisc(bitmap, width, dot, UNREAD_COLOR);
  }
  return nativeImage.createFromBitmap(bitmap, { width, height });
}

export type CloseAction = 'close' | 'hide-app' | 'hide-to-tray';

/** macOS has no tray, and a destroyed window stops updating the dock badge, so closing hides the app there. */
export function closeAction(
  platform: NodeJS.Platform,
  quitting: boolean,
  closesToTray: boolean
): CloseAction {
  if (quitting) return 'close';
  if (platform === 'darwin') return 'hide-app';
  return closesToTray ? 'hide-to-tray' : 'close';
}

export function hideToTray(window: BrowserWindow): void {
  window.webContents.send('hypokrates-window-hidden-to-tray');
  window.hide();
}

export class DesktopTray {
  private tray: Tray | null = null;
  private unread = false;
  private call: TrayCallState = null;
  private drawn = new Map<string, NativeImage>();
  private baseIcon: NativeImage | null = null;

  constructor(
    private readonly iconPath: string,
    private readonly getWindow: () => BrowserWindow | null,
    private readonly platform: NodeJS.Platform = process.platform
  ) {}

  get available(): boolean {
    return this.tray !== null;
  }

  setUnread(unread: boolean): void {
    if (this.unread === unread) return;
    this.unread = unread;
    this.redraw();
  }

  /** Shows the call indicator, lit while the user's own voice is going out. */
  setCall(call: TrayCallState): void {
    if (this.call === call) return;
    this.call = call;
    this.redraw();
  }

  private redraw(): void {
    if (this.tray && this.baseIcon) this.tray.setImage(this.icon(this.baseIcon));
  }

  private icon(base: NativeImage): NativeImage {
    const key = `${String(this.unread)} ${String(this.call)}`;
    const icon = this.drawn.get(key) ?? drawIcon(base, this.unread, this.call);
    this.drawn.set(key, icon);
    return icon;
  }

  showWindow(): void {
    const window = this.getWindow();
    if (!window || window.isDestroyed()) return;
    if (window.isMinimized()) window.restore();
    window.show();
    window.focus();
  }

  update(show: boolean): boolean {
    if (
      !show ||
      (this.platform !== 'win32' && this.platform !== 'linux' && this.platform !== 'freebsd')
    ) {
      const wasAvailable = this.available;
      this.destroy();
      const window = this.getWindow();
      if (wasAvailable && window && !window.isDestroyed() && !window.isVisible()) {
        this.showWindow();
      }
      return false;
    }
    if (this.tray) return true;

    try {
      const file = nativeImage.createFromPath(this.iconPath);
      if (file.isEmpty()) throw new Error(`Could not load tray icon: ${this.iconPath}`);
      const icon =
        file.getSize().width > MAX_ICON_SIZE
          ? file.resize({ width: MAX_ICON_SIZE, height: MAX_ICON_SIZE, quality: 'best' })
          : file;
      this.baseIcon = icon;
      this.tray = new Tray(this.icon(icon));
      this.tray.setToolTip('Hypokrates');
      this.tray.setContextMenu(
        Menu.buildFromTemplate([
          {
            label: 'Show Hypokrates',
            click: () => {
              this.showWindow();
            },
          },
          { type: 'separator' },
          {
            label: 'Quit Hypokrates',
            click: () => {
              app.quit();
            },
          },
        ])
      );
      if (this.platform === 'win32') {
        this.tray.on('double-click', () => {
          const window = this.getWindow();
          if (!window || window.isDestroyed()) return;
          if (window.isVisible() && !window.isMinimized()) hideToTray(window);
          else this.showWindow();
        });
      } else {
        this.tray.on('click', () => {
          this.showWindow();
        });
      }
      return true;
    } catch (error) {
      this.destroy();
      console.error('[hypokrates tray] could not create the tray icon', error);
      return false;
    }
  }

  destroy(): void {
    this.tray?.destroy();
    this.tray = null;
    this.baseIcon = null;
    this.drawn.clear();
  }
}
