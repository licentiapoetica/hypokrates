import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { Track, type AudioProcessorOptions } from 'livekit-client';

const gtcrn = vi.hoisted(() => ({
  load: vi.fn<(options: { url: string }) => Promise<ArrayBuffer>>(),
  create: vi.fn(function (_context: AudioContext, _options: unknown) {
    return {
      connect: vi.fn((target: AudioNode) => target),
      disconnect: vi.fn(),
      destroy: vi.fn(),
    };
  }),
}));

vi.mock('@sapphi-red/web-noise-suppressor', () => ({
  loadGtcrn: gtcrn.load,
  GtcrnWorkletNode: gtcrn.create,
}));

function contextFixture() {
  const output = { stop: vi.fn() };
  const source = { connect: vi.fn((target: AudioNode) => target), disconnect: vi.fn() };
  const destination = {
    disconnect: vi.fn(),
    stream: { getAudioTracks: () => [output], getTracks: () => [output] },
  };
  const gain = {
    gain: { value: 1 },
    connect: vi.fn((target: AudioNode) => target),
    disconnect: vi.fn(),
  };
  const context = {
    state: 'suspended' as AudioContextState,
    createGain: vi.fn(() => gain),
    audioWorklet: { addModule: vi.fn(() => Promise.resolve()) },
    createMediaStreamSource: vi.fn(() => source),
    createMediaStreamDestination: vi.fn(() => destination),
    resume: vi.fn(() => Promise.resolve()),
    close: vi.fn(() => Promise.resolve()),
  };
  context.close.mockImplementation(() => {
    context.state = 'closed';
    return Promise.resolve();
  });
  return { context, output, source, destination, gain };
}

let contexts: ReturnType<typeof contextFixture>[];
let AudioContextMock: ReturnType<typeof vi.fn>;
const wasmBinary = new ArrayBuffer(8);

beforeEach(() => {
  vi.resetModules();
  gtcrn.load.mockReset().mockResolvedValue(wasmBinary);
  gtcrn.create.mockClear();
  contexts = [];
  AudioContextMock = vi.fn(function () {
    const fixture = contextFixture();
    contexts.push(fixture);
    return fixture.context;
  });
  vi.stubGlobal('AudioContext', AudioContextMock);
  vi.stubGlobal('AudioWorkletNode', vi.fn());
  vi.stubGlobal('MediaStream', vi.fn());
});

afterEach(() => vi.unstubAllGlobals());

test('requires browser audio and WASM support', async () => {
  const { supportsVoiceFilter } = await import('./voice-filter');
  expect(supportsVoiceFilter()).toBe(true);
  for (const name of ['AudioContext', 'AudioWorkletNode', 'WebAssembly'] as const) {
    const value = globalThis[name];
    vi.stubGlobal(name, undefined);
    expect(supportsVoiceFilter()).toBe(false);
    vi.stubGlobal(name, value);
  }
});

test('shares the WASM download and registers once per context with distinct mono filters', async () => {
  const { createVoiceFilterBank } = await import('./voice-filter');
  const first = createVoiceFilterBank();
  const second = createVoiceFilterBank();
  const nodes = await Promise.all([first.create(), first.create(), second.create()]);

  expect(AudioContextMock).toHaveBeenCalledWith({ sampleRate: 48000 });
  expect(gtcrn.load).toHaveBeenCalledOnce();
  const [assets] = gtcrn.load.mock.calls[0];
  expect(assets.url).toContain('gtcrn.wasm');
  for (const { context } of contexts) expect(context.audioWorklet.addModule).toHaveBeenCalledOnce();
  expect(new Set(nodes).size).toBe(3);
  for (const node of nodes) {
    expect(node.channelCount).toBe(1);
    expect(node.channelCountMode).toBe('explicit');
  }
  expect(gtcrn.create).toHaveBeenCalledWith(contexts[0].context, {
    wasmBinary,
    maxChannels: 1,
  });
  first.close();
  second.close();
});

test('retries a failed asset download on the next bank', async () => {
  gtcrn.load.mockRejectedValueOnce(new Error('offline'));
  const { createVoiceFilterBank } = await import('./voice-filter');
  const first = createVoiceFilterBank();
  await expect(first.create()).rejects.toThrow('offline');
  first.close();
  const next = createVoiceFilterBank();
  await expect(next.create()).resolves.toBeDefined();
  expect(gtcrn.load).toHaveBeenCalledTimes(2);
  next.close();
});

function options(track: MediaStreamTrack): AudioProcessorOptions {
  return { kind: Track.Kind.Audio, track, audioContext: {} as AudioContext };
}

