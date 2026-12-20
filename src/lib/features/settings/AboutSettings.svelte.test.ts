// @vitest-environment happy-dom

import { render, screen } from '@testing-library/svelte';
import { afterEach, expect, test, vi } from 'vitest';
import { isTauri } from '@tauri-apps/api/core';

import type { HomeserverSoftwareView } from '#src/generated/protocol';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('#lib/core/context.js');
vi.mock('@tauri-apps/api/core', () => ({ isTauri: vi.fn(() => false) }));
vi.mock('@tauri-apps/plugin-os', () => ({ type: () => 'ios' }));
const desktopDataDir = vi.hoisted(() => vi.fn(() => Promise.resolve<string | null>(null)));
vi.mock('#lib/platform/data-dir.js', () => ({ desktopDataDir }));

import { core } from '#lib/core/__mocks__/context.js';

import { parseRuntimeConfig } from '#lib/config/runtime-config.js';
import { configuration } from '#lib/deployment/configuration.svelte.js';

import AboutSettings from './AboutSettings.svelte';

const account = configuration.account;

afterEach(() => {
  vi.mocked(isTauri).mockReturnValue(false);
  vi.unstubAllGlobals();
  vi.unstubAllEnvs();
  configuration.account = account;
});

test('adds the homeserver once it is known, or leaves it out when it cannot be read', async () => {
  let resolve: (info: {
    homeserver: string;
    server: HomeserverSoftwareView | null;
  }) => void = () => {};
  core.rpc.session.homeserverInfo.mockReturnValueOnce(
    new Promise((done) => {
      resolve = done;
    })
  );
  const first = render(AboutSettings);

  expect(await screen.findByRole('heading', { name: 'Options' })).toBeInTheDocument();
  expect(screen.queryByRole('heading', { name: 'Homeserver' })).not.toBeInTheDocument();

  resolve({
    homeserver: 'https://matrix.example.org/',
    server: { name: 'Synapse', version: '1.2' },
  });
  expect(await screen.findByRole('heading', { name: 'Homeserver' })).toBeInTheDocument();
  expect(screen.getByText('https://matrix.example.org')).toBeInTheDocument();
  expect(screen.getByText('Synapse')).toBeInTheDocument();
  first.unmount();

  const debug = vi.spyOn(console, 'debug').mockImplementation(() => {});
  const failure = new Error('offline');
  core.rpc.session.homeserverInfo.mockRejectedValueOnce(failure);
  render(AboutSettings);

  await vi.waitFor(() => {
    expect(debug).toHaveBeenCalledWith('[sable settings] homeserver info unavailable', failure);
  });
  expect(screen.getByRole('heading', { name: 'Options' })).toBeInTheDocument();
  expect(screen.queryByRole('heading', { name: 'Homeserver' })).not.toBeInTheDocument();
  debug.mockRestore();
});

test('desktop builds show the folder Hypokrates keeps its data in', async () => {
  desktopDataDir.mockResolvedValueOnce(
    '/home/me/.local/share/io.github.licentiapoetica.hypokrates.next'
  );
  render(AboutSettings);

  expect(
    await screen.findByText('/home/me/.local/share/io.github.licentiapoetica.hypokrates.next')
  ).toBeInTheDocument();
});

test('package-managed desktop builds expose automatic update checks', () => {
  vi.stubEnv('VITE_UPDATE_FEED', 'https://updates.example');
  vi.stubGlobal('sableElectron', { platform: 'linux' });
  vi.stubGlobal('__SABLE_AUTO_UPDATE__', false);
  render(AboutSettings);

  expect(
    screen.getByRole('switch', { name: 'Check for updates automatically' })
  ).toBeInTheDocument();
});

test('a build without an update feed offers no update checks', () => {
  vi.stubGlobal('sableElectron', { platform: 'linux' });
  render(AboutSettings);

  expect(
    screen.queryByRole('switch', { name: 'Check for updates automatically' })
  ).not.toBeInTheDocument();
});

test('links to the source code', () => {
  configuration.account = parseRuntimeConfig({ links: { source: 'https://acme.example/source' } });
  render(AboutSettings);

  expect(screen.getByRole('link', { name: 'Source code' })).toBeInTheDocument();
});
