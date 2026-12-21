import { expect, test } from 'vitest';

import { appendPlainText, plainTextDoc } from './share-content.js';

test('a plain-text doc keeps blank lines as empty paragraphs', () => {
  expect(plainTextDoc('one\n\ntwo')).toEqual({
    type: 'doc',
    content: [
      { type: 'paragraph', content: [{ type: 'text', text: 'one' }] },
      { type: 'paragraph' },
      { type: 'paragraph', content: [{ type: 'text', text: 'two' }] },
    ],
  });
});

test('a share appends to a draft rather than replacing it', () => {
  const existing = plainTextDoc('typed');
  const appended = appendPlainText(existing, 'shared');

  expect(appended.content).toHaveLength(2);
  expect(appended.content[0]).toEqual({
    type: 'paragraph',
    content: [{ type: 'text', text: 'typed' }],
  });
});

test('appending to something that is not a doc starts a fresh one', () => {
  expect(appendPlainText(null, 'shared')).toEqual(plainTextDoc('shared'));
  expect(appendPlainText({ type: 'paragraph' }, 'shared')).toEqual(plainTextDoc('shared'));
});

test('appending nothing leaves the draft untouched', () => {
  const existing = plainTextDoc('typed');
  expect(appendPlainText(existing, '')).toBe(existing);
});
