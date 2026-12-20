// SPDX-License-Identifier: GPL-2.0-or-later OR Apache-2.0
// Audiofox, the audio capturer!
// Copyright (c) 2026 foxberries

/* This is a reference implementation for achieving screenshare with isolated application audio
 * with Audiofox. It does not necessarily represent the full breadth of the library's features,
 * and should be adapted to suit your particular needs. */

import { app, BrowserWindow, desktopCapturer, session } from "electron";
import { fileURLToPath } from "url";
import { dirname } from "path";
import { registerQuitHook } from "./ipc.js";

const __dirname = dirname(fileURLToPath(import.meta.url));

app.whenReady().then(() => {
    // Initialize the main window
    global.mainWindow = new BrowserWindow({
        webPreferences: { preload: __dirname + "/preload.js" },
        width: 1000,
        height: 750
    });

    // Register screenshare handler
    session.defaultSession.setDisplayMediaRequestHandler((_request, callback) => {
        desktopCapturer.getSources({ types: ["screen", "window"] }).then((sources) => {
            callback({ video: sources[0] });
        });
    }, { useSystemPicker: true });

    // Register cleanup on window close
    registerQuitHook();

    // Load the main window
    mainWindow.loadFile(__dirname + "/../public/index.html");
});
