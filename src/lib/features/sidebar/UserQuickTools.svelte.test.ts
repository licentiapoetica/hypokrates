// @vitest-environment happy-dom

import { fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, beforeEach, expect, onTestFinished, test, vi } from 'vitest';

vi.mock('$app/state', () => import('#lib/test-support/app-state.js'));
vi.mock('$app/navigation', () => import('#lib/test-support/app-navigation.js'));

import { visit } from '#lib/test-support/app-state.js';
import { goto, resetNavigation } from '#lib/test-support/app-navigation.js';
vi.mock('#lib/i18n.js', () => import('#lib/test-support/i18n.js'));
vi.mock('#lib/rooms/room-list.svelte.js', () => ({
  useRoomList: () => ({ rooms: [], notificationMode: () => 'all_messages' }),
}));
vi.mock('#lib/core/context.js');
vi.mock('#lib/rooms/presence.svelte.js', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  usePresenceStore: () => ({ get: () => null, peek: () => null }),
}));

import { preferences } from '#lib/settings/preferences.svelte.js';
import { paletteState } from '#lib/ui/shortcuts/palette-state.svelte.js';
import TooltipProvider from '#lib/ui/primitives/TooltipProvider.svelte';
import UserQuickToolsHarness from './UserQuickToolsHarness.test.svelte';
import type { CallSession } from '#lib/features/call/call-session.svelte.js';
import type { PriorityProvider } from './alerts';
import { CircleIcon } from 'phosphor-svelte';

beforeEach(() => {
  visit('/rooms');
});

afterEach(() => {
  paletteState.open = false;
  preferences.showHome = false;
  resetNavigation();
});

function setup(
  props: {
    mobile?: boolean;
    compact?: boolean;
    rail?: boolean;
    alertProviders?: PriorityProvider[];
    call?: CallSession;
  } = {
    mobile: true,
  }
): void {
  render(UserQuickToolsHarness, props, { wrapper: TooltipProvider });
}

function stubMediaDevices(): void {
  const original = Object.getOwnPropertyDescriptor(navigator, 'mediaDevices');
  Object.defineProperty(navigator, 'mediaDevices', {
    configurable: true,
    value: { enumerateDevices: () => Promise.resolve([]) },
  });
  onTestFinished(() => {
    if (original) Object.defineProperty(navigator, 'mediaDevices', original);
    else Reflect.deleteProperty(navigator, 'mediaDevices');
  });
}

test('the mobile bar links navigation and inbox as pages, not overlays', async () => {
  setup();

  const navigate = screen.getByRole('link', { name: 'shortcuts.paletteTitle' });
  expect(navigate).toHaveAttribute('href', '/navigate');
  await fireEvent.click(navigate);
  expect(paletteState.open).toBe(false);

  const inbox = screen.getByRole('link', { name: 'nav.inbox' });
  expect(inbox).toHaveAttribute('href', '/inbox');
  expect(await fireEvent.click(inbox)).toBe(true);
});

test('the mobile bar keeps a slot per tool', () => {
  setup();

  const bar = screen.getByRole('navigation', { name: 'nav.quickTools' });
  // the fifth tool (alerts) is hidden by default, so slot count is 4
  // but there are 5 tool elements
  expect(bar.style.getPropertyValue('--mobile-slot-count')).toBe('4');
  expect(bar.querySelectorAll('.mobile-tool-slot')).toHaveLength(5);
});

test('the mobile bar gives a pending alert its own slot', () => {
  setup({
    mobile: true,
    alertProviders: [
      { priority: { level: 'update', icon: CircleIcon }, progress: undefined, dismiss: () => {} },
    ],
  });

  const bar = screen.getByRole('navigation', { name: 'nav.quickTools' });
  expect(bar.style.getPropertyValue('--mobile-slot-count')).toBe('5');
  expect(screen.getByRole('button', { name: 'nav.alerts' })).toBeInTheDocument();
});

test.each([{ rail: true }, { compact: true }])(
  'the desktop inbox navigates to the full page (%o)',
  async (props) => {
    setup(props);
    const inbox = screen.getByRole('link', { name: 'nav.inbox' });
    expect(inbox).toHaveAttribute('href', '/inbox');
    expect(await fireEvent.click(inbox)).toBe(true);
  }
);

test('the desktop inbox stays a page link when already selected', async () => {
  visit('/inbox');
  setup({ rail: true });
  const inbox = screen.getByRole('link', { name: 'nav.inbox' });
  expect(inbox).toHaveAttribute('aria-current', 'page');
  expect(await fireEvent.click(inbox)).toBe(true);
});

test('the mobile conversations tab opens Home when all rooms are shown in the sidebar', () => {
  preferences.showHome = true;
  visit('/home');
  setup();

  expect(screen.getByRole('link', { name: 'nav.messages' })).toHaveAttribute('href', '/home');
  expect(screen.getByRole('navigation').style.getPropertyValue('--mobile-selected-index')).toBe(
    '0'
  );
});

test.each(['/rooms', '/direct', '/space/!alpha:example.test'])(
  'the mobile messages tab stays current on the %s room list',
  (path) => {
    visit(path);
    setup();

    expect(screen.getByRole('link', { name: 'nav.messages' })).toHaveAttribute(
      'aria-current',
      'page'
    );
  }
);

