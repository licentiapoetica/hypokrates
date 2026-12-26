// @vitest-environment happy-dom

import { render, screen, within } from '@testing-library/svelte';
import { userEvent } from '@testing-library/user-event';
import { afterEach, expect, onTestFinished, test, vi } from 'vitest';

import { preferences, setPreference } from '#lib/settings/preferences.svelte.js';

import VoiceLobby from './VoiceLobby.svelte';
import VoiceLobbyHarness from './VoiceLobbyHarness.test.svelte';

afterEach(() => {
  Reflect.deleteProperty(navigator, 'mediaDevices');
});

test('hides the permission error when a call service is unavailable', () => {
  render(VoiceLobby, {
    props: {
      participants: [],
      members: [],
      media: { microphone: true, camera: false },
      joining: false,
      canJoin: false,
      hasPermission: true,
      onChange: vi.fn(),
      onJoin: vi.fn(),
    },
  });

  expect(screen.queryByText('You don’t have permission to join.')).not.toBeInTheDocument();
  expect(screen.queryByRole('button')).not.toBeInTheDocument();
});

test('shows the permission error when joining is forbidden', () => {
  render(VoiceLobby, {
    props: {
      participants: [],
      members: [],
      media: { microphone: true, camera: false },
      joining: false,
      canJoin: false,
      hasPermission: false,
      onChange: vi.fn(),
      onJoin: vi.fn(),
    },
  });

  expect(screen.getByText(/You don’t have permission to join\./)).toBeInTheDocument();
});

test('says the homeserver cannot host calls when it has no call server', () => {
  render(VoiceLobby, {
    props: {
      participants: [],
      members: [],
      media: { microphone: true, camera: false },
      joining: false,
      canJoin: false,
      hasPermission: true,
      hasFocus: false,
      onChange: vi.fn(),
      onJoin: vi.fn(),
    },
  });

  expect(screen.getByText(/This homeserver can’t host calls\./)).toBeInTheDocument();
  expect(screen.queryByText(/You don’t have permission to join/)).not.toBeInTheDocument();
});

function dock(container: HTMLElement) {
  const element = container.querySelector<HTMLElement>('.dock');
  if (!element) throw new Error('no call dock');
  return within(element);
}

function mountJoinable(extra: Record<string, unknown> = {}) {
  return render(VoiceLobbyHarness, {
    props: {
      participants: ['@alice:example.org', '@bob:example.org'],
      members: [],
      media: { microphone: false, camera: false },
      joining: false,
      canJoin: true,
      hasPermission: true,
      roomName: 'Hangout',
      selfId: '@me:example.org',
      onChange: vi.fn(),
      onJoin: vi.fn(),
      ...extra,
    },
  });
}

test('lays the lobby out like the call: a tile per participant and the call dock', () => {
  const { container } = mountJoinable();

  const tiles = Array.from(container.querySelectorAll('.grid > .tile'));
  expect(tiles).toHaveLength(2);
  expect(tiles[0]).toHaveTextContent('@alice:example.org');
  expect(tiles[1]).toHaveTextContent('@bob:example.org');
  expect(container.querySelector('.status')).toHaveTextContent('Hangout');

  const controls = dock(container);
  expect(controls.getByRole('button', { name: 'Unmute microphone' })).toHaveClass('btn-danger');
  expect(controls.queryByRole('button', { name: 'Deafen' })).not.toBeInTheDocument();
  expect(controls.queryByRole('button', { name: 'Hang up' })).not.toBeInTheDocument();
  expect(controls.getAllByRole('button', { name: /Join voice/ })).toHaveLength(1);
  expect(controls.queryByRole('button', { name: /Test mic|speaker$/ })).toBeNull();
});

function tileNames(container: HTMLElement) {
  return Array.from(container.querySelectorAll('.grid > .tile .name'), (name) => name.textContent);
}

test('shows no tile in an empty room', () => {
  const { container } = mountJoinable({ participants: [] });

  expect(tileNames(container)).toEqual([]);
  expect(screen.getByText(/be the first to hop in/)).toBeInTheDocument();
});

test('shows your own tile when you are in the call on another device', () => {
  const { container } = mountJoinable({ participants: ['@alice:example.org', '@me:example.org'] });

  expect(tileNames(container)).toEqual(['@me:example.org', '@alice:example.org']);
});