test('publishes filtered audio and releases its graph without stopping the microphone', async () => {
  const stop = vi.fn();
  const input = { stop } as unknown as MediaStreamTrack;
  const { createMicrophoneProcessor } = await import('./voice-filter');
  const processor = createMicrophoneProcessor(true);
  await processor.init(options(input));
  const { context, source, destination, output, gain } = contexts[0];
  const filter = gtcrn.create.mock.results[0].value as ReturnType<typeof gtcrn.create>;

  expect(processor.processedTrack).toBe(output);
  expect(source.connect).toHaveBeenCalledWith(filter);
  expect(filter.connect).toHaveBeenCalledWith(gain);
  expect(gain.connect).toHaveBeenCalledWith(destination);
  expect(context.resume).toHaveBeenCalledOnce();

  await processor.destroy();
  await processor.destroy();
  expect(processor.processedTrack).toBeUndefined();
  expect(source.disconnect).toHaveBeenCalledOnce();
  expect(filter.destroy).toHaveBeenCalledOnce();
  expect(filter.disconnect).toHaveBeenCalledOnce();
  expect(gain.disconnect).toHaveBeenCalledOnce();
  expect(output.stop).toHaveBeenCalledOnce();
  expect(stop).not.toHaveBeenCalled();
  expect(context.close).toHaveBeenCalledOnce();
});

test('rebuilds the microphone graph when the input track restarts', async () => {
  const { createMicrophoneProcessor } = await import('./voice-filter');
  const processor = createMicrophoneProcessor(true);
  await processor.init(options({} as MediaStreamTrack));
  const previous = contexts[0];
  const previousNode = gtcrn.create.mock.results[0].value as ReturnType<typeof gtcrn.create>;
  await processor.restart(options({} as MediaStreamTrack));

  expect(previousNode.destroy).toHaveBeenCalledOnce();
  expect(previous.output.stop).toHaveBeenCalledOnce();
  expect(previous.context.close).toHaveBeenCalledOnce();
  expect(processor.processedTrack).toBe(contexts[1].output);
  expect(gtcrn.load).toHaveBeenCalledOnce();
  await processor.destroy();
});

test('does not recreate a destroyed microphone graph after assets finish loading', async () => {
  const pending = Promise.withResolvers<ArrayBuffer>();
  gtcrn.load.mockReturnValue(pending.promise);
  const { createMicrophoneProcessor } = await import('./voice-filter');
  const processor = createMicrophoneProcessor(true);
  const initializing = processor.init(options({} as MediaStreamTrack));
  await processor.destroy();
  pending.resolve(new ArrayBuffer(8));

  await expect(initializing).rejects.toThrow('Voice filter bank is closed');
  expect(gtcrn.create).not.toHaveBeenCalled();
  expect(processor.processedTrack).toBeUndefined();
  expect(contexts[0].context.close).toHaveBeenCalledOnce();
});

test('cleans up a failed microphone initialization so the transport can fall back', async () => {
  const { createMicrophoneProcessor } = await import('./voice-filter');
  const processor = createMicrophoneProcessor(true);
  const initializing = processor.init(options({} as MediaStreamTrack));
  contexts[0].context.resume.mockRejectedValue(new Error('audio unavailable'));

  await expect(initializing).rejects.toThrow('audio unavailable');
  const filter = gtcrn.create.mock.results[0].value as ReturnType<typeof gtcrn.create>;
  expect(filter.destroy).toHaveBeenCalledOnce();
  expect(contexts[0].output.stop).toHaveBeenCalledOnce();
  expect(contexts[0].context.close).toHaveBeenCalledOnce();
  expect(processor.processedTrack).toBeUndefined();
});

test('scales the published microphone by the volume preference without the voice filter', async () => {
  const { preferences } = await import('#lib/settings/preferences.svelte.js');
  const previous = preferences.microphoneVolume;
  preferences.microphoneVolume = 1.5;
  const { createMicrophoneProcessor } = await import('./voice-filter');
  const processor = createMicrophoneProcessor(false);
  try {
    await processor.init(options({} as MediaStreamTrack));
    const { source, gain, destination, output } = contexts[0];

    expect(gtcrn.create).not.toHaveBeenCalled();
    expect(source.connect).toHaveBeenCalledWith(gain);
    expect(gain.connect).toHaveBeenCalledWith(destination);
    expect(gain.gain.value).toBe(1.5);
    expect(processor.processedTrack).toBe(output);
  } finally {
    await processor.destroy();
    preferences.microphoneVolume = previous;
  }
});
