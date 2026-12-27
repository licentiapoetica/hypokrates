import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '..');
const out = join(here, 'dist');
const addons =
  process.platform === 'freebsd' ? ['hypokrates_node'] : ['hypokrates_node', 'hypokrates_audiofox'];

export function addonsBuilt() {
  return addons.every((name) => existsSync(join(out, `${name}.node`)));
}

export function buildAddons({ release = false } = {}) {
  execFileSync(
    'cargo',
    [
      'build',
      ...addons.flatMap((name) => ['-p', name.replace('_', '-')]),
      ...(release ? ['--release'] : []),
    ],
    {
      cwd: root,
      stdio: 'inherit',
    }
  );

  const target = process.env.CARGO_TARGET_DIR ?? join(root, 'target');
  mkdirSync(out, { recursive: true });
  for (const name of addons) {
    const library = {
      darwin: `lib${name}.dylib`,
      freebsd: `lib${name}.so`,
      linux: `lib${name}.so`,
      win32: `${name}.dll`,
    }[process.platform];
    const built = join(target, release ? 'release' : 'debug');
    copyFileSync(join(built, library), join(out, `${name}.node`));
    const pdb = join(built, `${name}.pdb`);
    if (process.platform === 'win32' && existsSync(pdb))
      copyFileSync(pdb, join(out, `${name}.pdb`));
  }

  if (process.platform === 'linux') {
    const prebuild = join(
      here,
      'node_modules/@vencord/venmic/prebuilds',
      `venmic-addon-linux-${process.arch}`,
      'node-napi-v7.node'
    );
    if (existsSync(prebuild)) copyFileSync(prebuild, join(out, `venmic-${process.arch}.node`));
  }
}

export function bundleOptions() {
  const appVersion =
    process.env.VITE_APP_VERSION ||
    JSON.parse(readFileSync(join(root, 'package.json'), 'utf8')).version;
  const policy = JSON.parse(readFileSync(join(root, 'csp.json'), 'utf8'));

  return {
    entryPoints: {
      main: join(here, 'src/main.ts'),
      preload: join(here, 'src/preload.ts'),
      'core-host': join(here, 'src/core-host.ts'),
      'audiofox-host': join(here, 'src/audiofox-host.ts'),
    },
    outdir: out,
    outExtension: { '.js': '.cjs' },
    bundle: true,
    platform: 'node',
    format: 'cjs',
    target: 'node24',
    external: ['electron', './hypokrates_node.node'],
    define: {
      __HYPOKRATES_CSP__: JSON.stringify(policy),
      __HYPOKRATES_IDENTIFIER__: JSON.stringify(
        process.env.HYPOKRATES_IDENTIFIER ?? 'io.github.licentiapoetica.hypokrates.next'
      ),
      'process.env.VITE_UPDATE_FEED': JSON.stringify(process.env.VITE_UPDATE_FEED ?? ''),
      __HYPOKRATES_APP_VERSION__: JSON.stringify(appVersion),
    },
    sourcemap: true,
  };
}
