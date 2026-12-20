// SPDX-License-Identifier: GPL-2.0-or-later OR Apache-2.0
// Audiofox, the audio capturer!
// Copyright (c) 2026 foxberries

/**
 * The control button to start screen capture.
 * @type {HTMLElement}
 **/
const startButton = document.getElementById("start-button");

/**
 * The control button to stop screen capture.
 * @type {HTMLElement}
 **/
const stopButton = document.getElementById("stop-button");

/**
 * The rendered video stream.
 * @type {HTMLElement}
 **/
const stream = document.getElementById("stream");

/**
 * The processor used to play the captured audio.
 * @type {AudioWorkletNode}
 */
let processor;

/**
 * IPC reference to the LinkHandle on the main thread.
 * @type {import('audiofox').LinkHandle}
 */
let handle;

/**
 * The AudioContext used to initialize the audio processor and output.
 */
const audioContext = new AudioContext({
    latencyHint: "playback",
    sampleRate: 48000,
});

/**
 * The output of the audio processor.
 */
const output = audioContext.createMediaStreamDestination();

// Load and initialize the audio processor
(async () => {
    try {
        await audioContext.audioWorklet.addModule("../renderer/processor.js");
        processor = new AudioWorkletNode(audioContext, "audiofox", {
            outputChannelCount: [2],
        });
    } catch (e) {
        console.error("Failed to load audio processor:", e);
    }
})();

startButton.addEventListener("click", async () => {
    // If the stream is already active, stop it first
    if (stream.srcObject !== null) {
        console.log("Stream already active, stopping...");
        await stopStream();
    }

    console.log(`Starting stream with ${sources.length} audio source(s)...`);

    // Connect the processor to the system output (see appendix below)
    processor.connect(audioContext.destination);

    await startStream();
});

stopButton.addEventListener("click", async () => {
    await stopStream();
});

/**
 * Start screenshare with the audio captured by Audiofox.
 */
async function startStream() {
    // Call the screenshare handler
    const video = await navigator.mediaDevices.getDisplayMedia();

    // Link to the selected sources
    if (sources.length !== 0) {
        try {
            handle = await manager.link(sources, (chunk) => {
                // Forward the audio to the processor
                processor.port.postMessage(chunk, [chunk.buffer]); // zero-copy
            });
        } catch (e) {
            console.error(e);
        }
    }

    // Attach the audio track to the stream
    const audioTrack = output.stream.getAudioTracks()[0];
    audioTrack && video.addTrack(audioTrack);

    // Load the video into the stream element and play it
    stream.srcObject = video;
    stream.onloadedmetadata = () => stream.play();
}

/**
 * Stop the stream and clean up its resources.
 */
async function stopStream() {
    if (stream.srcObject !== null) {
        // Stop audio playback
        stream.srcObject.getTracks().forEach((track) => track.stop());
        stream.srcObject = null;

        // Disconnect from the audio processor
        processor?.disconnect();

        // Unlink to end the stream
        await handle?.unlink();
        handle = null;
    }
}

/*
 * Appendix A - Implementation over WebRTC
 *
 * There is a bug unrelated to Audiofox that causes media issues if playback initiates
 * before a hook is registered with the audio subsystem.
 *
 * On PipeWire, this bug manifests due to the latency introduced when audio playback
 * initiates before the associated node has been created and linked accordingly. This
 * cuts off a certain amount of audio at the start of playback; and, in the case of
 * the audio processor, causes playback to briefly speed up as a compensation attempt.
 *
 * In fact, this is why attaching the processor to audioContext.destination solves this
 * issue in our case; we are using the pre-existing node created by the AudioContext,
 * indirectly applying the second solution I identify here:
 * https://codeberg.org/foxberries/wk-audio-fixes/src/branch/main/WaniKani%20Audio%20Fixes.user.js
 *
 * However, in an actual screenshare context, you will want to change this value to
 * "output", routing the audio to the MediaStream. If you then experience the above
 * issue on the receiving client, you may consider the above fix. In my testing, it is
 * Linux / Windows specific, and may not be necessary to address in all cases.
 */
