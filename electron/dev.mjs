// Runs the desktop app against the Vite dev server: edits in `src/` hot reload, and edits in
// `electron/src/` restart the app. The Rust core is only compiled when missing or with `--core`.
// Other arguments go to Electron.
import { execFileSync, spawn } from 'node:child_process';
import { existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import electron from 'electron';
import { context } from 'esbuild';
import { createServer } from 'vite';

import { addonsBuilt, buildAddons, bundleOptions } from './bundle.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '..');
const STOP_TIMEOUT_MS = 10_000;

// Its own data directory, keyring entries and instance lock, so it can run beside the real app.
process.env.HYPOKRATES_IDENTIFIER ??= 'io.github.licentiapoetica.hypokrates.dev';

// The SvelteKit and Vite configs resolve paths from the working directory.
process.chdir(root);

const args = process.argv.slice(2);
const rebuildCore = args.includes('--core');
const electronArgs = args.filter((arg) => arg !== '--core');
if (rebuildCore || !existsSync('src/generated/wasm/hypokrates_model.js')) {
  execFileSync(process.execPath, ['scripts/build/build-wasm.mjs'], { stdio: 'inherit' });
}
if (rebuildCore || !addonsBuilt()) buildAddons();

const server = await createServer();
await server.listen();
const url = server.resolvedUrls?.local[0];
if (!url) throw new Error('The Vite dev server has no local address');

let app = null;
let restarting = false;
let stopping = false;

function start() {
  const child = spawn(electron, ['.', ...electronArgs], {
    cwd: here,
    stdio: 'inherit',
    env: { ...process.env, HYPOKRATES_DEV_URL: url },
  });
  app = child;
  child.once('error', (error) => {
    console.error('[dev] could not start Electron', error);
    void stop(1);
  });
  child.once('exit', (code) => {
    if (app === child) app = null;
    if (!restarting) void stop(code ?? 0);
  });
}

async function stopApp() {
  const child = app;
  if (!child) return;
  const exited = new Promise((resolve) => {
    child.once('exit', resolve);
  });
  child.kill('SIGTERM');
  const timer = setTimeout(() => child.kill('SIGKILL'), STOP_TIMEOUT_MS);
  await exited;
  clearTimeout(timer);
}

async function restart() {
  if (restarting || stopping) return;
  restarting = true;
  await stopApp();
  restarting = false;
  if (!stopping) start();
}

const bundler = await context({
  ...bundleOptions(),
  logLevel: 'warning',
  plugins: [
    {
      name: 'restart-electron',
      setup(build) {
        build.onEnd(({ errors }) => {
          if (errors.length > 0 || stopping) return;
          if (app) {
            console.log('[dev] desktop code changed, restarting');
            void restart();
          } else if (!restarting) start();
        });
      },
    },
  ],
});

async function stop(code) {
  if (stopping) return;
  stopping = true;
  await stopApp();
  await Promise.allSettled([bundler.dispose(), server.close()]);
  process.exit(code);
}

for (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP']) process.on(signal, () => void stop(0));

console.log(`[dev] interface at ${url}`);
await bundler.watch();
