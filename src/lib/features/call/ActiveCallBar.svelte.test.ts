// @vitest-environment happy-dom

import { render, screen } from '@testing-library/svelte';
import { userEvent } from '@testing-library/user-event';
import { flushSync } from 'svelte';
import { expect, test, vi } from 'vitest';

import ActiveCallBar from './ActiveCallBarHarness.test.svelte';
import type { CallSession } from './call-session.svelte.js';

function session(lifecycle: CallSession['lifecycle'], mediaReady: boolean): CallSession {
  return {
    lifecycle,
    mediaReady,
    deafened: false,
    canScreenShare: false,
    transport: {
      connection: 'connected',
      microphoneEnabled: false,
      cameraEnabled: false,
      screenShareEnabled: false,
    },
  } as unknown as CallSession;
}

test('announces the call status', () => {
  const joining = render(ActiveCallBar, {
    session: session('joining', false),
    roomName: 'Hypokrates voice',
    onReturn: vi.fn(),
  });

  expect(screen.getByRole('status')).toHaveTextContent('Joining call');
  expect(joining.container.querySelector('.call-bar')).not.toHaveClass('live');
  joining.unmount();

  const active = render(ActiveCallBar, {
    session: session('active', true),
    roomName: 'Hypokrates voice',
    onReturn: vi.fn(),
  });

  expect(screen.getByRole('status')).toHaveTextContent('Connected');
  expect(active.container.querySelector('.call-bar')).toHaveClass('live');
});

test('names the space the call is in', () => {
  render(ActiveCallBar, {
    session: session('active', true),
    roomName: 'General',
    spaceName: 'Bunker',
    onReturn: vi.fn(),
  });

  expect(screen.getByText('General / Bunker')).toBeInTheDocument();
});

test.each([false, true])(
  'has one hang-up button that leaves (collapsed: %s)',
  async (collapsed) => {
    const leave = vi.fn();
    const onReturn = vi.fn();
    render(ActiveCallBar, {
      session: Object.assign(session('active', true), { leave }),
      roomName: 'General',
      collapsed,
      onReturn,
    });

    await userEvent.setup().click(screen.getByRole('button', { name: 'Hang up' }));
    expect(leave).toHaveBeenCalledOnce();
    expect(onReturn).not.toHaveBeenCalled();
  }
);

test('leaves the microphone and deafen buttons to the account row', () => {
  const props = { session: session('active', true), roomName: 'General', onReturn: vi.fn() };
  const { rerender } = render(ActiveCallBar, props);
  expect(screen.getByRole('button', { name: 'Deafen' })).toBeInTheDocument();

  void rerender({ ...props, audioElsewhere: true });
  flushSync();
  expect(screen.queryByRole('button', { name: 'Unmute microphone' })).toBeNull();
  expect(screen.queryByRole('button', { name: 'Deafen' })).toBeNull();
  expect(screen.getByRole('button', { name: 'Turn camera on' })).toBeInTheDocument();
});
