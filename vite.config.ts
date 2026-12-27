import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { svelteDevtools } from '@sveltejs/vite-devtools-svelte';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';
import { isAbsolute, relative, resolve } from 'node:path';
import { readFileSync } from 'node:fs';

import { emojiDataPlugin } from './scripts/build/emoji-data-plugin.mjs';
import { writeCspHeaders } from './scripts/build/csp.mjs';

const wasmOutput = process.env.HYPOKRATES_WASM_OUTPUT ?? 'src/generated/wasm';
const staticAdapter = adapter({ assets: 'dist', pages: 'dist', fallback: '404.html' });

export default defineConfig({
  define: {
    __HYPOKRATES_STABLE__: JSON.stringify(process.env.HYPOKRATES_BUILD_FLAVOR === 'stable'),
  },
  build: {
    sourcemap: false,
  },
  optimizeDeps: {
    exclude: ['phosphor-svelte'],
  },
  resolve: {
    alias: {
      '#src/generated/wasm': resolve(wasmOutput),
    },
  },
  worker: {
    rolldownOptions: {
      output: {
        entryFileNames: '_app/immutable/workers/[name]-[hash].js',
        chunkFileNames: '_app/immutable/workers/chunks/[hash].js',
        assetFileNames: '_app/immutable/workers/assets/[name]-[hash][extname]',
        hoistTransitiveImports: false,
      },
    },
  },
  server: {
    port: 3000,
    strictPort: true,
    watch: {
      ignored: (path) => {
        const file = isAbsolute(path) ? relative(process.cwd(), path) : path;
        if (!file) return false;
        // A build rewrites these, and the reload it triggers cannot help anyway:
        // the SharedWorker holding the old wasm outlives it.
        if (file === 'src/generated/wasm' || file.startsWith('src/generated/wasm/')) return true;
        return file !== 'src' && !file.startsWith('src/') && file !== 'vite.config.ts';
      },
    },
  },
  plugins: [
    emojiDataPlugin(),
    svelteDevtools(),
    sveltekit({
      // Defaults to the build time, which breaks reproducible builds.
      version: { name: process.env.VITE_APP_VERSION },
      preprocess: vitePreprocess(),
      compilerOptions: {
        // Force runes mode for the project, except for libraries. Can be removed in svelte 6.
        runes: ({ filename }) =>
          filename.split(/[/\\]/).includes('node_modules') ? undefined : true,
        experimental: { async: true },
      },

      // The web build is a client-side app served as Cloudflare Worker assets.
      // Dynamic app routes are resolved by the client after Cloudflare's SPA
      // fallback serves the root document
      paths: {
        // Cloudflare's SPA fallback may serve this document from a nested route.
        // Absolute asset URLs prevent the browser requesting `/<route>/_app/...`.
        relative: false,
      },
      prerender: {
        handleUnseenRoutes: 'ignore',
      },
      serviceWorker: {
        register: false,
      },
      adapter: {
        ...staticAdapter,
        async adapt(builder) {
          await staticAdapter.adapt(builder);
          await writeCspHeaders(
            'dist',
            JSON.parse(readFileSync('csp.json', 'utf8')) as Record<string, string>
          );
        },
      },
    }),
  ],
});
