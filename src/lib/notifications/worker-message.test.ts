import { expect, test } from 'vitest';

import { parseWorkerMessage } from './worker-message';

test('unknown messages are dropped', () => {
  expect(parseWorkerMessage(undefined)).toBeNull();
  expect(parseWorkerMessage('hypokrates:open-room')).toBeNull();
  expect(parseWorkerMessage({ type: 'hypokrates:unknown' })).toBeNull();
});

test('opening a room needs a room id', () => {
  expect(parseWorkerMessage({ type: 'hypokrates:open-room', roomId: '!a:b' })).toEqual({
    type: 'hypokrates:open-room',
    roomId: '!a:b',
    userId: null,
    eventId: null,
  });
  expect(parseWorkerMessage({ type: 'hypokrates:open-room' })).toBeNull();
});

test('call and invite actions need a room, a user and a valid outcome', () => {
  const call = {
    type: 'hypokrates:call-action',
    roomId: '!a:b',
    userId: '@me:b',
    outcome: 'answer',
  };
  expect(parseWorkerMessage(call)).toEqual({ ...call, eventId: null });
  expect(parseWorkerMessage({ ...call, outcome: 'accept' })).toBeNull();
  expect(parseWorkerMessage({ ...call, userId: undefined })).toBeNull();

  const invite = {
    type: 'hypokrates:invite-action',
    roomId: '!a:b',
    userId: '@me:b',
    outcome: 'accept',
  };
  expect(parseWorkerMessage(invite)).toEqual(invite);
  expect(parseWorkerMessage({ ...invite, outcome: 'answer' })).toBeNull();
});

test('a push acknowledgement needs its token', () => {
  expect(parseWorkerMessage({ type: 'hypokrates:webpush-ack', appId: 'app' })).toBeNull();
  expect(
    parseWorkerMessage({ type: 'hypokrates:webpush-ack', appId: 'app', ackToken: 't' })
  ).toEqual({
    type: 'hypokrates:webpush-ack',
    appId: 'app',
    ackToken: 't',
  });
});

test('a push event needs its room, event and account', () => {
  const push = { type: 'hypokrates:push-event', roomId: '!a:b', eventId: '$e', userId: '@me:b' };
  expect(parseWorkerMessage(push)).toEqual(push);
  expect(parseWorkerMessage({ ...push, eventId: undefined })).toBeNull();
});

test('shared content keeps only real files', () => {
  const file = new File(['a'], 'a.txt');
  expect(
    parseWorkerMessage({ type: 'hypokrates:share', files: [file, 'not a file'] })
  ).toMatchObject({
    files: [file],
  });
});

test('shared content defaults to no text and no files', () => {
  expect(parseWorkerMessage({ type: 'hypokrates:share' })).toEqual({
    type: 'hypokrates:share',
    text: '',
    files: [],
  });
});
