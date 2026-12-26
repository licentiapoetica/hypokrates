import { expect, onTestFinished, test, vi } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';

import { preferences, setPreference } from '#lib/settings/preferences.svelte.js';
import { expectNoA11yViolations } from '#lib/test-support/a11y.js';
import CallControlsHarness from './CallControlsHarness.test.svelte';

vi.mock('./input-meter', () => ({
  startInputMeter: (_device: string, onLevel: (level: number) => void) => {
    onLevel(0.4);
    return Promise.resolve(() => {});
  },
}));

const device = (kind: MediaDeviceKind, deviceId: string, label: string) => ({
  kind,
  deviceId,
  label,
});

test('choosing a device keeps the panel open and the sliders work from the keyboard', async () => {
  await page.viewport(1000, 760);
  vi.spyOn(navigator.mediaDevices, 'enumerateDevices').mockResolvedValue([
    device('audioinput', 'headset', 'CORSAIR VOID WIRELESS v2 Gaming Receiver Mono'),
    device('audiooutput', 'speakers', 'Desk speakers'),
  ] as MediaDeviceInfo[]);
  onTestFinished(() => {
    vi.restoreAllMocks();
    setPreference('microphoneVolume', 1);
  });
  const onSwitchDevice = vi.fn();
  const screen = await render(CallControlsHarness, {
    microphoneEnabled: true,
    cameraEnabled: false,
    screenShareEnabled: false,
    deafened: true,
    deafenInPanel: true,
    ready: true,
    canScreenShare: true,
    onToggleMicrophone: vi.fn(),
    onToggleCamera: vi.fn(),
    onToggleScreenShare: vi.fn(),
    onToggleDeafen: vi.fn(),
    onSwitchDevice,
    onOpenSettings: vi.fn(),
  });

  await screen.getByRole('button', { name: 'Audio options' }).click();
  await expectNoA11yViolations(document.body);

  await page.getByRole('button', { name: /^Input device/ }).click();
  await page.getByRole('menuitemradio', { name: /CORSAIR/ }).click();
  expect(onSwitchDevice).toHaveBeenCalledWith('audioinput', 'headset');
  await expect.element(page.getByRole('checkbox', { name: 'Deafen' })).toBeVisible();

  const slider = page.getByRole('slider', { name: 'Input volume' });
  (slider.element() as HTMLElement).focus();
  await userEvent.keyboard('{ArrowLeft}');
  expect(preferences.microphoneVolume).toBeCloseTo(0.99);

  await userEvent.keyboard('{Escape}');
  await expect.element(slider).not.toBeInTheDocument();
});
