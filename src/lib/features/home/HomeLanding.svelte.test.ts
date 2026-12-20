// @vitest-environment happy-dom

import { fireEvent, render, screen, within } from '@testing-library/svelte';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { isTauri } from '@tauri-apps/api/core';

import { parseRuntimeConfig } from '#lib/config/runtime-config.js';
import { deployment } from '#lib/deployment/deployment.js';
import { LOGGED_IN_MARKER } from '#lib/features/auth/flow/auth-flow.svelte.js';
import HomeLanding from './HomeLanding.svelte';
import SettingsChangesCard from './SettingsChangesCard.svelte';

vi.mock('#lib/core/context.js');
vi.mock('@tauri-apps/api/core', () => ({ isTauri: vi.fn(() => false) }));
vi.mock('@tauri-apps/plugin-os', () => ({ type: () => 'ios' }));
vi.mock('#lib/deployment/deployment.js', async (importOriginal) => ({
  ...(await importOriginal<typeof import('#lib/deployment/deployment.js')>()),
  deployment: vi.fn(),
}));

beforeEach(() => {
  vi.mocked(deployment).mockReturnValue(
    parseRuntimeConfig({
      links: { source: 'https://acme.example/source', supportRoom: '#help:acme.example' },
    })
  );
});

afterEach(() => {
  vi.mocked(isTauri).mockReturnValue(false);
  localStorage.clear();
});

test('links to support and the source', () => {
  render(HomeLanding, { titleKey: 'nav.unspaced' });

  expect(screen.getByRole('link', { name: 'Get support' })).toBeInTheDocument();
  expect(screen.getByRole('link', { name: 'View source' })).toBeInTheDocument();
});

test('names the resource links as a group', () => {
  render(HomeLanding, { titleKey: 'nav.unspaced' });

  const group = screen.getByRole('group', { name: 'Hypokrates resources' });
  expect(within(group).getByRole('link', { name: 'Get support' })).toBeInTheDocument();
});

test('opens Get support in the configured room', () => {
  render(HomeLanding, { titleKey: 'nav.unspaced' });

  expect(screen.getByRole('link', { name: 'Get support' })).toHaveAttribute(
    'href',
    '/to/%23help%3Aacme.example'
  );
  expect(screen.getByRole('link', { name: 'Get support' })).not.toHaveAttribute('target');
});

test('drops the resources section when the deployment sets no links', () => {
  vi.mocked(deployment).mockReturnValue(parseRuntimeConfig({}));
  render(HomeLanding, { titleKey: 'nav.unspaced' });

  expect(screen.queryByRole('link', { name: 'Get support' })).not.toBeInTheDocument();
  expect(screen.queryByRole('link', { name: 'View source' })).not.toBeInTheDocument();
  expect(screen.queryByLabelText('Hypokrates resources')).not.toBeInTheDocument();
});

test('keeps the deployment support room when community links are hidden', () => {
  vi.mocked(deployment).mockReturnValue(
    parseRuntimeConfig({ hideCommunityLinks: true, links: { supportRoom: '#help:acme.example' } })
  );
  render(HomeLanding, { titleKey: 'nav.unspaced' });

  expect(screen.getByRole('link', { name: 'Get support' })).toHaveAttribute(
    'href',
    '/to/%23help%3Aacme.example'
  );
});

test('welcomes a returning user back', () => {
  localStorage.setItem(LOGGED_IN_MARKER, 'true');
  render(HomeLanding, { titleKey: 'nav.unspaced' });

  expect(screen.getByRole('heading', { level: 1 })).toBeInTheDocument();
});

const changes = {
  upcoming: {
    added: ['showAllTimestamps', 'launchAtLogin'],
    changed: [{ key: 'twitterEmoji' }],
  },
};

test('links new and changed settings and skips unsupported ones', () => {
  render(SettingsChangesCard, { changes, version: '' });

  expect(screen.getByRole('link', { name: 'Show the time on every message' })).toHaveAttribute(
    'href',
    '/settings/timeline?focus=show-all-timestamps'
  );
  expect(screen.getByRole('link', { name: 'Twitter emoji' })).toHaveAttribute(
    'href',
    '/settings/emotes?focus=twitter-emoji'
  );
  expect(screen.getByText('New')).toBeInTheDocument();
  expect(screen.getByText('Default changed')).toBeInTheDocument();
  expect(screen.queryByRole('link', { name: /login/i })).not.toBeInTheDocument();
});

test('stays hidden when the running release has no changes', () => {
  render(SettingsChangesCard, { changes, version: '1.0.0' });

  expect(screen.queryByText('New and changed settings')).not.toBeInTheDocument();
});

test('stays dismissed across renders', async () => {
  const { unmount } = render(SettingsChangesCard, { changes, version: '' });
  await fireEvent.click(screen.getByRole('button', { name: 'Dismiss' }));
  expect(screen.queryByText('New and changed settings')).not.toBeInTheDocument();
  unmount();

  render(SettingsChangesCard, { changes, version: '' });
  expect(screen.queryByText('New and changed settings')).not.toBeInTheDocument();
});
