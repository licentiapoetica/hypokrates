import { expect, test, vi } from 'vitest';

import { CallTelemetry } from './call-telemetry';
import { TransportDisconnectError } from './call-transport';

test('a failure keeps its stage and category but never the message', async () => {
  const telemetry = new CallTelemetry();
  const secret = 'wss://sfu.example.org?token=super-secret';

  await expect(
    telemetry.step('call.transport.connect', () => Promise.reject(new Error(secret)))
  ).rejects.toThrow(secret);
  telemetry.terminal('call.transport.connect', new Error(secret));

  expect(telemetry.failureDetail).toMatchObject({
    stage: 'call.transport.connect',
    cause: 'error.Error',
  });
  expect(JSON.stringify([telemetry.timeline, telemetry.failureDetail])).not.toContain(secret);
});

test('the first terminal failure wins, with the stage that first failed', async () => {
  const telemetry = new CallTelemetry();
  const cause = new Error('rpc');
  await expect(telemetry.step('call.signaling.join', () => Promise.reject(cause))).rejects.toBe(
    cause
  );

  telemetry.terminal('call.join', cause);
  telemetry.terminal('call.transport.disconnected', new Error('later'));

  expect(telemetry.failureDetail?.stage).toBe('call.signaling.join');
});

test('names the livekit disconnect reason', () => {
  const telemetry = new CallTelemetry();

  telemetry.terminal(
    'call.transport.disconnected',
    new TransportDisconnectError('CONNECTION_TIMEOUT')
  );

  expect(telemetry.failureDetail?.cause).toBe('disconnect.CONNECTION_TIMEOUT');
});

test('keeps the failed stage and the core error for the copied diagnostics', async () => {
  const telemetry = new CallTelemetry();
  const error = Object.assign(new Error('rpc'), {
    detail: {
      code: 'failed',
      log_id: 'log-1',
      report: {
        frames: [],
        http: { status: 502, errcode: 'M_UNKNOWN', message: null, body: null, url: null },
        span_trace: null,
      },
    },
  });

  await expect(telemetry.step('call.signaling.join', () => Promise.reject(error))).rejects.toBe(
    error
  );
  telemetry.terminal('call.join', error);

  expect(telemetry.failureDetail).toEqual({
    stage: 'call.signaling.join',
    cause: 'failed',
    httpStatus: 502,
    httpErrcode: 'M_UNKNOWN',
    logId: 'log-1',
  });
});

test('a step that hangs counts as stalled and shows as pending in the timeline', async () => {
  vi.useFakeTimers();
  try {
    const telemetry = new CallTelemetry();
    let settle = () => {};
    const connect = telemetry.step(
      'call.transport.connect',
      () => new Promise<void>((resolve) => (settle = resolve))
    );

    await vi.advanceTimersByTimeAsync(25_000);

    expect(telemetry.timeline).toEqual([
      { at: 0, stage: 'call.transport.connect', outcome: 'pending', stalled: true, ms: 25_000 },
    ]);

    settle();
    await connect;
    expect(telemetry.timeline[0]).toMatchObject({ outcome: 'ok', ms: 25_000 });
  } finally {
    vi.useRealTimers();
  }
});