test('the mobile bar marks the profile tab as selected on the profile page', () => {
  visit('/profile');
  setup();

  const bar = screen.getByRole('navigation');
  expect(bar).toHaveClass('selection-active');
  expect(bar.style.getPropertyValue('--mobile-selected-index')).toBe('3');
});

test('the mobile bar keeps the profile tab selected past a pending alert slot', () => {
  visit('/profile');
  setup({
    mobile: true,
    alertProviders: [
      { priority: { level: 'update', icon: CircleIcon }, progress: undefined, dismiss: () => {} },
    ],
  });

  const bar = screen.getByRole('navigation', { name: 'nav.quickTools' });
  expect(bar.style.getPropertyValue('--mobile-selected-index')).toBe('4');
});

test('the collapsed sidebar leaves message search to the rail', () => {
  setup({ compact: true, mobile: false });

  expect(screen.getByRole('navigation', { name: 'nav.quickTools' })).toHaveClass('compact-tools');
  expect(screen.queryByRole('link', { name: 'nav.search' })).not.toBeInTheDocument();
  expect(document.querySelector('a[href="/search"]')).not.toBeInTheDocument();
});

test('the account row mutes and deafens', async () => {
  const call = {
    active: true,
    lifecycle: 'active',
    mediaReady: true,
    microphoneOn: true,
    deafened: false,
    toggleMicrophone: vi.fn(),
    setDeafened: vi.fn(),
  };
  setup({ mobile: false, call: call as unknown as CallSession });
  await fireEvent.click(screen.getByRole('button', { name: 'call.microphoneOn' }));
  expect(call.toggleMicrophone).toHaveBeenCalledOnce();
  await fireEvent.click(screen.getByRole('button', { name: 'call.deafen' }));
  expect(call.setDeafened).toHaveBeenCalledWith(true);
  expect(screen.queryByRole('button', { name: 'call.cameraOff' })).toBeNull();
  expect(screen.getByText('call.inVoice')).toBeInTheDocument();
});

test.each([
  {
    button: 'call.microphoneOn',
    shown: 'call.inputVolume',
    hidden: 'settings.callOutputVolume',
    focus: 'call-input-device',
  },
  {
    button: 'call.deafen',
    shown: 'settings.callOutputVolume',
    hidden: 'call.inputVolume',
    focus: 'call-output-device',
  },
])('right-clicking $button opens its audio panel', async ({ button, shown, hidden, focus }) => {
  stubMediaDevices();
  const call = {
    active: false,
    // Off, so the panel doesn't open a microphone to measure its level.
    microphoneOn: button !== 'call.microphoneOn',
    deafened: false,
    toggleMicrophone: vi.fn(),
    setDeafened: vi.fn(),
    switchDevice: vi.fn(),
  };
  setup({ mobile: false, call: call as unknown as CallSession });
  const name = button === 'call.microphoneOn' ? 'call.microphoneOff' : button;

  // false: the browser's own menu is suppressed
  expect(await fireEvent.contextMenu(screen.getByRole('button', { name }))).toBe(false);

  expect(await screen.findByRole('slider', { name: shown })).toBeInTheDocument();
  expect(screen.queryByRole('slider', { name: hidden })).toBeNull();
  expect(goto).not.toHaveBeenCalled();
  expect(call.toggleMicrophone).not.toHaveBeenCalled();
  expect(call.setDeafened).not.toHaveBeenCalled();

  await fireEvent.click(screen.getByText('call.voiceSettings'));
  expect(goto).toHaveBeenCalledExactlyOnceWith(
    expect.stringContaining(`settings/calls?focus=${focus}`),
    expect.objectContaining({ shallow: true })
  );
});

test('right-clicking swaps the open audio panel, and closes it on the same button', async () => {
  stubMediaDevices();
  const call = { active: false, microphoneOn: false, deafened: false };
  setup({ mobile: false, call: call as unknown as CallSession });
  const microphone = screen.getByRole('button', { name: 'call.microphoneOff' });
  const headphones = screen.getByRole('button', { name: 'call.deafen' });
  const input = () => document.querySelector('[aria-label="call.inputVolume"]');
  const output = () => document.querySelector('[aria-label="settings.callOutputVolume"]');
  const settle = () => new Promise((resolve) => setTimeout(resolve, 100));

  for (const [button, shown, hidden] of [
    [microphone, input, output],
    [headphones, output, input],
    [microphone, input, output],
  ] as const) {
    await fireEvent.pointerDown(button, { button: 2, pointerType: 'mouse' });
    await fireEvent.contextMenu(button, { button: 2 });
    await settle();
    expect(shown()).not.toBeNull();
    expect(hidden()).toBeNull();
    expect([...document.querySelectorAll('.panel-open')]).toEqual([button]);
  }

  await fireEvent.pointerDown(microphone, { button: 2, pointerType: 'mouse' });
  await fireEvent.contextMenu(microphone, { button: 2 });
  await settle();
  expect(input()).toBeNull();
  expect(document.querySelector('.panel-open')).toBeNull();
  expect(output()).toBeNull();
});

test('the account row leaves the inbox and room switcher to the rail', () => {
  setup({ mobile: false });
  expect(screen.getByRole('link', { name: 'nav.settings' })).toBeInTheDocument();
  expect(screen.queryByRole('link', { name: 'nav.inbox' })).toBeNull();
  expect(screen.queryByRole('button', { name: 'shortcuts.paletteTitle' })).toBeNull();
});
