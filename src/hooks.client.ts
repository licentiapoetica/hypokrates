import type { ClientInit, HandleClientError } from '@sveltejs/kit/hooks';

import { installBrowserCompatibility } from '#lib/platform/browser-compat.js';
import {
  installDynamicImportRecovery,
  recoverStaleAsset,
} from '#lib/observability/dynamic-import-recovery.js';
import { loadModelForApp } from '#lib/model/model-load.svelte.js';
import { prewarmTransport } from '#src/transport/create';

installDynamicImportRecovery();
prewarmTransport();

export const init: ClientInit = async () => {
  try {
    await installBrowserCompatibility();
  } catch (error) {
    console.error('[hypokrates] browser compatibility setup failed', error);
  }
  try {
    await loadModelForApp();
  } catch (error) {
    if (await recoverStaleAsset(error)) return;
    console.error('[hypokrates] the model failed to load', error);
  }
};

export const handleError: HandleClientError = (input) => {
  if (input.kind !== 'unknown') return;
  console.error('[hypokrates] unhandled error', input.error);

  const error = input.error instanceof Error ? input.error : undefined;
  return { message: error?.message ?? String(input.error), stack: error?.stack };
};
