// @vitest-environment happy-dom

import { expect, test, vi } from 'vitest';

import { grantPermission, onPermissionGranted } from './present';

test('a grant tells its listeners, and a refusal does not', async () => {
  const requestPermission = vi.fn().mockResolvedValue('granted');
  vi.stubGlobal('Notification', { permission: 'default', requestPermission });
  const listener = vi.fn();
  const stop = onPermissionGranted(listener);

  requestPermission.mockResolvedValueOnce('denied');
  await grantPermission();
  expect(listener).not.toHaveBeenCalled();

  await grantPermission();
  expect(listener).toHaveBeenCalledOnce();

  stop();
  await grantPermission();
  expect(listener).toHaveBeenCalledOnce();
  vi.unstubAllGlobals();
});
