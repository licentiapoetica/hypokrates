import { electronBridge } from './electron.js';

export async function desktopDataDir(): Promise<string | null> {
  return (await electronBridge()?.dataDir()) ?? null;
}
