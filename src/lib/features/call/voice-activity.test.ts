import { expect, test } from 'vitest';

import { SPEAKING_LEVEL, SPEAKING_RELEASE_MS, voiceGate } from './voice-activity';

const loud = SPEAKING_LEVEL * 2;

test('lights up on the first loud sample and ignores a quiet one', () => {
  const gate = voiceGate();
  expect(gate(SPEAKING_LEVEL / 2, 0)).toBe(false);
  expect(gate(loud, 20)).toBe(true);
});

test('holds through short pauses and clears after the release time', () => {
  const gate = voiceGate();
  gate(loud, 0);
  expect(gate(0, 100)).toBe(true);
  expect(gate(loud, 200)).toBe(true);
  expect(gate(0, 300)).toBe(true);
  expect(gate(0, 300 + SPEAKING_RELEASE_MS - 1)).toBe(true);
  expect(gate(0, 300 + SPEAKING_RELEASE_MS)).toBe(false);
});
