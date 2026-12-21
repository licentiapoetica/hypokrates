import { getLogger, LoggerNames } from 'livekit-client';

import { recordDebugLog, type DebugLogLevel } from '#lib/observability/debug-log.svelte.js';

type Method = 'trace' | 'debug' | 'info' | 'warn' | 'error';

const debugLevel = (method: Method): DebugLogLevel => (method === 'trace' ? 'debug' : method);

let routed = false;

// setLogExtension still prints to the console, so the method factory is replaced instead.
export function routeLivekitLogs(): void {
  if (routed) return;
  routed = true;
  for (const name of Object.values(LoggerNames)) {
    const logger = getLogger(name);
    logger.methodFactory = (method) => (message: string, context?: object) => {
      recordDebugLog(debugLevel(method), 'call', name, message, context);
    };
    logger.setLevel(logger.getLevel());
  }
}
