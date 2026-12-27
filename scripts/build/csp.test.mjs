import assert from 'node:assert/strict';
import { test } from 'node:test';
import { mkdtemp, mkdir, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { cspHeader, inlineScripts, writeCspHeaders } from './csp.mjs';

const directives = JSON.parse(await readFile(new URL('../../csp.json', import.meta.url), 'utf8'));

test('browser policy keeps worklets, custom CSS and fonts available and frames only the YouTube player', () => {
  const policy = directives;
  assert.ok(policy['script-src'].split(' ').includes('blob:'));
  assert.ok(policy['script-src'].includes("'wasm-unsafe-eval'"));
  assert.ok(policy['style-src'].includes("'unsafe-inline'"));
  assert.ok(policy['font-src'].includes('https:'));
  assert.ok(policy['worker-src'].includes('blob:'));
  assert.equal(policy['frame-src'], 'https://www.youtube-nocookie.com');
  assert.equal(policy['frame-ancestors'], "'none'");
  assert.equal(policy['base-uri'], "'none'");
  assert.ok(!cspHeader(policy).includes('ipc:'));
  assert.ok(!cspHeader(policy).includes('hypokrates-tiles'));
});

test('only inline script bodies receive bootstrap hashes', () => {
  const html = '<script src="/app.js">external</script><script type="module">\nboot();\n</script>';
  assert.deepEqual(inlineScripts(html), ['\nboot();\n']);
  const header = cspHeader(directives, ['\nboot();\n', '\nboot();\n']);
  const hashes = header.match(/'sha256-[^']+'/g);
  assert.equal(hashes.length, 1);
  const scriptPolicy = header.split('; ').find((directive) => directive.startsWith('script-src '));
  assert.ok(!scriptPolicy.includes("'unsafe-inline'"));
  assert.ok(!scriptPolicy.includes("'unsafe-eval'"));
});

test('HTML parsing excludes inert script text and preserves exact inline bytes', () => {
  const body = '\r\nif (a < b) console.log("&amp;");\r\n';
  const html = `<!-- <script>comment()</script> -->
    <textarea><script>text()</script></textarea>
    <noscript><script>disabled()</script></noscript>
    <template><script>template()</script></template>
    <script data-src="metadata">${body}</script>
    <SCRIPT SRC = "/external.js">external()</SCRIPT>`;
  assert.deepEqual(inlineScripts(html), [body]);
});

test('Cloudflare and Caddy receive the same policy, including nested page bootstraps', async () => {
  const directory = await mkdtemp(join(tmpdir(), 'hypokrates-csp-'));
  try {
    await mkdir(join(directory, 'nested'));
    await writeFile(join(directory, 'index.html'), '<script>boot();</script>');
    await writeFile(join(directory, 'nested', 'index.html'), '<script>nested();</script>');
    await writeCspHeaders(directory, directives);
    const headers = await readFile(join(directory, '_headers'), 'utf8');
    const policy = cspHeader(directives, ['boot();', 'nested();']);
    assert.ok(headers.startsWith(`/*\n  Content-Security-Policy: ${policy}\n`));
    assert.ok(headers.includes('Cache-Control: public, max-age=31536000, immutable'));
    assert.equal(
      await readFile(join(directory, 'csp.caddy'), 'utf8'),
      `header Content-Security-Policy "${policy}"\n`
    );
    await writeCspHeaders(directory, directives);
    assert.equal(await readFile(join(directory, '_headers'), 'utf8'), headers);
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
});

test('a policy that cannot fit in Cloudflare headers fails the build', async () => {
  const directory = await mkdtemp(join(tmpdir(), 'hypokrates-csp-limit-'));
  try {
    await writeFile(
      join(directory, 'index.html'),
      Array.from({ length: 40 }, (_, i) => `<script>boot(${i});</script>`).join('')
    );
    await assert.rejects(writeCspHeaders(directory, directives), /2000 bytes/);
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
});
