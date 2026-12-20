// SPDX-License-Identifier: GPL-2.0-or-later OR Apache-2.0
// Audiofox, the audio capturer!
// Copyright (c) 2026 foxberries

// Uniform render quantum as defined by: https://www.w3.org/TR/webaudio-1.1/#rendering-loop
const RENDER_QUANTUM = 128;

/**
 * A queue-based audio processor to feed chunks into the audio renderer.
 */
class AudioProcessor extends AudioWorkletProcessor {
    constructor() {
        super();
        this.queue = [];
        this.queueIdx = 0;
        this.idx = 0;

        this.port.onmessage = (event) => {
            this.queue.push(event.data);
        };
    }

    process(inputs, outputs, parameters) {
        const outputL = outputs[0][0];
        const outputR = outputs[0][1];

        let i = 0;
        while (i < RENDER_QUANTUM && this.queueIdx < this.queue.length) {
            const chunk = this.queue[this.queueIdx];

            while (i < RENDER_QUANTUM && this.idx < chunk.length) {
                outputL[i] = chunk[this.idx++];
                outputR[i] = chunk[this.idx++];
                i++;
            }

            if (this.idx >= chunk.length) {
                this.queueIdx++;
                this.idx = 0;
            }
        }

        return true;
    }
}

registerProcessor("audiofox", AudioProcessor);
