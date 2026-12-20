// SPDX-License-Identifier: GPL-2.0-or-later OR Apache-2.0
// Audiofox, the audio capturer!
// Copyright (c) 2026 foxberries

const { contextBridge, ipcRenderer } = require("electron");

// Bridge for the renderer to have access to the Audiofox API
contextBridge.exposeInMainWorld("audiofox", {
    start: async () => {
        await ipcRenderer.invoke("audiofox:start");
        return {
            list: async () => ipcRenderer.invoke("audiofox:list"),
            // AudioManager::link(sources, callback) -> LinkHandle
            link: async (sources, callback) => {
                await ipcRenderer.invoke("audiofox:link", sources);
                const handler = (_event, chunk) => {
                    callback(chunk);
                };
                ipcRenderer.on("stream", handler);
                // LinkHandle::unlink()
                return {
                    unlink: () => {
                        ipcRenderer.off("stream", handler);
                        ipcRenderer.send("audiofox:unlink");
                    }
                };
            },
            // AudioManager::stop()
            stop: () => ipcRenderer.send("audiofox:stop")
        };
    }
});
