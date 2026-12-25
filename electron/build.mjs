import { build } from 'esbuild';

import { buildAddons, bundleOptions } from './bundle.mjs';

buildAddons({ release: process.argv.includes('--release') });
await build(bundleOptions());
