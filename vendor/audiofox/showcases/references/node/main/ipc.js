// SPDX-License-Identifier: GPL-2.0-or-later OR Apache-2.0
// Audiofox, the audio capturer!
// Copyright (c) 2026 foxberries

import { ipcMain } from "electron";
import audiofox from "audiofox";

/** Keep-alive for the `AudioManager`.
 * @type {audiofox.AudioManager} */
let manager;

/** Keep-alive for the `LinkHandle`.
 * @type {audiofox.LinkHandle} */
let handle;

/** Throughput modulator for audio on macOS. */
let stable = true;

/** 
 * Frames per {@link audiofox.Chunk|`Chunk`} to request from 
 * {@link audiofox.AudioManager.link|`link()`}.
 * 
 * This is set to match `RENDER_QUANTUM` as defined in `renderer/processor.js`,
 * which is the recommended configuration for real-time audio.
 * 
 * A higher value may be selected if low latency is not a priority, but note
 * that the processor will continue to run at the standard rate, unless the
 * {@link https://developer.mozilla.org/en-US/docs/Web/API/AudioContext/baseLatency|`baseLatency`}
 * property is specified and heeded by the browser. A lower value will not
 * further decrease latency and is not recommended.
 * 
 * This value is not exposed over IPC.
 */
const FRAMES = 128;

// audiofox::start()
ipcMain.handle("audiofox:start", () => {
    manager = audiofox.start();
});

// AudioManager::list() -> AudioSources
ipcMain.handle("audiofox:list", () => {
    return manager.list();
});

// AudioManager::link(sources, callback) -> LinkHandle
if (process.platform === "darwin") {
    ipcMain.handle("audiofox:link", (_event, sources) => {
        handle = manager.link(sources, (chunk) => {
            stable && global.mainWindow.webContents.send("stream", chunk);
        }, FRAMES);
    });
} else {
    ipcMain.handle("audiofox:link", (_event, sources) => {
        handle = manager.link(sources, (chunk) => {
            global.mainWindow.webContents.send("stream", chunk);
        }, FRAMES);
    });
}

// AudioManager::stop()
ipcMain.on("audiofox:stop", () => {
    manager.stop();
    manager = null;
});

// LinkHandle::unlink()
ipcMain.on("audiofox:unlink", () => {
    handle.unlink();
    handle = null;
});

/** Mitigates audio stability issues on macOS when minimizing the window.
 *
 * On certain implementations of audio streaming on macOS, window minimization
 * deprioritizes audio transmission, destabilizing the stream. This fix briefly
 * pauses playback until the minimize event completes, which may occur by default
 * for your implementation (as it does for this reference).
 *
 * Only apply this fix if this is not, in fact, default behavior, and you
 * experience instability on window minimize beyond a brief pause. The exact
 * scenarios which risk this instability have yet to be characterized.
 */
export function registerStabilizer() {
    global.mainWindow.on("minimize", () => {
        console.log("[audiofox] window minimized, stabilizing audio stream...");
        stable = false;
        // Add a macrotask boundary before resuming playback
        setTimeout(() => {
            stable = true;
            console.log("[audiofox] audio stream stabilized, resuming...");
        });
    });
}

/** Cleanup logic if the main window is destroyed without ending the process.
 *
 * This fix is only necessary if these two events are not coupled (e.g., macOS), 
 * and there exists no other logic to end the stream. This behavior otherwise
 * occurs automatically.
 */
export function registerQuitHook() {
    global.mainWindow.on("close", () => {
        handle?.unlink();
        manager?.stop();
    });
}
