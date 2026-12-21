import { expect, test } from 'vitest';

import { ShareInbox } from './share-inbox.svelte';

test('collects shared text and files until it is cleared', () => {
  const inbox = new ShareInbox();
  expect(inbox.pending).toBe(false);

  inbox.accept('first', []);
  inbox.accept('', [new File(['x'], 'a.png', { type: 'image/png' })]);
  inbox.accept('second', []);

  expect(inbox.pending).toBe(true);
  expect(inbox.text).toBe('first\nsecond');
  expect(inbox.fileCount).toBe(1);
  expect(inbox.files()[0].name).toBe('a.png');

  inbox.clear();
  expect(inbox.pending).toBe(false);
  expect(inbox.fileCount).toBe(0);
});