test('shows your own tile while previewing the camera', () => {
  Object.defineProperty(navigator, 'mediaDevices', {
    configurable: true,
    value: {
      enumerateDevices: () => Promise.resolve([]),
      getUserMedia: () => Promise.reject(new Error('no camera')),
    },
  });
  const { container } = mountJoinable({ media: { microphone: false, camera: true } });

  expect(tileNames(container)[0]).toBe('@me:example.org');
});

test('screen sharing is armed from the dock and starts on join', async () => {
  Object.defineProperty(navigator, 'mediaDevices', {
    configurable: true,
    value: { enumerateDevices: () => Promise.resolve([]), getDisplayMedia: vi.fn() },
  });
  const onChange = vi.fn();
  const { container } = mountJoinable({ onChange });
  const share = dock(container).getByRole('button', { name: 'Share your screen when you join' });
  expect(share).toHaveAttribute('aria-pressed', 'false');

  await userEvent.setup().click(share);
  expect(onChange).toHaveBeenCalledWith({ microphone: false, camera: false, screenShare: true });
});

test('the microphone panel holds the devices, volumes, deafen and settings', async () => {
  Object.defineProperty(navigator, 'mediaDevices', {
    configurable: true,
    value: { enumerateDevices: () => Promise.resolve([]) },
  });
  const onToggleDeafen = vi.fn();
  const onOpenSettings = vi.fn();
  const user = userEvent.setup();
  const { container } = mountJoinable({ onToggleDeafen, onOpenSettings });
  expect(dock(container).queryByRole('button', { name: 'Deafen' })).toBeNull();
  await user.click(dock(container).getByRole('button', { name: 'Audio options' }));

  for (const name of [/^Input device/, /^Input profile/, /^Output device/]) {
    expect(await screen.findByRole('button', { name })).toBeInTheDocument();
  }
  expect(screen.getByRole('slider', { name: 'Input volume' })).toBeInTheDocument();
  expect(screen.getByRole('slider', { name: 'Output volume' })).toBeInTheDocument();
  expect(screen.getByRole('meter', { name: 'Input level' })).toBeInTheDocument();

  await user.click(screen.getByRole('checkbox', { name: 'Deafen' }));
  expect(onToggleDeafen).toHaveBeenCalledOnce();
  await user.click(screen.getByRole('button', { name: 'Voice settings' }));
  expect(onOpenSettings).toHaveBeenCalledOnce();
});

test('the input profile switches the noise filter', async () => {
  Object.defineProperty(navigator, 'mediaDevices', {
    configurable: true,
    value: { enumerateDevices: () => Promise.resolve([]) },
  });
  onTestFinished(() => {
    setPreference('noiseSuppression', true);
  });
  const user = userEvent.setup();
  const { container } = mountJoinable();
  await user.click(dock(container).getByRole('button', { name: 'Audio options' }));
  await user.click(await screen.findByRole('button', { name: /^Input profile/ }));
  await user.click(await screen.findByRole('menuitemradio', { name: /No noise filter/ }));

  expect(preferences.noiseSuppression).toBe(false);
  expect(preferences.voiceIsolation).toBe(false);
});

test('joins and opens call settings from the dock', async () => {
  const onJoin = vi.fn();
  const onOpenSettings = vi.fn();
  const user = userEvent.setup();
  const { container } = mountJoinable({ onJoin, onOpenSettings });

  await user.click(dock(container).getByRole('button', { name: 'Call settings' }));
  expect(onOpenSettings).toHaveBeenCalledOnce();
  await user.click(dock(container).getByRole('button', { name: /Join voice/ }));
  expect(onJoin).toHaveBeenCalledOnce();
});

test('groups each device toggle with its menu in the dock', () => {
  Object.defineProperty(navigator, 'mediaDevices', {
    configurable: true,
    value: { enumerateDevices: () => Promise.resolve([]) },
  });
  const { container } = mountJoinable();

  const groups = Array.from(container.querySelectorAll('.dock .group'));
  expect(groups.map((group) => group.getAttribute('data-tone'))).toEqual(['danger', 'neutral']);
  for (const group of groups) {
    expect(group.querySelectorAll('.device-caret')).toHaveLength(1);
    expect(group.querySelectorAll('.divider')).toHaveLength(1);
  }
});
