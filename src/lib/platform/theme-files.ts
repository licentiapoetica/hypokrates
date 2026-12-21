import { electronBridge } from './electron.js';
import type { ThemeFileSnapshot } from './file-dialog-types.js';

export function watchesThemeFiles(): boolean {
  return electronBridge() !== undefined;
}

export async function pickThemeFiles(): Promise<ThemeFileSnapshot[]> {
  return (await electronBridge()?.pickThemeFiles()) ?? [];
}

export async function readThemeFile(
  path: string,
  since: number | null
): Promise<ThemeFileSnapshot | null> {
  return (await electronBridge()?.readThemeFile(path, since)) ?? null;
}
